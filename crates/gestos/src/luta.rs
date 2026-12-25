//! Luta: espada, escudo, arco e cajado; apanhar, morrer e rolar para longe. O golpe pega sempre na batida.
//!
//! A espada, o arco e o cajado vão no osso `Item`. O escudo vai no osso `MaoE`, no ponto
//! `forja::esqueleto::palma`, com a frente em +Z.
use crate::Gesto;
use crate::corpo::{Jeito, base, em, filme, pe};
use crate::ritmo::Ritmo::{Arranca, Estala, Freia, Macio, Reto};
use crate::ritmo::{Instante, QPS, lombada, treme};
use crate::vida::parado;
use forja::esqueleto::Osso::{Barriga, Cabeca, Item, Peito, Raiz};
use glam::{Vec2, Vec3, vec2, vec3};

/// Corte de espada: torce o corpo para longe, segura um instante e solta tudo de uma vez. O fio passa pela
/// frente na batida e só para do outro lado. Volta par corta da direita para a esquerda; ímpar, ao contrário.
pub fn golpear(c: &Instante) -> Jeito {
    let b = Jeito { quadril: vec3(0.0, -0.045, 0.0), quadril_g: vec3(6.0, 0.0, 0.0), pe: [pe(0.045, 0.0, 0.09).abre(8.0), pe(0.05, 0.0, -0.09).abre(38.0)], testa: vec2(0.0, 16.0), ..base() };
    // `cabo` é para onde a lâmina aponta; `cabo_x`, o que deixa o fio na frente do movimento.
    let na_direita = Jeito {
        quadril_g: vec3(6.0, -10.0, 0.0),
        peito: vec3(6.0, -18.0, 0.0),
        cabeca: vec3(4.0, 0.0, 0.0),
        mao: [em(Peito, 0.27, -0.10, 0.17), em(Peito, 0.33, -0.08, 0.16).cotovelo(1.0, -0.5, -0.6)],
        cabo: vec3(-0.42, 0.62, 0.66),
        ..b
    };
    let na_esquerda = Jeito {
        quadril_g: vec3(6.0, 10.0, 0.0),
        peito: vec3(6.0, 20.0, 0.0),
        cabeca: vec3(4.0, 0.0, 0.0),
        mao: [em(Peito, 0.32, -0.16, 0.00), em(Peito, -0.04, -0.05, 0.27).cotovelo(1.0, -0.4, 0.2)],
        cabo: vec3(0.62, 0.55, 0.56),
        ..b
    };
    let volta = c.volta % 2 == 1;
    let (arma, corta, passa) = if !volta {
        let arma = Jeito {
            quadril: vec3(-0.02, -0.040, -0.040),
            quadril_g: vec3(-2.0, -18.0, 0.0),
            barriga: vec3(-6.0, -10.0, 0.0),
            peito: vec3(-4.0, -28.0, -4.0),
            cabeca: vec3(4.0, 8.0, 0.0),
            ombros: 0.02,
            mao: [em(Peito, 0.12, 0.05, 0.30).cotovelo(1.0, -0.6, 0.0), em(Peito, 0.31, 0.31, -0.09).cotovelo(1.0, 0.0, -0.3)],
            cabo: vec3(-0.10, 0.62, -0.78),
            cabo_x: vec3(0.45, 1.0, 0.2),
            topo: vec3(0.0, 0.0, -8.0),
            ar: 0.7,
            ..b
        };
        let corta = Jeito {
            quadril: vec3(0.02, -0.078, 0.050),
            quadril_g: vec3(14.0, 12.0, 0.0),
            barriga: vec3(6.0, 4.0, 0.0),
            peito: vec3(8.0, 10.0, 0.0),
            cabeca: vec3(10.0, 0.0, 0.0),
            mao: [em(Peito, 0.36, -0.02, -0.06).cotovelo(0.6, -0.3, -1.0), em(Peito, 0.10, 0.00, 0.36).cotovelo(1.0, -0.4, 0.0)],
            pe: [b.pe[0], b.pe[1].ponta(30.0)],
            cabo: vec3(0.05, -0.10, 1.0),
            cabo_x: vec3(0.45, 1.0, 0.0),
            topo: vec3(-10.0, 0.0, 12.0),
            boca: vec2(1.0, 0.7),
            ..b
        };
        let passa = Jeito {
            quadril_g: vec3(12.0, 22.0, 0.0),
            peito: vec3(8.0, 34.0, 0.0),
            cabeca: vec3(8.0, 6.0, 0.0),
            mao: [em(Peito, 0.36, 0.02, -0.12).cotovelo(0.6, -0.3, -1.0), em(Peito, -0.17, -0.12, 0.25).cotovelo(1.0, -0.2, 0.4)],
            cabo: vec3(0.97, -0.22, -0.10),
            topo: vec3(4.0, 0.0, -14.0),
            boca: vec2(0.9, 0.35),
            ..corta
        };
        (arma, corta, passa)
    } else {
        let arma = Jeito {
            quadril: vec3(0.02, -0.040, -0.025),
            quadril_g: vec3(0.0, 20.0, 0.0),
            barriga: vec3(-2.0, 12.0, 0.0),
            peito: vec3(0.0, 32.0, 4.0),
            cabeca: vec3(6.0, -4.0, 0.0),
            ombros: 0.02,
            mao: [em(Peito, 0.33, -0.14, -0.04), em(Peito, -0.17, 0.20, 0.21).cotovelo(1.0, 0.1, 0.3)],
            cabo: vec3(0.58, 0.60, -0.55),
            cabo_x: vec3(0.25, -1.0, 0.0),
            topo: vec3(0.0, 0.0, 8.0),
            ar: 0.7,
            ..b
        };
        let corta = Jeito {
            quadril: vec3(-0.01, -0.075, 0.050),
            quadril_g: vec3(14.0, -4.0, 0.0),
            barriga: vec3(6.0, -2.0, 0.0),
            peito: vec3(8.0, -4.0, 0.0),
            cabeca: vec3(10.0, 0.0, 0.0),
            mao: [em(Peito, 0.34, -0.06, -0.04).cotovelo(0.6, -0.3, -1.0), em(Peito, 0.09, 0.02, 0.37).cotovelo(1.0, -0.3, 0.0)],
            cabo: vec3(0.0, 0.0, 1.0),
            cabo_x: vec3(0.25, -1.0, 0.0),
            topo: vec3(-10.0, 0.0, -12.0),
            boca: vec2(1.0, 0.7),
            ..b
        };
        let passa = Jeito {
            quadril_g: vec3(8.0, -18.0, 0.0),
            peito: vec3(2.0, -32.0, 0.0),
            cabeca: vec3(6.0, -4.0, 0.0),
            mao: [em(Peito, 0.33, 0.02, 0.02), em(Peito, 0.44, 0.04, 0.10).cotovelo(0.6, -0.5, -1.0)],
            cabo: vec3(-0.96, 0.10, -0.10),
            topo: vec3(4.0, 0.0, 14.0),
            boca: vec2(0.9, 0.35),
            ..corta
        };
        (arma, corta, passa)
    };
    let (ini, fim) = if volta { (na_esquerda, na_direita) } else { (na_direita, na_esquerda) };
    filme(c.q, &[(0.0, Reto, ini), (2.5, Freia, arma), (3.5, Reto, arma), (5.0, Arranca, corta), (6.5, Freia, passa), (7.5, Reto, passa), (c.fim, Macio, fim)])
}

