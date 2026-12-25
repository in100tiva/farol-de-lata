//! O rochedo: blocos de laca em volta da torre, a escada e o cais de lata, e o varal em espiral onde as lanternas salvas
//! se penduram.
use crate::farol::{PORTA, parede};
use crate::lata::*;
use crate::pedras::{bloco, caco, pedra};
use forja::prelude::*;

/// Altura do patamar em volta da torre, no pé da porta; e a do cais.
const PATAMAR: f32 = 0.92;
const CAIS: f32 = 0.30;

const LANTERNAS: [&str; 30] = [
    "lanterna1", "lanterna2", "lanterna3", "lanterna4", "lanterna5", "lanterna6", "lanterna7", "lanterna8", "lanterna9", "lanterna10", "lanterna11", "lanterna12", "lanterna13", "lanterna14", "lanterna15",
    "lanterna16", "lanterna17", "lanterna18", "lanterna19", "lanterna20", "lanterna21", "lanterna22", "lanterna23", "lanterna24", "lanterna25", "lanterna26", "lanterna27", "lanterna28", "lanterna29", "lanterna30",
];
/// Onde fica a lanterna `k` (0 a 29). A espiral começa à direita da chave de corda, deixa a porta livre e passa por cima das
/// duas na volta seguinte. O fio tem um apoio a cada três lanternas, a partir de 0,5, e faz barriga entre eles.
fn varal(k: f32) -> Vec3 {
    let sobe = 0.184 * k;
    rumo(PORTA - 44.0 + 29.0 * k) * (2.28 - 0.180 * sobe) + Vec3::Y * (1.42 + sobe - 0.06 * (1.0 - (TAU * (k - 0.5) / 3.0).cos()))
}

fn pedras() -> Malha {
    let d = &mut Dado::novo(9);
    // Três lajes em volta da torre, cada uma numa altura: a da porta, a da esquerda, mais baixa, e a de trás.
    let da_porta = bloco(0.0, 0.0, &[(PORTA, 2.14, 13.0), (84.0, 2.30, 21.0), (1.0, 2.32, 25.0), (128.0, 1.70, 6.0), (318.0, 1.25, 0.0), (221.0, 0.4, 0.0)], &[(0.0, 0.0, PATAMAR)]);
    let da_esquerda = bloco(0.0, 0.0, &[(296.0, 2.38, 9.0), (258.0, 2.30, 22.0), (218.0, 2.20, 7.0), (334.0, 2.36, 20.0), (12.0, 1.10, 0.0), (180.0, 1.60, 5.0), (80.0, 0.3, 0.0)], &[(275.0, 5.0, 0.70)]);
    let de_tras = bloco(0.0, 0.0, &[(152.0, 2.24, 19.0), (190.0, 2.36, 9.0), (228.0, 2.10, 25.0), (110.0, 2.05, 12.0), (265.0, 1.75, 4.0), (5.0, -0.2, 0.0)], &[(205.0, 7.0, 1.16)]);
    let p = rumo(-28.0) * 1.95;
    let da_chave = bloco(p.x, p.z, &[(332.0, 0.72, 16.0), (285.0, 0.68, 24.0), (235.0, 0.60, 6.0), (155.0, 0.60, 0.0), (60.0, 0.66, 12.0), (15.0, 0.70, 22.0)], &[(332.0, 6.0, 0.74)]);
    let p = rumo(263.0) * 2.05;
    let alta = bloco(p.x, p.z, &[(263.0, 0.60, 12.0), (320.0, 0.55, 18.0), (83.0, 0.48, 3.0), (142.0, 0.58, 12.0), (205.0, 0.60, 20.0), (25.0, 0.60, 5.0)], &[(240.0, 50.0, 1.70), (75.0, 26.0, 2.05)]);
    let mut solto = |g: f32, r: f32, tam: f32, y: f32| caco(rumo(g).x * r, rumo(g).z * r, tam, y, g, d);
    let resto = [solto(112.0, 2.05, 0.60, 1.46), solto(76.0, 2.30, 0.40, 0.58), solto(10.0, 2.34, 0.36, 0.42), solto(178.0, 2.24, 0.48, 0.72), solto(304.0, 2.36, 0.36, 0.44), solto(222.0, 2.22, 0.48, 1.36)];
    pedra(&[da_porta, da_esquerda, de_tras, da_chave, alta].into_iter().chain(resto).collect::<Vec<_>>(), 0.048, 8)
}

