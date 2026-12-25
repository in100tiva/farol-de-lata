//! O que o jogo entrega ao motor a cada quadro.
use crate::clima::Clima;
use crate::facho::Facho;
use crate::malhas::Id;
use forja::material::Mat;
use glam::camera::rh::{proj::directx, view};
use glam::{Affine3A, Mat4, Vec2, Vec3, Vec4};
use rayon::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub olho: Vec3,
    pub alvo: Vec3,
    /// Abertura vertical em graus. Entre 24 e 34 parece foto de miniatura.
    pub fov: f32,
    /// Distância em foco; `None` = distância até `alvo`.
    pub foco: Option<f32>,
    /// Força do desfoque de miniatura, 0..1.
    pub desfoque: f32,
    /// Só aparece o que está entre estas duas distâncias do olho, em u. Para encostar em parede, `perto` 0,05.
    pub perto: f32,
    pub longe: f32,
}

impl Camera {
    /// Olho comum, sem foco de miniatura: em primeira ou terceira pessoa, de lado ou de cima.
    pub fn nova(olho: Vec3, alvo: Vec3, fov: f32) -> Camera {
        Camera { olho, alvo, fov, foco: None, desfoque: 0.0, perto: 1.0, longe: 220.0 }
    }
    /// Câmera de maquete, que gira em volta de um ponto do chão e desfoca o resto.
    pub fn em_volta(alvo: Vec3, dist: f32, giro: f32, inclina: f32, fov: f32) -> Camera {
        let (g, i) = (giro.to_radians(), inclina.to_radians());
        Camera { desfoque: 1.0, ..Camera::nova(alvo + Vec3::new(g.sin() * i.cos(), i.sin(), g.cos() * i.cos()) * dist, alvo, fov) }
    }
    /// O lado de cima. Olhando reto para baixo, o alto da tela é o fundo do mundo (-z).
    fn cima(&self) -> Vec3 {
        let f = self.alvo - self.olho;
        if f.x.hypot(f.z) < f.y.abs() * 1e-3 { Vec3::NEG_Z } else { Vec3::Y }
    }
    pub fn vista(&self) -> Mat4 {
        view::look_at_mat4(self.olho, self.alvo, self.cima())
    }
    pub fn projecao(&self, aspecto: f32) -> Mat4 {
        directx::perspective(self.fov.to_radians(), aspecto, self.perto, self.longe)
    }
    /// Até a beira direita da tela, até a de cima e para a frente, a 1 u do olho: a direção de um ponto da tela
    /// é a soma dos três. A inversa da projeção daria o mesmo, mas perde a precisão com `perto` pequeno.
    pub fn eixos(&self, aspecto: f32) -> [Vec3; 3] {
        let frente = (self.alvo - self.olho).normalize();
        let direita = frente.cross(self.cima()).normalize();
        let t = (self.fov.to_radians() * 0.5).tan();
        [direita * t * aspecto, direita.cross(frente) * t, frente]
    }
    /// Raio do mouse: origem e direção, com `uv` de 0 a 1 a partir do canto de cima à esquerda.
    pub fn raio(&self, uv: Vec2, aspecto: f32) -> (Vec3, Vec3) {
        let [x, y, z] = self.eixos(aspecto);
        (self.olho, (x * (uv.x * 2.0 - 1.0) + y * (1.0 - uv.y * 2.0) + z).normalize())
    }
    /// Onde um ponto do mundo cai na tela (0..1) e a que distância; `None` se estiver atrás.
    pub fn na_tela(&self, p: Vec3, aspecto: f32) -> Option<(Vec2, f32)> {
        let c = self.projecao(aspecto) * self.vista() * p.extend(1.0);
        (c.w > 0.0).then(|| (Vec2::new(c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5), c.w))
    }
}

/// Uma cópia de um modelo no mundo.
#[derive(Clone, Copy, Debug)]
pub struct Corpo {
    pub malha: Id,
    pub m: Affine3A,
    /// Posição no quadro anterior, para a suavização no tempo. Só quem tem ossos informa; a dos outros o motor lembra.
    pub ant: Affine3A,
    pub tinta: Vec3,
    /// Abaixo de 1 vira pontilhado (prévia de construção). A sombra não acompanha: veja `sombra`.
    pub opacidade: f32,
    /// Quanto as partes com luz própria brilham.
    pub aceso: f32,
    /// Altura já erguida, em u; `f32::MAX` = pronto.
    pub erguido: f32,
    pub realce: f32,
    /// Começo e quantidade em `Cena::ossos`. Os do quadro anterior vêm logo depois dos atuais.
    pub ossos: Option<(u32, u32)>,
    pub sombra: bool,
    /// Troca de forma inteira, como a chama: a imagem do quadro anterior não serve de base para esta.
    pub muda: bool,
    /// Quanto guarda a própria cor onde `Clima::cor_no_escuro` a tira dos outros, 0..1.
    pub viva: f32,
}

