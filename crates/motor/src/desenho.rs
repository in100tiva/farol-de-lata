//! O desenhista: recebe uma `Cena` e a transforma em imagem.
//!
//! Ordem de um quadro: sombra do sol → ponto (o que cada pixel é: cor, normal, material) → cantos e
//! raios de sol → luz, uma conta por pixel → transparentes (água, marcas, partículas) → suavização no
//! tempo → foco de miniatura → brilho → revelação → interface.
use crate::cena::*;
use crate::clima::Clima;
use crate::facho::{self, Fachos};
use crate::gpu::{Alvo, Gpu};
use crate::malhas::{Reserva, VertGpu, lod};
use crate::relogio::Relogio;
use bytemuck::{Pod, Zeroable, cast_slice};
use forja::material::{MATERIAIS, Textura};
use glam::camera::rh::{proj::directx, view};
use glam::{Affine3A, Mat4, Vec2, Vec3, Vec4};
use rayon::prelude::*;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::OnceLock;
use wgpu::{BufferUsages as Uso, TextureFormat as Fmt};

/// Foco de miniatura: folga onde tudo fica nítido, pressa com que borra e raio máximo em pixels a
/// 1080p. Dá 76 x (|z - foco| / z - 0,20), até 12 px.
const FOCO: Vec3 = Vec3::new(1.27, 6.33, 12.0);
/// Pontos por lado do mapa de sombra do sol. O lado em u é `Cena::area`.
const SOMBRA_PX: u32 = 2048;
/// Cor, superfície e material de cada ponto antes da luz.
const PONTO: [Fmt; 3] = [Fmt::Rgba8UnormSrgb, Fmt::Rgb10a2Unorm, Fmt::Rgba8Unorm];
/// Onde 1 u ocupa menos pixels que isto, o mato rareia e o chão pintado assume o lugar dele.
const MATO_CHEIO: f32 = 12.0;
const MAX_LUZES: usize = 255;
/// Quadrados por lado da grade de lâmpadas, que cobre uma vez e meia `Cena::area`.
const GRADE: i32 = 48;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Quadro {
    vp: Mat4,
    vp_limpa: Mat4,
    vp_ant: Mat4,
    luz_vp: Mat4,
    eixos: [Vec4; 3],
    olho: Vec4,
    sol_dir: Vec4,
    sol_cor: Vec4,
    ceu: Vec4,
    chao: Vec4,
    neblina: Vec4,
    neblina2: Vec4,
    halo: Vec4,
    tela: Vec4,
    saida: Vec4,
    lente: Vec4,
    foco: Vec4,
    vento: Vec4,
    mapa: Vec4,
    tom1: Vec4,
    tom2: Vec4,
    tom3: Vec4,
    tremor: Vec4,
    centro: Vec4,
    grade: Vec4,
    anda: Vec4,
    zenite: Vec4,
    agua_rasa: Vec4,
    agua_funda: Vec4,
    ondas: [Vec4; 5],
    camadas: [Vec4; 8],
    empurra: [Vec4; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Inst {
    m: [Vec4; 3],
    ant: [Vec4; 3],
    tinta: Vec4,
    k: Vec4,
    osso: [u32; 4],
}
const INST_ATR: [wgpu::VertexAttribute; 9] =
    wgpu::vertex_attr_array![6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4, 12 => Float32x4, 13 => Float32x4, 14 => Uint32x2];
const PLANTA_ATR: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![6 => Float32x4, 7 => Float32x4];
pub(crate) const AGUA_ATR: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];
const MARCA_ATR: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
pub(crate) const PART_ATR: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];

fn linhas(m: &glam::Affine3A) -> [Vec4; 3] {
    let m = Mat4::from(*m);
    [m.row(0), m.row(1), m.row(2)]
}

struct Desenho {
    ini: u32,
    n: u32,
    base: i32,
    copias: Range<u32>,
}

struct Pipes {
    sombra: wgpu::RenderPipeline,
    sombra_mato: wgpu::RenderPipeline,
    volta: wgpu::RenderPipeline,
    anda: wgpu::RenderPipeline,
    solido: wgpu::RenderPipeline,
    mato: wgpu::RenderPipeline,
    chao: wgpu::RenderPipeline,
    fundo: wgpu::RenderPipeline,
    agua: wgpu::RenderPipeline,
    marca: wgpu::RenderPipeline,
    part: wgpu::RenderPipeline,
    luz: wgpu::RenderPipeline,
    canto: wgpu::RenderPipeline,
    taa: wgpu::RenderPipeline,
    meia: wgpu::RenderPipeline,
    ladrilho: wgpu::RenderPipeline,
    vizinho: wgpu::RenderPipeline,
    borrao: wgpu::RenderPipeline,
    desce: wgpu::RenderPipeline,
    sobe: wgpu::RenderPipeline,
    fim: wgpu::RenderPipeline,
}

/// Texturas que mudam com o tamanho da janela.
struct Alvos {
    /// Cor, superfície e material de cada ponto, na ordem de `Ponto` no shader.
    ponto: [Alvo; 3],
    cor: Alvo,
    vel: Alvo,
    prof: Alvo,
    canto: [Alvo; 2],
    hist: [Alvo; 2],
    meia: Alvo,
    ladrilho: Alvo,
    vizinho: Alvo,
    borrao: Alvo,
    brilho: Vec<Alvo>,
    /// Luz dos fachos no ar: nasce no primeiro quadro em que há alguma.
    ar: OnceLock<(Alvo, wgpu::BindGroup)>,
    // Grupos 1 e 2 já montados, por paridade de quadro quando muda.
    g1: [wgpu::BindGroup; 2],
    g_canto: wgpu::BindGroup,
    g_luz: wgpu::BindGroup,
    g_agua: [wgpu::BindGroup; 2],
    g_taa: [wgpu::BindGroup; 2],
    g_meia: [wgpu::BindGroup; 2],
    g_ladrilho: wgpu::BindGroup,
    g_vizinho: wgpu::BindGroup,
    g_borrao: wgpu::BindGroup,
    g_desce: Vec<wgpu::BindGroup>,
    g_sobe: Vec<wgpu::BindGroup>,
    g_fim: [wgpu::BindGroup; 2],
}

/// Mato guardado por canteiro de 6 u, para descartar e simplificar em bloco.
struct Canteiro {
    centro: Vec3,
    raio: f32,
    plantas: Vec<Planta>,
}

/// Sombra de quem está parado, guardada de um quadro para o outro. Só é refeita quando alguém entra ou
/// sai do conjunto ou quando o sol anda. No resto do tempo, só voltam ao que eram os quadrados do mapa
/// por onde passou algo em movimento. Quando o centro anda, o mapa escorrega um número inteiro de pontos e
/// só as faixas que entraram pela beira são desenhadas.
struct Parada {
    /// O mapa em uso e o que vai receber o próximo passo.
    mapas: [(Alvo, wgpu::BindGroup); 2],
    b_sujos: wgpu::Buffer,
    /// Desde que quadro cada cópia está no mesmo lugar, e o último em que foi vista.
    desde: HashMap<u64, [u32; 2]>,
    conjunto: u64,
    sol: Vec3,
    area: f32,
    /// A câmera do sol olha para `ancora`, que é por onde a luz gira, e o mapa já `andou` isto nos eixos dela, em u.
    ancora: Vec3,
    vista: Mat4,
    andou: Vec3,
    /// Centro e meio lado de cada quadrado a restaurar, de -1 a 1.
    sujos: Vec<[f32; 4]>,
    quadro: u32,
}
/// Quadros no mesmo lugar para contar como parado.
const ASSENTA: u32 = 45;
/// O sol anda isto antes de a sombra ser refeita: um quarto de ponto do mapa a 5 u de altura.
const PASSO_DO_SOL: f32 = 0.0016;
/// O centro anda esta fração do lado do mapa de cada vez: 128 pontos.
const PASSO_DO_CENTRO: f32 = 1.0 / 16.0;
const MAPA_TODO: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// Mais quadrados que isto, ou área somada maior que o mapa, e sai mais barato restaurar tudo.
const SUJOS: usize = 128;

