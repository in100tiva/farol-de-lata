//! A banda. Cada instrumento é uma função curta que devolve uma nota pronta em mono.
//!
//! Corda dedilhada é linha de atraso (`corda`); piano, madeira, metal e pele são modos que ressoam (`ressoar`);
//! flauta e assobio são poucos harmônicos com sopro por cima; arco, metais, fole e sintetizador são serras atrás de
//! um filtro.
use crate::base::*;
use crate::voz::{Boca, VA, vocalizar};
use std::f32::consts::{PI, TAU};

lista! {
    Inst:
    /// Viola caipira: cordas de aço aos pares, afinação rio abaixo (sol).
    Viola,
    Violao,
    /// Guitarra no amplificador saturado. Nota curta sai abafada com a mão.
    Guitarra,
    Baixo,
    /// Cordas beliscadas e abafadas, passo de quem anda na ponta do pé.
    Pizz,
    Piano,
    /// Piano elétrico: lâmina que soa quase pura, com um sininho no ataque.
    Eletrico,
    Kalimba,
    Caixinha,
    Marimba,
    Flauta,
    Pifano,
    Assobio,
    Sanfona,
    /// Naipe de arcos. Nota curta é arco que pula; comprida cresce e canta.
    Cordas,
    /// Naipe de trompas e trombones: quanto mais força, mais brilho.
    Metais,
    /// Gente cantando "lá".
    Coro,
    /// Onda de videogame antigo.
    Quadrada,
    /// Sintetizador beliscado, para arpejos.
    Arpejo,
    /// Colchão de sintetizador: acordes longos que entram e saem devagar.
    Pad,
    /// Baixo de sintetizador.
    Sub,
    Timpano,
    Bumbo,
    Caixa,
    Chimbal,
    /// x = toque de baqueta, o = rufo que cresce até o fim da nota, O = ataque aberto.
    Prato,
    Zabumba,
    Triangulo,
    Ganza,
    Pandeiro,
    Palmas,
    Estalo,
    Tique,
    /// Tambor de lata: x = baqueta no aro, o = meio da pele, O = pele solta, com a chapa do fundo tremendo junto.
    Lata,
    /// Catraca de dar corda: x = dente, o = dente pesado, O = a trava que segura a mola.
    Catraca,
    /// x = estalo de lenha, o = bafo contínuo das chamas.
    Fogo,
    Ar,
}

/// Uma nota a tocar. Na percussão, `alt` é o tipo do toque: 0 = x, 1 = o, 2 = O.
#[derive(Clone, Copy, Debug)]
pub struct Tecla {
    pub alt: f32,
    pub dur: f32,
    pub forca: f32,
    /// Altura de onde a nota escorrega, ligada na anterior; 0 = ataque novo.
    pub de: f32,
}

impl Inst {
    /// Notas MIDI que o instrumento alcança de verdade. `None` = percussão, sem altura.
    pub fn faixa(self) -> Option<(f32, f32)> {
        Some(match self {
            Inst::Viola => (43.0, 86.0),
            Inst::Violao => (40.0, 83.0),
            Inst::Guitarra => (38.0, 84.0),
            Inst::Baixo => (28.0, 60.0),
            Inst::Pizz => (48.0, 88.0),
            Inst::Piano => (28.0, 98.0),
            Inst::Eletrico => (36.0, 91.0),
            Inst::Kalimba => (55.0, 88.0),
            Inst::Caixinha => (65.0, 98.0),
            Inst::Marimba => (48.0, 96.0),
            Inst::Flauta => (60.0, 96.0),
            Inst::Pifano => (67.0, 98.0),
            Inst::Assobio => (69.0, 96.0),
            Inst::Sanfona => (41.0, 91.0),
            Inst::Cordas => (33.0, 93.0),
            Inst::Metais => (36.0, 84.0),
            Inst::Coro => (57.0, 81.0),
            Inst::Quadrada => (36.0, 96.0),
            Inst::Arpejo => (36.0, 96.0),
            Inst::Pad => (40.0, 88.0),
            Inst::Sub => (24.0, 55.0),
            Inst::Timpano => (36.0, 57.0),
            _ => return None,
        })
    }

    /// Volume em dB que deixa todo instrumento com a mesma força ouvida (medido com `exportar -- banda`).
    fn acerto(self) -> f32 {
        match self {
            Inst::Viola | Inst::Bumbo => -1.5,
            Inst::Pizz | Inst::Caixinha | Inst::Marimba => -1.0,
            Inst::Pifano => -6.0,
            Inst::Sanfona => -3.5,
            Inst::Assobio | Inst::Flauta | Inst::Guitarra => -5.0,
            Inst::Arpejo => -4.5,
            Inst::Pad => -3.0,
            Inst::Sub => 1.5,
            Inst::Timpano => 1.0,
            Inst::Coro => -12.0,
            Inst::Caixa => -2.5,
            Inst::Zabumba | Inst::Chimbal => -2.0,
            Inst::Triangulo | Inst::Pandeiro => 3.0,
            Inst::Palmas => 6.0,
            Inst::Tique | Inst::Catraca => 8.0,
            Inst::Estalo => 10.0,
            _ => 0.0,
        }
    }

