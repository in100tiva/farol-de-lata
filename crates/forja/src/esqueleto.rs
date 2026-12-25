//! Esqueleto comum de gente e de bicho: ossos, medidas, pose e as matrizes que o motor recebe.
//!
//! Frente = +Z, cima = +Y e a ESQUERDA do personagem = +X. Em repouso os braços abrem 35° para baixo e
//! para fora, e todo osso tem os eixos alinhados com os do modelo. Assim, girar em X positivo inclina
//! para a frente o que está acima do osso e joga para trás o que pende dele (braço, perna).
//!
//! Bicho de quatro patas usa os mesmos ossos: o tronco deita para a frente, os braços são as patas
//! dianteiras, o `Queixo` é a queixada e o `Solto`, o rabo.
use crate::cor;
use crate::formas::{capsula, esfera};
use crate::malha::{Malha, juntar};
use crate::material::Mat;
use glam::{Affine3A, EulerRot, Quat, Vec3, vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Osso {
    Raiz,
    Quadril,
    Barriga,
    Peito,
    /// Gira no pescoço.
    Cabeca,
    /// Corrente solta no alto da cabeça, da raiz para a ponta: cabelo, crista, pluma, capuz, antena.
    Topo1,
    Topo2,
    Topo3,
    /// Peça solta do rosto: barba, papada; no bicho, a queixada.
    Queixo,
    /// Boca aberta = escala 1; fechada = escala Y perto de 0.
    Boca,
    /// Girar em X fecha: 0 = aberta, 95 = fechada.
    PalpebraE,
    PalpebraD,
    SobrancelhaE,
    SobrancelhaD,
    BracoE,
    AntebracoE,
    MaoE,
    BracoD,
    AntebracoD,
    MaoD,
    CoxaE,
    CanelaE,
    PeE,
    CoxaD,
    CanelaD,
    PeD,
    /// Peça solta do tronco: cachecol, capa, rabo.
    Solto,
    /// Ferramenta ou carga na mão direita.
    Item,
}

pub const N: usize = 28;
pub const PAI: [u8; N] = [0, 0, 1, 2, 3, 4, 5, 6, 4, 4, 4, 4, 4, 4, 3, 14, 15, 3, 17, 18, 1, 20, 21, 1, 23, 24, 3, 19];

/// Proporções em u. O padrão é um boneco de 1 u com pouco mais de três cabeças de altura.
#[derive(Clone, Copy, Debug)]
pub struct Medidas {
    /// Tronco deitado e braços no chão. Os gestos percebem pelo repouso.
    pub de_quatro: bool,
    /// Chão até o quadril.
    pub perna: f32,
    /// Quadril até o pescoço.
    pub tronco: f32,
    /// Pescoço até o topo do crânio.
    pub cabeca: f32,
    /// Meia largura dos ombros e meia distância entre as pernas.
    pub ombro: f32,
    pub quadril: f32,
    /// Ombro até o punho.
    pub braco: f32,
    /// Altura do tornozelo. O tamanho do pé vem junto.
    pub pe: f32,
    /// Da raiz à ponta da corrente do alto da cabeça: para cima é pluma, para trás é rabo de cavalo.
    pub topo: Vec3,
    /// Raiz da peça solta do tronco, a partir do pescoço: na frente é cachecol, atrás é capa. De quatro,
    /// é o rabo e conta do quadril.
    pub solto: Vec3,
    /// Olho esquerdo, a partir do pescoço.
    pub olho: Vec3,
}

impl Default for Medidas {
    fn default() -> Self {
        Medidas::de_cabecas(3.125, 1.0)
    }
}

pub type Repouso = [Vec3; N];

impl Medidas {
    /// Gente em pé com `altura` u e tantas cabeças de altura: 2,5 é brinquedo, 4 é criança, 7 é adulto de
    /// verdade. Mude depois o que o personagem tiver de diferente: `Medidas { ombro: 0.2, ..m }`.
    pub fn de_cabecas(cabecas: f32, altura: f32) -> Medidas {
        // Retas que passam pelo boneco padrão (d = 0) e pelo adulto de 7 cabeças.
        let (c, d, k) = (1.0 / cabecas, 1.0 / cabecas - 0.32, altura);
        Medidas {
            de_quatro: false,
            perna: (0.28 - 1.24 * d) * k,
            tronco: (0.40 + 0.24 * d) * k,
            cabeca: c * k,
            ombro: (0.175 + 0.34 * d) * k,
            quadril: (0.085 + 0.18 * d) * k,
            braco: (0.36 + 0.14 * d) * k,
            pe: (0.0448 - 0.1 * d.max(0.0)) * k,
            topo: vec3(0.0, 1.375, -0.078) * c * k,
            solto: vec3(0.05, -0.02, 0.12) * (1.0 + 1.94 * d) * k,
            olho: vec3(0.194, 0.469, 0.484) * c * k,
        }
    }

    /// Centro de cada osso em repouso, no espaço do modelo.
    pub fn repouso(&self) -> Repouso {
        let m = self;
        let (s, c) = 35f32.to_radians().sin_cos();
        let y = |y: f32, z: f32| vec3(0.0, y, z);
        // Espinha (quadril, barriga, peito, pescoço), membros do lado esquerdo e raiz da peça solta.
        let (espinha, braco, perna, solto) = if m.de_quatro {
            // A origem fica no chão, debaixo do meio do corpo. As juntas já nascem dobradas: sobra perna.
            let (tras, frente, ombro, canela) = (-0.5 * m.tronco, 0.4 * m.tronco, m.pe + m.braco, m.perna - m.pe);
            let espinha = [0.0, 0.28, 0.66].map(|t| y(m.perna + (ombro - m.perna) * t, tras + m.tronco * t));
            (
                [espinha[0], espinha[1], espinha[2], y(ombro + 0.10 * m.tronco, -tras)],
                [vec3(m.ombro, ombro, frente), vec3(m.ombro, m.pe + 0.52 * m.braco, frente - 0.13 * m.braco), vec3(m.ombro, m.pe, frente + 0.02 * m.braco)],
                [vec3(m.quadril, m.perna, tras), vec3(m.quadril, m.pe + 0.50 * canela, tras + 0.20 * canela), vec3(m.quadril, m.pe, tras - 0.14 * canela)],
                y(m.perna, tras) + m.solto,
            )
        } else {
            let pescoco = y(m.perna + m.tronco, 0.0);
            (
                [y(m.perna, 0.0), y(m.perna + m.tronco * 0.28, 0.0), y(m.perna + m.tronco * 0.62, 0.0), pescoco],
                [0.0, 0.5, 1.0].map(|t| vec3(m.ombro, m.perna + m.tronco * 0.86, 0.0) + vec3(s, -c, 0.0) * m.braco * t),
                [m.perna, m.perna * 0.55, m.pe].map(|y| vec3(m.quadril, y, 0.0)),
                pescoco + m.solto,
            )
        };
        // O crânio do bicho fica à frente do pescoço, e a boca mora no focinho.
        let (cranio, queixo, boca) = if m.de_quatro { (0.55 * m.olho.z, vec3(0.0, 0.66 * m.olho.y, 0.80 * m.olho.z), vec3(0.0, 0.66 * m.olho.y, 1.3 * m.olho.z)) } else { (0.0, vec3(0.0, 0.24 * m.cabeca, 0.75 * m.olho.z), vec3(0.0, 0.24 * m.cabeca, m.olho.z)) };
        let na_cabeca = |p: Vec3| espinha[3] + p;
        let topo = |t: f32| na_cabeca(y(m.cabeca * 0.80, cranio - 0.031 * m.cabeca) + m.topo * t);
        let olho = na_cabeca(m.olho - Vec3::Z * 0.0625 * m.cabeca);
        let testa = olho + Vec3::Y * 0.172 * m.cabeca;
        let d = |p: Vec3| p * vec3(-1.0, 1.0, 1.0);
        [
            Vec3::ZERO,
            espinha[0],
            espinha[1],
            espinha[2],
            espinha[3],
            topo(0.0),
            topo(0.45),
            topo(0.78),
            na_cabeca(queixo),
            na_cabeca(boca),
            olho,
            d(olho),
            testa,
            d(testa),
            braco[0],
            braco[1],
            braco[2],
            d(braco[0]),
            d(braco[1]),
            d(braco[2]),
            perna[0],
            perna[1],
            perna[2],
            d(perna[0]),
            d(perna[1]),
            d(perna[2]),
            solto,
            d(braco[2]) + vec3(-s, -c, 0.0) * m.braco / 6.0,
        ]
    }
}

/// Este repouso é de bicho de quatro patas?
pub fn de_quatro(rep: &Repouso) -> bool {
    rep[Osso::Cabeca as usize].z - rep[Osso::Quadril as usize].z > (rep[Osso::Cabeca as usize].y - rep[Osso::Quadril as usize].y).abs()
}

/// Do punho ao meio da palma. Na direita é onde nasce o `Item`; na esquerda é onde vai o escudo.
pub fn palma(rep: &Repouso, mao: Osso) -> Vec3 {
    (rep[Osso::Item as usize] - rep[Osso::MaoD as usize]) * vec3(if mao == Osso::MaoE { -1.0 } else { 1.0 }, 1.0, 1.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Membro {
    BracoE,
    BracoD,
    PernaE,
    PernaD,
}

/// Giro, deslocamento e escala de cada osso em relação ao pai. `Pose::nova()` é o repouso.
#[derive(Clone, Debug)]
pub struct Pose {
    pub g: [Quat; N],
    pub t: [Vec3; N],
    pub s: [Vec3; N],
}

impl Default for Pose {
    fn default() -> Self {
        Self::nova()
    }
}

impl Pose {
    pub fn nova() -> Self {
        Pose { g: [Quat::IDENTITY; N], t: [Vec3::ZERO; N], s: [Vec3::ONE; N] }
    }
    /// Soma um giro em graus (X, depois Y, depois Z, nos eixos do modelo) ao que o osso já tem.
    pub fn girar(&mut self, o: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        let q = Quat::from_euler(EulerRot::ZYX, z.to_radians(), y.to_radians(), x.to_radians());
        self.g[o as usize] = q * self.g[o as usize];
        self
    }
    /// Gira o braço direito como espelho do esquerdo: escreva os graus do lado esquerdo.
    pub fn girar_par(&mut self, e: Osso, d: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        self.girar(e, x, y, z).girar(d, x, -y, -z)
    }
    pub fn mover(&mut self, o: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        self.t[o as usize] += vec3(x, y, z);
        self
    }
    pub fn escalar(&mut self, o: Osso, x: f32, y: f32, z: f32) -> &mut Self {
        self.s[o as usize] *= vec3(x, y, z);
        self
    }
    /// 0 = olho aberto, 1 = fechado.
    pub fn palpebras(&mut self, k: f32) -> &mut Self {
        self.girar(Osso::PalpebraE, 95.0 * k, 0.0, 0.0).girar(Osso::PalpebraD, 95.0 * k, 0.0, 0.0)
    }

    /// Posição e giro de cada osso no espaço do modelo.
    pub fn mundo(&self, rep: &Repouso) -> [Affine3A; N] {
        let mut w = [Affine3A::IDENTITY; N];
        for i in 0..N {
            let pai = PAI[i] as usize;
            let d = if i == 0 { rep[0] } else { rep[i] - rep[pai] };
            let l = Affine3A::from_scale_rotation_translation(self.s[i], self.g[i], d + self.t[i]);
            w[i] = if i == 0 { l } else { w[pai] * l };
        }
        w
    }
    /// Matrizes que levam cada vértice do repouso para a pose. É o que vai para `Cena::ossos`.
    pub fn matrizes(&self, rep: &Repouso) -> [Affine3A; N] {
        let w = self.mundo(rep);
        std::array::from_fn(|i| w[i] * Affine3A::from_translation(-rep[i]))
    }
    /// Onde fica um ponto preso ao osso. `p` é relativo ao centro do osso.
    pub fn ponto(&self, rep: &Repouso, o: Osso, p: Vec3) -> Vec3 {
        self.mundo(rep)[o as usize].transform_point3(p)
    }

    /// Mistura duas poses: 0 = esta, 1 = a outra.
    pub fn misturar(&self, o: &Pose, k: f32) -> Pose {
        Pose { g: std::array::from_fn(|i| self.g[i].lerp(o.g[i], k)), t: std::array::from_fn(|i| self.t[i].lerp(o.t[i], k)), s: std::array::from_fn(|i| self.s[i].lerp(o.s[i], k)) }
    }

    /// Leva a mão (ou o pé) até `alvo`, no espaço do modelo, dobrando o cotovelo (ou joelho) para o
    /// lado de `dobra`. Chame depois de acertar tronco e raiz. Longe demais, o membro só estica.
    pub fn alcancar(&mut self, rep: &Repouso, m: Membro, alvo: Vec3, dobra: Vec3) -> &mut Self {
        let a = match m {
            Membro::BracoE => 14,
            Membro::BracoD => 17,
            Membro::PernaE => 20,
            Membro::PernaD => 23,
        };
        let w = self.mundo(rep);
        let rp = Quat::from_mat3a(&w[PAI[a] as usize].matrix3).normalize();
        let o = Vec3::from(w[a].translation);
        let (v1, v2) = (rep[a + 1] - rep[a], rep[a + 2] - rep[a + 1]);
        let (l1, l2) = (v1.length(), v2.length());
        let u = (alvo - o).normalize_or(-Vec3::Y);
        let d = (alvo - o).length().clamp((l1 - l2).abs() + 1e-3, (l1 + l2) * 0.999);
        let ca = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
        let lado = (dobra - u * dobra.dot(u)).normalize_or(u.any_orthonormal_vector());
        let cotovelo = o + (u * ca + lado * (1.0 - ca * ca).sqrt()) * l1;
        let (d1, d2) = ((cotovelo - o) / l1, (o + u * d - cotovelo).normalize());
        let r1 = Quat::from_rotation_arc(rp * (v1 / l1), d1) * rp;
        let r2 = Quat::from_rotation_arc(r1 * (v2 / l2), d2) * r1;
        self.g[a] = (rp.inverse() * r1).normalize();
        self.g[a + 1] = (r1.inverse() * r2).normalize();
        self
    }
    /// Faz o osso apontar para uma direção fixa do modelo, não importa como estão os pais.
    pub fn orientar(&mut self, rep: &Repouso, o: Osso, q: Quat) -> &mut Self {
        let w = self.mundo(rep);
        let rp = Quat::from_mat3a(&w[PAI[o as usize] as usize].matrix3).normalize();
        self.g[o as usize] = (rp.inverse() * q).normalize();
        self
    }
}

/// Prende uma peça comprida (cabelo, barba, capa) a uma fila de ossos. `macio` é a largura da junta em u.
/// Passe os ossos do mais perto do corpo para a ponta.
pub fn prender(m: Malha, rep: &Repouso, fila: &[Osso], macio: f32) -> Malha {
    let p: Vec<Vec3> = fila.iter().map(|o| rep[*o as usize]).collect();
    m.cada(|v| {
        // Último osso cujo centro o vértice já passou, medido na direção do osso anterior.
        let junta = |i: usize| (v.p - p[i]).dot((p[i] - p[i - 1]).normalize_or(Vec3::Y));
        let k = (1..p.len()).rev().find(|&i| junta(i) > 0.0).unwrap_or(0);
        let (mut b, mut peso) = (k, 0.0);
        if k > 0 && junta(k) < macio {
            (b, peso) = (k - 1, 0.5 - 0.5 * junta(k) / macio);
        } else if k + 1 < p.len() && -junta(k + 1) < macio {
            (b, peso) = (k + 1, 0.5 + 0.5 * junta(k + 1) / macio);
        }
        v.ossos = [fila[k] as u8, fila[b] as u8];
        v.peso = peso;
    })
}

/// Manequim de madeira preso ao esqueleto, para testar gestos antes de existir o personagem. O que é solto
/// (corrente do topo, rabo, cachecol) aparece em verde-água.
pub fn boneco(m: &Medidas) -> Malha {
    use Osso::*;
    const CLARO: Vec3 = cor::hex(0xD2A873);
    const MEDIO: Vec3 = cor::hex(0xB07F4C);
    const ESCURO: Vec3 = cor::hex(0x7A5230);
    const SOLTO: Vec3 = cor::hex(0x2F8F8A);
    let r = m.repouso();
    let onde = |o: Osso| r[o as usize];
    let bola = |o: Osso, d: Vec3, e: Vec3, c: Vec3| esfera(1.0, 6).escalar(e.x, e.y, e.z).mover_v(onde(o) + d).pintar(Mat::Barro, c).osso(o as u8);
    let liga = |a: Osso, b: Vec3, g: f32, c: Vec3| capsula(onde(a), b, g, 8).pintar(Mat::Barro, c).osso(a as u8);
    // Grossura do tronco, tamanho da cabeça e do pé em relação ao boneco padrão.
    let (g, c, p) = if m.de_quatro { (m.tronco / 0.62, m.olho.y / 0.24, m.pe / 0.09) } else { (m.ombro / 0.175, m.cabeca / 0.32, m.pe / 0.0448) };
    let e = |x: f32, y: f32, z: f32| vec3(x, y, z);
    let cranio = if m.de_quatro { e(0.0, m.olho.y, 0.55 * m.olho.z) } else { e(0.0, 0.5 * m.cabeca, 0.0) };
    let mut s = vec![
        bola(Cabeca, cranio, Vec3::splat(if m.de_quatro { 0.135 } else { 0.16 } * c), CLARO),
        liga(Topo1, onde(Topo2), 0.034 * c, SOLTO),
        liga(Topo2, onde(Topo3), 0.027 * c, SOLTO),
        liga(Topo3, onde(Topo3) + m.topo * 0.22, 0.020 * c, SOLTO),
        bola(Boca, Vec3::ZERO, e(0.05, 0.045, 0.045) * c, Vec3::splat(0.01)),
        liga(Solto, onde(Solto) + if m.de_quatro { e(0.0, -0.10, -0.30) * g } else { e(0.0, -0.20, 0.05 * m.solto.z.signum()) * g }, 0.03 * g, SOLTO),
    ];
    if m.de_quatro {
        s.extend([bola(Quadril, Vec3::ZERO, e(0.12, 0.13, 0.15) * g, ESCURO), bola(Barriga, Vec3::ZERO, e(0.12, 0.13, 0.17) * g, MEDIO), bola(Peito, Vec3::ZERO, e(0.13, 0.16, 0.18) * g, MEDIO)]);
        s.extend([liga(Cabeca, onde(Cabeca) + cranio, 0.09 * g, MEDIO), bola(Cabeca, m.olho * e(0.0, 0.8, 1.30), e(0.078, 0.062, 0.16) * c, CLARO), bola(Queixo, e(0.0, -0.02, 0.10) * c, e(0.06, 0.03, 0.12) * c, ESCURO)]);
    } else {
        s.extend([bola(Quadril, Vec3::ZERO, Vec3::splat(0.15 * g), ESCURO), bola(Barriga, Vec3::ZERO, Vec3::splat(0.17 * g), MEDIO), bola(Peito, Vec3::ZERO, Vec3::splat(0.15 * g), MEDIO)]);
        s.push(bola(Cabeca, m.olho * e(0.0, 0.85, 1.10), Vec3::splat(0.036 * c), MEDIO));
    }
    for (olho, ombro, cotovelo, mao, coxa, joelho, pe) in [(PalpebraE, BracoE, AntebracoE, MaoE, CoxaE, CanelaE, PeE), (PalpebraD, BracoD, AntebracoD, MaoD, CoxaD, CanelaD, PeD)] {
        s.push(bola(olho, e(0.0, 0.02, 0.022) * c, Vec3::splat(0.026 * c), Vec3::splat(0.03)));
        s.extend([liga(ombro, onde(cotovelo), 0.055 * g, MEDIO), liga(cotovelo, onde(mao), 0.05 * g, CLARO)]);
        s.extend([liga(coxa, onde(joelho), 0.07 * g, ESCURO), liga(joelho, onde(pe), 0.06 * g, MEDIO)]);
        let sola = |o: Osso| bola(o, e(0.0, 0.0, 0.03) * p, vec3(0.05 * p, onde(o).y, 0.075 * p), CLARO);
        s.extend([sola(pe), if m.de_quatro { sola(mao) } else { bola(mao, palma(&r, mao), Vec3::splat(0.06 * m.braco / 0.36), CLARO) }]);
    }
    juntar(s)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um bicho de porte de lobo.
    const LOBO: Medidas = Medidas { de_quatro: true, perna: 0.44, tronco: 0.56, cabeca: 0.26, ombro: 0.09, quadril: 0.08, braco: 0.36, pe: 0.09, topo: vec3(0.0, 0.1, -0.1), solto: vec3(0.0, 0.04, -0.08), olho: vec3(0.05, 0.19, 0.22) };

    #[test]
    fn repouso_nao_mexe_e_o_adulto_mede_um() {
        assert!(PAI.iter().enumerate().skip(1).all(|(i, &p)| (p as usize) < i));
        for m in [2.5, 3.125, 5.0, 7.0].map(|n| Medidas::de_cabecas(n, 1.0)).into_iter().chain([LOBO]) {
            let r = m.repouso();
            for m in Pose::nova().matrizes(&r) {
                assert!(m.abs_diff_eq(Affine3A::IDENTITY, 1e-5));
            }
            assert_eq!(de_quatro(&r), m.de_quatro);
            assert!(m.de_quatro || (m.perna + m.tronco + m.cabeca - 1.0).abs() < 1e-5, "{m:?}");
            // O pé e a canela cabem embaixo do joelho, e o lado direito é o espelho do esquerdo.
            assert!(r[Osso::CanelaE as usize].y > r[Osso::PeE as usize].y && r[Osso::PeE as usize].y > 0.0);
            assert!((r[Osso::MaoE as usize] * vec3(-1.0, 1.0, 1.0)).distance(r[Osso::MaoD as usize]) < 1e-6);
        }
    }

    #[test]
    fn mao_chega_no_alvo_com_o_tronco_torto() {
        let r = Medidas::default().repouso();
        let mut p = Pose::nova();
        p.girar(Osso::Peito, 20.0, 15.0, 0.0).girar(Osso::Quadril, 10.0, 0.0, 5.0);
        let alvo = vec3(0.10, 0.62, 0.26);
        p.alcancar(&r, Membro::BracoE, alvo, -Vec3::Y);
        assert!(p.ponto(&r, Osso::MaoE, Vec3::ZERO).distance(alvo) < 1e-3);
        // Fora de alcance: estica na direção certa, sem quebrar.
        p.alcancar(&r, Membro::BracoD, vec3(-3.0, 0.6, 0.0), Vec3::Z);
        assert!(p.g.iter().all(|q| q.is_finite()) && p.ponto(&r, Osso::MaoD, Vec3::ZERO).x < -0.4);
        p.orientar(&r, Osso::MaoE, Quat::IDENTITY);
        let q = Quat::from_mat3a(&p.mundo(&r)[Osso::MaoE as usize].matrix3);
        assert!(q.angle_between(Quat::IDENTITY) < 1e-2);
    }

    #[test]
    fn prender_da_peso_so_perto_da_junta() {
        let r = Medidas::default().repouso();
        let g = capsula(r[5], r[7] + Vec3::Y * 0.1, 0.05, 8).refinar(0.03);
        let g = prender(g, &r, &[Osso::Topo1, Osso::Topo2, Osso::Topo3], 0.06);
        assert!(g.v.iter().all(|v| (0.0..=0.5).contains(&v.peso)));
        assert!(g.v.iter().any(|v| v.ossos[0] == Osso::Topo3 as u8) && g.v.iter().any(|v| v.ossos[0] == Osso::Topo1 as u8 && v.peso == 0.0));
    }
}
