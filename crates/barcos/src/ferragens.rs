//! O que os barcos têm igual, cada um no seu tamanho: a chave, a bandeira, a chaminé e a solda.
use crate::estampa::{Chapa, carimbar, cinta};
use crate::pintura::*;
use forja::prelude::*;

/// Chave de dar corda, com o eixo em X: duas orelhas furadas a `abre` u do eixo, de raio `r`, a `haste` u do casco.
pub fn chave(abre: f32, r: f32, haste: f32) -> Malha {
    let orelha = |lado: f32| (0..=18).map(move |k| vec2(abre * lado, 0.0) + Vec2::from_angle((-140.0 + 280.0 * k as f32 / 18.0 + if lado < 0.0 { 180.0 } else { 0.0 }).to_radians()) * r);
    let furo = |lado: f32| contorno(16, |_| r * 0.44).iter().map(|p| *p + vec2(abre * 1.08 * lado, 0.0)).collect::<Vec<_>>();
    let orelhas = chapa(&orelha(1.0).chain(orelha(-1.0)).collect::<Vec<_>>(), &[furo(1.0), furo(-1.0)], r * 0.38, r * 0.13);
    // A chapa nasce em XY: as orelhas passam a abrir em Z e a base delas a olhar para o casco. O pino a atravessa e entra
    // pouco no casco: comprido, furaria o convés.
    let pino = tubo(&[vec3(r * 0.05, 0.0, 0.0), vec3(haste + r * 0.42, 0.0, 0.0)], |_| r * 0.31, 12, Ponta::Redonda);
    orelhas.girar_y(-90.0).girar_z(-90.0).mover(haste, 0.0, 0.0).com(pino).pintar(Mat::Lata, LATAO).assar_ao(0.3, 0.8, false)
}
/// A arruela em volta dela, encostada no casco em `p`.
pub fn arruela(p: Vec3, r: f32) -> Malha {
    cilindro(r, r * 0.5, r * 0.12, 16).girar_z(-90.0).mover_v(p - Vec3::X * r * 0.2).pintar(Mat::Lata, NUA)
}

/// Bandeira de lata de `tam` u, com a tralha na origem e as duas pontas para a popa.
pub fn flamula(tam: f32, cor: Vec3) -> Malha {
    superficie(6, 2, |u, v| vec3(0.07 * (u * 5.0).sin() * u, (v - 0.5) * mistura(0.60, 0.52, u), -u * mistura(0.72, 1.0, (2.0 * v - 1.0).abs())) * tam).dois_lados().pintar(Mat::Lata, cor)
}

/// Mastro creme de `pe` ao topo, com a bola de latão.
pub fn mastro(pe: Vec3, topo: Vec3, r: f32) -> Malha {
    creme(tubo(&[pe, topo], |t| r * mistura(1.0, 0.74, t), 10, Ponta::Plana)).com(esfera(r * 1.45, 6).mover_v(topo).pintar(Mat::Lata, LATAO))
}

/// Altura da boca da chaminé, para cada unidade de `alta`.
pub const BOCA: f32 = 0.34;
/// Chaminé de boca virada, com uma faixa impressa.
pub fn chamine(lugar: Mat4, larga: f32, alta: f32, corpo: Vec3, faixa: Vec3) -> Chapa<'static> {
    let perfil = [vec2(0.155, 0.0), vec2(0.14, 0.24), vec2(0.175, 0.26), vec2(0.175, BOCA), vec2(0.125, BOCA), vec2(0.115, 0.22), vec2(0.0, 0.22)].map(|p| p * vec2(larga, alta));
    Chapa {
        malha: torno(&perfil, 24, 40.0).pintar(Mat::Lata, corpo),
        lugar,
        imprime: Box::new(move |m| {
            let m = cinta(m, |v| v.p.y / alta, 0.06, 0.17, |v| if v.n.y.abs() < 0.5 { v.cor = faixa });
            goela(m, larga, alta)
        }),
    }
}
/// O escuro de dentro da chaminé.
pub fn goela(m: Malha, larga: f32, alta: f32) -> Malha {
    carimbar(m, f32::MAX, |v| if v.p.x.hypot(v.p.z) < 0.126 * larga { v.p.y - 0.332 * alta } else { 1.0 }, tinta(PRETO * 0.35))
}

/// Cordão de solda por cima de uma emenda: gota encavalada em gota, uma a cada 0,08 u.
pub fn solda(emenda: &[Vec3]) -> Malha {
    let gotas = (comprimento(emenda) / 0.08).round();
    tubo(&reamostrar(emenda, gotas as usize * 4 + 1), |t| 0.019 + 0.014 * (t * gotas).fract(), 5, Ponta::Redonda).pintar(Mat::Lata, cor::hex(0x8D9196))
}