fn vista_do_sol(sol: Vec3, meio: Vec3, area: f32) -> Mat4 {
    view::look_at_mat4(meio + sol * area, meio, if sol.y > 0.99 { Vec3::Z } else { Vec3::Y })
}
fn luz_do_sol(vista: Mat4, andou: Vec3, area: f32) -> Mat4 {
    let l = area / 2.0;
    directx::orthographic(-l, l, -l, l, 0.0, area * 2.0) * Mat4::from_translation(-andou) * vista
}
/// A esfera (centro, raio) cai neste quadrado do mapa de sombra?
fn toca(luz: &Mat4, area: f32, (c, raio): (Vec3, f32), [x, y, lx, ly]: [f32; 4]) -> bool {
    let (p, l) = (luz.transform_point3(c), raio * 2.0 / area);
    (p.x - x).abs() < lx + l && (p.y - y).abs() < ly + l && p.z > -l && p.z < 1.0 + l
}
/// Lado do corpo na maior escala dele.
fn escala_de(m: &Affine3A) -> f32 {
    m.matrix3.x_axis.length().max(m.matrix3.y_axis.length())
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Contagem {
    pub triangulos: u32,
    pub triangulos_sombra: u32,
    pub desenhos: u32,
    pub plantas: u32,
}

pub struct Motor {
    pub gpu: Gpu,
    pub reserva: Reserva,
    pub w: u32,
    pub h: u32,
    /// Fração da resolução em que o mundo é desenhado; a suavização reconstrói o resto.
    pub escala: f32,
    pub contagem: Contagem,
    pub relogio: Relogio,
    formato: Fmt,
    hdr: Fmt,
    pipes: Pipes,
    l0: wgpu::BindGroupLayout,
    l1: wgpu::BindGroupLayout,
    l2: wgpu::BindGroupLayout,
    g0: wgpu::BindGroup,
    texturas: [wgpu::TextureView; 2],
    ruido: Alvo,
    altura: Alvo,
    mascara: Alvo,
    lado: f32,
    agua_y: f32,
    camadas: [Vec4; 8],
    /// `Cena::centro` do quadro atual.
    centro: Vec2,
    smp: [wgpu::Sampler; 3],
    b_quadro: wgpu::Buffer,
    b_fichas: wgpu::Buffer,
    b_luzes: wgpu::Buffer,
    b_grade: wgpu::Buffer,
    b_ossos: wgpu::Buffer,
    b_vert: wgpu::Buffer,
    b_ind: wgpu::Buffer,
    b_inst: wgpu::Buffer,
    b_mato: wgpu::Buffer,
    b_marca: wgpu::Buffer,
    b_part: wgpu::Buffer,
    b_chao_i: wgpu::Buffer,
    /// Pedaços do terreno: centro, raio e trecho dos índices.
    lajes: Vec<(Vec3, f32, Range<u32>)>,
    /// Vértices, índices, quantos são e se a água é parada.
    agua: Option<(wgpu::Buffer, wgpu::Buffer, u32, bool)>,
    sombra: Alvo,
    parada: Parada,
    nada: Alvo,
    nada_prof: Alvo,
    alvos: Alvos,
    /// Alvos do retrato, guardados de uma vez para a outra. Quando a conta de quadros zera, saem da memória.
    retratos: Option<(u32, Alvos)>,
    retratos_ate: u32,
    fachos: Option<Fachos>,
    /// Quem teve vaga de facho no quadro anterior, e se fez sombra.
    vagas: Vec<(usize, bool)>,
    /// Quanto o olho já se acostumou com o facho mais forte, 0..1.
    costume: f32,
    tipos: Vec<(crate::malhas::Id, bool)>,
    canteiros: Vec<Canteiro>,
    quadro: u32,
    vp_ant: Mat4,
    /// Onde estava cada corpo no quadro anterior, por malha e número da cópia.
    rastro: HashMap<(u32, u32), Affine3A>,
}

impl Parada {
    fn luz(&self) -> Mat4 {
        luz_do_sol(self.vista, self.andou, self.area)
    }

    /// Diz quem está parado, que faixas do mapa precisam ser desenhadas e quanto ele andou: pontos para a
    /// direita e para cima, e profundidade. `esferas` são o centro e o raio de cada corpo.
    fn conferir(&mut self, c: &Cena, esferas: &[(Vec3, f32)]) -> (Vec<bool>, Vec<[f32; 4]>, Vec3) {
        let mut parado = vec![false; c.corpos.len()];
        if c.vazia {
            return (parado, vec![], Vec3::ZERO);
        }
        if c.clima.sol_cor == Vec3::ZERO {
            // Quando o sol voltar, tudo é refeito.
            self.sol = Vec3::ZERO;
            return (parado, vec![], Vec3::ZERO);
        }
        self.quadro += 1;
        let mut quem = vec![];
        for (k, b) in c.corpos.iter().enumerate() {
            if !b.sombra || b.ossos.is_some() || b.erguido < f32::MAX {
                continue;
            }
            let mut h = DefaultHasher::new();
            (b.malha.0, b.m.to_cols_array().map(f32::to_bits)).hash(&mut h);
            let h = h.finish();
            let d = self.desde.entry(h).or_insert([self.quadro; 2]);
            d[1] = self.quadro;
            if self.quadro - d[0] >= ASSENTA {
                parado[k] = true;
                quem.push((k, h));
            }
        }
        self.desde.retain(|_, d| d[1] == self.quadro);
        // Só conta quem cai no mapa: o que aparece ou some longe não o refaz.
        let conjunto = |luz: Mat4| quem.iter().filter(|(k, _)| toca(&luz, c.area, esferas[*k], MAPA_TODO)).fold(0u64, |s, (_, h)| s.wrapping_add(*h));
        let meio = Vec3::new(c.centro.x, c.piso, c.centro.y);
        let passo = c.area * PASSO_DO_CENTRO;
        let falta = |p: &Parada| p.vista.transform_point3(meio) + Vec3::Z * c.area - p.andou;
        let longe = falta(self).abs().max_element();
        let mut anda = Vec3::ZERO;
        let mut faixas = vec![];
        if self.area != c.area || self.sol.distance(c.clima.sol) > PASSO_DO_SOL || longe > c.area / 2.0 || conjunto(self.luz()) != self.conjunto {
            if self.ancora.distance(meio) > c.area / 4.0 {
                self.ancora = meio;
            }
            (self.sol, self.area, self.andou) = (c.clima.sol, c.area, Vec3::ZERO);
            self.vista = vista_do_sol(self.sol, self.ancora, c.area);
            self.andou = (falta(self) / passo).round() * passo;
            faixas.push(MAPA_TODO);
        } else if longe > passo * 0.75 {
            let n = (falta(self) / passo).round();
            self.andou += n * passo;
            anda = n * PASSO_DO_CENTRO * Vec3::new(SOMBRA_PX as f32, SOMBRA_PX as f32, 0.5);
            let l = n.abs() * PASSO_DO_CENTRO;
            faixas.extend([[(1.0 - l.x).copysign(n.x), 0.0, l.x, 1.0], [0.0, (1.0 - l.y).copysign(n.y), 1.0, l.y]].into_iter().filter(|f| f[2] * f[3] > 0.0));
        } else {
            return (parado, faixas, anda);
        }
        self.conjunto = conjunto(self.luz());
        (parado, faixas, anda)
    }
}

impl Motor {
    /// `texturas`: uma por material, na ordem de `MATERIAIS`, todas com o mesmo lado.
    pub fn novo(gpu: Gpu, reserva: Reserva, texturas: &[Textura], formato: Fmt, w: u32, h: u32, escala: f32) -> Motor {
        use wgpu::{BindingType as B, SamplerBindingType as S, ShaderStages as E, TextureSampleType as T, TextureViewDimension as D};
        let vf = E::VERTEX_FRAGMENT;
        let ler = B::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None };
        let tex = |t, d| B::Texture { sample_type: t, view_dimension: d, multisampled: false };
        let filtra = T::Float { filterable: true };
        let l0 = gpu.layout(&[
            (vf, B::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
            (vf, B::Sampler(S::Filtering)),
            (vf, B::Sampler(S::Filtering)),
            (vf, B::Sampler(S::Comparison)),
            (vf, tex(filtra, D::D2Array)),
            (vf, tex(filtra, D::D2Array)),
            (vf, ler),
            (vf, tex(filtra, D::D2)),
            (vf, ler),
            (vf, ler),
            (vf, ler),
            (vf, tex(T::Float { filterable: false }, D::D2)),
            (vf, tex(filtra, D::D2)),
        ]);
        let l1 = gpu.layout(&[(vf, tex(T::Depth, D::D2)), (vf, tex(filtra, D::D2))]);
        let l2 = gpu.layout(&[(E::FRAGMENT, tex(filtra, D::D2)), (E::FRAGMENT, tex(filtra, D::D2)), (E::FRAGMENT, tex(filtra, D::D2)), (E::FRAGMENT, tex(T::Depth, D::D2))]);

        let hdr = if gpu.dev.features().contains(wgpu::Features::RG11B10UFLOAT_RENDERABLE) { Fmt::Rg11b10Ufloat } else { Fmt::Rgba16Float };
        let pipes = montar(&gpu, &l0, &l1, &l2, hdr, formato);

        let lado_tex = (texturas[0].cor.len() / 4).isqrt() as u32;
        let vistas = [("cor", Fmt::Rgba8UnormSrgb, false), ("rel", Fmt::Rgba8Unorm, true)].map(|(nome, f, rel)| {
            let camadas: Vec<Vec<Vec<u8>>> = texturas.iter().map(|t| crate::texturas::niveis(if rel { &t.rel } else { &t.cor }, lado_tex as usize, rel)).collect();
            gpu.textura_lista(nome, lado_tex, f, &camadas)
        });
        let ruido = {
            let (n, d) = crate::texturas::ruido();
            gpu.textura_mips("ruido", n, Fmt::Rgba8Unorm, &crate::texturas::niveis(&d, n as usize, false))
        };
        let altura = gpu.textura("altura", 2, 2, Fmt::R32Float, &[0; 16]);
        let mascara = gpu.textura("mascara", 1, 1, Fmt::Rgba8Unorm, &[255, 0, 0, 255]);
        let fichas: Vec<[f32; 6]> = MATERIAIS
            .iter()
            .map(|m| {
                let f = m.ficha();
                [f.ladrilho, f.penugem, f.translucido, f.metal, f32::from(m.modular()), f32::from(m.de_chao())]
            })
            .collect();
        let comp = gpu.dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, compare: Some(wgpu::CompareFunction::LessEqual), ..Default::default() });
        let smp = [gpu.amostrador(true, true, 4), gpu.amostrador(false, true, 1), comp];
        let b_quadro = gpu.buffer("quadro", size_of::<Quadro>() as u64, Uso::UNIFORM);
        let b_fichas = gpu.buffer_com("fichas", cast_slice(&fichas), Uso::STORAGE);
        let b_luzes = gpu.buffer("luzes", MAX_LUZES as u64 * 32, Uso::STORAGE);
        let b_grade = gpu.buffer("grade", (GRADE * GRADE * 8) as u64, Uso::STORAGE);
        let b_ossos = gpu.buffer("ossos", 48 * 256, Uso::STORAGE);
        let b_vert = gpu.buffer("vertices", 0, Uso::VERTEX | Uso::COPY_SRC);
        let b_ind = gpu.buffer("indices", 0, Uso::INDEX | Uso::COPY_SRC);
        let b_inst = gpu.buffer("copias", 144 * 512, Uso::VERTEX);
        let b_mato = gpu.buffer("mato", 32 * 1024, Uso::VERTEX);
        let b_marca = gpu.buffer("marcas", 48 * 64, Uso::VERTEX);
        let b_part = gpu.buffer("particulas", 64 * 512, Uso::VERTEX);
        let b_chao_i = gpu.buffer("chao", 16, Uso::INDEX);
        let sombra = gpu.alvo("sombra", SOMBRA_PX, SOMBRA_PX, Fmt::Depth32Float);
        let nada = gpu.textura("nada", 1, 1, Fmt::Rgba8Unorm, &[255; 4]);
        let nada_prof = gpu.alvo("nada_prof", 1, 1, Fmt::Depth32Float);
        let g0 = grupo0(&gpu, &l0, &b_quadro, &smp, [&vistas[0], &vistas[1]], &b_fichas, &ruido, &b_luzes, &b_grade, &b_ossos, &altura, &mascara);
        let mapas = [0, 1].map(|_| {
            let mapa = gpu.alvo("sombra parada", SOMBRA_PX, SOMBRA_PX, Fmt::Depth32Float);
            let grupo = gpu.grupo(&l1, &[wgpu::BindingResource::TextureView(&mapa.v), wgpu::BindingResource::TextureView(&nada.v)]);
            (mapa, grupo)
        });
        let b_sujos = gpu.buffer("sujos", 16 * SUJOS as u64, Uso::VERTEX);
        let parada = Parada { mapas, b_sujos, desde: Default::default(), conjunto: 0, sol: Vec3::ZERO, area: 1.0, ancora: Vec3::ZERO, vista: Mat4::IDENTITY, andou: Vec3::ZERO, sujos: vec![], quadro: 0 };
        let alvos = alvos(&gpu, &l1, &l2, &sombra, &nada, &nada_prof, hdr, w, h, escala);
        let relogio = Relogio::novo(&gpu);
        let mut mt = Motor {
            reserva: Reserva::default(),
            w,
            h,
            escala,
            contagem: Default::default(),
            relogio,
            formato,
            hdr,
            pipes,
            l0,
            l1,
            l2,
            g0,
            texturas: vistas,
            ruido,
            altura,
            mascara,
            lado: 1.0,
            agua_y: 0.0,
            camadas: [Vec4::ZERO; 8],
            centro: Vec2::ZERO,
            smp,
            b_quadro,
            b_fichas,
            b_luzes,
            b_grade,
            b_ossos,
            b_vert,
            b_ind,
            b_inst,
            b_mato,
            b_marca,
            b_part,
            b_chao_i,
            lajes: vec![],
            agua: None,
            sombra,
            parada,
            nada,
            nada_prof,
            alvos,
            retratos: None,
            retratos_ate: 0,
            fachos: None,
            vagas: vec![],
            costume: 0.0,
            tipos: vec![],
            canteiros: vec![],
            quadro: 0,
            vp_ant: Mat4::IDENTITY,
            rastro: HashMap::new(),
            gpu,
        };
        mt.malhas(reserva);
        mt.terreno(&Terreno::default());
        mt
    }

    pub fn formato(&self) -> Fmt {
        self.formato
    }

    /// Troca todas as malhas pelas desta reserva.
    pub fn malhas(&mut self, r: Reserva) {
        self.parada.sol = Vec3::ZERO;
        self.reserva = r;
        self.enviar_malhas();
        self.gpu.escoar();
    }

    /// Leva para a placa as malhas que ainda não viajaram.
    fn enviar_malhas(&mut self) {
        let r = &mut self.reserva;
        let (nv, ni) = (r.nv as u64 * 36, r.ni as u64 * 4);
        if nv > self.b_vert.size() || ni > self.b_ind.size() {
            // Cresce com folga de uns vinte personagens, para a próxima vez ser barata.
            let novos = [self.gpu.buffer("vertices", nv + (24 << 20), Uso::VERTEX | Uso::COPY_SRC), self.gpu.buffer("indices", ni + (12 << 20), Uso::INDEX | Uso::COPY_SRC)];
            let mut enc = self.gpu.dev.create_command_encoder(&Default::default());
            for (velho, novo) in [&self.b_vert, &self.b_ind].into_iter().zip(&novos) {
                enc.copy_buffer_to_buffer(velho, 0, novo, 0, velho.size());
            }
            self.gpu.fila.submit([enc.finish()]);
            [self.b_vert, self.b_ind] = novos;
        }
        let mut levou = 0;
        for (v0, v, i0, i) in r.novas.drain(..) {
            self.gpu.fila.write_buffer(&self.b_vert, v0 as u64 * 36, cast_slice(&v));
            self.gpu.fila.write_buffer(&self.b_ind, i0 as u64 * 4, cast_slice(&i));
            levou += v.len() * 36 + i.len() * 4;
            if levou > 8 << 20 {
                self.gpu.escoar();
                levou = 0;
            }
        }
    }

    /// Acrescenta uma malha com o jogo rodando. Só o pedaço novo viaja para a placa.
    pub fn acrescentar(&mut self, p: crate::malhas::Pronta) -> crate::malhas::Id {
        let id = self.reserva.juntar(p);
        self.enviar_malhas();
        id
    }

    /// Recompila os shaders do disco (só em desenvolvimento).
    pub fn recarregar_shaders(&mut self) {
        self.pipes = montar(&self.gpu, &self.l0, &self.l1, &self.l2, self.hdr, self.formato);
        self.fachos = None;
    }

    pub fn tamanho(&mut self, w: u32, h: u32, escala: f32) {
        if (w, h, escala) != (self.w, self.h, self.escala) && w > 0 && h > 0 {
            (self.w, self.h, self.escala) = (w, h, escala);
            self.alvos = alvos(&self.gpu, &self.l1, &self.l2, &self.sombra, &self.nada, &self.nada_prof, self.hdr, w, h, escala);
            self.quadro = 0;
        }
    }

    /// Esquece a história da suavização (troca brusca de câmera).
    pub fn cortar(&mut self) {
        self.quadro = 0;
    }

    pub fn terreno(&mut self, t: &Terreno) {
        assert_eq!((t.altura.len(), t.mascara.len()), ((t.n * t.n) as usize, (t.m * t.m) as usize));
        self.lado = t.lado;
        // Mundo seco: baixo o bastante para nada ficar molhado, sem perder a precisão da conta.
        self.agua_y = t.agua_y.max(-1e4);
        // O relevo de chão mora na altura; o dos outros materiais, numa fresta que é quase sempre 1. O desconto
        // iguala os dois na disputa de quem aparece por cima.
        self.camadas = std::array::from_fn(|k| {
            let c = &t.camadas[k / 2];
            c.tons[k % 2].extend(if k % 2 == 0 { c.mat as u8 as f32 } else if c.mat.de_chao() { 0.0 } else { 0.45 })
        });
        self.lajes.clear();
        self.agua = (!t.agua_i.is_empty()).then(|| (self.gpu.buffer_com("agua", cast_slice(&t.agua), Uso::VERTEX), self.gpu.buffer_com("agua_i", cast_slice(&t.agua_i), Uso::INDEX), t.agua_i.len() as u32, t.agua[0][3..5] == [0.0; 2]));
        if t.n == 0 {
            return;
        }
        self.altura = self.gpu.textura("altura", t.n, t.n, Fmt::R32Float, cast_slice(&t.altura));
        self.mascara = self.gpu.textura("mascara", t.m, t.m, Fmt::Rgba8Unorm, t.mascara.as_flattened());
        // Triângulos em ladrilhos de 8x8 para aproveitar a memória de vértices da placa, juntos em
        // lajes de 32x32, que são descartadas quando ficam fora da tela.
        let c = t.n - 1;
        let mut i: Vec<u32> = Vec::with_capacity((c * c * 6) as usize);
        for lz in (0..c).step_by(32) {
            for lx in (0..c).step_by(32) {
                let ini = i.len() as u32;
                let (fz, fx) = ((lz + 32).min(c), (lx + 32).min(c));
                for bz in (lz..fz).step_by(8) {
                    for bx in (lx..fx).step_by(8) {
                        for z in bz..(bz + 8).min(fz) {
                            for x in bx..(bx + 8).min(fx) {
                                let a = z * t.n + x;
                                let (b, d, e) = (a + 1, a + t.n, a + t.n + 1);
                                // Alterna a diagonal para o relevo não ganhar listras.
                                if (x + z) % 2 == 0 { i.extend([a, d, e, a, e, b]) } else { i.extend([a, d, b, b, d, e]) }
                            }
                        }
                    }
                }
                let ponto = |x: u32, z: u32| Vec3::new((x as f32 / c as f32 - 0.5) * t.lado, t.altura[(z * t.n + x) as usize], (z as f32 / c as f32 - 0.5) * t.lado);
                let meio = ponto((lx + fx) / 2, (lz + fz) / 2);
                let raio = (lz..=fz).flat_map(|z| (lx..=fx).map(move |x| (x, z))).map(|(x, z)| ponto(x, z).distance(meio)).fold(0.0, f32::max);
                self.lajes.push((meio, raio, ini..i.len() as u32));
            }
        }
        self.b_chao_i = self.gpu.buffer_com("chao", cast_slice(&i), Uso::INDEX);
        self.refazer_g0();
    }

    /// Troca a máscara do chão (mesmo tamanho).
    pub fn mascara(&mut self, m: &[[u8; 4]]) {
        self.gpu.escrever(&self.mascara, m.as_flattened());
    }

    fn refazer_g0(&mut self) {
        self.g0 = self.g0_com(&self.b_quadro);
    }
    fn g0_com(&self, quadro: &wgpu::Buffer) -> wgpu::BindGroup {
        grupo0(&self.gpu, &self.l0, quadro, &self.smp, [&self.texturas[0], &self.texturas[1]], &self.b_fichas, &self.ruido, &self.b_luzes, &self.b_grade, &self.b_ossos, &self.altura, &self.mascara)
    }

    /// Define os tipos de planta (malha, faz sombra) e onde cada planta está.
    pub fn plantar(&mut self, tipos: Vec<(crate::malhas::Id, bool)>, plantas: &[Planta]) {
        let mut por: std::collections::BTreeMap<(i32, i32), Vec<Planta>> = Default::default();
        for p in plantas {
            por.entry(((p.p.x / 6.0).floor() as i32, (p.p.z / 6.0).floor() as i32)).or_default().push(*p);
        }
        self.canteiros = por
            .into_values()
            .map(|mut l| {
                l.sort_by_key(|p| p.tipo);
                let centro = l.iter().map(|p| p.p).sum::<Vec3>() / l.len() as f32;
                let raio = l.iter().map(|p| p.p.distance(centro) + self.reserva.de(tipos[p.tipo as usize].0).raio * p.escala * 1.6).fold(0.0, f32::max);
                Canteiro { centro, raio, plantas: l }
            })
            .collect();
        self.tipos = tipos;
        self.parada.sol = Vec3::ZERO;
    }

    /// Qual das versões simplificadas usar para uma peça.
    pub fn versao(&self, c: &Camera, centro: Vec3, raio: f32, escala: f32, cl: &Clima) -> usize {
        // Árvore é alta e fina: a esfera dela encosta na câmera sem o tronco estar perto.
        let d = if raio > 6.0 { Vec2::new(centro.x - c.olho.x, centro.z - c.olho.z).length() - raio * 0.35 } else { centro.distance(c.olho) - raio }.max(1.0);
        let foco = c.foco.unwrap_or(c.olho.distance(c.alvo));
        let fora = |z: f32| (((z - foco) / z).abs() * FOCO.y - FOCO.x).clamp(0.0, 1.0);
        // Erro aceito em pixels da tela: um pixel interno, mais um pouco do que o foco já borra.
        let aceita = 1.0 / self.escala + 0.30 * fora(d).min(fora(d + raio * 2.0)) * FOCO.z * c.desfoque * self.h as f32 / 1080.0;
        // Dentro da neblina sobra só o vulto; na árvore, que é enorme, o recorte ainda aparece.
        let nevoa = if raio > 6.0 { 0.6 } else { 1.0 } * ((Vec2::new(centro.x, centro.z).distance(self.centro) - cl.neblina_de) / (cl.neblina_ate - cl.neblina_de)).clamp(0.0, 1.0) * ((d / c.olho.distance(c.alvo) - 0.75) / 0.55).clamp(0.0, 1.0);
        lod(self.h as f32 / (2.0 * (c.fov.to_radians() * 0.5).tan()) / d, escala, aceita * (1.0 + 4.0 * nevoa))
    }

    /// Onde cada corpo estava no quadro anterior: sem isso, o que gira ou balança sai serrilhado. A cópia de número n
    /// de uma malha é a mesma de antes, a não ser que esteja longe demais: aí é outra que entrou ou saiu da lista.
    fn rastrear(&mut self, corpos: &[Corpo]) -> Vec<Affine3A> {
        let mut copias = vec![0u32; self.reserva.info.len()];
        let mut hoje = HashMap::with_capacity(corpos.len());
        let r = corpos
            .iter()
            .map(|b| {
                let n = &mut copias[b.malha.0 as usize];
                *n += 1;
                hoje.insert((b.malha.0, *n), b.m);
                if b.ossos.is_some() {
                    return b.ant;
                }
                self.rastro.get(&(b.malha.0, *n)).copied().filter(|a| a.translation.distance(b.m.translation) < 1.0).unwrap_or(b.m)
            })
            .collect();
        self.rastro = hoje;
        r
    }

    /// Desenha a cena em `saida`. `depois` recebe o mesmo alvo para pintar a interface por cima.
    pub fn desenhar(&mut self, c: &Cena, saida: &wgpu::TextureView, depois: impl FnOnce(&Gpu, &mut wgpu::CommandEncoder, &wgpu::TextureView)) {
        self.retratos_ate = self.retratos_ate.saturating_sub(1);
        if self.retratos_ate == 0 {
            self.retratos = None;
        }
        let (wi, hi) = (self.alvos.cor.w, self.alvos.cor.h);
        let aspecto = self.w as f32 / self.h as f32;
        let (vista, proj) = (c.camera.vista(), c.camera.projecao(aspecto));
        let vp_limpa = proj * vista;
        if self.quadro == 0 {
            self.vp_ant = vp_limpa;
        }
        let tremor = Vec2::new(halton(self.quadro % 16 + 1, 2) - 0.5, halton(self.quadro % 16 + 1, 3) - 0.5);
        let vp = Mat4::from_translation(Vec3::new(2.0 * tremor.x / wi as f32, -2.0 * tremor.y / hi as f32, 0.0)) * vp_limpa;
        let cl = &facho::sem_cor(&c.clima);
        self.centro = c.centro;
        let esferas: Vec<(Vec3, f32)> = c
            .corpos
            .iter()
            .map(|b| {
                let info = self.reserva.de(b.malha);
                // Osso move vértice para longe da pose de repouso: folga no raio.
                (b.m.transform_point3(info.centro), info.raio * escala_de(&b.m) * if b.ossos.is_some() { 1.6 } else { 1.0 })
            })
            .collect();
        let (parado, faixas, anda) = self.parada.conferir(c, &esferas);
        let luz_vp = if c.vazia { luz_do_sol(vista_do_sol(cl.sol, Vec3::new(c.centro.x, c.piso, c.centro.y), c.area), Vec3::ZERO, c.area) } else { self.parada.luz() };
        let com_sol = cl.sol_cor != Vec3::ZERO;
        let ty = (c.camera.fov.to_radians() * 0.5).tan();
        let mut empurra = [Vec4::ZERO; 16];
        let n_emp = c.empurra.len().min(16);
        empurra[..n_emp].copy_from_slice(&c.empurra[..n_emp]);
        let foco = c.camera.foco.unwrap_or(c.camera.olho.distance(c.camera.alvo));
        let v4 = |a: Vec3, w: f32| a.extend(w);
        // Grade de lâmpadas: lado de um quadrado e o primeiro deles.
        let lado = c.area * 1.5 / GRADE as f32;
        let canto = (c.centro / lado).floor() - (GRADE / 2) as f32;
        let q = Quadro {
            vp,
            vp_limpa,
            vp_ant: self.vp_ant,
            luz_vp,
            eixos: c.camera.eixos(aspecto).map(|e| v4(e, 0.0)),
            olho: v4(c.camera.olho, c.t),
            sol_dir: v4(cl.sol, cl.maciez),
            sol_cor: v4(cl.sol_cor, cl.folhagem),
            ceu: v4(cl.ceu, cl.noite),
            chao: v4(cl.chao, c.dt),
            neblina: v4(cl.neblina, cl.neblina_dist),
            neblina2: Vec4::new(cl.neblina_de, cl.neblina_ate, cl.neblina_alt, cl.neblina_max),
            halo: v4(cl.halo, cl.raios),
            tela: Vec4::new(wi as f32, hi as f32, 1.0 / wi as f32, 1.0 / hi as f32),
            saida: Vec4::new(self.w as f32, self.h as f32, 1.0 / self.w as f32, 1.0 / self.h as f32),
            lente: Vec4::new(ty * aspecto, ty, c.camera.perto, c.camera.longe),
            foco: Vec4::new(foco, FOCO.x, FOCO.y, FOCO.z * c.camera.desfoque),
            vento: Vec4::new(c.vento.x, c.vento.y, c.vento_forca, self.quadro as f32),
            mapa: Vec4::new(self.lado, c.area, c.area / SOMBRA_PX as f32, n_emp as f32),
            tom1: Vec4::new(cl.exposicao, cl.contraste, cl.saturacao, cl.vinheta),
            tom2: v4(cl.sombra_cor, cl.sombra_forca),
            tom3: v4(cl.luz_cor, cl.estouro),
            tremor: Vec4::new(tremor.x, tremor.y, c.camera.olho.distance(c.camera.alvo), 0.0),
            centro: Vec4::new(c.centro.x, c.centro.y, c.piso, self.agua_y),
            grade: Vec4::new(canto.x, canto.y, lado, if self.agua.as_ref().is_some_and(|a| a.3) { 1.0 } else { 0.0 }),
            anda: v4(anda, if self.lajes.is_empty() { 1.0 } else { 0.0 }),
            zenite: v4(cl.zenite, cl.ceu_aberto),
            agua_rasa: v4(cl.agua_rasa, cl.nuvens),
            agua_funda: v4(cl.agua_funda, cl.onda),
            ondas: crate::agua::ondas(cl.onda, c.t),
            camadas: self.camadas,
            empurra,
        };
        let fila = &self.gpu.fila;
        fila.write_buffer(&self.b_quadro, 0, bytemuck::bytes_of(&q));

        // ---------- luzes ----------
        let mut luzes: Vec<&Lampada> = c.lampadas.iter().filter(|l| l.cor.max_element() > 0.003 && (Vec2::new(l.p.x, l.p.z) - c.centro).abs().max_element() - l.raio < c.area * 0.75).collect();
        luzes.sort_by(|a, b| (b.cor.max_element() * b.raio).total_cmp(&(a.cor.max_element() * a.raio)));
        luzes.truncate(MAX_LUZES);
        // Cada quadrado guarda as 8 luzes que mais pesam nele, da mais forte para a mais fraca.
        let mut grade = vec![[255u8; 8]; (GRADE * GRADE) as usize];
        let mut peso = vec![[0f32; 8]; grade.len()];
        for (k, l) in luzes.iter().enumerate() {
            let (p, r) = (Vec2::new(l.p.x, l.p.z) / lado - canto, l.raio / lado);
            let cel = |v: f32| (v.floor() as i32).clamp(0, GRADE - 1);
            let longe = |c: i32, v: f32| ((c as f32 + 0.5 - v).abs() - 0.5).max(0.0) * lado;
            for z in cel(p.y - r)..=cel(p.y + r) {
                for x in cel(p.x - r)..=cel(p.x + r) {
                    let d2 = longe(x, p.x).powi(2) + longe(z, p.y).powi(2);
                    let p = l.cor.max_element() * (1.0 - d2 / (l.raio * l.raio)).max(0.0).powi(2) / (0.35 + d2);
                    let i = (z * GRADE + x) as usize;
                    if let Some(v) = peso[i].iter().position(|v| p > *v) {
                        peso[i].copy_within(v..7, v + 1);
                        grade[i].copy_within(v..7, v + 1);
                        (peso[i][v], grade[i][v]) = (p, k as u8);
                    }
                }
            }
        }
        let gl: Vec<[f32; 8]> = luzes.iter().map(|l| [l.p.x, l.p.y, l.p.z, l.raio, l.cor.x, l.cor.y, l.cor.z, 0.0]).collect();
        fila.write_buffer(&self.b_luzes, 0, cast_slice(&gl));
        fila.write_buffer(&self.b_grade, 0, grade.as_flattened());

        // ---------- corpos ----------
        let antes = self.rastrear(&c.corpos);
        let campo = Campo::novo(vp_limpa);
        let acesos = facho::escolher(&c.fachos, &campo, &mut self.vagas);
        let mut tapam: [Vec<(u32, u8, u32)>; facho::MAX_SOMBRAS] = Default::default();
        let px = self.h as f32 / (2.0 * ty);
        let mut cont = Contagem::default();
        let mut inst: Vec<Inst> = Vec::with_capacity(c.corpos.len() * 2);
        let mut visto: Vec<(f32, (u32, u8, u32))> = vec![];
        let mut escuro: Vec<(u32, u8, u32)> = vec![];
        let mut fixo: Vec<(u32, u8, u32)> = vec![];
        let mut sujos: Vec<[f32; 4]> = vec![];
        for (k, b) in c.corpos.iter().enumerate() {
            let info = self.reserva.de(b.malha);
            let esc = escala_de(&b.m);
            let (centro, raio) = esferas[k];
            // Invisível ainda pode fazer sombra: é o caso da árvore que sai da frente da câmera.
            if b.opacidade > 0.01 && campo.ve(centro, raio) && (b.ossos.is_some() || campo.ve_caixa(&b.m, info.centro, info.meia)) {
                let nivel = self.versao(&c.camera, centro, raio, esc, cl) as u8;
                visto.push((centro.distance(c.camera.olho) - raio.min(3.0), (b.malha.0, nivel, k as u32)));
            }
            let na_faixa = |f: &[f32; 4]| toca(&luz_vp, c.area, esferas[k], *f);
            if b.sombra && com_sol && if parado[k] { faixas.iter().any(na_faixa) } else { na_faixa(&MAPA_TODO) } {
                // Coisa grande projeta sombra de longe, já borrada: meia dúzia de texels de erro não aparece.
                let item = (b.malha.0, lod(SOMBRA_PX as f32 / c.area, esc, if raio > 4.0 { 6.0 } else { 1.1 }) as u8, k as u32);
                if parado[k] {
                    fixo.push(item);
                } else {
                    escuro.push(item);
                    let (p, l) = (luz_vp.transform_point3(centro), raio * 2.4 / c.area);
                    sujos.push([p.x, p.y, l, l]);
                }
            }
            for f in acesos.iter().filter(|f| b.sombra && f.campo.ve(centro, raio)) {
                if let Some(m) = f.mapa {
                    tapam[m].push((b.malha.0, lod(f.pontos(centro.distance(f.f.p) - raio), esc, 1.5) as u8, k as u32));
                }
            }
        }
        // Do mais perto para o mais longe: o que fica escondido atrás não chega a ser pintado.
        visto.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // Na sombra nada é pintado: o que vale é juntar as cópias num desenho só.
        escuro.sort_unstable();
        fixo.sort_unstable();
        let mut montar_lista = |l: Vec<(u32, u8, u32)>, tri: &mut u32| -> Vec<Desenho> {
            let mut s: Vec<Desenho> = vec![];
            let mut chave = (u32::MAX, 0);
            for (m, nivel, k) in l {
                let b = &c.corpos[k as usize];
                let f = self.reserva.info[m as usize].lods[nivel as usize];
                let i = inst.len() as u32;
                let (o, n) = b.ossos.unwrap_or((0, 0));
                inst.push(Inst { m: linhas(&b.m), ant: linhas(&antes[k as usize]), tinta: b.tinta.extend(b.opacidade), k: Vec4::new(b.aceso, b.erguido, b.realce, if b.muda { 1.0 } else { -b.viva.max(0.0) }), osso: [o, n, 0, 0] });
                *tri += f.n / 3;
                if chave == (m, nivel) {
                    s.last_mut().unwrap().copias.end = i + 1;
                } else {
                    chave = (m, nivel);
                    s.push(Desenho { ini: f.ini, n: f.n, base: f.base, copias: i..i + 1 });
                }
            }
            s
        };
        let solidos = montar_lista(visto.into_iter().map(|v| v.1).collect(), &mut cont.triangulos);
        let sombras = montar_lista(escuro, &mut cont.triangulos_sombra);
        let fixas = montar_lista(fixo, &mut cont.triangulos_sombra);
        let tapam = tapam.map(|mut l| {
            l.sort_unstable();
            montar_lista(l, &mut cont.triangulos_sombra)
        });

        // ---------- mato ----------
        let nt = self.tipos.len();
        let mut mato: Vec<Vec<[f32; 8]>> = vec![vec![]; nt * 4];
        let mut mato_s: Vec<Vec<[f32; 8]>> = vec![vec![]; nt];
        for k in self.canteiros.iter().filter(|_| !c.vazia) {
            let visivel = campo.ve(k.centro, k.raio);
            let na_sombra = faixas.iter().any(|f| toca(&luz_vp, c.area, (k.centro, k.raio), *f));
            if !visivel && !na_sombra {
                continue;
            }
            let pxu = px / (k.centro.distance(c.camera.olho) - k.raio * 0.5).max(1.0);
            let ficam = (pxu / MATO_CHEIO).min(1.0).powi(4);
            for (i, p) in k.plantas.iter().enumerate() {
                let mut d = [p.p.x, p.p.y, p.p.z, p.escala, p.cor.x, p.cor.y, p.cor.z, p.giro];
                if na_sombra && self.tipos[p.tipo as usize].1 {
                    mato_s[p.tipo as usize].push(d);
                }
                // A vez de sair é sempre a mesma e espalhada pelo canteiro; a planta encolhe antes de sumir e as que
                // ficam crescem um pouco.
                d[3] *= ((ficam * 1.25 - (i as f32 * 0.618_034).fract()) * 4.0).clamp(0.0, 1.0) * ficam.powf(-0.125);
                if visivel && d[3] > 0.0 {
                    mato[p.tipo as usize * 4 + lod(pxu, p.escala, 1.0)].push(d);
                }
            }
        }
        let mut copias: Vec<[f32; 8]> = vec![];
        let mut lista = |g: Vec<Vec<[f32; 8]>>, qual: &dyn Fn(usize) -> (usize, usize), tri: &mut u32| -> Vec<Desenho> {
            let mut s = vec![];
            for (k, l) in g.into_iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                let (t, n) = qual(k);
                let f = self.reserva.de(self.tipos[t].0).lods[n];
                let i = copias.len() as u32;
                *tri += f.n / 3 * l.len() as u32;
                copias.extend_from_slice(&l);
                s.push(Desenho { ini: f.ini, n: f.n, base: f.base, copias: i..copias.len() as u32 });
            }
            s
        };
        let matos = lista(mato, &|k| (k / 4, k % 4), &mut cont.triangulos);
        cont.plantas = matos.iter().map(|d| d.copias.len() as u32).sum();
        let matos_s = lista(mato_s, &|k| (k, 2), &mut cont.triangulos_sombra);
        let mut matos_f: [Vec<Desenho>; facho::MAX_SOMBRAS] = Default::default();
        for f in acesos.iter().filter(|_| !c.vazia) {
            let Some(m) = f.mapa else { continue };
            let mut l = vec![vec![]; nt];
            for p in self.canteiros.iter().filter(|k| f.campo.ve(k.centro, k.raio)).flat_map(|k| &k.plantas).filter(|p| self.tipos[p.tipo as usize].1) {
                l[p.tipo as usize].push([p.p.x, p.p.y, p.p.z, p.escala, p.cor.x, p.cor.y, p.cor.z, p.giro]);
            }
            matos_f[m] = lista(l, &|k| (k, 2), &mut cont.triangulos_sombra);
        }

        // ---------- marcas e partículas ----------
        let marcas: Vec<[Vec4; 3]> = c
            .marcas
            .iter()
            .map(|m| {
                let mut giro = 0.0;
                let (p, raio, cor, tipo, par) = match *m {
                    Marca::Anel { p, raio, tracos, cor } => (p, raio, cor, 0.0, tracos),
                    Marca::Alcance { p, raio, cor } => (p, raio, cor, 1.0, 0.0),
                    Marca::Sombra { p, raio, cor } => (p, raio, cor, 2.0, 0.0),
                    Marca::Onda { p, raio, f, cor } => (p, raio, cor, 3.0, f),
                    Marca::Leque { p, raio, rumo, abre, cor } => {
                        giro = (-rumo.y).atan2(rumo.x);
                        (p, raio, cor, 4.0, (abre * 0.5).to_radians())
                    }
                };
                [Vec4::new(p.x, p.y, raio, giro), cor, Vec4::new(tipo, par, c.t, 0.0)]
            })
            .collect();
        let mut parts: Vec<&Particula> = c.particulas.iter().filter(|p| campo.ve(p.p, p.tam * 1.5)).collect();
        // De trás para a frente.
        parts.sort_by(|a, b| b.p.distance_squared(c.camera.olho).total_cmp(&a.p.distance_squared(c.camera.olho)));
        let pg: Vec<[Vec4; 4]> = parts.iter().map(|p| [p.p.extend(p.tam), p.cor.max(Vec4::new(0.01, 0.01, 0.01, 0.0)), Vec4::new(p.tipo as u8 as f32, p.semente, p.luz.map_or(-1.0, |l| l.max(0.0)), 0.0), Vec4::new(p.giro, p.estica, 0.0, 0.0)]).collect();

        let ossos: Vec<[Vec4; 3]> = c.ossos.iter().map(linhas).collect();
        let mut novo_osso = false;
        for (b, d, nome, uso) in [
            (&mut self.b_inst, cast_slice::<_, u8>(&inst), "copias", Uso::VERTEX),
            (&mut self.b_mato, cast_slice(&copias), "mato", Uso::VERTEX),
            (&mut self.b_marca, cast_slice(&marcas), "marcas", Uso::VERTEX),
            (&mut self.b_part, cast_slice(&pg), "particulas", Uso::VERTEX),
            (&mut self.b_ossos, cast_slice(&ossos), "ossos", Uso::STORAGE),
        ] {
            if d.len() as u64 > b.size() {
                *b = self.gpu.buffer(nome, (d.len() as u64).next_power_of_two(), uso);
                novo_osso |= nome == "ossos";
            }
            if !d.is_empty() {
                self.gpu.fila.write_buffer(b, 0, d);
            }
        }
        if novo_osso {
            self.refazer_g0();
        }
        let muda_cor = cl.cor_no_escuro < 1.0;
        if self.fachos.is_none() && (muda_cor || !c.fachos.is_empty()) {
            self.fachos = Some(Fachos::novo(&self.gpu, [&self.l0, &self.l1, &self.l2], self.hdr, self.b_quadro.size()));
        }
        // O olho leva um instante para se acostumar com o facho que chega, e outro para se desacostumar.
        let forte = acesos.iter().map(|a| a.f.cor.max_element()).fold(0.0, f32::max);
        self.costume += (1.0 - (-forte).exp() - self.costume) * if self.quadro == 0 { 1.0 } else { 1.0 - (-6.0 * c.dt).exp() };

        // ---------- desenhar ----------
        let par = (self.quadro % 2) as usize;
        let a = &self.alvos;
        let fx = self.fachos.as_ref().filter(|_| muda_cor || !acesos.is_empty());
        // A gota engrossa ao trocar de versão: a dela vale desde que haja facho aceso, mesmo fora da vista, e até o olho se
        // desacostumar.
        let fx_part = self.fachos.as_ref().filter(|_| fx.is_some() || self.costume > 0.01 || c.fachos.iter().any(|f| f.cor.max_element() > 0.003));
        let mut e = self.gpu.dev.create_command_encoder(&Default::default());
        self.relogio.comecar();
        let sombrear = |p: &mut wgpu::RenderPass, g0: &wgpu::BindGroup, corpos: &[Desenho], mato: &[Desenho]| {
            p.set_bind_group(0, g0, &[]);
            p.set_vertex_buffer(0, self.b_vert.slice(..));
            p.set_index_buffer(self.b_ind.slice(..), wgpu::IndexFormat::Uint32);
            for (pipe, buf, l) in [(&self.pipes.sombra, &self.b_inst, corpos), (&self.pipes.sombra_mato, &self.b_mato, mato)] {
                p.set_pipeline(pipe);
                p.set_vertex_buffer(1, buf.slice(..));
                for d in l {
                    p.draw_indexed(d.ini..d.ini + d.n, d.base, d.copias.clone());
                }
            }
        };
        let refaz = !faixas.is_empty() || anda != Vec3::ZERO;
        if refaz {
            let novo = usize::from(anda != Vec3::ZERO);
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sombra parada"),
                depth_stencil_attachment: Some(prof(&self.parada.mapas[novo].0.v)),
                timestamp_writes: self.relogio.marca("sombra parada"),
                ..Default::default()
            });
            if novo == 1 {
                p.set_pipeline(&self.pipes.anda);
                p.set_bind_group(0, &self.g0, &[]);
                p.set_bind_group(1, &self.parada.mapas[0].1, &[]);
                p.draw(0..3, 0..1);
            }
            for [x, y, lx, ly] in faixas {
                let px = |v: f32| (v * SOMBRA_PX as f32 / 2.0).round() as u32;
                p.set_scissor_rect(px(1.0 + x - lx), px(1.0 - y - ly), px(lx * 2.0), px(ly * 2.0));
                sombrear(&mut p, &self.g0, &fixas, &matos_s);
            }
            drop(p);
            self.parada.mapas.rotate_left(novo);
        }
        if com_sol {
            let load = if c.vazia { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load };
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sombra"),
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &self.sombra.v, depth_ops: Some(wgpu::Operations { load, store: wgpu::StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: self.relogio.marca("sombra"),
                ..Default::default()
            });
            if c.vazia {
                // Um retrato usa o mesmo mapa: o mundo precisa dele inteiro de volta.
                sujos = vec![MAPA_TODO];
            } else {
                let velhos = if refaz { vec![MAPA_TODO] } else { std::mem::take(&mut self.parada.sujos) };
                self.gpu.fila.write_buffer(&self.parada.b_sujos, 0, cast_slice(&velhos));
                p.set_pipeline(&self.pipes.volta);
                p.set_bind_group(0, &self.g0, &[]);
                p.set_bind_group(1, &self.parada.mapas[0].1, &[]);
                p.set_vertex_buffer(0, self.parada.b_sujos.slice(..));
                p.draw(0..4, 0..velhos.len() as u32);
                if sujos.len() > SUJOS || sujos.iter().map(|s| s[2] * s[3]).sum::<f32>() > 1.0 {
                    sujos = vec![MAPA_TODO];
                }
            }
            sombrear(&mut p, &self.g0, &sombras, &[]);
            self.parada.sujos = sujos;
        }
        if let Some(fx) = fx_part {
            fx.enviar(&self.gpu, &acesos, cl.cor_no_escuro, self.costume, if self.agua.is_some() { self.agua_y } else { -1e4 });
            for f in &acesos {
                let Some(m) = f.mapa else { continue };
                self.gpu.fila.write_buffer(&fx.quadros[m], 0, bytemuck::bytes_of(&Quadro { vp: f.vp, luz_vp: f.vp, ..q }));
                let g0 = self.g0_com(&fx.quadros[m]);
                let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("facho"), depth_stencil_attachment: Some(prof(&fx.mapas[m])), timestamp_writes: self.relogio.marca("facho"), ..Default::default() });
                sombrear(&mut p, &g0, &tapam[m], &matos_f[m]);
                // Morro também tapa.
                p.set_pipeline(&fx.chao);
                p.set_index_buffer(self.b_chao_i.slice(..), wgpu::IndexFormat::Uint32);
                for (_, _, l) in self.lajes.iter().filter(|(meio, raio, _)| !c.vazia && f.campo.ve(*meio, *raio)) {
                    p.draw_indexed(l.clone(), 0, 0..1);
                }
            }
        }
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ponto"),
                color_attachments: &[&a.ponto[0], &a.ponto[1], &a.ponto[2], &a.vel].map(|x| pinta(&x.v, false)),
                depth_stencil_attachment: Some(prof(&a.prof.v)),
                timestamp_writes: self.relogio.marca("ponto"),
                ..Default::default()
            });
            p.set_bind_group(0, &self.g0, &[]);
            p.set_bind_group(1, &a.g1[par], &[]);
            p.set_vertex_buffer(0, self.b_vert.slice(..));
            p.set_index_buffer(self.b_ind.slice(..), wgpu::IndexFormat::Uint32);
            for (pipe, buf, l) in [(&self.pipes.solido, &self.b_inst, &solidos), (&self.pipes.mato, &self.b_mato, &matos)] {
                p.set_pipeline(pipe);
                p.set_vertex_buffer(1, buf.slice(..));
                for d in l {
                    p.draw_indexed(d.ini..d.ini + d.n, d.base, d.copias.clone());
                }
                cont.desenhos += l.len() as u32;
            }
            if !c.vazia && !self.lajes.is_empty() {
                p.set_pipeline(&self.pipes.chao);
                p.set_index_buffer(self.b_chao_i.slice(..), wgpu::IndexFormat::Uint32);
                for (_, _, l) in self.lajes.iter().filter(|(meio, raio, _)| campo.ve(*meio, *raio)) {
                    p.draw_indexed(l.clone(), 0, 0..1);
                    cont.triangulos += l.len() as u32 / 3;
                }
            }
            if !c.vazia {
                p.set_pipeline(&self.pipes.fundo);
                p.draw(0..3, 0..1);
            }
        }
        let passe_de = |e: &mut wgpu::CommandEncoder, g1: usize, nome: &'static str, pipe: &wgpu::RenderPipeline, g2: &wgpu::BindGroup, v: &wgpu::TextureView, soma: bool| {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some(nome), color_attachments: &[pinta(v, soma)], timestamp_writes: self.relogio.marca(nome), ..Default::default() });
            p.set_pipeline(pipe);
            p.set_bind_group(0, &self.g0, &[]);
            p.set_bind_group(1, &a.g1[g1], &[]);
            p.set_bind_group(2, g2, &[]);
            if let Some(fx) = fx {
                p.set_bind_group(3, &fx.grupo, &[]);
            }
            p.draw(0..3, 0..1);
        };
        // O canto lê a própria história; a luz e a água leem o que ele acabou de escrever.
        passe_de(&mut e, par, "canto", &self.pipes.canto, &a.g_canto, &a.canto[1 - par].v, false);
        passe_de(&mut e, 1 - par, "luz", fx.map_or(&self.pipes.luz, |f| &f.luz), &a.g_luz, &a.cor.v, false);
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("transparente"),
                color_attachments: &[pinta(&a.cor.v, true)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &a.prof.v, depth_ops: None, stencil_ops: None }),
                timestamp_writes: self.relogio.marca("transparente"),
                ..Default::default()
            });
            p.set_bind_group(0, &self.g0, &[]);
            p.set_bind_group(1, &a.g1[1 - par], &[]);
            p.set_bind_group(2, &a.g_agua[par], &[]);
            if let Some(fx) = fx_part {
                p.set_bind_group(3, &fx.grupo, &[]);
            }
            if let Some((v, i, n, _)) = self.agua.as_ref().filter(|_| !c.vazia) {
                p.set_pipeline(fx.map_or(&self.pipes.agua, |f| &f.agua));
                p.set_vertex_buffer(0, v.slice(..));
                p.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                p.draw_indexed(0..*n, 0, 0..1);
            }
            for (pipe, buf, vs, n) in [(&self.pipes.marca, &self.b_marca, 864, marcas.len()), (fx_part.map_or(&self.pipes.part, |f| &f.part), &self.b_part, 6, pg.len())] {
                if n > 0 {
                    p.set_pipeline(pipe);
                    p.set_vertex_buffer(0, buf.slice(..));
                    p.draw(0..vs, 0..n as u32);
                }
            }
        }
        if let Some(fx) = fx.filter(|_| !acesos.is_empty() && !pg.is_empty()) {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gotas no facho"),
                color_attachments: &[pinta(&a.vel.v, true)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &a.prof.v, depth_ops: None, stencil_ops: None }),
                timestamp_writes: self.relogio.marca("transparente"),
                ..Default::default()
            });
            p.set_pipeline(&fx.sem_media);
            for (k, g) in [&self.g0, &a.g1[1 - par], &a.g_agua[par], &fx.grupo].into_iter().enumerate() {
                p.set_bind_group(k as u32, g, &[]);
            }
            p.set_vertex_buffer(0, self.b_part.slice(..));
            p.draw(0..6, 0..pg.len() as u32);
        }
        if let Some(fx) = fx.filter(|_| acesos.iter().any(|f| f.f.ar > 0.0)) {
            let (ar, g_ar) = a.ar.get_or_init(|| facho::alvo_do_ar(&self.gpu, &self.l2, &self.nada, &a.prof));
            passe_de(&mut e, par, "ar", &fx.ar, &a.g_canto, &ar.v, false);
            passe_de(&mut e, par, "ar", &fx.ar_soma, g_ar, &a.cor.v, true);
        }
        let mut passe = |nome, pipe, g2, v, soma| passe_de(&mut e, par, nome, pipe, g2, v, soma);
        passe("taa", &self.pipes.taa, &a.g_taa[par], &a.hist[1 - par].v, false);
        passe("meia", &self.pipes.meia, &a.g_meia[par], &a.meia.v, false);
        // De longe o desfoque é menor que um pixel e estes três passes não fariam nada (fs_final sabe).
        if q.foco.w * self.h as f32 / 1080.0 > 1.0 {
            passe("ladrilho", &self.pipes.ladrilho, &a.g_ladrilho, &a.ladrilho.v, false);
            passe("ladrilho", &self.pipes.vizinho, &a.g_vizinho, &a.vizinho.v, false);
            passe("borrao", &self.pipes.borrao, &a.g_borrao, &a.borrao.v, false);
        }
        for (k, g) in a.g_desce.iter().enumerate() {
            passe("brilho", &self.pipes.desce, g, &a.brilho[k].v, false);
        }
        for (k, g) in a.g_sobe.iter().enumerate().rev() {
            passe("brilho", &self.pipes.sobe, g, &a.brilho[k].v, true);
        }
        passe("fim", &self.pipes.fim, &a.g_fim[par], saida, false);
        depois(&self.gpu, &mut e, saida);
        self.relogio.fechar(&mut e);
        self.gpu.fila.submit([e.finish()]);
        self.relogio.pedir();
        self.vp_ant = vp_limpa;
        self.quadro += 1;
        self.contagem = cont;
    }

    /// Listas de cor e de relevo dos materiais, para a interface usar os mesmos panos.
    pub fn texturas(&self) -> [&wgpu::TextureView; 2] {
        [&self.texturas[0], &self.texturas[1]]
    }

    /// Retrato pronto para a interface: borda lisa e cor já multiplicada pela opacidade, como
    /// `Tela::guardar_figura` pede. Com a mesma câmera, os passos de um movimento saem no mesmo tamanho.
    pub fn figura(&mut self, c: &Cena, lado: u32) -> Vec<u8> {
        let k = (1024 / lado).max(2);
        let (foto, n, k) = (self.retrato(c, lado * k), lado as usize, k as usize);
        let soma = |x: usize, y: usize, canal: usize| (0..k * k).map(|i| foto[((y * k + i / k) * n * k + x * k + i % k) * 4 + canal] as usize).sum::<usize>();
        (0..n * n * 4).into_par_iter().map(|i| (soma(i / 4 % n, i / 4 / n, i % 4) / (k * k)) as u8).collect()
    }

    /// Foto quadrada só dos corpos da cena, com fundo transparente. Peça `lado` maior que o uso e
    /// encolha: a borda sai serrilhada de propósito, porque a transparência vem da profundidade.
    pub fn retrato(&mut self, c: &Cena, lado: u32) -> Vec<u8> {
        // Alvos próprios: a tela grande não perde a história da suavização por causa de um retrato.
        let meus = match self.retratos.take() {
            Some((l, a)) if l == lado => a,
            _ => alvos(&self.gpu, &self.l1, &self.l2, &self.sombra, &self.nada, &self.nada_prof, self.hdr, lado, lado, 1.0),
        };
        let antes = (self.w, self.h, self.escala, self.quadro, self.vp_ant, self.costume, std::mem::take(&mut self.vagas), std::mem::take(&mut self.rastro));
        let grandes = std::mem::replace(&mut self.alvos, meus);
        (self.w, self.h, self.escala) = (lado, lado, 1.0);
        let mut c = c.clone();
        c.vazia = true;
        c.camera.desfoque = 0.0;
        (c.clima.estouro, c.clima.vinheta, c.clima.neblina_max, c.clima.raios, c.clima.folhagem) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut s = self.foto(&c, 1);
        let z = self.gpu.ler_pixels(&self.alvos.prof);
        for (p, z) in s.as_chunks_mut::<4>().0.iter_mut().zip(z.as_chunks::<4>().0) {
            if f32::from_le_bytes(*z) >= 1.0 {
                p.fill(0);
            }
        }
        self.retratos = Some((lado, std::mem::replace(&mut self.alvos, grandes)));
        self.retratos_ate = 180;
        (self.w, self.h, self.escala, self.quadro, self.vp_ant, self.costume, self.vagas, self.rastro) = antes;
        s
    }

    /// Desenha a cena fora da tela e devolve RGBA. `quadros` dá tempo para a suavização assentar.
    pub fn foto(&mut self, c: &Cena, quadros: u32) -> Vec<u8> {
        let alvo = self.gpu.alvo("foto", self.w, self.h, self.formato);
        self.cortar();
        for k in 0..quadros.max(1) {
            let mut c = c.clone();
            c.t += k as f32 * c.dt;
            self.desenhar(&c, &alvo.v, |_, _, _| {});
        }
        self.gpu.ler_pixels(&alvo)
    }
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}