/// Estocada: recolhe a espada à altura da cintura, já apontada, e avança o pé direito com o braço. Pé e ponta
/// chegam juntos.
pub fn estocar(c: &Instante) -> Jeito {
    let guarda = Jeito {
        quadril: vec3(0.0, -0.050, -0.01),
        quadril_g: vec3(4.0, -14.0, 0.0),
        peito: vec3(6.0, -12.0, 0.0),
        cabeca: vec3(4.0, 0.0, 0.0),
        mao: [em(Peito, 0.33, 0.02, -0.02).cotovelo(0.8, -0.8, -0.5), em(Peito, 0.20, -0.09, 0.24).cotovelo(1.0, -0.7, -0.6)],
        pe: [pe(0.05, 0.0, -0.09).abre(48.0), pe(0.02, 0.0, 0.07).abre(4.0)],
        cabo: vec3(0.10, 0.16, 1.0),
        testa: vec2(0.0, 14.0),
        ..base()
    };
    let recolhe = Jeito {
        quadril: vec3(0.0, -0.058, -0.075),
        quadril_g: vec3(2.0, -24.0, 0.0),
        barriga: vec3(2.0, -8.0, 0.0),
        peito: vec3(4.0, -26.0, 0.0),
        cabeca: vec3(6.0, 0.0, 0.0),
        mao: [em(Peito, 0.24, 0.02, 0.24), em(Peito, 0.25, -0.13, -0.06).cotovelo(0.5, -0.1, -1.0)],
        pe: [guarda.pe[0], guarda.pe[1].ponta(-14.0)],
        cabo: vec3(0.10, 0.05, 1.0),
        ar: 0.6,
        ..guarda
    };
    let estoca = Jeito {
        quadril: vec3(0.0, -0.092, 0.085),
        quadril_g: vec3(12.0, 4.0, 0.0),
        barriga: vec3(6.0, 6.0, 0.0),
        peito: vec3(8.0, 28.0, 0.0),
        cabeca: vec3(8.0, 0.0, 0.0),
        pescoco: vec3(0.0, 0.0, 0.02),
        mao: [em(Peito, 0.36, 0.06, -0.14).cotovelo(0.6, -0.2, -1.0), em(Peito, 0.13, 0.10, 0.48).cotovelo(0.8, -0.8, 0.0)],
        pe: [guarda.pe[0].ponta(34.0), pe(0.02, 0.0, 0.24).abre(4.0)],
        cabo: vec3(0.02, -0.03, 1.0),
        topo: vec3(-14.0, 0.0, 0.0),
        boca: vec2(1.0, 0.7),
        ar: 0.0,
        ..guarda
    };
    let segura = Jeito { quadril: vec3(0.0, -0.096, 0.092), topo: vec3(12.0, 0.0, 0.0), boca: vec2(0.8, 0.25), ..estoca };
    let mut j = filme(c.q, &[(0.0, Reto, guarda), (3.0, Freia, recolhe), (4.0, Reto, recolhe), (5.0, Arranca, estoca), (6.0, Freia, segura), (7.0, Reto, segura), (9.0, Macio, guarda), (c.fim, Reto, guarda)]);
    j.pe[1].p.y += 0.045 * lombada(c.q, 4.0, 5.0) + 0.035 * lombada(c.q, 7.0, 9.0);
    j
}

