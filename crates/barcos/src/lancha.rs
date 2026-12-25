//! A lancha do correio: branca de listra vermelha, com um envelope no convés e uma chavinha que não para.
use crate::casco::Casco;
use crate::estampa::{Chapa, carimbar, lisa, montar, quadro};
use crate::ferragens::*;
use crate::pintura::*;
use forja::prelude::*;

const CASCO: Casco = Casco { meio: 1.06, boca: 0.335, borda: 0.27, sobe: [0.20, 0.02], curva: 1.8, fundo: 0.14, pe: [0.45, 0.80], bojo: -0.45, proa: [2.0, 0.80], popa: [14.0, 0.35], dobra: 0.040 };
/// Onde a chave entra no casco, e o topo do mastro.
const EIXO: Vec3 = vec3(0.31, 0.13, -0.30);
const TOPO: Vec3 = vec3(0.0, 0.98, -0.82);
const BRANCO: Vec3 = cor::hex(0xFAF7EE);
/// Meia largura da listra que corre da proa à popa, por cima da cabine.
const LISTRA: f32 = 0.085;
/// Onde assenta a cabine.
const CABINE: Vec3 = vec3(0.0, 0.22, -0.32);
const CHAMINE: [f32; 2] = [0.50, 0.62];

/// 2,2 × 0,75 u.
pub fn lancha() -> Modelo {
    let mut l = vec![];
    for s in [1.0, -1.0] {
        let m = CASCO.metade(&[(0.40, BRANCO), (0.72, cor::PANO_VERMELHO), (1.0, BRANCO)], 32);
        l.push(Chapa { malha: if s > 0.0 { m } else { m.espelhada_x().deslocar_uv(0.6, 0.3) }, lugar: Mat4::IDENTITY, imprime: Box::new(move |m| CASCO.luz_de_bordo(m, s, 0.15, 0.06)) });
    }
    l.push(Chapa { malha: CASCO.conves(0.03, 24, 6).pintar(Mat::Lata, BRANCO), lugar: Mat4::IDENTITY, imprime: Box::new(conves) });
    l.push(lisa(CASCO.quilhas()));
    l.push(lisa(arruela(EIXO, 0.062)));
    l.push(lisa(mastro(vec3(0.0, 0.22, -0.68), TOPO, 0.028)));
    l.extend(cabine());
    l.push(chamine(chamine_torta(), CHAMINE[0], CHAMINE[1], cor::PANO_VERMELHO, cor::CREME));
    Modelo::novo("lancha", montar(l, 0.14, 0.35, |m| m))
        .parte("chave", chave(0.15, 0.12, 0.23), EIXO, Vec3::X)
        .parte("bandeira", flamula(0.34, cor::PANO_AZUL), TOPO - Vec3::Y * 0.14, Vec3::Y)
        .ponto("luz_verde", vec3(-0.40, 0.34, 0.15), 0.0)
        .ponto("luz_vermelha", vec3(0.40, 0.34, 0.15), 0.0)
        .ponto("luz_branca", TOPO + Vec3::Y * 0.06, 0.0)
        .ponto("esteira", vec3(0.0, 0.05, -1.1), 0.0)
        .ponto("fumaca", chamine_torta().transform_point3(Vec3::Y * BOCA * CHAMINE[1]), 0.0)
        .ponto("lanterna", vec3(0.0, 0.60, 0.30), 0.0)
}

fn listra(m: Malha) -> Malha {
    carimbar(m, f32::MAX, |v| if v.n.y > 0.5 { v.p.x.abs() - LISTRA } else { 1.0 }, tinta(cor::PANO_VERMELHO))
}
/// Um envelope de via aérea por cima da listra, com a beira riscada de vermelho e azul.
fn conves(m: Malha) -> Malha {
    const TAM: f32 = 0.56;
    let papel = |v: &Vert| vec2(v.p.z - 0.31, v.p.x);
    let m = emblema(listra(m), &envelope(cor::PANO_VERMELHO), TAM, |v| Some(papel(v)));
    let risca = |m: Malha, de: f32, cor: Vec3| {
        carimbar(m, 0.035, |v| {
            let q = papel(v);
            let beira = quadro(q, Vec2::ZERO, vec2(0.50, 0.34) * TAM, 0.03).max(-quadro(q, Vec2::ZERO, vec2(0.445, 0.285) * TAM, 0.01));
            beira.max(((q.x + q.y + 9.0 - de).rem_euclid(0.13) - 0.065).abs() * 0.707 - 0.0155)
        }, tinta(cor))
    };
    risca(risca(m, 0.0, cor::PANO_VERMELHO), 0.065, cor::PANO_AZUL)
}

/// Caída para trás, como quem corre.
fn chamine_torta() -> Mat4 {
    Mat4::from_translation(CABINE + vec3(0.0, 0.33, -0.13)) * Mat4::from_rotation_x(-20f32.to_radians())
}
/// Cabine baixa de testa inclinada, com o carteiro na frente.
fn cabine() -> [Chapa<'static>; 2] {
    let corre = |p: Vec3| vec3(p.x, p.y, p.z - 0.62 * p.y * (p.z + 0.28));
    let planta = arredondar(&[vec2(-0.27, -0.25), vec2(0.27, -0.25), vec2(0.27, 0.25), vec2(-0.27, 0.25)], 0.09, 5, true);
    [
        Chapa {
            malha: caixa(0.46, 0.32, 0.56, 0.035).mover(0.0, 0.16, 0.0).deformar(corre).pintar(Mat::Lata, BRANCO),
            lugar: Mat4::from_translation(CABINE),
            imprime: Box::new(|m| {
                let (c, meia) = (vec2(0.0, 0.195), vec2(0.17, 0.085));
                let m = vidraca(m, Vec3::Z, c, meia, cor::PANO_VERMELHO);
                let m = gente(m, Gente::Pescador, Vec3::Z, c, 0.16, |q| quadro(q, c, meia, 0.05), cor::PANO_AZUL);
                [Vec3::X, Vec3::NEG_X].into_iter().fold(m, |m, lado| vidraca(m, lado, vec2(0.04 * lado.x, 0.195), vec2(0.15, 0.075), cor::PANO_VERMELHO))
            }),
        },
        Chapa { malha: chapa(&planta, &[], 0.065, 0.028).girar_x(-90.0).mover(0.0, 0.335, -0.045).pintar(Mat::Lata, BRANCO), lugar: Mat4::from_translation(CABINE), imprime: Box::new(listra) },
    ]
}
