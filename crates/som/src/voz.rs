//! As vozes: um aparelho de fala (pulso da garganta, sopro, boca e nariz) e uma língua inventada com o jeito de
//! falar do português: força na penúltima sílaba e finais apagados.
use crate::base::{Dado, Filtro, Polo, degrau, mistura};
use crate::{Humor, Voz};

// Vogais do português: F1, F2 e F3 de um adulto, em hertz. Cabeça menor sobe tudo.
pub const VA: [f32; 3] = [720.0, 1320.0, 2500.0];
pub const VE_ABERTO: [f32; 3] = [540.0, 1830.0, 2550.0];
pub const VE: [f32; 3] = [390.0, 2030.0, 2650.0];
pub const VI: [f32; 3] = [290.0, 2250.0, 3000.0];
pub const VO_ABERTO: [f32; 3] = [550.0, 920.0, 2500.0];
pub const VO: [f32; 3] = [400.0, 800.0, 2450.0];
pub const VU: [f32; 3] = [310.0, 740.0, 2350.0];
/// O "a" apagado do fim das palavras.
pub const VA_FRACO: [f32; 3] = [560.0, 1400.0, 2500.0];

/// Quantas amostras a boca segura cada posição.
pub const GOLE: usize = 16;

/// O que a garganta e a boca fazem num instante.
#[derive(Clone, Copy)]
pub struct Boca {
    pub f0: f32,
    pub voz: f32,
    pub sopro: f32,
    /// Chiado de consoante e onde ele fica, em hertz.
    pub chiado: f32,
    pub chiado_hz: f32,
    /// Formantes, antes da escala da cabeça.
    pub f: [f32; 3],
    /// 0 = pela boca, 1 = boca fechada, som pelo nariz.
    pub nariz: f32,
    pub aspereza: f32,
}

impl Default for Boca {
    fn default() -> Self {
        Boca { f0: 200.0, voz: 0.0, sopro: 0.0, chiado: 0.0, chiado_hz: 3000.0, f: VA, nariz: 0.0, aspereza: 0.1 }
    }
}

/// Entre duas vogais.
pub fn entre_vogais(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| mistura(a[i], b[i], t))
}

/// Pulso da garganta e sopro, passando pelas ressonâncias da boca e do nariz.
#[derive(Clone)]
pub struct Garganta {
    fs: f32,
    /// Tamanho da cabeça ao contrário: 1.0 = adulto, 1.5 = bicho miúdo.
    escala: f32,
    n: u32,
    fase: f32,
    ciclo: f32,
    forca: f32,
    fraco: bool,
    /// Onde a boca está agora: ela persegue o pedido, porque carne não dá salto.
    f: [f32; 3],
    voz: f32,
    sopro: f32,
    fechada: f32,
    boca: [Filtro; 4],
    nariz: Filtro,
    atrito: Filtro,
    queda: Polo,
    ar: Polo,
    brilho: Polo,
    grave: Polo,
    d: Dado,
}

impl Garganta {
    pub fn nova(escala: f32, semente: u64, fs: f32) -> Self {
        Garganta {
            fs,
            escala,
            n: 0,
            fase: 0.0,
            ciclo: 1.0,
            forca: 1.0,
            fraco: false,
            f: [0.0; 3],
            voz: 0.0,
            sopro: 0.0,
            fechada: 0.0,
            boca: [Filtro::novo(3700.0 * escala, 9.0, fs); 4],
            nariz: Filtro::novo(280.0 * escala, 2.5, fs),
            atrito: Filtro::novo(3000.0, 1.5, fs),
            queda: Polo::novo(4800.0, fs),
            ar: Polo::novo(900.0, fs),
            brilho: Polo::novo(1500.0, fs),
            grave: Polo::novo(75.0, fs),
            d: Dado::novo(semente),
        }
    }

