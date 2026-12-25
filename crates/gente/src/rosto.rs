//! Rosto de gente: crânio com nariz e orelhas, olhos de vidro, pálpebras que fecham, sobrancelhas de lã e a boca
//! que abre e fecha. Tudo em alturas de cabeça: serve para 2,5 ou 7 cabeças.
use crate::bancada::*;
use crate::boneco::{Boneco, par};
use forja::esqueleto::{Osso, Repouso};
use forja::prelude::*;

/// Cabeça de uma peça só: crânio, mandíbula, bochechas, nariz e orelhas.
pub fn cabeca(b: &Boneco) -> Malha {
    let (h, x, n, pele) = (b.h, b.largo, b.nariz, b.a.pele);
    let corado = |k: f32| pele.lerp(pele * vec3(1.06, 0.62, 0.52), k);
    let mut d = b.dado(1);
    let mut c = Barro::novo();
    c.amassar(0.008 * h, 2.6 / h, b.a.semente as u32 + 5);
    c.elipsoide(b.rosto(0.0, 0.57, -0.02), vec3(x, 0.44, 0.47) * h).cor(pele).osso(Osso::Cabeca as u8);
    c.elipsoide(b.rosto(0.0, 0.30, 0.09), vec3(x * 0.77, 0.235, 0.33) * h).fundir(0.14 * h);
    c.elipsoide(b.rosto(0.0, 0.125, 0.28), vec3(0.14, 0.080, 0.10) * h).fundir(0.09 * h);
    for l in [1.0, -1.0] {
        c.elipsoide(b.rosto(l * x * 0.52, 0.33, 0.25), vec3(0.145, 0.115, 0.14) * h).fundir(0.09 * h);
        c.pinta(b.rosto(l * x * 0.68, 0.34, 0.38), 0.16 * h, corado(0.85), 0.7);
    }
    // Testa que faz aba por cima dos olhos.
    c.elipsoide(b.rosto(0.0, 0.67, 0.24), vec3(x * 0.68, 0.11, 0.19) * h).fundir(0.09 * h);
    for o in [Osso::PalpebraE, Osso::PalpebraD] {
        c.esfera(b.em(o) + vec3(0.0, -0.005 * h, 0.060 * h), (b.olho + 0.040) * h).fundir(0.045 * h).cavar();
    }
    let ponta = b.rosto(d.mm(0.012), 0.385, 0.43 + n.z * 0.55);
    c.toco(b.rosto(0.0, 0.54, 0.41), ponta, 0.036 * h, n.x * 0.55 * h).fundir(0.05 * h);
    c.elipsoide(ponta, n * h).fundir(0.03 * h).cor(corado(0.40));
    for l in [1.0, -1.0] {
        c.elipsoide(ponta + vec3(l * n.x * 0.78, -0.022, -0.040) * h, n * vec3(0.52, 0.58, 0.66) * h).fundir(0.022 * h);
        let q = Quat::from_rotation_y(-l * d.entre(0.42, 0.62)) * Quat::from_rotation_z(-l * 0.12);
        let orelha = b.rosto(l * (x + 0.012), 0.45, -0.04);
        c.elipsoide(orelha, vec3(0.045, 0.125, 0.085) * h).girar(q).cor(corado(0.25)).fundir(0.025 * h);
        c.elipsoide(orelha + q * vec3(l * 0.042, 0.012, 0.006) * h, vec3(0.030, 0.078, 0.048) * h).girar(q).fundir(0.02 * h).cavar();
    }
    c.pinta(ponta + Vec3::Z * 0.06 * h, 0.12 * h, corado(0.9), 0.45);
    lapidar(&c, 0.034 * h, 1250).mat(Mat::Pele)
}

/// Bola de vidro virada para +Z: menina, íris e branco são faixas de ângulo a partir da frente.
pub fn vidro(r: f32, iris: Vec3, branco: Vec3) -> Malha {
    let faixas = [(100.0, 39.0, 3, branco), (39.0, 20.0, 1, iris), (20.0, 0.01, 2, cor::hex(0x0E0B0A))];
    juntar(faixas.map(|(a, z, n, c): (f32, f32, usize, Vec3)| {
        let perfil: Vec<Vec2> = (0..=n).map(|k| mistura(a, z, k as f32 / n as f32).to_radians().sin_cos()).map(|(s, c)| vec2(s, c) * r).collect();
        torno(&perfil, 12, 90.0).cor(c)
    }))
    .cada(|v| v.n = v.p.normalize_or(Vec3::Y))
    .girar_x(90.0)
    .mat(Mat::Louca)
}

