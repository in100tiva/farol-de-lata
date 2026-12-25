//! Serviço: quem trabalha, quem vigia e quem só finge que trabalha.
//!
//! A ferramenta fica na mão direita (osso `Item`: pegada na origem, cabo em +Y, fio em +Z) e tem 1 u: o
//! cabo passa 0,34 u para trás da pegada e a cabeça fica 0,5 u à frente dela. Os pontos no osso `Raiz`
//! são medidas do chão: dizem ao jogo onde pôr o toco, o prego e a panela.
use crate::Gesto;
use crate::corpo::{Jeito, base, em, filme, no_cabo, pe};
use crate::ritmo::Ritmo::{Arranca, Estala, Freia, Macio, Reto};
use crate::ritmo::{Instante, lombada, onda, sobe, treme};
use crate::vida::parado;
use forja::esqueleto::Osso::{Barriga, Cabeca, Item, Peito, Quadril, Raiz};
use glam::{Quat, Vec2, Vec3, vec2, vec3};

/// Machado: arranca do rolo, ergue por cima do ombro com o corpo todo, desce e fica cravado. O fio bate
/// 0,66 u acima do chão e 0,87 u à frente: no meio do rolo que está em cima do cepo. Uma vez a cada
/// três, cospe na mão antes.
pub fn cortar(c: &Instante) -> Jeito {
    // Um passo atrás do ponto, para o cabo caber entre a barriga e o cepo.
    let b = Jeito { mao: [no_cabo(-0.17).cotovelo(0.3, -0.7, 1.0), em(Raiz, 0.0, 0.0, 0.0)], pe: [pe(0.05, 0.0, -0.02), pe(0.05, 0.0, -0.17)], testa: vec2(0.0, 12.0), ..base() };
    let cravado = Jeito {
        quadril: vec3(0.0, -0.045, -0.13),
        quadril_g: vec3(18.0, 0.0, 0.0),
        barriga: vec3(12.0, 0.0, 0.0),
        peito: vec3(10.0, 0.0, 0.0),
        cabeca: vec3(14.0, -4.0, 0.0),
        // O cabo passa do lado direito da barriga.
        mao: [b.mao[0], em(Raiz, 0.127, 0.636, 0.304).cotovelo(1.0, -0.4, -0.2)],
        cabo: vec3(0.32, 0.50, 0.80),
        ..b
    };
    let puxa = Jeito { quadril: vec3(0.0, -0.070, -0.12), quadril_g: vec3(4.0, 0.0, 0.0), barriga: vec3(4.0, 0.0, 0.0), peito: vec3(8.0, -14.0, 0.0), cabeca: vec3(-4.0, -4.0, 0.0), ombros: 0.02, topo: vec3(-10.0, 0.0, 0.0), ..cravado };
    let solto = Jeito {
        quadril: vec3(-0.01, -0.02, -0.11),
        quadril_g: vec3(-4.0, -6.0, 0.0),
        barriga: vec3(-4.0, 0.0, 0.0),
        peito: vec3(6.0, -8.0, 0.0),
        cabeca: vec3(4.0, 0.0, 0.0),
        mao: [b.mao[0], em(Raiz, 0.10, 0.60, 0.26).cotovelo(1.0, -0.4, -0.2)],
        cabo: vec3(0.12, 0.85, 0.50),
        ..cravado
    };
    // Aqui o cabo passa pela direita da cabeça, que abre espaço para ele.
    let erguido = Jeito {
        quadril: vec3(0.0, 0.004, -0.05),
        quadril_g: vec3(-8.0, -8.0, 0.0),
        barriga: vec3(-10.0, -4.0, -3.0),
        peito: vec3(-8.0, -14.0, -3.0),
        cabeca: vec3(-10.0, 6.0, -10.0),
        ombros: 0.05,
        mao: [no_cabo(-0.17).cotovelo(1.0, -0.2, 0.3), em(Raiz, 0.17, 0.98, -0.02).cotovelo(1.0, 0.1, -0.2)],
        cabo: vec3(-0.25, 0.75, -0.50),
        pe: [pe(0.05, 0.0, -0.02).ponta(12.0), pe(0.05, 0.0, -0.17).ponta(18.0)],
        ar: 0.6,
        ..b
    };
    let auge = Jeito { quadril_g: vec3(-13.0, -8.0, 0.0), barriga: vec3(-13.0, -4.0, -3.0), cabeca: vec3(-18.0, 6.0, -12.0), mao: [erguido.mao[0], em(Raiz, 0.16, 0.97, -0.05).cotovelo(1.0, 0.1, -0.2)], cabo: vec3(-0.28, 0.40, -0.86), topo: vec3(-10.0, 0.0, -6.0), boca: vec2(0.8, 0.3), ..erguido };
    let golpe = Jeito { quadril: vec3(0.0, -0.090, -0.12), quadril_g: vec3(26.0, 0.0, 0.0), barriga: vec3(16.0, 0.0, 0.0), cabeca: vec3(20.0, -4.0, 0.0), topo: vec3(26.0, 0.0, 0.0), boca: vec2(1.0, 0.5), ..cravado };
    let recuo = Jeito { quadril: vec3(0.0, -0.030, -0.13), quadril_g: vec3(10.0, 0.0, 0.0), cabeca: vec3(6.0, -4.0, 0.0), topo: vec3(-16.0, 0.0, 0.0), ..cravado };
    if c.vez(3) {
        // Machado em pé no chão, ao lado: uma mão segura, a outra ganha o cuspe.
        let encosta = Jeito {
            quadril: vec3(0.0, -0.015, -0.09),
            barriga: vec3(-4.0, 0.0, 0.0),
            peito: vec3(4.0, 0.0, 0.0),
            cabeca: vec3(2.0, 10.0, 0.0),
            mao: [em(Cabeca, 0.02, 0.02, 0.27), em(Raiz, 0.29, 0.365, 0.05)],
            cabo: vec3(-0.04, 1.0, 0.03),
            boca: vec2(0.5, 0.4),
            ar: 0.8,
            ..b
        };
        let cospe = Jeito { cabeca: vec3(30.0, 10.0, 0.0), pescoco: vec3(0.0, 0.0, 0.03), boca: vec2(0.4, 0.5), olho: [1.0; 2], topo: vec3(18.0, 0.0, 0.0), ar: 0.0, ..encosta };
        let esfrega = Jeito { mao: [em(Item, 0.035, 0.06, 0.0), em(Raiz, 0.05, 0.365, 0.18)], cabo: vec3(0.0, 1.0, 0.04), cabeca: vec3(24.0, 0.0, 0.0), ..solto };
        let mut j = filme(c.q, &[(0.0, Reto, cravado), (1.0, Freia, puxa), (2.0, Estala, solto), (4.0, Macio, encosta), (5.0, Freia, cospe), (6.0, Macio, esfrega), (8.0, Reto, esfrega), (10.0, Freia, erguido), (11.5, Macio, auge), (13.0, Arranca, golpe), (14.0, Freia, recuo), (16.0, Macio, cravado), (c.fim, Reto, cravado)]);
        j.mao[0] = j.mao[0].mais(0.0, 0.05 * lombada(c.q, 5.5, 8.5) * onda(c.q, 1.5), 0.0);
        return j;
    }
    filme(c.q, &[(0.0, Reto, cravado), (2.0, Freia, puxa), (4.0, Estala, solto), (6.0, Reto, solto), (9.0, Freia, erguido), (11.5, Macio, auge), (13.0, Arranca, golpe), (14.0, Freia, recuo), (16.0, Macio, cravado), (c.fim, Reto, cravado)])
}