    /// Soma em `saida` o que a garganta solta enquanto a boca fica parada em `b`.
    pub fn soar(&mut self, b: &Boca, saida: &mut [f32]) {
        // A boca é lenta perto da taxa de amostras: os filtros se ajustam um gole sim, outro não.
        if self.n & 1 == 0 {
            if self.n == 0 {
                self.f = b.f;
            }
            for (i, largura) in [110.0, 100.0, 140.0].into_iter().enumerate() {
                // Voz aguda abre mais a boca: sem isso a nota passa por cima do primeiro formante e some.
                let alvo = if i == 0 { b.f[0].max(b.f0 / self.escala) } else { b.f[i] };
                self.f[i] += 0.09 * (alvo - self.f[i]);
                self.boca[i].afinar(self.f[i] * self.escala, self.f[i] / largura, self.fs);
            }
            self.atrito.afinar(b.chiado_hz, 1.3, self.fs);
        }
        self.n = self.n.wrapping_add(1);
        let anda = b.f0 / self.fs;
        for o in saida {
            self.voz += 0.012 * (b.voz - self.voz);
            self.sopro += 0.012 * (b.sopro - self.sopro);
            self.fechada += 0.005 * (b.nariz - self.fechada);
            self.fase += anda * self.ciclo;
            if self.fase >= 1.0 {
                // Cada ciclo sai um pouco diferente do outro; voz áspera falha uma batida sim, outra não.
                self.fase -= 1.0;
                self.fraco = !self.fraco;
                self.ciclo = 1.0 + self.d.mm(0.010 + 0.06 * b.aspereza);
                self.forca = 1.0 - b.aspereza * (0.35 * self.d.f() + if self.fraco { 0.4 } else { 0.0 });
            }
            // Fluxo de ar na glote (modelo de Klatt): abre devagar, fecha de uma vez e descansa.
            let u = self.fase * (1.0 / 0.62);
            let (pulso, aberta) = if u < 1.0 { ((2.0 - 3.0 * u) * u, 1.0) } else { (0.0, 0.35) };
            let ruido = self.d.mm(1.0);
            let x = self.queda.baixa(pulso * self.forca * self.voz) + self.ar.alta(ruido) * self.sopro * aberta * 0.12;
            let y = self.boca.iter_mut().fold(x, |y, f| f.baixa(y));
            let murmurio = self.nariz.baixa(x) * 0.8;
            let mut y = mistura(y, murmurio, self.fechada);
            if b.chiado > 0.0 {
                y += self.atrito.faixa(ruido) * b.chiado;
            }
            // Voz miúda não grita: o que passa do ponto amassa macio, num teto que sobe e desce com a força da
            // sílaba. O brilho extra deixa as vogais claras.
            let y = y + 1.8 * self.brilho.alta(y);
            *o += self.grave.alta(amassa(y * 1.1, 0.2 + 0.8 * self.voz + b.chiado) * 0.6);
        }
    }
}

/// Quase uma tangente hiperbólica que não passa de `teto`, e muito mais barata: roda a cada amostra dentro
/// do fio de áudio.
#[inline]
fn amassa(x: f32, teto: f32) -> f32 {
    let x = x.max(-3.0 * teto).min(3.0 * teto);
    let (a, b) = (27.0 * teto * teto, x * x);
    x * (a + b) / (a + 9.0 * b)
}

/// Grita, ri ou boceja: `f` diz o que a boca faz em cada instante, em segundos. Soma em `s`.
pub fn vocalizar(s: &mut [f32], escala: f32, semente: u64, fs: f32, f: impl Fn(f32) -> Boca) {
    let mut g = Garganta::nova(escala, semente, fs);
    for (k, o) in s.chunks_mut(GOLE).enumerate() {
        g.soar(&f((k * GOLE) as f32 / fs), o);
    }
}

/// Consoante macia: a boca fecha um instante e a vogal parte dela.
#[derive(Clone, Copy)]
struct Consoante {
    /// F2 de onde a vogal parte.
    de: f32,
    voz: f32,
    nariz: f32,
    chiado: f32,
    hz: f32,
    dur: f32,
}