    pub fn tocar(self, t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
        let mut s = match self {
            Inst::Viola => viola(t, d, fs),
            Inst::Violao => {
                let f = hz(t.alt);
                let p = puxao(f, 1.7 - 0.8 * t.forca, d.entre(0.2, 0.3), 0.10, &[(98.0, 10.0, 1.6), (204.0, 12.0, 1.5), (390.0, 14.0, 0.9), (560.0, 10.0, 0.5)], d, fs);
                dedilhado(&[(f, 1.0, 0.0)], &p, 2.6 * (110.0 / f).powf(0.4), 0.30, t, 0.10, fs)
            }
            Inst::Guitarra => guitarra(t, d, fs),
            Inst::Baixo => {
                let f = hz(t.alt);
                let p = puxao(f, 2.8 - t.forca, d.entre(0.24, 0.32), 0.12, &[(64.0, 5.0, 0.8), (98.0, 7.0, 1.4), (170.0, 8.0, 1.0), (240.0, 8.0, 0.7)], d, fs);
                let mut s = dedilhado(&[(f, 1.0, 0.0)], &p, 1.5 * (55.0 / f).powf(0.3), 0.085, t, 0.08, fs);
                // Um pouco de calor: harmônicos que caixa de som pequena consegue mostrar.
                s.iter_mut().for_each(|v| *v = (*v * 2.2).tanh() / 1.7);
                s
            }
            Inst::Pizz => {
                let f = hz(t.alt);
                let p = puxao(f, 1.3 - 0.5 * t.forca, d.entre(0.15, 0.25), 0.2, &[(285.0, 8.0, 1.4), (460.0, 8.0, 1.2), (700.0, 7.0, 0.8), (1100.0, 5.0, 0.4)], d, fs);
                dedilhado(&[(f, 1.0, 0.0)], &p, 0.42 * (262.0 / f).powf(0.35), 0.12, Tecla { dur: 0.5, ..t }, 0.15, fs)
            }
            Inst::Piano => piano(t, d, fs),
            Inst::Eletrico => eletrico(t, d, fs),
            Inst::Kalimba => {
                let (f, mut s) = (hz(t.alt), vazio(1.5 * 1.7, fs));
                let v = 1.5 * (330.0 / hz(t.alt)).powf(0.6);
                let g = golpe((2.0 - 0.7 * t.forca).min(620.0 / f), 0.3, d, fs);
                let torta = d.entre(5.6, 6.1);
                ressoar(&mut s, &g, &[(f, 0.5, v), (f * 2.003, 0.035, v * 0.5), (f * torta, 0.12, 0.13), (f * 9.3, 0.04, 0.05), (188.0, 0.16, 0.08), (341.0, 0.08, 0.06)], fs);
                nivelar(&mut s, fs);
                s
            }
            Inst::Caixinha => caixinha(t, d, fs),
            Inst::Marimba => {
                let (f, mut s) = (hz(t.alt), vazio(1.1, fs));
                let v = 0.62 * (262.0 / f).powf(0.6);
                let g = golpe((2.4 - 1.1 * t.forca).min(620.0 / f), 0.25, d, fs);
                ressoar(&mut s, &g, &[(f, 0.5, v), (f * 3.97, 0.13, v * 0.3), (f * 9.6, 0.05, 0.05), (640.0 * d.entre(0.95, 1.05), 0.10, 0.035)], fs);
                nivelar(&mut s, fs);
                s
            }
            Inst::Flauta => sopro(t, &FLAUTA, d, fs),
            Inst::Pifano => sopro(t, &PIFANO, d, fs),
            Inst::Assobio => sopro(t, &ASSOBIO, d, fs),
            Inst::Sanfona => sanfona(t, d, fs),
            Inst::Cordas => cordas(t, d, fs),
            Inst::Metais => metais(t, d, fs),
            Inst::Coro => coro(t, d, fs),
            Inst::Quadrada => quadrada(t, d, fs),
            Inst::Arpejo => arpejo(t, d, fs),
            Inst::Pad => pad(t, d, fs),
            Inst::Sub => sub(t, d, fs),
            Inst::Timpano => {
                let (f, mut s) = (hz(t.alt), vazio(2.0, fs));
                // Os modos que a caldeira deixa quase em harmonia, e o primeiro da pele, que morre logo e dá o soco.
                let modos = [(f, 0.55, 1.5), (f * 1.504, 0.30, 1.0), (f * 1.99, 0.20, 0.75), (f * 2.44, 0.10, 0.5), (f * 2.89, 0.07, 0.4), (f * 0.86, 0.40, 0.12), (f * 3.6, 0.10, 0.09)];
                ressoar(&mut s, &golpe(5.0 - 2.8 * t.forca, 0.35, d, fs), &modos, fs);
                nivelar(&mut s, fs);
                s
            }
            Inst::Bumbo => bumbo(t, d, fs),
            Inst::Caixa => caixa(t, d, fs),
            Inst::Chimbal => chimbal(t, d, fs),
            Inst::Prato => prato(t, d, fs),
            Inst::Zabumba => zabumba(t, d, fs),
            Inst::Triangulo => triangulo(t, d, fs),
            Inst::Ganza => ganza(d, fs),
            Inst::Pandeiro => pandeiro(t, d, fs),
            Inst::Palmas => palmas(if t.alt > 1.0 { 5 } else { 3 }, d, fs),
            Inst::Estalo => {
                let mut s = vazio(0.12, fs);
                let mut f = Filtro::novo(d.entre(1700.0, 2300.0), 2.4, fs);
                for (k, v) in s.iter_mut().enumerate() {
                    let x = k as f32 / fs;
                    let e = degrau(0.0, 0.0008, x) * ((-x / 0.0022).exp() * 0.5 + if x > 0.009 { (-(x - 0.009) / 0.011).exp() } else { 0.0 });
                    *v = f.faixa(d.mm(1.0)) * e;
                }
                s
            }
            Inst::Tique => {
                let mut s = vazio(0.12, fs);
                let k = d.entre(0.97, 1.03) * if t.alt > 0.5 { 0.74 } else { 1.0 };
                ressoar(&mut s, &golpe(0.5, 0.2, d, fs), &[(1130.0 * k, 0.5, 0.05), (1790.0 * k, 0.3, 0.035), (2870.0 * k, 0.12, 0.02), (420.0 * k, 0.2, 0.03)], fs);
                s
            }
            Inst::Lata => lata(t, d, fs),
            Inst::Catraca => dente(d.entre(0.97, 1.03), [0.35, 0.7, 1.2][t.alt.clamp(0.0, 2.0) as usize], d, fs),
            Inst::Fogo => fogo(t, d, fs),
            Inst::Ar => {
                // Um fôlego largo que sobe e desce: ar da noite, respiro de um lugar vazio.
                let mut s = vazio(t.dur, fs);
                let (mut a, mut b) = (Filtro::novo(420.0, 0.8, fs), Filtro::novo(1500.0, 0.7, fs));
                let n = s.len() as f32;
                for (k, v) in s.iter_mut().enumerate() {
                    let x = k as f32 / n;
                    let r = d.mm(1.0);
                    *v = (a.faixa(r) + 0.25 * b.faixa(r) * x) * (x * PI).sin().powi(2);
                }
                s
            }
        };
        let g = db(self.acerto()) * t.forca.powf(1.3);
        s.iter_mut().for_each(|v| *v *= g);
        apagar(&mut s, 4.0, fs);
        s
    }
}

fn vazio(seg: f32, fs: f32) -> Vec<f32> {
    vec![0.0; (seg * fs) as usize]
}

