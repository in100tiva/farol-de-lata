//! As contas do ouvido: o que dá para dizer de um som sem tocar.
use som::base::*;
use std::f32::consts::{PI, TAU};

/// As cinco faixas do equilíbrio: nome e até onde vai, em hertz.
pub const FAIXAS: [(&str, f32); 5] = [("grave", 150.0), ("corpo", 500.0), ("meio", 2000.0), ("brilho", 6000.0), ("ar", f32::MAX)];

/// Nota ouvida: começo e duração em segundos, altura MIDI.
pub struct Nota {
    pub t: f32,
    pub dur: f32,
    pub alt: f32,
}

pub struct Laudo {
    pub dur: f32,
    /// Maior amostra e maior pico entre amostras (quatro vezes a taxa), em dB.
    pub pico: f32,
    pub real: f32,
    /// LUFS do trecho mais alto (80 ms) e do som inteiro.
    pub forte: f32,
    pub media: f32,
    /// Quanto da energia que o ouvido percebe está em cada faixa, em %.
    pub faixas: [f32; 5],
    /// dB que somem numa caixa pequena, que não toca nada abaixo de 200 Hz.
    pub perde: f32,
    /// Milissegundos de silêncio antes e depois, e onde está o ponto mais alto.
    pub antes: f32,
    pub depois: f32,
    pub auge: f32,
    pub ataques: Vec<f32>,
    pub notas: Vec<Nota>,
    pub defeitos: Vec<String>,
}

/// Transformada rápida de Fourier, no lugar. O tamanho é potência de dois.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        if i < j {
            re.swap(i, j);
        }
    }
    let mut passo = 2;
    while passo <= n {
        for k in 0..passo / 2 {
            let (s, c) = (-TAU * k as f32 / passo as f32).sin_cos();
            for i in (k..n).step_by(passo) {
                let j = i + passo / 2;
                let (a, b) = (re[j] * c - im[j] * s, re[j] * s + im[j] * c);
                (re[j], im[j]) = (re[i] - a, im[i] - b);
                (re[i], im[i]) = (re[i] + a, im[i] + b);
            }
        }
        passo *= 2;
    }
}

/// Potência em cada raia de uma janela de `n` amostras em volta de `centro`: um seno de amplitude 1 dá 1.
pub fn espectro(s: &[f32], centro: usize, n: usize) -> Vec<f32> {
    let ini = centro as isize - n as isize / 2;
    let mut re: Vec<f32> = (0..n).map(|k| s.get((ini + k as isize) as usize).map_or(0.0, |v| v * (0.5 - 0.5 * (TAU * k as f32 / n as f32).cos()))).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    let g = (4.0 / n as f32).powi(2);
    (0..n / 2).map(|k| (re[k] * re[k] + im[k] * im[k]) * g).collect()
}

/// Volume integrado em LUFS, com as duas portas da norma (silêncio não conta).
pub fn integrado(blocos: &[f32]) -> f32 {
    let media = |piso: f32| {
        let b: Vec<f32> = blocos.iter().copied().filter(|e| lufs(*e) > piso).collect();
        lufs(b.iter().sum::<f32>() / b.len().max(1) as f32)
    };
    media(media(-70.0) - 10.0)
}

/// Energia ouvida em blocos, somando os canais.
pub fn blocos(canais: &[Vec<f32>], seg: f32, fs: f32) -> Vec<f32> {
    let e: Vec<Vec<f32>> = canais.iter().map(|c| energia_ouvida(c, seg, fs)).collect();
    (0..e[0].len()).map(|k| e.iter().map(|c| c[k]).sum()).collect()
}

pub fn em_db(x: f32) -> f32 {
    20.0 * x.max(1e-6).log10()
}

