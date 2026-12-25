//! Monstro de chifre: pele nua, ombro enorme, mão de garra, juba no lombo e só um saiote. O pelo e o couro saem
//! das mesmas ferramentas que vestem gente.
use crate::bancada::*;
use crate::boneco::Boneco;
use crate::corpo::{Saia, UNHA, mao, saia};
use crate::rosto::{boca, olhos, palpebras, sobrancelhas};
use crate::roupa::punho;
use forja::esqueleto::{Osso, PAI, prender};
use forja::prelude::*;

const OSSO: Vec3 = cor::hex(0xE2D3AE);

pub fn monstro(b: &Boneco) -> Malha {
    let (l, pele, corpo, cabeca) = (b.l, b.a.pele, tronco(b), cabeca(b));
    let cintura: Vec<Vec3> = Pano::novo(&corpo).volta(24, |_| b.tronco_y(0.06)).into_iter().map(|t| t.0).collect();
    let cinto = fita(&cintura, |_, p| p * vec3(1.0, 0.0, 1.0), |_| (0.30 * l, 0.13 * l), 5, 22).pintar(Mat::Couro, COURO);
    let argola = rosca(0.16 * l, 0.05 * l, 14, 6).girar_x(90.0).mover(0.0, b.tronco_y(0.06), b.barriga.z * 1.04).pintar(Mat::Metal, LATAO);
    let mut m = cinto.com(argola).osso(Osso::Quadril as u8);
    m.somar(saia(b, &Saia { topo: b.tronco_y(0.06), barra: b.m.perna * 0.50, roda: 0.10, folga: 0.03 * l, abre: 0.0 }, b.a.calca, b.a.calca.1 * 0.7));
    for s in [1.0, -1.0] {
        m.somar(braco(b, s)).somar(perna(b, s)).somar(mao(b, s, 1.22, 0.075 * b.mao).cada(|v| if v.mat != Mat::Louca { (v.mat, v.cor) = (Mat::Pele, pele * 0.82) }));
        let [_, (o_ante, cotovelo), (_, pulso)] = b.braco(s);
        let sobe = (cotovelo - pulso).normalize();
        let tachas = elipsoide(0.045 * l, 0.045 * l, 0.03 * l, 2).mover(0.0, 0.0, 0.34 * l).repetir_em_volta(7).girar(Quat::from_rotation_arc(Vec3::Y, sobe)).mover_v(pulso + sobe * 0.28 * l);
        m.somar(punho(pulso + sobe * 0.10 * l, sobe, 0.30 * l, 0.36 * l, 0.03 * l).pintar(Mat::Couro, COURO).com(tachas.pintar(Mat::Metal, LATAO)).osso(o_ante));
    }
    let rosto = Pano::novo(&cabeca);
    m.somar(boca(b, &rosto)).somar(sobrancelhas(b, &rosto, 1.5)).somar(palpebras(&b.r, b.olho * b.h, b.palpebra, (Mat::Pele, pele * 0.7)));
    juntar([m, corpo, cabeca, olhos(&b.r, b.olho * b.h, cor::hex(0xE8A92E), cor::hex(0xF0E2B8)), chifres(b), juba(b)])
}