/// Puxão de dedo ou unha: pulso curto menos o seu eco no cavalete (é a posição do dedo na corda), com o
/// corpo de madeira respondendo junto. O corpo entra aqui, e não depois da corda, porque dá no mesmo e
/// só custa os primeiros instantes. Corpo: (hertz, Q, volume).
fn puxao(f: f32, ms: f32, posicao: f32, aspero: f32, corpo: &[(f32, f32, f32)], d: &mut Dado, fs: f32) -> Vec<f32> {
    let g = golpe(ms, aspero, d, fs);
    let eco = (posicao * fs / f) as usize + 1;
    let mut seco = vec![0.0; g.len() + eco + (0.09 * fs) as usize];
    for (k, v) in g.iter().enumerate() {
        seco[k] += v;
        seco[k + eco] -= v;
    }
    let mut p = seco.clone();
    for &(hz, q, v) in corpo {
        let mut f = Filtro::novo(hz, q, fs);
        for (o, x) in p.iter_mut().zip(&seco) {
            *o += v * f.faixa(*x);
        }
    }
    apagar(&mut p, 40.0, fs);
    p
}

/// Uma ou mais cordas (hertz, volume, atraso em segundos) com o mesmo puxão, abafadas no fim da nota.
fn dedilhado(cordas: &[(f32, f32, f32)], p: &[f32], t60: f32, agudo: f32, t: Tecla, abafa: f32, fs: f32) -> Vec<f32> {
    let mut s = vazio(t.dur.min(t60 * 1.2) + abafa, fs);
    for &(f, v, atraso) in cordas {
        let p: Vec<f32> = p.iter().map(|x| x * v).collect();
        corda(&mut s[(atraso * fs) as usize..], &p, f, t60, agudo, fs);
    }
    nivelar(&mut s, fs);
    apagar(&mut s, abafa * 1000.0, fs);
    s
}

/// Acerta a força pelo ataque, para o instrumento soar igual do grave ao agudo.
fn nivelar(s: &mut [f32], fs: f32) {
    let n = ((0.12 * fs) as usize).min(s.len());
    let rms = (s[..n].iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt();
    s.iter_mut().for_each(|v| *v *= 0.18 / rms.max(1e-6));
}

fn viola(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let p = puxao(f, 0.62 - 0.25 * t.forca, d.entre(0.13, 0.2), 0.3, &[(138.0, 10.0, 0.9), (262.0, 12.0, 1.0), (430.0, 12.0, 0.8), (790.0, 9.0, 0.5)], d, fs);
    // Do si para baixo cada par é nota + oitava; para cima, uníssono que nunca está igual.
    let (par, v) = if t.alt < 59.0 { (2.0, 0.55) } else { (1.0, 0.85) };
    let cordas = [(f * (1.0 - d.f() * 0.0012), 1.0, 0.0), (f * par * (1.0 + d.entre(0.0012, 0.0028)), v, d.entre(0.004, 0.009))];
    dedilhado(&cordas, &p, 2.3 * (196.0 / f).powf(0.4), 0.55, t, 0.09, fs)
}

fn guitarra(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let abafada = t.dur < 0.18;
    let p = puxao(f, 0.9, d.entre(0.08, 0.12), 0.3, &[], d, fs);
    let (t60, agudo) = if abafada { (0.35, 0.06) } else { (5.0, 1.2) };
    let mut s = dedilhado(&[(f * (1.0 - d.f() * 0.001), 1.0, 0.0), (f * (1.0 + d.f() * 0.001), 0.7, 0.002)], &p, t60, agudo, t, 0.07, fs);
    // Amplificador no talo: a distorção segura a nota no alto, e a caixa come o que raspa.
    let (mut entra, mut caixa, mut peito) = (Polo::novo(180.0, fs), [Filtro::novo(3600.0, 0.9, fs), Filtro::novo(4400.0, 0.6, fs)], Filtro::novo(620.0, 0.8, fs));
    for v in &mut s {
        let x = (entra.alta(*v) * (6.0 + 16.0 * t.forca)).tanh();
        let x = x + 0.4 * peito.faixa(x);
        *v = caixa.iter_mut().fold(x, |x, f| f.baixa(x)) * 0.32;
    }
    apagar(&mut s, 60.0, fs);
    s
}

/// Doze parciais por corda, um fio esticadas pela rigidez do aço, em duas cordas quase iguais: a segunda dura mais, e
/// é ela que deixa o rabo cantando.
fn piano(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let mut s = vazio(t.dur + 0.16, fs);
    let rigidez = 0.0004 * (f / 262.0).powf(1.1);
    let vida = 7.0 * (262.0 / f).powf(0.6);
    let modos: Vec<_> = (1..=12)
        .flat_map(|n| {
            let n = n as f32;
            let alto = f * n * (1.0 + rigidez * n * n).sqrt();
            // O martelo bate num oitavo da corda e não acorda quem tem nó ali; mole, só acorda os primeiros.
            let v = (PI * n / 8.0 + 0.12).sin().abs() * (-(n - 1.0) * (0.62 - 0.34 * t.forca)).exp() * (alto / (alto + 70.0));
            let vida = vida / (1.0 + 0.45 * (n - 1.0));
            [(alto * 0.9997, 0.34 * v, vida * 0.35), (alto * 1.0004, 0.16 * v, vida)]
        })
        .collect();
    ressoar(&mut s, &golpe((2.6 - 1.3 * t.forca).min(900.0 / f), 0.2, d, fs), &modos, fs);
    // O tranco da tecla na madeira.
    ressoar(&mut s, &golpe(2.0, 0.6, d, fs), &[(92.0, 0.022, 0.09), (217.0, 0.02, 0.06), (470.0, 0.013, 0.04)], fs);
    nivelar(&mut s, fs);
    apagar(&mut s, 150.0, fs);
    s
}

/// Um seno que entorta outro (FM): quanto mais torto, mais brilho, e ele se endireita enquanto a nota morre.
fn eletrico(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let mut s = vazio(t.dur + 0.14, fs);
    let vida = 1.1 * (262.0 / f).powf(0.45);
    let (treme, ini) = (TAU * 4.6, d.entre(0.0, TAU));
    let mut fase = 0.0f32;
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        fase = (fase + f / fs).fract();
        let w = fase * TAU;
        let torto = (0.35 + 1.5 * t.forca) * (-x / 0.30).exp() + 0.12;
        let sininho = 0.16 * t.forca * (14.0 * w).sin() * (-x / 0.035).exp() * degrau(9000.0, 5000.0, 14.0 * f);
        *o = ((w + torto * w.sin()).sin() + sininho) * degrau(0.0, 0.003, x) * (-x / vida).exp() * (1.0 + 0.10 * (x * treme + ini).sin()) * 0.34;
    }
    apagar(&mut s, 130.0, fs);
    s
}

