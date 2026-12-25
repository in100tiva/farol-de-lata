//! O ouvido de quem não ouve: grava cada som em WAV, mede, acusa defeito e desenha o retrato. Nada aqui toca.
//! Como ler o que sai: `docs/guia-do-som.md`.
//!
//!     cargo run --release -p som --example exportar                 o que existe
//!     cargo run --release -p som --example exportar -- Golpe mar    laudo, WAV e retrato de cada nome (ou `todos`)
//!     ... -- partitura Titulo          a peça em texto, compasso por compasso
//!     ... -- pesos Titulo              quanto cada músico pesa
//!     ... -- solo Titulo Flauta        um músico sozinho
//!     ... -- banda [Piano]             seis notas de cada instrumento: volume e afinação
//!     ... -- vivo                      meio minuto de jogo saindo pela mesa, e dois segundos com tudo ao mesmo tempo
//!     ... -- medir                     tempo da síntese, memória e custo do fio de áudio
mod laudo;
mod retrato;

use laudo::{FAIXAS, Laudo, blocos, diferenca, em_db, emenda, examinar, integrado};
use retrato::{desenhar, nome_da_nota};
use som::ambiente::{CAMADAS, TAXA_AMBIENTE};
use som::banco::{Banco, MUSICAS};
use som::base::{Dado, TAXA, energia_ouvida, hz, lufs};
use som::efeitos::{laco, variantes};
use som::fila::fila;
use som::instrumentos::{Inst, Tecla};
use som::mesa::{Mesa, Painel, Pedido};
use som::musicas::peca;
use som::partitura::TAXA_MUSICA;
use som::voz::Fala;
use som::{Ambiente, Efeito, Humor, Musica, Som, Voz, sintetizar, sintetizar_musica};
use std::fmt::Debug;
use std::path::PathBuf;
use std::process::exit;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [] => listar(),
        ["partitura", m] => println!("{}", peca(acha(Musica::TODOS, m)).texto()),
        ["pesos", m] => pesos(acha(Musica::TODOS, m)),
        ["solo", m, i] => solo(acha(Musica::TODOS, m), acha(Inst::TODOS, i)),
        ["banda"] => Inst::TODOS.iter().for_each(|&i| banda(i)),
        ["banda", i] => banda(acha(Inst::TODOS, i)),
        ["vivo"] => vivo(),
        ["medir"] => medir(),
        _ => {
            let todos = tudo();
            let quer: Vec<&Item> = if args == ["todos"] { todos.iter().collect() } else { args.iter().map(|a| todos.iter().find(|i| i.nome().eq_ignore_ascii_case(a)).unwrap_or_else(|| nao_achei(a))).collect() };
            quer.into_iter().for_each(Item::exportar);
            println!("\nWAV e retrato (PNG) em {}", pasta().display());
        }
    }
}

fn nao_achei(nome: &str) -> ! {
    eprintln!("não conheço '{nome}': rode sem nada para ver os nomes");
    exit(1)
}

fn acha<T: Copy + Debug>(todos: &[T], nome: &str) -> T {
    todos.iter().copied().find(|t| format!("{t:?}").eq_ignore_ascii_case(nome)).unwrap_or_else(|| nao_achei(nome))
}

/// Uma pasta `sons` ao lado das outras saídas do cargo.
fn pasta() -> PathBuf {
    let exe = std::env::current_exe().expect("sem caminho do programa");
    let alvo = exe.ancestors().find(|p| p.join("CACHEDIR.TAG").exists()).unwrap_or(exe.ancestors().nth(1).unwrap());
    let p = alvo.join("sons");
    std::fs::create_dir_all(&p).expect("não consegui criar a pasta");
    p
}

/// O que se pode pedir pelo nome.
enum Item {
    Efeito(Efeito),
    Camada(usize),
    Musica(Musica),
    Fala(Humor),
}

fn tudo() -> Vec<Item> {
    let efeitos = Efeito::TODOS.iter().map(|&e| Item::Efeito(e));
    efeitos.chain((0..CAMADAS).map(Item::Camada)).chain(Musica::TODOS.iter().map(|&m| Item::Musica(m))).chain(Humor::TODOS.iter().map(|&h| Item::Fala(h))).collect()
}