/// Maior pico da onda de verdade, que passa entre as amostras: interpola quatro vezes com seno cardinal.
fn pico_real(s: &[f32]) -> f32 {
    let pesos: Vec<[f32; 16]> = (1..4)
        .map(|q| {
            std::array::from_fn(|k| {
                let x = k as f32 - 7.0 - q as f32 / 4.0;
                (PI * x).sin() / (PI * x) * (0.5 + 0.5 * (PI * x / 8.0).cos())
            })
        })
        .collect();
    let entre = s.windows(16).filter(|w| w[7].abs().max(w[8].abs()) > 0.05).flat_map(|w| pesos.iter().map(|p| w.iter().zip(p).map(|(a, b)| a * b).sum::<f32>().abs()));
    entre.chain(s.iter().map(|v| v.abs())).fold(0.0, f32::max)
}

/// Curva A: o quanto o ouvido percebe de cada frequência, em potência.
fn curva_a(f: f32) -> f32 {
    let f2 = f * f;
    let r = 12194f32.powi(2) * f2 * f2 / ((f2 + 20.6f32.powi(2)) * ((f2 + 107.7f32.powi(2)) * (f2 + 737.9f32.powi(2))).sqrt() * (f2 + 12194f32.powi(2)));
    (r * 1.2589).powi(2)
}

fn equilibrio(s: &[f32], fs: f32) -> [f32; 5] {
    const N: usize = 4096;
    let mut soma = [0.0f32; 5];
    for centro in (0..s.len()).step_by(N / 2) {
        for (k, p) in espectro(s, centro, N).into_iter().enumerate().skip(1) {
            let f = k as f32 * fs / N as f32;
            soma[FAIXAS.iter().position(|x| f < x.1).unwrap()] += p * curva_a(f);
        }
    }
    let total = soma.iter().sum::<f32>().max(1e-20);
    soma.map(|v| 100.0 * v / total)
}

/// Onde algo novo começa: o espectro ganha força em muitas faixas de uma vez.
fn ataques(s: &[f32], fs: f32) -> Vec<f32> {
    const N: usize = 512;
    let salto = (fs * 0.004) as usize;
    let quadros: Vec<Vec<f32>> = (0..s.len() / salto + 1)
        .map(|q| {
            let e = espectro(s, q * salto, N);
            // Vinte faixas iguais para o ouvido, entre 90 Hz e 14 kHz.
            (0..20).map(|b| (90.0 * 1.287f32.powi(b), 90.0 * 1.287f32.powi(b + 1))).map(|(a, b)| e[((a / fs * N as f32) as usize).max(1)..].iter().take((((b - a) / fs * N as f32) as usize).max(1)).sum::<f32>()).collect()
        })
        .collect();
    let topo = quadros.iter().map(|q| q.iter().sum::<f32>()).fold(1e-12, f32::max);
    let nivel = |q: usize, b: usize| 10.0 * (quadros[q][b] / topo + 1e-5).log10();
    let sobe: Vec<f32> = (0..quadros.len()).map(|q| (0..20).map(|b| (nivel(q, b) - if q < 3 { -50.0 } else { nivel(q - 3, b) }).max(0.0)).sum::<f32>() / 20.0).collect();
    let mut a: Vec<f32> = vec![];
    for q in 0..sobe.len() {
        let perto = &sobe[q.saturating_sub(8)..(q + 9).min(sobe.len())];
        let fundo = &sobe[q.saturating_sub(40)..(q + 41).min(sobe.len())];
        let piso = 2.2 + 1.6 * fundo.iter().sum::<f32>() / fundo.len() as f32;
        // O salto cobre três quadros: o começo de verdade é antes do ponto em que ele aparece inteiro.
        let t = (q as f32 - 1.5).max(0.0) * salto as f32 / fs;
        if sobe[q] >= perto.iter().copied().fold(0.0, f32::max) && sobe[q] > piso && a.last().is_none_or(|u| t - u > 0.03) {
            a.push(t);
        }
    }
    a
}

