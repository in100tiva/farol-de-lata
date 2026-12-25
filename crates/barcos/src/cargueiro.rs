//! O cargueiro: baixo, comprido e teimoso. Três porões, cabine alta na popa e a maior chave do mar.
use crate::casco::Casco;
use crate::estampa::{Chapa, carimbar, lisa, montar, quadro, roda};
use crate::ferragens::*;
use crate::pintura::*;
use forja::prelude::*;

const CASCO: Casco = Casco { meio: 3.64, boca: 0.95, borda: 0.50, sobe: [0.58, 0.28], curva: 4.0, fundo: 0.34, pe: [0.86, 0.97], bojo: -0.2, proa: [4.6, 0.52], popa: [7.0, 0.5], dobra: 0.095 };
/// Onde a chave entra no casco, e o topo do mastro.
const EIXO: Vec3 = vec3(0.94, 0.28, -0.20);
const TOPO: Vec3 = vec3(0.0, 2.20, 1.39);
/// Altura do convés no meio do barco, e quanto a chaminé é mais larga e mais alta que a do pesqueiro.
const CONVES: f32 = 0.42;
const CHAMINE: [f32; 2] = [1.7, 2.9];

/// 7,5 × 2,1 u.
pub fn cargueiro() -> Modelo {
    let mut l = vec![];
    for s in [1.0, -1.0] {
        let m = CASCO.metade(&[(0.45, cor::PANO_VERMELHO), (0.80, cor::PANO_AZUL), (1.0, cor::CREME)], 64);
        l.push(Chapa { malha: if s > 0.0 { m } else { m.espelhada_x().deslocar_uv(0.6, 0.3) }, lugar: Mat4::IDENTITY, imprime: Box::new(move |m| costado(m, s)) });
    }
    l.push(lisa(CASCO.conves(0.09, 48, 8).pintar(Mat::Lata, cor::PANO_VERMELHO * 0.8)));
    l.push(lisa(CASCO.quilhas()));
    l.push(lisa(arruela(EIXO, 0.24)));
    l.push(lisa(mastro(vec3(0.0, CONVES, 1.39), TOPO, 0.075).com(creme(tubo(&[vec3(-0.46, 1.72, 1.39), vec3(0.46, 1.76, 1.39)], |_| 0.04, 6, Ponta::Redonda)))));
    // A tampa do meio foi posta com pressa.
    l.extend([(-0.62, 0.0), (0.72, 1.0), (2.06, 0.0)].into_iter().flat_map(|(z, torta)| porao(z, torta)));
    l.extend(cabine());
    l.push(chamine(chamine_torta(), CHAMINE[0], CHAMINE[1], cor::PANO_VERMELHO, cor::CREME));
    Modelo::novo("cargueiro", montar(l, 0.30, 0.8, |m| m))
        .parte("chave", chave(0.70, 0.55, 0.62), EIXO, Vec3::X)
        .parte("bandeira", flamula(0.85, cor::PANO_MOSTARDA), TOPO - Vec3::Y * 0.36, Vec3::Y)
        .ponto("luz_verde", vec3(-1.08, 0.68, 1.50), 0.0)
        .ponto("luz_vermelha", vec3(1.08, 0.68, 1.50), 0.0)
        .ponto("luz_branca", TOPO + Vec3::Y * 0.12, 0.0)
        .ponto("esteira", vec3(0.0, 0.05, -3.75), 0.0)
        .ponto("fumaca", chamine_torta().transform_point3(Vec3::Y * BOCA * CHAMINE[1]), 0.0)
        .ponto("lanterna", vec3(0.0, 1.3, 0.72), 0.0)
}

fn costado(m: Malha, s: f32) -> Malha {
    let no_azul = |v: &Vert| (v.p.y > 0.02 && v.p.x * s > 0.1).then(|| vec2(v.p.z, v.p.y));
    let m = emblema(m, &ancora(cor::PANO_AZUL), 0.36, |v| no_azul(v).map(|q| q - vec2(2.70, 0.25)));
    let m = vigias(m, &[-2.9, -2.45, -2.0, -1.55].map(|z| vec2(z, 0.19)), 0.062, cor::CREME, no_azul);
    let m = CASCO.rebites(CASCO.luz_de_bordo(m, s, 1.50, 0.15), 0.135, 0.36);
    if s > 0.0 { placa(m, s, 1.75) } else { placa(raspada(m, s, vec3(-0.94, 0.26, 1.75), 1.9), s, 0.55) }
}
/// Chapa nova rebitada por cima de um furo antigo, um pouco torta.
fn placa(m: Malha, s: f32, z: f32) -> Malha {
    let onde = |v: &Vert| if v.p.x * s > 0.4 { Vec2::from_angle(0.09).rotate(vec2(v.p.z - z, v.p.y - 0.18)) } else { Vec2::splat(9.0) };
    let m = carimbar(m, 0.12, |v| quadro(onde(v), Vec2::ZERO, vec2(0.23, 0.125), 0.02), tinta(NUA));
    carimbar(m, 0.034, |v| roda(onde(v).abs(), vec2(0.185, 0.085), 0.016), tinta(PRETO))
}