fn listar() {
    let nomes = |f: fn(&Item) -> bool| tudo().iter().filter(|i| f(i)).map(Item::nome).collect::<Vec<_>>().join(" ");
    println!("efeitos:  {}", nomes(|i| matches!(i, Item::Efeito(_))));
    println!("ambiente: {}", nomes(|i| matches!(i, Item::Camada(_))));
    println!("músicas:  {}", nomes(|i| matches!(i, Item::Musica(_))));
    println!("falas:    {}", nomes(|i| matches!(i, Item::Fala(_))));
    println!("banda:    {}", Inst::TODOS.iter().map(|i| format!("{i:?}")).collect::<Vec<_>>().join(" "));
    println!("\nexportar <nomes> | todos | partitura <música> | pesos <música> | solo <música> <instrumento> | banda [instrumento] | vivo | medir");
}

impl Item {
    fn nome(&self) -> String {
        match self {
            Item::Efeito(e) => format!("{e:?}"),
            Item::Camada(k) => Ambiente::CAMADAS[*k].0.into(),
            Item::Musica(m) => format!("{m:?}"),
            Item::Fala(h) => format!("Fala{h:?}"),
        }
    }

    fn exportar(&self) {
        let nome = self.nome();
        match self {
            Item::Efeito(e) => {
                let todas: Vec<Vec<f32>> = (0..variantes(*e)).map(|v| sintetizar(*e, v)).collect();
                laudos(&nome, todas, TAXA, !laco(*e));
            }
            Item::Fala(h) => {
                let voz = |(k, tom): (usize, f32)| {
                    let mut f = Fala::nova(Voz { tom, aspereza: 0.2, velocidade: 1.0, nasal: 0.2 }, *h, 7, k as u64 + 1, TAXA);
                    std::iter::from_fn(|| f.mais()).flatten().collect()
                };
                laudos(&nome, [0.6, 1.0, 1.4, 1.8].into_iter().enumerate().map(voz).collect(), TAXA, true);
            }
            Item::Camada(k) => comprido(&nome, vec![Ambiente::CAMADAS[*k].1().iter().map(|v| *v as f32 / 32768.0).collect()], TAXA_AMBIENTE, true),
            Item::Musica(m) => {
                let s = sintetizar_musica(*m);
                comprido(&nome, (0..2).map(|c| s.iter().map(|q| q[c]).collect()).collect(), TAXA_MUSICA, true);
            }
        }
    }
}

fn cabecalho() {
    println!("      {:>6} {:>6} {:>6} {:>6} {:>6} | {} | {:>8} {:>6} {:>6} {:>6}", "seg", "pico", "real", "forte", "média", FAIXAS.map(|f| format!("{:>6}", f.0)).join(" "), "sem grave", "antes", "auge", "depois");
}

fn linha(nome: &str, l: &Laudo) {
    let faixas = l.faixas.map(|v| format!("{v:>5.0}%")).join(" ");
    println!("{nome:<5} {:>6.2} {:>6.1} {:>6.1} {:>6.1} {:>6.1} | {faixas} | {:>6.1} dB {:>3.0} ms {:>3.0} ms {:>3.0} ms", l.dur, l.pico, l.real, l.forte, l.media, -l.perde, l.antes, l.auge, l.depois);
}