/// Serrote: o corpo inteiro vai e vem com a lâmina. Os dentes cortam 0,50 u acima do chão e 0,70 u à
/// frente, na tora em cima do cavalete.
pub fn serrar(c: &Instante) -> Jeito {
    // A esquerda aperta por cima da direita. O corpo fica de lado, fora do caminho do cabo.
    let firme = em(Item, 0.03, 0.0, -0.06).cotovelo(0.4, -1.0, 0.3);
    let b = Jeito { pe: [pe(0.12, 0.0, 0.08), pe(-0.04, 0.0, -0.12).abre(38.0)], cabo: vec3(0.0, -0.10, 1.0), testa: vec2(0.0, 10.0), ..base() };
    let atras = Jeito {
        quadril: vec3(0.09, -0.030, -0.08),
        quadril_g: vec3(-6.0, -14.0, 0.0),
        barriga: vec3(-2.0, 0.0, 0.0),
        peito: vec3(4.0, -18.0, 0.0),
        cabeca: vec3(12.0, -8.0, 0.0),
        mao: [firme, em(Raiz, 0.04, 0.70, 0.12).cotovelo(1.0, 0.5, -0.3)],
        ar: 0.7,
        ..b
    };
    let frente = Jeito {
        quadril: vec3(0.09, -0.055, 0.04),
        quadril_g: vec3(20.0, 8.0, 0.0),
        barriga: vec3(12.0, 0.0, 0.0),
        peito: vec3(6.0, 6.0, 0.0),
        cabeca: vec3(26.0, -8.0, 0.0),
        mao: [firme.mais(0.0, -0.06, 0.02), em(Raiz, 0.04, 0.665, 0.47)],
        pe: [pe(0.12, 0.0, 0.08), pe(-0.04, 0.0, -0.12).abre(38.0).ponta(34.0)],
        topo: vec3(-10.0, 0.0, 0.0),
        boca: vec2(0.8, 0.25),
        ..b
    };
    let mut j = filme(c.q, &[(0.0, Reto, atras), (1.0, Reto, atras), (5.5, Macio, frente), (7.0, Reto, frente), (11.0, Freia, atras), (c.fim, Reto, atras)]);
    j.topo.x += 9.0 * onda(c.q - 2.0, c.fim);
    j
}

/// Regador: jogado para trás por causa do peso, passeia com o jorro da esquerda para a direita e sacode no
/// fim de cada lado. O crivo passa 0,5 u acima do chão e 0,8 u à frente.
pub fn regar(c: &Instante) -> Jeito {
    let lado = 1.0 - 2.0 * sobe(c.q, 1.0, 14.0) + 2.0 * sobe(c.q, 19.0, 32.0);
    let sacode = lombada(c.q, 14.0, 19.0) + lombada(c.q, 32.0, 36.0);
    let tomba = 28.0 - 22.0 * sacode + 4.0 * onda(c.q, 6.0);
    let bico = Quat::from_rotation_y((36.0 * lado).to_radians()) * Quat::from_rotation_x(tomba.to_radians());
    Jeito {
        quadril: vec3(0.034 * lado, -0.022 + 0.012 * sacode, 0.03),
        quadril_g: vec3(-9.0 - 6.0 * sacode, 12.0 * lado, -5.0 * lado),
        barriga: vec3(-8.0, 10.0 * lado, 0.0),
        peito: vec3(4.0, 14.0 * lado, 3.0 * lado),
        cabeca: vec3(20.0 - 10.0 * sacode, 40.0 * lado, -8.0 * lado),
        ombros: 0.015 + 0.025 * sacode,
        mao: [em(Item, 0.0, 0.10, 0.05), em(Peito, 0.07, 0.03 + 0.05 * sacode, 0.24).cotovelo(1.0, -0.1, -0.2)],
        pe: [pe(0.04, 0.0, 0.0), pe(0.04, 0.0, 0.0)],
        cabo: bico * Vec3::Y,
        cabo_x: bico * Vec3::X,
        topo: vec3(-4.0, 0.0, 11.0 * onda(c.q + 4.0, c.fim)),
        boca: vec2(0.35, 0.3),
        ..base()
    }
}

/// Quadro em que a carga sai das mãos em [`descarregar`].
pub const SOLTA: f32 = 5.0;