/// A melodia: em cada instante, a nota cujos harmônicos juntos explicam mais do som.
fn melodia(s: &[f32], fs: f32) -> Vec<Nota> {
    const N: usize = 4096;
    let salto = (fs * 0.012) as usize;
    // De lá 1 a mi 7, em quartos de semitom.
    let alturas: Vec<f32> = (0..268).map(|k| 33.0 + k as f32 * 0.25).collect();
    let mut quadros: Vec<(f32, Option<f32>)> = vec![];
    for centro in (0..s.len()).step_by(salto) {
        let e: Vec<f32> = espectro(s, centro, N).into_iter().map(f32::sqrt).collect();
        let forca = e.iter().map(|v| v * v).sum::<f32>();
        let le = |f: f32| {
            let x = f / fs * N as f32;
            let i = x as usize;
            if i + 1 < e.len() { mistura(e[i], e[i + 1], x.fract()) } else { 0.0 }
        };
        let soma = |alt: f32| (1..=8).map(|h| 0.78f32.powi(h - 1) * le(hz(alt) * h as f32).sqrt()).sum::<f32>();
        let (alt, melhor) = alturas.iter().map(|&a| (a, soma(a))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        // Nota de verdade concentra a força nos seus harmônicos; ruído espalha.
        let dela: f32 = (1..=10).map(|h| hz(alt) * h as f32 / fs * N as f32).filter(|x| *x < e.len() as f32 - 3.0).map(|x| e[(x.round() as usize).saturating_sub(2)..x.round() as usize + 3].iter().map(|v| v * v).sum::<f32>()).sum();
        quadros.push((forca, (melhor > 0.0 && dela > 0.5 * forca).then_some(alt)));
    }
    let topo = quadros.iter().map(|q| q.0).fold(1e-12, f32::max);
    let limpo: Vec<Option<f32>> = quadros.iter().map(|q| q.1.filter(|_| q.0 > topo * 2e-3)).collect();
    let mut notas: Vec<Nota> = vec![];
    let mut i = 0;
    while i < limpo.len() {
        let Some(a) = limpo[i] else {
            i += 1;
            continue;
        };
        let n = limpo[i..].iter().take_while(|x| x.is_some_and(|x| (x - a).abs() < 0.8)).count();
        let t = |q: usize| (q * salto) as f32 / fs;
        if n >= 5 {
            let mut v: Vec<f32> = limpo[i..i + n].iter().flatten().copied().collect();
            v.sort_by(f32::total_cmp);
            notas.push(Nota { t: t(i), dur: t(n), alt: v[n / 2] });
        }
        i += n;
    }
    notas
}

/// Quanto o salto na emenda de um laço é maior que os saltos em volta dela. Até 1, ninguém ouve.
pub fn emenda(s: &[f32]) -> f32 {
    let n = s.len();
    // A segunda diferença mostra o estalo e ignora a onda grave que só está passando.
    let quina = |i: usize| (s[(i + n - 1) % n] - 2.0 * s[i % n] + s[(i + 1) % n]).abs();
    let volta = (n - 3000..n - 2).chain(n + 2..n + 3000).map(quina).fold(1e-9, f32::max);
    quina(n - 1).max(quina(n)) / volta
}

/// Mede um som. `canais` tem um ou dois lados; `curto` é o que toca uma vez e acaba (efeito).
pub fn examinar(canais: &[Vec<f32>], fs: f32, curto: bool) -> Laudo {
    let n = canais[0].len();
    let s: Vec<f32> = (0..n).map(|k| canais.iter().map(|c| c[k]).sum::<f32>() / canais.len() as f32).collect();
    let pico = canais.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
    let real = canais.iter().map(|c| pico_real(c)).fold(0.0, f32::max);
    let sem_grave: Vec<Vec<f32>> = canais.iter().map(|c| { let mut f = [Filtro::novo(200.0, 0.7, fs); 2]; c.iter().map(|x| f.iter_mut().fold(*x, |x, f| f.alta(x))).collect() }).collect();
    let topo = |c: &[Vec<f32>]| lufs(blocos(c, 0.08, fs).into_iter().fold(0.0, f32::max));
    let forte = topo(canais);
    let vivo = |piso: f32| move |v: &f32| v.abs() > piso;
    let ms = |k: usize| k as f32 / fs * 1000.0;
    let janela = (fs * 0.005) as usize;
    let auge = (0..n / janela).max_by(|&a, &b| { let e = |q: usize| s[q * janela..(q + 1) * janela].iter().map(|v| v * v).sum::<f32>(); e(a).total_cmp(&e(b)) }).unwrap_or(0) * janela;
    let mut l = Laudo {
        dur: n as f32 / fs,
        pico: em_db(pico),
        real: em_db(real),
        forte,
        media: integrado(&blocos(canais, 0.4, fs)),
        faixas: equilibrio(&s, fs),
        perde: forte - topo(&sem_grave),
        antes: ms(s.iter().position(vivo(pico * 0.01)).unwrap_or(n)),
        depois: ms(n - 1 - s.iter().rposition(vivo(pico * 0.001)).unwrap_or(0)),
        auge: ms(auge),
        ataques: ataques(&s, fs),
        notas: melodia(&s, fs),
        defeitos: vec![],
    };
    let mut acusa = |ruim: bool, qual: String| if ruim { l.defeitos.push(qual) };
    let colado = canais.iter().any(|c| c.windows(3).any(|w| w.iter().all(|v| v.abs() > 0.985)));
    acusa(colado || l.real > -1.0, format!("estoura: pico real de {:.1} dB, o teto é -1", l.real));
    let centro = s.iter().sum::<f32>() / n as f32;
    acusa(centro.abs() > 0.002, format!("fora do centro: a média é {centro:.4}, e devia ser 0"));
    acusa(l.perde > 8.0, format!("some em caixa pequena: perde {:.0} dB sem o que está abaixo de 200 Hz", l.perde));
    acusa(l.faixas[4] > 80.0, "fino: quase tudo acima de 6 kHz".into());
    if curto {
        acusa(l.antes > 50.0, format!("atrasado: {:.0} ms de silêncio antes", l.antes));
        acusa(l.depois > 120.0, format!("rabo mudo: {:.0} ms de silêncio no fim", l.depois));
        acusa(s[0].abs() > 0.02 || s[n - 1].abs() > 0.004, "estala na ponta: não começa e acaba em zero".into());
    }
    l
}

/// O quanto dois sons são diferentes, em dB: a média da distância entre os dois retratos, em 12 instantes e 24 faixas.
/// Conta como mudam a altura, o desenho no tempo e o brilho; não conta volume.
pub fn diferenca(a: &[f32], b: &[f32], fs: f32) -> f32 {
    const N: usize = 1024;
    let n = a.len().max(b.len());
    let mapa = |s: &[f32]| -> Vec<f32> {
        let m: Vec<f32> = (0..12)
            .flat_map(|q| {
                let e = espectro(s, (2 * q + 1) * n / 24, N.max((n / 12).next_power_of_two() / 2));
                let r = fs / (e.len() * 2) as f32;
                (0..24).map(move |b| (90.0 * 1.235f32.powi(b), 90.0 * 1.235f32.powi(b + 1))).map(move |(lo, hi)| e[(lo / r) as usize..((hi / r) as usize + 1).min(e.len())].iter().sum::<f32>()).collect::<Vec<_>>()
            })
            .collect();
        let topo = m.iter().copied().fold(1e-12, f32::max);
        m.into_iter().map(|v| (10.0 * (v / topo).max(1e-9).log10()).max(-45.0)).collect()
    };
    let pares: Vec<f32> = mapa(a).into_iter().zip(mapa(b)).filter(|(x, y)| x.max(*y) > -40.0).map(|(x, y)| (x - y).abs()).collect();
    pares.iter().sum::<f32>() / pares.len().max(1) as f32
}
