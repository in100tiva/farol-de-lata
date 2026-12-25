//! Robô de lata: nenhuma pele, tudo peça rígida presa a um osso, com mangueira sanfonada nas juntas que dobram.
//! A chapa pintada usa a cor da camisa; as juntas, a da calça; as luzes, a de contraste.
use crate::bancada::*;
use crate::boneco::Boneco;
use crate::corpo::{bota, mao};
use crate::rosto::{palpebras, vidro};
use crate::roupa::punho;
use forja::esqueleto::{Osso, prender};
use forja::prelude::*;

const TELA: Vec3 = cor::hex(0x14191C);

/// Peça torneada em pé, de `a` até `b`. O perfil é (raio, fração do caminho).
fn tornear(a: Vec3, b: Vec3, perfil: &[(f32, f32)], lados: usize, vivo: f32) -> Malha {
    let perfil: Vec<Vec2> = perfil.iter().map(|&(r, t)| vec2(r, t * a.distance(b))).collect();
    torno(&perfil, lados, vivo).girar(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize())).mover_v(a)
}
/// Mangueira de `a` a `b`: os gomos deixam dobrar sem parecer borracha esticada.
fn sanfona(a: Vec3, b: Vec3, r: f32, gomos: usize) -> Malha {
    let perfil: Vec<_> = (0..=gomos * 2).map(|i| (if i % 2 == 0 { r * 0.80 } else { r }, i as f32 / (gomos * 2) as f32)).collect();
    tornear(a, b, &perfil, 10, 25.0).pintar(Mat::Couro, cor::hex(0x33363A))
}
/// Risco reto de seção quadrada.
fn barra(a: Vec3, b: Vec3, r: f32) -> Malha {
    tubo(&[a, b], |_| r, 4, Ponta::Plana)
}

pub fn robo(b: &Boneco) -> Malha {
    let (l, lata, junta) = (b.l, b.a.camisa, b.a.calca);
    let chapa = |m: Malha| m.pintar(lata.0, lata.1);
    let aco = |m: Malha| m.pintar(junta.0, junta.1);
    // Caldeira: torneada redonda e achatada na frente.
    let (y0, alto) = (b.tronco_y(0.30), 0.68 * b.m.tronco);
    let perfil = [(0.30, -0.02), (0.78, 0.0), (0.93, 0.05), (0.98, 0.14), (0.98, 0.72), (0.90, 0.86), (0.62, 0.97), (0.30, 1.0), (0.0, 1.0)].map(|(r, y)| vec2(r * l, y * alto));
    let aros = juntar([0.14, 0.72].map(|y| rosca(0.985 * l, 0.035 * l, 22, 4).mover(0.0, y * alto, 0.0)));
    let peito = chapa(torno(&perfil, 22, 45.0)).com(aco(aros)).com(rebite(0.045 * l).mover(0.0, 0.22 * alto, 0.985 * l).repetir_em_volta(14)).escalar(1.0, 1.0, 0.86).mover(0.0, y0, 0.0);
    let painel = painel(b, &Pano::novo(&peito), y0, alto);
    let mut m = peito.com(painel).osso(Osso::Peito as u8);
    m.somar(sanfona(vec3(0.0, b.tronco_y(0.06), 0.0), vec3(0.0, b.tronco_y(0.36), 0.0), 0.70 * l, 4).osso(Osso::Barriga as u8));
    m.somar(sanfona(vec3(0.0, b.tronco_y(0.92), 0.0), b.rosto(0.0, 0.16, 0.0), 0.40 * l, 3).osso(Osso::Peito as u8));
    let bacia = [(0.0, -0.42), (0.45, -0.40), (0.80, -0.16), (0.86, 0.10), (0.78, 0.24), (0.40, 0.27)].map(|(r, y)| vec2(r, y) * l);
    m.somar(chapa(torno(&bacia, 20, 45.0)).com(rebite(0.04 * l).mover(0.0, 0.08 * l, 0.86 * l).repetir_em_volta(12)).escalar(1.0, 1.0, 0.86).mover(0.0, b.tronco_y(0.06), 0.0).osso(Osso::Quadril as u8));
    for s in [1.0, -1.0] {
        let ([(o_braco, ombro), (o_ante, cotovelo), (_, pulso)], [(o_coxa, coxa), (o_canela, joelho), (_, pe)]) = (b.braco(s), b.perna(s));
        let bola = |p: Vec3, r: f32| aco(esfera(r * l, 4).mover_v(p));
        // Chapa em sino: larga embaixo, fina na junta.
        let sino = |de: Vec3, ate: Vec3, larga: f32, fina: f32| chapa(tornear(de, ate, &[(larga * 0.80, 0.0), (larga, 0.02), (larga, 0.20), (mistura(larga, fina, 0.6), 0.55), (fina, 0.92), (fina * 0.6, 1.0)].map(|(r, t)| (r * l, t)), 14, 50.0));
        m.somar(bola(ombro, 0.40).com(sanfona(ombro, cotovelo, 0.24 * l, 4)).osso(o_braco));
        m.somar(sino(pulso, cotovelo, 0.37, 0.27).com(aco(punho(pulso, (cotovelo - pulso).normalize(), 0.36 * l, 0.14 * l, 0.04 * l))).com(bola(cotovelo, 0.29)).osso(o_ante));
        m.somar(mao(b, s, 1.05, 0.0).pintar(Mat::Couro, cor::hex(0x3C3F44)));
        m.somar(sanfona(coxa + Vec3::Y * 0.1 * l, joelho, 0.29 * l, 3).osso(o_coxa));
        m.somar(sino(vec3(pe.x, pe.y * 0.9, 0.0), joelho, 0.44, 0.32).com(bola(joelho, 0.33)).osso(o_canela));
        m.somar(bota(b, s, junta, 0.5 * (pe.y + joelho.y)));
    }
    m.com(cabeca(b)).com(corda(b))
}

