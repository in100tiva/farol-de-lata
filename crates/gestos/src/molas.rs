//! O que balança sozinho: a corrente do alto da cabeça, a peça solta do rosto e a do tronco (cabelo, barba,
//! cachecol, capa, rabo) ficam para trás do corpo e voltam oscilando.
use crate::corpo::Porte;
use forja::esqueleto::{Osso, PAI, Pose, Repouso, de_quatro};
use glam::{Affine3A, Quat, Vec3, vec3};
use std::f32::consts::TAU;

/// Uma peça presa a um osso, com uma mola que puxa a ponta para o lugar.
struct Fio {
    osso: Osso,
    /// Balanços por segundo.
    hz: f32,
    /// 0 = balança para sempre, 1 = volta sem passar do ponto.
    freio: f32,
    /// Maior atraso, em comprimentos da peça.
    max: f32,
}

/// Da base para a ponta: o atraso de um pedaço da corrente carrega o seguinte, como num chicote.
const FIOS: [Fio; 5] = [
    Fio { osso: Osso::Topo1, hz: 4.6, freio: 0.42, max: 0.22 },
    Fio { osso: Osso::Topo2, hz: 3.2, freio: 0.30, max: 0.55 },
    Fio { osso: Osso::Topo3, hz: 2.4, freio: 0.24, max: 1.0 },
    Fio { osso: Osso::Queixo, hz: 3.4, freio: 0.34, max: 0.6 },
    Fio { osso: Osso::Solto, hz: 2.7, freio: 0.28, max: 1.2 },
];
/// Os três primeiros fios são a corrente do topo.
const TOPO: usize = 3;
/// Deslocamento num passo só, em u, a partir do qual é teleporte e não movimento.
const SALTO: f32 = 0.7;

/// Ponta de cada peça neste corpo, a partir do osso dela.
fn pontas(rep: &Repouso) -> [Vec3; FIOS.len()] {
    let (porte, r) = (Porte::de(rep), |o: Osso| rep[o as usize]);
    let (base, meio) = (r(Osso::Topo2) - r(Osso::Topo1), r(Osso::Topo3) - r(Osso::Topo2));
    // A corrente cai um pouco para trás: assim um pulo também a dobra.
    let cai = |p: Vec3, k: f32| p - Vec3::Z * k * p.length();
    let solto = if de_quatro(rep) { vec3(0.0, -0.14, -0.26) } else { vec3(0.0, -0.22, 0.05 * (r(Osso::Solto).z - r(Osso::Peito).z).signum()) };
    [cai(base, 0.05), cai(meio, 0.28), cai(meio * 0.67, 0.55), vec3(0.0, -0.19, 0.04) * porte.cabeca, solto * porte.ombro]
}

#[derive(Clone, Copy, Debug, Default)]
struct Mola {
    /// Onde a ponta estaria sem atraso, no mundo.
    alvo: Vec3,
    atraso: Vec3,
    vel: Vec3,
}

/// Memória do balanço de um personagem. Guarde uma por personagem e passe sempre a mesma.
#[derive(Clone, Copy, Debug, Default)]
pub struct Molas {
    viva: bool,
    molas: [Mola; FIOS.len()],
}

/// Soma à pose o balanço das peças soltas. `m` é a matriz do personagem no mundo e `dt` o tempo desde a
/// chamada anterior. A pose tem de chegar limpa: guarde a do gesto e passe uma cópia. Quem está seguro
/// pelo alto da cabeça (`Pendurado`) fica com a corrente esticada, e a queixada do bicho não balança.
pub fn seguir(pose: &mut Pose, rep: &Repouso, estado: &mut Molas, dt: f32, m: Affine3A) {
    let dt = dt.clamp(0.0, 0.1);
    let (pontas, bicho) = (pontas(rep), de_quatro(rep));
    let preso = pose.mundo(rep)[Osso::Topo3 as usize].translation.length_squared() < 1e-6;
    let atras = (rep[Osso::Solto as usize].z - rep[Osso::Peito as usize].z).signum();
    for (k, (fio, mola)) in FIOS.iter().zip(&mut estado.molas).enumerate() {
        let o = fio.osso as usize;
        let w = pose.mundo(rep);
        let aqui = m * w[o];
        let alvo = aqui.transform_point3(pontas[k]);
        let pano = alvo - Vec3::from(aqui.translation);
        let andou = alvo - mola.alvo;
        mola.alvo = alvo;
        if !estado.viva || (preso && k < TOPO) || (bicho && fio.osso == Osso::Queixo) {
            (mola.atraso, mola.vel) = (Vec3::ZERO, Vec3::ZERO);
            continue;
        }
        if andou.length_squared() < SALTO * SALTO {
            mola.atraso -= andou;
        }
        oscilar(mola, fio, dt);
        let lim = fio.max * pano.length();
        if mola.atraso.length_squared() > lim * lim {
            let fora = mola.atraso.normalize();
            mola.atraso = fora * lim;
            mola.vel -= fora * mola.vel.dot(fora).max(0.0);
        }
        let pai = (m * w[PAI[o] as usize]).to_scale_rotation_translation().1;
        // Barba, cachecol e capa esbarram no corpo: para dentro dele quase não vão. O rabo não esbarra.
        let mut puxa = pai.inverse() * mola.atraso;
        if k >= TOPO && !bicho {
            let fora = if fio.osso == Osso::Solto { atras } else { 1.0 };
            puxa.z = fora * (fora * puxa.z).max(0.2 * fora * puxa.z);
        }
        let pano = pai.inverse() * pano;
        let eixo = pano.normalize_or(Vec3::Y);
        let torto = (pano + puxa.reject_from_normalized(eixo)).normalize_or(eixo);
        pose.g[o] = (Quat::from_rotation_arc(eixo, torto) * pose.g[o]).normalize();
    }
    estado.viva = true;
}

/// Solução exata da mola amortecida: não explode com nenhum `dt`.
fn oscilar(m: &mut Mola, fio: &Fio, dt: f32) {
    let w0 = TAU * fio.hz;
    let (z, wd) = (fio.freio * w0, w0 * (1.0 - fio.freio * fio.freio).sqrt());
    let (s, c) = (wd * dt).sin_cos();
    let e = (-z * dt).exp();
    let (d, v) = (m.atraso, m.vel);
    m.atraso = (d * c + (v + d * z) / wd * s) * e;
    m.vel = (v * c - (v * z + d * w0 * w0) / wd * s) * e;
}