/// Alvo de cor de um passe. `soma` mantém o que já estava pintado.
fn pinta(view: &wgpu::TextureView, soma: bool) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    let load = if soma { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) };
    Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })
}

fn prof(v: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment { view: v, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }
}

#[allow(clippy::too_many_arguments)]
fn grupo0(gpu: &Gpu, l: &wgpu::BindGroupLayout, quadro: &wgpu::Buffer, smp: &[wgpu::Sampler; 3], tex: [&wgpu::TextureView; 2], fichas: &wgpu::Buffer, ruido: &Alvo, luzes: &wgpu::Buffer, grade: &wgpu::Buffer, ossos: &wgpu::Buffer, altura: &Alvo, mascara: &Alvo) -> wgpu::BindGroup {
    use wgpu::BindingResource as R;
    gpu.grupo(
        l,
        &[
            quadro.as_entire_binding(),
            R::Sampler(&smp[0]),
            R::Sampler(&smp[1]),
            R::Sampler(&smp[2]),
            R::TextureView(tex[0]),
            R::TextureView(tex[1]),
            fichas.as_entire_binding(),
            R::TextureView(&ruido.v),
            luzes.as_entire_binding(),
            grade.as_entire_binding(),
            ossos.as_entire_binding(),
            R::TextureView(&altura.v),
            R::TextureView(&mascara.v),
        ],
    )
}

