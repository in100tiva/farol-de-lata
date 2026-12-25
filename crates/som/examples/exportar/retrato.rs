//! O retrato de um som: a onda em cima e, embaixo, quais frequências soam em cada instante (quanto mais claro, mais
//! forte). Traço laranja é a nota ouvida; risquinho na régua é um ataque.
use crate::laudo::{Laudo, em_db, espectro};
use som::base::{degrau, hz, mistura};
use std::path::Path;

const LARGURA: usize = 1400;
const ESQUERDA: usize = 58;
const DIREITA: usize = 14;
const UTIL: usize = LARGURA - ESQUERDA - DIREITA;
/// Grave e agudo do retrato, em hertz, e quantos dB cabem do claro ao escuro.
const ALCANCE: (f32, f32) = (40.0, 16_000.0);
const FUNDO_DB: f32 = 65.0;
/// Segundos que cabem numa linha: o que passa disso continua na linha de baixo.
const LINHA: f32 = 26.0;

type Cor = [u8; 3];
const PAPEL: Cor = [0x19, 0x19, 0x19];
const GRADE: Cor = [0x30, 0x30, 0x30];
const APAGADO: Cor = [0x9c, 0x9c, 0x9c];
const TINTA: Cor = [0xef, 0xef, 0xef];
const ONDA: Cor = [0x33, 0x8c, 0xed];
const NOTA: Cor = [0xe7, 0x66, 0x24];
const RAMPA: [Cor; 6] = [PAPEL, [0x0e, 0x3d, 0x7e], [0x17, 0x57, 0xac], ONDA, [0x84, 0xb9, 0xf3], [0xcc, 0xe3, 0xfd]];

/// Letras de 5 por 7: cada byte é uma coluna, com o bit mais baixo em cima.
const LETRAS: &str = " !#%+,-./0123456789:ABCDEFGHIJKLMNOPQRSTUVWXYZ_";
#[rustfmt::skip]
const DESENHOS: [u64; 47] = [
    0, 0x00005F0000, 0x147F147F14, 0x2313086462, 0x08083E0808, 0x0050300000, 0x0808080808, 0x0060600000, 0x2010080402,
    0x3E5149453E, 0x00427F4000, 0x4261514946, 0x2141454B31, 0x1814127F10, 0x2745454539, 0x3C4A494930, 0x0171090503, 0x3649494936, 0x064949291E, 0x0036360000,
    0x7E1111117E, 0x7F49494936, 0x3E41414122, 0x7F4141221C, 0x7F49494941, 0x7F09090901, 0x3E4149497A, 0x7F0808087F, 0x00417F4100, 0x2040413F01, 0x7F08142241,
    0x7F40404040, 0x7F020C027F, 0x7F0408107F, 0x3E4141413E, 0x7F09090906, 0x3E4151215E, 0x7F09192946, 0x4649494931, 0x01017F0101, 0x3F4040403F, 0x1F2040201F,
    0x3F4038403F, 0x6314081463, 0x0708700807, 0x6151494543, 0x4040404040,
];

struct Quadro {
    alto: usize,
    p: Vec<u8>,
}

impl Quadro {
    fn ponto(&mut self, x: usize, y: usize, cor: Cor) {
        if x < LARGURA && y < self.alto {
            let i = (y * LARGURA + x) * 3;
            self.p[i..i + 3].copy_from_slice(&cor);
        }
    }
    fn caixa(&mut self, x: usize, y: usize, l: usize, a: usize, cor: Cor) {
        (y..y + a).for_each(|y| (x..x + l).for_each(|x| self.ponto(x, y, cor)));
    }
    /// Escreve sem acento, em maiúsculas. Devolve onde a linha acabou.
    fn texto(&mut self, x: usize, y: usize, texto: &str, tamanho: usize, cor: Cor) -> usize {
        for (k, c) in texto.to_uppercase().chars().enumerate() {
            let desenho = LETRAS.chars().position(|l| l == c).map_or(0, |i| DESENHOS[i]);
            for bit in (0..40).filter(|b| desenho >> b & 1 == 1) {
                self.caixa(x + (k * 6 + 4 - bit / 8) * tamanho, y + (bit % 8) * tamanho, tamanho, tamanho, cor);
            }
        }
        x + texto.chars().count() * 6 * tamanho
    }
}