const fn c(de: f32, voz: f32, nariz: f32, chiado: f32, hz: f32, dur: f32) -> Consoante {
    Consoante { de, voz, nariz, chiado, hz, dur }
}

/// Macias primeiro, duras depois: o humor escolhe de que lado sortear.
const CONSOANTES: [Consoante; 14] = [
    c(950.0, 0.55, 1.0, 0.0, 900.0, 0.062),    // m
    c(1650.0, 0.55, 1.0, 0.0, 900.0, 0.055),   // n
    c(2200.0, 0.50, 0.9, 0.0, 900.0, 0.066),   // nh
    c(1450.0, 0.50, 0.15, 0.0, 900.0, 0.050),  // l
    c(850.0, 0.22, 0.2, 0.0, 900.0, 0.052),    // b
    c(1700.0, 0.20, 0.2, 0.02, 3200.0, 0.046), // d
    c(2050.0, 0.20, 0.2, 0.02, 1900.0, 0.050), // g
    c(900.0, 0.32, 0.1, 0.02, 2600.0, 0.052),  // v
    c(1550.0, 0.30, 0.0, 0.01, 2000.0, 0.026), // r de "caro"
    c(850.0, 0.0, 0.0, 0.05, 1100.0, 0.056),   // p
    c(1750.0, 0.0, 0.0, 0.07, 3600.0, 0.056),  // t
    c(2050.0, 0.0, 0.0, 0.07, 1900.0, 0.060),  // c
    c(1900.0, 0.0, 0.0, 0.11, 2900.0, 0.076),  // ch
    c(1000.0, 0.0, 0.0, 0.05, 2300.0, 0.066),  // f
];
const MACIAS: usize = 9;

/// Como o humor mexe na fala. `faixa` e `fim` em semitons; `treme` é (quanto, vezes por segundo).
struct Jeito {
    tom: f32,
    faixa: f32,
    fim: f32,
    pressa: f32,
    forca: f32,
    sopro: f32,
    aspereza: f32,
    treme: (f32, f32),
    /// Chance de sortear consoante dura.
    dura: f32,
}

fn jeito(h: Humor) -> Jeito {
    let j = |tom, faixa, fim, pressa, forca, sopro, aspereza, treme, dura| Jeito { tom, faixa, fim, pressa, forca, sopro, aspereza, treme, dura };
    match h {
        Humor::Feliz => j(1.12, 5.5, 3.0, 1.12, 1.0, 0.10, 0.0, (0.0, 1.0), 0.30),
        Humor::Bravo => j(0.94, 4.5, -5.0, 1.10, 1.15, 0.05, 0.45, (0.0, 1.0), 0.65),
        Humor::Sonolento => j(0.84, 2.5, -6.0, 0.62, 0.75, 0.50, 0.12, (0.0, 1.0), 0.10),
        Humor::Assustado => j(1.28, 3.5, 4.5, 1.35, 0.9, 0.35, 0.05, (0.45, 9.0), 0.55),
        Humor::Neutro => j(1.0, 3.5, -2.5, 1.0, 0.95, 0.12, 0.0, (0.0, 1.0), 0.35),
        Humor::Triste => j(0.92, 2.2, -4.5, 0.74, 0.8, 0.32, 0.03, (0.18, 5.0), 0.15),
    }
}

/// Uma fala inteira, gerada aos goles. Não pede memória ao computador: pode rodar dentro do fio de áudio.
#[derive(Clone)]
pub struct Fala {
    g: Garganta,
    d: Dado,
    fs: f32,
    humor: Humor,
    base: f32,
    pressa: f32,
    aspereza: f32,
    nasal: f32,
    total: u32,
    feitas: u32,
    /// Sílabas que faltam na palavra e qual delas, contando do fim, é a forte.
    na_palavra: u32,
    forte: u32,
    // Sílaba em curso.
    t: f32,
    dur: f32,
    con: Option<Consoante>,
    vogal: [[f32; 3]; 2],
    nariz: f32,
    forca: f32,
    /// Melodia em semitons: de onde vem e aonde vai.
    st: [f32; 2],
    tempo: f32,
}

