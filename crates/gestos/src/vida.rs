//! Vida: à toa, de prosa, de birra, pendurado, ao volante, com medo e em festa.
use crate::Gesto;
use crate::corpo::{Jeito, Mao, SOLTA, base, em, filme, pe};
use crate::ritmo::Ritmo::{Arranca, Estala, Freia, Macio, Reto};
use crate::ritmo::{Instante, lombada, onda, sobe, treme};
use forja::esqueleto::Osso::{Barriga, Cabeca, CanelaD, CanelaE, Item, Peito, Quadril, Raiz};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

/// À toa: joga o peso de uma perna para a outra e, no meio, uma mania: coçar a barriga, olhar em volta e
/// dar de ombros, ou coçar a cabeça e pôr a mão nas costas.
pub fn parado(c: &Instante) -> Jeito {
    // Peso na perna esquerda: a bacia sobe desse lado, o tronco cai para ele e a cabeça compensa.
    let e = Jeito {
        quadril: vec3(0.032, -0.012, 0.015),
        quadril_g: vec3(-4.0, 0.0, 6.0),
        barriga: vec3(-7.0, 0.0, -5.0),
        peito: vec3(6.0, -4.0, -6.0),
        cabeca: vec3(5.0, 8.0, 5.0),
        pe: [pe(0.0, 0.0, 0.0), pe(0.045, 0.0, 0.045).abre(28.0)],
        topo: vec3(-3.0, 0.0, 6.0),
        ..base()
    };
    let d = e.espelho();
    let suspira = Jeito { ar: 0.9, ombros: 0.03, cabeca: vec3(-6.0, 0.0, 0.0), ..e };
    let murcha = Jeito { quadril: vec3(0.030, -0.024, 0.0), ombros: -0.025, peito: vec3(14.0, -4.0, -6.0), cabeca: vec3(18.0, 4.0, 6.0), boca: vec2(0.5, 0.25), ..e };
    let (ini, fim) = ([(0.0, Reto, e), (14.0, Reto, e), (18.0, Macio, d), (24.0, Reto, d)], [(80.0, Macio, e), (85.0, Macio, suspira), (88.0, Freia, murcha), (91.0, Reto, murcha), (c.fim, Macio, e)]);
    let meio = match c.variante(3) {
        0 => {
            let coca = Jeito { barriga: vec3(-14.0, 0.0, 4.0), cabeca: vec3(28.0, 4.0, -6.0), mao: [em(Barriga, 0.05, 0.0, 0.235), d.mao[1]], olho: [0.4; 2], boca: vec2(0.8, 0.12), ..d };
            [(29.0, Macio, coca), (50.0, Reto, coca), (56.0, Macio, d), (74.0, Reto, d)]
        }
        1 => {
            let olha = |g: f32| Jeito { quadril_g: vec3(-2.0, 0.1 * g, -5.0), peito: vec3(4.0, 0.25 * g, 5.0), cabeca: vec3(-4.0, g, 0.0), pescoco: vec3(0.0, 0.015, 0.0), ..d };
            let sei_la = Jeito { ombros: 0.055, pescoco: vec3(0.0, -0.03, 0.0), cabeca: vec3(6.0, 0.0, 16.0), mao: [em(Peito, 0.36, -0.03, 0.13).cotovelo(0.3, -1.0, -0.6); 2], boca: vec2(0.9, 0.05), testa: vec2(0.025, -8.0), ..d };
            [(28.0, Estala, olha(62.0)), (43.0, Estala, olha(-58.0)), (58.0, Estala, sei_la), (68.0, Macio, d)]
        }
        _ => {
            let coca = Jeito { cabeca: vec3(16.0, 8.0, 12.0), ombros: 0.01, mao: [SOLTA, em(Cabeca, 0.105, 0.31, -0.02).cotovelo(1.0, 0.0, 0.1)], olho: [0.4; 2], boca: vec2(0.6, 0.12), testa: vec2(0.012, -6.0), ..d };
            let costas = Jeito { quadril: vec3(-0.01, -0.015, 0.05), quadril_g: vec3(-12.0, 0.0, -3.0), barriga: vec3(-12.0, 0.0, 0.0), cabeca: vec3(-10.0, -10.0, 0.0), mao: [SOLTA, em(Quadril, 0.08, 0.07, -0.16).cotovelo(1.0, 0.2, -0.6)], ..d };
            [(28.0, Freia, coca), (42.0, Reto, coca), (50.0, Macio, costas), (68.0, Reto, costas)]
        }
    };
    let mut j = filme(c.q, &[&ini[..], &meio[..], &fim[..]].concat());
    match c.variante(3) {
        0 => {
            let k = lombada(c.q, 28.0, 52.0).powf(0.3);
            j.mao[0] = j.mao[0].mais(0.015 * onda(c.q + 1.0, 4.0) * k, 0.045 * onda(c.q, 4.0) * k, 0.0);
        }
        2 => j.mao[1] = j.mao[1].mais(0.02 * onda(c.q, 3.0) * lombada(c.q, 27.0, 43.0).powf(0.3), 0.0, 0.0),
        _ => {}
    }
    j.ar += 0.2 * lombada(c.q, 24.0, 52.0);
    j
}

/// Só a cabeça sobe por trás de um esconderijo: devagar, de olho nos dois lados, e some de uma vez.
pub fn espiar(c: &Instante) -> Jeito {
    let baixo = Jeito {
        quadril: vec3(0.0, -0.128, -0.03),
        quadril_g: vec3(16.0, 0.0, 0.0),
        barriga: vec3(16.0, 0.0, 0.0),
        peito: vec3(14.0, 0.0, 0.0),
        cabeca: vec3(16.0, 0.0, 0.0),
        pescoco: vec3(0.0, -0.06, 0.0),
        ombros: 0.02,
        // Dedos na beirada do esconderijo: não saem do lugar.
        mao: [em(Raiz, 0.14, 0.36, 0.20).cotovelo(0.6, -1.0, 0.0); 2],
        pe: [pe(0.03, 0.0, 0.0).abre(24.0); 2],
        ..base()
    };
    let olha = |y: f32, g: f32| Jeito { quadril: vec3(0.0, y, -0.02), quadril_g: vec3(8.0, 0.0, 0.0), barriga: vec3(8.0, 0.0, 0.0), peito: vec3(6.0, 0.0, 0.0), cabeca: vec3(-16.0, g, 0.0), pescoco: vec3(0.0, 0.025, 0.01), testa: vec2(0.02, 0.0), ..baixo };
    let (meio, alto) = (olha(-0.120, 0.0), olha(-0.075, 0.0));
    let some = Jeito { quadril: vec3(0.0, -0.138, -0.03), topo: vec3(-12.0, 0.0, 0.0), olho: [1.0; 2], ..baixo };
    let j = filme(c.q, &[(0.0, Reto, baixo), (10.0, Reto, baixo), (15.0, Macio, meio), (18.0, Reto, meio), (22.0, Macio, alto), (24.0, Estala, olha(-0.07, 64.0)), (32.0, Reto, olha(-0.07, 64.0)), (34.0, Estala, olha(-0.07, -64.0)), (41.0, Reto, olha(-0.07, -64.0)), (43.0, Arranca, some), (c.fim, Macio, baixo)]);
    if c.variante(2) == 1 { j.espelho() } else { j }
}

