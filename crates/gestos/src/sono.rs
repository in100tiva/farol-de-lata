//! Sono: bocejar, cair, roncar de três jeitos, acordar e o último cochilo.
use crate::Gesto;
use crate::corpo::{Jeito, SOLTA, base, em, filme, no_cabo, pe};
use crate::ritmo::Ritmo::{Arranca, Estala, Freia, Macio, Reto};
use crate::ritmo::{Instante, lombada, onda, sobe, treme};
use crate::vida::{parado, sentado};
use forja::esqueleto::Osso::{Barriga, Cabeca, Peito, Quadril, Raiz};
use glam::{Vec3, vec2, vec3};

/// Bocejo de corpo inteiro: esfrega os olhos, estica tremendo com a boca escancarada, tapa a boca tarde
/// demais e murcha. É o aviso de que ele vai parar.
pub fn bocejar(c: &Instante) -> Jeito {
    let esfrega = Jeito {
        quadril: vec3(0.0, -0.030, -0.01),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(12.0, 0.0, 0.0),
        cabeca: vec3(18.0, 0.0, 0.0),
        mao: [em(Cabeca, 0.085, 0.13, 0.185).cotovelo(1.0, -0.3, 0.0); 2],
        boca: vec2(0.7, 0.3),
        olho: [1.0; 2],
        ..base()
    };
    let auge = Jeito {
        quadril: vec3(0.0, 0.016, 0.055),
        quadril_g: vec3(-13.0, 0.0, 0.0),
        barriga: vec3(-13.0, 0.0, 2.0),
        peito: vec3(-12.0, 0.0, 3.0),
        cabeca: vec3(-42.0, 0.0, 12.0),
        ombros: 0.05,
        // Um braço espeta o céu, o outro abre a asa; na torção eles trocam. As mãos vão à frente do peito
        // arqueado: assim o braço fica a prumo e aparece até para quem o vê de costas.
        mao: [em(Peito, 0.33, 0.50, 0.17).cotovelo(1.0, 0.0, 0.0), em(Peito, 0.53, 0.33, 0.12).cotovelo(1.0, 0.0, 0.0)],
        pe: [pe(0.02, 0.0, 0.0).ponta(16.0); 2],
        boca: vec2(1.15, 1.7),
        olho: [1.0; 2],
        testa: vec2(0.03, -14.0),
        ar: 1.0,
        ..base()
    };
    let torce = Jeito { barriga: vec3(-13.0, 0.0, -5.0), peito: vec3(-12.0, 0.0, -8.0), cabeca: vec3(-40.0, 0.0, -14.0), mao: [auge.mao[1], auge.mao[0]], ..auge };
    let tapa = Jeito { quadril: vec3(0.0, -0.020, 0.0), barriga: vec3(0.0, 0.0, 0.0), peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(4.0, 0.0, -6.0), mao: [em(Peito, 0.27, -0.27, 0.06), em(Cabeca, 0.02, 0.07, 0.225).cotovelo(0.9, -0.8, 0.0)], boca: vec2(0.9, 1.0), testa: vec2(0.02, -10.0), ar: 0.4, ..esfrega };
    let murcha = Jeito { quadril: vec3(0.0, -0.045, 0.0), barriga: vec3(8.0, 0.0, 0.0), peito: vec3(20.0, 0.0, 0.0), cabeca: vec3(32.0, 0.0, -14.0), ombros: -0.03, mao: [em(Peito, 0.19, -0.30, 0.17); 2], topo: vec3(18.0, 0.0, -6.0), boca: vec2(0.8, 0.12), olho: [0.7; 2], testa: vec2(0.01, -10.0), ar: 0.0, ..tapa };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (2.0, Freia, esfrega), (4.0, Reto, esfrega), (6.5, Freia, auge), (8.5, Reto, auge), (11.0, Macio, torce), (12.0, Reto, torce), (13.0, Arranca, tapa), (15.0, Reto, tapa), (c.fim, Macio, murcha)]);
    let estica = lombada(c.q, 6.0, 12.5);
    let mexe = treme(c.q) * (0.018 * lombada(c.q, 1.0, 5.0) + 0.010 * estica);
    j.barriga.z += 1.2 * treme(c.q) * estica;
    j.mao = [j.mao[0].mais(0.0, mexe, 0.0), j.mao[1].mais(0.0, -mexe, 0.0)];
    j
}