impl Fala {
    pub fn nova(v: Voz, humor: Humor, silabas: u32, semente: u64, fs: f32) -> Self {
        let j = jeito(humor);
        let tom = v.tom.clamp(0.4, 2.2);
        let escala = 1.10 + 0.29 * (tom - 0.6);
        Fala {
            g: Garganta::nova(escala, semente, fs),
            d: Dado::novo(semente ^ 0xFA1A),
            fs,
            humor,
            base: 205.0 * tom * j.tom,
            pressa: j.pressa * v.velocidade.clamp(0.3, 3.0),
            aspereza: (v.aspereza + j.aspereza).clamp(0.0, 1.0),
            nasal: v.nasal.clamp(0.0, 1.0),
            total: silabas.max(1),
            feitas: 0,
            na_palavra: 0,
            forte: 1,
            t: 0.0,
            dur: 0.0,
            con: None,
            vogal: [VA; 2],
            nariz: 0.0,
            forca: 0.0,
            st: [0.0; 2],
            tempo: 0.0,
        }
    }

    fn nova_silaba(&mut self) {
        let j = jeito(self.humor);
        let d = &mut self.d;
        let comeca = self.na_palavra == 0;
        if comeca {
            self.na_palavra = [2, 2, 3, 3, 1, 4][d.indice(6)].min(self.total - self.feitas);
            // Quase toda palavra é forte na penúltima; umas poucas acabam em "ão" ou "é".
            self.forte = if self.na_palavra == 1 || d.chance(0.22) { 1 } else { 2 };
        }
        let do_fim = self.na_palavra;
        let (forte, ultima) = (do_fim == self.forte, self.feitas + 1 == self.total);
        self.na_palavra -= 1;
        self.feitas += 1;
        self.con = if comeca && d.chance(0.25) {
            None
        } else if d.chance(j.dura) {
            Some(CONSOANTES[MACIAS + d.indice(CONSOANTES.len() - MACIAS)])
        } else {
            Some(CONSOANTES[d.indice(MACIAS)])
        };
        let fechado = self.nasal * 0.30;
        (self.vogal, self.nariz) = match (forte, do_fim) {
            (true, 1) if d.chance(0.5) => ([VA_FRACO, VU], 0.42), // "ão"
            (true, 1) if d.chance(0.4) => ([VE_ABERTO, VI], 0.0), // "éi"
            (true, _) => {
                let v = [VA, VA, VE_ABERTO, VE, VI, VO_ABERTO, VO, VU][d.indice(8)];
                ([v, entre_vogais(v, VA_FRACO, 0.25)], if d.chance(0.15) { 0.35 } else { 0.0 })
            }
            (false, 1) => ([[VA_FRACO, VI, VU][d.indice(3)]; 2], 0.0),
            _ => ([[VA, VE, VI, VO, VU][d.indice(5)]; 2], 0.0),
        };
        self.nariz = self.nariz.max(fechado);
        let alongada = if forte { 1.32 } else { 0.92 } * if ultima { mistura(1.7, 1.25, j.pressa.min(1.0)) } else { 1.0 };
        self.dur = (0.142 * alongada * d.entre(0.9, 1.12) / self.pressa).max(0.075);
        self.forca = j.forca * if forte { 1.0 } else if do_fim == 1 { 0.62 } else { 0.78 } * d.entre(0.92, 1.06);
        // A frase desce aos poucos, a sílaba forte sobe, e o fim diz o humor.
        let anda = self.feitas as f32 / self.total as f32;
        let alvo = j.faixa * (0.45 * (1.0 - anda) + if forte { 0.55 } else { 0.0 } - 0.35) + d.mm(j.faixa * 0.16);
        self.st = [self.st[1], if ultima { alvo * 0.4 + j.fim } else { alvo }];
        self.t = 0.0;
    }

