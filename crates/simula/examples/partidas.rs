//! Cinco robôs jogam muitas campanhas, e a tabela mostra se o desenho se sustenta:
//! `cargo run -q --release -p simula --example partidas -- 40`
use simula::{Evento, Jeito, LUA, Mundo, NOITES, Partida, Robo};

#[derive(Clone, Copy, Default)]
struct Conta {
    vezes: f32,
    vieram: f32,
    salvos: f32,
    repetiu: f32,
    segundos: f32,
    lanternas: f32,
    pecas: f32,
    ev: [f32; 10],
}
const NOMES: [&str; 10] = ["corda", "esqueceu", "sino", "bateu", "sumiu", "onda", "vista", "acordou", "cobriu", "bote"];

fn campanha(s: u64, jeito: Jeito) -> Vec<Conta> {
    let mut c = vec![Conta::default(); NOITES];
    let mut p = Partida::nova(s);
    while !p.venceu() {
        // A mais barata das três da bancada, se der.
        if let Some(x) = p.bancada().into_iter().min_by_key(|x| p.custo(*x)) {
            p.comprar(x);
        }
        let (n, x) = (p.noite, &mut c[p.noite]);
        let (mut m, mut r) = (Mundo::novo(p), Robo::novo(jeito, s ^ n as u64));
        while m.fim.is_none() {
            r.passo(&mut m, 1.0 / 30.0);
            m.passar(1.0 / 30.0);
            for e in m.eventos.drain(..) {
                let k = match e {
                    Evento::DeuCorda(_) => 0,
                    Evento::SemCorda(_) => 1,
                    Evento::Sino(_) => 2,
                    Evento::Bateu { bote: false, .. } => 3,
                    Evento::Sumiu(_) => 4,
                    Evento::OndaBate(true) => 5,
                    Evento::Mostrou { tipo: simula::Tipo::Mariposa, .. } => 6,
                    Evento::Acordou(_) => 7,
                    Evento::Cobriu { .. } => 8,
                    Evento::Bateu { bote: true, .. } => 9,
                    _ => continue,
                };
                x.ev[k] += 1.0;
            }
        }
        x.vezes += 1.0;
        x.vieram += (m.salvos + m.perdidos) as f32;
        x.salvos += m.salvos as f32;
        x.segundos += m.noite.dura;
        x.repetiu += f32::from(u8::from(m.fim == Some(false)));
        p = m.amanhecer();
        (x.lanternas, x.pecas) = (p.lanternas as f32, p.pecas.iter().sum::<u8>() as f32);
        // Quem perde quatro vezes a mesma noite desiste: aqui, passa adiante para medir as outras.
        if p.derrotas > 3 {
            p = Partida { noite: n + 1, derrotas: 0, ..p };
        }
    }
    c
}

/// Os preguiçosos só jogam cinco noites, uma vez cada, com as peças que um jogador comum teria.
fn avulsas(s: u64, jeito: Jeito) -> Vec<Conta> {
    let mut c = vec![Conta::default(); NOITES];
    for n in PROVA {
        let mut m = Mundo::novo(Partida { noite: n, lanternas: 12, pecas: [(n / LUA) as u8; 6], ..Partida::nova(s) });
        let mut r = Robo::novo(jeito, s ^ n as u64);
        while m.fim.is_none() {
            r.passo(&mut m, 1.0 / 30.0);
            m.passar(1.0 / 30.0);
        }
        c[n] = Conta { vezes: 1.0, vieram: (m.salvos + m.perdidos) as f32, salvos: m.salvos as f32, repetiu: f32::from(u8::from(m.fim == Some(false))), ..Default::default() };
    }
    c
}
const PROVA: [usize; 5] = [1, 2, LUA - 1, 2 * LUA - 1, NOITES - 1];

fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(24);
    // Metade do processador: há gente usando o computador.
    let fios = std::thread::available_parallelism().map_or(4, |f| f.get() / 2).max(1);
    for jeito in Jeito::TODOS {
        let v: Vec<Vec<Conta>> = std::thread::scope(|c| {
            let v: Vec<_> = (0..fios as u64).map(|f| c.spawn(move || (f..n).step_by(fios).map(|s| if jeito.preguica() { avulsas(s, jeito) } else { campanha(s, jeito) }).collect::<Vec<_>>())).collect();
            v.into_iter().flat_map(|f| f.join().unwrap()).collect()
        });
        let soma = |k: usize, f: &dyn Fn(&Conta) -> f32| v.iter().map(|c| f(&c[k])).sum::<f32>();
        let horas = (0..NOITES).map(|k| soma(k, &|c| c.segundos + c.vezes * 40.0)).sum::<f32>() / n as f32 / 3600.0;
        println!("\n{jeito:?}: {n} campanhas de {horas:.1} h, contando 40 s por manhã");
        println!("noite   salva  repete  parede  peças | por noite: {}", NOMES.join("  "));
        for k in (0..NOITES).filter(|k| !jeito.preguica() || PROVA.contains(k)) {
            let vezes = soma(k, &|c| c.vezes);
            let ev: Vec<String> = (0..NOMES.len()).map(|e| format!("{:>w$.1}", soma(k, &|c| c.ev[e]) / vezes, w = NOMES[e].len())).collect();
            println!("  {:>2}    {:3.0}%    {:3.0}%    {:4.1}   {:4.1} |            {}", k + 1, 100.0 * soma(k, &|c| c.salvos) / soma(k, &|c| c.vieram), 100.0 * soma(k, &|c| c.repetiu) / vezes, soma(k, &|c| c.lanternas) / n as f32, soma(k, &|c| c.pecas) / n as f32, ev.join("  "));
        }
    }
}