/// Prosa: fala com as mãos, exagera o tamanho do peixe, cutuca o ar, depois ouve e cai na risada.
pub fn conversar(c: &Instante) -> Jeito {
    let ouve = Jeito {
        quadril: vec3(0.020, -0.012, 0.0),
        quadril_g: vec3(-4.0, 0.0, 4.0),
        barriga: vec3(-6.0, 0.0, -3.0),
        cabeca: vec3(2.0, 0.0, 10.0),
        mao: [em(Barriga, 0.04, 0.0, 0.225), em(Barriga, 0.04, -0.03, 0.235)],
        pe: [pe(0.01, 0.0, 0.0), pe(0.03, 0.0, 0.03).abre(24.0)],
        ..base()
    };
    let inclina = Jeito { quadril: vec3(0.0, -0.018, 0.035), quadril_g: vec3(10.0, 0.0, 0.0), barriga: vec3(4.0, 0.0, 0.0), peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(0.0, 0.0, -6.0), pescoco: vec3(0.0, 0.0, 0.035), mao: [em(Peito, 0.27, -0.02, 0.25).cotovelo(0.4, -1.0, -0.5); 2], testa: vec2(0.015, 0.0), ..ouve };
    let ergue = |s: f32| {
        let (alta, baixa) = (em(Peito, 0.24, 0.26, 0.20), em(Peito, 0.28, -0.10, 0.22));
        Jeito { cabeca: vec3(-4.0, 8.0 * s, 12.0 * s), peito: vec3(4.0, 8.0 * s, -4.0 * s), mao: if s > 0.0 { [alta, baixa] } else { [baixa, alta] }, ..inclina }
    };
    let deste_tamanho = Jeito { quadril: vec3(0.0, -0.030, 0.01), quadril_g: vec3(-8.0, 0.0, 0.0), barriga: vec3(-8.0, 0.0, 0.0), peito: vec3(-4.0, 0.0, 0.0), cabeca: vec3(-4.0, 0.0, 0.0), mao: [em(Peito, 0.46, 0.10, 0.14); 2], pe: [pe(0.05, 0.0, 0.0); 2], boca: vec2(1.0, 0.8), testa: vec2(0.03, 0.0), ..inclina };
    let cutuca = Jeito { quadril: vec3(-0.01, -0.022, 0.045), quadril_g: vec3(16.0, 10.0, 0.0), peito: vec3(10.0, 14.0, 0.0), cabeca: vec3(-6.0, 0.0, 6.0), mao: [em(Quadril, 0.16, 0.06, 0.02).cotovelo(1.0, 0.0, -0.6), em(Peito, 0.10, 0.12, 0.37)], testa: vec2(0.0, 8.0), ..inclina };
    let recolhe = Jeito { mao: [cutuca.mao[0], em(Peito, 0.15, 0.10, 0.26)], ..cutuca };
    let ri = Jeito { quadril_g: vec3(-10.0, 0.0, 0.0), barriga: vec3(-10.0, 0.0, 0.0), peito: vec3(-4.0, 0.0, 0.0), cabeca: vec3(-26.0, 0.0, 8.0), boca: vec2(1.1, 1.0), olho: [0.9; 2], ombros: 0.02, ..ouve };
    let mut j = filme(
        c.q,
        &[
            (0.0, Reto, ouve),
            (2.0, Estala, inclina),
            (5.0, Estala, ergue(1.0)),
            (8.0, Estala, ergue(-1.0)),
            (10.0, Macio, inclina),
            (12.0, Estala, deste_tamanho),
            (17.0, Reto, deste_tamanho),
            (19.0, Freia, recolhe),
            (20.0, Arranca, cutuca),
            (21.0, Reto, recolhe),
            (22.0, Arranca, cutuca),
            (25.0, Reto, cutuca),
            (28.0, Macio, ouve),
            (36.0, Reto, ouve),
            (38.0, Estala, ri),
            (45.0, Reto, ri),
            (c.fim, Macio, ouve),
        ],
    );
    let (fala, risada) = (lombada(c.q, 2.0, 26.0).powf(0.2), lombada(c.q, 37.0, 47.0).powf(0.5));
    // As mãos abanam no compasso da fala, uma contra a outra.
    let abana = 0.045 * lombada(c.q, 2.0, 18.0).sqrt() * onda(c.q, 3.0);
    j.mao = [j.mao[0].mais(0.0, abana, 0.0), j.mao[1].mais(0.0, -abana, 0.0)];
    j.boca.y = j.boca.y.max(fala * (0.35 + 0.45 * onda(c.q, 3.0)).abs());
    j.cabeca.x += 9.0 * lombada(c.q, 29.0, 32.0) + 9.0 * lombada(c.q, 32.0, 35.0) + 5.0 * risada * treme(c.q);
    j.ombros += 0.012 * risada * treme(c.q);
    j.ar += risada * (0.4 + 0.4 * treme(c.q));
    if c.canhoto() { j.espelho() } else { j }
}