/// Ergue o escudo, firma os pés e aguenta: na batida a pancada empurra o corpo todo para trás. Termina em
/// guarda, pronto para a próxima.
pub fn bloquear(c: &Instante) -> Jeito {
    let pes = [pe(0.035, 0.0, 0.08).abre(6.0), pe(0.05, 0.0, -0.11).abre(40.0)];
    let guarda = Jeito {
        quadril: vec3(0.0, -0.062, -0.01),
        quadril_g: vec3(10.0, -14.0, 0.0),
        barriga: vec3(6.0, 0.0, 0.0),
        peito: vec3(8.0, -10.0, 0.0),
        cabeca: vec3(12.0, 0.0, -6.0),
        pescoco: vec3(0.0, -0.03, 0.0),
        ombros: 0.02,
        mao: [em(Peito, 0.04, 0.05, 0.30).cotovelo(0.5, -1.0, -0.5), em(Peito, 0.33, -0.13, -0.05).cotovelo(0.7, 0.0, -1.0)],
        escudo: vec3(0.08, 0.06, 1.0),
        pe: pes,
        cabo: vec3(-0.20, 0.45, 0.85),
        testa: vec2(0.0, 18.0),
        ..base()
    };
    let puxa = Jeito { quadril: vec3(0.0, -0.040, -0.02), quadril_g: vec3(2.0, -6.0, 0.0), peito: vec3(10.0, 0.0, 0.0), mao: [em(Peito, 0.16, -0.08, 0.24), em(Peito, 0.30, -0.12, 0.08)], escudo: vec3(0.35, 0.2, 0.8) * 0.7, ..guarda };
    let tranco = Jeito {
        quadril: vec3(0.0, -0.085, -0.055),
        quadril_g: vec3(2.0, -20.0, 0.0),
        barriga: vec3(12.0, 0.0, 0.0),
        peito: vec3(6.0, -14.0, 0.0),
        cabeca: vec3(24.0, 0.0, -8.0),
        pescoco: vec3(0.0, -0.05, -0.02),
        ombros: 0.05,
        mao: [em(Peito, 0.05, 0.05, 0.22).cotovelo(0.4, -1.0, -0.6), em(Peito, 0.36, -0.06, -0.06).cotovelo(0.7, 0.0, -1.0)],
        escudo: vec3(0.05, 0.20, 1.0),
        topo: vec3(22.0, 0.0, 0.0),
        olho: [1.0; 2],
        boca: vec2(1.1, 0.25),
        ..guarda
    };
    let cede = Jeito { quadril: vec3(0.0, -0.092, -0.075), topo: vec3(-12.0, 0.0, 0.0), ..tranco };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (1.5, Freia, puxa), (3.5, Estala, guarda), (5.5, Reto, guarda), (6.0, Arranca, tranco), (7.5, Freia, cede), (8.0, Reto, cede), (10.5, Macio, guarda), (c.fim, Reto, guarda)]);
    j.pe[1].p.y += 0.035 * lombada(c.q, 0.0, 1.5);
    j.pe[0].p.y += 0.035 * lombada(c.q, 1.5, 3.5);
    j
}