/// Braçola creme com a tampa por cima, que tem uma lanterna impressa. `torta` 1 = mal encaixada.
fn porao(z: f32, torta: f32) -> [Chapa<'static>; 2] {
    let planta = arredondar(&[vec2(-0.66, -0.60), vec2(0.66, -0.60), vec2(0.66, 0.60), vec2(-0.66, 0.60)], 0.14, 4, true);
    let tampa = chapa(&planta, &[], 0.12, 0.05).girar_x(-90.0).pintar(Mat::Lata, cor::PANO_MOSTARDA);
    let desenho = lanterna(cor::PANO_MOSTARDA);
    let lugar = Mat4::from_translation(vec3(0.05 * torta, CONVES + 0.27 + 0.03 * torta, z)) * Mat4::from_rotation_y(0.12 * torta) * Mat4::from_rotation_z(-0.07 * torta);
    [
        lisa(caixa(1.18, 0.34, 1.06, 0.04).mover(0.0, CONVES + 0.06, z).pintar(Mat::Lata, cor::CREME)),
        Chapa {
            malha: tampa,
            lugar,
            imprime: Box::new(move |m| {
                let m = carimbar(m, f32::MAX, |v| v.p.y - 0.022, tinta(cor::CREME));
                emblema(m, &desenho, 0.94, |v| (v.n.y > 0.8).then(|| vec2(v.p.z + 0.04, v.p.x)))
            }),
        },
    ]
}

fn cabine_torta() -> Mat4 {
    Mat4::from_translation(vec3(0.0, CONVES - 0.04, -2.25)) * Mat4::from_rotation_z(-2.5f32.to_radians())
}
fn chamine_torta() -> Mat4 {
    cabine_torta() * Mat4::from_translation(vec3(0.0, 0.80, -0.40)) * Mat4::from_rotation_x(-7f32.to_radians())
}
/// Dois andares: em baixo a casa das máquinas, em cima a ponte, mais larga, com o capitão de cara feia.
fn cabine() -> [Chapa<'static>; 3] {
    let em = |y: f32, z: f32| cabine_torta() * Mat4::from_translation(vec3(0.0, y, z));
    let planta = arredondar(&[vec2(-0.90, -0.50), vec2(0.90, -0.50), vec2(0.90, 0.50), vec2(-0.90, 0.50)], 0.16, 4, true);
    [
        Chapa {
            malha: creme(caixa(1.46, 0.82, 1.35, 0.06).mover(0.0, 0.41, 0.0)),
            lugar: em(0.0, 0.0),
            imprime: Box::new(|m| {
                let m = [Vec3::X, Vec3::NEG_X, Vec3::Z].into_iter().fold(m, |m, lado| vigias(m, &[-0.42, 0.0, 0.42].map(|x| vec2(x, 0.50)), 0.085, cor::PANO_AZUL, |v| na_parede(v, lado)));
                passagem(m, Vec3::NEG_Z, 0.30, 0.66, cor::PANO_AZUL)
            }),
        },
        Chapa { malha: creme(caixa(1.62, 0.58, 0.80, 0.05).mover(0.0, 0.29, 0.0)), lugar: em(0.80, 0.27), imprime: Box::new(ponte) },
        Chapa {
            malha: chapa(&planta, &[], 0.13, 0.055).girar_x(-90.0).pintar(Mat::Lata, cor::PANO_AZUL),
            lugar: em(1.41, 0.27),
            imprime: Box::new(|m| carimbar(m, f32::MAX, |v| v.p.y - 0.025, tinta(cor::CREME))),
        },
    ]
}
fn ponte(m: Malha) -> Malha {
    let (c, meia) = (vec2(0.0, 0.31), vec2(0.24, 0.17));
    let m = vidraca(m, Vec3::Z, c, meia, cor::PANO_AZUL);
    let m = gente(m, Gente::Capitao, Vec3::Z, c - vec2(0.02, 0.0), 0.35, |q| quadro(q, c, meia, 0.05), cor::PANO_AZUL);
    let m = [-0.53, 0.53].into_iter().fold(m, |m, x| vidraca(m, Vec3::Z, vec2(x, 0.31), vec2(0.18, 0.17), cor::PANO_AZUL));
    [Vec3::X, Vec3::NEG_X].into_iter().fold(m, |m, lado| vidraca(m, lado, c, vec2(0.26, 0.17), cor::PANO_AZUL))
}
