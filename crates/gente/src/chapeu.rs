//! O que vai na cabeça: chapéu de aba, lenço, capuz e elmo.
use crate::aparencia::Chapeu;
use crate::armadura::ACO;
use crate::bancada::*;
use crate::boneco::Boneco;
use forja::esqueleto::{Osso, PAI, prender};
use forja::prelude::*;

const ESCURO: Vec3 = cor::hex(0x0C0B0B);

pub fn chapeu(b: &Boneco) -> Malha {
    match b.a.chapeu {
        Chapeu::Nada => Malha::nova(),
        Chapeu::Aba => aba(b),
        Chapeu::Lenco => lenco(b),
        Chapeu::Capuz => capuz(b),
        Chapeu::Elmo => elmo(b),
    }
}

/// Chapéu de palha: torneado redondo e depois achatado no formato da cabeça, com a aba mole.
fn aba(b: &Boneco) -> Malha {
    let (h, mut d) = (b.h, b.dado(30));
    let perfil = [vec2(0.96, -0.02), vec2(1.30, -0.045), vec2(1.80, -0.035), vec2(1.83, 0.0), vec2(1.79, 0.025), vec2(1.30, 0.03), vec2(1.04, 0.05), vec2(1.02, 0.22), vec2(0.92, 0.38), vec2(0.62, 0.45), vec2(0.30, 0.43), vec2(0.0, 0.42)];
    let copa = torno(&perfil, 26, 60.0).pintar(Mat::Palha, cor::hex(0xCDAA62));
    let faixa = torno(&[vec2(1.0, 0.045), vec2(1.075, 0.06), vec2(1.065, 0.17), vec2(0.98, 0.185)], 26, 60.0).pintar(Mat::Feltro, b.a.contra);
    let (cai, giro) = (d.entre(0.05, 0.11), d.f() * TAU);
    let mole = |p: Vec3| {
        let fora = (vec2(p.x, p.z).length() - 1.05).max(0.0);
        vec3(p.x * (b.largo + 0.10), p.y - cai * fora * fora + 0.05 * fora * (2.0 * p.x.atan2(p.z) + giro).sin(), p.z * 0.575) * h
    };
    copa.com(faixa).deformar(mole).girar_x(-7.0).girar_z(d.mm(5.0)).mover_v(b.rosto(0.0, 0.74, -0.02)).osso(Osso::Cabeca as u8)
}

/// Lenço amarrado atrás da nuca: um crânio maior, cortado por um plano da testa ao pescoço.
fn lenco(b: &Boneco) -> Malha {
    let h = b.h;
    let corte = |p: Vec3| (p.y - 0.83 + 0.80 * (0.45 - p.z)) / 1.28;
    let mut c = Barro::novo();
    c.amassar(0.010 * h, 4.0 / h, b.grao(31, 1.0));
    c.elipsoide(b.rosto(0.0, 0.575, -0.03), vec3(b.largo + 0.080, 0.515, 0.555) * h).cor(b.a.contra).osso(Osso::Cabeca as u8);
    c.toco(b.rosto(0.0, 0.42, -0.46), b.rosto(0.0, 0.06, -0.52), 0.17 * h, 0.05 * h).fundir(0.16 * h);
    c.livre(b.em(Osso::Cabeca), 2.0 * h, move |p| corte(p / h) * h).fundir(0.025 * h).cavar();
    // Debrum na beira do corte.
    let pescoco = b.em(Osso::Cabeca);
    let m = lapidar_tinto(&c, 0.045 * h, 900, |p| (corte((p - pescoco) / h) < 0.065).then_some(b.a.contra * 0.62));
    let no = b.rosto(0.0, 0.27, -0.60);
    let pontas = juntar([1.0, -1.0].map(|s: f32| mecha(&[no, no + vec3(s * 0.13, -0.06, -0.08) * h, no + vec3(s * 0.21, -0.27, -0.05) * h], |_| Vec3::NEG_Z, 0.15 * h, 0.07 * h, 5, 5)));
    m.com(pontas.com(elipsoide(0.085 * h, 0.065 * h, 0.065 * h, 3).mover_v(no)).cor(b.a.contra * 0.9)).osso(Osso::Cabeca as u8).mat(Mat::Feltro)
}

