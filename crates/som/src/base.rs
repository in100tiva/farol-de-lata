//! Peças de base da síntese: sorteio, filtros, corpos que ressoam, corda dedilhada e contas de volume.
use std::f32::consts::{PI, TAU};

/// Taxa dos efeitos e da mesa ao vivo.
pub const TAXA: f32 = 48_000.0;

/// Dado de sortear valores (splitmix64): mesma semente, mesmo som em qualquer PC.
#[derive(Clone)]
pub struct Dado(u64);

impl Dado {
    pub fn novo(semente: u64) -> Self {
        Dado(semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    #[inline]
    fn u(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 32) as u32
    }
    /// 0.0 <= x < 1.0
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 / 16_777_216.0
    }
    #[inline]
    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Entre -a e +a. Com `a` = 1 é o ruído branco da casa.
    #[inline]
    pub fn mm(&mut self, a: f32) -> f32 {
        self.entre(-a, a)
    }
    pub fn indice(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

/// Decibéis para multiplicador.
pub fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

/// Altura MIDI (69 = lá 440) para hertz. Aceita fração.
pub fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

/// Transição suave de 0 a 1 entre `a` e `b` (aceita a > b).
#[inline]
pub fn degrau(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn mistura(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Valor numa linha quebrada de pontos (x, y), com cantos arredondados.
pub fn curva(pontos: &[(f32, f32)], x: f32) -> f32 {
    let i = pontos.partition_point(|p| p.0 <= x);
    match i {
        0 => pontos[0].1,
        i if i == pontos.len() => pontos[i - 1].1,
        i => mistura(pontos[i - 1].1, pontos[i].1, degrau(pontos[i - 1].0, pontos[i].0, x)),
    }
}

/// Filtro de um polo.
#[derive(Clone, Copy)]
pub struct Polo {
    y: f32,
    a: f32,
}

impl Polo {
    pub fn novo(fc: f32, fs: f32) -> Self {
        Polo { y: 0.0, a: 1.0 - (-TAU * fc / fs).exp() }
    }
    #[inline]
    pub fn baixa(&mut self, x: f32) -> f32 {
        self.y += self.a * (x - self.y);
        self.y
    }
    #[inline]
    pub fn alta(&mut self, x: f32) -> f32 {
        x - self.baixa(x)
    }
}

/// Filtro de estado variável (Andrew Simper): aceita mudar a frequência no meio do som sem estalar.
#[derive(Clone, Copy)]
pub struct Filtro {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    z1: f32,
    z2: f32,
}

impl Filtro {
    pub fn novo(fc: f32, q: f32, fs: f32) -> Self {
        let mut f = Filtro { k: 1.0, a1: 0.0, a2: 0.0, a3: 0.0, z1: 0.0, z2: 0.0 };
        f.afinar(fc, q, fs);
        f
    }
    pub fn afinar(&mut self, fc: f32, q: f32, fs: f32) {
        let g = (PI * (fc / fs).clamp(0.0001, 0.45)).tan();
        self.k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    /// (grave, faixa)
    #[inline]
    fn passo(&mut self, x: f32) -> (f32, f32) {
        let v3 = x - self.z2;
        let v1 = self.a1 * self.z1 + self.a2 * v3;
        let v2 = self.z2 + self.a2 * self.z1 + self.a3 * v3;
        self.z1 = 2.0 * v1 - self.z1;
        self.z2 = 2.0 * v2 - self.z2;
        (v2, v1)
    }
    /// Só o que está abaixo; com Q alto ganha um pico na frequência.
    #[inline]
    pub fn baixa(&mut self, x: f32) -> f32 {
        self.passo(x).0
    }
    /// Só a faixa em volta da frequência, com ganho 1 no centro.
    #[inline]
    pub fn faixa(&mut self, x: f32) -> f32 {
        self.passo(x).1 * self.k
    }
    #[inline]
    pub fn alta(&mut self, x: f32) -> f32 {
        let (g, f) = self.passo(x);
        x - self.k * f - g
    }
}

/// Golpe macio de `ms` milissegundos e área 1. Quanto mais longo, mais surdo o som do que ele acerta;
/// `aspero` (0..1) mistura a aspereza de feltro, dedo ou casca.
pub fn golpe(ms: f32, aspero: f32, d: &mut Dado, fs: f32) -> Vec<f32> {
    let n = ((ms * fs / 1000.0) as usize).max(2);
    (0..n).map(|k| (PI * (k as f32 + 0.5) / n as f32).sin().powi(2) * (1.0 + aspero * d.mm(2.0)) * 2.0 / n as f32).collect()
}

/// Corpo que ressoa: soma em `s` os modos (frequência, volume, tempo até -60 dB) excitados pelo golpe.
pub fn ressoar(s: &mut [f32], golpe: &[f32], modos: &[(f32, f32, f32)], fs: f32) {
    for &(f, v, t60) in modos.iter().filter(|m| m.0 < fs * 0.45) {
        // Conta em f64: em frequência baixa o f32 desafina o modo.
        let w = (TAU * f / fs) as f64;
        let r = 10f64.powf(-3.0 / (t60 * fs) as f64);
        let (c1, c2, g) = (2.0 * r * w.cos(), -r * r, v as f64 * w.sin());
        let (mut y1, mut y2) = (0.0, 0.0);
        let fim = golpe.len() + (t60 * 1.7 * fs) as usize;
        for (o, x) in s.iter_mut().zip(golpe.iter().copied().chain(std::iter::repeat(0.0))).take(fim) {
            let y = x as f64 * g + c1 * y1 + c2 * y2;
            y2 = y1;
            y1 = y;
            *o += y as f32;
        }
    }
}

/// Corda dedilhada (Karplus-Strong): o puxão corre numa linha de atraso e perde um pouco a cada volta.
/// `t60` é a duração da nota e `agudo` a duração do que ela tem em 3 kHz. Soma em `s`.
pub fn corda(s: &mut [f32], puxao: &[f32], f: f32, t60: f32, agudo: f32, fs: f32) {
    let w = TAU * f / fs;
    let wr = TAU * 3000.0 / fs;
    // Perda por volta escolhida para o agudo morrer no mesmo tempo em qualquer altura.
    let b = 2.0 * 6.908 / agudo / (f * wr * wr);
    let a = (2.0 * b + 1.0 - (4.0 * b + 1.0).sqrt()) / (2.0 * b);
    let mag = (1.0 - a) / (1.0 - 2.0 * a * w.cos() + a * a).sqrt();
    let g = (10f32.powf(-3.0 / (f * t60)) / mag).min(0.999_95);
    // Atraso inteiro + passa-tudo para a fração: afinação exata na fundamental.
    let total = fs / f - (a * w.sin()).atan2(1.0 - a * w.cos()) / w;
    let n = ((total - 0.5) as usize).max(1);
    let fr = total - n as f32;
    let c = (w * (1.0 - fr) * 0.5).sin() / (w * (1.0 + fr) * 0.5).sin();
    let mut linha = vec![0.0f32; n];
    let (mut i, mut lp, mut x1, mut y1) = (0, 0.0, 0.0, 0.0);
    for (o, x) in s.iter_mut().zip(puxao.iter().copied().chain(std::iter::repeat(0.0))) {
        let v = linha[i];
        y1 = c * v + x1 - c * y1;
        x1 = v;
        lp = (1.0 - a) * y1 + a * lp;
        let y = g * lp + x;
        linha[i] = y;
        i = if i + 1 == n { 0 } else { i + 1 };
        *o += y;
    }
}

/// Serra sem serrilhado digital (polyBLEP). `dt` é o avanço de fase por amostra.
#[inline]
pub fn serra(fase: f32, dt: f32) -> f32 {
    let v = 2.0 * fase - 1.0;
    if fase < dt {
        let t = fase / dt;
        v - (t + t - t * t - 1.0)
    } else if fase > 1.0 - dt {
        let t = (fase - 1.0) / dt;
        v - (t * t + t + t + 1.0)
    } else {
        v
    }
}

/// Bolha de água: nota curta que sobe enquanto some. Pingo, borbulho e respingo são só bolhas de tamanhos diferentes.
pub fn bolha(f: f32, dur: f32, fs: f32) -> Vec<f32> {
    let mut fase = 0.0f32;
    (0..(dur * 3.0 * fs) as usize)
        .map(|k| {
            let x = k as f32 / fs;
            fase += f * (1.0 + 0.27 * x / dur) / fs;
            (fase * TAU).sin() * degrau(0.0, 0.002, x) * (-x / dur * 2.2).exp()
        })
        .collect()
}

/// Abaixa o fim do som até zero em `ms` milissegundos.
pub fn apagar(s: &mut [f32], ms: f32, fs: f32) {
    let n = ((ms * fs / 1000.0) as usize).min(s.len());
    for (k, v) in s.iter_mut().rev().take(n).enumerate() {
        *v *= degrau(0.0, 1.0, k as f32 / n as f32);
    }
}

/// Força ouvida, em LUFS, da energia que `energia_ouvida` mede.
pub fn lufs(energia: f32) -> f32 {
    -0.691 + 10.0 * energia.max(1e-12).log10()
}

/// Filtro de audição da norma BS.1770: tira o grave que quase não se ouve e realça o agudo.
/// Devolve a energia média ouvida em cada bloco de `bloco` segundos, com passo de um quarto dele.
pub fn energia_ouvida(s: &[f32], bloco: f32, fs: f32) -> Vec<f32> {
    // Biquadros da norma, recalculados para qualquer taxa.
    let bi = |f0: f32, q: f32, vh: f32, vb: f32, vl: f32| {
        let k = (PI * f0 / fs).tan();
        let a0 = 1.0 + k / q + k * k;
        ([(vh + vb * k / q + vl * k * k) / a0, 2.0 * (vl * k * k - vh) / a0, (vh - vb * k / q + vl * k * k) / a0], [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0])
    };
    let vh = db(4.0);
    let filtros = [bi(1681.97, 0.7072, vh, vh.powf(0.499_667), 1.0), bi(38.135, 0.5003, 1.0, 0.0, 0.0)];
    let mut z = [[0.0f32; 2]; 2];
    let e: Vec<f32> = s
        .iter()
        .map(|&x| {
            let mut x = x;
            for ((b, a), z) in filtros.iter().zip(&mut z) {
                let y = b[0] * x + z[0];
                z[0] = b[1] * x - a[0] * y + z[1];
                z[1] = b[2] * x - a[1] * y;
                x = y;
            }
            x * x
        })
        .collect();
    let n = ((bloco * fs) as usize).clamp(4, e.len().max(4));
    let soma = |i: usize| e[i..(i + n).min(e.len())].iter().sum::<f32>() / n as f32;
    (0..=(e.len().saturating_sub(n)) / (n / 4)).map(|k| soma(k * (n / 4))).collect()
}

#[cfg(test)]
pub mod testes {
    use super::*;

    /// Altura (Hz) de um som perto de `perto`, pelo quanto a fase vira em 20 ms.
    pub fn altura(s: &[f32], perto: f32, fs: f32) -> f32 {
        let n = (0.12 * fs) as usize;
        let fase = |a: usize| {
            let (mut c, mut q) = (0.0f64, 0.0f64);
            for k in 0..n {
                let j = ((PI * k as f32 / n as f32).sin().powi(2) * s[a + k]) as f64;
                let w = std::f64::consts::TAU * perto as f64 * (a + k) as f64 / fs as f64;
                c += j * w.cos();
                q -= j * w.sin();
            }
            q.atan2(c)
        };
        let passo = (fs * 0.02) as usize;
        let v = (fase(passo) - fase(0)) as f32;
        let v = v - TAU * (v / TAU).round();
        perto + v / TAU * fs / passo as f32
    }

    #[test]
    fn corda_afinada_em_toda_a_faixa() {
        for midi in [40.0f32, 52.0, 64.0, 76.0, 84.0] {
            let mut s = vec![0.0; 24_000];
            let mut d = Dado::novo(3);
            corda(&mut s, &golpe(0.6, 0.0, &mut d, 32_000.0), hz(midi), 3.0, 0.8, 32_000.0);
            let c = 1200.0 * (altura(&s[2000..], hz(midi), 32_000.0) / hz(midi)).log2();
            assert!(c.abs() < 4.0, "nota {midi}: {c:.1} centésimos fora");
        }
    }

    #[test]
    fn modo_soa_na_frequencia_e_morre_no_tempo() {
        let mut s = vec![0.0; 48_000];
        ressoar(&mut s, &[1.0], &[(440.0, 0.5, 0.5)], TAXA);
        assert!((altura(&s, 440.0, TAXA) - 440.0).abs() < 1.0);
        let pico = |a: usize| s[a..a + 200].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let queda = 20.0 * (pico(12_000) / pico(0)).log10();
        assert!((queda + 30.0).abs() < 1.5, "em meio T60 caiu {queda} dB");
    }

    #[test]
    fn energia_ouvida_segue_a_norma() {
        // Seno de 997 Hz em fundo de escala, um canal: -3,01 LUFS pela BS.1770.
        let s: Vec<f32> = (0..96_000).map(|k| (TAU * 997.0 * k as f32 / TAXA).sin()).collect();
        let e = energia_ouvida(&s, 0.4, TAXA);
        let l = lufs(e[e.len() / 2]);
        assert!((l + 3.01).abs() < 0.1, "deu {l}");
    }
}
