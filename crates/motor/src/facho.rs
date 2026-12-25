//! Fachos: luz em cone, com sombra e visível no ar. Lanterna, farol de carro, holofote de palco, farol de porto.
//!
//! Nada disto existe enquanto a cena não pede: os mapas de sombra e a segunda versão dos desenhos de luz, água e
//! partícula nascem no primeiro quadro com algum facho na lista, mesmo apagado, ou com `Clima::cor_no_escuro`
//! abaixo de 1.
use crate::cena::Campo;
use crate::clima::Clima;
use crate::desenho::{AGUA_ATR, PART_ATR};
use crate::gpu::{Alvo, Gpu, texto};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::camera::rh::{proj::directx, view};
use glam::{Mat4, Vec3, Vec4};
use wgpu::{BindGroupLayout, BufferUsages as Uso, TextureFormat as Fmt};

/// Quantos valem por quadro e quantos deles fazem sombra.
pub const MAX_FACHOS: usize = 8;
pub const MAX_SOMBRAS: usize = 2;
/// Pontos por lado de cada mapa de sombra. O mesmo número está em `facho.wgsl`.
const MAPA: u32 = 1024;

/// Luz em cone. A cada quadro valem os 8 mais fortes (cor x alcance) entre os que tocam a tela, e dos que pedem
/// sombra os 2 mais fortes a fazem. Quem já vale só perde a vez para um 1,7 vez mais forte.
///
/// ```
/// # let (mao, olhar, luz, g, auto) = (glam::Vec3::Y, glam::Vec3::NEG_Z, glam::Vec3::Y * 9.0, 0.5f32, glam::Affine3A::IDENTITY);
/// use glam::vec3;
/// use motor::Facho;
///
/// let lanterna = Facho::novo(mao, olhar, 12.0, vec3(1.0, 0.9, 0.7) * 14.0);
/// let carro = [-0.45, 0.45].map(|x| Facho { boca: 0.11, abre: 10.0, borda: 14.0, ar: 0.3, ..Facho::novo(auto.transform_point3(vec3(x, 0.55, 1.42)), auto.transform_vector3(vec3(0.0, -0.06, 1.0)), 25.0, vec3(1.0, 0.93, 0.80) * 3.0) });
/// let palco = Facho { boca: 0.15, abre: 14.0, borda: 3.0, ..Facho::novo(vec3(-3.0, 7.0, 6.0), vec3(3.0, -6.6, -6.0), 14.0, vec3(1.0, 0.95, 0.85) * 20.0) };
/// let porto = Facho { boca: 0.28, abre: 6.0, borda: 4.0, ar: 0.4, ..Facho::novo(luz, vec3(g.cos(), -0.36, g.sin()), 30.0, vec3(1.0, 0.78, 0.45) * 60.0) };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Facho {
    /// O meio da lente. O que segura a lâmpada fica atrás dela, para não tapar a própria luz.
    pub p: Vec3,
    /// Para onde aponta, com qualquer comprimento.
    pub rumo: Vec3,
    /// Raio da lente, em u: o facho já nasce desta largura.
    pub boca: f32,
    /// Do eixo até onde a luz é inteira, em graus, e quantos graus mais ela leva para acabar.
    pub abre: f32,
    pub borda: f32,
    /// Graus a mais para cima e para baixo. Em 0 o facho é redondo; em 20, uma lâmina em pé, que vai do pé do farol ao
    /// horizonte; abaixo de zero, deitada, como a luz baixa de um carro.
    pub lamina: f32,
    /// Onde ela acaba, em u. No meio do caminho chega menos da metade da força.
    pub alcance: f32,
    /// Cor já multiplicada pela força, na régua de `Clima::sol_cor`: perto da lâmpada, 6 é luz de dia.
    pub cor: Vec3,
    /// Quanto o ar mostra, 0..1. Quem dá o tom é `Clima::neblina_dist`: parede de leite na névoa, quase nada em noite
    /// limpa.
    pub ar: f32,
    pub sombra: bool,
}

