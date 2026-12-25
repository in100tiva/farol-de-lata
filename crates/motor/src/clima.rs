//! Luz e clima. Um `Dia` é uma lista de chaves por hora, e o jogo pede qualquer hora; há também climas fixos.
//! Para escrever um clima, parta de um destes e troque só o que muda: `Clima { nuvens: 0.9, ..ABERTO }`.
use glam::Vec3;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Clima {
    /// Direção para o sol (ou lua).
    pub sol: Vec3,
    pub sol_cor: Vec3,
    /// Quanto a sombra amolece longe de quem a faz.
    pub maciez: f32,
    /// Força das manchas de luz entre as folhas.
    pub folhagem: f32,
    /// Luz que vem de cima e luz rebatida do chão.
    pub ceu: Vec3,
    pub chao: Vec3,
    pub noite: f32,
    pub neblina: Vec3,
    /// Densidade com a distância, começo e fim do anel fechado, altura, opacidade máxima.
    pub neblina_dist: f32,
    pub neblina_de: f32,
    pub neblina_ate: f32,
    pub neblina_alt: f32,
    pub neblina_max: f32,
    pub halo: Vec3,
    pub raios: f32,
    pub exposicao: f32,
    pub contraste: f32,
    pub saturacao: f32,
    pub vinheta: f32,
    /// Cor para onde puxam as sombras (0,5 = neutro) e quanto.
    pub sombra_cor: Vec3,
    pub sombra_forca: f32,
    pub luz_cor: Vec3,
    pub estouro: f32,
    /// 0 = atrás de tudo só há neblina; 1 = céu de verdade, com sol ou lua, nuvens e, de noite, estrelas.
    pub ceu_aberto: f32,
    /// Cor do alto do céu aberto. No horizonte ele tem a cor da neblina: o mundo some nele sem emenda.
    pub zenite: Vec3,
    /// Quanto do céu aberto as nuvens cobrem, 0..1. A sombra delas anda pelo chão.
    pub nuvens: f32,
    pub agua_rasa: Vec3,
    pub agua_funda: Vec3,
    /// Altura das ondas de mar e lago, do vale à crista, em u. Perto de 1 a crista começa a quebrar.
    pub onda: f32,
    /// Quanto da cor fica onde nem lâmpada nem facho chega: 1 = toda, 0 = cinza. Para jogo em que a luz devolve a cor.
    pub cor_no_escuro: f32,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Mata fechada em dia claro.
pub const BASE: Clima = Clima {
    sol: Vec3::Y,
    sol_cor: v(6.4, 4.75, 2.85),
    maciez: 1.0,
    folhagem: 0.78,
    // Sombra azulada e sol quente: é a diferença entre os dois que dá relevo à cena.
    ceu: v(0.48, 0.61, 0.84),
    chao: v(0.23, 0.17, 0.10),
    noite: 0.0,
    neblina: v(2.15, 2.02, 1.70),
    neblina_dist: 0.0002,
    neblina_de: 20.0,
    neblina_ate: 43.0,
    neblina_alt: 7.0,
    neblina_max: 0.97,
    halo: v(2.7, 2.2, 1.45),
    raios: 0.065,
    exposicao: 1.38,
    contraste: 1.45,
    saturacao: 1.30,
    vinheta: 0.19,
    sombra_cor: v(0.45, 0.49, 0.58),
    sombra_forca: 0.13,
    luz_cor: v(0.60, 0.52, 0.40),
    estouro: 0.07,
    ceu_aberto: 0.0,
    zenite: v(0.10, 0.26, 0.72),
    nuvens: 0.4,
    // Resina de maquete: âmbar no raso, verde-garrafa no fundo.
    agua_rasa: v(0.070, 0.066, 0.030),
    agua_funda: v(0.010, 0.036, 0.034),
    onda: 0.3,
    cor_no_escuro: 1.0,
};

/// Um dia inteiro. Entre duas chaves (hora, clima) o clima é interpolado, e a última emenda na primeira.
///
/// ```
/// use glam::vec3;
/// use motor::clima::*;
///
/// const MORMACO: Clima = Clima { neblina: vec3(1.55, 1.60, 1.05), neblina_dist: 0.022, zenite: vec3(0.42, 0.60, 0.50), nuvens: 0.8, ..ABERTO };
/// const APAGADO: Clima = Clima { sol_cor: vec3(0.10, 0.10, 0.20), neblina_dist: 0.022, ..NOITE_ABERTA };
/// const PANTANO: Dia = Dia {
///     chaves: &[(5.0, APAGADO), (8.0, MORMACO), (16.0, MORMACO), (19.0, APAGADO), (21.0, NOITE_ABERTA)],
///     sol: |h| if (5.0..19.0).contains(&h) { no_ceu(-90.0 + (h - 5.0) * 13.0, 38.0) } else { no_ceu(158.0, 22.0) },
/// };
/// assert!(PANTANO.em(12.0).sol_cor.x > 50.0 * PANTANO.em(19.0).sol_cor.x);
/// ```
#[derive(Clone, Copy)]
pub struct Dia {
    pub chaves: &'static [(f32, Clima)],
    /// Onde está o sol a cada hora; de noite, a lua. Só pode trocar um pelo outro com `sol_cor` quase apagada.
    pub sol: fn(f32) -> Vec3,
}

impl Dia {
    /// Clima de uma hora qualquer, 0..24.
    pub fn em(&self, h: f32) -> Clima {
        let h = h.rem_euclid(24.0);
        let k = self.chaves.iter().position(|c| c.0 > h).unwrap_or(0);
        let (a, b) = (&self.chaves[k.checked_sub(1).unwrap_or(self.chaves.len() - 1)], &self.chaves[k]);
        let t = (h - a.0).rem_euclid(24.0) / (b.0 - a.0).rem_euclid(24.0);
        Clima { sol: (self.sol)(h), ..a.1.misturar(&b.1, t * t * (3.0 - 2.0 * t)) }
    }
}

/// Clareira no meio da mata, com neblina fechando em volta.
pub const FLORESTA: Dia = Dia { chaves: &CHAVES_DA_FLORESTA, sol: sol_da_floresta };
const CHAVES_DA_FLORESTA: [(f32, Clima); 11] = [
    (4.2, NOITE_ALTA),
    (5.0, Clima { sol_cor: v(0.10, 0.10, 0.20), ..NOITE_ALTA }),
    (5.4, Clima { sol_cor: v(6.6, 3.5, 1.6), neblina: v(2.45, 1.65, 1.28), noite: 0.28, ..AURORA }),
    (6.2, AURORA),
    (7.5, Clima { sol_cor: v(7.0, 4.7, 2.55), neblina: v(2.4, 2.0, 1.55), neblina_de: 18.0, raios: 0.10, ..BASE }),
    (11.0, BASE),
    (15.0, Clima { sol_cor: v(6.7, 4.6, 2.55), ..BASE }),
    (
        17.2,
        Clima {
            sol_cor: v(8.0, 4.15, 1.70),
            ceu: v(0.43, 0.50, 0.82),
            neblina: v(2.45, 1.55, 0.92),
            halo: v(3.2, 1.75, 0.80),
            raios: 0.075,
            exposicao: 1.45,
            contraste: 1.52,
            sombra_cor: v(0.43, 0.46, 0.63),
            sombra_forca: 0.18,
            ..BASE
        },
    ),
    (
        18.6,
        Clima {
            sol_cor: v(2.7, 0.98, 0.55),
            ceu: v(0.27, 0.28, 0.50),
            chao: v(0.11, 0.075, 0.075),
            neblina: v(0.72, 0.38, 0.40),
            halo: v(1.70, 0.62, 0.42),
            raios: 0.10,
            noite: 0.55,
            exposicao: 1.30,
            contraste: 1.36,
            saturacao: 1.26,
            vinheta: 0.28,
            sombra_cor: v(0.46, 0.42, 0.64),
            sombra_forca: 0.20,
            estouro: 0.09,
            ..BASE
        },
    ),
    (19.6, Clima { sol_cor: v(0.10, 0.10, 0.20), ..NOITE_ALTA }),
    (20.6, NOITE_ALTA),
];

/// Sol rasante cor de pêssego, sombra fria e neblina acesa por trás das árvores.
pub const AURORA: Clima = Clima {
    sol_cor: v(8.2, 4.55, 2.10),
    ceu: v(0.47, 0.59, 0.93),
    chao: v(0.20, 0.15, 0.10),
    neblina: v(2.60, 1.85, 1.45),
    neblina_de: 17.0,
    neblina_ate: 42.0,
    halo: v(3.0, 1.9, 1.1),
    raios: 0.10,
    noite: 0.10,
    exposicao: 1.65,
    saturacao: 1.35,
    sombra_cor: v(0.43, 0.47, 0.63),
    sombra_forca: 0.18,
    ..BASE
};
pub const NOITE_ALTA: Clima = Clima {
    // Lua forte o bastante para achar alguém longe das luzes.
    sol_cor: v(0.41, 0.60, 1.00),
    maciez: 1.6,
    folhagem: 0.70,
    ceu: v(0.092, 0.150, 0.268),
    chao: v(0.040, 0.048, 0.072),
    noite: 1.0,
    neblina: v(0.040, 0.075, 0.130),
    neblina_dist: 0.0025,
    neblina_de: 17.0,
    neblina_ate: 38.0,
    halo: v(0.20, 0.32, 0.52),
    raios: 0.16,
    exposicao: 1.55,
    contraste: 1.20,
    saturacao: 1.18,
    vinheta: 0.36,
    sombra_cor: v(0.40, 0.48, 0.63),
    sombra_forca: 0.20,
    luz_cor: v(0.66, 0.52, 0.36),
    estouro: 0.12,
    ..BASE
};

/// Campo, praia e alto-mar: céu de verdade e horizonte limpo.
pub const CAMPO: Dia = Dia { chaves: &CHAVES_DO_CAMPO, sol: sol_do_campo };
const CHAVES_DO_CAMPO: [(f32, Clima); 9] = [
    (4.0, NOITE_ABERTA),
    (5.0, Clima { sol_cor: v(0.10, 0.10, 0.20), ..NOITE_ABERTA }),
    (
        5.8,
        Clima {
            sol_cor: v(6.2, 3.5, 1.9),
            ceu: v(0.42, 0.52, 0.86),
            neblina: v(1.85, 1.28, 1.05),
            zenite: v(0.16, 0.30, 0.72),
            halo: v(2.8, 1.7, 1.0),
            exposicao: 1.45,
            sombra_forca: 0.18,
            ..ABERTO
        },
    ),
    (8.0, ABERTO),
    (15.5, ABERTO),
    (
        17.6,
        Clima {
            sol_cor: v(7.4, 4.1, 1.8),
            ceu: v(0.44, 0.52, 0.84),
            neblina: v(1.95, 1.30, 0.86),
            zenite: v(0.17, 0.31, 0.72),
            halo: v(3.2, 1.7, 0.80),
            exposicao: 1.35,
            sombra_cor: v(0.43, 0.46, 0.63),
            sombra_forca: 0.18,
            ..ABERTO
        },
    ),
    (
        18.5,
        Clima {
            sol_cor: v(2.9, 1.05, 0.45),
            ceu: v(0.26, 0.27, 0.50),
            chao: v(0.11, 0.08, 0.08),
            neblina: v(1.05, 0.46, 0.34),
            zenite: v(0.065, 0.095, 0.30),
            halo: v(2.4, 0.80, 0.34),
            noite: 0.55,
            exposicao: 1.40,
            sombra_cor: v(0.46, 0.42, 0.64),
            sombra_forca: 0.20,
            ..ABERTO
        },
    ),
    (19.0, Clima { sol_cor: v(0.10, 0.10, 0.20), ..NOITE_ABERTA }),
    (20.0, NOITE_ABERTA),
];
/// Manhã alta com nuvens soltas.
pub const ABERTO: Clima = Clima {
    sol_cor: v(6.0, 5.2, 3.9),
    folhagem: 0.0,
    ceu: v(0.46, 0.64, 1.00),
    chao: v(0.24, 0.21, 0.13),
    neblina: v(0.95, 1.22, 1.52),
    neblina_dist: 0.0012,
    neblina_de: 110.0,
    neblina_ate: 360.0,
    neblina_alt: 40.0,
    neblina_max: 1.0,
    halo: v(2.2, 2.0, 1.6),
    raios: 0.0,
    exposicao: 1.12,
    contraste: 1.42,
    saturacao: 1.28,
    vinheta: 0.10,
    ceu_aberto: 1.0,
    zenite: v(0.13, 0.36, 1.00),
    nuvens: 0.45,
    agua_rasa: v(0.06, 0.30, 0.30),
    agua_funda: v(0.004, 0.045, 0.085),
    onda: 0.5,
    ..BASE
};
pub const NOITE_ABERTA: Clima = Clima {
    sol_cor: v(0.41, 0.60, 1.00),
    maciez: 1.6,
    ceu: v(0.085, 0.140, 0.260),
    chao: v(0.040, 0.048, 0.072),
    noite: 1.0,
    neblina: v(0.050, 0.090, 0.160),
    zenite: v(0.007, 0.016, 0.046),
    nuvens: 0.35,
    halo: v(0.16, 0.26, 0.42),
    exposicao: 1.60,
    contraste: 1.22,
    vinheta: 0.24,
    sombra_cor: v(0.40, 0.48, 0.63),
    sombra_forca: 0.20,
    luz_cor: v(0.66, 0.52, 0.36),
    estouro: 0.12,
    ..ABERTO
};

/// O dia do campo com pó no ar, céu limpo e a areia rebatendo luz quente.
pub const DESERTO: Dia = Dia {
    chaves: &{
        let mut c = CHAVES_DO_CAMPO;
        let mut k = 0;
        while k < c.len() {
            let d = c[k].1;
            let chao = vezes(d.chao, v(1.9, 1.5, 1.2));
            c[k].1 = Clima { chao, neblina: vezes(d.neblina, v(1.45, 1.02, 0.66)), zenite: vezes(d.zenite, v(1.5, 1.05, 0.80)), nuvens: 0.06, neblina_dist: 0.0022, exposicao: d.exposicao * 0.86, ..d };
            k += 1;
        }
        c
    },
    sol: sol_do_campo,
};
/// O dia do campo com sol pálido, céu fechado e a neve clareando as sombras de azul.
pub const NEVE: Dia = Dia {
    chaves: &{
        let mut c = CHAVES_DO_CAMPO;
        let mut k = 0;
        while k < c.len() {
            let d = c[k].1;
            let (chao, ceu) = (vezes(d.chao, v(1.6, 2.2, 4.0)), vezes(d.ceu, v(1.0, 1.0, 1.05)));
            c[k].1 = Clima { chao, ceu, sol_cor: vezes(d.sol_cor, v(0.95, 0.96, 1.05)), neblina: vezes(d.neblina, v(1.12, 1.08, 1.05)), nuvens: 0.52, neblina_dist: 0.0030, exposicao: d.exposicao * 0.95, ..d };
            k += 1;
        }
        c
    },
    sol: sol_do_campo,
};
const fn vezes(a: Vec3, b: Vec3) -> Vec3 {
    v(a.x * b.x, a.y * b.y, a.z * b.z)
}

/// Debaixo da terra: nem céu nem sol, só as lâmpadas da cena e um fio de luz para não ficar preto.
pub const MASMORRA: Clima = Clima {
    sol_cor: Vec3::ZERO,
    folhagem: 0.0,
    ceu: v(0.030, 0.038, 0.060),
    chao: v(0.020, 0.018, 0.020),
    noite: 1.0,
    neblina: v(0.008, 0.010, 0.016),
    neblina_dist: 0.018,
    neblina_de: 40.0,
    neblina_ate: 60.0,
    neblina_alt: 50.0,
    neblina_max: 1.0,
    halo: Vec3::ZERO,
    raios: 0.0,
    exposicao: 1.60,
    contraste: 1.25,
    saturacao: 1.15,
    vinheta: 0.34,
    estouro: 0.12,
    ..BASE
};
/// Mar grosso de noite, com a lua atrás das nuvens.
pub const TEMPESTADE: Clima = Clima {
    sol: v(0.300, 0.400, -0.866),
    sol_cor: v(0.60, 0.80, 1.05),
    ceu: v(0.110, 0.160, 0.225),
    neblina: v(0.060, 0.092, 0.125),
    neblina_dist: 0.005,
    zenite: v(0.016, 0.027, 0.042),
    nuvens: 1.0,
    agua_rasa: v(0.05, 0.14, 0.13),
    agua_funda: v(0.006, 0.022, 0.028),
    onda: 3.0,
    ..NOITE_ABERTA
};
/// O mar do Farol de Lata: laca preta em noite fechada, que só se vê no reflexo. A lua é um fio frio por trás da cena,
/// para a crista da onda se ler, e a névoa fecha o mundo onde o facho acaba.
pub const LACA: Clima = Clima {
    sol: v(-0.230, 0.500, -0.835),
    sol_cor: v(0.056, 0.067, 0.083),
    ceu: v(0.093, 0.112, 0.147),
    chao: v(0.012, 0.014, 0.020),
    neblina: v(0.0130, 0.0203, 0.0331),
    neblina_dist: 0.003,
    neblina_de: 29.0,
    neblina_ate: 52.0,
    halo: v(0.05, 0.08, 0.13),
    zenite: v(0.005, 0.007, 0.011),
    nuvens: 0.8,
    agua_rasa: v(0.090, 0.092, 0.050),
    agua_funda: v(0.0037, 0.0037, 0.0037),
    onda: 0.45,
    cor_no_escuro: 0.06,
    ..NOITE_ABERTA
};

impl Clima {
    pub fn misturar(&self, o: &Clima, t: f32) -> Clima {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let c = |a: Vec3, b: Vec3| a.lerp(b, t);
        Clima {
            sol: c(self.sol, o.sol).normalize_or(Vec3::Y),
            sol_cor: c(self.sol_cor, o.sol_cor),
            maciez: f(self.maciez, o.maciez),
            folhagem: f(self.folhagem, o.folhagem),
            ceu: c(self.ceu, o.ceu),
            chao: c(self.chao, o.chao),
            noite: f(self.noite, o.noite),
            neblina: c(self.neblina, o.neblina),
            neblina_dist: f(self.neblina_dist, o.neblina_dist),
            neblina_de: f(self.neblina_de, o.neblina_de),
            neblina_ate: f(self.neblina_ate, o.neblina_ate),
            neblina_alt: f(self.neblina_alt, o.neblina_alt),
            neblina_max: f(self.neblina_max, o.neblina_max),
            halo: c(self.halo, o.halo),
            raios: f(self.raios, o.raios),
            exposicao: f(self.exposicao, o.exposicao),
            contraste: f(self.contraste, o.contraste),
            saturacao: f(self.saturacao, o.saturacao),
            vinheta: f(self.vinheta, o.vinheta),
            sombra_cor: c(self.sombra_cor, o.sombra_cor),
            sombra_forca: f(self.sombra_forca, o.sombra_forca),
            luz_cor: c(self.luz_cor, o.luz_cor),
            estouro: f(self.estouro, o.estouro),
            ceu_aberto: f(self.ceu_aberto, o.ceu_aberto),
            zenite: c(self.zenite, o.zenite),
            nuvens: f(self.nuvens, o.nuvens),
            agua_rasa: c(self.agua_rasa, o.agua_rasa),
            agua_funda: c(self.agua_funda, o.agua_funda),
            onda: f(self.onda, o.onda),
            cor_no_escuro: f(self.cor_no_escuro, o.cor_no_escuro),
        }
    }

    /// Luz de estúdio dos retratos da interface. É fixa: a do mundo pode mudar sem mexer neles.
    pub fn estudio() -> Clima {
        Clima {
            sol: no_ceu(-123.6, 39.0),
            sol_cor: v(4.6, 3.55, 2.30),
            ceu: v(0.50, 0.58, 0.68),
            neblina: v(0.74, 0.73, 0.63),
            exposicao: 1.12,
            contraste: 1.30,
            saturacao: 1.22,
            sombra_cor: v(0.46, 0.50, 0.56),
            sombra_forca: 0.10,
            ..BASE
        }
    }

    /// A mata em uma hora do dia, 0..24.
    pub fn da_hora(h: f32) -> Clima {
        FLORESTA.em(h)
    }
}

/// O sol nasce à esquerda da câmera padrão e ali fica até o meio da tarde, acendendo a frente das coisas.
/// Depois corre para trás da cena e se põe contra a câmera, com a sombra comprida vindo para cá. Nunca sobe
/// muito: árvore alta com sol a pino vira sombra chapada. A lua fica parada.
fn sol_da_floresta(h: f32) -> Vec3 {
    let (azimute, altura) = if (5.0..19.6).contains(&h) {
        let t = (h - 5.0) / 14.6;
        (-62.0 - 150.0 * t.powf(4.5), 14.0 + 34.0 * (PI * t).sin().powf(1.15))
    } else {
        (-128.0, 33.0)
    };
    no_ceu(azimute, altura)
}
/// Nasce atrás da câmera padrão, à esquerda, e se põe na frente dela. A lua fica parada no fundo, à direita.
fn sol_do_campo(h: f32) -> Vec3 {
    let t = (h - 5.0) / 14.0;
    if (0.0..1.0).contains(&t) { no_ceu(-40.0 - 140.0 * t, 6.0 + 48.0 * (PI * t).sin()) } else { no_ceu(158.0, 22.0) }
}
/// Direção no céu, em graus. Azimute 0 é o lado da câmera padrão (+z), 90 a direita dela (+x) e 180 o fundo.
pub fn no_ceu(azimute: f32, altura: f32) -> Vec3 {
    let (a, e) = (azimute.to_radians(), altura.to_radians());
    Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_dia_nao_da_salto() {
        for dia in [FLORESTA, CAMPO, DESERTO, NEVE] {
            let mut ant = dia.em(0.0);
            for k in 1..=2400 {
                let h = k as f32 / 100.0;
                let c = dia.em(h);
                assert!((c.sol.length() - 1.0).abs() < 1e-3 && c.sol.y > 0.1);
                // A luz direta pode mudar de lugar (sol vira lua) só quando está quase apagada.
                let salto = c.sol.distance(ant.sol) * c.sol_cor.max_element();
                assert!(salto < 0.45, "salto de luz às {h}: {salto}");
                assert!((c.ceu - ant.ceu).length() < 0.04 && (c.sol_cor - ant.sol_cor).length() < 0.35, "cor pulou às {h}");
                ant = c;
            }
        }
    }
}
