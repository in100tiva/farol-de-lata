//! O corpo: tórax e abdome gordos cobertos de pluma, gola clara, olho redondo, antenas de pente e patas finas.
use crate::pluma::{Fio, Raiz, fileira, pena};
use forja::prelude::*;

const PELO_ESCURO: Vec3 = cor::hex(0x3F3B39);
const PELO: Vec3 = cor::hex(0x8D8984);
const PELO_CLARO: Vec3 = cor::hex(0xCFCABF);
/// Meio da cabeça e o de um olho, o da esquerda.
const CABECA: Vec3 = vec3(0.0, 0.53, 1.13);
const OLHO: Vec3 = vec3(0.152, 0.560, 1.265);

/// Lugar na pele: `t` vai do pescoço (0) à ponta do rabo (1); `a` é a volta, em radianos, com 0 no alto e o lado +X no
/// quarto de volta.
fn pele(t: f32, a: f32) -> Vec3 {
    // z, altura do meio e raio.
    const PERFIL: [Vec3; 10] = [vec3(1.10, 0.53, 0.20), vec3(0.95, 0.52, 0.39), vec3(0.62, 0.51, 0.46), vec3(0.25, 0.50, 0.45), vec3(-0.08, 0.46, 0.37), vec3(-0.36, 0.44, 0.35), vec3(-0.76, 0.40, 0.32), vec3(-1.12, 0.36, 0.23), vec3(-1.36, 0.34, 0.12), vec3(-1.44, 0.34, 0.03)];
    let k = t.clamp(0.0, 1.0) * 9.0;
    let i = (k as usize).min(8);
    let g = |i: usize| PERFIL[i.min(9)];
    let (a0, b, c, d, s) = (g(i.saturating_sub(1)), g(i), g(i + 1), g(i + 2), k - i as f32);
    let q = 0.5 * (2.0 * b + (c - a0) * s + (2.0 * a0 - 5.0 * b + 4.0 * c - d) * s * s + (3.0 * b - a0 - 3.0 * c + d) * s * s * s);
    vec3(q.z * 1.15 * a.sin(), q.y + q.z * a.cos(), q.x)
}
/// Raiz de pelo na pele, penteado para trás; `abre` 0 deita e 1 põe em pé.
fn na_pele(t: f32, a: f32, abre: f32) -> Raiz {
    let tras = (pele((t + 0.02).min(1.0), a) - pele((t - 0.02).max(0.0), a)).normalize();
    let fora = vec3(a.sin(), a.cos(), 0.0);
    let fora = (fora - tras * fora.dot(tras)).normalize();
    Raiz { p: pele(t, a) - fora * 0.015, dir: tras.lerp(fora, abre), fora }
}

pub fn corpo() -> Malha {
    let tronco = superficie(16, 18, |u, v| pele(v, u * TAU)).pintar(Mat::Pluma, PELO * 0.5).cada(|v| v.uv = vec2(v.p.z, v.p.x.atan2(v.p.y - 0.45) * 0.4));
    juntar([tronco, pelagem(), cabeca(), patas()])
}

/// Fileiras do rabo para o pescoço: cada uma cobre a raiz da de trás.
fn pelagem() -> Malha {
    let mut d = Dado::novo(11);
    let mut m = Malha::nova();
    // Tufo do rabo: três pincéis, um dentro do outro.
    for (t, comp) in [(0.97, 0.24), (0.93, 0.30), (0.89, 0.34)] {
        let larg = TAU * pele(t, 0.0).distance(pele(t, PI)) * 0.5;
        m.somar(fileira(Fio { n: 9, comp, larg, ergue: 0.0 }, &mut d, |s| {
            let fora = vec3((s * TAU).sin(), (s * TAU).cos(), 0.0);
            Raiz { p: pele(t, s * TAU), dir: fora * 0.20 - Vec3::Z, fora }
        }, |_| PELO_CLARO * 0.85));
    }
    let mut volta = |t: f32, comp: f32, grossa: f32, abre: f32, tom: &dyn Fn(f32) -> Vec3| {
        let larg = TAU * pele(t, 0.0).distance(pele(t, PI)) * 0.5;
        let f = Fio { n: (larg / grossa) as usize, comp, larg, ergue: 0.05 };
        // Cada volta começa num lugar e ondula: em anel certinho, a pluma vira telha.
        let gira = d.f();
        m.somar(fileira(f, &mut d, |s| na_pele(t + 0.010 * ((s * 3.0 + gira * 5.0) * TAU).sin(), (s + gira) * TAU, abre), |s| {
            let a = ((s + gira).rem_euclid(1.0) - 0.5) * TAU;
            tom(PI - a.abs())
        }));
    };
    // Abdome de anéis.
    for k in (0..11).rev() {
        let f = k as f32 / 10.0;
        volta(mistura(0.48, 0.90, f), mistura(0.23, 0.18, f), mistura(0.095, 0.065, f), 0.06, &|_| if k % 5 < 2 { PELO_ESCURO * 1.6 } else { PELO * 1.1 });
    }
    // Tórax: manto claro, com uma risca escura de cada lado do lombo.
    for k in (0..8).rev() {
        volta(0.18 + 0.040 * k as f32, 0.21, 0.09, 0.12, &|a| if (0.30..0.66).contains(&a) { PELO_ESCURO * 1.2 } else { PELO_CLARO * 0.80 });
    }
    // Gola: a parte mais clara e mais fofa.
    for k in (0..5).rev() {
        let f = k as f32 / 4.0;
        volta(mistura(0.020, 0.155, f), mistura(0.16, 0.20, f), 0.075, mistura(0.36, 0.22, f), &|_| PELO_CLARO * mistura(1.0, 0.85, f));
    }
    m
}