impl Facho {
    pub fn novo(p: Vec3, rumo: Vec3, alcance: f32, cor: Vec3) -> Facho {
        Facho { p, rumo, boca: 0.05, abre: 12.0, borda: 10.0, lamina: 0.0, alcance, cor, ar: 0.5, sombra: true }
    }
    /// Do eixo até onde a luz é inteira e até onde ela acaba, em radianos. A borda nunca é um corte seco.
    fn angulos(&self) -> (f32, f32) {
        let fora = (self.abre + self.borda.max(0.3)).clamp(0.6, 75.0);
        (self.abre.clamp(0.0, fora - 0.3).to_radians(), fora.to_radians())
    }
    /// Do eixo até onde a luz acaba, para cima e para baixo, em radianos.
    fn em_pe(&self) -> f32 {
        (self.angulos().1.to_degrees() + self.lamina).clamp(0.6, 75.0).to_radians()
    }
    /// Da lente até o vértice do cone, que fica atrás dela.
    fn recuo(&self) -> f32 {
        self.boca.max(0.0) / self.angulos().1.tan()
    }
}

/// Um facho que vale neste quadro, com a câmera da sombra dele. Aqui `f.p` é o vértice do cone, e `f.alcance` conta
/// dele.
pub(crate) struct Aceso {
    pub f: Facho,
    pub mapa: Option<usize>,
    pub vp: Mat4,
    /// O lado de cima do facho e, em `w`, por quanto se multiplica essa altura para a lâmina virar um cone redondo.
    cima: Vec4,
    pub campo: Campo,
    /// O que está mais perto da lâmpada que isto não faz sombra.
    pub perto: f32,
}

impl Aceso {
    fn novo(f: Facho, mapa: Option<usize>) -> Aceso {
        let perto = f.recuo() + ((f.alcance - f.recuo()) * 0.02).clamp(0.05, 0.6);
        let cima = if f.rumo.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
        let achata = f.angulos().1.tan() / f.em_pe().tan();
        let vp = directx::perspective(2.0 * f.em_pe(), achata, perto, f.alcance) * view::look_to_mat4(f.p, f.rumo, cima);
        let cima = f.rumo.cross(cima).cross(f.rumo).normalize().extend(achata);
        Aceso { f, mapa, vp, cima, campo: Campo::novo(vp), perto }
    }
    /// Pontos do mapa por u a esta distância da lâmpada.
    pub fn pontos(&self, d: f32) -> f32 {
        MAPA as f32 / (2.0 * self.f.angulos().1.tan() * d.max(self.perto))
    }
    fn dados(&self) -> Um {
        let (cheia, fora) = self.f.angulos();
        let mapa = self.mapa.map_or(-1.0, |m| m as f32);
        Um { p: self.f.p.extend(self.f.alcance), d: self.f.rumo.extend(fora.cos()), cor: self.f.cor.extend(self.f.ar), k: Vec4::new(cheia.cos(), mapa, self.perto, self.f.recuo()), cima: self.cima, vp: self.vp }
    }
}

/// Os que valem neste quadro, do mais forte para o mais fraco. Os da sombra são os primeiros que a pedem. `vagas` guarda
/// de um quadro para o outro quem valeu, pelo lugar na lista, e se fez sombra.
pub(crate) fn escolher(lista: &[Facho], tela: &Campo, vagas: &mut Vec<(usize, bool)>) -> Vec<Aceso> {
    // Quem já vale leva vantagem: chama que treme (a de `jogo` vai de 0,63 a 1,05) trocaria de vaga a cada quadro.
    let forca = |(k, f): &(usize, Facho)| f.cor.max_element() * (f.alcance - f.recuo()) * vagas.iter().find(|v| v.0 == *k).map_or(1.0, |v| if v.1 { 2.9 } else { 1.7 });
    // O cone cabe numa esfera em volta do meio do eixo.
    let aparece = |f: &Facho| f.cor.max_element() > 0.003 && tela.ve(f.p + f.rumo * f.alcance * 0.5, f.alcance * (1.25 - f.angulos().1.max(f.em_pe()).cos()).sqrt());
    let do_vertice = |f: &Facho| {
        let rumo = f.rumo.normalize_or(Vec3::NEG_Y);
        Facho { p: f.p - rumo * f.recuo(), rumo, alcance: f.alcance + f.recuo(), ..*f }
    };
    let mut l: Vec<(usize, Facho)> = lista.iter().map(do_vertice).enumerate().filter(|(_, f)| aparece(f)).collect();
    l.sort_by(|a, b| forca(b).total_cmp(&forca(a)));
    l.truncate(MAX_FACHOS);
    let mut mapas = 0..MAX_SOMBRAS;
    let l: Vec<(usize, Aceso)> = l.into_iter().map(|(k, f)| (k, Aceso::novo(f, if f.sombra { mapas.next() } else { None }))).collect();
    *vagas = l.iter().map(|(k, a)| (*k, a.mapa.is_some())).collect();
    l.into_iter().map(|(_, a)| a).collect()
}