/// Admira a obra: dois passos para trás, mão no queixo, cabeça para um lado e para o outro, e aprova.
pub fn admirar(c: &Instante) -> Jeito {
    let na_cintura = em(Quadril, 0.155, 0.06, 0.03).cotovelo(1.0, 0.0, -0.5);
    let perto = Jeito { quadril: vec3(0.0, -0.014, 0.02), quadril_g: vec3(6.0, 0.0, 0.0), cabeca: vec3(4.0, 0.0, 0.0), mao: [na_cintura; 2], ..base() };
    let um = Jeito { quadril: vec3(0.0, -0.028, -0.05), quadril_g: vec3(-2.0, 0.0, 0.0), pe: [pe(0.012, 0.0, 0.0), pe(0.03, 0.0, -0.11)], ..perto };
    let longe = Jeito { quadril: vec3(0.0, -0.014, -0.11), quadril_g: vec3(-7.0, 0.0, 0.0), barriga: vec3(-6.0, 0.0, 0.0), cabeca: vec3(-2.0, 0.0, 0.0), pe: [pe(0.02, 0.0, -0.11), pe(0.03, 0.0, -0.11).abre(24.0)], ..perto };
    let pensa = |s: f32| Jeito { quadril: vec3(-0.022 * s, -0.016, -0.11), quadril_g: vec3(-7.0, 0.0, -5.0 * s), peito: vec3(4.0, 0.0, 6.0 * s), cabeca: vec3(4.0, 0.0, 24.0 * s), topo: vec3(0.0, 0.0, 8.0 * s), mao: [em(Peito, -0.06, -0.09, 0.185), em(Cabeca, 0.02, -0.01, 0.20).cotovelo(0.6, -1.0, 0.0)], testa: vec2(0.01, 6.0), ..longe };
    let aprova = Jeito { cabeca: vec3(-8.0, 0.0, 0.0), boca: vec2(1.1, 0.12), testa: vec2(0.03, 0.0), ..pensa(0.0) };
    let sim = Jeito { cabeca: vec3(20.0, 0.0, 0.0), ..aprova };
    let mut j = filme(
        c.q,
        &[
            (0.0, Reto, perto),
            (3.0, Reto, perto),
            (6.0, Macio, um),
            (9.0, Macio, longe),
            (12.0, Freia, pensa(1.0)),
            (21.0, Reto, pensa(1.0)),
            (24.0, Macio, pensa(-1.0)),
            (32.0, Reto, pensa(-1.0)),
            (34.0, Freia, aprova),
            (36.0, Freia, sim),
            (38.0, Freia, aprova),
            (39.0, Reto, aprova),
            (42.0, Macio, Jeito { pe: [um.pe[0], longe.pe[1]], ..um }),
            (45.0, Macio, perto),
            (c.fim, Reto, perto),
        ],
    );
    // Os pés saem do chão ao trocar de lugar.
    j.pe[1].p.y += 0.035 * (lombada(c.q, 3.0, 6.0) + lombada(c.q, 42.0, 45.0));
    j.pe[0].p.y += 0.035 * (lombada(c.q, 6.0, 9.0) + lombada(c.q, 39.0, 42.0));
    j
}

/// Braços cruzados na frente do peito, um por cima do outro.
const CRUZADOS: [Mao; 2] = [em(Peito, -0.11, 0.015, 0.195).cotovelo(1.0, -0.4, 0.5), em(Peito, -0.09, -0.035, 0.155).cotovelo(1.0, -0.6, 0.3)];

/// Birra: de braço cruzado, cara virada e pezinho batendo; espia se fez efeito, vira para o outro lado e
/// termina batendo o pé no chão com o corpo todo.
pub fn birra(c: &Instante) -> Jeito {
    let vira = |g: f32| Jeito {
        quadril: vec3(0.026, -0.010, 0.02),
        quadril_g: vec3(-7.0, 0.08 * g, 5.0),
        barriga: vec3(-8.0, 0.05 * g, -4.0),
        peito: vec3(-3.0, 0.15 * g, -4.0),
        cabeca: vec3(-20.0, g, 0.0),
        ombros: 0.030,
        mao: CRUZADOS,
        pe: [pe(0.015, 0.0, -0.02), pe(0.035, 0.0, 0.085).abre(26.0)],
        boca: vec2(0.55, 0.10),
        olho: [1.0; 2],
        testa: vec2(-0.005, 22.0),
        ..base()
    };
    let bufa = Jeito { ombros: 0.060, ar: 0.9, cabeca: vec3(-30.0, 62.0, 0.0), ..vira(62.0) };
    let espia = Jeito { cabeca: vec3(-4.0, 14.0, 10.0), olho: [1.0, 0.0], ombros: 0.02, ..vira(20.0) };
    let arma = Jeito {
        quadril: vec3(0.035, 0.0, -0.02),
        quadril_g: vec3(-14.0, 0.0, 9.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-6.0, 0.0, 0.0),
        cabeca: vec3(-24.0, 0.0, 0.0),
        ombros: 0.05,
        mao: [em(Peito, 0.34, 0.36, 0.08).cotovelo(1.0, -0.6, 0.0); 2],
        pe: [pe(0.015, 0.0, -0.02), pe(0.02, 0.16, 0.08)],
        boca: vec2(1.0, 0.7),
        testa: vec2(0.0, 26.0),
        ar: 1.0,
        ..base()
    };
    let bate = Jeito {
        quadril: vec3(-0.010, -0.060, 0.01),
        quadril_g: vec3(16.0, 0.0, -3.0),
        barriga: vec3(10.0, 0.0, 0.0),
        peito: vec3(14.0, 0.0, 0.0),
        cabeca: vec3(10.0, 0.0, 0.0),
        pescoco: vec3(0.0, -0.03, 0.04),
        mao: [em(Peito, 0.24, -0.27, -0.06).cotovelo(1.0, 0.0, -0.4); 2],
        pe: [pe(0.03, 0.0, -0.02), pe(0.03, 0.0, 0.05)],
        topo: vec3(26.0, 0.0, 0.0),
        boca: vec2(1.2, 1.2),
        ar: 0.0,
        ..arma
    };
    let ecoa = Jeito { quadril: vec3(-0.005, -0.030, 0.0), cabeca: vec3(0.0, 0.0, 0.0), topo: vec3(-10.0, 0.0, 0.0), ..bate };
    let mut j = filme(
        c.q,
        &[
            (0.0, Reto, vira(62.0)),
            (15.0, Reto, vira(62.0)),
            (17.0, Macio, bufa),
            (19.0, Freia, vira(62.0)),
            (21.0, Macio, espia),
            (26.0, Reto, espia),
            (28.0, Estala, vira(-60.0)),
            (35.0, Reto, vira(-60.0)),
            (38.0, Freia, arma),
            (39.0, Reto, arma),
            (40.0, Arranca, bate),
            (41.5, Freia, ecoa),
            (43.0, Reto, ecoa),
            (c.fim, Estala, vira(62.0)),
        ],
    );
    // Pezinho impaciente: a ponta sobe e bate de três em três quadros.
    let bate_pe = if (1.0..15.0).contains(&c.q) || (28.0..34.0).contains(&c.q) { (PI * (c.q - 1.0) / 3.0).sin().abs() } else { 0.0 };
    j.pe[1].ponta -= 38.0 * bate_pe;
    j.ombros += 0.010 * bate_pe;
    j.topo += vec3(-5.0, 0.0, 6.0) * bate_pe;
    if c.canhoto() { j.espelho() } else { j }
}