/// Capuz com murça nos ombros. A ponta cai para trás e balança nos ossos do topo.
fn capuz(b: &Boneco) -> Malha {
    let (h, l, x, (mat, cor)) = (b.h, b.l, b.largo, b.a.cima_pano);
    let (rosto, abertura) = (b.rosto(0.0, 0.37, 0.56), vec3(x * 0.93, 0.55, 0.46) * h);
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.016 * h, 3.4 / h, b.grao(32, 1.0));
    c.elipsoide(b.rosto(0.0, 0.55, -0.07), vec3(x + 0.18, 0.62, 0.62) * h).cor(cor).osso(Osso::Cabeca as u8);
    let ponta = [(0.84, -0.30, 0.36), (0.90, -0.72, 0.23), (0.70, -1.08, 0.13), (0.38, -1.26, 0.05)].map(|(y, z, r)| (b.rosto(0.0, y, z), r * h));
    for (w, o) in ponta.windows(2).zip([Osso::Topo1, Osso::Topo2, Osso::Topo3]) {
        c.toco(w[0].0, w[1].0, w[0].1, w[1].1).fundir(if o == Osso::Topo1 { 0.16 * h } else { 0.02 * h }).osso(o as u8);
    }
    c.toco(b.rosto(0.0, 0.16, -0.10), vec3(0.0, b.tronco_y(0.90), 0.0), (x + 0.06) * h, 0.72 * l).fundir(0.10 * h).osso(Osso::Peito as u8);
    c.elipsoide(vec3(0.0, b.tronco_y(0.60), 0.0), vec3(1.26 * l, 0.36 * b.m.tronco, 0.94 * l)).fundir(0.25 * l);
    c.elipsoide(rosto, abertura).fundir(0.05 * h).cavar();
    c.caixa(vec3(0.0, b.tronco_y(0.60) - l, 0.0), vec3(3.0, 1.0, 3.0) * l, 0.05 * l).fundir(0.03 * l).cavar();
    // O forro é escuro e a beira do rosto leva um debrum, que morre no pano perto do ombro.
    let m = lapidar_tinto(&c, 0.050 * h, 1200, |p| (((p - rosto) / abertura).length() < 1.03).then_some(cor * 0.5)).mat(mat);
    let casca = Pano::novo(&m);
    let beira: Vec<Vec3> = (0..=22).map(|k| Vec2::from_angle((250.0 * k as f32 / 22.0 - 35.0).to_radians())).filter_map(|d| casca.tocar(b.rosto(d.x * x, 0.37 + d.y * 0.585, 3.0), Vec3::NEG_Z)).map(|t| t.0).collect();
    m.com(casca.vestir(tubo(&beira, |t| 0.034 * h * (0.15 + 4.0 * t.min(1.0 - t)).min(1.0), 5, Ponta::Aberta).pintar(Mat::Corda, b.a.contra)))
}

/// O que se vê de um rosto pela fenda do elmo: uma sombra de pele.
pub fn vulto(b: &Boneco) -> Malha {
    elipsoide(b.largo * b.h, 0.42 * b.h, 0.45 * b.h, 4).mover_v(b.rosto(0.0, 0.54, -0.02)).pintar(Mat::Pele, b.a.pele * 0.7).osso(Osso::Cabeca as u8)
}

/// Elmo fechado: casco com quilha, fenda por onde se vê o olho, respiros, rebites e pluma.
fn elmo(b: &Boneco) -> Malha {
    let (h, x, fenda, mut d) = (b.h, b.largo, b.rosto(0.0, 0.48, 0.66), b.dado(33));
    let mut c = Barro::novo();
    c.elipsoide(b.rosto(0.0, 0.60, -0.02), vec3(x + 0.105, 0.50, 0.575) * h).cor(ACO);
    c.elipsoide(b.rosto(0.0, 0.27, 0.07), vec3(x * 0.90 + 0.07, 0.36, 0.49) * h).fundir(0.08 * h);
    c.toco(b.rosto(0.0, 0.66, 0.50), b.rosto(0.0, 0.10, 0.57), 0.035 * h, 0.050 * h).fundir(0.13 * h);
    c.toco(b.rosto(0.0, 0.06, -0.08), b.rosto(0.0, -0.14, -0.10), (x + 0.02) * h, (x + 0.13) * h).fundir(0.08 * h);
    c.tubo(&[(b.rosto(0.0, 0.92, 0.36), 0.03 * h), (b.rosto(0.0, 1.13, 0.0), 0.045 * h), (b.rosto(0.0, 0.92, -0.42), 0.04 * h)]).fundir(0.05 * h);
    c.caixa(fenda, vec3(x * 0.86, 0.040, 0.36) * h, 0.02 * h).fundir(0.012 * h).cavar();
    let dentro = |p: Vec3| (p - fenda).abs().cmplt(vec3(x * 0.87, 0.043, 0.36) * h).all().then_some(ESCURO);
    let mut m = lapidar_tinto(&c, 0.036 * h, 1300, dentro).mat(Mat::Metal);
    let casca = Pano::novo(&m);
    let em = |x: f32, y: f32| casca.tocar(b.rosto(x, y, 3.0), Vec3::NEG_Z).unwrap_or((b.rosto(x, y, 0.5), Vec3::Z));
    for s in [1.0, -1.0] {
        for (coluna, linha) in [(0.11, 0.30), (0.195, 0.30), (0.28, 0.30), (0.11, 0.215), (0.195, 0.215), (0.28, 0.215)] {
            let (p, n) = em(s * coluna, linha);
            m.somar(pousar(torno(&[vec2(0.022 * h, 0.0), Vec2::ZERO], 7, 90.0).girar_x(90.0), (p + n * 0.004 * h, n)).pintar(Mat::Barro, ESCURO));
        }
        for x in [0.09, 0.24, 0.40] {
            m.somar(pousar(rebite(0.027 * h), em(s * x, 0.615 + 0.05 * (1.0 - 6.0 * x * x))));
        }
    }
    // Pluma: cinco mechas que saem do alto e caem para trás.
    let pluma = juntar([-2.0, 2.0, -1.0, 1.0, 0.0].map(|x: f32| {
        let alto = 1.0 - 0.07 * x.abs();
        let pts = [(0.0, 1.06, -0.02), (0.05, 1.42 * alto, -0.14), (0.09, 1.46 * alto, -0.56), (0.10, 1.10 * alto, -0.98), (0.07, 0.62, -1.12 + 0.05 * x.abs())].map(|(a, y, z)| b.rosto(x * a, y, z));
        mecha(&pts, |p| p - b.rosto(0.0, 0.6, -0.5), 0.22 * h, 0.13 * h, 6, 9).cor(cor::variar(b.a.contra, &mut d, 0.10))
    }));
    m.osso(Osso::Cabeca as u8).com(prender(pluma, &b.r, &[Osso::Topo1, Osso::Topo2, Osso::Topo3], 0.14 * h))
}