fn rampa(x: f32) -> Cor {
    let x = x.clamp(0.0, 1.0) * (RAMPA.len() - 1) as f32;
    let i = (x as usize).min(RAMPA.len() - 2);
    std::array::from_fn(|c| mistura(RAMPA[i][c] as f32, RAMPA[i + 1][c] as f32, x - i as f32) as u8)
}

pub fn nome_da_nota(alt: f32) -> String {
    let m = alt.round() as i32;
    format!("{}{}", ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][m.rem_euclid(12) as usize], m.div_euclid(12) - 1)
}

/// Desenha os trechos (nome, onda em mono, laudo) lado a lado na mesma escala de tempo e grava o PNG.
pub fn desenhar(caminho: &Path, titulo: &str, trechos: &[(String, Vec<f32>, &Laudo)], fs: f32) {
    // Um filme só, com um respiro entre os trechos.
    let respiro = if trechos.len() > 1 { trechos.iter().map(|t| t.1.len()).max().unwrap() / 14 + 600 } else { 0 };
    let (mut filme, mut comecos) = (vec![], vec![]);
    for (_, s, _) in trechos {
        comecos.push(filme.len());
        filme.extend(s);
        filme.resize(filme.len() + respiro, 0.0);
    }
    filme.truncate(filme.len() - respiro);
    let total = filme.len() as f32 / fs;
    let linhas = (total / LINHA).ceil() as usize;
    let seg = total / linhas as f32;
    let (alto_onda, alto) = if linhas == 1 { (100, 460) } else { (44, 250) };
    let passo = alto_onda + alto + 40;
    let mut q = Quadro { alto: 34 + linhas * passo, p: vec![] };
    q.p = PAPEL.repeat(LARGURA * q.alto);
    q.texto(ESQUERDA, 9, titulo, 2, TINTA);
    for x in 0..100 {
        q.caixa(LARGURA - DIREITA - 170 + x, 12, 1, 9, rampa(x as f32 / 99.0));
    }
    q.texto(LARGURA - DIREITA - 230, 13, &format!("-{FUNDO_DB} DB"), 1, APAGADO);
    q.texto(LARGURA - DIREITA - 62, 13, "MAIS FORTE", 1, APAGADO);

    let por_px = seg * fs / UTIL as f32;
    let y_de = |f: f32| (1.0 - (f / ALCANCE.0).ln() / (ALCANCE.1 / ALCANCE.0).ln()) * alto as f32;
    let f_de = |y: f32| ALCANCE.0 * (ALCANCE.1 / ALCANCE.0).powf(1.0 - y / alto as f32);
    // Janela comprida separa notas graves; curta mostra a hora certa do agudo. Nunca menor que um pixel e meio.
    let janelas = [if seg > 6.0 { 8192 } else { 4096 }, 2048, 512].map(|n: usize| n.max((por_px * 1.5) as usize).next_power_of_two());
    let mut mapa = vec![-200.0f32; linhas * UTIL * alto];
    for x in 0..linhas * UTIL {
        let e = janelas.map(|n| espectro(&filme, ((x as f32 + 0.5) * por_px) as usize, n));
        for y in 0..alto {
            let (f, a, b) = (f_de(y as f32 + 0.5), f_de(y as f32 + 1.0), f_de(y as f32));
            let le = |i: usize| {
                let r = fs / janelas[i] as f32;
                let (a, b) = ((a / r).round() as usize, (b / r).round() as usize);
                let raias = &e[i][a.min(e[i].len() - 1)..(b.max(a + 1)).min(e[i].len())];
                raias.iter().sum::<f32>() / raias.len().max(1) as f32
            };
            // Uma janela passa a vez à outra em volta de 300 Hz e de 2 kHz.
            let (t, u) = (degrau(200.0, 420.0, f), degrau(1400.0, 2800.0, f));
            let v = if u > 0.0 { mistura(le(1), le(2), u) } else { mistura(le(0), le(1), t) };
            // Três dB a mais por oitava: assim um som equilibrado para o ouvido fica claro por igual.
            mapa[x * alto + y] = 10.0 * (v.max(1e-20) * f / 1000.0).log10();
        }
    }
    let topo = mapa.iter().copied().fold(-190.0, f32::max);
    let pico = filme.iter().fold(1e-6f32, |m, v| m.max(v.abs()));

    for linha in 0..linhas {
        let (y_onda, y_mapa) = (34 + linha * passo, 34 + linha * passo + alto_onda + 10);
        for x in 0..UTIL {
            let c = linha * UTIL + x;
            for y in 0..alto {
                q.ponto(ESQUERDA + x, y_mapa + y, rampa(1.0 + (mapa[c * alto + y] - topo) / FUNDO_DB));
            }
            let trecho = &filme[((c as f32 * por_px) as usize).min(filme.len() - 1)..(((c + 1) as f32 * por_px) as usize + 1).min(filme.len())];
            let (a, b) = trecho.iter().fold((0.0f32, 0.0f32), |m, v| (m.0.min(*v), m.1.max(*v)));
            let em = |v: f32| ((0.5 - 0.48 * v / pico) * alto_onda as f32) as usize;
            q.caixa(ESQUERDA + x, y_onda + em(b), 1, em(a) - em(b) + 1, ONDA);
        }
        for (f, nome) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1K"), (2000.0, "2K"), (5000.0, "5K"), (10_000.0, "10K")] {
            let y = y_mapa + y_de(f) as usize;
            q.texto(ESQUERDA - 8 - nome.len() * 6, y - 3, nome, 1, APAGADO);
            (0..UTIL).step_by(6).for_each(|x| q.ponto(ESQUERDA + x, y, GRADE));
        }
        let cada = [0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0].into_iter().find(|c| c / seg * UTIL as f32 > 52.0).unwrap_or(5.0);
        // A régua conta do começo de cada trecho.
        for (&ini, (nome, s, l)) in comecos.iter().zip(trechos) {
            let onde = |t: f32| ((ini as f32 + t * fs) / por_px) as usize;
            let aqui = |x: usize| (x / UTIL == linha && x < linhas * UTIL).then_some(ESQUERDA + x % UTIL);
            for k in 0..=(s.len() as f32 / fs / cada) as usize {
                let t = k as f32 * cada;
                if let Some(x) = aqui(onde(t)) {
                    q.caixa(x, y_mapa + alto, 1, 4, APAGADO);
                    let texto = if k == 0 && !nome.is_empty() { nome.clone() } else { format!("{t:.*}", if cada < 0.1 { 2 } else if cada < 1.0 { 1 } else { 0 }) };
                    q.texto(x, y_mapa + alto + 8, &texto, 1, if k == 0 { TINTA } else { APAGADO });
                }
            }
            l.ataques.iter().filter_map(|t| aqui(onde(*t))).for_each(|x| q.caixa(x, y_mapa - 8, 1, 6, TINTA));
            let mut livre = 0;
            for n in &l.notas {
                let (Some(x), y) = (aqui(onde(n.t)), y_mapa + y_de(hz(n.alt)).max(11.0) as usize) else { continue };
                q.caixa(x, y, ((n.dur * fs / por_px) as usize).max(2).min(ESQUERDA + UTIL - x), 2, NOTA);
                if x >= livre {
                    livre = q.texto(x, y - 11, &nome_da_nota(n.alt), 1, NOTA) + 4;
                }
            }
        }
        q.texto(4, y_onda + alto_onda / 2 - 3, &format!("{:.0} DB", em_db(pico)), 1, APAGADO);
        q.texto(4, y_mapa + 2, "HZ", 1, APAGADO);
    }

    let arquivo = std::io::BufWriter::new(std::fs::File::create(caminho).expect("não consegui criar o PNG"));
    let mut png = png::Encoder::new(arquivo, LARGURA as u32, q.alto as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    png.write_header().and_then(|mut p| p.write_image_data(&q.p)).expect("não consegui gravar o PNG");
}