fn caixinha(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let v = 2.0 * (700.0 / f).powf(0.5);
    let mut s = vazio(v * 1.3, fs);
    // Dois modos quase iguais: o dente do pente nunca vibra num plano só, e o som respira.
    ressoar(
        &mut s,
        &golpe(0.5, 0.2, d, fs),
        &[
            (f * 0.9994, 0.34, v),
            (f * (1.0006 + d.f() * 0.0004), 0.18, v * 0.7),
            (f * 2.0 * 1.001, 0.05, v * 0.45),
            (f * 3.0 * 0.998, 0.045, v * 0.3),
            (f * 6.27, 0.09, 0.14),
            (f * 0.5 + 180.0, 0.05, 0.06),
        ],
        fs,
    );
    nivelar(&mut s, fs);
    // Tique do pino soltando o dente.
    let mut a = Filtro::novo(4200.0, 1.2, fs);
    for (k, o) in s.iter_mut().take((0.012 * fs) as usize).enumerate() {
        *o += a.faixa(d.mm(0.10)) * (-(k as f32) / fs / 0.0025).exp();
    }
    s
}

/// Tubo de sopro: poucos harmônicos e muito ar.
struct Tubo {
    /// 2º, 3º e 4º harmônicos.
    h: [f32; 3],
    ar: f32,
    /// Quanto do ruído fica preso perto da nota (Q do filtro).
    foco: f32,
    ataque: f32,
    /// Semitons abaixo de onde a nota chega, e segundos para chegar.
    chega: f32,
    escorrega: f32,
    /// Profundidade do vibrato em semitons.
    vibrato: f32,
}

const FLAUTA: Tubo = Tubo { h: [0.26, 0.09, 0.02], ar: 0.11, foco: 4.0, ataque: 0.05, chega: 0.3, escorrega: 0.05, vibrato: 0.17 };
const PIFANO: Tubo = Tubo { h: [0.42, 0.17, 0.08], ar: 0.16, foco: 5.0, ataque: 0.034, chega: 0.55, escorrega: 0.045, vibrato: 0.13 };
const ASSOBIO: Tubo = Tubo { h: [0.05, 0.012, 0.0], ar: 0.30, foco: 9.0, ataque: 0.045, chega: 0.9, escorrega: 0.075, vibrato: 0.24 };

fn sopro(t: Tecla, m: &Tubo, d: &mut Dado, fs: f32) -> Vec<f32> {
    let solta = 0.06;
    let mut s = vazio(t.dur + solta, fs);
    let f = hz(t.alt);
    let (mut perto, mut acima) = (Filtro::novo(f, m.foco, fs), Filtro::novo((f * 2.7).min(9000.0), 1.6, fs));
    let (vel, ini) = (TAU * d.entre(4.7, 5.6), d.entre(0.0, TAU));
    let (ligada, ataque) = (t.de > 0.0, if t.de > 0.0 { 0.022 } else { m.ataque });
    let vem = if ligada { t.de - t.alt } else { -m.chega };
    let brilho = 0.55 + 0.45 * t.forca;
    let (mut fase, mut passo, mut env) = (d.f(), 0.0, 0.0);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            let vib = (x * vel + ini).sin() * degrau(0.16, 0.55, x);
            passo = hz(t.alt + vem * (1.0 - degrau(0.0, m.escorrega, x)) + m.vibrato * vib) / fs;
            // O fôlego enche a nota e cansa no fim dela.
            let folego = curva(&[(0.0, 0.80), (0.35, 1.0), (1.0, 0.72)], x / t.dur.max(0.05));
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur - 0.012, x) * (1.0 + 0.10 * vib) * folego;
        }
        fase += passo;
        fase -= fase.floor();
        let (a, c) = (fase * TAU).sin_cos();
        let h2 = 2.0 * a * c;
        let nota = a + brilho * m.h[0] * h2 + brilho * brilho * (m.h[1] * a * (3.0 - 4.0 * a * a) + m.h[2] * 2.0 * h2 * (1.0 - 2.0 * a * a));
        let r = d.mm(1.0);
        // O "tch" do começo: o sopro chega antes da nota firmar.
        let sai = if ligada { 0.0 } else { 0.9 * (-x / 0.022).exp() };
        *o = env * (nota * 0.42 + (perto.faixa(r) * 0.9 + acima.faixa(r) * 0.35) * m.ar * (1.0 + 3.0 * sai));
    }
    s
}

fn sanfona(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let (ataque, solta) = (if t.dur < 0.16 { 0.014 } else { 0.030 }, 0.055);
    let mut s = vazio(t.dur + solta, fs);
    // Duas palhetas, a segunda mais fraca e um fio mais aguda: o batimento lento é o som do fole.
    let mut fases = [d.f(), d.f()];
    let mut corte = Filtro::novo((1000.0 + 1500.0 * t.forca + 0.9 * f).min(5200.0), 0.85, fs);
    let (mut caixa, mut veludo, mut grave) = (Filtro::novo(860.0, 1.1, fs), Polo::novo(3600.0, fs), Polo::novo(120.0, fs));
    let (fole, ini) = (TAU * d.entre(0.8, 1.4), d.entre(0.0, TAU));
    let vem = if t.de > 0.0 { t.de - t.alt } else { 0.0 };
    let (mut passos, mut env) = ([0.0; 2], 0.0);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            let base = hz(t.alt + vem * (1.0 - degrau(0.0, t.dur * 0.8, x)));
            passos = [base / fs, (base + 2.7) / fs];
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur - 0.008, x) * (0.93 + 0.07 * (x * fole + ini).sin());
        }
        let mut v = 0.0;
        for ((fase, &p), forca) in fases.iter_mut().zip(&passos).zip([1.35, 0.6]) {
            *fase += p;
            *fase -= fase.floor();
            let outra = *fase + 0.34;
            v += forca * (serra(*fase, p) - serra(outra - outra.floor(), p));
        }
        let v = v + d.mm(0.05);
        let v = veludo.baixa(corte.baixa(v)) + 0.5 * caixa.faixa(v);
        *o = grave.alta(v) * env * 0.16;
    }
    s
}