/// Olhos de raio `r`, com um ponto de luz cada. Servem a gente e a bicho, como as pálpebras.
pub fn olhos(rep: &Repouso, r: f32, iris: Vec3, branco: Vec3) -> Malha {
    let luz = esfera(r * 0.20, 2).mover_v(vec3(0.30, 0.42, 0.86).normalize() * r * 0.97).pintar(Mat::Louca, Vec3::ONE).brilhar(0.35);
    let olho = vidro(r, iris, branco).com(luz);
    juntar([Osso::PalpebraE, Osso::PalpebraD].map(|o| olho.clone().mover_v(rep[o as usize]))).osso(Osso::Cabeca as u8)
}

/// Casca de bola em volta da origem, polo em +Y, com a borda a `abre` graus do polo.
fn casca(r: f32, esp: f32, abre: f32, lados: usize, passos: usize) -> Malha {
    let em = |r: f32, g: f32| vec2(r * g.to_radians().sin(), r * g.to_radians().cos());
    let mut p = vec![em(r - esp, abre - 10.0), em(r - esp * 0.8, abre), em(r, abre + 1.0)];
    p.extend((0..=passos).map(|k| em(r, (abre - 7.0) * (1.0 - k as f32 / passos as f32))));
    torno(&p, lados, 70.0)
}

/// Pálpebras, abertas a tantos graus. As de cima moram nos ossos `PalpebraE/D`: em repouso ficam guardadas sob a
/// testa e fecham ao girar 95 graus em X. As de baixo são fixas e escondem o fim do curso.
pub fn palpebras(rep: &Repouso, r: f32, aberta: f32, (mat, cor): (Mat, Vec3)) -> Malha {
    let (fora, esp) = (r * 1.17, r * 0.14);
    // Risco dos cílios na beira: desenha o olho aberto e mostra de longe que ele fechou.
    let cilios: Vec<Vec3> = (0..=6).map(|k| rumo(-75.0 + 25.0 * k as f32) * fora * 0.985 + Vec3::Y * r * 0.03).collect();
    let cilios = tubo(&cilios, |t| r * 0.13 * (0.45 + 0.55 * (PI * t).sin()), 3, Ponta::Aberta).cor(cor::hex(0x2C1B14));
    let cima = casca(fora, esp, 90.0, 11, 3).cor(cor).com(cilios);
    let baixo = casca(fora * 0.985, esp, 54.0, 9, 1).girar_x(176.0).cor(cor).osso(Osso::Cabeca as u8);
    juntar([(1.0, Osso::PalpebraE), (-1.0, Osso::PalpebraD)].map(|(l, o)| {
        let caida = -l * (30.0 - aberta).clamp(0.0, 16.0) * 0.5;
        cima.clone().girar_x(-aberta).girar_z(caida).osso(o as u8).com(baixo.clone()).mover_v(rep[o as usize])
    }))
    .mat(mat)
}

/// Sobrancelhas de lã, cada uma no próprio osso; `grossa` = 1 é a comum.
pub fn sobrancelhas(b: &Boneco, rosto: &Pano, grossa: f32) -> Malha {
    let h = b.h;
    let mut d = b.dado(2);
    juntar([(1.0, Osso::SobrancelhaE, b.cenho[0]), (-1.0, Osso::SobrancelhaD, b.cenho[1])].map(|(l, o, cenho)| {
        // Brava, ela desce até encostar no olho.
        let c = b.em(o) - Vec3::Y * 0.0014 * h * cenho.max(0.0);
        let g = (cenho + d.mm(3.0)).to_radians();
        let pts = [(-0.105, -0.016), (-0.035, 0.014), (0.045, 0.014), (0.120, -0.026)].map(|(x, y)| {
            let p = vec2(x, y).rotate(Vec2::from_angle(g)) * h;
            let p = vec3(c.x + l * p.x, c.y + p.y, 0.0);
            p + Vec3::Z * (rosto.tocar(p + Vec3::Z, Vec3::NEG_Z).map_or(c.z, |t| t.0.z) + 0.014 * h * grossa)
        });
        mecha(&pts, |_| vec3(l * 0.25, 0.25, 1.0), 0.066 * h * grossa, 0.060 * h * grossa, 7, 6).osso(o as u8)
    }))
    .cor(b.a.pelo * 0.9)
}