/// Seguro pelo alto da cabeça: corrente esticada, corpo mole rodando feito roupa no varal e uns chutes que
/// não levam a lugar nenhum. Uma vez a cada três, agarra a própria cabeça. O balanço quem soma é o jogo.
pub fn pendurado(c: &Instante) -> Jeito {
    let chuta = |ini: f32| lombada((c.q - ini).rem_euclid(c.fim), 0.0, 4.0);
    let (e, d) = (chuta(0.0) + 0.7 * chuta(6.0), chuta(3.0) + 0.7 * chuta(9.0));
    let mole = onda(c.q - 2.0, c.fim);
    // Perna esticada, de ponta para baixo; no chute um joelho sobe e a outra vai para trás.
    let perna = |k: f32, outro: f32| pe(-0.01, -0.055 + 0.18 * k, -0.07 + 0.19 * k - 0.07 * outro).ponta(58.0 - 52.0 * k).abre(4.0);
    let braco = |abre: f32, atras: f32| em(Peito, 0.20 + 0.12 * abre, -0.32 + 0.05 * abre, 0.02 - 0.12 * atras);
    let j = Jeito {
        preso: true,
        gira: 14.0 * onda(c.q, c.fim),
        quadril: vec3(0.014 * mole, 0.0, 0.0),
        quadril_g: vec3(12.0, 12.0 * (d - e), 7.0 * mole),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(6.0, 14.0 * (e - d), 0.0),
        cabeca: vec3(9.0, 0.0, 8.0 * mole),
        pescoco: vec3(0.0, 0.055, 0.0),
        topo: vec3(-6.0, 0.0, -5.0 * mole),
        ombros: -0.012,
        mao: [braco(d, e), braco(e, d)],
        pe: [perna(e, d), perna(d, e)],
        queixo: -8.0,
        boca: vec2(0.6, 0.12 + 0.3 * (e + d).min(1.0)),
        testa: vec2(0.02, -14.0),
        ..base()
    };
    if !c.vez(3) {
        return j;
    }
    let agarra = Jeito { ombros: 0.04, mao: [em(Cabeca, 0.165, 0.25, 0.05).cotovelo(1.0, 0.1, 0.2); 2], olho: [1.0; 2], boca: vec2(1.0, 0.7), ..j };
    j.entre(&agarra, sobe(c.q, 1.0, 3.0) - sobe(c.q, 11.0, 15.0))
}

/// Arremessado: braços em moinho, um para cada lado, e pernas correndo no ar.
pub fn voar(c: &Instante) -> Jeito {
    let a = TAU * c.q / c.fim;
    let gira = |a: f32| em(Peito, 0.30, 0.10 + 0.30 * a.cos(), -0.30 * a.sin()).cotovelo(1.0, 0.0, 0.0);
    let corre = |a: f32| pe(0.05, 0.10 + 0.08 * a.cos(), 0.13 * a.sin()).ponta(20.0 - 30.0 * a.sin());
    Jeito {
        quadril_g: vec3(-8.0 + 4.0 * a.sin(), 10.0 * a.cos(), 0.0),
        barriga: vec3(-10.0, 0.0, 0.0),
        peito: vec3(-8.0, -14.0 * a.cos(), 0.0),
        cabeca: vec3(-14.0, 8.0 * a.sin(), 8.0 * a.cos()),
        ombros: 0.02,
        mao: [gira(a), gira(a + PI)],
        pe: [corre(a + PI), corre(a)],
        topo: vec3(-18.0 + 10.0 * a.sin(), 0.0, 10.0 * a.cos()),
        queixo: 26.0,
        boca: vec2(1.15, 1.3),
        testa: vec2(0.035, -16.0),
        ..base()
    }
}

/// Sentado no chão, pernas esticadas e abertas, mãos largadas dos lados.
pub fn sentado() -> Jeito {
    Jeito {
        quadril: vec3(0.0, -0.140, 0.0),
        quadril_g: vec3(-6.0, 0.0, 0.0),
        deitado: 1.0,
        barriga: vec3(2.0, 0.0, 0.0),
        peito: vec3(8.0, 0.0, 0.0),
        mao: [em(Raiz, 0.25, 0.055, 0.05); 2],
        pe: [pe(0.06, 0.0, 0.265).ponta(-72.0).abre(26.0); 2],
        ..base()
    }
}

/// Cai de bunda, quica e fica vendo estrela. Metade cai de cara, com as pernas dobrando por cima das
/// costas, e depois se senta. Termina sentado.
pub fn tombo(c: &Instante) -> Jeito {
    let zonzo = Jeito { olho: [0.5; 2], boca: vec2(0.9, 0.35), ..sentado() };
    let mut j = if c.canhoto() {
        let mergulha = Jeito {
            quadril: vec3(0.0, 0.10, -0.12),
            quadril_g: vec3(84.0, 0.0, 0.0),
            deitado: 1.0,
            barriga: vec3(-6.0, 0.0, 0.0),
            peito: vec3(-10.0, 0.0, 0.0),
            cabeca: vec3(56.0, 0.0, 0.0),
            mao: [em(Peito, 0.34, 0.26, 0.08); 2],
            pe: [pe(0.03, 0.30, -0.34).ponta(70.0), pe(0.03, 0.36, -0.32).ponta(60.0)],
            boca: vec2(1.0, 1.2),
            ..base()
        };
        // Escorpião: a cara freia, o resto não.
        let escorpiao = Jeito {
            quadril: vec3(0.0, -0.01, -0.10),
            quadril_g: vec3(112.0, 0.0, 0.0),
            deitado: 1.0,
            barriga: vec3(-14.0, 0.0, 0.0),
            peito: vec3(-14.0, 0.0, 0.0),
            cabeca: vec3(70.0, 0.0, 0.0),
            mao: [em(Raiz, 0.34, 0.05, 0.18); 2],
            pe: [pe(0.02, 0.38, 0.0).ponta(170.0), pe(0.02, 0.36, -0.06).ponta(150.0)],
            olho: [1.0; 2],
            topo: vec3(-20.0, 0.0, 0.0),
            boca: vec2(0.8, 0.1),
            ..base()
        };
        let de_brucos = Jeito { quadril: vec3(0.0, -0.125, -0.16), quadril_g: vec3(88.0, 0.0, 0.0), barriga: Vec3::ZERO, peito: vec3(-4.0, 0.0, 0.0), pe: [pe(0.05, 0.01, -0.46).ponta(82.0); 2], topo: Vec3::ZERO, ..escorpiao };
        let de_quatro = Jeito { quadril: vec3(0.0, -0.090, -0.10), quadril_g: vec3(40.0, 0.0, 0.0), deitado: 0.0, barriga: vec3(4.0, 0.0, 0.0), peito: vec3(6.0, 0.0, 0.0), cabeca: vec3(20.0, 0.0, 0.0), mao: [em(Raiz, 0.16, 0.055, 0.16); 2], pe: [pe(0.05, 0.0, -0.28).ponta(96.0); 2], ..zonzo };
        filme(c.q, &[(0.0, Reto, mergulha), (1.0, Arranca, escorpiao), (3.0, Reto, escorpiao), (5.0, Arranca, de_brucos), (6.0, Reto, de_brucos), (8.0, Freia, de_quatro), (c.fim, Macio, zonzo)])
    } else {
        let cai = Jeito {
            quadril: vec3(0.0, 0.03, 0.0),
            quadril_g: vec3(-26.0, 0.0, 0.0),
            barriga: vec3(8.0, 0.0, 0.0),
            peito: vec3(8.0, 0.0, 0.0),
            cabeca: vec3(-14.0, 0.0, 0.0),
            mao: [em(Peito, 0.36, 0.32, 0.06); 2],
            pe: [pe(0.07, 0.24, 0.26).ponta(-34.0), pe(0.05, 0.30, 0.24).ponta(-24.0)],
            boca: vec2(1.0, 1.2),
            testa: vec2(0.03, -14.0),
            ..base()
        };
        let bate = Jeito {
            quadril: vec3(0.0, -0.165, 0.0),
            quadril_g: vec3(-12.0, 0.0, 0.0),
            deitado: 1.0,
            barriga: vec3(14.0, 0.0, 0.0),
            peito: vec3(20.0, 0.0, 0.0),
            cabeca: vec3(30.0, 0.0, 0.0),
            pescoco: vec3(0.0, -0.05, 0.0),
            ombros: 0.05,
            mao: [em(Raiz, 0.34, 0.06, 0.02); 2],
            pe: [pe(0.09, 0.18, 0.27).ponta(-56.0), pe(0.08, 0.22, 0.26).ponta(-48.0)],
            topo: vec3(30.0, 0.0, 0.0),
            olho: [1.0; 2],
            testa: vec2(0.0, 20.0),
            ..cai
        };
        let quica = Jeito { quadril: vec3(0.0, -0.085, 0.01), cabeca: vec3(-12.0, 0.0, 0.0), mao: [em(Peito, 0.38, 0.0, 0.10); 2], pe: [pe(0.07, 0.03, 0.27).ponta(-66.0), pe(0.07, 0.05, 0.27).ponta(-60.0)], topo: vec3(-18.0, 0.0, 0.0), ..zonzo };
        filme(c.q, &[(0.0, Reto, cai), (1.0, Arranca, bate), (2.0, Reto, bate), (3.5, Freia, quica), (5.0, Arranca, zonzo), (c.fim, Reto, zonzo)])
    };
    // A cabeça roda atrás das estrelas.
    let roda = sobe(c.q, 4.0, 7.0);
    let a = TAU * c.q / 5.0;
    j.cabeca += vec3(11.0 * a.cos(), 0.0, 15.0 * a.sin()) * roda;
    j.peito.z += 6.0 * a.sin() * roda;
    j.topo += vec3(8.0 * (a - 1.0).cos(), 0.0, 14.0 * (a - 1.0).sin()) * roda;
    j
}