/// Laudo, WAV e retrato de um som curto, com todas as variantes.
fn laudos(nome: &str, todas: Vec<Vec<f32>>, fs: f32, curto: bool) {
    let l: Vec<Laudo> = todas.iter().map(|s| examinar(std::slice::from_ref(s), fs, curto)).collect();
    println!("\n{nome}{}", if curto { "" } else { " (laço)" });
    cabecalho();
    for (v, l) in l.iter().enumerate() {
        linha(&format!("  v{v}"), l);
        let ataques: Vec<String> = l.ataques.iter().take(12).map(|t| format!("{t:.2}")).collect();
        let notas: Vec<String> = l.notas.iter().take(12).map(|n| format!("{} {:.2}", nome_da_nota(n.alt), n.dur)).collect();
        println!("        ataques {}   notas {}", ataques.join(" "), notas.join(", "));
        l.defeitos.iter().for_each(|d| println!("      ! {d}"));
    }
    if !curto {
        costura(&todas);
    }
    let pares = (0..todas.len()).flat_map(|a| (a + 1..todas.len()).map(move |b| (a, b)));
    if let Some((d, a, b)) = pares.map(|(a, b)| (diferenca(&todas[a], &todas[b], fs), a, b)).min_by(|x, y| x.0.total_cmp(&y.0)) {
        println!("  as duas variantes mais parecidas (v{a} e v{b}) diferem {d:.1} dB{}", if d < 1.5 { "   ! parecidas demais" } else { "" });
    }
    let (pico, forte) = (l.iter().map(|l| l.pico).fold(-99.0, f32::max), l.iter().map(|l| l.forte).fold(-99.0, f32::max));
    let mut tudo = vec![];
    for s in &todas {
        tudo.extend(s);
        tudo.resize(tudo.len() + (0.12 * fs) as usize, 0.0);
    }
    gravar(nome, &tudo, 1, fs);
    let trechos: Vec<_> = todas.into_iter().zip(&l).enumerate().map(|(v, (s, l))| (format!("V{v}"), s, l)).collect();
    desenhar(&pasta().join(format!("{nome}.png")), &format!("{nome}   {} VARIANTES   PICO {pico:.1} DB   FORTE {forte:.1} LUFS", trechos.len()), &trechos, fs);
}

/// A volta do fim para o começo de cada laço.
fn costura(lacos: &[Vec<f32>]) {
    let saltos: Vec<f32> = lacos.iter().map(|s| emenda(s)).collect();
    let texto: Vec<String> = saltos.iter().map(|s| format!("{s:.2}")).collect();
    println!("  emenda: salto de {} vezes o normal{}", texto.join(", "), if saltos.iter().any(|s| *s > 1.0) { "   ! estala a cada volta" } else { " (até 1 ninguém ouve)" });
}

/// O mesmo para o que é comprido. `laco` é o que soa sem parar: camada de ambiente e música.
fn comprido(nome: &str, canais: Vec<Vec<f32>>, fs: f32, laco: bool) {
    let l = examinar(&canais, fs, false);
    println!("\n{nome}");
    cabecalho();
    linha("", &l);
    let b = blocos(&canais, 0.4, fs);
    let partes: Vec<String> = b.chunks(b.len().div_ceil(20)).map(|c| format!("{:.0}", lufs(c.iter().sum::<f32>() / c.len() as f32))).collect();
    println!("  força a cada {:.1} s: {}", l.dur / partes.len() as f32, partes.join(" "));
    println!("  {:.1} ataques por segundo", l.ataques.len() as f32 / l.dur);
    if laco {
        costura(&canais);
    }
    if let [e, d] = &canais[..] {
        let soma = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
        println!("  lados: {:.2} iguais (1 = mono; abaixo de 0 some em alto-falante único)", soma(e, d) / (soma(e, e) * soma(d, d)).sqrt());
    }
    let notas: Vec<String> = l.notas.iter().filter(|n| n.dur > 0.12).take(40).map(|n| nome_da_nota(n.alt)).collect();
    if !notas.is_empty() {
        println!("  o que mais se destaca, em notas: {} ...", notas.join(" "));
    }
    l.defeitos.iter().for_each(|d| println!("  ! {d}"));
    let mono: Vec<f32> = (0..canais[0].len()).map(|k| canais.iter().map(|c| c[k]).sum::<f32>() / canais.len() as f32).collect();
    let juntos: Vec<f32> = (0..canais[0].len()).flat_map(|k| canais.iter().map(move |c| c[k])).collect();
    gravar(nome, &juntos, canais.len(), fs);
    desenhar(&pasta().join(format!("{nome}.png")), &format!("{nome}   {:.1} S   PICO {:.1} DB   MEDIA {:.1} LUFS", l.dur, l.pico, l.media), &[(String::new(), mono, &l)], fs);
}