/// Arco: busca a flecha nas costas, encaixa, estica de lado com a corda até o queixo, segura tremendo e
/// solta. Até a batida, a flecha vai da palma direita ao arco.
pub fn disparar(c: &Instante) -> Jeito {
    // De lado para o alvo: o ombro esquerdo aponta para a frente.
    let b = Jeito { canhota: true, quadril: vec3(0.0, -0.022, 0.0), pe: [pe(0.0, 0.0, 0.10).abre(-14.0), pe(0.02, 0.0, -0.09).abre(66.0)], testa: vec2(0.0, 8.0), ..base() };
    let baixo = Jeito {
        quadril_g: vec3(-2.0, -30.0, 0.0),
        peito: vec3(6.0, -14.0, 0.0),
        cabeca: vec3(4.0, 0.0, 0.0),
        mao: [em(Peito, 0.30, -0.14, 0.24).cotovelo(0.8, -0.6, -0.5), em(Peito, 0.25, -0.26, 0.08)],
        cabo: vec3(-0.50, 0.75, 0.30),
        ..b
    };
    let aljava = Jeito { peito: vec3(-2.0, -6.0, 6.0), cabeca: vec3(6.0, -14.0, 8.0), ombros: 0.01, mao: [em(Peito, 0.26, -0.08, 0.28).cotovelo(0.8, -0.6, -0.5), em(Peito, 0.155, 0.23, -0.17).cotovelo(1.0, 0.6, 0.0)], ..baixo };
    let encaixa = Jeito {
        quadril_g: vec3(-2.0, -36.0, 0.0),
        barriga: vec3(-4.0, -4.0, 0.0),
        peito: vec3(6.0, -16.0, 0.0),
        cabeca: vec3(16.0, 0.0, 0.0),
        mao: [em(Peito, 0.25, -0.02, 0.34).cotovelo(0.8, -0.7, -0.3), em(Item, 0.0, 0.0, -0.13).cotovelo(1.0, -0.4, -0.2)],
        cabo: vec3(-0.45, 0.88, 0.10),
        ..b
    };
    let puxa = Jeito {
        quadril_g: vec3(-4.0, -46.0, 0.0),
        barriga: vec3(-6.0, -10.0, 0.0),
        peito: vec3(-4.0, -26.0, 0.0),
        cabeca: vec3(-2.0, 4.0, -6.0),
        // O braço do arco estica até onde der.
        mao: [em(Peito, 0.62, 0.13, 0.06).cotovelo(0.0, -1.0, -0.4), em(Cabeca, 0.115, 0.055, 0.145).cotovelo(1.0, 0.35, 0.0)],
        cabo: vec3(-0.12, 1.0, 0.03),
        olho: [0.0, 0.8],
        ar: 0.9,
        ..b
    };
    let mira = Jeito { mao: [puxa.mao[0], em(Cabeca, 0.125, 0.06, 0.125).cotovelo(1.0, 0.4, 0.0)], ..puxa };
    let solta = Jeito {
        peito: vec3(-6.0, -34.0, 0.0),
        cabeca: vec3(-4.0, 4.0, 0.0),
        mao: [puxa.mao[0], em(Cabeca, 0.21, 0.09, -0.02).cotovelo(1.0, 0.2, -0.2)],
        cabo: vec3(-0.05, 0.94, 0.34),
        topo: vec3(-12.0, 0.0, 6.0),
        olho: [0.0; 2],
        boca: vec2(0.7, 0.3),
        ar: 0.3,
        ..puxa
    };
    let olha = Jeito { cabeca: vec3(-6.0, 4.0, 4.0), cabo: vec3(-0.10, 0.97, 0.20), topo: Vec3::ZERO, testa: vec2(0.015, 0.0), ar: 0.0, ..solta };
    let mut j = filme(c.q, &[(0.0, Reto, baixo), (3.0, Macio, aljava), (4.0, Reto, aljava), (6.5, Macio, encaixa), (7.0, Reto, encaixa), (10.0, Freia, puxa), (12.9, Reto, mira), (13.0, Reto, solta), (14.5, Freia, olha), (16.5, Reto, olha), (c.fim, Macio, baixo)]);
    // O braço cansa enquanto a mira não sai.
    j.peito.x += 0.7 * treme(c.q) * lombada(c.q, 9.5, 12.95);
    j
}