    /// O que a boca faz agora.
    fn boca(&self) -> Boca {
        let j = jeito(self.humor);
        let (t, dur) = (self.t, self.dur);
        let con = self.con;
        let fecha = con.map_or(0.0, |c| c.dur);
        // Abre da consoante para a vogal; no fim da sílaba já vai fechando para a próxima.
        let abre = if con.is_some() { degrau(fecha - 0.014, fecha + 0.026, t) } else { degrau(0.0, 0.022, t) };
        let solta = if self.feitas == self.total { degrau(dur, dur * 0.35, t) } else { mistura(0.45, 1.0, degrau(dur, dur * 0.35, t)) };
        let mut f = entre_vogais(self.vogal[0], self.vogal[1], degrau(dur * 0.4, dur * 0.92, t));
        let (mut voz, mut nariz, mut chiado, mut hz) = (self.forca * abre, self.nariz, 0.0, 3000.0);
        if let Some(c) = con {
            let anda = degrau(fecha * 0.5, fecha + 0.05, t);
            f = [mistura(230.0, f[0], anda), mistura(c.de, f[1], anda), mistura(2450.0, f[2], anda)];
            voz = mistura(c.voz * self.forca, self.forca, abre);
            nariz = mistura(c.nariz, self.nariz, abre);
            // Oclusiva estoura na soltura; fricativa chia o tempo todo.
            let rajada = if c.dur > 0.062 { degrau(0.0, 0.02, t) } else { degrau(fecha - 0.016, fecha - 0.008, t) };
            chiado = c.chiado * self.forca * rajada * degrau(fecha + 0.022, fecha - 0.002, t);
            hz = c.hz;
        }
        let st = mistura(self.st[0], self.st[1], degrau(0.0, dur * 0.55, t)) + j.treme.0 * (self.tempo * j.treme.1 * std::f32::consts::TAU).sin();
        Boca {
            f0: self.base * 2f32.powf(st / 12.0),
            voz: voz * solta,
            sopro: (j.sopro + 0.05) * abre * solta * self.forca,
            chiado,
            chiado_hz: hz,
            f,
            nariz,
            aspereza: self.aspereza,
        }
    }

    /// Mais um gole de fala, ou `None` quando ela acabou.
    pub fn mais(&mut self) -> Option<[f32; GOLE]> {
        if self.t >= self.dur {
            if self.feitas == self.total {
                return None;
            }
            self.nova_silaba();
        }
        let mut s = [0.0; GOLE];
        self.g.soar(&self.boca(), &mut s);
        self.t += GOLE as f32 / self.fs;
        self.tempo += GOLE as f32 / self.fs;
        Some(s)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::base::TAXA;

    fn dizer(v: Voz, h: Humor, silabas: u32, semente: u64) -> Vec<f32> {
        let mut f = Fala::nova(v, h, silabas, semente, TAXA);
        std::iter::from_fn(|| f.mais()).flatten().collect()
    }

    #[test]
    fn toda_fala_tem_volume_parecido_e_acaba_em_silencio() {
        for &h in Humor::TODOS {
            for tom in [0.6, 1.0, 1.8] {
                for semente in 0..6 {
                    let s = dizer(Voz { tom, aspereza: 0.2, velocidade: 1.0, nasal: 0.2 }, h, 7, semente);
                    let pico = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                    assert!(s.iter().all(|v| v.is_finite()) && (0.08..0.95).contains(&pico), "{h:?} {tom}: pico {pico}");
                    assert!(s.last().unwrap().abs() < 0.02, "{h:?} {tom}: corta no fim");
                    let seg = s.len() as f32 / TAXA;
                    assert!((0.5..3.5).contains(&seg), "{h:?}: {seg} s");
                }
            }
        }
    }

    #[test]
    fn humor_muda_a_pressa() {
        let v = Voz { tom: 1.0, aspereza: 0.0, velocidade: 1.0, nasal: 0.0 };
        assert!(dizer(v, Humor::Sonolento, 8, 1).len() > dizer(v, Humor::Assustado, 8, 1).len() * 3 / 2);
    }
}