/// WAV de 16 bits; as amostras dos canais vêm intercaladas.
fn gravar(nome: &str, s: &[f32], canais: usize, fs: f32) {
    let (dados, fs, canais) = (s.len() as u32 * 2, fs as u32, canais as u32);
    let mut b = Vec::with_capacity(44 + s.len() * 2);
    b.extend(b"RIFF");
    b.extend((36 + dados).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(((canais << 16) | 1).to_le_bytes());
    b.extend(fs.to_le_bytes());
    b.extend((fs * canais * 2).to_le_bytes());
    b.extend(((16 << 16) | (canais * 2)).to_le_bytes());
    b.extend(b"data");
    b.extend(dados.to_le_bytes());
    b.extend(s.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    std::fs::write(pasta().join(format!("{nome}.wav")), b).expect("não consegui gravar o WAV");
}

fn solo(m: Musica, i: Inst) {
    let s = peca(m).gravar(Some(i));
    comprido(&format!("{m:?}_{i:?}"), (0..2).map(|c| s.iter().map(|q| q[c] as f32 / 32768.0).collect()).collect(), TAXA_MUSICA, true);
}

/// Quanto cada músico pesa, sozinho, na peça.
fn pesos(m: Musica) {
    let p = peca(m);
    let nivel = |s: Vec<[i16; 2]>| integrado(&blocos(&[0, 1].map(|c| s.iter().map(|v| v[c] as f32 / 32768.0).collect::<Vec<f32>>()), 0.4, TAXA_MUSICA));
    println!("{m:?}: {:.1} LUFS (acerte o volume da peça para ficar em -20)", nivel(p.gravar(None)));
    for i in p.banda() {
        println!("  {:<10} {:.1}", format!("{i:?}"), nivel(p.gravar(Some(i))));
    }
}

/// Seis notas pela faixa toda do instrumento: a força de cada uma e quantos centésimos ela está fora do tom.
fn banda(i: Inst) {
    let (fs, mut d) = (TAXA_MUSICA, Dado::novo(1));
    let notas: Vec<f32> = match i.faixa() {
        Some((a, b)) => (0..6).map(|k| (a + (b - a) * k as f32 / 5.0).round()).collect(),
        None => vec![0.0, 0.0, 1.0, 1.0, 2.0, 2.0],
    };
    let sons: Vec<Vec<f32>> = notas.iter().map(|&alt| i.tocar(Tecla { alt, dur: 0.5, forca: 0.8, de: 0.0 }, &mut d, fs)).collect();
    let niveis: Vec<f32> = sons.iter().map(|s| lufs(energia_ouvida(s, 0.1, fs).into_iter().fold(0.0, f32::max))).collect();
    let media = niveis.iter().sum::<f32>() / 6.0;
    print!("{:<10} {media:>6.1} LUFS |", format!("{i:?}"));
    for ((alt, s), n) in notas.iter().zip(&sons).zip(&niveis) {
        match i.faixa() {
            Some(_) => print!(" {:>3} {n:.1} {:+.0}c", nome_da_nota(*alt), fora(s, *alt, fs)),
            None => print!(" {} {n:.1}", ["x", "o", "O"][*alt as usize]),
        }
    }
    println!();
    let l: Vec<Laudo> = sons.iter().map(|s| examinar(std::slice::from_ref(s), fs, false)).collect();
    let nome = format!("banda_{i:?}");
    gravar(&nome, &sons.concat().iter().map(|v| v * 0.5).collect::<Vec<_>>(), 1, fs);
    let trechos: Vec<_> = sons.into_iter().zip(&l).zip(&notas).map(|((s, l), n)| (if i.faixa().is_some() { nome_da_nota(*n) } else { ["X", "O", "O ABERTO"][*n as usize].into() }, s, l)).collect();
    desenhar(&pasta().join(format!("{nome}.png")), &nome, &trechos, fs);
}

/// Centésimos de semitom entre a nota pedida e a que soou: de quanto a fase vira entre 0,1 e 0,4 s.
fn fora(s: &[f32], alt: f32, fs: f32) -> f32 {
    let (f, n) = (hz(alt) as f64, (0.1 * fs) as usize);
    let fase = |a: usize| {
        let (c, q) = (0..n).fold((0.0f64, 0.0f64), |m, k| {
            let v = s.get(a + k).copied().unwrap_or(0.0) as f64 * (std::f64::consts::PI * k as f64 / n as f64).sin().powi(2);
            let w = std::f64::consts::TAU * f * (a + k) as f64 / fs as f64;
            (m.0 + v * w.cos(), m.1 - v * w.sin())
        });
        q.atan2(c)
    };
    // Passos de 20 ms: curtos o bastante para a fase nunca dar uma volta inteira sem ser vista.
    let volta = (0..15).map(|k| { let p = |k: usize| fase(((0.1 + 0.02 * k as f32) * fs) as usize); let v = p(k + 1) - p(k); v - std::f64::consts::TAU * (v / std::f64::consts::TAU).round() }).sum::<f64>();
    (1200.0 * ((f + volta / std::f64::consts::TAU / 0.3) / f).log2()) as f32
}

/// Meio minuto de jogo pela mesa, como sairia no aparelho: noite calma, noite cheia e a lâmpada coberta. No fim, tudo ao
/// mesmo tempo, para o limitador suar.
fn vivo() {
    use Efeito::*;
    let (b, p) = (Arc::new(Banco::novo()), Arc::new(Painel::novo()));
    b.trabalhar(&p);
    let (mut fila, saida) = fila(256, Pedido::Nada);
    let mut mesa = Mesa::nova(b, p.clone(), saida);
    let mut d = Dado::novo(3);
    // (efeito, de quando até quando, a cada quantos centésimos, volume)
    let rotina = [
        (Apito, 1, 24, 640, 0.9), (Revela, 2, 24, 410, 0.9), (Corda, 2, 24, 230, 1.0), (Chamado, 5, 24, 570, 1.0), (Chegada, 6, 24, 710, 1.0),
        (Sino, 13, 24, 380, 1.0), (Batida, 15, 24, 700, 1.0), (Farfalho, 14, 24, 900, 1.0), (OndaPuxa, 13, 14, 100, 1.0), (OndaBate, 16, 17, 100, 1.0), (Raio, 20, 21, 100, 1.0),
        (Po, 24, 25, 100, 1.0), (Acende, 30, 31, 100, 1.0), (Corda, 31, 35, 160, 1.0),
    ];
    let mut s: [Vec<f32>; 2] = Default::default();
    for q in 0..3700u32 {
        match q {
            0 => {
                p.musica(Some(Musica::Noite));
                p.ambiente(Ambiente { chuva: 0.35, mar: 0.35, vento: 0.2, ..Default::default() });
                p.manter(0, Gira, 0.3, 0.0, 1.0);
            }
            1200 => p.musica(Some(Musica::Noite4)),
            2400 => {
                p.musica(Some(Musica::Perigo));
                p.abafar(1.0);
                p.manter(1, Asas, 0.8, -0.2, 1.0);
            }
            2600..3000 => p.manter(0, Manivela, 0.7, 0.0, 0.75 + (q - 2600) as f32 * 0.0015),
            3000 => {
                p.musica(Some(Musica::Noite4));
                p.abafar(0.0);
                p.manter(1, Asas, 0.0, 0.0, 1.0);
                p.manter(0, Gira, 0.3, 0.0, 1.0);
            }
            3500 => Efeito::TODOS.iter().for_each(|&efeito| {
                fila.por(Pedido::Tocar { efeito, variante: 0, volume: 1.0, pan: 0.0, passo: 1.0 });
            }),
            _ => {}
        }
        for (k, &(efeito, de, ate, cada, volume)) in rotina.iter().enumerate() {
            if (de * 100..ate * 100).contains(&q) && (q + k as u32 * 17).is_multiple_of(cada) {
                fila.por(Pedido::Tocar { efeito, variante: d.indice(variantes(efeito) as usize), volume, pan: d.mm(0.8), passo: d.entre(0.96, 1.04) });
            }
        }
        for _ in 0..480 {
            s.iter_mut().zip(mesa.proximo()).for_each(|(s, v)| s.push(v));
        }
    }
    comprido("vivo", s.into(), TAXA, false);
}

/// Tempo de carga, memória e custo do fio de áudio. Abre o aparelho uma vez, sem mandar som.
fn medir() {
    let t = Instant::now();
    let som = Som::abrir();
    println!("abrir: {:.1} ms, com fio de som: {}", t.elapsed().as_secs_f32() * 1000.0, som.is_some());
    drop(som);

    let (b, p) = (Arc::new(Banco::novo()), Arc::new(Painel::novo()));
    let t = Instant::now();
    b.carregar(&p);
    p.musica(Some(Musica::Titulo));
    let efeitos = || Efeito::TODOS.iter().flat_map(|&e| (0..variantes(e) as usize).map(move |v| (e, v)));
    let mut faltam = vec!["efeitos", "primeira música", "ambiente", "tudo"];
    while !faltam.is_empty() {
        std::thread::sleep(Duration::from_millis(2));
        faltam.retain(|f| {
            let pronto = match *f {
                "efeitos" => efeitos().all(|(e, v)| b.efeito(e, v).is_some()),
                "primeira música" => b.musica(Musica::Titulo as usize).is_some(),
                "ambiente" => (0..CAMADAS).all(|k| b.camada(k).is_some()),
                _ => (0..MUSICAS).all(|k| b.musica(k).is_some()),
            };
            if pronto {
                println!("{f}: {:.2} s", t.elapsed().as_secs_f32());
            }
            !pronto
        });
    }
    let mb = |bytes: usize| bytes as f32 / 1e6;
    let fx = mb(efeitos().map(|(e, v)| b.efeito(e, v).unwrap().len() * 2).sum());
    let am = mb((0..CAMADAS).map(|k| b.camada(k).unwrap().len() * 2).sum());
    let mu = mb((0..MUSICAS).map(|k| b.musica(k).unwrap().len() * 4).sum());
    println!("memória: {} efeitos {fx:.1} + ambiente {am:.1} + música {mu:.1} = {:.1} MB", efeitos().count(), fx + am + mu);

    let (mut fila, saida) = fila(256, Pedido::Nada);
    let mut mesa = Mesa::nova(b, p.clone(), saida);
    // Dez segundos de mesa, começando tantos efeitos e tantas falas por segundo (cada um dura uns três),
    // trocando de música ou não.
    let mut custo = |nome: &str, sons: usize, falas: u64, troca: bool| {
        let (mut tempos, mut pico) = (vec![], 0.0f32);
        for q in 0..1000 {
            if q % 100 == 0 {
                for k in 0..sons {
                    fila.por(Pedido::Tocar { efeito: [Efeito::Ronco, Efeito::Trovao, Efeito::Onda][k % 3], variante: k % 3, volume: 0.3, pan: 0.0, passo: 1.01 });
                }
                for semente in 0..falas {
                    fila.por(Pedido::Falar { voz: Voz { tom: 1.0, aspereza: 0.3, velocidade: 0.5, nasal: 0.3 }, humor: Humor::Neutro, silabas: 12, volume: 0.5, pan: 0.0, semente });
                }
                if troca {
                    p.musica(Some(Musica::TODOS[q / 100 % 2]));
                }
            }
            let mut quadros = [0.0f32; 960];
            let t = Instant::now();
            mesa.encher(&mut quadros, 2);
            tempos.push(t.elapsed().as_secs_f32() * 1000.0);
            pico = quadros.iter().fold(pico, |m, v| m.max(v.abs()));
        }
        // A mediana não se assusta com o resto do PC trabalhando ao mesmo tempo.
        tempos.sort_by(f32::total_cmp);
        println!("{nome}: {:.2}% de um núcleo; pior pedaço de 10 ms em {:.2} ms; pico {:.1} dB", tempos[500] * 10.0, tempos[999], em_db(pico));
    };
    custo("só música", 0, 0, false);
    p.ambiente(Ambiente { vento: 0.5, passaros: 0.8, riacho: 0.5, ..Default::default() });
    custo("jogo cheio: música, 3 camadas, 12 efeitos e 3 falas", 4, 1, false);
    p.ambiente(Ambiente::default());
    custo("42 efeitos", 42, 0, false);
    custo("6 falas", 0, 6, false);
    (0..8).for_each(|v| p.manter(v, Efeito::Motor, 0.3, 0.0, 1.0));
    custo("8 sons contínuos", 0, 0, false);
    p.ambiente(Ambiente::todas(1.0));
    custo("todas as camadas a mais", 0, 0, false);
    custo("tudo no limite: 56 vozes, todas as camadas e troca de música", 42, 6, true);
    (0..8).for_each(|v| p.manter(v, Efeito::Motor, 0.0, 0.0, 1.0));
    p.ambiente(Ambiente::default());
    p.musica(None);
    custo("indo para o silêncio", 0, 0, false);
    custo("silêncio", 0, 0, false);
}