/// Mostrador de ponteiro, respiro e duas lâmpadas no peito.
fn painel(b: &Boneco, casco: &Pano, y0: f32, alto: f32) -> Malha {
    let l = b.l;
    let em = |x: f32, y: f32| casco.tocar(vec3(x * l, y0 + y * alto, 2.0), Vec3::NEG_Z).unwrap_or((vec3(x * l, y0 + y * alto, l), Vec3::Z));
    let perfil = [vec2(0.30, -0.10), vec2(0.30, 0.05), vec2(0.27, 0.075), vec2(0.23, 0.05), vec2(0.23, 0.02), vec2(0.0, 0.02)].map(|p| p * l);
    let aro = torno(&perfil, 16, 40.0).girar_x(90.0).pintar(Mat::Metal, LATAO);
    let fundo = disco(0.235 * l, 16).girar_x(90.0).mover(0.0, 0.0, 0.026 * l).pintar(Mat::Louca, cor::hex(0xEFE8D8));
    let ponteiro = barra(vec3(0.0, -0.05, 0.045) * l, vec3(0.0, 0.17, 0.045) * l, 0.016 * l).girar_z(-38.0).pintar(Mat::Louca, cor::hex(0xB3352A));
    let riscos = juntar((0..7).map(|k| barra(vec3(0.0, 0.16, 0.03) * l, vec3(0.0, 0.21, 0.03) * l, 0.010 * l).girar_z(-105.0 + 35.0 * k as f32).pintar(Mat::Louca, TELA)));
    let mut m = pousar(juntar([aro, fundo, ponteiro, riscos]), em(-0.34, 0.50));
    for (y, larg) in [(0.62, 0.22), (0.52, 0.195), (0.42, 0.17)] {
        m.somar(pousar(barra(Vec3::NEG_X * larg * l, Vec3::X * larg * l, 0.036 * l), em(0.36, y)).pintar(Mat::Barro, TELA));
    }
    for (x, c) in [(0.24, b.a.contra), (0.48, cor::hex(0xC24A35))] {
        m.somar(pousar(elipsoide(0.07 * l, 0.07 * l, 0.05 * l, 2).pintar(Mat::Louca, c).brilhar(0.5), em(x, 0.27)));
    }
    m
}

