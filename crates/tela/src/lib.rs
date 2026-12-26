//! Interface do jogo: panos, etiquetas, letras e figuras desenhados por cima do mundo.
//!
//! Quem chama trabalha em pontos de uma tela de 1080 linhas; `Tela` converte para a janela real. Não há
//! árvore de componentes: a cada quadro o jogo diz o que quer ver, e `toque` responde se foi clicado.
use bytemuck::{Pod, Zeroable, cast_slice};
use forja::material::Mat;
pub use glam::{Vec2, vec2};
use motor::Gpu;
use std::collections::HashMap;
use wgpu::{BufferUsages as Uso, TextureFormat as Fmt};

mod letras;
pub use letras::{Fonte, Letras};

/// sRGB e opacidade, como vai para a tela.
pub type Cor = [f32; 4];
pub const fn cor(hex: u32, a: f32) -> Cor {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, a]
}
pub fn alfa(c: Cor, k: f32) -> Cor {
    [c[0], c[1], c[2], c[3] * k]
}
pub fn misto(a: Cor, b: Cor, k: f32) -> Cor {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// Retângulo em pontos: canto de cima à esquerda e tamanho.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ret {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub const fn ret(x: f32, y: f32, w: f32, h: f32) -> Ret {
    Ret { x, y, w, h }
}
impl Ret {
    pub fn em_volta(c: Vec2, w: f32, h: f32) -> Ret {
        ret(c.x - w * 0.5, c.y - h * 0.5, w, h)
    }
    pub fn meio(self) -> Vec2 {
        vec2(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
    pub fn tem(self, p: Vec2) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
    /// Encolhe `f` de cada lado (negativo cresce).
    pub fn dentro(self, f: f32) -> Ret {
        ret(self.x + f, self.y + f, self.w - 2.0 * f, self.h - 2.0 * f)
    }
    pub fn mais(self, d: Vec2) -> Ret {
        ret(self.x + d.x, self.y + d.y, self.w, self.h)
    }
    pub fn baixo(self) -> f32 {
        self.y + self.h
    }
    pub fn dir(self) -> f32 {
        self.x + self.w
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Peca {
    ret: [f32; 4],
    cor: Cor,
    cor2: Cor,
    forma: [f32; 4],
    linha: [f32; 4],
    tec: [f32; 4],
    uv: [f32; 4],
    par: [f32; 4],
    corte: [f32; 4],
}

/// Contorno do pano. Medidas em pontos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Forma {
    Caixa,
    Redondo,
    /// Argola; `0` é o raio de dentro.
    Argola(f32),
    /// Cortado com tesoura de picote: altura do dente e distância entre dentes.
    Picote(f32, f32),
    /// Etiqueta de amarrar: tamanho do corte dos cantos e raio do furo (0 = sem furo). O corte fica à esquerda;
    /// negativo, à direita, e ela vira placa que aponta para a frente.
    Etiqueta(f32, f32),
    /// Balão: para onde pende o rabicho em x, a partir do meio, e comprimento (negativo = para cima).
    Balao(f32, f32),
    /// Fita com rabo de andorinha.
    Fita(f32),
    /// Papel rasgado à mão; o número é a altura do rasgo.
    Rasgado(f32),
    /// Dois panos que se encontram no meio da altura: fechados até este x, a partir do meio, e daí para a
    /// direita cada um se afasta até o segundo número.
    Fresta(f32, f32),
    /// Agulha deitada, com o furo à esquerda.
    Agulha,
    /// Triângulo de pé com o bico desta largura: telhado, pinheiro, tronco.
    Ponta(f32),
    /// Meia elipse assentada: chapéu de cogumelo, colina.
    Morro,
    /// O chão dentro de um bastidor: o pedaço de baixo de um círculo, com o alto do morro neste ponto, a
    /// partir do meio.
    Colina(f32, f32),
    /// Meia de calçar estendida: o cano deitado e, na ponta direita, um pé desta largura que desce isto. Em
    /// pé, com `giro`, vira bota.
    Meia(f32, f32),
    /// Gota: redonda embaixo, afina em reta até este raio em cima. Comprida, é o facho de um farol.
    Gota(f32),
}

/// O que enche uma forma impressa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Padrao {
    Cheio,
    /// Retícula: quanto a tinta cobre no alto e no pé da forma, de 0 a 1.
    Reticula(f32, f32),
    /// A mesma, da esquerda para a direita.
    ReticulaDeLado(f32, f32),
    /// Mar penteado: escamas desta largura, com os sulcos desta cor. As cristas fazem a beira de cima.
    Ondas(f32, Cor),
}

/// Tinta na última `chapa`: cor sem volume nenhum, que deixa ver os riscos e a luz da lata de baixo.
#[derive(Clone, Copy, Debug)]
pub struct Tinta {
    pub cor: Cor,
    pub forma: Forma,
    pub raio: f32,
    pub giro: f32,
    /// Grossura do contorno; zero enche a forma.
    pub traco: f32,
    pub padrao: Padrao,
}
impl Tinta {
    pub const fn nova(cor: Cor) -> Tinta {
        Tinta { cor, forma: Forma::Caixa, raio: 0.0, giro: 0.0, traco: 0.0, padrao: Padrao::Cheio }
    }
    pub const fn com(self, forma: Forma, raio: f32) -> Tinta {
        Tinta { forma, raio, ..self }
    }
}

/// A quem responde o que se pinta agora.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ouve {
    Tudo,
    /// Na partida as setas são da câmera.
    Mouse,
    /// Peça atrás de um painel aberto: aparece igual, mas não reage.
    Nada,
}

/// Jeito de um pedaço de pano, couro, papel ou madeira.
#[derive(Clone, Copy, Debug)]
pub struct Pano {
    pub cor: Cor,
    pub mat: Option<Mat>,
    /// Pontos por repetição da textura.
    pub ladrilho: f32,
    /// Quanto do desenho do material aparece, de 0 a 1: menos deixa a trama calma debaixo de letra. Abaixo de
    /// 1 saem também as manchas largas, que em pano grande viram xadrez.
    pub trama: f32,
    pub relevo: f32,
    /// Largura da quina arredondada que pega luz.
    pub bisel: f32,
    pub raio: f32,
    pub forma: Forma,
    /// Cor da linha, recuo da borda, comprimento do ponto e grossura. Ponto de comprimento zero = fio corrido.
    pub costura: Option<(Cor, f32, f32, f32)>,
    pub sombra: f32,
    pub giro: f32,
    /// Muda o pedaço da textura que aparece.
    pub semente: f32,
}
impl Pano {
    pub const fn novo(cor: Cor, mat: Option<Mat>) -> Pano {
        Pano { cor, mat, ladrilho: 220.0, trama: 1.0, relevo: 0.9, bisel: 5.0, raio: 12.0, forma: Forma::Caixa, costura: None, sombra: 12.0, giro: 0.0, semente: 0.0 }
    }
    pub const fn costurado(self, linha: Cor, recuo: f32, ponto: f32, grosso: f32) -> Pano {
        Pano { costura: Some((linha, recuo, ponto, grosso)), ..self }
    }
    pub const fn com(self, forma: Forma, raio: f32) -> Pano {
        Pano { forma, raio, ..self }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Letra {
    pub fonte: Fonte,
    pub tam: f32,
    pub cor: Cor,
    /// 0 = começa no ponto, 0.5 = centrado, 1 = termina no ponto.
    pub alinha: f32,
    /// Brilho de linha bordada, para título grande.
    pub bordado: f32,
    /// Quanto a tinta falha, em pontinhos, como a de um carimbo.
    pub falha: f32,
}
impl Letra {
    pub const fn nova(fonte: Fonte, tam: f32, cor: Cor) -> Letra {
        Letra { fonte, tam, cor, alinha: 0.0, bordado: 0.0, falha: 0.0 }
    }
    pub const fn meio(self) -> Letra {
        Letra { alinha: 0.5, ..self }
    }
    pub const fn dir(self) -> Letra {
        Letra { alinha: 1.0, ..self }
    }
    pub const fn com_cor(self, cor: Cor) -> Letra {
        Letra { cor, ..self }
    }
}

/// O que as mãos do jogador fizeram desde o quadro anterior. Posição em pontos.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rato {
    pub p: Vec2,
    pub apertou: bool,
    pub segura: bool,
    pub soltou: bool,
    pub roda: f32,
    /// Direção pedida pelo teclado e confirmação, para andar pelos botões sem mouse.
    pub anda: Vec2,
    pub confirma: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Toque {
    pub sobre: bool,
    pub clicou: bool,
    pub segura: bool,
    /// 0..1, sobe com o mouse em cima ou com o foco do teclado.
    pub calor: f32,
}

/// Lado de uma célula do mapa de figuras, em pixels, e quantas há por lado no começo. Cheio, ele cresce.
pub const CELULA: u32 = 256;
const FIG: u32 = 10;
const NIVEIS: u32 = 5;

pub struct Tela {
    /// Tamanho da janela em pontos e quantos pixels tem um ponto.
    pub w: f32,
    pub h: f32,
    pub k: f32,
    pub t: f32,
    pub dt: f32,
    pub rato: Rato,
    /// O mouse está fora de tudo o que a interface tapou no quadro anterior: o mundo pode reagir.
    pub livre: bool,
    /// Avisos para o som deste quadro: a mão entrou em um botão, um botão foi apertado.
    pub passou: bool,
    pub clicou: bool,
    pub ouve: Ouve,
    letras: Letras,
    pecas: Vec<Peca>,
    topo: Vec<Peca>,
    /// Opacidade, deslocamento e recorte aplicados a tudo que se pinta agora.
    pub opaco: f32,
    pub desloca: Vec2,
    corte: [f32; 4],
    /// A última `chapa`, em pixels, e de que é feita.
    chapa: Option<([f32; 4], Pano)>,
    molas: HashMap<u64, f32>,
    ativo: Option<u64>,
    foco: Option<u64>,
    /// O botão que o Enter aperta, e de onde as setas partem, quando nada tem o foco.
    principal: Option<u64>,
    quente: Option<u64>,
    focaveis: Vec<(u64, Ret)>,
    tapado: Vec<Ret>,
    /// Onde o mouse estava, em pixels, na última vez em que o teclado mandou.
    parado: Vec2,
    /// O último clique do mouse: em quem (0 = em nenhum botão), quando e em que pixel.
    clique: (u64, f32, Vec2),
    figuras: HashMap<String, [u32; 4]>,
    livres: Vec<[u32; 2]>,
    pipe: wgpu::RenderPipeline,
    grupo: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    b_geral: wgpu::Buffer,
    b_pecas: wgpu::Buffer,
    t_letra: motor::gpu::Alvo,
    t_fig: motor::gpu::Alvo,
    smp: [wgpu::Sampler; 2],
    mats: [wgpu::TextureView; 2],
}

pub fn id(t: &str) -> u64 {
    t.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

impl Tela {
    /// `mats` são as listas de cor e de relevo dos materiais, as mesmas do mundo.
    pub fn nova(gpu: &Gpu, mats: [&wgpu::TextureView; 2], saida: Fmt) -> Tela {
        use wgpu::{BindingType as B, SamplerBindingType as S, ShaderStages as E, TextureSampleType as T, TextureViewDimension as D};
        let tex = |d| B::Texture { sample_type: T::Float { filterable: true }, view_dimension: d, multisampled: false };
        let vf = E::VERTEX_FRAGMENT;
        let buf = |ty| B::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let layout = gpu.layout(&[
            (vf, buf(wgpu::BufferBindingType::Uniform)),
            (vf, buf(wgpu::BufferBindingType::Storage { read_only: true })),
            (E::FRAGMENT, tex(D::D2Array)),
            (E::FRAGMENT, tex(D::D2Array)),
            (E::FRAGMENT, B::Sampler(S::Filtering)),
            (E::FRAGMENT, tex(D::D2)),
            (E::FRAGMENT, tex(D::D2)),
            (E::FRAGMENT, B::Sampler(S::Filtering)),
        ]);
        let sh = gpu.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("tela"), source: wgpu::ShaderSource::Wgsl(include_str!("tela.wgsl").into()) });
        let alvo = [Some(wgpu::ColorTargetState { format: saida, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })];
        let pipe = gpu.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tela"),
            layout: Some(&gpu.pipeline_layout(&[&layout])),
            vertex: wgpu::VertexState { module: &sh, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &sh, entry_point: Some("fs"), compilation_options: Default::default(), targets: &alvo }),
            multiview_mask: None,
            cache: None,
        });
        let b_geral = gpu.buffer("tela", 16, Uso::UNIFORM);
        let b_pecas = gpu.buffer("pecas", (size_of::<Peca>() * 2048) as u64, Uso::STORAGE);
        let t_letra = gpu.textura("letras", letras::LADO, letras::LADO, Fmt::R8Unorm, &[]);
        let t_fig = gpu.textura_mips("figuras", CELULA * FIG, Fmt::Rgba8Unorm, &vec![vec![]; NIVEIS as usize]);
        let smp = [gpu.amostrador(true, true, 4), gpu.amostrador(false, true, 1)];
        let mats = mats.map(Clone::clone);
        let grupo = montar(gpu, &layout, &b_geral, &b_pecas, &mats, &smp, &t_letra, &t_fig);
        Tela {
            w: 1920.0,
            h: 1080.0,
            k: 1.0,
            t: 0.0,
            dt: 0.016,
            rato: Rato::default(),
            livre: true,
            passou: false,
            clicou: false,
            ouve: Ouve::Tudo,
            letras: Letras::default(),
            pecas: vec![],
            topo: vec![],
            opaco: 1.0,
            desloca: Vec2::ZERO,
            corte: SEM_CORTE,
            chapa: None,
            molas: HashMap::new(),
            ativo: None,
            foco: None,
            principal: None,
            quente: None,
            focaveis: vec![],
            tapado: vec![],
            parado: Vec2::ZERO,
            clique: (0, -1.0, Vec2::ZERO),
            figuras: HashMap::new(),
            livres: (0..FIG * FIG).rev().map(|k| [k % FIG, k / FIG]).collect(),
            pipe,
            grupo,
            layout,
            b_geral,
            b_pecas,
            t_letra,
            t_fig,
            smp,
            mats,
        }
    }

    /// Começa um quadro. `w` e `h` são pixels da janela; `tamanho` é a escolha do jogador (1 = normal).
    /// `rato` vem em pixels e é convertido aqui.
    pub fn comecar(&mut self, w: u32, h: u32, tamanho: f32, dt: f32, rato: Rato) {
        // Janela estreita encolhe tudo junto, para nada sair da tela.
        self.k = (h as f32 / 1080.0).min(w as f32 / 1500.0) * tamanho;
        (self.w, self.h) = (w as f32 / self.k, h as f32 / self.k);
        self.dt = dt;
        self.t += dt;
        (self.passou, self.clicou, self.ouve) = (false, false, Ouve::Tudo);
        let p = rato.p / self.k;
        // O que a interface tapava no quadro anterior ainda vale: em 16 ms ela não saiu do lugar. O mouse é o de agora.
        self.livre = !self.tapado.drain(..).any(|r| r.tem(p));
        // O segundo clique de um botão da interface não conta como do mundo para quem lê `livre` no quadro do aperto (no Farol, ninguém), e o
        // do mundo não vale para o que acabou de abrir em cima dele. Apertado no mundo, o botão do mouse marca a hora a cada quadro: a pausa
        // pode abrir antes de ele soltar.
        if self.livre && rato.apertou && self.clique.0 != 0 && self.t - self.clique.1 < 0.5 && rato.p.distance(self.clique.2) < 8.0 {
            self.livre = false;
        } else if self.livre && (rato.segura || rato.soltou) {
            self.clique = (0, self.t, rato.p);
        }
        // Quem manda é a última mão que se mexeu: o mouse tira o foco do teclado, mas o tremor da mesa não.
        if rato.apertou || rato.p.distance(self.parado) > 3.0 || self.focaveis.is_empty() {
            self.foco = None;
        }
        if rato.anda != Vec2::ZERO || rato.confirma {
            self.parado = rato.p;
        }
        self.rato = Rato { p, ..rato };
        if rato.anda != Vec2::ZERO && !self.focaveis.is_empty() {
            let de = self.foco.and_then(|f| self.focaveis.iter().find(|x| x.0 == f)).map(|x| x.1);
            let a = rato.anda;
            self.foco = match de {
                None => self.principal.or(Some(self.focaveis[0].0)),
                // Perto na direção pedida, de beira a beira; desvio custa o triplo, e para os lados só se anda na mesma
                // fileira: quem tem algum pedaço à mesma altura.
                Some(de) => {
                    let meia = |r: &Ret| vec2(r.w, r.h) * 0.5;
                    let frente = |r: &Ret| (r.meio() - de.meio()).dot(a) - (meia(r) + meia(&de)).dot(a.abs());
                    let lado = |r: &Ret| (r.meio() - de.meio()).perp_dot(a).abs() - meia(r).dot(a.perp().abs());
                    let custo = |r: &Ret| frente(r) + lado(r).max(0.0) * 3.0;
                    let fileira = |r: &Ret| a.x == 0.0 || lado(r) < meia(&de).y;
                    self.focaveis.iter().filter(|x| frente(&x.1) > -4.0 && fileira(&x.1)).min_by(|x, y| custo(&x.1).total_cmp(&custo(&y.1))).map(|x| x.0).or(self.foco)
                }
            };
            self.passou = true;
        }
        if rato.confirma && !self.focaveis.iter().any(|x| Some(x.0) == self.foco) {
            self.foco = self.principal;
        }
        if !rato.segura && !rato.soltou {
            self.ativo = None;
        }
        self.principal = None;
        self.focaveis.clear();
        self.pecas.clear();
        self.topo.clear();
        (self.opaco, self.desloca, self.corte, self.chapa) = (1.0, Vec2::ZERO, SEM_CORTE, None);
    }

    /// Valor que persegue `alvo` com pressa `v` (12 = rápido, 4 = manso).
    pub fn mola(&mut self, chave: u64, alvo: f32, v: f32) -> f32 {
        let m = self.molas.entry(chave).or_insert(alvo);
        *m += (alvo - *m) * (1.0 - (-v * self.dt).exp());
        if (*m - alvo).abs() < 1e-3 {
            *m = alvo;
        }
        *m
    }
    /// Põe a mola num valor na marra, para começar uma animação do zero.
    pub fn soltar_mola(&mut self, chave: u64, v: f32) {
        self.molas.insert(chave, v);
    }

    // ---------- tinta ----------

    fn por(&mut self, r: Ret, mut p: Peca) {
        let r = r.mais(self.desloca);
        p.ret = [r.meio().x * self.k, r.meio().y * self.k, r.w * 0.5 * self.k, r.h * 0.5 * self.k];
        p.cor[3] *= self.opaco;
        p.corte = self.corte;
        // Fora da janela ou invisível não custa nada.
        if p.cor[3].max(p.cor2[3]) > 0.003 && r.x < self.w + 60.0 && r.y < self.h + 60.0 && r.dir() > -60.0 && r.baixo() > -60.0 {
            self.pecas.push(p);
        }
    }

    pub fn sombra(&mut self, r: Ret, raio: f32, borrao: f32, c: Cor) {
        let k = self.k;
        self.por(r, Peca { cor: c, forma: [0.0, raio * k, 0.0, 0.0], par: [0.0, 3.0, borrao * k, 0.0], ..Peca::zeroed() });
    }

    /// Luz redonda que se apaga para fora.
    pub fn halo(&mut self, c: Vec2, raio: f32, cor: Cor) {
        let k = self.k;
        self.por(Ret::em_volta(c, raio, raio), Peca { cor, forma: [1.0, 0.0, 0.0, 0.0], par: [0.0, 3.0, raio * 0.5 * k, 0.0], ..Peca::zeroed() });
    }

    /// O contorno como o shader lê: tipo, raio do canto e duas medidas, em pixels.
    fn contorno(&self, forma: Forma, raio: f32) -> [f32; 4] {
        let k = self.k;
        let (tipo, a, b) = match forma {
            Forma::Caixa => (0.0, 0.0, 0.0),
            Forma::Redondo => (1.0, 0.0, 0.0),
            Forma::Argola(d) => (2.0, d * k, 0.0),
            Forma::Picote(a, b) => (3.0, a * k, b * k),
            Forma::Etiqueta(c, f) => (4.0, c * k, f * k),
            Forma::Balao(x, c) => (5.0, x * k, c * k),
            Forma::Fita(c) => (6.0, c * k, 0.0),
            Forma::Rasgado(a) => (7.0, a * k, 0.0),
            Forma::Fresta(x, a) => (8.0, x * k, a * k),
            Forma::Agulha => (9.0, 0.0, 0.0),
            Forma::Ponta(l) => (10.0, l * k, 0.0),
            Forma::Morro => (11.0, 0.0, 0.0),
            Forma::Colina(x, y) => (12.0, x * k, y * k),
            Forma::Meia(l, d) => (13.0, l * k, d * k),
            Forma::Gota(a) => (14.0, a * k, 0.0),
        };
        [tipo, raio * k, a, b]
    }

    /// Pano grande onde se vai imprimir: as `tinta` seguintes herdam os riscos e o lustro dele.
    pub fn chapa(&mut self, r: Ret, p: &Pano) {
        self.pano(r, p);
        let (c, k) = ((r.meio() + self.desloca) * self.k, self.k * 0.5);
        self.chapa = Some(([c.x, c.y, r.w * k, r.h * k], *p));
    }
    /// Chapa pequena em cima da grande: o que `f` pinta é impresso nela, e depois volta a valer a de antes.
    pub fn em_chapa<R>(&mut self, r: Ret, p: &Pano, f: impl FnOnce(&mut Tela) -> R) -> R {
        let antes = self.chapa;
        self.chapa(r, p);
        let s = f(self);
        self.chapa = antes;
        s
    }
    pub fn tinta(&mut self, r: Ret, q: &Tinta) {
        let k = self.k;
        // Onde a retícula não cobre aparece a chapa; no mar penteado, a cor do sulco.
        let (cor2, linha) = match q.padrao {
            Padrao::Cheio => ([0.0; 4], [0.0; 4]),
            Padrao::Reticula(a, b) => (alfa(q.cor, 0.0), [1.0, 6.0 * k, a, b]),
            Padrao::ReticulaDeLado(a, b) => (alfa(q.cor, 0.0), [2.0, 6.0 * k, a, b]),
            Padrao::Ondas(larga, sulco) => (alfa(sulco, self.opaco), [3.0, larga * k, 1.5 * k, 0.0]),
        };
        let (base, tec, trama, semente) = match &self.chapa {
            Some((base, p)) => (*base, [p.mat.map_or(-1.0, |m| m as u8 as f32), p.ladrilho * k, p.relevo, q.traco * k], trama_em(p, q.cor), p.semente),
            None => ([0.0, 0.0, 1.0, 1.0], [-1.0, 1.0, 0.0, q.traco * k], 0.0, 0.0),
        };
        self.por(r, Peca { cor: q.cor, cor2, forma: self.contorno(q.forma, q.raio), linha, tec, uv: base, par: [q.giro, 6.0, trama, semente], ..Peca::zeroed() });
    }

    pub fn pano(&mut self, r: Ret, p: &Pano) {
        let k = self.k;
        let forma = self.contorno(p.forma, p.raio);
        if p.sombra > 0.0 {
            let s = p.sombra;
            let d = vec2(s * 0.12, s * 0.42);
            let opaco = p.giro == 0.0 && p.cor[3] * self.opaco > 0.999;
            self.por(r.mais(d), Peca { cor: cor(0x0B1410, 0.42 * p.cor[3]), forma, linha: [d.x * k, d.y * k, f32::from(u8::from(opaco)), 0.0], par: [p.giro, 3.0, s * k, p.semente], ..Peca::zeroed() });
        }
        // A linha tem opacidade própria: pano transparente com costura é risco de giz de alfaiate.
        let (cor2, linha) = p.costura.map_or(([0.0; 4], [0.0; 4]), |(c, rec, pt, g)| (alfa(c, self.opaco), [rec * k, pt * k, g * k * 0.5, 0.0]));
        let tec = [p.mat.map_or(-1.0, |m| m as u8 as f32), p.ladrilho * k, p.relevo, p.bisel * k];
        let brilho = match p.mat {
            Some(Mat::Metal | Mat::Chapa) => [1.0, 0.0],
            // Dois é lata impressa: o shader sabe quanto lustro sobra por cima da tinta.
            Some(Mat::Lata) => [2.0, 0.0],
            Some(Mat::Cera | Mat::Louca | Mat::Vidro | Mat::Gelo | Mat::Azulejo | Mat::Laca) => [0.0, 1.0],
            _ => [0.0; 2],
        };
        self.por(r, Peca { cor: p.cor, cor2, forma, linha, tec, uv: [trama_em(p, p.cor), brilho[0], brilho[1], 0.0], par: [p.giro, 0.0, 0.0, p.semente], ..Peca::zeroed() });
    }

    /// Cor lisa, sem textura.
    pub fn liso(&mut self, r: Ret, raio: f32, c: Cor) {
        let k = self.k;
        self.por(r, Peca { cor: c, forma: [0.0, raio * k, 0.0, 0.0], tec: [-1.0, 1.0, 0.0, 0.0], ..Peca::zeroed() });
    }

    /// Fio que vai sendo costurado: `f` de 0 a 1. Mostra em giz o que falta. A altura de `r` dá a
    /// grossura da linha e o comprimento do ponto.
    pub fn fio(&mut self, r: Ret, f: f32, linha: Cor, giz: Cor) {
        let k = self.k;
        self.por(r, Peca { cor: linha, cor2: alfa(giz, self.opaco), linha: [0.0, r.h * 2.4 * k, r.h * 0.4 * k, f.clamp(0.0, 1.0)], par: [0.0, 4.0, 0.0, 0.0], ..Peca::zeroed() });
    }
    /// O mesmo fio em volta de um círculo, do alto para a direita.
    pub fn anel(&mut self, c: Vec2, raio: f32, grosso: f32, f: f32, linha: Cor, giz: Cor) {
        let k = self.k;
        let lado = 2.0 * (raio + grosso + 1.0 / k);
        self.por(Ret::em_volta(c, lado, lado), Peca { cor: linha, cor2: alfa(giz, self.opaco), forma: [1.0, 0.0, 0.0, 0.0], linha: [0.0, grosso * 5.0 * k, grosso * k, f.clamp(0.0, 1.0)], par: [0.0, 4.0, 0.0, 0.0], ..Peca::zeroed() });
    }
    /// Cordão torcido que sai de `a`, é puxado por `b` e chega em `c`, com a sombra dele.
    pub fn cordao(&mut self, a: Vec2, b: Vec2, c: Vec2, grosso: f32, tinta: Cor) {
        let k = self.k;
        // A curva não pode ser uma reta perfeita: a conta dela divide pela barriga.
        let b = if ((a + c) * 0.5 - b).length() < 1.0 { b + 1.0 } else { b };
        let (i, s) = (a.min(b).min(c), a.max(b).max(c));
        for (borrao, cor, d) in [(4.0, cor(0x0B1410, 0.38 * tinta[3]), vec2(1.0, 3.0)), (0.0, tinta, Vec2::ZERO)] {
            let f = grosso * 0.5 + borrao * 1.5 + 2.0;
            let r = ret(i.x - f, i.y - f, s.x - i.x + 2.0 * f, s.y - i.y + 2.0 * f);
            let [a, b, c] = [a, b, c].map(|p| (p - r.meio()) * k);
            self.por(r.mais(d), Peca { cor, uv: [a.x, a.y, b.x, b.y], linha: [c.x, c.y, grosso * 0.5 * k, 0.0], par: [0.0, 5.0, borrao * k, 0.0], ..Peca::zeroed() });
        }
    }

    // ---------- letras ----------

    pub fn largura(&mut self, l: &Letra, t: &str) -> f32 {
        self.letras.largura(l.fonte, l.tam, t)
    }
    pub fn quebrar(&mut self, l: &Letra, t: &str, larg: f32) -> Vec<String> {
        self.letras.quebrar(l.fonte, l.tam, t, larg)
    }
    /// Para página pautada: a linha vai até a beira em vez de equilibrar, e a que continua perde `recuo`.
    pub fn pautar(&mut self, l: &Letra, t: &str, larg: f32, recuo: f32) -> Vec<String> {
        self.letras.pautar(l.fonte, l.tam, t, larg, recuo)
    }

    /// Escreve com a linha de base em `p`. Devolve a largura.
    pub fn texto(&mut self, p: Vec2, l: &Letra, t: &str) -> f32 {
        let larg = self.largura(l, t);
        let px = (l.tam * self.k).round().clamp(6.0, 400.0);
        // Tamanho em pixels inteiro, então o passo vem da letra já arredondada.
        let q = (p + self.desloca) * self.k;
        let (mut x, y) = (q.x - larg * self.k * l.alinha, q.y.round());
        let (cor, corte) = (alfa(l.cor, self.opaco), self.corte);
        if cor[3] <= 0.003 {
            return larg;
        }
        let ajuste = l.tam * self.k / px;
        let mut it = t.chars().peekable();
        while let Some(c) = it.next() {
            let quarto = (x * 4.0).round();
            let (ix, fase) = ((quarto / 4.0).floor(), quarto.rem_euclid(4.0) as u8);
            let g = self.letras.glifo(l.fonte, c, px as u16, fase);
            if g.w > 0 {
                let (w, h) = (g.w as f32, g.h as f32);
                let n = letras::LADO as f32;
                self.pecas.push(Peca {
                    ret: [ix + g.dx + w * 0.5, y + g.dy + h * 0.5, w * 0.5, h * 0.5],
                    cor,
                    uv: [g.x as f32 / n, g.y as f32 / n, (g.x + g.w) as f32 / n, (g.y + g.h) as f32 / n],
                    par: [0.0, 1.0, l.bordado, l.falha],
                    corte,
                    ..Peca::zeroed()
                });
            }
            x += self.letras.passo(l.fonte, c, it.peek().copied()) * px * ajuste;
        }
        larg
    }
    /// Escreve centrado na altura do retângulo, pelo olho (altura da maiúscula).
    pub fn texto_em(&mut self, r: Ret, l: &Letra, t: &str) -> f32 {
        let y = r.y + (r.h + self.letras.maiuscula(l.fonte) * l.tam) * 0.5;
        self.texto(vec2(r.x + r.w * l.alinha, y), l, t)
    }
    /// Texto corrido com `entre` pontos por linha. `p` é o canto de cima. Devolve a altura usada.
    pub fn paragrafo(&mut self, p: Vec2, l: &Letra, t: &str, larg: f32, entre: f32) -> f32 {
        let linhas = self.quebrar(l, t, larg);
        for (i, s) in linhas.iter().enumerate() {
            self.texto(vec2(p.x + larg * l.alinha, p.y + l.tam * 0.80 + i as f32 * entre), l, s);
        }
        linhas.len() as f32 * entre
    }

    // ---------- figuras ----------

    /// Guarda uma figura RGBA com cor já multiplicada pela opacidade. `w` e `h` são múltiplos de `CELULA`.
    /// O mesmo nome troca a imagem no lugar.
    pub fn guardar_figura(&mut self, gpu: &Gpu, nome: &str, w: u32, h: u32, rgba: &[u8]) {
        let (cw, ch) = (w / CELULA, h / CELULA);
        let lugar = match self.figuras.get(nome) {
            Some(l) => [l[0], l[1]],
            None => loop {
                // O canto livre onde cabe o bloco inteiro; quase sempre é 1 × 1.
                let cabe = |c: &[u32; 2]| (0..ch).all(|j| (0..cw).all(|i| self.livres.contains(&[c[0] + i, c[1] + j])));
                if let Some([x, y]) = self.livres.iter().rev().copied().find(cabe) {
                    self.livres.retain(|c| !(c[0] >= x && c[0] < x + cw && c[1] >= y && c[1] < y + ch));
                    break [x, y];
                }
                self.crescer(gpu);
            },
        };
        self.figuras.insert(nome.to_string(), [lugar[0], lugar[1], cw, ch]);
        let (mut dados, mut lw, mut lh) = (rgba.to_vec(), w, h);
        for m in 0..NIVEIS {
            gpu.fila.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.t_fig.tex, mip_level: m, origin: wgpu::Origin3d { x: (lugar[0] * CELULA) >> m, y: (lugar[1] * CELULA) >> m, z: 0 }, aspect: wgpu::TextureAspect::All },
                &dados,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: Some(lh) },
                wgpu::Extent3d { width: lw, height: lh, depth_or_array_layers: 1 },
            );
            dados = metade(&dados, lw as usize, lh as usize);
            (lw, lh) = (lw / 2, lh / 2);
        }
    }
    /// Passa as figuras para um mapa com uma vez e meia o lado.
    fn crescer(&mut self, gpu: &Gpu) {
        let antes = self.t_fig.w / CELULA;
        let n = antes * 3 / 2;
        let novo = gpu.textura_mips("figuras", n * CELULA, Fmt::Rgba8Unorm, &vec![vec![]; NIVEIS as usize]);
        let mut e = gpu.dev.create_command_encoder(&Default::default());
        for mip_level in 0..NIVEIS {
            let lado = self.t_fig.w >> mip_level;
            let de = wgpu::TexelCopyTextureInfo { mip_level, ..self.t_fig.tex.as_image_copy() };
            e.copy_texture_to_texture(de, wgpu::TexelCopyTextureInfo { mip_level, ..novo.tex.as_image_copy() }, wgpu::Extent3d { width: lado, height: lado, depth_or_array_layers: 1 });
        }
        gpu.fila.submit([e.finish()]);
        self.livres.extend((0..n * n).rev().map(|k| [k % n, k / n]).filter(|c| c[0] >= antes || c[1] >= antes));
        self.t_fig = novo;
        self.ligar(gpu);
    }
    fn ligar(&mut self, gpu: &Gpu) {
        self.grupo = montar(gpu, &self.layout, &self.b_geral, &self.b_pecas, &self.mats, &self.smp, &self.t_letra, &self.t_fig);
    }
    pub fn largar_figura(&mut self, nome: &str) {
        if let Some([x, y, w, h]) = self.figuras.remove(nome) {
            self.livres.extend((0..h).flat_map(|j| (0..w).map(move |i| [x + i, y + j])));
        }
    }
    pub fn figura(&mut self, r: Ret, nome: &str, c: Cor, giro: f32) {
        self.figura_tingida(r, nome, c, giro, [0.0; 4]);
    }
    /// `tinta.a` = 1 vira silhueta da cor pedida.
    pub fn figura_tingida(&mut self, r: Ret, nome: &str, c: Cor, giro: f32, tinta: Cor) {
        self.pedaco(r, nome, ret(0.0, 0.0, 1.0, 1.0), c, giro, tinta);
    }
    /// A foto passada para litografia: poucas tintas chapadas, a sombra em retícula, contorno e vincos pretos e a cor `fora`
    /// pontos longe deles.
    pub fn impressa(&mut self, r: Ret, nome: &str, giro: f32, fora: Vec2) {
        self.impressa_no_papel(r, nome, giro, fora, [0.0; 4]);
    }
    /// `papel.a` = 1 tira a chapa de cor: fica só a preta, em cima desta cor.
    pub fn impressa_no_papel(&mut self, r: Ret, nome: &str, giro: f32, fora: Vec2, papel: Cor) {
        if let Some([x, y, w, h]) = self.figuras.get(nome).map(|f| f.map(|v| v as f32)) {
            let k = self.k;
            self.por(r, Peca { cor: [1.0; 4], cor2: papel, linha: [fora.x * k, fora.y * k, 4.0 * k, 1.0], tec: [0.0, 0.0, 0.0, 1.5 * k], uv: [x, y, x + w, y + h], par: [giro, 2.0, 0.0, 0.0], ..Peca::zeroed() });
        }
    }
    /// Só o pedaço `parte` da figura, de 0 a 1 dentro dela, enchendo `r`. Girado, o corte acompanha a moldura.
    pub fn pedaco(&mut self, r: Ret, nome: &str, parte: Ret, c: Cor, giro: f32, tinta: Cor) {
        // Em células: quem sabe o tamanho do mapa na hora de pintar é o shader.
        if let Some([x, y, w, h]) = self.figuras.get(nome).map(|f| f.map(|v| v as f32)) {
            let uv = [x + w * parte.x, y + h * parte.y, x + w * parte.dir(), y + h * parte.baixo()];
            self.por(r, Peca { cor: c, cor2: tinta, uv, par: [giro, 2.0, 0.0, 0.0], ..Peca::zeroed() });
        }
    }

    // ---------- conversa com o jogador ----------

    /// Diz que `r` tapa o mundo: clique ali não passa.
    pub fn tapar(&mut self, r: Ret) {
        self.tapado.push(r.mais(self.desloca));
    }

    /// O mouse está em cima de `r`, e o que se pinta agora reage a ele.
    pub fn em_cima(&self, r: Ret) -> bool {
        self.ouve != Ouve::Nada && self.opaco > 0.5 && r.mais(self.desloca).tem(self.rato.p)
    }
    /// A mão está em `i`, que ocupa `r`. Um só aceso por vez: o do teclado ou o que está debaixo do mouse.
    pub fn aponta(&self, i: u64, r: Ret) -> bool {
        self.foco.map_or(self.em_cima(r), |f| f == i)
    }
    /// Área que reage a mouse e teclado.
    pub fn toque(&mut self, i: u64, r: Ret, ligado: bool) -> Toque {
        self.tapar(r);
        let ligado = ligado && self.ouve != Ouve::Nada;
        let em_cima = self.em_cima(r);
        if ligado && self.ouve == Ouve::Tudo && self.opaco > 0.5 {
            self.focaveis.push((i, r.mais(self.desloca)));
        }
        let sobre = ligado && self.aponta(i, r);
        if sobre && self.quente != Some(i) {
            self.quente = Some(i);
            self.passou = true;
        } else if !sobre && self.quente == Some(i) {
            self.quente = None;
        }
        // Clique duplo: o segundo não vale para o que acabou de nascer debaixo da mão. Em pixels, porque o tamanho da interface pode ter mudado.
        let px = self.rato.p * self.k;
        let resto = self.clique.0 != i && self.t - self.clique.1 < 0.5 && px.distance(self.clique.2) < 8.0;
        if em_cima && ligado && self.rato.apertou && !resto {
            self.ativo = Some(i);
        }
        let segura = self.ativo == Some(i) && self.rato.segura;
        let clicou = ligado && ((self.ativo == Some(i) && self.rato.soltou && em_cima) || (self.foco == Some(i) && self.rato.confirma));
        if self.ativo == Some(i) && self.rato.soltou {
            self.ativo = None;
        }
        self.clicou |= clicou;
        if clicou && self.rato.soltou {
            self.clique = (i, self.t, px);
        }
        let calor = self.mola(i, if segura { 0.6 } else if sobre { 1.0 } else { 0.0 }, 16.0);
        Toque { sobre, clicou, segura, calor }
    }
    /// O botão que acabou de passar por `toque` é o principal da tela: o Enter aperta ele, e as setas partem dele.
    pub fn principal(&mut self, i: u64) {
        if self.focaveis.last().is_some_and(|x| x.0 == i) {
            self.principal = Some(i);
        }
    }
    /// Contorno de quem está com o foco do teclado.
    pub fn em_foco(&self, i: u64) -> bool {
        self.foco == Some(i)
    }
    /// Para as provas: o que o último quadro pintou, na ordem. Onde, em pontos; de que cor; e se é letra.
    pub fn pintado(&self) -> impl Iterator<Item = (Ret, Cor, bool)> + '_ {
        self.pecas.iter().map(|p| {
            let [x, y, w, h] = p.ret.map(|v| v / self.k);
            (ret(x - w, y - h, 2.0 * w, 2.0 * h), p.cor, p.par[1] == 1.0)
        })
    }
    /// Para as provas: o que a mão e as setas alcançam neste quadro.
    pub fn alcancavel(&self) -> &[(u64, Ret)] {
        &self.focaveis
    }

    /// Pinta por cima de tudo que já foi e ainda será pintado neste quadro (dica, mão).
    pub fn no_topo<R>(&mut self, f: impl FnOnce(&mut Tela) -> R) -> R {
        let antes = std::mem::take(&mut self.pecas);
        let guarda = (self.opaco, self.desloca, self.corte);
        (self.opaco, self.desloca, self.corte) = (1.0, Vec2::ZERO, SEM_CORTE);
        let r = f(self);
        let novas = std::mem::replace(&mut self.pecas, antes);
        self.topo.extend(novas);
        (self.opaco, self.desloca, self.corte) = guarda;
        r
    }
    /// Pinta deslocado e mais transparente (entrada e saída de painel).
    pub fn grupo<R>(&mut self, opaco: f32, desloca: Vec2, f: impl FnOnce(&mut Tela) -> R) -> R {
        let guarda = (self.opaco, self.desloca);
        self.opaco *= opaco;
        self.desloca += desloca;
        let r = f(self);
        (self.opaco, self.desloca) = guarda;
        r
    }
    /// Pinta tudo torto, girado em volta de `pivo`. O recorte continua reto.
    pub fn girado<R>(&mut self, pivo: Vec2, giro: f32, f: impl FnOnce(&mut Tela) -> R) -> R {
        let antes = self.pecas.len();
        let s = f(self);
        let (c, d) = ((pivo + self.desloca) * self.k, Vec2::from_angle(giro));
        for p in &mut self.pecas[antes..] {
            let q = c + d.rotate(vec2(p.ret[0], p.ret[1]) - c);
            (p.ret[0], p.ret[1]) = (q.x, q.y);
            p.par[0] += giro;
        }
        s
    }
    /// Pinta só o que cair dentro de `r`.
    pub fn recortado<R>(&mut self, r: Ret, f: impl FnOnce(&mut Tela) -> R) -> R {
        let guarda = self.corte;
        let r = r.mais(self.desloca);
        self.corte = [guarda[0].max(r.x * self.k), guarda[1].max(r.y * self.k), guarda[2].min(r.dir() * self.k), guarda[3].min(r.baixo() * self.k)];
        let s = f(self);
        self.corte = guarda;
        s
    }
    /// Pinta só o que cair fora de `r`. É para o pano grande que outro vai tapar quase todo: o miolo não custa
    /// nada à placa. `f` roda quatro vezes, uma por beira.
    pub fn fora_de(&mut self, r: Ret, mut f: impl FnMut(&mut Tela)) {
        const L: f32 = 1e5;
        for q in [ret(-L, -L, 2.0 * L, L + r.y), ret(-L, r.baixo(), 2.0 * L, L), ret(-L, r.y, L + r.x, r.h), ret(r.dir(), r.y, L, r.h)] {
            self.recortado(q, &mut f);
        }
    }

    /// Envia tudo e desenha por cima de `alvo`.
    pub fn pintar(&mut self, gpu: &Gpu, e: &mut wgpu::CommandEncoder, alvo: &wgpu::TextureView) {
        self.pecas.append(&mut self.topo);
        if let Some((a, z)) = self.letras.sujo.take() {
            let l = letras::LADO;
            gpu.fila.write_texture(
                wgpu::TexelCopyTextureInfo { origin: wgpu::Origin3d { x: 0, y: a, z: 0 }, ..self.t_letra.tex.as_image_copy() },
                &self.letras.bits[(a * l) as usize..(z * l) as usize],
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(l), rows_per_image: None },
                wgpu::Extent3d { width: l, height: z - a, depth_or_array_layers: 1 },
            );
        }
        if self.pecas.is_empty() {
            return;
        }
        let tam = size_of_val(&self.pecas[..]) as u64;
        if tam > self.b_pecas.size() {
            self.b_pecas = gpu.buffer("pecas", tam.next_power_of_two(), Uso::STORAGE);
            self.ligar(gpu);
        }
        gpu.fila.write_buffer(&self.b_pecas, 0, cast_slice(&self.pecas));
        gpu.fila.write_buffer(&self.b_geral, 0, cast_slice(&[self.w * self.k, self.h * self.k, self.t, self.k]));
        let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tela"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: alvo, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
            ..Default::default()
        });
        p.set_pipeline(&self.pipe);
        p.set_bind_group(0, &self.grupo, &[]);
        p.draw(0..4, 0..self.pecas.len() as u32);
    }
}