/// O clima com as luzes sem a cor que `cor_no_escuro` tira. Céu e névoa ficam com a que o clima deu: é ela que diz se a noite
/// é azul.
pub(crate) fn sem_cor(c: &Clima) -> Clima {
    let k = c.cor_no_escuro;
    if k >= 1.0 {
        return *c;
    }
    let cinza = |v: Vec3| Vec3::splat(v.dot(Vec3::new(0.2126, 0.7152, 0.0722))).lerp(v, k);
    Clima { sol_cor: cinza(c.sol_cor), ceu: cinza(c.ceu), chao: cinza(c.chao), sombra_forca: c.sombra_forca * k, ..*c }
}

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct Um {
    p: Vec4,
    d: Vec4,
    cor: Vec4,
    k: Vec4,
    cima: Vec4,
    vp: Mat4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lista {
    n: u32,
    escuro: f32,
    costume: f32,
    agua: f32,
    lista: [Um; MAX_FACHOS],
}

/// O que fica na placa.
pub(crate) struct Fachos {
    pub grupo: wgpu::BindGroup,
    b_lista: wgpu::Buffer,
    pub mapas: [wgpu::TextureView; MAX_SOMBRAS],
    /// Os dados do quadro com a câmera trocada pela lâmpada: os desenhos de sombra do sol servem como estão.
    pub quadros: [wgpu::Buffer; MAX_SOMBRAS],
    pub chao: wgpu::RenderPipeline,
    pub luz: wgpu::RenderPipeline,
    pub agua: wgpu::RenderPipeline,
    pub part: wgpu::RenderPipeline,
    /// Tira gota e poeira acesas da suavização no tempo, que as apagaria.
    pub sem_media: wgpu::RenderPipeline,
    pub ar: wgpu::RenderPipeline,
    pub ar_soma: wgpu::RenderPipeline,
}

impl Fachos {
    /// `tam` é o tamanho dos dados do quadro.
    pub fn novo(gpu: &Gpu, [l0, l1, l2]: [&BindGroupLayout; 3], hdr: Fmt, tam: u64) -> Fachos {
        use wgpu::{BindingType as B, ShaderStages as E};
        let l3 = gpu.layout(&[
            (E::FRAGMENT, B::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
            (E::FRAGMENT, B::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }),
        ]);
        let b_lista = gpu.buffer("fachos", size_of::<Lista>() as u64, Uso::UNIFORM);
        let tex = gpu.dev.create_texture(&wgpu::TextureDescriptor {
            label: Some("sombra do facho"),
            size: wgpu::Extent3d { width: MAPA, height: MAPA, depth_or_array_layers: MAX_SOMBRAS as u32 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Fmt::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let mapas = [0, 1].map(|k| tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: k, array_layer_count: Some(1), ..Default::default() }));
        let grupo = gpu.grupo(&l3, &[b_lista.as_entire_binding(), wgpu::BindingResource::TextureView(&tex.create_view(&Default::default()))]);

        let comum = texto("comum", include_str!("shaders/comum.wgsl"));
        let compilar = |nome: &str, partes: &[String]| gpu.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(nome), source: wgpu::ShaderSource::Wgsl((comum.clone() + "\n" + &partes.concat()).into()) });
        let facho = texto("facho", include_str!("shaders/facho.wgsl"));
        let valendo = |nome: &str, embutido: &str| texto(nome, embutido).replace("//facho ", "");
        let pos = compilar("pos com facho", &[facho.clone(), valendo("pos", include_str!("shaders/pos.wgsl")), texto("facho_ar", include_str!("shaders/facho_ar.wgsl"))]);
        let efeitos = compilar("efeitos com facho", &[facho, valendo("efeitos", include_str!("shaders/efeitos.wgsl"))]);
        let morro = compilar("chao no facho", &[texto("chao", include_str!("shaders/chao.wgsl"))]);
        let layout = gpu.pipeline_layout(&[l0, l1, l2, &l3]);
        let cobre = [Some(wgpu::ColorTargetState { format: hdr, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })];
        let movimento = [Some(wgpu::ColorTargetState::from(Fmt::Rg16Float))];
        let pipe = |sh, vs, fs: Option<(&str, &[_])>, layout, bufs: &[_], bias| {
            gpu.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(layout),
                vertex: wgpu::VertexState { module: sh, entry_point: Some(vs), compilation_options: Default::default(), buffers: bufs },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState { format: Fmt::Depth32Float, depth_write_enabled: Some(fs.is_none()), depth_compare: Some(wgpu::CompareFunction::LessEqual), stencil: Default::default(), bias }),
                multisample: Default::default(),
                fragment: fs.map(|(f, targets)| wgpu::FragmentState { module: sh, entry_point: Some(f), compilation_options: Default::default(), targets }),
                multiview_mask: None,
                cache: None,
            })
        };
        let buf = |passo, step_mode, attributes| [Some(wgpu::VertexBufferLayout { array_stride: passo, step_mode, attributes })];
        let soma = wgpu::BlendState { color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add }, alpha: wgpu::BlendComponent::REPLACE };
        Fachos {
            grupo,
            b_lista,
            mapas,
            quadros: [0, 1].map(|_| gpu.buffer("quadro do facho", tam, Uso::UNIFORM)),
            chao: pipe(&morro, "vs", None, &gpu.pipeline_layout(&[l0]), &[], wgpu::DepthBiasState { constant: 1, slope_scale: 1.6, clamp: 0.0 }),
            luz: gpu.tela_cheia(&layout, &pos, "fs_luz", hdr, None),
            agua: pipe(&efeitos, "vs_agua", Some(("fs_agua", &cobre)), &layout, &buf(28, wgpu::VertexStepMode::Vertex, &AGUA_ATR), Default::default()),
            part: pipe(&efeitos, "vs_part", Some(("fs_part", &cobre)), &layout, &buf(64, wgpu::VertexStepMode::Instance, &PART_ATR), Default::default()),
            sem_media: pipe(&efeitos, "vs_part", Some(("fs_sem_media", &movimento)), &layout, &buf(64, wgpu::VertexStepMode::Instance, &PART_ATR), Default::default()),
            ar: gpu.tela_cheia(&layout, &pos, "fs_ar", Fmt::Rgba16Float, None),
            ar_soma: gpu.tela_cheia(&layout, &pos, "fs_ar_soma", hdr, Some(soma)),
        }
    }

    pub fn enviar(&self, gpu: &Gpu, acesos: &[Aceso], escuro: f32, costume: f32, agua: f32) {
        let mut l = Lista { n: acesos.len() as u32, escuro, costume, agua, lista: Default::default() };
        for (u, a) in l.lista.iter_mut().zip(acesos) {
            *u = a.dados();
        }
        gpu.fila.write_buffer(&self.b_lista, 0, bytes_of(&l));
    }
}