impl Corpo {
    pub fn novo(malha: Id, m: Affine3A) -> Self {
        Corpo { malha, m, ant: m, tinta: Vec3::ONE, opacidade: 1.0, aceso: 0.0, erguido: f32::MAX, realce: 0.0, ossos: None, sombra: true, muda: false, viva: 0.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lampada {
    pub p: Vec3,
    pub cor: Vec3,
    pub raio: f32,
}

/// Desenho rente ao chão.
#[derive(Clone, Copy, Debug)]
pub enum Marca {
    /// Anel tracejado em volta de quem está escolhido.
    Anel { p: Vec2, raio: f32, tracos: f32, cor: Vec4 },
    Alcance { p: Vec2, raio: f32, cor: Vec4 },
    /// Fatia de `Alcance` virada para `rumo`, com `abre` graus de ponta a ponta: o que alguém vê, onde o golpe pega.
    Leque { p: Vec2, raio: f32, rumo: Vec2, abre: f32, cor: Vec4 },
    Sombra { p: Vec2, raio: f32, cor: Vec4 },
    /// `f` vai de 0 a 1 enquanto a onda abre.
    Onda { p: Vec2, raio: f32, f: f32, cor: Vec4 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    /// Tufo macio: fumaça e poeira.
    Algodao,
    /// Miolo aceso com clarão em volta: faísca e vaga-lume.
    Ponto,
    /// Mancha simples: floco, gota, folha solta.
    Cisco,
}

#[derive(Clone, Copy, Debug)]
pub struct Particula {
    pub p: Vec3,
    pub tam: f32,
    pub cor: Vec4,
    pub tipo: Tipo,
    pub semente: f32,
    /// Com força, a partícula é luz: soma, e em zero some. Sem ela é matéria: cobre o que está atrás.
    pub luz: Option<f32>,
    /// Quantas vezes mais alta que larga na tela, e quanto se inclina, em radianos: chuva é fina, comprida e torta.
    /// Positivo, `giro` leva a ponta de cima para a esquerda.
    pub estica: f32,
    pub giro: f32,
}
impl Particula {
    pub fn nova(tipo: Tipo, p: Vec3, tam: f32, cor: Vec4) -> Particula {
        Particula { p, tam, cor, tipo, semente: 0.0, luz: None, estica: 1.0, giro: 0.0 }
    }
    /// Risco reto de `de` até `ate`, visto de `olho`, com meia grossura `fino`: tiro, laser, rastro, rota no mar.
    /// Curto perto da distância até o olho: o que vai para o fundo da tela se parte em pedaços.
    pub fn risco(tipo: Tipo, de: Vec3, ate: Vec3, fino: f32, cor: Vec4, olho: Vec3) -> Particula {
        let (meio, d) = ((de + ate) * 0.5, ate - de);
        // A partícula encara o olho, e não a tela: medido nos eixos da câmera, o risco entortaria na beira da imagem.
        let frente = (olho - meio).normalize();
        let lado = Vec3::Y.cross(frente).normalize();
        let (x, y) = (d.dot(lado), d.dot(frente.cross(lado)));
        Particula { estica: x.hypot(y) * 0.5 / fino, giro: (-x).atan2(y), ..Particula::nova(tipo, meio, fino, cor) }
    }
}

#[derive(Clone, Debug)]
pub struct Cena {
    /// Segundos desde o começo e desde o quadro anterior.
    pub t: f32,
    pub dt: f32,
    pub camera: Camera,
    pub clima: Clima,
    /// Meio do que importa agora, em x e z: em volta dele há sombra do sol, lâmpadas e o anel de neblina.
    /// Na maquete fica na origem; se a câmera viaja, vai com o personagem.
    pub centro: Vec2,
    /// Altura do chão em `centro`: importa em montanha e em fase que sobe.
    pub piso: f32,
    /// Lado do quadrado com sombra do sol, em u; as lâmpadas alcançam uma vez e meia isto. Maior cobre mais
    /// mundo, com a borda da sombra mais mole.
    pub area: f32,
    /// Direção no chão e força do vento.
    pub vento: Vec2,
    pub vento_forca: f32,
    pub corpos: Vec<Corpo>,
    pub ossos: Vec<Affine3A>,
    pub lampadas: Vec<Lampada>,
    /// Luz em cone, com sombra: lanterna, farol, holofote. Valem os 8 mais fortes que aparecem.
    pub fachos: Vec<Facho>,
    pub marcas: Vec<Marca>,
    pub particulas: Vec<Particula>,
    /// Quem afasta o mato: x, z, raio, força.
    pub empurra: Vec<Vec4>,
    /// Sem chão, mato nem céu: só os corpos (retrato e ícone).
    pub vazia: bool,
}

impl Cena {
    pub fn nova(camera: Camera, clima: Clima) -> Self {
        Cena {
            t: 0.0,
            dt: 1.0 / 60.0,
            camera,
            clima,
            centro: Vec2::ZERO,
            piso: 0.0,
            area: 64.0,
            vento: Vec2::new(0.8, 0.6),
            vento_forca: 1.0,
            corpos: vec![],
            ossos: vec![],
            lampadas: vec![],
            fachos: vec![],
            marcas: vec![],
            particulas: vec![],
            empurra: vec![],
            vazia: false,
        }
    }
}

/// Um chão: o material e as duas cores lineares entre as quais ele varia, em manchas largas.
#[derive(Clone, Copy, Debug)]
pub struct Camada {
    pub mat: Mat,
    pub tons: [Vec3; 2],
}
impl Camada {
    /// Chão de uma cor só, um quarto mais escura aqui e um quarto mais clara ali.
    pub fn de(mat: Mat, cor: Vec3) -> Camada {
        Camada { mat, tons: [cor * 0.75, cor * 1.25] }
    }
}

/// O chão do mundo. Uma vez por partida; a máscara muda quando algo é construído.
/// O padrão não tem chão: serve para interior e fase feitos só de modelos.
#[derive(Clone, Debug)]
pub struct Terreno {
    pub lado: f32,
    /// Pontos por lado da grade de alturas (linha = z).
    pub n: u32,
    pub altura: Vec<f32>,
    /// Pontos por lado da máscara. R, G e B dizem quanto há de cada uma das três primeiras camadas; A é a
    /// sombra de contato (255 = aberto).
    pub m: u32,
    pub mascara: Vec<[u8; 4]>,
    /// As três da máscara e, por último, o chão molhado: a beira e o fundo da água.
    pub camadas: [Camada; 4],
    /// Altura da água. Mundo seco: `f32::MIN`.
    pub agua_y: f32,
    /// Vértices da água: posição, direção da correnteza, u já andados e u de lado a partir do eixo. Quem enche é
    /// `com_mar` ou `com_riacho`.
    pub agua: Vec<[f32; 7]>,
    pub agua_i: Vec<u32>,
}

impl Default for Terreno {
    fn default() -> Terreno {
        let v = Vec3::new;
        Terreno {
            lado: 96.0,
            n: 0,
            altura: vec![],
            m: 0,
            mascara: vec![],
            camadas: [
                Camada::de(Mat::Terra, v(0.205, 0.128, 0.072)),
                Camada { mat: Mat::Relva, tons: [v(0.066, 0.092, 0.024), v(0.118, 0.120, 0.030)] },
                Camada { mat: Mat::Folhico, tons: [v(0.133, 0.0616, 0.0252), v(0.247, 0.1144, 0.0468)] },
                Camada { mat: Mat::Lodo, tons: [v(0.120, 0.092, 0.060); 2] },
            ],
            agua_y: -0.40,
            agua: vec![],
            agua_i: vec![],
        }
    }
}

impl Terreno {
    /// Terreno quadrado a partir de duas funções do lugar: a altura e a mistura, que são as três primeiras
    /// camadas e a sombra de contato, de 0 a 1.
    pub fn novo(lado: f32, n: u32, m: u32, altura: impl Fn(Vec2) -> f32 + Sync, mistura: impl Fn(Vec2) -> [f32; 4] + Sync) -> Terreno {
        let em = |k: u32, l: u32| Vec2::new((k % l) as f32, (k / l) as f32);
        Terreno {
            lado,
            n,
            altura: (0..n * n).into_par_iter().map(|k| altura((em(k, n) / (n - 1) as f32 - 0.5) * lado)).collect(),
            m,
            mascara: (0..m * m).into_par_iter().map(|k| mistura(((em(k, m) + 0.5) / m as f32 - 0.5) * lado).map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)).collect(),
            ..Default::default()
        }
    }
    /// Cobre o mundo com água parada na altura `agua_y`: mar, ou lago onde o chão desce mais que ela.
    pub fn com_mar(mut self) -> Terreno {
        (self.agua, self.agua_i) = crate::agua::lencol(self.agua_y);
        self
    }
    /// Água que corre pelos pontos de `eixo`, na altura `agua_y`. Cave o leito em `altura` e dê uma `largura`
    /// maior que ele. Um mundo tem mar ou riacho, não os dois.
    pub fn com_riacho(mut self, eixo: &[Vec2], largura: f32) -> Terreno {
        (self.agua, self.agua_i) = crate::agua::fita(eixo, largura, self.agua_y);
        self
    }
}

/// Uma planta no chão. Balança e abre caminho sozinha.
#[derive(Clone, Copy, Debug)]
pub struct Planta {
    pub tipo: u16,
    pub p: Vec3,
    pub escala: f32,
    pub cor: Vec3,
    pub giro: f32,
}

/// Seis planos do campo de visão, para descartar o que não aparece.
pub struct Campo([Vec4; 6]);
impl Campo {
    pub fn novo(vp: Mat4) -> Self {
        let r = [vp.row(0), vp.row(1), vp.row(2), vp.row(3)];
        Campo([r[3] + r[0], r[3] - r[0], r[3] + r[1], r[3] - r[1], r[2], r[3] - r[2]].map(|p| p / p.truncate().length()))
    }
    pub fn ve(&self, c: Vec3, raio: f32) -> bool {
        self.0.iter().all(|p| p.truncate().dot(c) + p.w > -raio)
    }
    /// O mesmo para a caixa de um corpo: tronco alto ao lado da câmera cabe numa esfera que a tela toca,
    /// mas a caixa dele não.
    pub fn ve_caixa(&self, m: &Affine3A, centro: Vec3, meia: Vec3) -> bool {
        let (c, e) = (m.transform_point3(centro), m.matrix3);
        self.0.iter().all(|p| {
            let n = p.truncate();
            let raio = [e.x_axis, e.y_axis, e.z_axis].iter().zip(meia.to_array()).map(|(e, h)| (n.dot(Vec3::from(*e)) * h).abs()).sum::<f32>();
            n.dot(c) + p.w > -raio
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mouse_e_tela_sao_inversos() {
        let c = Camera::em_volta(Vec3::new(2.0, 0.5, -3.0), 28.0, 35.0, 42.0, 30.0);
        // Longe da origem com o olho rente à parede, e olhando reto para baixo.
        let rente = Camera { perto: 0.05, longe: 400.0, ..Camera::nova(Vec3::new(500.0, 1.0, 300.0), Vec3::new(501.0, 0.9, 299.0), 70.0) };
        for c in [c, rente, Camera::em_volta(Vec3::X * 40.0, 30.0, 0.0, 90.0, 40.0)] {
            for uv in [Vec2::new(0.5, 0.5), Vec2::new(0.1, 0.8), Vec2::new(0.95, 0.2)] {
                let (o, d) = c.raio(uv, 16.0 / 9.0);
                let (volta, _) = c.na_tela(o + d * 20.0, 16.0 / 9.0).unwrap();
                assert!(volta.distance(uv) < 1e-3, "{uv} virou {volta}");
            }
        }
        assert!(c.na_tela(c.olho + (c.olho - c.alvo), 1.0).is_none());
        let f = Campo::novo(c.projecao(1.7) * c.vista());
        assert!(f.ve(c.alvo, 0.1) && !f.ve(c.olho * 3.0, 1.0));
        // Poste fino e alto ao lado da câmera: a esfera passa, a caixa não.
        let lado = c.olho + (c.olho - c.alvo).cross(Vec3::Y).normalize() * 6.0;
        let m = Affine3A::from_translation(lado);
        assert!(f.ve(lado, 12.0) && !f.ve_caixa(&m, Vec3::ZERO, Vec3::new(0.5, 12.0, 0.5)));
        assert!(f.ve_caixa(&Affine3A::from_translation(c.alvo), Vec3::ZERO, Vec3::ONE));
    }

    #[test]
    fn risco_vai_de_ponta_a_ponta() {
        let c = Camera::em_volta(Vec3::new(2.0, 0.5, -3.0), 28.0, 35.0, 42.0, 30.0);
        for (de, ate) in [(Vec3::ZERO, Vec3::X), (Vec3::new(9.0, 0.3, 4.0), Vec3::new(8.5, 0.3, 3.2)), (Vec3::new(-7.0, 2.0, 1.0), Vec3::new(-7.0, 0.5, 1.4))] {
            let p = Particula::risco(Tipo::Cisco, de, ate, 0.05, Vec4::ONE, c.olho);
            // Onde `vs_part`, em efeitos.wgsl, põe a ponta de cima.
            let frente = (c.olho - p.p).normalize();
            let lado = Vec3::Y.cross(frente).normalize();
            let r = Vec2::from_angle(p.giro).rotate(Vec2::new(0.0, p.estica)) * p.tam;
            let [a, b] = [p.p + lado * r.x + frente.cross(lado) * r.y, ate].map(|p| c.na_tela(p, 1.7).unwrap().0);
            assert!(a.distance(b) < 2e-3, "de {de} até {ate}: a ponta caiu em {a}, e não em {b}");
        }
    }
}