/// Sacode a cabeça, vira de quatro com o traseiro para cima, levanta e espana a calça.
pub fn levantar(c: &Instante) -> Jeito {
    let no_chao = tombo(&c.no_fim(Gesto::Tombo));
    let de_quatro = Jeito {
        quadril: vec3(0.0, -0.030, -0.05),
        quadril_g: vec3(64.0, 0.0, 0.0),
        barriga: vec3(18.0, 0.0, 0.0),
        peito: vec3(12.0, 0.0, 0.0),
        cabeca: vec3(64.0, 0.0, 0.0),
        mao: [em(Raiz, 0.13, 0.055, 0.33); 2],
        pe: [pe(0.05, 0.0, -0.04); 2],
        topo: vec3(8.0, 0.0, 0.0),
        olho: [0.6; 2],
        ..base()
    };
    let agacha = Jeito { quadril: vec3(0.0, -0.105, -0.02), quadril_g: vec3(26.0, 0.0, 0.0), barriga: vec3(12.0, 0.0, 0.0), cabeca: vec3(20.0, 0.0, 0.0), mao: [em(Raiz, 0.16, 0.055, 0.14); 2], pe: [pe(0.05, 0.0, 0.02); 2], ..de_quatro };
    let espana = Jeito {
        quadril: vec3(0.030, -0.020, 0.03),
        quadril_g: vec3(4.0, -20.0, 5.0),
        barriga: vec3(-4.0, -16.0, 0.0),
        peito: vec3(2.0, -22.0, 6.0),
        cabeca: vec3(26.0, -92.0, 0.0),
        mao: [em(Peito, 0.33, -0.12, 0.10), em(Quadril, 0.085, 0.02, -0.165).cotovelo(1.0, 0.3, -0.3)],
        testa: vec2(0.0, 12.0),
        ..base()
    };
    let mut j = filme(c.q, &[(0.0, Reto, no_chao), (3.0, Macio, agacha), (5.0, Freia, de_quatro), (6.0, Reto, de_quatro), (9.0, Macio, espana), (15.0, Reto, espana), (c.fim, Macio, parado(&c.no_comeco(Gesto::Parado)))]);
    // Três tapas na calça.
    let tapa = lombada(c.q, 9.0, 15.5).powf(0.3) * (0.5 - 0.5 * (PI * (c.q - 9.0)).cos());
    j.mao[1] = j.mao[1].mais(0.10 * tapa, 0.02 * tapa, -0.08 * tapa);
    j
}

/// Pulo com os dois punhos para cima.
pub fn comemorar(c: &Instante) -> Jeito {
    let agacha = Jeito {
        quadril: vec3(0.0, -0.080, -0.02),
        quadril_g: vec3(16.0, 0.0, 0.0),
        barriga: vec3(8.0, 0.0, 0.0),
        peito: vec3(8.0, 0.0, 0.0),
        cabeca: vec3(6.0, 0.0, 0.0),
        mao: [em(Peito, 0.22, -0.06, 0.17); 2],
        pe: [pe(0.04, 0.0, 0.0).abre(24.0); 2],
        topo: vec3(8.0, 0.0, 0.0),
        boca: vec2(1.0, 0.4),
        ..base()
    };
    let punhos = [em(Peito, 0.27, 0.45, 0.11).cotovelo(1.0, 0.0, 0.0), em(Peito, 0.22, 0.47, 0.11).cotovelo(1.0, 0.0, 0.0)];
    let sai = Jeito { raiz: vec3(0.0, 0.03, 0.0), quadril: vec3(0.0, 0.016, 0.0), quadril_g: vec3(-4.0, 0.0, 0.0), barriga: vec3(-6.0, 0.0, 0.0), peito: vec3(-4.0, 0.0, 0.0), cabeca: vec3(-20.0, 0.0, 0.0), ombros: 0.05, mao: punhos, pe: [pe(0.02, 0.0, 0.0).ponta(40.0); 2], topo: vec3(-14.0, 0.0, 0.0), boca: vec2(1.1, 1.1), ..agacha };
    let voa = Jeito { raiz: vec3(0.0, 0.27, 0.0), quadril: vec3(0.0, 0.0, 0.02), quadril_g: vec3(-10.0, 0.0, 0.0), barriga: vec3(-10.0, 0.0, 0.0), cabeca: vec3(-28.0, 0.0, 0.0), pe: [pe(0.06, 0.10, -0.10).ponta(60.0), pe(0.06, 0.12, -0.08).ponta(50.0)], ..sai };
    let pousa = Jeito { raiz: Vec3::ZERO, quadril: vec3(0.0, -0.035, 0.0), quadril_g: vec3(4.0, 0.0, 0.0), cabeca: vec3(-6.0, 0.0, 0.0), topo: vec3(18.0, 0.0, 0.0), pe: agacha.pe, ..sai };
    let j = filme(c.q, &[(0.0, Reto, agacha), (1.0, Reto, agacha), (2.0, Arranca, sai), (4.0, Freia, voa), (6.0, Arranca, pousa), (7.5, Freia, agacha), (c.fim, Reto, agacha)]);
    if c.variante(2) == 1 { j.espelho() } else { j }
}

