//! A onda grande: vaga de palco, de laca preta penteada, com a espuma pintada na crista. O jogo põe várias em arco e as faz andar.
use crate::lata::ESPUMA;
use forja::prelude::*;

/// Vista de lado, do pé das costas ao pé da frente: quanto avança e que altura tem, em u.
const PERFIL: [(f32, f32); 10] = [(-2.3, -0.30), (-1.5, 0.15), (-0.75, 0.80), (-0.15, 1.45), (0.35, 1.72), (0.80, 1.58), (0.95, 1.22), (0.60, 0.95), (0.42, 0.45), (0.70, -0.30)];
/// Largura de uma vaga e quantos dedos de espuma ela tem: inteiros, para o desenho emendar na vaga do lado.
const LARGA: f32 = 3.4;
const DEDOS: f32 = 3.0;
const SULCOS: f32 = 10.0;

/// Uma vaga, que anda para +Z.
pub fn vaga() -> Modelo {
    let fio = curva(&PERFIL.map(|(z, y)| vec3(0.0, y, z)), 8);
    let perfil = |v: f32| {
        let k = v.clamp(0.0, 1.0) * (fio.len() - 1) as f32;
        let i = (k as usize).min(fio.len() - 2);
        fio[i].lerp(fio[i + 1], k - i as f32)
    };
    // Onde a crista avança mais, a espuma desce mais.
    let dedo = |u: f32| (u * PI * DEDOS).sin().powi(2);
    let forma = |u: f32, v: f32| {
        let (q, avanca) = (perfil(v), dedo(u) - 0.5);
        let crista = degrau(0.30, 0.52, v) * (1.0 - degrau(0.78, 0.98, v));
        // O pente: sulcos nas costas, que a luz risca.
        let sulco = 0.030 * (u * TAU * SULCOS).sin() * degrau(0.04, 0.14, v) * (1.0 - degrau(0.32, 0.44, v));
        vec3((0.5 - u) * LARGA, q.y * (1.0 + 0.10 * avanca * crista) + sulco, q.z + 0.34 * avanca * crista)
    };
    let (desce, volta) = (|u: f32| 0.45 - 0.11 * dedo(u), |u: f32| 0.64 + 0.05 * dedo(u));
    let laca = |m: Malha| m.pintar(Mat::Laca, cor::PEDRA_ESCURA);
    let costas = laca(superficie(80, 12, |u, v| forma(u, v * desce(u))));
    let frente = laca(superficie(48, 10, |u, v| forma(u, mistura(volta(u), 1.0, v))));
    // Espuma de mar escuro tem luz própria, fria: é ela que avisa. Forte na crista, some em riscas pelas costas; toda igual,
    // de longe seria uma serra branca.
    let espuma = superficie(80, 10, |u, v| forma(u, mistura(desce(u), volta(u), v))).pintar(Mat::Liso, ESPUMA).cada(|v| {
        let risca = 0.62 + 0.38 * (v.p.x * 11.0 + 2.5 * ruido3(v.p * 1.6, 7)).sin();
        v.brilho = 0.03 + 0.34 * degrau(-0.10, 1.05, v.p.z) * risca;
    });
    Modelo::novo("vaga", juntar([costas, espuma, frente])).ocupa(0.0, 0.0, 1.2).acabar(0.7, 0.6)
}