/// Barril de peito, lombo corcunda e barriga clara.
fn tronco(b: &Boneco) -> Malha {
    let (l, t, y) = (b.l, b.m.tronco, |q: f32| b.tronco_y(q));
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.010 * b.k, 3.2 / b.k, b.grao(40, 1.0));
    c.elipsoide(vec3(0.0, y(0.30), 0.10 * l), vec3(0.88 * l, 0.40 * t, 0.80 * l)).cor(b.a.pele).osso(Osso::Barriga as u8);
    c.elipsoide(vec3(0.0, y(0.04), 0.0), vec3(0.76 * l, 0.24 * t, 0.64 * l)).fundir(0.25 * l).osso(Osso::Quadril as u8);
    c.elipsoide(vec3(0.0, y(0.70), 0.02 * l), vec3(0.94 * l, 0.36 * t, 0.70 * l)).fundir(0.35 * l).osso(Osso::Peito as u8);
    c.elipsoide(vec3(0.0, y(0.86), -0.26 * l), vec3(0.72 * l, 0.26 * t, 0.52 * l)).fundir(0.30 * l);
    c.toco(vec3(0.0, y(0.86), 0.0), b.rosto(0.0, 0.10, 0.10), 0.56 * l, 0.44 * l).fundir(0.20 * l);
    for s in [1.0, -1.0] {
        c.elipsoide(vec3(s * 0.36 * l, y(0.72), 0.50 * l), vec3(0.42, 0.34, 0.28) * l).fundir(0.10 * l);
    }
    c.pinta(vec3(0.0, y(0.24), 0.95 * l), 0.95 * l, b.a.pele.lerp(cor::hex(0xD8CDB0), 0.6), 0.85);
    lapidar(&c, 0.085 * l, 900).mat(Mat::Pele)
}

fn braco(b: &Boneco, s: f32) -> Malha {
    let (l, [(o_braco, ombro), (o_ante, cotovelo), (_, punho)]) = (b.l, b.braco(s));
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.010 * b.k, 5.0 / b.k, b.grao(41, s));
    c.toco(ombro, cotovelo, 0.46 * l, 0.27 * l).cor(b.a.pele).osso(o_braco);
    c.elipsoide(ombro.lerp(cotovelo, 0.55) + Vec3::Z * 0.10 * l, vec3(0.30, 0.36, 0.30) * l).fundir(0.12 * l);
    c.toco(cotovelo, punho, 0.30 * l, 0.24 * l).fundir(0.10 * l).osso(o_ante);
    c.elipsoide(cotovelo.lerp(punho, 0.36), Vec3::splat(0.355 * l)).fundir(0.16 * l);
    lapidar(&c, 0.080 * l, 360).mat(Mat::Pele)
}

/// Coxa grossa, canela curta e pé de três dedos com unha.
fn perna(b: &Boneco, s: f32) -> Malha {
    let (l, k, [(o_coxa, coxa), (o_canela, joelho), (o_pe, pe)]) = (b.l, b.pe, b.perna(s));
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.010 * b.k, 5.0 / b.k, b.grao(42, s));
    c.toco(coxa, joelho, 0.40 * l, 0.30 * l).cor(b.a.pele * 0.92).osso(o_coxa);
    c.toco(joelho, pe + Vec3::Y * 0.10 * l, 0.29 * l, 0.23 * l).fundir(0.10 * l).osso(o_canela);
    c.elipsoide(vec3(pe.x, 0.045 * k, 0.025 * k), vec3(0.062, 0.050, 0.085) * k).fundir(0.04 * k).osso(o_pe);
    let mut unhas = Malha::nova();
    for (x, z) in [(-0.045, 0.074), (0.004, 0.092), (0.052, 0.074)] {
        let p = pe * vec3(1.0, 0.0, 1.0) + vec3(s * x, 0.028, z) * k;
        c.elipsoide(p, vec3(0.027, 0.028, 0.042) * k).fundir(0.015 * k);
        unhas.somar(tubo(&[p + vec3(0.0, 0.010, 0.024) * k, p + vec3(0.0, 0.016, 0.050) * k, p + vec3(0.0, 0.002, 0.068) * k], |t| 0.017 * k * (1.0 - 0.95 * t), 6, Ponta::Aberta));
    }
    // Sola chata: nada passa do chão.
    c.caixa(vec3(pe.x, -k, 0.0), Vec3::splat(k), 0.01 * k).fundir(0.008 * k).cavar();
    lapidar(&c, 0.074 * l, 500).mat(Mat::Pele).com(unhas.pintar(Mat::Louca, UNHA).osso(o_pe))
}