/// Susto: encolhe, pula e leva as duas mãos à cabeça. Fica assim, de olho arregalado.
pub fn assustado(c: &Instante) -> Jeito {
    let encolhe = Jeito { quadril: vec3(0.0, -0.055, 0.0), peito: vec3(12.0, 0.0, 0.0), cabeca: vec3(8.0, 0.0, 0.0), pescoco: vec3(0.0, -0.04, 0.0), ombros: 0.06, mao: [em(Peito, 0.20, -0.10, 0.18); 2], boca: vec2(0.6, 0.4), testa: vec2(0.035, -14.0), ..base() };
    let pula = Jeito {
        raiz: vec3(0.0, 0.20, 0.0),
        quadril: vec3(0.0, 0.0, -0.02),
        quadril_g: vec3(-8.0, 0.0, 0.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-4.0, 0.0, 0.0),
        cabeca: vec3(-12.0, 0.0, 0.0),
        pescoco: vec3(0.0, 0.02, 0.0),
        mao: [em(Peito, 0.42, 0.20, 0.08); 2],
        pe: [pe(0.10, 0.05, 0.04).ponta(-20.0), pe(0.10, 0.04, 0.02).ponta(-14.0)],
        topo: vec3(-6.0, 0.0, 0.0),
        boca: vec2(1.1, 1.5),
        ..encolhe
    };
    let agarra = Jeito {
        raiz: Vec3::ZERO,
        quadril: vec3(0.0, -0.060, -0.03),
        quadril_g: vec3(-6.0, 0.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(6.0, 0.0, 0.0),
        cabeca: vec3(-8.0, 0.0, 0.0),
        pescoco: vec3(0.0, -0.03, 0.0),
        mao: [em(Cabeca, 0.165, 0.25, 0.05).cotovelo(1.0, 0.1, 0.2); 2],
        // Joelho com joelho, pé para dentro.
        pe: [pe(0.05, 0.0, 0.0).abre(-22.0); 2],
        topo: vec3(12.0, 0.0, 0.0),
        boca: vec2(1.0, 1.0),
        ..encolhe
    };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (1.0, Freia, encolhe), (3.0, Freia, pula), (5.0, Arranca, agarra), (c.fim, Reto, agarra)]);
    j.quadril.x += 0.008 * treme(c.q) * sobe(c.q, 5.0, 6.0);
    j
}

/// Agachado, joelho batendo em joelho, unhas na boca: tremedeira que não para.
pub fn tremer(c: &Instante) -> Jeito {
    let t = treme(c.q);
    let forte = 0.6 + 0.4 * onda(c.q, c.fim);
    let unhas = em(Cabeca, 0.045, 0.045 + 0.008 * t, 0.205).cotovelo(0.7, -1.0, 0.1);
    Jeito {
        quadril: vec3(0.010 * t * forte, -0.085, -0.03),
        quadril_g: vec3(16.0, 0.0, 3.0 * t * forte),
        barriga: vec3(12.0, 0.0, 0.0),
        peito: vec3(12.0, 0.0, -3.0 * t * forte),
        cabeca: vec3(6.0, 22.0 * onda(c.q, c.fim), 3.0 * t * forte),
        pescoco: vec3(0.0, -0.05, 0.0),
        ombros: 0.055 + 0.006 * t,
        mao: [unhas; 2],
        pe: [pe(0.045, 0.0, 0.0).abre(-26.0); 2],
        topo: vec3(10.0, 0.0, -7.0 * t * forte),
        boca: vec2(0.9, 0.22 + 0.18 * t),
        testa: vec2(0.03, -18.0),
        ..base()
    }
}

/// Encolhido no chão, mãos na cabeça. De vez em quando ergue a cara, olha para os dois lados e
/// se encolhe de novo: quem procura acha pelos olhos.
pub fn esconder(c: &Instante) -> Jeito {
    let encolhe = Jeito {
        quadril: vec3(0.0, -0.135, -0.05),
        quadril_g: vec3(26.0, 0.0, 0.0),
        barriga: vec3(24.0, 0.0, 0.0),
        peito: vec3(20.0, 0.0, 0.0),
        cabeca: vec3(26.0, 0.0, 0.0),
        pescoco: vec3(0.0, -0.06, -0.02),
        ombros: 0.03,
        mao: [em(Cabeca, 0.165, 0.22, 0.05).cotovelo(0.6, -1.0, 0.6); 2],
        pe: [pe(0.04, 0.0, 0.02).abre(24.0); 2],
        boca: vec2(0.5, 0.05),
        testa: vec2(0.02, -16.0),
        ..base()
    };
    let olha = |g: f32| Jeito { cabeca: vec3(-44.0, g, 0.0), pescoco: vec3(0.0, -0.03, 0.03), testa: vec2(0.035, -16.0), ..encolhe };
    let mut j = filme(c.q, &[(0.0, Reto, encolhe), (16.0, Reto, encolhe), (24.0, Macio, olha(0.0)), (25.0, Reto, olha(0.0)), (27.0, Estala, olha(26.0)), (32.0, Reto, olha(26.0)), (34.0, Estala, olha(-26.0)), (40.0, Reto, olha(-26.0)), (42.0, Arranca, encolhe), (c.fim, Reto, encolhe)]);
    j.ar = 0.35 + 0.35 * onda(c.q, c.fim * 0.5);
    j
}

/// Num banco de 0,35 u o pé não alcança o chão: balança. `s` = +1 com o esquerdo à frente.
fn no_banco(c: &Instante, s: f32) -> Jeito {
    // O banco é o mesmo para todo mundo, e a bacia engorda com os ombros. O pé sobe 0,11 a mais que ela,
    // porque a perna vai para a frente.
    let alto = 0.35 + 0.135 * c.largo;
    let y = alto / c.perna - 0.28;
    let pe = |s: f32| pe(0.02, y + 0.11 + 0.012 * s * s, 0.13 + 0.075 * s).ponta(12.0 - 22.0 * s);
    Jeito { quadril: vec3(0.0, c.quadril_a(alto) + c.murcha(), 0.0), quadril_g: vec3(-6.0, 0.0, 3.0 * s), barriga: vec3(2.0, 0.0, 0.0), peito: vec3(12.0, 0.0, -5.0 * s), pe: [pe(s), pe(-s)], ..base() }
}