/// Naipe: serras que nunca concordam na afinação nem no vibrato. É da briga delas que vem a grandeza.
struct Naipe<const N: usize> {
    fases: [f32; N],
    passos: [f32; N],
    /// (semitons fora, velocidade e começo do vibrato)
    gente: [(f32, f32, f32); N],
}

impl<const N: usize> Naipe<N> {
    fn novo(fora: f32, d: &mut Dado) -> Self {
        // Espalhados por igual para a média do naipe ficar no tom.
        let lugar = |i: usize| if N > 1 { 2.0 * i as f32 / (N - 1) as f32 - 1.0 } else { 0.0 };
        Naipe { fases: std::array::from_fn(|_| d.f()), passos: [0.0; N], gente: std::array::from_fn(|i| (fora * lugar(i) * d.entre(0.8, 1.2), TAU * d.entre(4.6, 6.0), d.entre(0.0, TAU))) }
    }
    fn afinar(&mut self, alt: f32, vibrato: f32, x: f32, fs: f32) {
        for (p, (fora, vel, ini)) in self.passos.iter_mut().zip(self.gente) {
            *p = hz(alt + fora + vibrato * (x * vel + ini).sin()) / fs;
        }
    }
    #[inline]
    fn soar(&mut self) -> f32 {
        let mut v = 0.0;
        for (fase, p) in self.fases.iter_mut().zip(self.passos) {
            *fase += p;
            *fase -= fase.floor();
            v += serra(*fase, p);
        }
        v / (N as f32).sqrt()
    }
}

fn cordas(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let curta = t.dur < 0.3;
    let (ataque, solta) = if curta { (0.010, 0.09) } else { (0.14 - 0.07 * t.forca, 0.20) };
    let mut s = vazio(t.dur + solta, fs);
    let mut naipe = Naipe::<5>::novo(0.09, d);
    let mut corte = Filtro::novo((600.0 + 2400.0 * t.forca + 1.5 * f).min(6500.0), 0.7, fs);
    let mut madeira = [(285.0, 2.2, 0.5), (490.0, 2.6, 0.4), (1150.0, 1.6, 0.3), (2500.0, 1.3, 0.2)].map(|(hz, q, v)| (Filtro::novo(hz, q, fs), v));
    let vem = if t.de > 0.0 { t.de - t.alt } else { 0.0 };
    let (mut grave, mut env) = (Polo::novo((f * 0.7).min(160.0), fs), 0.0);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            naipe.afinar(t.alt + vem * (1.0 - degrau(0.0, 0.07, x)), if curta { 0.0 } else { 0.13 * degrau(0.15, 0.6, x) }, x, fs);
            let corpo = if curta { 0.25 + 0.95 * (-x / 0.075).exp() } else { 0.78 + 0.22 * degrau(0.0, t.dur * 0.6, x) };
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur - 0.01, x) * corpo;
        }
        // A crina raspando: muito no ataque da nota curta, um fio na comprida.
        let crina = d.mm(1.0) * (0.04 + if curta { 0.5 * (-x / 0.010).exp() } else { 0.0 });
        let v = corte.baixa(naipe.soar() + crina);
        *o = grave.alta(0.5 * v + madeira.iter_mut().map(|(m, g)| *g * m.faixa(v)).sum::<f32>()) * env * 0.42;
    }
    s
}

fn metais(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let (ataque, solta) = (if t.dur < 0.25 { 0.016 } else { 0.045 }, 0.08);
    let mut s = vazio(t.dur + solta, fs);
    let mut naipe = Naipe::<3>::novo(0.04, d);
    let (mut corte, mut campana) = (Filtro::novo(f, 0.9, fs), Filtro::novo(1250.0, 0.9, fs));
    let vem = if t.de > 0.0 { t.de - t.alt } else { -0.45 };
    let mut env = 0.0;
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            // O lábio acha a nota por baixo, e o brilho sobe com a força do sopro: é o que faz o ouvido dizer "metal".
            naipe.afinar(t.alt + vem * (1.0 - degrau(0.0, 0.05, x)), 0.07 * degrau(0.3, 0.9, x), x, fs);
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur - 0.01, x) * (0.75 + 0.25 * (-x / 0.12).exp());
            corte.afinar((f * (1.2 + (1.5 + 7.0 * t.forca) * env * env)).min(8000.0), 0.9, fs);
        }
        let v = corte.baixa(naipe.soar());
        *o = env * (0.8 * v + 0.45 * campana.faixa(v)) * 0.42;
    }
    s
}

fn coro(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(t.dur + 0.13, fs);
    let vem = if t.de > 0.0 { t.de - t.alt } else { -0.6 };
    for v in 0..3 {
        let (erro, vel, ini) = (d.mm(0.08), TAU * d.entre(5.0, 6.0), d.entre(0.0, TAU));
        let atraso = (d.f() * 0.028 * fs) as usize;
        vocalizar(&mut s[atraso..], 1.26 + 0.12 * v as f32, d.f().to_bits() as u64, fs, |x| {
            let abre = degrau(0.012, 0.06, x);
            let solta = degrau(t.dur + 0.05, t.dur - 0.03, x);
            let treme = 0.16 * degrau(0.2, 0.6, x) * (x * vel + ini).sin();
            Boca {
                f0: hz(t.alt + erro + treme + vem * (1.0 - degrau(0.0, 0.07, x))),
                voz: mistura(0.35, 0.8, abre) * solta,
                sopro: 0.25 * abre * solta,
                f: [mistura(330.0, VA[0], abre), mistura(1450.0, VA[1], abre), VA[2]],
                nariz: 0.1,
                aspereza: 0.03,
                ..Default::default()
            }
        });
    }
    s
}

