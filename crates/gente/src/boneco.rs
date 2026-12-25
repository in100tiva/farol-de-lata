//! O molde de cada um: volumes do corpo e do rosto que `Medidas` não guarda.
use crate::aparencia::{Aparencia, Cara};
use forja::esqueleto::{Medidas, Osso, Repouso};
use forja::prelude::*;

/// O que toda parte precisa saber: quem é, as medidas, os ossos em repouso e as réguas.
pub struct Boneco {
    pub a: Aparencia,
    pub m: Medidas,
    pub r: Repouso,
    /// Altura da cabeça e meia largura do ombro, em u: as réguas do rosto e do corpo.
    pub h: f32,
    pub l: f32,
    /// Régua de botão, linha e grossura de pano. 1 = boneco de 1 u e três cabeças, como `mao` e `pe`.
    pub k: f32,
    pub mao: f32,
    pub pe: f32,
    /// Meias medidas do peito, da barriga e da bacia.
    pub peito: Vec3,
    pub barriga: Vec3,
    pub bacia: Vec3,
    /// Meia largura do crânio, raio do olho, boca (largura, abertura) e nariz (meias medidas), em alturas de cabeça.
    pub largo: f32,
    pub olho: f32,
    pub boca: Vec2,
    pub nariz: Vec3,
    /// Altura da pálpebra aberta, em graus acima do centro do olho: baixo = sono.
    pub palpebra: f32,
    /// Graus de cada sobrancelha (esquerda, direita): positivo = brava, negativo = aflita.
    pub cenho: [f32; 2],
    /// Quanto os cantos da boca sobem; negativo = emburrada.
    pub sorriso: f32,
}

impl Boneco {
    pub fn novo(a: &Aparencia) -> Self {
        let m = a.medidas();
        let (l, t, q, g, crianca) = (m.ombro, m.tronco, a.barriga, m.ombro / 0.175, 1.0 - degrau(8.0, 17.0, a.idade));
        let (palpebra, cenho, boca, sorriso) = match a.cara {
            Cara::Serena => (38.0, [-2.0, 2.0], vec2(0.23, 0.09), 0.3),
            Cara::Alegre => (46.0, [-10.0, -8.0], vec2(0.32, 0.15), 0.55),
            Cara::Brava => (32.0, [26.0, 23.0], vec2(0.24, 0.08), -0.5),
            Cara::Aflita => (56.0, [-24.0, -20.0], vec2(0.19, 0.10), -0.5),
            Cara::Cansada => (17.0, [-13.0, -9.0], vec2(0.21, 0.09), -0.1),
        };
        // Batata, comprido, arrebitado ou de botão.
        let nariz = *Dado::novo(a.semente ^ 0x4E).escolhe(&[vec3(0.098, 0.085, 0.10), vec3(0.075, 0.085, 0.13), vec3(0.082, 0.070, 0.09), vec3(0.090, 0.095, 0.115)]);
        Boneco {
            a: *a,
            m,
            r: m.repouso(),
            h: m.cabeca,
            l,
            k: 0.5 * (g + a.altura),
            mao: 0.45 * g + 0.5 * a.altura,
            pe: m.pe / 0.0448,
            peito: vec3(l * 0.86, t * 0.34, l * 0.70),
            barriga: vec3(l * (0.78 + 0.36 * q), t * (0.36 + 0.05 * q), l * (0.62 + 0.46 * q)),
            bacia: vec3(l * (0.84 + 0.20 * q), t * 0.27, l * (0.66 + 0.30 * q)),
            largo: a.largo(),
            olho: 0.094 + 0.024 * crianca,
            boca,
            nariz: nariz * (1.0 - 0.22 * crianca + 0.28 * a.velho()),
            palpebra: palpebra - 6.0 * a.velho(),
            cenho,
            sorriso,
        }
    }
    pub fn em(&self, o: Osso) -> Vec3 {
        self.r[o as usize]
    }
    /// Ombro, cotovelo e punho de um lado (`lado` > 0 = esquerdo): o osso e onde ele fica.
    pub fn braco(&self, lado: f32) -> [(u8, Vec3); 3] {
        self.tres(par(lado, Osso::BracoE, Osso::BracoD))
    }
    /// Coxa, joelho e tornozelo, do mesmo jeito.
    pub fn perna(&self, lado: f32) -> [(u8, Vec3); 3] {
        self.tres(par(lado, Osso::CoxaE, Osso::CoxaD))
    }
    fn tres(&self, raiz: Osso) -> [(u8, Vec3); 3] {
        [0, 1, 2].map(|k| raiz as u8 + k).map(|o| (o, self.r[o as usize]))
    }
    /// Ponto da cabeça em alturas de cabeça, a partir do pescoço.
    pub fn rosto(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.em(Osso::Cabeca) + vec3(x, y, z) * self.h
    }
    /// Altura no tronco: 0 = quadril, 1 = pescoço.
    pub fn tronco_y(&self, q: f32) -> f32 {
        self.m.perna + self.m.tronco * q
    }
    /// Dado próprio de cada parte: mexer numa não muda as outras.
    pub fn dado(&self, parte: u64) -> Dado {
        Dado::novo(self.a.semente.wrapping_mul(31).wrapping_add(parte * 7919))
    }
    /// Semente de relevo de uma parte. Esquerda e direita saem diferentes.
    pub fn grao(&self, parte: u64, lado: f32) -> u32 {
        self.dado(parte + if lado > 0.0 { 1000 } else { 0 }).u()
    }
}

/// O osso do lado esquerdo (`lado` > 0) ou o do direito.
pub fn par(lado: f32, e: Osso, d: Osso) -> Osso {
    if lado > 0.0 { e } else { d }
}