/// Cabeça de caixa com tela escura. Os olhos são lâmpadas com persiana, a boca é um risco de luz no osso `Boca`.
fn cabeca(b: &Boneco) -> Malha {
    let (h, r, lata, junta, luz) = (b.h, b.olho * b.h, b.a.camisa, b.a.calca, b.a.contra);
    let (meio, frente) = (b.rosto(0.0, 0.50, 0.0).y, b.rosto(0.0, 0.52, 0.42).z);
    let mut m = caixa(1.02 * h, 0.82 * h, 0.82 * h, 0.165 * h).mover_v(b.rosto(0.0, 0.53, 0.0)).pintar(lata.0, lata.1);
    m.somar(caixa(0.88 * h, 0.62 * h, 0.12 * h, 0.038 * h).mover(0.0, meio, frente - 0.03 * h).pintar(junta.0, junta.1));
    m.somar(caixa(0.78 * h, 0.52 * h, 0.12 * h, 0.030 * h).mover(0.0, meio, frente - 0.012 * h).pintar(Mat::Louca, TELA));
    // Orelhas de parafuso e o pé da antena.
    let porca = torno(&[(0.15, 0.0), (0.15, 0.07), (0.13, 0.09), (0.08, 0.09), (0.08, 0.14), (0.0, 0.16)].map(|(r, y)| vec2(r, y) * h), 10, 50.0).pintar(junta.0, junta.1);
    for (giro, onde) in [(-90.0, vec2(0.50, 0.52)), (90.0, vec2(-0.50, 0.52)), (0.0, vec2(0.0, 0.93))] {
        m.somar(porca.clone().girar_z(giro).mover_v(b.rosto(onde.x, onde.y, 0.0)));
    }
    for o in [Osso::PalpebraE, Osso::PalpebraD] {
        m.somar(vidro(r, luz, luz * 0.75).brilhar(0.9).mover_v(b.em(o)));
    }
    let mut m = m.osso(Osso::Cabeca as u8).com(palpebras(&b.r, r, b.palpebra + 8.0, junta));
    for (s, o, g) in [(1.0, Osso::SobrancelhaE, b.cenho[0]), (-1.0, Osso::SobrancelhaD, b.cenho[1])] {
        let onde = vec3(b.em(o).x, b.em(o).y, frente + 0.075 * h);
        m.somar(caixa(0.24 * h, 0.055 * h, 0.06 * h, 0.02 * h).girar_z(s * g).mover_v(onde).pintar(lata.0, lata.1).osso(o as u8));
    }
    let dentes = juntar([-2.0, -1.0, 0.0, 1.0, 2.0].map(|k: f32| barra(Vec3::Y * -0.04 * h, Vec3::Y * 0.04 * h, 0.034 * h).mover(k * 0.072 * h, b.sorriso * 0.02 * h * k * k, 0.0)));
    m.somar(dentes.mover(0.0, b.em(Osso::Boca).y, frente + 0.052 * h).pintar(Mat::Louca, luz).brilhar(0.8).osso(Osso::Boca as u8));
    let ponta = b.em(Osso::Topo1) + b.m.topo;
    let vara = tubo(&[b.em(Osso::Topo1), b.em(Osso::Topo2), b.em(Osso::Topo3), ponta], |_| 0.022 * h, 6, Ponta::Aberta).pintar(Mat::Metal, junta.1);
    m.com(prender(vara.com(esfera(0.075 * h, 3).mover_v(ponta).pintar(Mat::Louca, luz).brilhar(0.9)), &b.r, &[Osso::Topo1, Osso::Topo2, Osso::Topo3], 0.10 * h))
}

/// Chave de dar corda, nas costas. Balança no osso `Solto`; o jogo pode girá-la nele em Z.
fn corda(b: &Boneco) -> Malha {
    let l = b.l;
    let eixo = capsula(Vec3::Z * 0.25 * l, Vec3::NEG_Z * 0.45 * l, 0.075 * l, 8);
    let asas = juntar([0.20, -0.20].map(|x| rosca(0.17 * l, 0.055 * l, 12, 5).girar_x(90.0).mover(x * l, 0.0, -0.48 * l)));
    eixo.com(asas).mover_v(b.em(Osso::Solto)).pintar(Mat::Metal, LATAO).osso(Osso::Solto as u8)
}