fn quadrada(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(t.dur + 0.03, fs);
    let vem = if t.de > 0.0 { t.de - t.alt } else { 0.0 };
    let (mut fase, mut passo, ini) = (d.f(), 0.0, d.entre(0.0, TAU));
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            passo = hz(t.alt + vem * (1.0 - degrau(0.0, 0.05, x)) + 0.18 * degrau(0.25, 0.5, x) * (x * 6.0 * TAU + ini).sin()) / fs;
        }
        fase += passo;
        fase -= fase.floor();
        let outra = fase + 0.25;
        let env = degrau(0.0, 0.002, x) * degrau(t.dur + 0.03, t.dur, x) * (0.55 + 0.45 * (-x / 0.12).exp());
        *o = (serra(fase, passo) - serra(outra - outra.floor(), passo)) * env * 0.22;
    }
    s
}

fn arpejo(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let vida = 0.26 * (262.0 / f).powf(0.3);
    let mut s = vazio((t.dur + 0.18).min(vida * 6.0), fs);
    let mut naipe = Naipe::<2>::novo(0.035, d);
    naipe.afinar(t.alt, 0.0, 0.0, fs);
    let mut corte = Filtro::novo(f, 1.5, fs);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            corte.afinar((180.0 + 1.3 * f + (600.0 + 3600.0 * t.forca) * (-x / 0.055).exp()).min(9000.0), 1.5, fs);
        }
        *o = corte.baixa(naipe.soar()) * degrau(0.0, 0.003, x) * (-x / vida).exp() * 0.62;
    }
    apagar(&mut s, 160.0, fs);
    s
}

fn pad(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let (ataque, solta) = ((t.dur * 0.35).min(0.9), 0.9);
    let mut s = vazio(t.dur + solta, fs);
    let mut naipe = Naipe::<4>::novo(0.085, d);
    let mut corte = [Filtro::novo(f, 0.6, fs), Filtro::novo(f, 0.9, fs)];
    let (onda, ini) = (TAU * d.entre(0.09, 0.17), d.entre(0.0, TAU));
    let (mut fase, mut env) = (d.f(), 0.0);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        if k % 16 == 0 {
            naipe.afinar(t.alt, 0.03, x * 0.2, fs);
            env = degrau(0.0, ataque, x) * degrau(t.dur + solta, t.dur, x);
            let abre = (330.0 + 700.0 * t.forca + 0.9 * f) * (1.0 + 0.35 * (x * onda + ini).sin()) * (0.55 + 0.45 * env);
            corte.iter_mut().zip([0.6, 0.9]).for_each(|(c, q)| c.afinar(abre, q, fs));
        }
        fase = (fase + f / fs).fract();
        let v = corte.iter_mut().fold(naipe.soar(), |v, c| c.baixa(v));
        *o = (0.75 * v + 0.35 * (fase * TAU).sin()) * env * 0.42;
    }
    s
}

fn sub(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let f = hz(t.alt);
    let mut s = vazio(t.dur + 0.07, fs);
    let (mut fase, mut corte) = (d.f() * 0.1, Filtro::novo(f * 5.0, 0.8, fs));
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        fase = (fase + f / fs).fract();
        // O seno enche o peito; o fio de serra é o que a caixa pequena consegue mostrar.
        let v = (fase * TAU).sin() + corte.baixa(serra(fase, f / fs)) * (0.30 + 0.35 * (-x / 0.09).exp());
        let env = degrau(0.0, 0.008, x) * degrau(t.dur + 0.06, t.dur - 0.01, x) * (0.72 + 0.28 * (-x / 0.15).exp());
        *o = (v * 1.3).tanh() * env * 0.42;
    }
    s
}

/// Pele batida cuja altura cai: (hertz, quanto acima começa, segundos dessa queda, segundos até sumir).
fn pele(s: &mut [f32], (f, sobe, cai, vida): (f32, f32, f32, f32), fs: f32) {
    let mut fase = 0.0f32;
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        fase += (f + sobe * (-x / cai).exp()) / fs;
        *o += (fase * TAU).sin() * (-6.9 * x / vida).exp() * degrau(0.0, 0.002, x);
    }
}

/// x = abafado, o = seco de bateria, O = fundo e comprido.
fn bumbo(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let (vida, clique) = [(0.16, 0.10), (0.30, 0.35), (1.0, 0.22)][t.alt.clamp(0.0, 2.0) as usize];
    let mut s = vazio(vida * 1.2, fs);
    pele(&mut s, (d.entre(47.0, 50.0), 130.0, 0.022, vida), fs);
    let mut feltro = Filtro::novo(1900.0, 0.8, fs);
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        *o = (*o * 1.6 + feltro.faixa(d.mm(1.0)) * clique * (-x / 0.006).exp()).tanh() * 0.62;
    }
    s
}

/// x = fantasma, o = normal, O = com o aro junto.
fn caixa(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let (corpo, cai) = [(0.25, 0.035), (0.6, 0.060), (0.8, 0.085)][t.alt.clamp(0.0, 2.0) as usize];
    let mut s = vazio(0.12 + cai * 4.0, fs);
    let k = d.entre(0.98, 1.02);
    ressoar(&mut s, &golpe(0.8, 0.5, d, fs), &[(188.0 * k, corpo, 0.12), (331.0 * k, corpo * 0.7, 0.08), (517.0 * k, corpo * 0.35, 0.05), (1650.0 * k, 0.2 * t.alt, 0.03)], fs);
    let (mut baixa, mut alta) = (Filtro::novo(2300.0, 0.7, fs), Filtro::novo(6200.0, 0.7, fs));
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        let r = d.mm(1.0) * degrau(0.0, 0.0015, x) * (0.6 * (-x / 0.012).exp() + 0.7 * (-x / cai).exp());
        *o += 0.45 * baixa.faixa(r) + 0.6 * alta.faixa(r);
    }
    s
}

/// x = fechado, o = meio aberto, O = aberto. Seis ondas quadradas que não se acertam soam a latão.
fn chimbal(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let vida = [0.022, 0.060, 0.24][t.alt.clamp(0.0, 2.0) as usize] * d.entre(0.9, 1.1);
    let mut s = vazio(vida * 5.0, fs);
    let mut fases = [0.0f32; 6].map(|_| d.f());
    let (mut corta, mut brilha) = (Filtro::novo(6800.0, 0.8, fs), Filtro::novo(9500.0, 0.9, fs));
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        let mut v = d.mm(1.6);
        for (fase, f) in fases.iter_mut().zip([411.0, 609.0, 739.0, 1045.0, 1080.0, 1600.0]) {
            *fase = (*fase + f / fs).fract();
            v += if *fase < 0.5 { 0.5 } else { -0.5 };
        }
        *o = (corta.alta(v) * 0.4 + brilha.faixa(v) * 0.6) * degrau(0.0, 0.001, x) * (-x / vida).exp() * 0.5;
    }
    s
}