/// Testa pesada, focinho largo, queixo que avança com duas presas e orelhas de lado.
fn cabeca(b: &Boneco) -> Malha {
    let (h, pele) = (b.h, b.a.pele);
    let v = |x: f32, y: f32, z: f32| vec3(x, y, z) * h;
    let mut c = Barro::novo();
    c.amassar(0.010 * h, 2.6 / h, b.grao(43, 1.0));
    c.elipsoide(b.rosto(0.0, 0.56, -0.04), v(0.46, 0.40, 0.46)).cor(pele).osso(Osso::Cabeca as u8);
    c.toco(b.rosto(-0.24, 0.66, 0.36), b.rosto(0.24, 0.66, 0.36), 0.13 * h, 0.13 * h).fundir(0.08 * h);
    c.elipsoide(b.rosto(0.0, 0.33, 0.34), v(0.33, 0.22, 0.28)).fundir(0.10 * h);
    c.elipsoide(b.rosto(0.0, 0.10, 0.28), v(0.38, 0.14, 0.33)).fundir(0.06 * h);
    for o in [Osso::PalpebraE, Osso::PalpebraD] {
        c.esfera(b.em(o) + v(0.0, -0.005, 0.070), (b.olho + 0.035) * h).fundir(0.04 * h).cavar();
    }
    c.elipsoide(b.rosto(0.0, 0.42, 0.58), v(0.135, 0.075, 0.085)).fundir(0.05 * h).cor(pele * 0.55);
    for s in [1.0, -1.0] {
        c.esfera(b.rosto(s * 0.066, 0.405, 0.655), 0.034 * h).fundir(0.015 * h).cavar();
        let q = Quat::from_rotation_z(s * 0.35) * Quat::from_rotation_y(-s * 0.35);
        c.elipsoide(b.rosto(s * 0.60, 0.56, -0.06), v(0.25, 0.115, 0.05)).girar(q).fundir(0.05 * h).cor(pele * 0.85);
        c.elipsoide(b.rosto(s * 0.62, 0.57, 0.0), v(0.17, 0.065, 0.04)).girar(q).fundir(0.02 * h).cavar();
    }
    let presas = juntar([1.0, -1.0].map(|s| {
        let p = [(0.21, 0.12, 0.54), (0.235, 0.27, 0.62), (0.215, 0.42, 0.60)].map(|(x, y, z)| b.rosto(s * x, y, z));
        tubo(&curva(&p, 6), |t| 0.052 * h * (1.0 - 0.94 * t.powf(1.6)), 7, Ponta::Aberta)
    }));
    lapidar(&c, 0.040 * h, 1250).mat(Mat::Pele).com(presas.pintar(Mat::Louca, OSSO).osso(Osso::Cabeca as u8))
}

/// Chifres em gancho, com anéis na raiz e a ponta clara.
fn chifres(b: &Boneco) -> Malha {
    let h = b.h;
    let anel = |t: f32| 1.0 + 0.09 * (t * 46.0).sin() * degrau(0.75, 0.35, t);
    let par = juntar([1.0, -1.0].map(|s| {
        let p = [(0.26, 0.82, 0.02), (0.56, 1.00, -0.04), (0.84, 1.24, 0.04), (0.88, 1.58, 0.16), (0.66, 1.82, 0.30)].map(|(x, y, z)| b.rosto(s * x, y, z));
        tubo(&curva(&p, 22), |t| 0.145 * h * (1.0 - t).powf(0.75).max(0.03) * anel(t), 9, Ponta::Redonda)
    }));
    let raiz = b.rosto(0.0, 0.82, 0.0).y;
    par.cada(|v| v.cor = cor::hex(0x4A3C32).lerp(OSSO, degrau(raiz + 0.15 * h, raiz + 0.75 * h, v.p.y))).mat(Mat::Louca).osso(Osso::Cabeca as u8)
}