/// No mesmo banco de [`sentar`], com a concha fazendo de tigela: mergulha a cara, vira o resto goela
/// abaixo e mastiga de barriga feliz. Uma vez a cada quatro, arrota.
pub fn comer(c: &Instante) -> Jeito {
    // A esquerda segura a concha por baixo. A boca dela é inclinada: a sopa só fica no nível com o cabo
    // subindo 38 graus e o eixo X deitado. Fora do gole, é assim que ela fica.
    let b = Jeito { mao: [em(Item, 0.0, 0.44, -0.04); 2], cabo: vec3(0.77, 0.62, 0.14), cabo_x: vec3(-0.14, 0.0, 0.77), pegada: 0.25, ..no_banco(c, 0.5 * onda(c.q, c.fim)) };
    let colo = Jeito { cabeca: vec3(30.0, 0.0, 0.0), mao: [b.mao[0], em(Barriga, 0.19, -0.14, 0.26)], ..b };
    let leva = Jeito { peito: vec3(18.0, 0.0, 0.0), cabeca: vec3(24.0, 0.0, 0.0), pescoco: vec3(0.0, 0.0, 0.03), mao: [b.mao[0], em(Peito, 0.21, -0.03, 0.26)], boca: vec2(1.0, 1.2), topo: vec3(10.0, 0.0, 0.0), ..b };
    let vira = Jeito { quadril_g: vec3(-14.0, 0.0, 0.0), barriga: vec3(-4.0, 0.0, 0.0), peito: vec3(0.0, 0.0, 0.0), cabeca: vec3(-30.0, 0.0, 0.0), mao: [b.mao[0], em(Peito, 0.21, 0.17, 0.26)], cabo: vec3(0.84, 0.52, 0.10), cabo_x: vec3(-0.2, 0.5, 0.85), olho: [1.0; 2], boca: vec2(0.9, 0.9), topo: vec3(-12.0, 0.0, 0.0), ar: 0.4, ..b };
    let mastiga = Jeito { quadril_g: vec3(-12.0, 0.0, 0.0), peito: vec3(4.0, 0.0, 0.0), cabeca: vec3(-4.0, 0.0, 10.0), olho: [0.8; 2], topo: vec3(0.0, 0.0, 8.0), ar: 0.8, ..colo };
    let mut j = filme(c.q, &[(0.0, Reto, colo), (2.0, Reto, colo), (6.0, Macio, leva), (8.0, Reto, leva), (10.0, Freia, vira), (13.0, Reto, vira), (16.0, Macio, mastiga), (22.0, Reto, mastiga), (c.fim, Macio, colo)]);
    let masca = lombada(c.q, 14.0, 23.0).powf(0.4);
    j.cabeca.x += 5.0 * masca * onda(c.q, 3.0);
    j.boca = j.boca.max(vec2(0.0, 0.16 + 0.14 * onda(c.q, 3.0)) * masca);
    if c.vez(4) {
        let arroto = lombada(c.q, 17.0, 21.0);
        j.boca = j.boca.max(vec2(1.2, 1.1) * arroto);
        j.cabeca.x -= 16.0 * arroto;
        j.ombros += 0.05 * arroto;
        j.ar -= 0.8 * arroto;
    }
    j
}

/// Sentado no banco, de pé balançando e mãos nos joelhos, vendo o movimento.
pub fn sentar(c: &Instante) -> Jeito {
    let s = onda(c.q, c.fim * 0.5);
    let olha = sobe(c.q, 6.0, 9.0) - 2.0 * sobe(c.q, 17.0, 20.0) + sobe(c.q, 29.0, 32.0);
    let b = no_banco(c, s);
    Jeito {
        peito: b.peito + Vec3::Y * 5.0 * olha,
        cabeca: vec3(2.0, 44.0 * olha, 5.0 * s),
        mao: [em(CanelaE, 0.0, 0.055, 0.045), em(CanelaD, 0.0, 0.055, 0.045)],
        topo: vec3(0.0, 0.0, 8.0 * onda(c.q - 3.0, c.fim * 0.5)),
        boca: vec2(0.4, 0.35),
        ..b
    }
}

/// Dança de roda em dois compassos de quatro tempos (6 quadros cada): calcanhar, calcanhar,
/// calcanhar, calcanhar, um giro inteiro de braço para cima e duas batidas de pé.
pub fn dancar(c: &Instante) -> Jeito {
    let na_cintura = em(Quadril, 0.155, 0.06, 0.03);
    let calcanhar = |s: f32| {
        let j = Jeito {
            quadril: vec3(0.030, -0.045, -0.02),
            quadril_g: vec3(-6.0, -8.0, 4.0),
            barriga: vec3(-4.0, 0.0, -4.0),
            peito: vec3(4.0, 10.0, -8.0),
            cabeca: vec3(-6.0, -10.0, 12.0),
            mao: [na_cintura.cotovelo(1.0, 0.5, 0.0), na_cintura.cotovelo(1.0, -0.6, 0.3)],
            pe: [pe(0.0, 0.0, -0.02), pe(0.05, 0.0, 0.15).ponta(-36.0).abre(20.0)],
            topo: vec3(0.0, 0.0, -14.0),
            boca: vec2(1.0, 0.5),
            ..base()
        };
        if s > 0.0 { j } else { j.espelho() }
    };
    let salta = Jeito { raiz: vec3(0.0, 0.055, 0.0), quadril: vec3(0.0, 0.0, 0.0), cabeca: vec3(-8.0, 0.0, 0.0), ombros: 0.03, mao: [na_cintura.cotovelo(1.0, 0.7, 0.0); 2], pe: [pe(0.01, 0.02, 0.0).ponta(34.0); 2], boca: vec2(1.0, 0.5), ..base() };
    let braco = [em(Peito, 0.20, 0.47, 0.02).cotovelo(1.0, 0.0, 0.0), na_cintura];
    let giro = |g: f32, y: f32| Jeito { raiz: vec3(0.0, y, 0.0), gira: g, quadril: vec3(0.0, 0.010, 0.0), quadril_g: vec3(0.0, 0.0, -5.0), peito: vec3(0.0, 0.0, -6.0), cabeca: vec3(-14.0, 0.0, 8.0), mao: braco, pe: [pe(-0.03, 0.0, 0.0).ponta(30.0), pe(-0.03, 0.06, 0.02).ponta(40.0)], topo: vec3(0.0, 0.0, 16.0), boca: vec2(1.1, 0.8), ..base() };
    let bate = |s: f32| {
        let j = Jeito { gira: 360.0, quadril: vec3(0.02, -0.060, 0.0), quadril_g: vec3(10.0, 0.0, 4.0), peito: vec3(10.0, 0.0, -6.0), cabeca: vec3(6.0, 0.0, 8.0), mao: [em(Peito, 0.035, 0.06, 0.26); 2], pe: [pe(0.04, 0.0, 0.0), pe(0.05, 0.0, 0.05)], topo: vec3(16.0, 0.0, 0.0), boca: vec2(1.0, 0.6), ..base() };
        if s > 0.0 { j } else { Jeito { gira: 360.0, ..j.espelho() } }
    };
    let abre = Jeito { gira: 360.0, quadril: vec3(0.0, -0.010, 0.0), quadril_g: vec3(-6.0, 0.0, 0.0), cabeca: vec3(-10.0, 0.0, 0.0), mao: [em(Peito, 0.40, 0.14, 0.12); 2], pe: [pe(0.04, 0.10, 0.04), pe(0.04, 0.0, 0.0)], boca: vec2(1.0, 0.6), ..base() };
    let (e, d) = (calcanhar(1.0), calcanhar(-1.0));
    let volta = Jeito { gira: 360.0, ..salta };
    filme(
        c.q,
        &[
            (0.0, Reto, e),
            (2.0, Reto, e),
            (4.0, Freia, salta),
            (6.0, Arranca, d),
            (8.0, Reto, d),
            (10.0, Freia, salta),
            (12.0, Arranca, e),
            (14.0, Reto, e),
            (16.0, Freia, salta),
            (18.0, Arranca, d),
            (20.0, Reto, d),
            (24.0, Macio, giro(0.0, 0.0)),
            (30.0, Reto, giro(200.0, 0.02)),
            (34.0, Freia, giro(360.0, 0.0)),
            (36.0, Arranca, bate(1.0)),
            (38.0, Reto, bate(1.0)),
            (40.0, Freia, abre),
            (42.0, Arranca, bate(-1.0)),
            (44.0, Reto, bate(-1.0)),
            (46.0, Freia, volta),
            (c.fim, Arranca, Jeito { gira: 360.0, ..e }),
        ],
    )
}