/// Feitiço: encolhe juntando força no peito, cresce na ponta dos pés com o cajado no alto e, na batida, joga
/// o corpo e as duas mãos para a frente. O cajado parado apoia no chão, com a pegada a 0,46 u dele.
pub fn conjurar(c: &Instante) -> Jeito {
    let b = Jeito { quadril: vec3(0.0, -0.020, 0.0), pe: [pe(0.04, 0.0, 0.07).abre(10.0), pe(0.05, 0.0, -0.08).abre(34.0)], ..base() };
    let guarda = Jeito { quadril_g: vec3(0.0, -8.0, 0.0), cabeca: vec3(4.0, 0.0, 0.0), mao: [em(Peito, 0.27, -0.20, 0.14), em(Raiz, 0.27, 0.46, 0.13).cotovelo(1.0, -0.6, -0.5)], cabo: vec3(0.0, 1.0, 0.06), testa: vec2(0.0, 6.0), ..b };
    let junta = Jeito {
        quadril: vec3(0.0, -0.085, -0.035),
        quadril_g: vec3(14.0, -14.0, 0.0),
        barriga: vec3(14.0, 0.0, 0.0),
        peito: vec3(12.0, -8.0, 0.0),
        cabeca: vec3(30.0, 0.0, 0.0),
        ombros: 0.02,
        mao: [em(Peito, 0.045, 0.02, 0.25).cotovelo(1.0, -0.4, 0.0), em(Peito, 0.12, -0.04, 0.25).cotovelo(1.0, -0.5, 0.0)],
        cabo: vec3(0.28, 0.94, 0.12),
        olho: [1.0; 2],
        topo: vec3(12.0, 0.0, 0.0),
        testa: vec2(0.0, 18.0),
        ..b
    };
    let ergue = Jeito {
        quadril: vec3(0.0, 0.010, -0.015),
        quadril_g: vec3(-8.0, -6.0, 0.0),
        barriga: vec3(-10.0, 0.0, 0.0),
        peito: vec3(-10.0, -6.0, 0.0),
        cabeca: vec3(-22.0, 0.0, 0.0),
        ombros: 0.05,
        mao: [em(Peito, 0.36, 0.36, 0.08).cotovelo(1.0, -0.2, 0.0), em(Peito, 0.25, 0.42, 0.10).cotovelo(1.0, 0.0, 0.0)],
        pe: [b.pe[0].ponta(18.0), b.pe[1].ponta(26.0)],
        cabo: vec3(0.12, 0.97, -0.20),
        topo: vec3(-16.0, 0.0, 0.0),
        boca: vec2(0.9, 0.8),
        testa: vec2(0.02, 10.0),
        ar: 1.0,
        ..b
    };
    let auge = Jeito { quadril: vec3(0.0, 0.014, -0.030), quadril_g: vec3(-12.0, -8.0, 0.0), cabo: vec3(0.10, 0.90, -0.42), ..ergue };
    let solta = Jeito {
        quadril: vec3(0.0, -0.070, 0.060),
        quadril_g: vec3(16.0, 6.0, 0.0),
        barriga: vec3(8.0, 0.0, 0.0),
        peito: vec3(10.0, 4.0, 0.0),
        cabeca: vec3(6.0, 0.0, 0.0),
        ombros: 0.0,
        mao: [em(Peito, 0.14, 0.10, 0.40).cotovelo(1.0, -0.5, 0.0), em(Peito, 0.14, 0.08, 0.34).cotovelo(1.0, -0.5, -0.1)],
        pe: [b.pe[0], b.pe[1].ponta(34.0)],
        cabo: vec3(0.04, 0.50, 0.87),
        topo: vec3(-28.0, 0.0, 0.0),
        boca: vec2(1.1, 1.0),
        testa: vec2(0.0, 16.0),
        ar: 0.0,
        ..b
    };
    let segura = Jeito { quadril: vec3(0.0, -0.060, 0.035), quadril_g: vec3(10.0, 4.0, 0.0), cabo: vec3(0.04, 0.62, 0.78), topo: vec3(8.0, 0.0, 0.0), boca: vec2(0.9, 0.35), ..solta };
    let mut j = filme(c.q, &[(0.0, Reto, guarda), (3.0, Freia, junta), (5.0, Reto, junta), (8.0, Freia, ergue), (10.0, Reto, auge), (11.0, Arranca, solta), (12.5, Freia, segura), (14.5, Reto, segura), (c.fim, Macio, guarda)]);
    // A força passa pelos braços: tremem junto do peito e no alto.
    let forca = treme(c.q) * (0.006 * lombada(c.q, 2.5, 6.0) + 0.010 * lombada(c.q, 7.0, 11.0));
    j.mao = [j.mao[0].mais(forca, 0.0, 0.0), j.mao[1].mais(-forca, 0.0, 0.0)];
    j
}