/// Escada e cais, feitos olhando para +Z e depois virados para o rumo da porta: a chapa e a tinta impressa nela.
fn chegada() -> [Malha; 2] {
    let (alto, baixo) = (vec2(1.94, PATAMAR + 0.02), vec2(2.56, CAIS + 0.03));
    let na_rampa = |t: f32| alto.lerp(baixo, t);
    let degrau = |k: usize| lata(caixa(0.44, 0.030, 0.125, 0.008), NUA).mover(0.0, na_rampa((k as f32 + 0.5) / 6.0).y, na_rampa((k as f32 + 0.5) / 6.0).x);
    let banzo = |x: f32| {
        let p = [vec2(-baixo.x - 0.03, baixo.y - 0.10), vec2(-alto.x + 0.04, alto.y - 0.10), vec2(-alto.x + 0.04, alto.y + 0.05), vec2(-baixo.x - 0.03, baixo.y + 0.05)];
        lata(chapa(&p, &[], 0.035, 0.010).girar_y(90.0).mover(x, 0.0, 0.0), cor::PANO_VERMELHO)
    };
    let corrimao = |x: f32| {
        let mao = |t: f32, h: f32| vec3(x, na_rampa(t).y + h, na_rampa(t).x);
        let cano = curva(&[mao(-0.10, 0.02), mao(-0.08, 0.20), mao(0.10, 0.27), mao(0.85, 0.27), mao(1.02, 0.22), mao(1.05, 0.02)], 14);
        latao(tubo(&cano, |_| 0.020, 6, Ponta::Redonda).com(capsula(mao(0.45, 0.0), mao(0.45, 0.27), 0.014, 5)))
    };
    let escada = juntar((0..6).map(degrau).chain([-0.235, 0.235].map(banzo)).chain([-0.235, 0.235].map(corrimao)));

    let planta = arredondar(&[vec2(-0.48, -0.34), vec2(0.48, -0.34), vec2(0.48, 0.34), vec2(-0.48, 0.34)], 0.10, 3, true);
    let meio = vec3(0.0, CAIS, 2.76);
    let beira: Vec<Vec3> = planta.iter().chain(&planta[..2]).map(|p| vec3(p.x, 0.0, -p.y) + meio).collect();
    let tampo = lata(chapa(&planta, &[], 0.05, 0.010).girar_x(-90.0).mover_v(meio), cor::PANO_AZUL);
    // A borda dobrada, com o fio nu na quina de cima.
    let rolo = lata(tubo(&beira, |_| 0.045, 8, Ponta::Aberta), cor::CREME).cada(|v| if v.n.y > 0.75 { v.cor = NUA });
    let estaca = |x: f32, z: f32, y: f32| {
        let p = [trecho(0.055, -0.90, cor::PANO_VERMELHO), trecho(0.055, 0.10, cor::CREME), trecho(0.055, 0.19, cor::PANO_VERMELHO), trecho(0.055, y, LATAO), trecho(0.085, y + 0.01, LATAO), trecho(0.085, y + 0.045, LATAO), trecho(0.05, y + 0.08, LATAO), trecho(0.0, y + 0.085, LATAO)];
        torneada(&p, 10).mover(x, 0.0, z)
    };
    let cais = juntar([tampo, rolo, estaca(-0.40, 3.03, 0.46), estaca(0.40, 3.03, 0.46), estaca(-0.40, 2.50, 0.20), estaca(0.40, 2.50, 0.20)]);
    let tinta = plana(&ancora()).girar_x(-90.0).mover(0.0, CAIS + 0.025, 2.74);
    [escada.com(cais), tinta].map(|m| m.girar_y(PORTA))
}
/// Âncora de 0,46 u, com um filete em volta.
fn ancora() -> Vec<Tinta> {
    let braco = |r: f32, de: f32, ate: f32| (0..=10).map(move |k| Vec2::from_angle(mistura(de, ate, k as f32 / 10.0).to_radians()) * r);
    let unha: Vec<Vec2> = braco(0.175, 200.0, 340.0).chain([vec2(0.215, -0.035), vec2(0.10, -0.065)]).chain(braco(0.115, 335.0, 205.0)).chain([vec2(-0.10, -0.065), vec2(-0.215, -0.035)]).collect();
    vec![
        (arredondar(&quadro(0.86, 0.58), 0.08, 3, true), cor::CREME),
        (arredondar(&quadro(0.80, 0.52), 0.06, 3, true), cor::PANO_AZUL),
        (em(0.0, 0.18, &bola(0.062, 0.062)), cor::CREME),
        (em(0.0, 0.18, &bola(0.028, 0.028)), cor::PANO_AZUL),
        (em(0.0, -0.03, &quadro(0.052, 0.34)), cor::CREME),
        (em(0.0, 0.085, &quadro(0.22, 0.045)), cor::CREME),
        (em(0.0, -0.02, &unha), cor::CREME),
    ]
}

