//! Tempo: a cadência entre poses-chave, o sorteio fixo e as piscadas.
use crate::{Ator, Gesto, duracao};
use std::f32::consts::{PI, TAU};

/// Quadros por segundo em que o jogo mostra as poses.
pub const QPS: f32 = 12.0;

/// Como se chega a uma pose-chave.
#[derive(Clone, Copy)]
pub enum Ritmo {
    /// Velocidade constante.
    Reto,
    /// Sai e chega devagar.
    Macio,
    /// Começa parado e acelera: queda, golpe.
    Arranca,
    /// Sai de repente e chega freando: soltar, largar.
    Freia,
    /// Passa do ponto e volta: estalo com acomodação.
    Estala,
}

impl Ritmo {
    pub fn em(self, k: f32) -> f32 {
        let r = 1.0 - k;
        match self {
            Ritmo::Reto => k,
            Ritmo::Macio => k * k * (3.0 - 2.0 * k),
            Ritmo::Arranca => k * k,
            Ritmo::Freia => 1.0 - r * r,
            Ritmo::Estala => 1.0 + r * r * (1.7 - 2.7 * r),
        }
    }
}

/// O momento de um gesto, contado em quadros de 1/12 s, que é como o jogo o mostra.
#[derive(Clone, Copy)]
pub struct Instante {
    /// Quadro dentro da volta, com fração.
    pub q: f32,
    /// Quadros da volta inteira.
    pub fim: f32,
    /// Quantas voltas já passaram.
    pub volta: u32,
    pub a: Ator,
    /// Comprimento da perna, do tronco e do braço e largura dos ombros em relação ao boneco padrão.
    pub perna: f32,
    pub tronco: f32,
    pub largo: f32,
    pub braco: f32,
    /// Altura do corpo todo. Com ela cresce a altura do que está preso à `Raiz`.
    pub altura: f32,
    /// Quanto a bacia baixa por u de `quadril.y` negativo.
    pub desce: f32,
    /// Chão andado em uma volta, em u.
    pub passo: f32,
}

impl Instante {
    /// Uma a cada `n` voltas. Cada um começa a contar de um ponto diferente.
    pub fn vez(&self, n: u32) -> bool {
        self.variante(n) == n - 1
    }
    /// Número de 0 a `n` − 1 que muda a cada volta.
    pub fn variante(&self, n: u32) -> u32 {
        (self.volta + (self.a.fase * n as f32) as u32) % n
    }
    /// Metade das pessoas faz o gesto espelhado.
    pub fn canhoto(&self) -> bool {
        (self.a.fase * 7.0).fract() >= 0.5
    }
    /// O `quadril.y` que deixa a bacia a `alto` u do chão.
    pub fn quadril_a(&self, alto: f32) -> f32 {
        let y = alto - 0.28 * self.perna;
        y / if y < 0.0 { self.desce } else { self.perna }
    }
    /// O que a postura de velho ou cansado tira da altura do quadril. Sentado, é preciso devolver: o banco não cede.
    pub fn murcha(&self) -> f32 {
        0.012 * (self.a.velho + self.a.cansaco)
    }
    /// A mesma pessoa no começo de outro gesto: é a pose em que uma passagem termina.
    pub fn no_comeco(&self, g: Gesto) -> Instante {
        Instante { q: 0.0, fim: duracao(g) * QPS, volta: 0, ..*self }
    }
    /// A mesma pessoa no fim de um gesto que não repete.
    pub fn no_fim(&self, g: Gesto) -> Instante {
        let fim = duracao(g) * QPS;
        Instante { q: fim, fim, volta: 0, ..*self }
    }
}

/// De 0 a 1 entre os quadros `a` e `b`, saindo e chegando devagar.
pub fn sobe(q: f32, a: f32, b: f32) -> f32 {
    Ritmo::Macio.em(((q - a) / (b - a)).clamp(0.0, 1.0))
}
/// Vai a 1 e volta a 0 entre os quadros `a` e `b`; fora deles é 0.
pub fn lombada(q: f32, a: f32, b: f32) -> f32 {
    (PI * ((q - a) / (b - a)).clamp(0.0, 1.0)).sin().max(0.0)
}
/// Seno de período `p` quadros.
pub fn onda(q: f32, p: f32) -> f32 {
    (TAU * q / p).sin()
}
/// Troca de lado a cada quadro: tremedeira.
pub fn treme(q: f32) -> f32 {
    (PI * q).cos()
}

/// Sorteio fixo de 0 a 1.
fn sorte(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// Piscada em hora irregular, a cada 3 s mais ou menos. Nunca cai na emenda de uma volta de `dur` s.
pub fn pisca(t: f32, dur: f32, fase: f32) -> f32 {
    // Volta curta: uma piscada a cada tantas voltas. Volta comprida: várias em cada uma.
    let voltas = (3.0 / dur).round().max(1.0) as u32;
    let partes = (dur / 3.0).round().max(1.0) as u32;
    let pedaco = dur / partes as f32;
    let k = (t / pedaco) as u32;
    let semente = (fase * 997.0) as u32;
    if voltas > 1 && (sorte(k / voltas, semente) * voltas as f32) as u32 != k % voltas {
        return 0.0;
    }
    let centro = 0.14 + sorte(k, semente + 1) * (pedaco - 0.28);
    ((0.13 - (t - k as f32 * pedaco - centro).abs()) / 0.05).clamp(0.0, 1.0)
}