/// Chega abraçado na carga, agacha para tomar impulso, joga por cima e bate a poeira das mãos.
pub fn descarregar(c: &Instante) -> Jeito {
    let segura = Jeito {
        quadril: vec3(0.0, -0.040, 0.05),
        quadril_g: vec3(-15.0, 0.0, 0.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-5.0, 0.0, 0.0),
        cabeca: vec3(8.0, 0.0, 0.0),
        // O mesmo abraço de quem carrega.
        mao: [em(Peito, 0.23, -0.14, 0.31).cotovelo(1.0, -0.5, 0.0); 2],
        pe: [pe(0.04, 0.0, 0.05), pe(0.04, 0.0, -0.07)],
        carga: Some(vec3(0.0, 0.03, 0.09)),
        boca: vec2(0.7, 0.12),
        testa: vec2(0.0, 10.0),
        ..base()
    };
    let impulso = Jeito {
        quadril: vec3(0.0, -0.095, -0.05),
        quadril_g: vec3(12.0, 0.0, 0.0),
        barriga: vec3(8.0, 0.0, 0.0),
        peito: vec3(6.0, 0.0, 0.0),
        cabeca: vec3(-4.0, 0.0, 0.0),
        mao: [em(Peito, 0.23, -0.16, 0.29).cotovelo(1.0, -0.2, -0.4); 2],
        ombros: -0.02,
        topo: vec3(16.0, 0.0, 0.0),
        olho: [0.7; 2],
        ..segura
    };
    let joga = Jeito {
        quadril: vec3(0.0, 0.010, 0.06),
        quadril_g: vec3(-4.0, 0.0, 0.0),
        barriga: vec3(-10.0, 0.0, 0.0),
        peito: vec3(-8.0, 0.0, 0.0),
        cabeca: vec3(-14.0, 0.0, 0.0),
        mao: [em(Peito, 0.22, 0.17, 0.31).cotovelo(1.0, -0.4, 0.0); 2],
        pe: [pe(0.04, 0.0, 0.05).ponta(26.0), pe(0.04, 0.0, -0.07).ponta(40.0)],
        ombros: 0.05,
        topo: vec3(-22.0, 0.0, 0.0),
        boca: vec2(1.0, 0.75),
        ..segura
    };
    let olha = Jeito { mao: [em(Peito, 0.27, 0.13, 0.27).cotovelo(1.0, -0.4, 0.0); 2], cabeca: vec3(-6.0, 0.0, 0.0), topo: vec3(10.0, 0.0, 0.0), testa: vec2(0.02, 0.0), ..joga };
    let limpa = Jeito {
        quadril: vec3(0.0, -0.012, 0.0),
        quadril_g: vec3(-5.0, 0.0, 0.0),
        barriga: vec3(-6.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(16.0, 0.0, 6.0),
        mao: [em(Peito, 0.035, -0.02, 0.27).cotovelo(1.0, -0.5, 0.0); 2],
        ombros: 0.0,
        topo: vec3(-6.0, 0.0, 0.0),
        boca: vec2(1.1, 0.15),
        testa: Vec2::ZERO,
        ..segura
    };
    let mut j = filme(c.q, &[(0.0, Reto, segura), (1.0, Reto, segura), (3.0, Freia, impulso), (4.0, Reto, impulso), (SOLTA, Arranca, joga), (7.0, Freia, olha), (8.0, Reto, olha), (9.5, Macio, limpa), (c.fim, Reto, limpa)]);
    // Uma palma raspa na outra, para cima e para baixo.
    let raspa = 0.06 * sobe(c.q, 8.5, 9.5) * treme(c.q);
    j.mao[0] = j.mao[0].mais(0.0, raspa, 0.0);
    j.mao[1] = j.mao[1].mais(0.0, -raspa, 0.0);
    j
}

/// Cavucar: enterra as duas mãos na tralha feito cachorro, acha uma coisa e joga por cima do ombro sem
/// olhar para trás.
pub fn cavucar(c: &Instante) -> Jeito {
    let b = Jeito { pe: [pe(0.055, 0.0, -0.02), pe(0.055, 0.0, -0.02)], ..base() };
    let fundo = Jeito {
        quadril: vec3(0.0, -0.045, -0.10),
        quadril_g: vec3(38.0, 0.0, 0.0),
        barriga: vec3(20.0, 0.0, 0.0),
        peito: vec3(18.0, 0.0, 0.0),
        cabeca: vec3(58.0, 0.0, 0.0),
        mao: [em(Raiz, 0.075, 0.13, 0.36).cotovelo(1.0, -0.4, 0.0); 2],
        topo: vec3(10.0, 0.0, 0.0),
        ..b
    };
    let agarra = Jeito { quadril: vec3(0.0, -0.075, -0.08), mao: [em(Raiz, 0.055, 0.09, 0.36).cotovelo(1.0, -0.4, 0.0); 2], cabeca: vec3(66.0, 0.0, 0.0), ..fundo };
    let ergue = Jeito {
        quadril: vec3(-0.02, -0.03, -0.01),
        quadril_g: vec3(2.0, -10.0, 0.0),
        barriga: vec3(-4.0, -8.0, 0.0),
        peito: vec3(4.0, -12.0, 0.0),
        cabeca: vec3(20.0, 0.0, 0.0),
        mao: [em(Peito, 0.05, 0.0, 0.25); 2],
        topo: vec3(-16.0, 0.0, 0.0),
        boca: vec2(0.6, 0.3),
        ..b
    };
    let joga = Jeito {
        quadril: vec3(0.02, 0.0, 0.03),
        quadril_g: vec3(-10.0, 16.0, 0.0),
        barriga: vec3(-10.0, 14.0, 0.0),
        peito: vec3(-10.0, 20.0, 0.0),
        cabeca: vec3(14.0, -8.0, 8.0),
        mao: [em(Cabeca, 0.30, 0.22, -0.06).cotovelo(1.0, 0.3, 0.3), em(Cabeca, -0.17, 0.27, 0.06).cotovelo(0.2, 0.5, 1.0)],
        pe: [pe(0.055, 0.0, -0.02), pe(0.055, 0.0, -0.02).ponta(24.0)],
        topo: vec3(-10.0, 0.0, 10.0),
        ombros: 0.03,
        ..b
    };
    let mut j = filme(c.q, &[(0.0, Reto, fundo), (7.0, Reto, fundo), (8.0, Arranca, agarra), (9.0, Reto, agarra), (10.5, Freia, ergue), (12.0, Arranca, joga), (13.0, Estala, joga), (c.fim, Macio, fundo)]);
    // Mãos alternadas; o traseiro balança junto.
    let cava = sobe(c.q, 0.0, 1.0) - sobe(c.q, 6.0, 7.5);
    let (s, h) = (onda(c.q, 3.5) * cava, onda(c.q + 0.9, 3.5) * cava);
    j.mao[0] = j.mao[0].mais(0.0, 0.05 * h, 0.09 * s);
    j.mao[1] = j.mao[1].mais(0.0, -0.05 * h, -0.09 * s);
    j.quadril_g.z += 8.0 * s;
    j.peito.y += 12.0 * s;
    if c.variante(2) == 1 { j.espelho() } else { j }
}

/// Colher num canteiro alto: barriga apoiada na borda, puxa até soltar, mostra o que colheu e guarda na bolsa
/// da cintura. A borda fica 0,45 u acima do chão e 0,50 u à frente; a terra, do outro lado dela, a 0,25 u.
pub fn colher(c: &Instante) -> Jeito {
    // O canteiro é o mesmo para todo mundo: aqui as medidas são as dele, não as do corpo. O baixinho fica
    // pendurado na borda, com os pés no ar.
    // O cotovelo dobra por cima da borda, para o braço não atravessar o canteiro.
    let na_terra = em(Raiz, 0.06 / c.braco, 0.28 / c.altura, 0.62 / c.braco).cotovelo(0.4, 1.0, -0.2);
    // O barrigudo e o baixinho se debruçam mais, para a mão chegar à terra.
    let deita = 20.0 + 40.0 * ((c.a.peso - 1.0).max(0.0) + (1.0 - c.tronco).max(0.0));
    let sobe = |g: f32| (deita + g).to_radians().cos();
    // Altura do quadril que deixa o ombro 0,60 u acima do chão.
    let alto = ((0.60 - c.tronco * (0.112 * sobe(0.0) + 0.136 * sobe(22.0) + 0.096 * sobe(46.0))) / c.perna - 0.28).max(0.0);
    let perto = (0.40 - 0.19 * c.a.peso) / c.perna;
    let fundo = Jeito {
        quadril: vec3(0.0, alto, perto),
        quadril_g: vec3(deita, 0.0, 0.0),
        barriga: vec3(22.0, 0.0, 0.0),
        peito: vec3(24.0, 0.0, 0.0),
        cabeca: vec3(56.0, 0.0, 0.0),
        mao: [na_terra; 2],
        pe: [pe(0.03, (alto - 0.07).max(0.0), perto - 0.06).ponta(40.0), pe(0.03, alto + 0.05, perto - 0.24).ponta(70.0)],
        cabo: vec3(0.0, 1.0, 0.1),
        pegada: 0.04,
        item: 0.0,
        topo: vec3(12.0, 0.0, 0.0),
        testa: vec2(0.0, 10.0),
        ..base()
    };
    let solto = Jeito {
        quadril: vec3(0.0, -0.030, -0.06),
        quadril_g: vec3(-14.0, 0.0, 0.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-4.0, 0.0, 0.0),
        cabeca: vec3(8.0, 0.0, 0.0),
        mao: [em(Peito, 0.055, -0.09, 0.28); 2],
        pe: [pe(0.05, 0.0, 0.05).ponta(-14.0), pe(0.05, 0.0, -0.06)],
        item: 0.75,
        topo: vec3(-18.0, 0.0, 0.0),
        boca: vec2(0.7, 0.9),
        testa: vec2(0.02, 0.0),
        ..fundo
    };
    let mostra = Jeito {
        quadril: vec3(0.02, 0.0, 0.02),
        quadril_g: vec3(-6.0, 0.0, 5.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-4.0, -8.0, 4.0),
        cabeca: vec3(-14.0, -24.0, 8.0),
        mao: [em(Quadril, 0.155, 0.06, 0.03).cotovelo(1.0, 0.5, 0.0), em(Peito, 0.30, 0.32, 0.17).cotovelo(1.0, -0.6, 0.1)],
        pe: [pe(0.03, 0.0, 0.0), pe(0.03, 0.0, 0.0)],
        topo: vec3(-8.0, 0.0, 6.0),
        boca: vec2(1.1, 0.55),
        ar: 0.6,
        ..solto
    };
    // A bolsa fica na cintura, do lado esquerdo: uma mão abre a boca dela, a outra vem por cima.
    let abre = Jeito {
        quadril_g: vec3(-2.0, -8.0, -3.0),
        peito: vec3(8.0, 14.0, 0.0),
        cabeca: vec3(30.0, 26.0, 0.0),
        mao: [em(Quadril, 0.175, 0.10, 0.10).cotovelo(1.0, 0.2, -0.6), em(Quadril, -0.10, 0.27, 0.23).cotovelo(1.0, 0.1, 0.2)],
        item: 0.6,
        boca: vec2(0.5, 0.2),
        ..mostra
    };
    let guarda = Jeito {
        quadril: vec3(0.0, -0.030, 0.0),
        cabeca: vec3(38.0, 26.0, 0.0),
        mao: [abre.mao[0], em(Quadril, -0.115, 0.09, 0.175).cotovelo(1.0, -0.1, 0.0)],
        topo: vec3(16.0, 0.0, 0.0),
        item: 0.0,
        olho: [0.6; 2],
        boca: vec2(1.0, 0.2),
        testa: Vec2::ZERO,
        ..abre
    };
    // As mãos voltam por cima da borda, não através dela.
    let volta = Jeito { mao: [em(Raiz, 0.06 / c.braco, 0.56 / c.altura, 0.50 / c.braco).cotovelo(0.4, 1.0, -0.2); 2], ..guarda.entre(&fundo, 0.5) };
    let mut j = filme(c.q, &[(0.0, Reto, fundo), (8.0, Reto, fundo), (9.0, Arranca, solto), (11.0, Reto, solto), (12.0, Freia, mostra), (15.0, Reto, mostra), (16.5, Freia, abre), (18.0, Reto, abre), (19.0, Arranca, guarda), (21.0, Reto, guarda), (22.5, Macio, volta), (c.fim, Macio, fundo)]);
    // Dois puxões antes de soltar; o pé de trás chuta junto.
    let puxa = lombada(c.q, 1.5, 4.5) + 1.3 * lombada(c.q, 4.5, 8.0);
    j.quadril.z -= 0.035 * puxa;
    j.quadril_g.x -= 9.0 * puxa;
    j.cabeca.x -= 12.0 * puxa;
    j.pe[1].p.y += 0.05 * puxa;
    // Tapinha na bolsa, e um pulinho para voltar à borda.
    j.mao[1] = j.mao[1].mais(0.0, 0.07 * lombada(c.q, 19.0, 21.0), 0.0);
    j.raiz.y += 0.06 * lombada(c.q, 21.5, c.fim);
    j
}

/// Panela: as duas mãos na concha e o corpo inteiro girando junto. A beirada da panela fica 0,42 u acima
/// do chão e o meio dela, 0,46 u à frente. Uma vez a cada quatro, prova o caldo.
pub fn mexer(c: &Instante) -> Jeito {
    let (s, k) = (onda(c.q, c.fim), onda(c.q + c.fim * 0.25, c.fim));
    let pega = vec3(-0.12 + 0.13 * s, 0.68 - 0.02 * k, 0.29 + 0.10 * k);
    let mexe = Jeito {
        quadril: vec3(0.060 * s, -0.034, -0.04 + 0.050 * k),
        quadril_g: vec3(10.0 + 8.0 * k, 0.0, -12.0 * s),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(8.0 + 7.0 * k, 12.0 * s, -7.0 * s),
        cabeca: vec3(30.0, 8.0 * s, 10.0 * s),
        mao: [no_cabo(0.13).cotovelo(1.0, 0.4, 0.3), em(Raiz, -pega.x, pega.y, pega.z).cotovelo(1.0, -0.2, -0.3)],
        pe: [pe(0.05, 0.0, 0.0), pe(0.05, 0.0, 0.0)],
        cabo: vec3(0.02 + 0.06 * s, 0.20, 0.46 + 0.05 * k) - pega,
        // O topo vem um quarto de volta atrás da cabeça.
        topo: vec3(12.0 * s, 0.0, 16.0 * k),
        boca: vec2(0.5, 0.15),
        ..base()
    };
    if !c.vez(4) {
        return mexe;
    }
    let ergue = Jeito {
        quadril: vec3(0.0, -0.015, 0.0),
        quadril_g: vec3(2.0, 0.0, 0.0),
        barriga: vec3(-2.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(10.0, 0.0, 0.0),
        pescoco: vec3(0.0, 0.0, 0.03),
        mao: [em(Barriga, 0.05, 0.02, 0.23), em(Raiz, 0.40, 0.40, 0.24)],
        cabo: vec3(0.86, 0.48, 0.15),
        cabo_x: Vec3::Z,
        boca: vec2(0.6, 0.8),
        ..mexe
    };
    let prova = Jeito { cabeca: vec3(-16.0, 0.0, 6.0), pescoco: Vec3::ZERO, cabo: vec3(0.86, 0.44, 0.24), cabo_x: vec3(-0.2, 0.5, 0.85), boca: vec2(0.6, 0.1), olho: [1.0; 2], ..ergue };
    let mut j = filme(c.q, &[(0.0, Reto, mexe), (2.0, Reto, mexe), (8.0, Macio, ergue), (10.0, Freia, prova), (18.0, Reto, prova), (22.0, Macio, mexe), (c.fim, Reto, mexe)]);
    let esfrega = lombada(c.q, 10.0, 18.0);
    j.mao[0] = j.mao[0].mais(0.03 * esfrega * onda(c.q, 4.0), 0.03 * esfrega * onda(c.q + 1.0, 4.0), 0.0);
    j
}

/// De joelhos: mãos postas, braços para o céu e testa no chão. No meio da reverência, espia para
/// ver se deu certo.
pub fn rezar(c: &Instante) -> Jeito {
    let joelhos = [pe(0.0, 0.0, -0.25).ponta(100.0).abre(4.0); 2];
    let posta = Jeito {
        quadril: vec3(0.0, -0.095, 0.0),
        quadril_g: vec3(4.0, 0.0, 0.0),
        peito: vec3(8.0, 0.0, 0.0),
        cabeca: vec3(24.0, 0.0, 0.0),
        mao: [em(Peito, 0.032, 0.02, 0.24).cotovelo(0.9, -0.8, 0.0); 2],
        pe: joelhos,
        olho: [1.0; 2],
        ..base()
    };
    let louva = Jeito {
        quadril: vec3(0.0, -0.090, 0.02),
        quadril_g: vec3(-8.0, 0.0, 0.0),
        barriga: vec3(-8.0, 0.0, 0.0),
        peito: vec3(-8.0, 0.0, 0.0),
        cabeca: vec3(-34.0, 0.0, 0.0),
        mao: [em(Peito, 0.27, 0.46, 0.06).cotovelo(1.0, 0.0, -0.2); 2],
        ombros: 0.03,
        olho: [0.0; 2],
        boca: vec2(0.8, 0.6),
        testa: vec2(0.015, -10.0),
        ..posta
    };
    let testa_no_chao = Jeito {
        quadril: vec3(0.0, -0.115, -0.09),
        quadril_g: vec3(70.0, 0.0, 0.0),
        deitado: 1.0,
        barriga: vec3(12.0, 0.0, 0.0),
        peito: vec3(6.0, 0.0, 0.0),
        cabeca: vec3(88.0, 0.0, 0.0),
        mao: [em(Raiz, 0.15, 0.05, 0.60); 2],
        topo: vec3(4.0, 0.0, 0.0),
        ..posta
    };
    let espia = Jeito { cabeca: vec3(40.0, 0.0, 0.0), pescoco: vec3(0.0, 0.03, 0.0), olho: [1.0, 0.0], topo: vec3(-8.0, 0.0, 0.0), ..testa_no_chao };
    filme(c.q, &[(0.0, Reto, posta), (6.0, Reto, posta), (11.0, Estala, louva), (17.0, Reto, louva), (20.0, Arranca, testa_no_chao), (28.0, Reto, testa_no_chao), (30.0, Freia, espia), (35.0, Reto, espia), (36.0, Freia, testa_no_chao), (40.0, Reto, testa_no_chao), (46.0, Macio, posta), (c.fim, Reto, posta)])
}

/// Costura com agulha do tamanho de uma espada: estoca o pano na outra mão e puxa a linha até onde o
/// braço alcança. Uma vez a cada três, fura o dedo.
pub fn costurar(c: &Instante) -> Jeito {
    let pano = em(Peito, 0.05, -0.12, 0.25);
    let fura = Jeito {
        quadril: vec3(0.0, -0.020, 0.0),
        quadril_g: vec3(2.0, -8.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(12.0, -8.0, 0.0),
        cabeca: vec3(34.0, 0.0, -6.0),
        pescoco: vec3(0.0, -0.01, 0.03),
        mao: [pano, em(Peito, 0.36, 0.26, 0.18).cotovelo(1.0, 0.2, -0.3)],
        cabo: vec3(0.42, -0.38, 0.05),
        testa: vec2(0.0, 8.0),
        ..base()
    };
    let espeta = Jeito { quadril_g: vec3(6.0, 4.0, 0.0), peito: vec3(14.0, 8.0, 0.0), mao: [pano, em(Peito, 0.17, 0.08, 0.24)], cabeca: vec3(40.0, 0.0, -4.0), ..fura };
    let tira = Jeito { peito: vec3(10.0, -6.0, 0.0), cabeca: vec3(24.0, -14.0, 0.0), mao: [pano, em(Peito, 0.26, 0.08, 0.28)], cabo: vec3(0.10, 0.55, 0.80), ..fura };
    let puxa = Jeito {
        quadril: vec3(-0.030, -0.012, 0.0),
        quadril_g: vec3(-4.0, -8.0, 5.0),
        barriga: vec3(-4.0, -6.0, 0.0),
        peito: vec3(2.0, -16.0, 9.0),
        cabeca: vec3(0.0, -34.0, 12.0),
        mao: [pano, em(Peito, 0.40, 0.30, 0.10).cotovelo(0.6, -1.0, -0.2)],
        cabo: vec3(-0.45, 0.85, 0.15),
        topo: vec3(0.0, 0.0, 14.0),
        testa: vec2(0.012, 0.0),
        ..base()
    };
    if c.vez(3) {
        let ai = Jeito {
            quadril: vec3(0.0, 0.0, -0.02),
            quadril_g: vec3(-8.0, 0.0, 0.0),
            peito: vec3(-4.0, 0.0, 0.0),
            cabeca: vec3(-10.0, 6.0, 0.0),
            ombros: 0.04,
            mao: [em(Peito, 0.20, 0.22, 0.24), em(Peito, 0.32, -0.12, 0.16)],
            cabo: vec3(-0.25, 0.35, 0.90),
            topo: vec3(-16.0, 0.0, 0.0),
            boca: vec2(1.0, 0.9),
            testa: vec2(0.02, -14.0),
            ..base()
        };
        let chupa = Jeito { quadril: vec3(0.0, -0.02, 0.0), cabeca: vec3(16.0, 8.0, 6.0), mao: [em(Cabeca, 0.0, 0.06, 0.21), ai.mao[1]], boca: vec2(0.4, 0.3), peito: vec3(6.0, 0.0, 0.0), ombros: 0.01, topo: Vec3::ZERO, testa: vec2(0.0, -14.0), ..ai };
        let mut j = filme(c.q, &[(0.0, Reto, fura), (2.0, Reto, fura), (3.0, Arranca, espeta), (4.0, Freia, ai), (8.0, Reto, ai), (10.0, Freia, chupa), (18.0, Reto, chupa), (23.0, Macio, fura), (c.fim, Reto, fura)]);
        j.mao[0] = j.mao[0].mais(0.05 * treme(c.q) * lombada(c.q, 3.5, 9.0), 0.0, 0.0);
        return j;
    }
    let mut j = filme(c.q, &[(0.0, Reto, fura), (2.0, Reto, fura), (3.0, Arranca, espeta), (5.0, Reto, espeta), (7.0, Macio, tira), (9.0, Estala, puxa), (15.0, Reto, puxa), (18.0, Macio, tira), (21.0, Macio, fura), (c.fim, Reto, fura)]);
    // Dois puxões para firmar o ponto.
    let firma = lombada(c.q, 10.0, 12.0) + lombada(c.q, 12.0, 14.0);
    j.mao[1] = j.mao[1].mais(-0.05 * firma, -0.06 * firma, 0.0);
    j
}

/// Martelo no prego, com vontade: o prego fica 0,30 u acima do chão e 0,78 u à frente.
pub fn construir(c: &Instante) -> Jeito {
    // A esquerda firma a tábua.
    let tabua = em(Raiz, 0.10, 0.34, 0.40);
    let b = Jeito { pe: [pe(0.05, 0.0, 0.06), pe(0.05, 0.0, -0.06)], testa: vec2(0.0, 14.0), ..base() };
    let encosta = Jeito {
        quadril: vec3(0.0, -0.040, -0.03),
        quadril_g: vec3(12.0, 0.0, 0.0),
        barriga: vec3(10.0, 0.0, 0.0),
        peito: vec3(10.0, 8.0, 0.0),
        cabeca: vec3(32.0, 0.0, 0.0),
        mao: [tabua, em(Raiz, 0.18, 0.50, 0.28)],
        cabo: vec3(0.25, 0.06, 1.0),
        ..b
    };
    let ergue = Jeito {
        quadril: vec3(0.0, -0.015, 0.0),
        quadril_g: vec3(6.0, -8.0, 0.0),
        barriga: vec3(4.0, -6.0, 0.0),
        peito: vec3(4.0, -22.0, -5.0),
        cabeca: vec3(24.0, 6.0, -6.0),
        ombros: 0.03,
        mao: [tabua, em(Raiz, 0.25, 0.92, 0.0).cotovelo(1.0, 0.0, 0.1)],
        cabo: vec3(0.0, 0.75, -0.65),
        ar: 0.5,
        ..b
    };
    let auge = Jeito { quadril: vec3(0.0, -0.005, 0.01), cabeca: vec3(18.0, 6.0, -8.0), cabo: vec3(-0.05, 0.35, -0.95), topo: vec3(-10.0, 0.0, -6.0), ..ergue };
    let bate = Jeito { quadril: vec3(0.0, -0.070, -0.03), quadril_g: vec3(18.0, 0.0, 0.0), barriga: vec3(13.0, 0.0, 0.0), cabeca: vec3(40.0, 0.0, 0.0), topo: vec3(24.0, 0.0, 0.0), boca: vec2(0.7, 0.3), ..encosta };
    let repica = Jeito { mao: [tabua, em(Raiz, 0.18, 0.56, 0.27)], cabo: vec3(0.25, 0.40, 0.9), topo: vec3(-12.0, 0.0, 0.0), ..encosta };
    filme(c.q, &[(0.0, Reto, encosta), (3.0, Freia, ergue), (4.0, Macio, auge), (5.0, Arranca, bate), (6.0, Freia, repica), (7.0, Macio, encosta), (c.fim, Reto, encosta)])
}

/// Vigia: mão em aba sobre os olhos, varrendo o horizonte aos trancos; depois confere com a luneta.
pub fn vigiar(c: &Instante) -> Jeito {
    let olha = |g: f32| Jeito {
        quadril: vec3(0.02 * g / 45.0, -0.015, 0.03),
        quadril_g: vec3(10.0, 0.18 * g, 0.0),
        barriga: vec3(4.0, 0.12 * g, 0.0),
        peito: vec3(4.0, 0.2 * g, 0.0),
        cabeca: vec3(4.0, g, 0.0),
        pescoco: vec3(0.0, 0.01, 0.045),
        mao: [em(Cabeca, 0.05, 0.225, 0.20).cotovelo(1.0, 0.1, 0.2), em(Quadril, 0.26, 0.10, 0.04).cotovelo(1.0, 0.0, -0.7)],
        cabo: vec3(-0.15, -0.35, 0.95),
        pe: [pe(0.03, 0.0, 0.05), pe(0.03, 0.0, -0.04)],
        testa: vec2(0.0, 10.0),
        ..base()
    };
    let luneta = |g: f32| {
        let mira = Quat::from_rotation_y(f32::to_radians(g));
        Jeito {
            quadril: vec3(0.0, 0.012, 0.03),
            cabeca: vec3(-2.0, g, 0.0),
            mao: [no_cabo(-0.11).cotovelo(0.4, -1.0, 0.5), em(Cabeca, 0.055, 0.15, 0.32).cotovelo(1.0, 0.0, 0.0)],
            cabo: mira * Vec3::Z,
            cabo_x: mira * Vec3::X,
            pe: [pe(0.03, 0.0, 0.05).ponta(16.0), pe(0.03, 0.0, -0.04).ponta(16.0)],
            olho: [1.0, 0.0],
            ..olha(g)
        }
    };
    let (a, m, b) = (olha(48.0), olha(4.0), olha(-46.0));
    filme(c.q, &[(0.0, Reto, a), (11.0, Reto, a), (13.0, Estala, m), (22.0, Reto, m), (24.0, Estala, b), (34.0, Reto, b), (39.0, Macio, luneta(-24.0)), (44.0, Reto, luneta(-24.0)), (58.0, Macio, luneta(26.0)), (64.0, Reto, luneta(26.0)), (69.0, Macio, a), (c.fim, Reto, a)])
}

/// Estilingue fincado no chão: agarra a bolsa do elástico lá no alto, puxa com o peso do corpo, segura
/// tremendo, solta e fica olhando onde foi parar. O osso `Item` fica entre as palmas: até a batida, a
/// bolsa vai nele.
pub fn atirar(c: &Instante) -> Jeito {
    let b = Jeito { carga: Some(Vec3::ZERO), pe: [pe(0.0, 0.0, 0.02).abre(6.0), pe(0.03, 0.0, -0.12).abre(40.0)], testa: vec2(0.0, 12.0), ..base() };
    let agarra = Jeito {
        quadril: vec3(0.0, 0.0, 0.03),
        quadril_g: vec3(8.0, 0.0, 0.0),
        barriga: vec3(2.0, 0.0, 0.0),
        peito: vec3(2.0, 0.0, 0.0),
        cabeca: vec3(-26.0, 0.0, 0.0),
        ombros: 0.05,
        mao: [em(Raiz, 0.05, 0.94, 0.29).cotovelo(1.0, -0.3, 0.0); 2],
        pe: [b.pe[0].ponta(16.0), b.pe[1].ponta(30.0)],
        ..b
    };
    let firma = Jeito { quadril: vec3(0.0, -0.025, -0.02), quadril_g: vec3(0.0, 0.0, 0.0), pe: b.pe, ..agarra };
    let estica = Jeito {
        quadril: vec3(0.0, -0.070, -0.10),
        quadril_g: vec3(-22.0, 0.0, 0.0),
        barriga: vec3(-6.0, 0.0, 0.0),
        peito: vec3(-4.0, 0.0, 0.0),
        cabeca: vec3(-14.0, 0.0, 8.0),
        ombros: 0.02,
        mao: [em(Peito, 0.05, 0.07, 0.21).cotovelo(1.0, 0.2, -0.5); 2],
        pe: [b.pe[0].ponta(-22.0), b.pe[1]],
        olho: [1.0, 0.0],
        boca: vec2(0.8, 0.12),
        ar: 0.8,
        ..b
    };
    let mais = Jeito { quadril: vec3(0.0, -0.085, -0.13), quadril_g: vec3(-28.0, 0.0, 0.0), ..estica };
    let solta = Jeito {
        quadril: vec3(0.0, -0.020, 0.03),
        quadril_g: vec3(14.0, 0.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(-14.0, 0.0, 0.0),
        ombros: 0.03,
        mao: [em(Peito, 0.38, 0.28, 0.12); 2],
        pe: [b.pe[0], b.pe[1].ponta(40.0)],
        topo: vec3(26.0, 0.0, 0.0),
        olho: [0.0; 2],
        boca: vec2(1.0, 0.9),
        testa: vec2(0.02, 0.0),
        ar: 0.0,
        ..b
    };
    let olha = Jeito { quadril: vec3(0.0, 0.0, 0.01), quadril_g: vec3(-2.0, 0.0, 0.0), cabeca: vec3(-24.0, 0.0, 0.0), mao: [em(Peito, 0.32, 0.24, 0.18); 2], topo: vec3(-14.0, 0.0, 0.0), ..solta };
    let mut j = filme(c.q, &[(0.0, Reto, agarra), (1.0, Reto, agarra), (2.0, Arranca, firma), (6.0, Freia, estica), (10.0, Reto, mais), (11.0, Arranca, solta), (13.0, Freia, olha), (c.fim, Reto, olha)]);
    let treme = treme(c.q) * lombada(c.q, 4.0, 11.0);
    j.quadril.x += 0.006 * treme;
    j.peito.z += 1.5 * treme;
    j
}

/// Corda: na ponta dos pés para agarrar lá em cima, o corpo todo pendurado nela para descer e, na volta,
/// é a corda que o leva. Ela cai 0,19 u à frente; as mãos vão de 0,95 a 0,36 u do chão e sobem a
/// 1,10 u com os pés no ar.
pub fn puxar(c: &Instante) -> Jeito {
    let alto = Jeito {
        quadril: vec3(0.0, 0.020, 0.01),
        quadril_g: vec3(-2.0, 0.0, 0.0),
        cabeca: vec3(-34.0, 0.0, 0.0),
        ombros: 0.05,
        mao: [em(Raiz, 0.0, 0.91, 0.19).cotovelo(1.0, 0.0, 0.2), em(Raiz, 0.0, 0.99, 0.19).cotovelo(1.0, 0.0, 0.2)],
        pe: [pe(0.02, 0.0, 0.0).ponta(24.0); 2],
        testa: vec2(0.01, 0.0),
        ..base()
    };
    let agarra = Jeito { quadril: vec3(0.0, -0.020, -0.01), pe: [pe(0.02, 0.0, 0.0); 2], testa: vec2(0.0, 12.0), ..alto };
    let desce = Jeito {
        quadril: vec3(0.0, -0.110, -0.09),
        quadril_g: vec3(18.0, 0.0, 0.0),
        barriga: vec3(12.0, 0.0, 0.0),
        peito: vec3(10.0, 0.0, 0.0),
        cabeca: vec3(14.0, 0.0, 0.0),
        mao: [em(Raiz, 0.0, 0.32, 0.20), em(Raiz, 0.0, 0.40, 0.20)],
        pe: [pe(0.05, 0.0, 0.0).abre(26.0); 2],
        topo: vec3(-14.0, 0.0, 0.0),
        boca: vec2(0.9, 0.3),
        testa: vec2(0.0, 14.0),
        ..base()
    };
    let fundo = Jeito { quadril: vec3(0.0, -0.125, -0.10), cabeca: vec3(26.0, 0.0, 0.0), topo: vec3(16.0, 0.0, 0.0), ..desce };
    let leva = Jeito { raiz: vec3(0.0, 0.15, 0.0), quadril_g: vec3(-12.0, 0.0, 0.0), cabeca: vec3(-14.0, 0.0, 0.0), pe: [pe(0.05, 0.04, 0.10).ponta(10.0), pe(0.05, 0.02, -0.08).ponta(56.0)], topo: vec3(16.0, 0.0, 0.0), boca: vec2(1.0, 1.0), testa: vec2(0.03, -12.0), ..alto };
    filme(c.q, &[(0.0, Reto, alto), (1.0, Arranca, agarra), (3.0, Reto, agarra), (6.0, Arranca, desce), (8.0, Freia, fundo), (9.0, Reto, fundo), (12.0, Freia, leva), (13.0, Reto, leva), (15.0, Arranca, alto), (c.fim, Reto, alto)])
}

/// Finge que trabalha: assobia olhando para o céu, levanta o martelo sem pressa e ele para no ar, sempre
/// mais de 0,65 u acima do chão. Uma vez a cada três, confere se tem alguém olhando.
pub fn fingir(c: &Instante) -> Jeito {
    let para = Jeito {
        quadril: vec3(0.034, -0.014, 0.02),
        quadril_g: vec3(-7.0, 0.0, 6.0),
        barriga: vec3(-8.0, 0.0, -5.0),
        peito: vec3(0.0, 2.0, -7.0),
        cabeca: vec3(-18.0, 42.0, -12.0),
        mao: [em(Quadril, 0.155, 0.06, 0.02).cotovelo(1.0, 0.1, -0.5), em(Raiz, 0.25, 0.60, 0.25)],
        // Pé direito cruzado atrás, na pontinha: quem trabalha não fica assim.
        pe: [pe(0.0, 0.0, 0.0), pe(-0.12, 0.0, 0.05).ponta(58.0).abre(-8.0)],
        cabo: vec3(0.06, 0.45, 0.89),
        boca: vec2(0.38, 0.4),
        testa: vec2(0.02, -4.0),
        ..base()
    };
    let ergue = Jeito { quadril_g: vec3(-10.0, 0.0, 6.0), peito: vec3(-4.0, -14.0, -5.0), ombros: 0.015, mao: [para.mao[0], em(Raiz, 0.29, 0.74, 0.10).cotovelo(1.0, -0.4, -0.2)], cabo: vec3(-0.12, 0.90, -0.42), ..para };
    if c.vez(3) {
        let confere = |g: f32| Jeito { cabeca: vec3(2.0, g, 0.0), pescoco: vec3(0.0, 0.02, 0.02), ombros: 0.035, peito: vec3(0.0, g * 0.2, -4.0), topo: vec3(0.0, 0.0, g * 0.16), boca: vec2(0.8, 0.05), testa: vec2(0.03, -6.0), ..para };
        let mut j = filme(c.q, &[(0.0, Reto, para), (1.5, Estala, confere(78.0)), (5.0, Reto, confere(78.0)), (6.5, Estala, confere(-78.0)), (10.0, Reto, confere(-78.0)), (c.fim, Macio, para)]);
        j.topo.x += 6.0 * treme(c.q) * lombada(c.q, 1.0, 11.0);
        return j;
    }
    let quica = Jeito { mao: [para.mao[0], em(Raiz, 0.25, 0.63, 0.23)], cabo: vec3(0.03, 0.68, 0.73), ..para };
    let mut j = filme(c.q, &[(0.0, Reto, para), (1.0, Reto, para), (6.0, Macio, ergue), (7.0, Reto, ergue), (9.0, Arranca, para), (10.0, Freia, quica), (c.fim, Macio, para)]);
    // A cabeça marca o compasso da musiquinha.
    j.cabeca.z += 9.0 * onda(c.q, c.fim * 0.5);
    j.topo.z += 12.0 * onda(c.q, c.fim * 0.5);
    j
}

/// Estica o braço e aperta: botão, alavanca, maçaneta, tampa de baú. O ponto fica 0,58 u acima do chão,
/// 0,45 u à frente e um pouco à direita; ele cede 0,03 u.
pub fn interagir(c: &Instante) -> Jeito {
    let b = base();
    let ponto = |z: f32| em(Raiz, 0.05, 0.58, z).cotovelo(0.9, -0.8, 0.0);
    let arma = Jeito {
        quadril: vec3(-0.01, -0.022, -0.03),
        quadril_g: vec3(-3.0, -10.0, 0.0),
        peito: vec3(4.0, -18.0, 0.0),
        cabeca: vec3(10.0, -4.0, 0.0),
        ombros: 0.015,
        mao: [b.mao[0], em(Peito, 0.20, -0.01, 0.15).cotovelo(1.0, -0.5, -0.7)],
        testa: vec2(0.012, 0.0),
        ..b
    };
    let aperta = Jeito {
        quadril: vec3(0.0, -0.024, 0.045),
        quadril_g: vec3(12.0, 10.0, 0.0),
        barriga: vec3(2.0, 0.0, 0.0),
        peito: vec3(6.0, 16.0, 0.0),
        cabeca: vec3(14.0, -4.0, 0.0),
        ombros: 0.0,
        mao: [b.mao[0].mais(0.03, 0.03, -0.10), ponto(0.45)],
        pe: [b.pe[0], b.pe[1].ponta(26.0)],
        testa: vec2(0.0, 8.0),
        ..arma
    };
    let afunda = Jeito { quadril: vec3(0.0, -0.028, 0.055), quadril_g: vec3(15.0, 11.0, 0.0), mao: [aperta.mao[0], ponto(0.48)], topo: vec3(12.0, 0.0, 0.0), ..aperta };
    let recolhe = Jeito { mao: [b.mao[0], em(Peito, 0.22, -0.08, 0.20)], pe: b.pe, cabeca: vec3(4.0, 0.0, 0.0), testa: vec2(0.012, 0.0), ..b };
    filme(c.q, &[(0.0, Reto, b), (2.5, Freia, arma), (3.0, Reto, arma), (5.0, Arranca, aperta), (6.0, Freia, afunda), (7.5, Reto, afunda), (9.0, Macio, recolhe), (c.fim, Macio, parado(&c.no_comeco(Gesto::Parado)))])
}