/// Leva a pancada: a cabeça estala para trás, os braços vão para a frente e um pé procura apoio; dobra-se
/// sobre a dor e volta a ficar de pé.
pub fn ferido(c: &Instante) -> Jeito {
    let bate = Jeito {
        quadril: vec3(0.0, -0.030, -0.055),
        quadril_g: vec3(-12.0, 10.0, 3.0),
        barriga: vec3(10.0, 6.0, 0.0),
        peito: vec3(-6.0, 18.0, 6.0),
        cabeca: vec3(-24.0, -14.0, 12.0),
        ombros: 0.04,
        mao: [em(Peito, 0.33, 0.06, 0.28), em(Peito, 0.40, 0.16, 0.14)],
        pe: [pe(0.02, 0.0, 0.0).ponta(-16.0), pe(0.03, 0.02, -0.08).ponta(20.0)],
        topo: vec3(24.0, 0.0, 0.0),
        olho: [1.0; 2],
        boca: vec2(1.1, 1.0),
        testa: vec2(0.01, 16.0),
        ..base()
    };
    let recua = Jeito { quadril: vec3(0.0, -0.045, -0.090), quadril_g: vec3(-16.0, 14.0, 4.0), cabeca: vec3(-14.0, -8.0, 8.0), pe: [pe(0.02, 0.0, 0.0).ponta(-24.0), pe(0.03, 0.0, -0.13)], topo: vec3(-18.0, 0.0, 0.0), ..bate };
    let encolhe = Jeito {
        quadril: vec3(0.0, -0.055, -0.060),
        quadril_g: vec3(12.0, 4.0, 0.0),
        barriga: vec3(16.0, 0.0, 0.0),
        peito: vec3(12.0, 0.0, 0.0),
        cabeca: vec3(24.0, 0.0, 6.0),
        ombros: 0.02,
        mao: [em(Barriga, 0.0, 0.03, 0.235), em(Peito, 0.26, -0.20, 0.18)],
        pe: [pe(0.02, 0.0, 0.0), pe(0.03, 0.0, -0.13)],
        topo: vec3(10.0, 0.0, 0.0),
        olho: [0.7; 2],
        boca: vec2(0.8, 0.2),
        ..bate
    };
    let de_pe = parado(&c.no_comeco(Gesto::Parado));
    // O gesto sai espelhado para metade das pessoas; a pose em que ele termina, não.
    let de_pe = if c.canhoto() { de_pe.espelho() } else { de_pe };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (1.0, Freia, bate), (2.5, Freia, recua), (4.5, Macio, encolhe), (5.0, Reto, encolhe), (c.fim, Macio, de_pe)]);
    j.pe[1].p.y += 0.03 * lombada(c.q, 5.5, c.fim);
    if c.canhoto() { j.espelho() } else { j }
}