fn prato(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    // Quem excita é ruído, e o desenho dele diz o toque: (segundos, força, para onde cresce, segundos até sumir).
    let (seg, v, cresce, vida) = match t.alt {
        a if a < 0.5 => (0.002, 0.55, -1.0, 0.7),
        // Baquetas macias rufando: a força dos toques vai crescendo até o fim da nota.
        a if a < 1.5 => (t.dur, 0.045, 2.0, 1.3),
        // O metal inteiro demora uns milésimos para acordar.
        _ => (0.035, 0.11, -1.0, 2.6),
    };
    let n = (seg * fs) as usize;
    let excita: Vec<f32> = (0..n).map(|k| { let x = k as f32 / n as f32; d.mm(v) * if cresce > 0.0 { x.powf(cresce) } else { 1.0 - x } }).collect();
    let mut s = vec![0.0; excita.len() + (vida * fs) as usize];
    // Quarenta modos soltos entre 300 Hz e 13 kHz: o agudo morre antes, e o que sobra é o "aaah".
    let modos: Vec<_> = (0..40)
        .map(|k| {
            let f = 320.0 * 41f32.powf((k as f32 + d.f()) / 40.0);
            (f, 0.05 * d.entre(0.5, 1.3) * degrau(200.0, 2600.0, f).max(0.18), vida * d.entre(0.6, 1.0) * (1500.0 / f).powf(0.35).min(1.2))
        })
        .collect();
    ressoar(&mut s, &excita, &modos, fs);
    s
}

fn zabumba(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    if t.alt < 0.5 {
        // Bacalhau: a vareta fina na pele de baixo.
        let mut s = vazio(0.16, fs);
        let k = d.entre(0.96, 1.04);
        ressoar(&mut s, &golpe(0.7, 0.8, d, fs), &[(312.0 * k, 0.42, 0.09), (498.0 * k, 0.26, 0.07), (842.0 * k, 0.16, 0.05), (1720.0, 0.10, 0.025)], fs);
        let mut f = Filtro::novo(2300.0, 0.9, fs);
        for (k, v) in s.iter_mut().enumerate() {
            *v += f.faixa(d.mm(0.5)) * (-(k as f32) / fs / 0.012).exp() * degrau(0.0, 0.0015, k as f32 / fs);
        }
        return s;
    }
    let aberta = t.alt > 1.5;
    let (f, v) = if aberta { (d.entre(71.0, 74.0), 0.50) } else { (d.entre(76.0, 80.0), 0.26) };
    let mut s = vazio(v * 1.3, fs);
    let (mut fase, mut macio) = (0.0f32, Polo::novo(420.0, fs));
    for (k, o) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        // A pele estica com a pancada e volta: a altura cai nos primeiros instantes.
        fase += f * (1.0 + 0.75 * (-x / 0.024).exp()) / fs;
        let corpo = (fase * TAU).sin() + 0.30 * (fase * TAU * 1.59).sin() * (-x / 0.035).exp() + 0.12 * (fase * TAU * 2.0).sin();
        let feltro = macio.baixa(d.mm(1.0)) * (-x / 0.010).exp() * 2.2;
        *o = (corpo * (-6.9 * x / v).exp() + feltro) * degrau(0.0, 0.003, x) * 0.7;
    }
    s
}

fn triangulo(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let aberto = t.alt > 1.5;
    let v = if aberto { 0.75 } else { 0.065 };
    let mut s = vazio(v * 1.1, fs);
    let modos: Vec<_> = [(1420.0, 0.10), (2870.0, 0.16), (3960.0, 0.12), (5140.0, 0.22), (6480.0, 0.14), (7910.0, 0.17), (9320.0, 0.10), (11_050.0, 0.08), (13_400.0, 0.05)]
        .iter()
        .map(|&(f, a)| (f * d.entre(0.998, 1.002), a * d.entre(0.6, 1.3), v * d.entre(0.6, 1.0)))
        .collect();
    ressoar(&mut s, &golpe(0.22, 0.4, d, fs), &modos, fs);
    s
}

fn ganza(d: &mut Dado, fs: f32) -> Vec<f32> {
    // Sementes: cada uma bate numa hora; juntas formam o "tch" que cresce e some.
    let mut s = vazio(0.13, fs);
    let (mut a, mut b) = (Filtro::novo(d.entre(5600.0, 6200.0), 1.4, fs), Filtro::novo(8800.0, 1.2, fs));
    let (sobe, desce) = (d.entre(0.014, 0.022), d.entre(0.020, 0.028));
    for (k, v) in s.iter_mut().enumerate() {
        let x = k as f32 / fs;
        let e = if x < sobe { (x / sobe).powi(2) } else { (-(x - sobe) / desce).exp() };
        let r = if d.chance(0.22) { d.mm(1.6) } else { 0.0 };
        *v = (a.faixa(r) + 0.6 * b.faixa(r)) * e;
    }
    s
}

fn pandeiro(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(0.28, fs);
    if t.alt > 1.5 {
        ressoar(&mut s, &golpe(3.0, 0.3, d, fs), &[(104.0, 0.55, 0.20), (171.0, 0.22, 0.10), (238.0, 0.10, 0.07)], fs);
    } else {
        ressoar(&mut s, &golpe(1.0, 0.5, d, fs), &[(330.0, 0.10, 0.05), (520.0, 0.06, 0.04)], fs);
    }
    // Platinelas: pares de latinhas que se tocam cada um na sua hora.
    let v = if t.alt > 1.5 { 0.010 } else { 0.045 };
    for _ in 0..6 {
        let i = (d.f() * 0.016 * fs) as usize;
        let modos: [_; 3] = std::array::from_fn(|_| (d.entre(4600.0, 11_500.0), v * d.entre(0.5, 1.2), d.entre(0.05, 0.12)));
        ressoar(&mut s[i..], &golpe(0.25, 0.5, d, fs), &modos, fs);
    }
    s
}