const SEM_CORTE: [f32; 4] = [-1e6, -1e6, 1e6, 1e6];

/// Quanto da trama aparece nesta cor. Na lata pintada de escuro o risco, que é metal claro, grita: ela mostra metade.
fn trama_em(p: &Pano, c: Cor) -> f32 {
    let escura = matches!(p.mat, Some(Mat::Lata)) && c[..3].iter().all(|v| *v < 0.25);
    if escura { p.trama * 0.5 } else { p.trama }
}

/// Encolhe uma imagem RGBA pela metade.
fn metade(d: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut s = Vec::with_capacity(d.len() / 4);
    for y in 0..h / 2 {
        for x in 0..w / 2 {
            for c in 0..4 {
                let p = |i: usize, j: usize| d[((y * 2 + j) * w + x * 2 + i) * 4 + c] as u32;
                s.push(((p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1) + 2) / 4) as u8);
            }
        }
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn montar(gpu: &Gpu, l: &wgpu::BindGroupLayout, geral: &wgpu::Buffer, pecas: &wgpu::Buffer, mats: &[wgpu::TextureView; 2], smp: &[wgpu::Sampler; 2], letra: &motor::gpu::Alvo, fig: &motor::gpu::Alvo) -> wgpu::BindGroup {
    use wgpu::BindingResource as R;
    gpu.grupo(l, &[geral.as_entire_binding(), pecas.as_entire_binding(), R::TextureView(&mats[0]), R::TextureView(&mats[1]), R::Sampler(&smp[0]), R::TextureView(&letra.v), R::TextureView(&fig.v), R::Sampler(&smp[1])])
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mapa_de_figuras_cresce_sem_perder_as_antigas() {
        let gpu = Gpu::sem_janela().expect("placa de vídeo");
        let liso = gpu.textura_lista("liso", 1, Fmt::Rgba8Unorm, &[vec![vec![255; 4]]]);
        let mut t = Tela::nova(&gpu, [&liso; 2], Fmt::Rgba8Unorm);
        t.comecar(1500, 1080, 1.0, 0.016, Rato::default());
        let nomes: Vec<String> = (0..FIG * FIG + 20).map(|k| k.to_string()).collect();
        for (k, nome) in nomes.iter().enumerate() {
            t.guardar_figura(&gpu, nome, CELULA, CELULA, &[k as u8, 200, 90, 255].repeat((CELULA * CELULA) as usize));
            // Pedida antes de o mapa crescer, tem de sair igual às outras.
            t.figura(ret(k as f32 * 10.0, 0.0, 10.0, 10.0), nome, [1.0; 4], 0.0);
        }
        let alvo = gpu.alvo("prova", 1500, 1080, Fmt::Rgba8Unorm);
        let mut e = gpu.dev.create_command_encoder(&Default::default());
        t.pintar(&gpu, &mut e, &alvo.v);
        gpu.fila.submit([e.finish()]);
        let foto = gpu.ler_pixels(&alvo);
        for k in 0..nomes.len() {
            assert_eq!(foto[(5 * 1500 + k * 10 + 5) * 4..][..3], [k as u8, 200, 90], "figura {k}");
        }
    }
}