/// Alvo da luz no ar, em meia resolução, e o grupo que o soma à imagem.
pub(crate) fn alvo_do_ar(gpu: &Gpu, l2: &BindGroupLayout, nada: &Alvo, prof: &Alvo) -> (Alvo, wgpu::BindGroup) {
    use wgpu::BindingResource::TextureView as T;
    let ar = gpu.alvo("ar", prof.w.div_ceil(2), prof.h.div_ceil(2), Fmt::Rgba16Float);
    let grupo = gpu.grupo(l2, &[T(&ar.v), T(&nada.v), T(&nada.v), T(&prof.v)]);
    (ar, grupo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cena::Camera;

    #[test]
    fn valem_os_mais_fortes_que_aparecem() {
        let c = Camera::nova(Vec3::new(0.0, 2.0, 12.0), Vec3::ZERO, 50.0);
        let tela = Campo::novo(c.projecao(1.7) * c.vista());
        let f = |forca: f32| Facho::novo(Vec3::Y, Vec3::NEG_Z, 10.0, Vec3::splat(forca));
        let mut lista: Vec<Facho> = (0..=10).map(|k| f(k as f32)).collect();
        lista[10].sombra = false;
        // Forte, mas atrás da câmera e virado para lá.
        lista.push(Facho { p: Vec3::Z * 40.0, rumo: Vec3::Z, ..f(99.0) });
        let v = escolher(&lista, &tela, &mut vec![]);
        assert_eq!(v.iter().map(|a| a.f.cor.x).collect::<Vec<_>>(), [10.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0]);
        assert_eq!(v.iter().map(|a| a.mapa).collect::<Vec<_>>()[..4], [None, Some(0), Some(1), None]);
    }

    #[test]
    fn chama_que_treme_nao_troca_de_vaga() {
        let c = Camera::nova(Vec3::new(0.0, 2.0, 12.0), Vec3::ZERO, 50.0);
        let (tela, mut vagas) = (Campo::novo(c.projecao(1.7) * c.vista()), vec![]);
        let quem: Vec<_> = (0..600)
            .map(|q| {
                // A conta de `tremula`, de crates/jogo/src/cenario.rs, na força de fogo.
                let treme = |k: usize| {
                    let (t, f) = (q as f32 / 60.0, k as f32 * 2.3);
                    1.0 - (0.16 + 0.12 * (t * 9.0 + f).sin() + 0.09 * (t * 23.0 + f * 2.0).sin())
                };
                let lista: Vec<Facho> = (0..12).map(|k| Facho::novo(Vec3::Y, Vec3::NEG_Z, 10.0, Vec3::splat(treme(k)))).collect();
                escolher(&lista, &tela, &mut vagas);
                let mut v = vagas.clone();
                v.sort();
                v
            })
            .collect();
        assert!(quem.iter().all(|v| *v == quem[0]));
    }

    #[test]
    fn o_mapa_de_sombra_cobre_o_cone_e_so_ele() {
        for (rumo, lamina) in [(Vec3::NEG_Y, 0.0), (Vec3::X, 0.0), (Vec3::new(1.0, -0.36, 0.3).normalize(), 0.0), (Vec3::X, 20.0), (Vec3::new(1.0, -0.36, 0.3).normalize(), -14.0)] {
            let a = Aceso::novo(Facho { lamina, ..Facho::novo(Vec3::new(3.0, 9.0, -2.0), rumo, 30.0, Vec3::ONE) }, Some(0));
            let na = |p: Vec3| a.vp.project_point3(a.f.p + p);
            let cima = a.cima.truncate();
            // De lado a beira é a de sempre; para cima e para baixo, a da lâmina.
            for (lado, abre) in [(rumo.cross(cima), a.f.angulos().1), (cima, a.f.em_pe())] {
                let beira = na((rumo * abre.cos() + lado * abre.sin()) * 20.0);
                assert!((beira.truncate().length() - 1.0).abs() < 1e-3 && (0.0..1.0).contains(&beira.z), "{rumo} {lamina}: {beira}");
            }
            assert!(na(rumo * 5.0).truncate().length() < 1e-3);
        }
    }

    #[test]
    fn o_facho_nasce_da_largura_da_lente() {
        let c = Camera::nova(Vec3::Y * 4.0, Vec3::ZERO, 60.0);
        let f = Facho { boca: 0.3, ..Facho::novo(Vec3::ZERO, Vec3::X, 20.0, Vec3::ONE) };
        let a = &escolher(&[f], &Campo::novo(c.projecao(1.7) * c.vista()), &mut vec![])[0];
        assert!((a.vp.project_point3(Vec3::Y * 0.3).truncate().length() - 1.0).abs() < 1e-3);
        assert!((a.f.p.x + a.f.alcance - 20.0).abs() < 1e-4 && a.perto > a.f.recuo());
    }

    #[test]
    fn sem_cor_guarda_a_luz() {
        let c = crate::clima::TEMPESTADE;
        assert_eq!(sem_cor(&c).ceu, c.ceu);
        let cinza = sem_cor(&Clima { cor_no_escuro: 0.0, ..c }).ceu;
        assert!(cinza.max_element() - cinza.min_element() < 1e-6 && cinza.x > c.ceu.x && cinza.x < c.ceu.z);
    }

    #[test]
    fn placa_e_processador_combinam() {
        let placa = include_str!("shaders/facho.wgsl");
        assert!(placa.contains(&format!("const MAPA = {MAPA}.0;")) && placa.contains(&format!("array<Facho, {MAX_FACHOS}>")));
    }
}