fn cabeca() -> Malha {
    let mut d = Dado::novo(5);
    let mut m = esfera(0.21, 6).mover_v(CABECA).pintar(Mat::Pluma, PELO).triplanar();
    // O pelo corre da ponta do focinho para trás: `f` é o ângulo a partir da frente.
    let mut volta = |f: f32, comp: f32, abre: f32, c: Vec3| {
        let larg = TAU * 0.21 * f.sin();
        m.somar(fileira(Fio { n: (larg / 0.06).max(6.0) as usize, comp, larg, ergue: 0.01 }, &mut d, |s| {
            let lado = vec3((s * TAU).sin(), (s * TAU).cos(), 0.0);
            let fora = lado * f.sin() + Vec3::Z * f.cos();
            Raiz { p: CABECA + fora * 0.205, dir: (lado * f.cos() - Vec3::Z * f.sin()).lerp(fora, abre), fora }
        }, |_| c));
    };
    for k in (0..6).rev() {
        // Na nuca ele é mais comprido: chega à gola e fecha o pescoço.
        volta(0.20 + 0.29 * k as f32, mistura(0.11, 0.19, k as f32 / 5.0), 0.16, if k % 5 == 0 { PELO_CLARO * 0.9 } else { PELO * 1.2 });
    }
    // Coroa clara por trás do olho: ele fica no meio da pluma, inteiro e redondo.
    let eixo = vec3(0.55, 0.10, 0.82).normalize();
    let (x, y) = eixo.any_orthonormal_pair();
    let coroa = fileira(Fio { n: 13, comp: 0.075, larg: 0.75, ergue: 0.0 }, &mut d, |s| {
        let fora = x * (s * TAU).cos() + y * (s * TAU).sin();
        // Do lado do focinho ela deita para trás, senão espeta o outro olho.
        Raiz { p: OLHO + fora * 0.098, dir: fora + eixo * (0.10 + 1.2 * fora.x.min(0.0)), fora: eixo }
    }, |_| PELO_CLARO);
    // O pelo que passaria na frente do olho entra nele: a beira fica redonda.
    let m = m.com(coroa.clone()).com(coroa.espelhada_x()).cada(|v| {
        let meio = OLHO * vec3(v.p.x.signum(), 1.0, 1.0);
        if v.p.distance(meio) < 0.132 {
            v.p = meio + (v.p - meio).normalize() * 0.095;
        }
    });
    let olho = esfera(0.115, 8).mover_v(OLHO).pintar(Mat::Louca, cor::hex(0x171412));
    m.com(olho.clone()).com(olho.espelhada_x())
}

fn patas() -> Malha {
    let pernas = [
        [vec3(0.24, 0.24, 0.80), vec3(0.58, 0.44, 1.08), vec3(0.66, 0.08, 1.28), vec3(0.72, 0.02, 1.40)],
        [vec3(0.36, 0.24, 0.45), vec3(0.86, 0.42, 0.55), vec3(1.08, 0.07, 0.72), vec3(1.18, 0.02, 0.82)],
        [vec3(0.30, 0.24, 0.05), vec3(0.76, 0.40, -0.25), vec3(0.94, 0.07, -0.60), vec3(1.00, 0.02, -0.74)],
    ];
    let mut d = Dado::novo(9);
    let mut lado = Malha::nova();
    for p in pernas {
        let c = curva(&p, 14);
        lado.somar(tubo(&c, |t| mistura(0.050, 0.018, degrau(0.0, 0.6, t)), 6, Ponta::Redonda).pintar(Mat::Pluma, PELO_ESCURO));
        // Calça de pluma até o joelho.
        for i in [3, 2, 1] {
            let eixo = (c[i + 1] - c[i]).normalize();
            let (x, y) = eixo.any_orthonormal_pair();
            lado.somar(fileira(Fio { n: 7, comp: 0.17, larg: 0.42, ergue: 0.02 }, &mut d, |s| {
                let fora = x * (s * TAU).cos() + y * (s * TAU).sin();
                Raiz { p: c[i] + fora * mistura(0.075, 0.050, i as f32 / 3.0), dir: eixo, fora }
            }, |_| PELO));
        }
    }
    lado.clone().com(lado.espelhada_x())
}

/// Em volta da testa, que é o pivô. Cada uma é uma haste com dentes dos dois lados, como pente.
pub fn antenas() -> Malha {
    let c = curva(&[vec3(0.08, -0.02, 0.0), vec3(0.26, 0.16, 0.16), vec3(0.52, 0.26, 0.24), vec3(0.84, 0.26, 0.20)], 23);
    let mut uma = tubo(&c, |t| mistura(0.026, 0.010, t), 5, Ponta::Redonda).pintar(Mat::Pluma, PELO_ESCURO);
    for k in 2..22 {
        let t = k as f32 / 22.0;
        let eixo = (c[k + 1] - c[k - 1]).normalize();
        let lado = eixo.cross(Vec3::Y).normalize();
        // Os dois lados sobem em V: deitados, de frente a antena seria um arame.
        for s in [1.0, -1.0] {
            uma.somar(pena(c[k], lado * s + eixo * 0.55 + Vec3::Y * 0.40, Vec3::Y, 0.19 * (PI * t.powf(0.75)).sin().max(0.12), 0.040).cor(PELO_ESCURO * 2.0));
        }
    }
    uma.clone().com(uma.espelhada_x())
}