/// Pele de tambor de brinquedo numa lata de doce: pouca nota, muita chapa. O som da casa mora nos modos dela, que não
/// têm razão inteira entre si.
fn lata(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    let q = t.alt.clamp(0.0, 2.0) as usize;
    // Força e segundos da pele, e força da chapa.
    let (pele, vida, chapa) = [(0.06, 0.05, 0.55), (0.60, 0.13, 0.20), (0.75, 0.26, 0.26)][q];
    let k = d.entre(0.97, 1.03);
    let mut s = vazio([0.16, 0.24, 0.44][q], fs);
    ressoar(&mut s, &golpe([0.4, 1.9, 1.5][q], 0.4, d, fs), &[(220.0 * k, pele, vida), (351.0 * k, pele * 0.55, vida * 0.7), (164.8, pele * 0.6 * t.alt.min(1.0), vida)], fs);
    ressoar(&mut s, &golpe(0.4, 0.5, d, fs), &[(655.0 * k, chapa * 0.6, 0.085), (1090.0 * k, chapa * 0.7, 0.10), (1730.0 * k, chapa * 0.55, 0.075), (2620.0 * k, chapa * 0.4, 0.05), (4150.0 * k, chapa * 0.22, 0.03)], fs);
    // O fundo é solto: treme uma vez a cada volta da pele, sem o chiado fino que faria dele uma caixa de bateria.
    let (mut chia, mut fosco) = (Filtro::novo(1500.0, 1.3, fs), Polo::novo(3600.0, fs));
    for (n, o) in s.iter_mut().enumerate() {
        let x = n as f32 / fs;
        *o += fosco.baixa(chia.faixa(d.mm(1.0))) * 1.1 * pele * (TAU * 220.0 * k * x).sin().max(0.0).powi(2) * (-x / (0.2 * vida)).exp();
    }
    s
}

/// Dente de catraca: o latão estala, e a caixa em que ele está preso responde embaixo. `k` é a altura do dente e `peso`,
/// quanto da caixa se ouve.
pub fn dente(k: f32, peso: f32, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(0.14, fs);
    ressoar(&mut s, &golpe(0.3, 0.3, d, fs), &[(1480.0 * k, 0.34, 0.036), (2430.0 * k, 0.26, 0.028), (3950.0 * k, 0.16, 0.018), (6200.0, 0.06, 0.010)], fs);
    ressoar(&mut s, &golpe(0.9, 0.4, d, fs), &[(318.0 * k, 0.5 * peso, 0.045), (612.0 * k, 0.45 * peso, 0.035)], fs);
    s
}

/// Palmas de várias pessoas, nunca juntas de verdade.
pub fn palmas(maos: usize, d: &mut Dado, fs: f32) -> Vec<f32> {
    let mut s = vazio(0.2, fs);
    for _ in 0..maos {
        let (ini, cai) = (d.f() * 0.026, d.entre(0.006, 0.011));
        let (mut oco, mut pele) = (Filtro::novo(d.entre(1050.0, 1750.0), 2.0, fs), Filtro::novo(d.entre(2600.0, 3600.0), 0.9, fs));
        for (k, v) in s.iter_mut().enumerate().skip((ini * fs) as usize) {
            let x = k as f32 / fs - ini;
            let r = d.mm(1.0) * degrau(0.0, 0.0012, x) * ((-x / cai).exp() + 0.10 * (-x / 0.035).exp());
            *v += (oco.faixa(r) + 0.30 * pele.faixa(r)) * 0.8;
        }
    }
    s
}

fn fogo(t: Tecla, d: &mut Dado, fs: f32) -> Vec<f32> {
    if t.alt < 0.5 {
        let mut s = vazio(0.22, fs);
        let mut x = 0.0;
        for k in 0..1 + d.indice(4) {
            let f = d.entre(900.0, 2600.0);
            let v = 2.4 * d.entre(0.4, 1.0) / (1.0 + k as f32);
            ressoar(&mut s[(x * fs) as usize..], &golpe(d.entre(0.2, 0.7), 1.0, d, fs), &[(f, v, 0.018), (f * 2.3, v * 0.5, 0.010), (f * 0.31, v * 0.5, 0.030)], fs);
            x += d.entre(0.008, 0.045);
        }
        return s;
    }
    let mut s = vazio(t.dur, fs);
    let (mut grave, mut chama, mut treme) = ([Polo::novo(190.0, fs); 2], Filtro::novo(700.0, 0.6, fs), Polo::novo(9.0, fs));
    let n = s.len() as f32;
    for (k, v) in s.iter_mut().enumerate() {
        let x = k as f32 / n;
        let r = d.mm(1.0);
        let balanco = 1.0 + 26.0 * treme.baixa(d.mm(1.0));
        let fundo = grave.iter_mut().fold(r, |v, p| p.baixa(v));
        *v = (fundo * 2.8 * balanco + chama.faixa(r) * 0.05) * (x * PI).sin();
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::base::testes::altura;

    #[test]
    fn todo_instrumento_afinado_na_faixa() {
        let fs = 32_000.0;
        for &i in Inst::TODOS {
            let Some((a, b)) = i.faixa() else { continue };
            for k in 0..=4 {
                let alt = (a + (b - a) * k as f32 / 4.0).round();
                let s = i.tocar(Tecla { alt, dur: 0.6, forca: 0.8, de: 0.0 }, &mut Dado::novo(k), fs);
                let c = 1200.0 * (altura(&s[(0.08 * fs) as usize..], hz(alt), fs) / hz(alt)).log2();
                // Naipe e coro são gente demais para concordar, e a distorção faz duas cordas brigarem.
                let folga = if matches!(i, Inst::Coro | Inst::Cordas | Inst::Metais | Inst::Pad | Inst::Arpejo | Inst::Guitarra) { 25.0 } else { 9.0 };
                assert!(c.abs() < folga, "{i:?} na nota {alt}: {c:.1} centésimos fora");
            }
        }
    }

    #[test]
    fn toda_nota_e_finita_e_acaba_em_silencio() {
        for &i in Inst::TODOS {
            for toque in 0..3 {
                let alt = i.faixa().map_or(toque as f32, |f| (f.0 + f.1) / 2.0);
                let s = i.tocar(Tecla { alt, dur: 0.4, forca: 1.0, de: 0.0 }, &mut Dado::novo(toque), 32_000.0);
                let pico = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(s.iter().all(|v| v.is_finite()) && pico > 0.01 && pico < 4.0, "{i:?} toque {toque}: pico {pico}");
                assert!(s.last().unwrap().abs() < pico * 0.01, "{i:?} toque {toque}: corta no fim");
            }
        }
    }
}