/// Cai de sono: o joelho dobra, senta de uma vez, as costas batem e as pernas voam.
pub fn deitar(c: &Instante) -> Jeito {
    let zonzo = Jeito { quadril: vec3(0.0, -0.020, 0.0), peito: vec3(14.0, 0.0, 0.0), cabeca: vec3(22.0, 0.0, 8.0), ombros: -0.02, olho: [0.8; 2], ..base() };
    let dobra = Jeito { quadril: vec3(0.0, -0.075, 0.015), quadril_g: vec3(-4.0, 0.0, 0.0), barriga: vec3(8.0, 0.0, 0.0), cabeca: vec3(34.0, 0.0, 10.0), pe: [pe(0.03, 0.0, 0.0).abre(24.0); 2], olho: [1.0; 2], ..zonzo };
    let senta = Jeito {
        quadril: vec3(0.0, -0.150, 0.05),
        quadril_g: vec3(-22.0, 0.0, 0.0),
        deitado: 1.0,
        barriga: vec3(8.0, 0.0, 0.0),
        peito: vec3(14.0, 0.0, 0.0),
        cabeca: vec3(16.0, 0.0, 6.0),
        mao: [em(Peito, 0.38, 0.16, 0.10); 2],
        pe: [pe(0.05, 0.06, 0.26).ponta(-50.0), pe(0.05, 0.02, 0.27).ponta(-60.0)],
        topo: vec3(20.0, 0.0, 0.0),
        boca: vec2(0.6, 0.4),
        ..dobra
    };
    let cai = Jeito {
        quadril: vec3(0.0, -0.100, 0.16),
        quadril_g: vec3(-86.0, 0.0, 0.0),
        barriga: Vec3::ZERO,
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(-70.0, 0.0, 6.0),
        mao: [em(Raiz, 0.46, 0.16, -0.34), em(Raiz, 0.42, 0.14, -0.40)],
        pe: [pe(0.07, 0.30, 0.32).ponta(-60.0), pe(0.09, 0.24, 0.36).ponta(-50.0)],
        topo: vec3(16.0, 0.0, 0.0),
        boca: vec2(1.0, 0.8),
        ..dobra
    };
    let dorme = dormir(&c.no_comeco(Gesto::Dormir));
    let quica = Jeito { quadril: vec3(0.0, -0.085, 0.21), cabeca: vec3(-78.0, 0.0, 12.0), ar: 0.5, pe: [pe(0.10, 0.02, 0.45).ponta(-70.0).abre(30.0), pe(0.11, 0.05, 0.44).ponta(-60.0).abre(30.0)], ..dorme };
    filme(c.q, &[(0.0, Reto, zonzo), (2.0, Arranca, dobra), (4.0, Arranca, senta), (6.0, Arranca, cai), (7.0, Reto, cai), (9.0, Arranca, dorme), (10.0, Freia, quica), (11.5, Arranca, dorme), (c.fim, Reto, dorme)])
}

/// De costas, em estrela. A barriga sobe, a boca abre com o ronco e o ar sai aos tremeliques. Volta
/// sim, volta não, o pé sonha que está fugindo; de vez em quando a mão vem coçar a barriga.
pub fn dormir(c: &Instante) -> Jeito {
    let ar = sobe(c.q, 0.0, 15.0) - sobe(c.q, 19.0, 36.0);
    let ronco = sobe(c.q, 2.0, 10.0) - sobe(c.q, 17.0, 21.0);
    let sopro = lombada(c.q, 22.0, 38.0);
    let j = Jeito {
        quadril: vec3(0.0, -0.115, 0.22),
        quadril_g: vec3(-90.0, 0.0, 0.0),
        deitado: 1.0,
        barriga: Vec3::ZERO,
        peito: Vec3::ZERO,
        cabeca: vec3(-86.0 + 5.0 * ar, 0.0, 26.0),
        mao: [em(Peito, 0.54, 0.242, -0.12), em(Peito, 0.45, 0.402, -0.12)],
        pe: [pe(0.175, 0.0, 0.40).ponta(-72.0).abre(48.0), pe(0.155, 0.0, 0.415).ponta(-74.0).abre(40.0)],
        topo: vec3(-16.0, 0.0, 9.0),
        queixo: 4.0 * ar,
        boca: vec2(0.8 + 0.2 * ronco, 0.10 + 0.9 * ronco + 0.18 * sopro * (1.0 + treme(c.q))),
        olho: [1.0; 2],
        ar,
        ..base()
    };
    let mut chuta = j;
    if c.variante(2) == 0 {
        let k = lombada(c.q, 23.0, 31.0);
        chuta.pe[1].p += vec3(0.0, 0.07, -0.05) * k;
        chuta.pe[1].ponta += 26.0 * k * onda(c.q, 3.0);
    } else if c.vez(3) {
        let coca = lombada(c.q, 20.0, 40.0).powf(0.4);
        let na_barriga = Jeito { mao: [em(Barriga, 0.03 + 0.05 * onda(c.q, 3.0), 0.03, 0.24), j.mao[1]], ..j };
        chuta = j.entre(&na_barriga, coca);
    }
    if c.canhoto() { chuta.espelho() } else { chuta }
}

