//! O que segura as letras: uma baliza de latão de duas pernas fincadas no fundo do mar, com um trilho atrás de cada linha,
//! uma treliça rente à água, a escada de quem troca as lampadinhas e a chave que dá corda no letreiro.
use crate::lata::{LATAO, NUA, TRILHO};
use forja::prelude::*;

/// Raio da perna, e quanto ela desce abaixo da água.
pub const PERNA: f32 = 0.08;
const FUNDO: f32 = -0.6;

/// Cano reto. Um palmo depois de cada ponta há mais um anel, para a sombra do encontro não escurecer o cano inteiro.
fn cano(a: Vec3, b: Vec3, r: f32) -> Malha {
    let t = (0.22 / a.distance(b)).min(0.3);
    tubo(&[a, a.lerp(b, t), b.lerp(a, t), b], |_| r, 8, Ponta::Aberta)
}

/// `meia` é a distância do meio até cada perna; `trilhos`, a altura de cada trilho; `alto`, onde as pernas acabam.
pub fn armacao(meia: f32, trilhos: &[f32], alto: f32) -> Malha {
    let de_lado_a_lado = |y: f32, r: f32| cano(vec3(-meia, y, 0.0), vec3(meia, y, 0.0), r);
    let (mut canos, mut luvas) = (juntar(trilhos.iter().map(|y| de_lado_a_lado(*y, TRILHO))), Malha::nova());
    // Treliça: duas barras e um ziguezague entre elas.
    let (baixo, cima) = (0.20, 0.50);
    canos.somar(de_lado_a_lado(baixo, 0.034)).somar(de_lado_a_lado(cima, 0.034));
    let n = (meia * 2.0 / 0.62).round() as usize * 2;
    let zigue = |k: usize| vec3(mistura(-meia, meia, k as f32 / n as f32), if k.is_multiple_of(2) { cima } else { baixo }, 0.0);
    for k in 0..n {
        canos.somar(cano(zigue(k), zigue(k + 1), 0.018));
        luvas.somar(esfera(0.045, 2).escalar(1.0, 1.0, 1.1).mover_v(zigue(k)));
    }
    for x in [-meia, meia] {
        canos.somar(tubo(&(0..=9).map(|k| vec3(x, mistura(FUNDO, alto, k as f32 / 9.0), 0.0)).collect::<Vec<_>>(), |_| PERNA, 12, Ponta::Plana));
        // Escora para trás, que é o que impede o letreiro de tombar.
        let (pe, topo) = (vec3(x, FUNDO, -1.5), vec3(x, alto * 0.66, 0.0));
        let meio = pe.lerp(topo, 0.47);
        canos.somar(cano(pe, topo, 0.045)).somar(cano(vec3(x, meio.y, 0.0), meio, 0.03));
        // Luva rebitada em cada encontro.
        for y in trilhos.iter().copied().chain([(baixo + cima) * 0.5]) {
            let h = if y < cima { 0.44 } else { 0.22 };
            luvas.somar(cilindro(PERNA + 0.03, h, 0.018, 12).mover(x, y - h * 0.5, 0.0));
            for (g, dy) in [(-28.0, 1.0), (28.0, 1.0), (-28.0, -1.0), (28.0, -1.0)] {
                let rebite = torno(&[vec2(0.024, 0.0), vec2(0.017, 0.013), vec2(0.0, 0.018)], 6, 80.0);
                luvas.somar(rebite.girar_x(90.0).mover(0.0, y + dy * (h * 0.5 - 0.05), PERNA + 0.028).girar_y(g).mover(x, 0.0, 0.0));
            }
        }
    }

    // Escada na perna da esquerda.
    let x = -meia - 0.30;
    let longarina = [vec3(x, FUNDO, 0.0), vec3(x, alto - 0.55, 0.0), vec3(x + 0.05, alto - 0.38, 0.0), vec3(-meia, alto - 0.30, 0.0)];
    canos.somar(tubo(&curva(&longarina, 14), |_| 0.03, 8, Ponta::Aberta));
    for k in 0..((alto - 0.8) / 0.27) as usize {
        let y = 0.16 + 0.27 * k as f32;
        canos.somar(cano(vec3(x, y, 0.0), vec3(-meia, y, 0.0), 0.022));
    }

    // Latão velho: cano manchado e escuro onde a onda lambe; a luva, polida de tanto apertar.
    let velho = |v: &mut Vert| v.cor *= (0.92 + 0.25 * fbm3(v.p * 1.1, 2, 7)) * mistura(0.4, 1.0, degrau(0.0, 1.2, v.p.y));
    canos.pintar(Mat::Lata, LATAO).cada(velho).com(luvas.pintar(Mat::Lata, LATAO * 1.15)).com(remates(meia, alto))
}

/// Os topos de toda baliza: de um lado a lata, do outro o cone, para o barco saber de que lado passar.
fn remates(meia: f32, alto: f32) -> Malha {
    let vermelho = |m: Malha| m.pintar(Mat::Lata, cor::PANO_VERMELHO);
    let fio = |r: f32, y: f32| rosca(r, 0.016, 16, 5).mover(0.0, y, 0.0).pintar(Mat::Lata, NUA);
    let pino = cilindro(0.045, 0.14, 0.0, 8).mover(0.0, -0.10, 0.0).pintar(Mat::Lata, LATAO);
    let rotulo = torno(&[vec2(0.186, 0.11), vec2(0.186, 0.25)], 16, 40.0).pintar(Mat::Lata, cor::CREME);
    let lata = juntar([vermelho(cilindro(0.18, 0.36, 0.03, 16)), rotulo, fio(0.18, 0.015), fio(0.18, 0.345), pino.clone()]);
    let cone = juntar([vermelho(cone(0.22, 0.42, 16)), fio(0.22, 0.015), pino]);
    lata.mover(-meia, alto + 0.07, 0.0).com(cone.mover(meia, alto + 0.07, 0.0))
}

/// A chave de corda, com o cano saindo da origem para +X e as orelhas em pé.
pub fn chave() -> Malha {
    let (abre, r, sai) = (0.38, 0.31, 0.46);
    let arco = (0..=20).map(|j| vec2(abre, 0.0) + Vec2::from_angle((-142.0 + 14.2 * j as f32).to_radians()) * r);
    let fora: Vec<Vec2> = [vec2(0.0, -r * 0.42)].into_iter().chain(arco).chain([vec2(0.0, r * 0.42)]).collect();
    let furo: Vec<Vec2> = contorno(16, |_| r * 0.46).iter().map(|p| *p + vec2(abre * 1.06, 0.0)).collect();
    let orelha = chapa(&fora, &[furo], r * 0.36, r * 0.12).girar_x(-24.0).mover(0.0, sai, 0.0);
    let eixo = tubo(&[Vec3::NEG_Y * 0.05, Vec3::Y * (sai + r * 0.5)], |_| r * 0.27, 12, Ponta::Plana);
    orelha.repetir_em_volta(2).com(eixo).girar_z(-90.0).pintar(Mat::Lata, LATAO * 1.15)
}