/// Acena para longe: na ponta do pé, braço inteiro de um lado para o outro, a outra mão na cintura.
pub fn acenar(c: &Instante) -> Jeito {
    // Para um instante em cada ponta do arco.
    let w = (1.35 * onda(c.q, 6.0)).clamp(-1.0, 1.0);
    let pula = onda(c.q + 1.5, 6.0).abs();
    let (sen, cos) = (30.0 + 30.0 * w).to_radians().sin_cos();
    let j = Jeito {
        quadril: vec3(0.016 * w, 0.004 + 0.012 * pula, 0.03),
        quadril_g: vec3(-8.0, 0.0, -6.0 * w),
        barriga: vec3(-6.0, 0.0, -5.0 * w),
        peito: vec3(-6.0, 0.0, -6.0 * w),
        cabeca: vec3(-12.0, 0.0, 8.0),
        ombros: 0.04,
        mao: [em(Peito, 0.175 + 0.41 * sen, 0.13 + 0.41 * cos, 0.10).cotovelo(1.0, -0.2, 0.0), em(Quadril, 0.155, 0.06, 0.03).cotovelo(1.0, 0.0, -0.5)],
        pe: [pe(0.02, 0.0, 0.0).ponta(12.0 + 14.0 * pula); 2],
        boca: vec2(1.0, 0.7 + 0.3 * pula),
        testa: vec2(0.02, 0.0),
        ..base()
    };
    if c.canhoto() { j.espelho() } else { j }
}

/// Reverência: um passinho para trás, uma mão na barriga e a outra abrindo em leque; curva o corpo, segura e
/// volta.
pub fn tchau(c: &Instante) -> Jeito {
    let na_barriga = em(Barriga, 0.0, 0.03, 0.225);
    let abre = Jeito {
        quadril: vec3(0.0, -0.012, -0.03),
        quadril_g: vec3(-6.0, 0.0, 0.0),
        barriga: vec3(-6.0, 0.0, 0.0),
        cabeca: vec3(-8.0, 0.0, 0.0),
        ombros: 0.02,
        mao: [na_barriga, em(Peito, 0.43, 0.22, 0.14).cotovelo(1.0, -0.6, 0.0)],
        pe: [pe(0.02, 0.0, 0.0), pe(0.02, 0.0, -0.10).ponta(16.0)],
        boca: vec2(1.0, 0.3),
        ..base()
    };
    let curva = Jeito {
        quadril: vec3(0.0, -0.030, -0.11),
        quadril_g: vec3(38.0, 0.0, 0.0),
        barriga: vec3(16.0, 0.0, 0.0),
        peito: vec3(12.0, 0.0, 0.0),
        cabeca: vec3(58.0, 0.0, 0.0),
        ombros: 0.0,
        mao: [na_barriga, em(Peito, 0.46, 0.06, -0.14).cotovelo(1.0, 0.3, -0.3)],
        pe: [abre.pe[0].ponta(-18.0), pe(0.02, 0.0, -0.10)],
        topo: vec3(14.0, 0.0, 0.0),
        olho: [1.0; 2],
        ..abre
    };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (4.0, Freia, abre), (6.0, Reto, abre), (10.0, Macio, curva), (15.0, Reto, curva), (19.0, Macio, abre), (c.fim, Macio, base())]);
    j.pe[1].p.y += 0.03 * (lombada(c.q, 1.0, 4.0) + lombada(c.q, 19.5, 23.0));
    j
}

/// Sentado ao volante, ou de rédea na mão: joelhos abertos em volta do assento e as mãos num círculo de
/// 0,13 u à frente do peito. Vira para um lado e para o outro, e o corpo entra na curva.
pub fn pilotar(c: &Instante) -> Jeito {
    // +1 virando para a esquerda: a mão esquerda desce.
    let vira = onda(c.q, c.fim);
    let (sen, cos) = (28.0 * vira).to_radians().sin_cos();
    let mao = |s: f32| em(Peito, 0.13 * cos, -0.05 - 0.13 * sen * s, 0.30).cotovelo(1.0, -0.8, -0.2);
    let chao = onda(c.q, 4.0);
    Jeito {
        raiz: vec3(0.0, 0.135 * c.largo / c.perna - 0.28 + 0.004 * chao, 0.0),
        quadril: vec3(0.0, c.murcha(), 0.0),
        quadril_g: vec3(-2.0, 0.0, -4.0 * vira),
        barriga: vec3(3.0, 0.0, -3.0 * vira),
        peito: vec3(8.0 + 0.8 * chao, 3.0 * vira, -4.0 * vira),
        cabeca: vec3(4.0, 24.0 * vira, -7.0 * vira),
        pescoco: vec3(0.0, 0.0, 0.02),
        mao: [mao(1.0), mao(-1.0)],
        pe: [pe(0.075, 0.125, 0.13).ponta(-6.0).abre(24.0); 2],
        topo: vec3(-8.0 + 3.0 * chao, 0.0, 6.0 * onda(c.q - 4.0, c.fim)),
        testa: vec2(0.0, 6.0),
        ..base()
    }
}