/// O varal vazio: o arame em espiral, um gancho por lanterna e quem o segura, dois postes embaixo e braços presos na torre.
fn arame() -> Malha {
    const ACIMA: f32 = 0.10;
    let fio = |k: f32| varal(k) + Vec3::Y * ACIMA;
    let (de, ate) = (-0.22, 29.5);
    let mut m = tubo(&(0..=148).map(|j| fio(mistura(de, ate, j as f32 / 148.0))).collect::<Vec<_>>(), |_| 0.022, 5, Ponta::Aberta);
    for k in [de, ate] {
        m.somar(esfera(0.045, 3).mover_v(fio(k)));
    }
    for k in 0..30 {
        let p = varal(k as f32);
        let lado = p.normalize_or_zero().cross(Vec3::Y).normalize() * 0.030;
        m.somar(tubo(&[p + Vec3::Y * (ACIMA + 0.02), p + lado + Vec3::Y * 0.06, p + lado * 0.8 + Vec3::Y * 0.01, p - lado * 0.2 - Vec3::Y * 0.012, p - lado * 0.9 + Vec3::Y * 0.012], |_| 0.011, 4, Ponta::Aberta));
    }
    for j in 0..10 {
        let k = 0.5 + 3.0 * j as f32;
        let (p, g) = (fio(k), PORTA - 44.0 + 29.0 * k);
        if j < 2 {
            // Cajado: sobe do patamar e se inclina por cima do fio.
            let pe = rumo(g) * 1.80 + Vec3::Y * PATAMAR;
            m.somar(tubo(&curva(&[pe, pe.lerp(p, 0.3) + Vec3::Y * 0.22, p + rumo(g) * -0.10 + Vec3::Y * 0.10, p], 9), |t| mistura(0.040, 0.026, t), 7, Ponta::Redonda));
            m.somar(cilindro(0.10, 0.045, 0.012, 10).mover_v(pe - Vec3::Y * 0.01));
        } else {
            let raiz = parede(g, p.y - 0.34);
            m.somar(tubo(&curva(&[raiz - rumo(g) * 0.04, raiz + rumo(g) * 0.10, raiz.lerp(p, 0.75) + Vec3::Y * 0.02, p], 8), |t| mistura(0.030, 0.022, t), 6, Ponta::Redonda));
            m.somar(esfera(0.085, 3).escalar(1.0, 1.0, 0.45).girar_y(g).mover_v(raiz));
        }
        m.somar(esfera(0.042, 3).mover_v(p));
    }
    latao(m)
}

pub fn rochedo() -> Modelo {
    let [ferragem, tinta] = chegada();
    let m = Modelo::novo("rochedo", estampar(juntar([pedras(), ferragem, arame()]), tinta, 0.7, 0.8)).ocupa(0.0, 0.0, 2.8);
    LANTERNAS.iter().enumerate().fold(m, |m, (k, n)| m.ponto(n, varal(k as f32), 0.0))
}