/// Leva o último golpe e cai de vez: metade cambaleia e tomba de costas, metade dobra os joelhos e vai de cara.
/// O corpo bate no chão na batida, quica uma vez e fica.
pub fn morrer(c: &Instante) -> Jeito {
    let leva = Jeito {
        quadril: vec3(0.0, -0.030, -0.050),
        quadril_g: vec3(-12.0, 8.0, 0.0),
        barriga: vec3(8.0, 0.0, 0.0),
        peito: vec3(-8.0, 12.0, 4.0),
        cabeca: vec3(-26.0, -8.0, 10.0),
        ombros: 0.05,
        mao: [em(Peito, 0.36, 0.14, 0.24), em(Peito, 0.40, 0.20, 0.14)],
        pe: [pe(0.02, 0.0, 0.0), pe(0.03, 0.0, -0.09)],
        topo: vec3(22.0, 0.0, 0.0),
        boca: vec2(1.1, 1.1),
        testa: vec2(0.03, -14.0),
        ..base()
    };
    if c.canhoto() {
        let joelhos = Jeito {
            quadril: vec3(0.0, -0.095, 0.10),
            quadril_g: vec3(2.0, 0.0, 0.0),
            barriga: vec3(4.0, 0.0, 0.0),
            peito: vec3(10.0, 0.0, 0.0),
            cabeca: vec3(20.0, 0.0, 8.0),
            ombros: -0.02,
            mao: [em(Peito, 0.22, -0.30, 0.08); 2],
            pe: [pe(0.0, 0.0, -0.15).ponta(100.0).abre(6.0); 2],
            topo: vec3(16.0, 0.0, 0.0),
            olho: [0.6; 2],
            boca: vec2(0.7, 0.4),
            testa: vec2(0.02, -12.0),
            ..base()
        };
        let balanca = Jeito { quadril: vec3(0.0, -0.090, 0.10), quadril_g: vec3(-6.0, 0.0, 3.0), peito: vec3(4.0, 0.0, 4.0), cabeca: vec3(-14.0, 0.0, -8.0), olho: [1.0; 2], topo: vec3(-8.0, 0.0, 0.0), ..joelhos };
        let cai = Jeito {
            quadril: vec3(0.0, -0.115, -0.02),
            quadril_g: vec3(90.0, 0.0, 0.0),
            deitado: 1.0,
            barriga: Vec3::ZERO,
            peito: vec3(-4.0, 0.0, 0.0),
            cabeca: vec3(88.0, 0.0, 58.0),
            mao: [em(Peito, 0.33, 0.30, 0.09).cotovelo(1.0, 0.0, -0.3), em(Peito, 0.28, -0.26, 0.10).cotovelo(1.0, 0.0, -0.3)],
            pe: [pe(0.03, 0.01, -0.32).ponta(84.0).abre(10.0), pe(0.06, 0.01, -0.29).ponta(80.0).abre(22.0)],
            topo: vec3(20.0, 0.0, 0.0),
            boca: vec2(0.8, 0.35),
            ..balanca
        };
        let quica = Jeito { quadril: vec3(0.0, -0.095, -0.02), pe: [pe(0.03, 0.07, -0.31).ponta(100.0).abre(10.0), pe(0.06, 0.05, -0.28).ponta(94.0).abre(22.0)], topo: vec3(-10.0, 0.0, 0.0), ..cai };
        let jaz = Jeito { topo: Vec3::ZERO, boca: vec2(0.7, 0.25), ..cai };
        return filme(c.q, &[(0.0, Reto, base()), (1.5, Freia, leva), (5.0, Arranca, joelhos), (6.0, Reto, joelhos), (8.5, Macio, balanca), (9.0, Reto, balanca), (12.0, Arranca, cai), (13.5, Freia, quica), (15.0, Arranca, jaz), (c.fim, Reto, jaz)]);
    }
    let cambaleia = Jeito {
        quadril: vec3(0.02, -0.050, -0.070),
        quadril_g: vec3(-4.0, 0.0, 6.0),
        barriga: vec3(6.0, 0.0, 0.0),
        peito: vec3(12.0, -6.0, -8.0),
        cabeca: vec3(18.0, 0.0, -14.0),
        ombros: -0.02,
        mao: [em(Peito, 0.26, -0.24, 0.12), em(Barriga, 0.0, 0.03, 0.235)],
        pe: [pe(0.03, 0.0, -0.10).abre(20.0), pe(0.04, 0.0, -0.09).abre(20.0)],
        topo: vec3(12.0, 0.0, 0.0),
        olho: [0.6; 2],
        ..leva
    };
    let tomba = Jeito {
        quadril: vec3(0.0, -0.020, -0.120),
        quadril_g: vec3(-26.0, 0.0, 0.0),
        barriga: vec3(-4.0, 0.0, 0.0),
        peito: vec3(-4.0, 0.0, 0.0),
        cabeca: vec3(-30.0, 0.0, 6.0),
        mao: [em(Peito, 0.40, 0.14, 0.16), em(Peito, 0.38, 0.22, 0.12)],
        pe: [pe(0.03, 0.0, -0.10).ponta(-22.0).abre(20.0), pe(0.04, 0.0, -0.09).ponta(-22.0).abre(20.0)],
        topo: vec3(10.0, 0.0, 0.0),
        olho: [1.0; 2],
        ..cambaleia
    };
    let cai = Jeito {
        quadril: vec3(0.0, -0.115, 0.10),
        quadril_g: vec3(-90.0, 0.0, 0.0),
        deitado: 1.0,
        barriga: Vec3::ZERO,
        peito: Vec3::ZERO,
        cabeca: vec3(-82.0, 0.0, 4.0),
        mao: [em(Peito, 0.44, 0.16, -0.06).cotovelo(1.0, 0.0, 0.2), em(Peito, 0.40, -0.14, -0.06).cotovelo(1.0, 0.0, 0.2)],
        pe: [pe(0.06, 0.12, 0.26).ponta(-60.0).abre(26.0), pe(0.05, 0.08, 0.30).ponta(-66.0).abre(26.0)],
        topo: vec3(14.0, 0.0, 0.0),
        boca: vec2(0.8, 0.6),
        ..tomba
    };
    let quica = Jeito { quadril: vec3(0.0, -0.092, 0.10), cabeca: vec3(-92.0, 0.0, 8.0), pe: [pe(0.07, 0.03, 0.27).ponta(-66.0).abre(32.0), pe(0.06, 0.06, 0.30).ponta(-66.0).abre(30.0)], ..cai };
    let jaz = Jeito {
        cabeca: vec3(-88.0, 0.0, 34.0),
        mao: [em(Peito, 0.42, 0.18, -0.11).cotovelo(1.0, 0.0, 0.2), em(Peito, 0.36, -0.20, -0.11).cotovelo(1.0, 0.0, 0.2)],
        pe: [pe(0.11, 0.0, 0.255).ponta(-70.0).abre(46.0), pe(0.05, 0.0, 0.30).ponta(-74.0).abre(34.0)],
        topo: Vec3::ZERO,
        boca: vec2(0.7, 0.25),
        testa: Vec2::ZERO,
        ..cai
    };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (1.5, Freia, leva), (5.0, Macio, cambaleia), (6.0, Reto, cambaleia), (8.5, Macio, tomba), (12.0, Arranca, cai), (13.5, Freia, quica), (15.0, Arranca, jaz), (c.fim, Reto, jaz)]);
    j.pe[0].p.y += 0.03 * lombada(c.q, 2.5, 5.0);
    j
}