/// Sentado contra alguma coisa: a cabeça despenca em três tempos e volta num pulo.
pub fn dormir_sentado(c: &Instante) -> Jeito {
    let j = Jeito {
        quadril_g: vec3(-14.0, 0.0, 0.0),
        barriga: vec3(2.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(-6.0, 0.0, 4.0),
        mao: [em(Barriga, 0.045, 0.01, 0.225), em(Raiz, 0.27, 0.055, 0.03)],
        // Tomba sobre os olhos em vez de afundar: afundado, a careca fura o pano atrás.
        boca: vec2(0.7, 0.3),
        olho: [1.0; 2],
        ..sentado()
    };
    let cai = |x: f32, z: f32| Jeito { cabeca: vec3(x, 0.0, z), peito: vec3(4.0 + 0.25 * x, 0.0, 0.3 * z), topo: vec3(0.3 * x, 0.0, 0.3 * z), boca: vec2(0.8, 0.5), ..j };
    let susto = Jeito { cabeca: vec3(-22.0, 0.0, -6.0), ombros: 0.03, topo: vec3(-26.0, 0.0, 0.0), boca: vec2(0.5, 0.1), mao: [j.mao[0], em(Raiz, 0.30, 0.16, 0.08)], ..j };
    let mut j = filme(c.q, &[(0.0, Reto, j), (8.0, Reto, j), (14.0, Arranca, cai(14.0, 6.0)), (22.0, Reto, cai(16.0, 7.0)), (28.0, Arranca, cai(32.0, 11.0)), (36.0, Reto, cai(34.0, 12.0)), (42.0, Arranca, cai(54.0, 15.0)), (49.0, Reto, cai(56.0, 15.0)), (50.0, Freia, susto), (56.0, Reto, susto), (64.0, Macio, j), (c.fim, Reto, j)]);
    j.ar = 0.5 - 0.5 * onda(c.q + c.fim / 8.0, c.fim * 0.5);
    j
}

/// Em pé, grudado no cabo da enxada como quem dorme no poste do ônibus: bochecha no pau, braços em
/// volta, e o corpo escorregando para o lado até quase cair. A enxada fica de cabeça para baixo, com a
/// ponta no chão 0,66 u abaixo da pegada.
pub fn dormir_em_pe(c: &Instante) -> Jeito {
    // `x` = quanto o corpo já tombou para a direita. A enxada gira em volta da ponta que está no chão.
    let dorme = |x: f32| {
        let pega = vec3(-0.21 - x, 0.65 - 0.5 * x, 0.20);
        Jeito {
            quadril: vec3(0.045 - 0.3 * x, -0.030 - 0.5 * x, -0.03),
            quadril_g: vec3(5.0, -4.0, 7.0 + 60.0 * x),
            barriga: vec3(2.0, -4.0, 7.0 + 30.0 * x),
            peito: vec3(6.0, -8.0, 6.0 + 30.0 * x),
            cabeca: vec3(14.0, -10.0, 22.0 + 90.0 * x),
            mao: [no_cabo(-0.11).cotovelo(0.4, -1.0, 0.4), em(Raiz, -pega.x, pega.y, pega.z).cotovelo(1.0, -0.4, -0.4)],
            pe: [pe(0.05, 0.0, -0.02), pe(-0.05, 0.0, -0.02)],
            cabo: vec3(-0.30, 0.0, 0.28) - pega,
            cabo_x: Vec3::NEG_X,
            topo: vec3(12.0, 0.0, 12.0),
            olho: [1.0; 2],
            boca: vec2(0.6, 0.35),
            ..base()
        }
    };
    let (a, b) = (dorme(0.0), dorme(0.03));
    let escorrega = Jeito { ombros: -0.02, topo: vec3(18.0, 0.0, 24.0), ..dorme(0.11) };
    let opa = Jeito { cabeca: vec3(-6.0, 6.0, -4.0), ombros: 0.03, olho: [0.3; 2], topo: vec3(-8.0, 0.0, -20.0), boca: vec2(0.6, 0.1), ..dorme(-0.02) };
    let mut j = filme(c.q, &[(0.0, Reto, a), (10.0, Macio, b), (20.0, Macio, a), (31.0, Macio, escorrega), (33.0, Reto, escorrega), (34.0, Freia, opa), (38.0, Reto, opa), (c.fim, Macio, a)]);
    j.ar = 0.5 + 0.5 * onda(c.q, c.fim * 0.5);
    j
}

/// Espreguiça para um lado, para o outro, e estala as costas.
pub fn espreguicar(c: &Instante) -> Jeito {
    let de_pe = parado(&c.no_comeco(Gesto::Parado));
    let agacha = Jeito { quadril: vec3(0.0, -0.05, -0.01), peito: vec3(18.0, 0.0, 0.0), cabeca: vec3(26.0, 0.0, 0.0), mao: [em(Peito, 0.04, -0.16, 0.24); 2], olho: [0.7; 2], ..base() };
    let cima = Jeito {
        quadril: vec3(0.0, 0.020, 0.03),
        quadril_g: vec3(-6.0, 0.0, 0.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-6.0, 0.0, 0.0),
        cabeca: vec3(-20.0, 0.0, 0.0),
        ombros: 0.05,
        mao: [em(Peito, 0.33, 0.52, 0.10).cotovelo(0.5, 0.0, -1.0); 2],
        pe: [pe(0.03, 0.0, 0.0).ponta(22.0); 2],
        boca: vec2(0.9, 0.5),
        olho: [1.0; 2],
        ar: 1.0,
        ..base()
    };
    let tomba = |s: f32| Jeito { quadril: vec3(-0.035 * s, 0.0, 0.02), quadril_g: vec3(-4.0, 0.0, -6.0 * s), barriga: vec3(-4.0, 0.0, -14.0 * s), peito: vec3(-4.0, 0.0, -16.0 * s), cabeca: vec3(-8.0, 0.0, -30.0 * s), topo: vec3(0.0, 0.0, -10.0 * s), pe: [pe(0.04, 0.0, 0.0); 2], ..cima };
    let estala = Jeito {
        quadril: vec3(0.0, -0.015, 0.08),
        quadril_g: vec3(-18.0, 0.0, 0.0),
        barriga: vec3(-14.0, 0.0, 0.0),
        peito: vec3(-6.0, 0.0, 0.0),
        cabeca: vec3(-22.0, 0.0, 0.0),
        mao: [em(Quadril, 0.12, 0.08, -0.13).cotovelo(0.7, 0.0, -1.0); 2],
        olho: [1.0; 2],
        boca: vec2(1.0, 0.3),
        ..base()
    };
    let mut j = filme(c.q, &[(0.0, Reto, de_pe), (2.0, Freia, agacha), (5.0, Estala, cima), (7.0, Reto, cima), (9.0, Freia, tomba(1.0)), (11.5, Reto, tomba(1.0)), (13.5, Freia, tomba(-1.0)), (16.0, Reto, tomba(-1.0)), (18.0, Freia, estala), (21.0, Reto, estala), (c.fim, Macio, de_pe)]);
    j.peito.z += 1.5 * treme(c.q) * lombada(c.q, 5.0, 16.0);
    j
}

/// Acorda no susto: os olhos abrem antes do corpo, ele salta do chão e cai de pé, torto.
pub fn acordar(c: &Instante) -> Jeito {
    let dorme = dormir(&c.no_comeco(Gesto::Dormir));
    let olhos = Jeito {
        quadril: vec3(0.0, -0.08, 0.20),
        quadril_g: vec3(-74.0, 0.0, 0.0),
        deitado: 1.0,
        barriga: vec3(10.0, 0.0, 0.0),
        peito: vec3(14.0, 0.0, 0.0),
        cabeca: vec3(-30.0, 0.0, 0.0),
        mao: [em(Peito, 0.33, 0.20, 0.20); 2],
        pe: [pe(0.05, 0.22, 0.36).ponta(-40.0); 2],
        olho: [0.0; 2],
        boca: vec2(1.0, 1.1),
        testa: vec2(0.03, -10.0),
        topo: vec3(14.0, 0.0, 0.0),
        ..base()
    };
    let ar = Jeito {
        raiz: vec3(0.0, 0.22, 0.0),
        deitado: 0.0,
        quadril: vec3(0.0, 0.0, 0.06),
        quadril_g: vec3(-12.0, 0.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(6.0, 0.0, 0.0),
        cabeca: vec3(-8.0, 0.0, 0.0),
        ombros: 0.04,
        mao: [em(Peito, 0.36, 0.34, 0.04); 2],
        pe: [pe(0.09, 0.09, 0.10).ponta(-10.0), pe(0.09, 0.05, -0.04).ponta(30.0)],
        topo: vec3(10.0, 0.0, 0.0),
        ..olhos
    };
    let pousa = Jeito { quadril: vec3(0.0, -0.09, -0.02), quadril_g: vec3(12.0, 0.0, 0.0), barriga: vec3(8.0, 0.0, 0.0), peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(4.0, 0.0, 0.0), mao: [em(Peito, 0.40, -0.02, 0.08); 2], pe: [pe(0.05, 0.0, 0.0).abre(24.0); 2], topo: vec3(18.0, 0.0, 0.0), boca: vec2(1.0, 0.7), testa: vec2(0.03, -10.0), ..base() };
    filme(c.q, &[(0.0, Reto, dorme), (1.0, Arranca, olhos), (3.0, Freia, ar), (5.0, Arranca, pousa), (c.fim, Macio, parado(&c.no_comeco(Gesto::Parado)))])
}

/// O último cochilo: olha o céu, senta com cuidado, deita, cruza as mãos na barriga e fecha os olhos sem
/// pressa.
pub fn despedir(c: &Instante) -> Jeito {
    let ceu = Jeito { quadril: vec3(0.0, -0.012, 0.0), peito: vec3(0.0, 0.0, 0.0), cabeca: vec3(-26.0, 0.0, 6.0), mao: [em(Peito, 0.02, -0.03, 0.18), SOLTA], boca: vec2(0.9, 0.08), testa: vec2(0.01, -6.0), ..base() };
    let agacha = Jeito { quadril: vec3(0.0, -0.10, 0.0), quadril_g: vec3(10.0, 0.0, 0.0), barriga: vec3(8.0, 0.0, 0.0), peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(24.0, -16.0, 0.0), mao: [em(Peito, 0.16, -0.20, 0.20), em(Raiz, 0.27, 0.12, 0.0)], pe: [pe(0.02, 0.0, 0.03), pe(0.02, 0.0, 0.03)], ..ceu };
    let senta = Jeito { cabeca: vec3(10.0, 0.0, 0.0), mao: [em(Raiz, 0.24, 0.055, -0.02), em(Raiz, 0.26, 0.055, -0.04)], boca: ceu.boca, ..sentado() };
    let reclina = Jeito { quadril: vec3(0.0, -0.130, 0.12), quadril_g: vec3(-48.0, 0.0, 0.0), barriga: vec3(6.0, 0.0, 0.0), peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(-22.0, 0.0, 0.0), mao: [em(Raiz, 0.26, 0.055, -0.16).cotovelo(1.0, 0.3, 0.0), em(Raiz, 0.27, 0.055, -0.18).cotovelo(1.0, 0.3, 0.0)], pe: [pe(0.0, 0.0, 0.385).ponta(-78.0).abre(12.0); 2], ..senta };
    let deita = Jeito {
        quadril: vec3(0.0, -0.115, 0.22),
        quadril_g: vec3(-90.0, 0.0, 0.0),
        barriga: Vec3::ZERO,
        peito: Vec3::ZERO,
        cabeca: vec3(-84.0, 0.0, 0.0),
        mao: [em(Raiz, 0.30, 0.055, 0.06).cotovelo(1.0, 0.3, 0.0); 2],
        pe: [pe(-0.01, 0.0, 0.49).ponta(-82.0).abre(12.0); 2],
        topo: vec3(-14.0, 0.0, 0.0),
        ..reclina
    };
    let uma_mao = Jeito { mao: [em(Barriga, 0.02, 0.05, 0.215), deita.mao[1]], ..deita };
    let duas = Jeito { mao: [em(Barriga, 0.02, 0.05, 0.215), em(Barriga, 0.02, 0.02, 0.255)], ..deita };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (5.0, Macio, ceu), (11.0, Reto, ceu), (16.0, Macio, agacha), (19.0, Macio, senta), (22.0, Reto, senta), (26.0, Macio, reclina), (31.0, Macio, deita), (34.0, Macio, uma_mao), (37.0, Macio, duas), (c.fim, Reto, duas)]);
    let fecha = 0.35 * sobe(c.q, 32.0, 36.0) + 0.65 * sobe(c.q, 43.0, 55.0);
    j.olho = [fecha; 2];
    // Dois respiros, o segundo mais curto; depois, sossego.
    j.ar = 0.8 * lombada(c.q, 31.0, 43.0) + 0.45 * lombada(c.q, 43.0, 57.0);
    j
}