#[allow(clippy::too_many_arguments)]
fn alvos(gpu: &Gpu, l1: &wgpu::BindGroupLayout, l2: &wgpu::BindGroupLayout, sombra: &Alvo, nada: &Alvo, nada_prof: &Alvo, hdr: Fmt, w: u32, h: u32, escala: f32) -> Alvos {
    use wgpu::BindingResource as R;
    let (wi, hi) = (((w as f32 * escala) as u32).max(16), ((h as f32 * escala) as u32).max(16));
    let ponto = PONTO.map(|f| gpu.alvo("ponto", wi, hi, f));
    let cor = gpu.alvo("cor", wi, hi, hdr);
    let vel = gpu.alvo("vel", wi, hi, Fmt::Rg16Float);
    let prof = gpu.alvo("prof", wi, hi, Fmt::Depth32Float);
    let canto = [0, 1].map(|_| gpu.alvo("canto", wi / 2, hi / 2, Fmt::Rg8Unorm));
    let hist = [0, 1].map(|_| gpu.alvo("hist", w, h, Fmt::Rgba16Float));
    let meia = gpu.alvo("meia", w / 2, h / 2, Fmt::Rgba16Float);
    let borrao = gpu.alvo("borrao", w / 2, h / 2, Fmt::Rgba16Float);
    let [ladrilho, vizinho] = ["ladrilho", "vizinho"].map(|n| gpu.alvo(n, (w / 2).div_ceil(8), (h / 2).div_ceil(8), Fmt::R16Float));
    let brilho: Vec<Alvo> = (2..7).map(|k| gpu.alvo("brilho", w >> k, h >> k, hdr)).collect();
    let g = |a: &Alvo, b: &Alvo, c: &Alvo, d: &Alvo| gpu.grupo(l2, &[R::TextureView(&a.v), R::TextureView(&b.v), R::TextureView(&c.v), R::TextureView(&d.v)]);
    // Paridade p: canto[p] e hist[p] são os do quadro anterior; escreve-se em 1 - p.
    let g1 = [0, 1].map(|p| gpu.grupo(l1, &[R::TextureView(&sombra.v), R::TextureView(&canto[p].v)]));
    let g_canto = g(&vel, nada, nada, &prof);
    let g_luz = g(&ponto[0], &ponto[1], &ponto[2], &prof);
    let g_agua = [0, 1].map(|p| g(&hist[p], nada, nada, &prof));
    let g_taa = [0, 1].map(|p| g(&cor, &vel, &hist[p], &prof));
    let g_meia = [0, 1].map(|p| g(&hist[1 - p], nada, nada, nada_prof));
    let g_ladrilho = g(&meia, nada, nada, nada_prof);
    let g_vizinho = g(&ladrilho, nada, nada, nada_prof);
    let g_borrao = g(&meia, &vizinho, nada, nada_prof);
    let g_desce = (0..brilho.len()).map(|k| g(if k == 0 { &meia } else { &brilho[k - 1] }, nada, nada, nada_prof)).collect();
    let g_sobe = (0..brilho.len() - 1).map(|k| g(&brilho[k + 1], nada, nada, nada_prof)).collect();
    let g_fim = [0, 1].map(|p| g(&hist[1 - p], &borrao, &brilho[0], nada_prof));
    Alvos { ponto, cor, vel, prof, canto, hist, meia, ladrilho, vizinho, borrao, brilho, ar: OnceLock::new(), g1, g_canto, g_luz, g_agua, g_taa, g_meia, g_ladrilho, g_vizinho, g_borrao, g_desce, g_sobe, g_fim }
}

