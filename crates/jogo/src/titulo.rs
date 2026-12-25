//! A tela de título: o farol varre o mar vazio atrás do letreiro, com a câmera balançando devagar.
use crate::acervo::Acervo;
use crate::camera::{Olhar, Orbita};
use crate::cenario::por;
use glam::{Affine3A, Mat3, Quat, Vec3, vec2, vec3};
use motor::{Cena, Lampada};
use simula::Mundo;

pub const OLHAR: Olhar = Olhar { alvo: vec2(-11.0, 3.0), dist: 52.0, giro: 20.0, inclina: 17.0 };

/// A simulação não anda aqui: a câmera respira e a luz dá uma volta a cada 15 segundos.
pub fn balancar(orb: &mut Orbita, m: &mut Mundo, t: f32) {
    orb.quer.giro = OLHAR.giro + 3.0 * (t * 0.10).sin();
    m.giro = (t * 24.0) % 360.0;
}

/// Crava o letreiro na água, onde a câmera o vê no alto e um pouco para a esquerda.
pub fn letreiro(cena: &mut Cena, a: &Acervo, aspecto: f32) {
    let Some(p) = a.acha("letreiro") else { return };
    let c = cena.camera;
    let f = (c.alvo - c.olho).normalize();
    let r = f.cross(Vec3::Y).normalize();
    let u = r.cross(f);
    let meia = (c.fov.to_radians() * 0.5).tan();
    // Os pés dos postes aparecem abaixo do meio da tela; a distância é a que os faz tocar a água.
    let raio = f - u * meia * 0.30 - r * meia * aspecto * 0.24;
    let longe = c.olho.y / -raio.y;
    let pe = c.olho + raio * longe;

    // Ocupa pouco mais da metade da largura, em qualquer formato de tela.
    let (min, max) = p.limites;
    let s = longe * meia * 2.0 * (0.56 * aspecto / (max.x - min.x)).min(0.52 / (max.y * u.y));
    let m = Affine3A::from_scale_rotation_translation(Vec3::splat(s), Quat::from_mat3(&Mat3::from_cols(r, Vec3::Y, r.cross(Vec3::Y))), pe) * Affine3A::from_translation(vec3((min.x + max.x) * -0.5, 0.0, 0.0));
    let t = cena.t;
    por(cena, p, m, 1.0, |k, _| (t * 1.3 + k as f32 * 0.55).sin() * 0.055 + (t * 2.9 + k as f32 * 1.7).sin() * 0.020);
    // Luz de quem lê: sem ela a frente das letras ficaria no escuro.
    let onde = pe + Vec3::Y * max.y * s * 0.55;
    for lado in [-0.28, 0.28] {
        let larg = (max.x - min.x) * s;
        cena.lampadas.push(Lampada { p: onde - f * larg * 0.30 + u * larg * 0.06 + r * larg * lado, cor: vec3(1.0, 0.72, 0.46) * larg * larg * 0.16, raio: larg * 0.9 });
    }
}