/// Chão que a cambalhota cobre, em u, no boneco e em qualquer outro.
pub const ROLAR: f32 = 1.40;

/// Cambalhota de fuga: mergulha, encosta mãos e nuca na batida, passa por cima de si mesmo encolhido e sai
/// agachado. Os pés ficam onde estão enquanto o corpo sai e enquanto ele chega.
pub fn rolar(c: &Instante) -> Jeito {
    let andou = crate::rolado(c.q / QPS);
    let (atras, adiante) = (-andou / c.perna, (ROLAR - andou) / c.perna);
    let mergulha = Jeito {
        quadril: vec3(0.0, -0.060, 0.02),
        quadril_g: vec3(44.0, 0.0, 0.0),
        barriga: vec3(24.0, 0.0, 0.0),
        peito: vec3(16.0, 0.0, 0.0),
        cabeca: vec3(74.0, 0.0, 0.0),
        mao: [em(Raiz, 0.17, 0.05, 0.46).cotovelo(1.0, -0.3, 0.0); 2],
        pe: [pe(0.02, 0.0, atras.max(-0.22)).ponta(36.0), pe(0.02, 0.0, atras.max(-0.22)).ponta(44.0)],
        olho: [0.5; 2],
        ..base()
    };
    let bola = Jeito {
        quadril: vec3(0.0, -0.030, -0.06),
        quadril_g: vec3(30.0, 0.0, 0.0),
        barriga: vec3(36.0, 0.0, 0.0),
        peito: vec3(30.0, 0.0, 0.0),
        cabeca: vec3(118.0, 0.0, 0.0),
        pescoco: vec3(0.0, -0.04, 0.0),
        mao: [em(Peito, 0.16, -0.17, 0.27).cotovelo(1.0, -0.2, 0.0); 2],
        pe: [pe(0.02, 0.10, 0.10).ponta(16.0); 2],
        olho: [1.0; 2],
        topo: vec3(20.0, 0.0, 0.0),
        ..mergulha
    };
    let sai = Jeito {
        quadril: vec3(0.0, -0.105, 0.0),
        quadril_g: vec3(24.0, 0.0, 0.0),
        barriga: vec3(16.0, 0.0, 0.0),
        peito: vec3(12.0, 0.0, 0.0),
        cabeca: vec3(12.0, 0.0, 0.0),
        pescoco: Vec3::ZERO,
        mao: [em(Peito, 0.30, -0.10, 0.20), em(Peito, 0.28, -0.14, 0.18)],
        pe: [pe(0.03, 0.0, adiante.min(0.20)); 2],
        olho: [0.0; 2],
        topo: vec3(-12.0, 0.0, 0.0),
        testa: vec2(0.0, 12.0),
        ..mergulha
    };
    let de_pe = Jeito { pe: [pe(0.012, 0.0, adiante); 2], ..base() };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (2.0, Freia, mergulha), (3.5, Reto, bola), (6.5, Reto, bola), (7.5, Reto, sai), (8.0, Reto, sai), (c.fim, Macio, de_pe)]);
    j.rola = 360.0 * ((c.q - 2.0) / 5.5).clamp(0.0, 1.0);
    // Com a volta completa, girar 360 é o mesmo que não girar.
    j.rola %= 360.0;
    j
}