fn montar(gpu: &Gpu, l0: &wgpu::BindGroupLayout, l1: &wgpu::BindGroupLayout, l2: &wgpu::BindGroupLayout, hdr: Fmt, saida: Fmt) -> Pipes {
    let comum = include_str!("shaders/comum.wgsl");
    let solido = gpu.shader("solido", comum, include_str!("shaders/solido.wgsl"));
    let planta = gpu.shader("planta", comum, include_str!("shaders/planta.wgsl"));
    let chao = gpu.shader("chao", comum, include_str!("shaders/chao.wgsl"));
    let efeitos = gpu.shader("efeitos", comum, include_str!("shaders/efeitos.wgsl"));
    let pos = gpu.shader("pos", comum, include_str!("shaders/pos.wgsl"));
    let (p0, p1, p2) = (gpu.pipeline_layout(&[l0]), gpu.pipeline_layout(&[l0, l1]), gpu.pipeline_layout(&[l0, l1, l2]));
    let vert = wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex, attributes: &VertGpu::ATR };
    let copia = |passo, attributes| wgpu::VertexBufferLayout { array_stride: passo, step_mode: wgpu::VertexStepMode::Instance, attributes };
    let inst = copia(144, &INST_ATR);
    let mato = copia(32, &PLANTA_ATR);
    let cheio = |f| Some(wgpu::ColorTargetState { format: f, blend: None, write_mask: wgpu::ColorWrites::ALL });
    // Cor já multiplicada pela opacidade: serve para cobrir e para somar luz.
    let cobre = [Some(wgpu::ColorTargetState { format: hdr, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })];
    let mundo = [cheio(PONTO[0]), cheio(PONTO[1]), cheio(PONTO[2]), cheio(Fmt::Rg16Float)];
    struct P<'a> {
        sh: &'a wgpu::ShaderModule,
        vs: &'a str,
        fs: Option<&'a str>,
        layout: &'a wgpu::PipelineLayout,
        bufs: &'a [Option<wgpu::VertexBufferLayout<'a>>],
        alvos: &'a [Option<wgpu::ColorTargetState>],
        grava: bool,
        cull: Option<wgpu::Face>,
        inclina: bool,
        /// Retângulos que escrevem a profundidade sem comparar.
        sempre: bool,
    }
    let pipe = |p: P| {
        gpu.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(p.fs.unwrap_or(p.vs)),
            layout: Some(p.layout),
            vertex: wgpu::VertexState { module: p.sh, entry_point: Some(p.vs), compilation_options: Default::default(), buffers: p.bufs },
            primitive: wgpu::PrimitiveState { cull_mode: p.cull, topology: if p.sempre { wgpu::PrimitiveTopology::TriangleStrip } else { Default::default() }, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: Fmt::Depth32Float,
                depth_write_enabled: Some(p.grava),
                depth_compare: Some(if p.sempre { wgpu::CompareFunction::Always } else { wgpu::CompareFunction::LessEqual }),
                stencil: Default::default(),
                bias: if p.inclina { wgpu::DepthBiasState { constant: 1, slope_scale: 1.6, clamp: 0.0 } } else { Default::default() },
            }),
            multisample: Default::default(),
            fragment: p.fs.map(|f| wgpu::FragmentState { module: p.sh, entry_point: Some(f), compilation_options: Default::default(), targets: p.alvos }),
            multiview_mask: None,
            cache: None,
        })
    };
    let tras = Some(wgpu::Face::Back);
    let b_solido = [Some(vert.clone()), Some(inst)];
    let b_mato = [Some(vert), Some(mato)];
    let b_agua = [Some(wgpu::VertexBufferLayout { array_stride: 28, step_mode: wgpu::VertexStepMode::Vertex, attributes: &AGUA_ATR })];
    let b_marca = [Some(copia(48, &MARCA_ATR))];
    let b_part = [Some(copia(64, &PART_ATR))];
    let b_volta = [Some(copia(16, &PART_ATR[..1]))];
    let soma = wgpu::BlendState { color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add }, alpha: wgpu::BlendComponent::REPLACE };
    Pipes {
        sombra: pipe(P { sh: &solido, vs: "vs_sombra", fs: None, layout: &p0, bufs: &b_solido, alvos: &[], grava: true, cull: None, inclina: true, sempre: false }),
        sombra_mato: pipe(P { sh: &planta, vs: "vs_sombra", fs: None, layout: &p0, bufs: &b_mato, alvos: &[], grava: true, cull: None, inclina: true, sempre: false }),
        volta: pipe(P { sh: &pos, vs: "vs_volta", fs: Some("fs_volta"), layout: &p1, bufs: &b_volta, alvos: &[], grava: true, cull: None, inclina: false, sempre: true }),
        anda: pipe(P { sh: &pos, vs: "vs_tela", fs: Some("fs_anda"), layout: &p1, bufs: &[], alvos: &[], grava: true, cull: None, inclina: false, sempre: true }),
        solido: pipe(P { sh: &solido, vs: "vs", fs: Some("fs"), layout: &p1, bufs: &b_solido, alvos: &mundo, grava: true, cull: tras, inclina: false, sempre: false }),
        mato: pipe(P { sh: &planta, vs: "vs", fs: Some("fs"), layout: &p1, bufs: &b_mato, alvos: &mundo, grava: true, cull: None, inclina: false, sempre: false }),
        chao: pipe(P { sh: &chao, vs: "vs", fs: Some("fs"), layout: &p1, bufs: &[], alvos: &mundo, grava: true, cull: tras, inclina: false, sempre: false }),
        fundo: pipe(P { sh: &pos, vs: "vs_tela", fs: Some("fs_fundo"), layout: &p1, bufs: &[], alvos: &mundo, grava: false, cull: None, inclina: false, sempre: false }),
        agua: pipe(P { sh: &efeitos, vs: "vs_agua", fs: Some("fs_agua"), layout: &p2, bufs: &b_agua, alvos: &cobre, grava: false, cull: None, inclina: false, sempre: false }),
        marca: pipe(P { sh: &efeitos, vs: "vs_marca", fs: Some("fs_marca"), layout: &p1, bufs: &b_marca, alvos: &cobre, grava: false, cull: None, inclina: false, sempre: false }),
        part: pipe(P { sh: &efeitos, vs: "vs_part", fs: Some("fs_part"), layout: &p2, bufs: &b_part, alvos: &cobre, grava: false, cull: None, inclina: false, sempre: false }),
        luz: gpu.tela_cheia(&p2, &pos, "fs_luz", hdr, None),
        canto: gpu.tela_cheia(&p2, &pos, "fs_canto", Fmt::Rg8Unorm, None),
        taa: gpu.tela_cheia(&p2, &pos, "fs_taa", Fmt::Rgba16Float, None),
        meia: gpu.tela_cheia(&p2, &pos, "fs_meia", Fmt::Rgba16Float, None),
        ladrilho: gpu.tela_cheia(&p2, &pos, "fs_ladrilho", Fmt::R16Float, None),
        vizinho: gpu.tela_cheia(&p2, &pos, "fs_vizinho", Fmt::R16Float, None),
        borrao: gpu.tela_cheia(&p2, &pos, "fs_borrao", Fmt::Rgba16Float, None),
        desce: gpu.tela_cheia(&p2, &pos, "fs_desce", hdr, None),
        sobe: gpu.tela_cheia(&p2, &pos, "fs_sobe", hdr, Some(soma)),
        fim: gpu.tela_cheia(&p2, &pos, "fs_final", saida, None),
    }
}