/// Boca aberta com lábio e língua. Escalar o osso `Boca` em Y até 0,05 deixa só o risco dela fechada.
pub fn boca(b: &Boneco, rosto: &Pano) -> Malha {
    let h = b.h;
    let c = b.em(Osso::Boca);
    let (w, a) = (b.boca.x * 0.5 * h, b.boca.y * h);
    let pele = |x: f32, y: f32, alto: f32| vec3(x, y, rosto.tocar(vec3(x, y, 2.0), Vec3::NEG_Z).map_or(c.z, |t| t.0.z) + alto * h);
    let (labio, fundo) = (b.a.pele * vec3(0.92, 0.52, 0.46), cor::hex(0x3B1210));
    // Anéis do meio para fora: raio, relevo e cor.
    let aneis = [(0.02, 0.004, fundo * 0.6), (0.60, 0.006, fundo), (0.86, 0.014, fundo), (0.97, 0.030, labio), (1.12, 0.026, labio), (1.28, -0.012, labio)];
    let (n, mut k) = (14, 0);
    let boca = superficie(n, aneis.len() - 1, |u, v| {
        let i = (v * (aneis.len() - 1) as f32).round() as usize;
        let (s, co) = (-u * TAU).sin_cos();
        let (x, y) = (co * w * aneis[i].0, s * if s > 0.0 { a * 0.22 } else { a * 0.86 } * aneis[i].0);
        // Sorriso: os cantos sobem (ou caem, na emburrada). O relevo é sobre a pele, que faz curva ali.
        pele(x, c.y + y + b.sorriso * a * (x / w).powi(2), aneis[i].1)
    })
    .cada(|v| {
        v.cor = aneis[k / (n + 1)].2;
        k += 1;
    })
    .normais(80.0);
    let lingua = elipsoide(w * 0.60, a * 0.20, 0.024 * h, 3).mover_v(pele(0.0, c.y - a * 0.58, 0.004)).cor(cor::hex(0xC9543F));
    boca.com(lingua).mat(Mat::Pele).osso(Osso::Boca as u8)
}

/// Óculos de arame, um pouco tortos, na ponta do nariz.
pub fn oculos(b: &Boneco) -> Malha {
    let (h, r, aro) = (b.h, 0.0150 * b.h, 0.125 * b.h);
    let olho = b.em(Osso::PalpebraE);
    let em = |x: f32, y: f32, z: f32| vec3(x, olho.y + y * h, olho.z + z * h);
    let mut m = Malha::nova();
    for l in [1.0, -1.0] {
        let c = b.em(par(l, Osso::PalpebraE, Osso::PalpebraD)) + vec3(l * 0.022, -0.045, 0.150) * h;
        let volta: Vec<Vec3> = (0..=12).map(|k| Vec2::from_angle(TAU * k as f32 / 12.0) * aro).map(|q| c + vec3(q.x, q.y * 0.92, -l * q.x * 0.30)).collect();
        m.somar(tubo(&volta, |_| r, 4, Ponta::Aberta));
        m.somar(tubo(&[c + vec3(l * aro, 0.02 * h, -aro * 0.30), b.rosto(l * (b.largo + 0.02), 0.52, 0.12), b.rosto(l * (b.largo + 0.04), 0.55, -0.06)], |_| r, 4, Ponta::Aberta));
    }
    let x = olho.x + 0.022 * h - aro * 0.96;
    m.somar(tubo(&[em(-x, -0.03, 0.18), em(-x * 0.4, 0.0, 0.22), em(x * 0.4, 0.0, 0.22), em(x, -0.03, 0.18)], |_| r, 4, Ponta::Aberta));
    m.pintar(Mat::Metal, cor::hex(0xB58B3E)).osso(Osso::Cabeca as u8)
}
