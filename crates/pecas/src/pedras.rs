//! A rocha parada, meio enterrada e com musgo, e o pedregulho que rola, limpo e lascado.
use forja::prelude::*;

/// Bloco lascado em planos, com gretas em V que somem onde o ruído deixa; fica centrado na origem.
/// `corte`: 1 = os planos só raspam, 0,75 = tiram lasca grande.
fn bloco(r: Vec3, planos: usize, corte: f32, gretas: usize, tri: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (menor, s) = (r.min_element(), semente as u32);
    let mut b = Barro::novo();
    b.elipsoide(Vec3::ZERO, r * 1.08);
    for _ in 0..planos {
        let n = (d.vec3(1.0) + Vec3::Y * 0.15).normalize_or(Vec3::Y);
        b.livre(n * (n * r).length() * d.entre(corte, 1.0), menor * 8.0, move |p| -p.dot(n)).cavar().fundir(menor * 0.08);
    }
    b.amassar(menor * 0.07, 1.5 / menor, s).amassar(menor * 0.025, 4.5 / menor, s + 1);
    for _ in 0..gretas {
        let (n, o) = (vec3(d.mm(1.0), d.mm(0.5), d.mm(1.0)).normalize_or(Vec3::X), d.mm(0.35) * menor);
        b.livre(Vec3::ZERO, menor * 8.0, move |p| {
            let folha = (p.dot(n) - o + ruido3(p * 1.4 / menor, s) * menor * 0.35).abs();
            let boca = menor * (0.10 + 0.08 * ruido3(p * 1.1 / menor, s + 5));
            (folha - boca * degrau(0.70, 1.0, (p / r).length())) * 0.7
        })
        .cavar();
    }
    b.esculpir(menor * 0.065).simplificar(tri, menor * 0.02).normais(42.0).pintar(Mat::Pedra, cor::variar(cor::PEDRA, &mut d, 0.08)).triplanar()
}

/// Rocha de 1,7 u, assentada na terra: base encardida, musgo em cima e uma lasca solta ao lado.
pub fn rocha() -> Modelo {
    let grande = |gretas: usize| bloco(vec3(0.92, 0.66, 0.78), 13, 0.74, gretas, 2_600, 306).manter(|p| p.y > -0.42).mover(0.0, 0.36, 0.0);
    let lasca = bloco(vec3(0.27, 0.18, 0.22), 9, 0.74, 0, 320, 304).girar_y(35.0).mover(-0.82, 0.10, 0.46);
    let pedra = grande(1).com(lasca).tingir(|v| {
        let mancha = fbm3(v.p * 1.6, 3, 7);
        Vec3::ONE.lerp(vec3(1.10, 1.04, 0.84), degrau(0.0, 0.4, mancha)) * mistura(0.50, 1.05, degrau(-0.02, 0.75, v.p.y)) * (1.0 + 0.35 * mancha)
    });
    // O musgo nasce da forma sem gretas: em cima delas ele espetaria.
    let musgo = musgo_em(&grande(0), 6, 0.20, 312, |p, n| p.y > 0.35 && n.x < 0.5);
    let topo = Arvore::nova(&pedra).acertar(vec3(0.20, 3.0, 0.12), Vec3::NEG_Y, 4.0).map_or(0.9, |t| 3.0 - t.t);
    let mut d = Dado::novo(322);
    let broto = juntar((0..5).map(|k| crate::arvore::folhinha(d.entre(0.26, 0.38), 0.15, 0.4, 0.5, cor::hex(0x5E7434)).girar_z(d.entre(30.0, 60.0)).girar_y(72.0 * k as f32 + d.mm(18.0)).mover(0.20, topo - 0.03, 0.12).dois_lados()));
    Modelo::novo("rocha", juntar([pedra, musgo, broto])).ocupa(0.0, 0.0, 0.85).acabar(0.5, 0.6)
}

/// Pedregulho de 1,7 u, quase redondo: lascas claras onde bateu, terra nas gretas e uma mancha de líquen.
/// O ponto `eixo` é o meio dele: o jogo gira em volta dali.
pub fn pedregulho() -> Modelo {
    let m = bloco(Vec3::splat(0.86), 34, 0.90, 0, 2_600, 411).tingir(|v| {
        let lasca = degrau(0.80, 0.72, v.p.length());
        let liquen = degrau(0.10, 0.30, fbm3(v.p * 1.9, 3, 21));
        (vec3(1.0, 0.94, 0.88) * (0.85 + 0.40 * lasca) * (1.0 + 0.3 * ruido3(v.p * 3.0, 4))).lerp(vec3(1.15, 0.88, 0.45), liquen * 0.7)
    });
    let y = -m.limites().0.y;
    Modelo::novo("pedregulho", m.mover(0.0, y, 0.0)).ponto("eixo", vec3(0.0, y, 0.0), 0.0).ocupa(0.0, 0.0, 0.85).acabar(0.5, 0.4)
}