/// Juba do topete às costas, em fileiras de cima para baixo, e uma ombreira de pelo que esconde a junta do braço.
fn juba(b: &Boneco) -> Malha {
    let (h, l, mut d) = (b.h, b.l, b.dado(44));
    let mut m = Malha::nova();
    // De onde nasce, meia largura da fileira, para onde aponta, comprimento, osso (a do lombo balança no `Solto`).
    let fileiras: [(Vec3, f32, Vec3, f32, Osso); 5] = [
        (vec3(0.0, b.tronco_y(0.58), -0.74 * l), 0.42 * l, vec3(0.0, -1.0, -0.20), 0.95 * l, Osso::Solto),
        (vec3(0.0, b.tronco_y(0.88), -0.70 * l), 0.62 * l, vec3(0.0, -1.0, -0.35), 1.00 * l, Osso::Solto),
        (b.rosto(0.0, 0.14, -0.42), 0.52 * l, vec3(0.0, -0.9, -0.60), 0.90 * l, Osso::Peito),
        (b.rosto(0.0, 0.52, -0.40), 0.32 * h, vec3(0.0, -0.75, -0.75), 0.62 * h, Osso::Cabeca),
        (b.rosto(0.0, 0.88, -0.16), 0.24 * h, vec3(0.0, -0.10, -1.0), 0.66 * h, Osso::Cabeca),
    ];
    for (k, (p, larg, rumo, comp, osso)) in fileiras.into_iter().enumerate() {
        for x in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let dir = (rumo + Vec3::X * x * 0.55 + d.vec3(0.12)).normalize();
            let nasce = p + vec3(x * larg, -0.10 * larg * x * x, 0.22 * larg * x * x);
            let comp = comp * d.entre(0.85, 1.12);
            let pts = [nasce - dir * 0.10 * l, nasce + (dir * vec3(1.0, 0.7, 1.3)).normalize() * 0.45 * comp, nasce + dir * comp];
            m.somar(mecha(&pts, |_| vec3(x * 0.8, 0.5, -1.0), 0.72 * larg, 0.20 * l, 6, 5).cor(cor::variar(b.a.pelo, &mut d, 0.12) * (0.82 + 0.05 * k as f32)).osso(osso as u8));
        }
    }
    for s in [1.0, -1.0] {
        let (osso, o) = b.braco(s)[0];
        for (x, z, comp) in [(-0.10, -0.34, 0.78), (0.22, -0.20, 0.86), (0.30, 0.10, 0.80), (0.02, 0.30, 0.66), (0.10, -0.02, 0.92)] {
            let nasce = o + vec3(s * x, 0.40 - 0.35 * x.max(0.0), z) * l;
            let dir = vec3(s * (0.55 + 0.8 * x), -0.75, 1.1 * z).normalize() * comp * l * d.entre(0.9, 1.1);
            m.somar(mecha(&[nasce - dir * 0.12, nasce + dir * 0.45 + vec3(s * 0.12, 0.08, 0.2 * z) * l, nasce + dir], |p| p - o, 0.36 * l, 0.17 * l, 6, 5).cor(cor::variar(b.a.pelo, &mut d, 0.12)).osso(osso));
        }
    }
    let crista = juntar([-0.5, 0.5, 0.0].map(|x: f32| {
        let pts = [(0.10, 0.90, 0.26), (0.16, 1.14, 0.16), (0.20, 1.12, -0.30), (0.12, 0.92, -0.66)].map(|(a, y, z)| b.rosto(x * a * 2.0, y, z));
        mecha(&pts, |p| p - b.rosto(0.0, 0.5, -0.1), 0.24 * h, 0.15 * h, 6, 8).cor(cor::variar(b.a.pelo, &mut d, 0.12) * 1.1)
    }));
    m.com(prender(crista, &b.r, &[Osso::Topo1, Osso::Topo2, Osso::Topo3], 0.15 * h))
}
