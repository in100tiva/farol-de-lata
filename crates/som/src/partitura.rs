//! Partitura: a notação curta em que as músicas são escritas, o arranjo sobre os acordes e a gravação.
//!
//! Compassos são separados por `|`. Os pedaços separados por espaço dividem o compasso em partes iguais, e
//! `/` divide um pedaço ao meio (ou em três, em quatro). `-` segura a nota, `.` é silêncio, `+` junta notas.
//! Depois da nota: `'` curta, `!` forte, `?` fraquinha, `~` escorrega da nota anterior.
//!
//! O que tocar: uma nota pelo nome (`F#5`); dentro do acorde, `b` é o baixo dele, `f` a quinta, `1` a `4` as
//! vozes de baixo para cima, `*` todas batidas para baixo e `^` para cima; na percussão, `x`, `o` e `O`.
//!
//! Tudo é escrito em sol maior (ou mi menor); a peça inteira sobe ou desce para o tom em que soa.
use crate::base::*;
use crate::instrumentos::{Inst, Tecla};
use crate::sala::Sala;

/// Taxa em que a música é gravada e guardada: menos memória, e acima de 16 kHz ela não tem nada.
pub const TAXA_MUSICA: f32 = 32_000.0;

/// Uma nota na partitura. Tempos em semínimas (ou no pulso do compasso).
#[derive(Clone, Copy, Debug)]
pub struct Nota {
    pub t: f32,
    pub dur: f32,
    pub alt: f32,
    pub forca: f32,
    pub de: f32,
    /// Atraso em segundos dentro de uma batida de cordas.
    atraso: f32,
}

#[derive(Clone, Debug)]
pub struct Acorde {
    t: f32,
    dur: f32,
    nome: String,
    /// Classes de altura (0 = dó), a raiz primeiro.
    notas: Vec<i32>,
    baixo: i32,
}

/// Lugar de cada instrumento na mesa: volume em dB, lado (-1..1) e quanto vai para a sala.
#[derive(Clone, Copy)]
struct Canal {
    db: f32,
    lado: f32,
    sala: f32,
}

pub struct Peca {
    pub nome: &'static str,
    tempos: f32,
    bpm: f32,
    /// Semitons acima do escrito.
    tom: f32,
    /// Volume final da peça, medido para a música toda ficar perto de -20 LUFS.
    volume: f32,
    /// (tamanho do par em tempos, onde cai a segunda nota do par: 0.5 = reto, 0.67 = tercina).
    balanco: (f32, f32),
    /// (compasso, multiplicador da velocidade), com passagem gradual entre os pontos.
    andamento: Vec<(f32, f32)>,
    /// Segundos de eco do lugar onde a banda toca.
    sala: f32,
    acordes: Vec<Acorde>,
    pub(crate) faixas: Vec<(Inst, Vec<Nota>)>,
    canais: Vec<(Inst, Canal)>,
    vozes: Vec<(Inst, Vec<f32>)>,
    ini: usize,
    compassos: usize,
}

/// "F#5" -> (6, "5"): classe de altura e o que sobra do texto.
fn letra(s: &str) -> (i32, &str) {
    let base = match s.as_bytes()[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("nota desconhecida: {s}"),
    };
    match s.as_bytes().get(1) {
        Some(b'#') => (base + 1, &s[2..]),
        Some(b'b') => (base - 1, &s[2..]),
        _ => (base, &s[1..]),
    }
}

/// Nome da nota MIDI, para ler a partitura.
fn nome(alt: f32) -> String {
    let m = alt.round() as i32;
    format!("{}{}", ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"][m.rem_euclid(12) as usize], m.div_euclid(12) - 1)
}

impl Acorde {
    fn ler(s: &str, t: f32, dur: f32) -> Self {
        let (r, resto) = letra(s);
        let (tipo, baixo) = resto.split_once('/').map_or((resto, r), |(q, b)| (q, letra(b).0));
        let i: &[i32] = match tipo {
            "" => &[0, 4, 7],
            "m" => &[0, 3, 7],
            "sus2" => &[0, 2, 7],
            "sus4" => &[0, 5, 7],
            "dim" => &[0, 3, 6],
            "6" => &[0, 4, 7, 9],
            "m6" => &[0, 3, 7, 9],
            "7" => &[0, 4, 7, 10],
            "m7" => &[0, 3, 7, 10],
            "M7" => &[0, 4, 7, 11],
            "9" => &[0, 4, 7, 10, 14],
            "M9" => &[0, 4, 7, 11, 14],
            "m9" => &[0, 3, 7, 10, 14],
            "m7b5" => &[0, 3, 6, 10],
            _ => panic!("acorde desconhecido: {s}"),
        };
        Acorde { t, dur, nome: s.into(), notas: i.iter().map(|k| (r + k).rem_euclid(12)).collect(), baixo: baixo.rem_euclid(12) }
    }
    fn tem(&self, alt: f32) -> bool {
        self.notas.contains(&(alt.round() as i32).rem_euclid(12))
    }
    /// Nota do acorde ou o baixo escrito depois da barra.
    fn aceita(&self, alt: f32) -> bool {
        self.tem(alt) || self.baixo == (alt.round() as i32).rem_euclid(12)
    }
}

/// Região das vozes de acorde de cada instrumento, quantas são, e onde começa o baixo dele. O braço do
/// instrumento é o mesmo em qualquer tom, então a região anda ao contrário da transposição.
fn regiao(i: Inst, tom: f32) -> (i32, i32, usize, i32) {
    let (lo, hi, n, piso) = match i {
        Inst::Violao | Inst::Guitarra => (52, 71, 4, 40),
        Inst::Viola => (55, 76, 4, 43),
        // Mais baixo que os outros, para sobrar lugar em cima para a melodia.
        Inst::Piano | Inst::Eletrico => (50, 70, 4, 36),
        Inst::Pad => (55, 76, 4, 43),
        Inst::Arpejo => (60, 84, 4, 48),
        Inst::Cordas => (55, 79, 3, 43),
        Inst::Metais => (52, 72, 3, 41),
        Inst::Sanfona => (59, 77, 3, 41),
        Inst::Kalimba => (60, 81, 4, 55),
        Inst::Caixinha => (67, 89, 4, 65),
        Inst::Marimba => (57, 77, 3, 48),
        Inst::Baixo => (43, 60, 3, 36),
        Inst::Sub => (36, 55, 3, 31),
        Inst::Timpano => (41, 57, 3, 41),
        _ => (60, 79, 3, 60),
    };
    let t = tom as i32;
    (lo - t, hi - t, n, piso - t)
}

impl Peca {
    /// `tom` em semitons acima do escrito; `volume` em dB, acertado pela medição da peça pronta.
    pub fn nova(nome: &'static str, tempos: f32, bpm: f32, tom: f32, volume: f32) -> Self {
        Peca { nome, tempos, bpm, tom, volume, balanco: (1.0, 0.5), andamento: vec![], sala: 0.85, acordes: vec![], faixas: vec![], canais: vec![], vozes: vec![], ini: 0, compassos: 0 }
    }
    pub fn balanco(&mut self, par: f32, onde: f32) -> &mut Self {
        self.balanco = (par, onde);
        self
    }
    /// Velocidade em um compasso (contado do início da peça); entre dois pontos ela muda aos poucos.
    pub fn andamento(&mut self, compasso: f32, vezes: f32) -> &mut Self {
        self.andamento.push((compasso, vezes));
        self
    }
    /// Tamanho do lugar, em segundos de eco: 0.85 = sala de madeira (se nada for dito), 1.8 = teatro.
    pub fn sala(&mut self, t60: f32) -> &mut Self {
        self.sala = t60;
        self
    }
    pub fn canal(&mut self, i: Inst, db: f32, lado: f32, sala: f32) -> &mut Self {
        self.canais.push((i, Canal { db, lado, sala }));
        self
    }
    /// Compasso em que a próxima parte começa.
    pub fn aqui(&self) -> f32 {
        self.compassos as f32
    }

    /// Abre uma parte nova com estes acordes; um compasso pode ter vários, em partes iguais.
    pub fn parte(&mut self, acordes: &str) -> &mut Self {
        self.ini = self.compassos;
        for c in acordes.split('|') {
            let l: Vec<&str> = c.split_whitespace().collect();
            let d = self.tempos / l.len() as f32;
            for (k, a) in l.iter().enumerate() {
                self.acordes.push(Acorde::ler(a, self.compassos as f32 * self.tempos + k as f32 * d, d));
            }
            self.compassos += 1;
        }
        self
    }

    fn acorde(&self, t: f32) -> &Acorde {
        &self.acordes[self.acordes.partition_point(|a| a.t <= t + 1e-3) - 1]
    }

    /// Escreve um instrumento na parte aberta. O texto se repete até encher a parte.
    pub fn toca(&mut self, i: Inst, forca: f32, texto: &str) -> &mut Self {
        self.escreve(i, forca, 0, texto)
    }
    /// Segunda voz: a mesma melodia uns graus da escala abaixo (-2 = terça) ou acima, puxada para dentro do acorde
    /// nos tempos fortes e nas notas compridas.
    pub fn dupla(&mut self, i: Inst, forca: f32, graus: i32, texto: &str) -> &mut Self {
        self.escreve(i, forca, graus, texto)
    }

    fn escreve(&mut self, i: Inst, forca: f32, graus: i32, texto: &str) -> &mut Self {
        let barras: Vec<&str> = texto.split('|').collect();
        let total = self.compassos - self.ini;
        assert!(total.is_multiple_of(barras.len()), "{}: {i:?} tem {} compassos numa parte de {total}: {texto}", self.nome, barras.len());
        let mut notas: Vec<Nota> = vec![];
        let mut vozes = self.vozes.iter().find(|v| v.0 == i).map(|v| v.1.clone());
        let mut de_quem = -1.0;
        for c in 0..total {
            let pedacos: Vec<&str> = barras[c % barras.len()].split_whitespace().collect();
            for (k, p) in pedacos.iter().enumerate() {
                let partes: Vec<&str> = p.split('/').collect();
                let d = self.tempos / (pedacos.len() * partes.len()) as f32;
                for (q, p) in partes.iter().enumerate() {
                    let t = (self.ini + c) as f32 * self.tempos + (k * partes.len() + q) as f32 * d;
                    if *p == "." {
                        continue;
                    }
                    if *p == "-" {
                        notas.iter_mut().rev().take_while(|n| (n.t + n.dur - t).abs() < 1e-3).for_each(|n| n.dur += d);
                        continue;
                    }
                    let corpo = p.trim_end_matches(['\'', '!', '?', '~']);
                    let jeito = &p[corpo.len()..];
                    let ac = self.acorde(t);
                    if ac.t != de_quem {
                        vozes = Some(abrir(ac, regiao(i, self.tom), vozes.as_deref()));
                        de_quem = ac.t;
                    }
                    let v = vozes.as_ref().unwrap();
                    let anterior = notas.last().copied();
                    for s in corpo.split('+') {
                        let baixo = |classe: i32| {
                            let piso = regiao(i, self.tom).3;
                            (piso + (classe - piso).rem_euclid(12)) as f32
                        };
                        let alts: Vec<f32> = match s.as_bytes()[0] {
                            b'A'..=b'G' => {
                                let (cl, oitava) = letra(s);
                                let alt = (12 * (oitava.parse::<i32>().unwrap_or_else(|_| panic!("sem oitava: {p}")) + 1) + cl) as f32;
                                vec![alt]
                            }
                            b'1'..=b'9' => vec![v[(s.as_bytes()[0] - b'1') as usize]],
                            b'b' => vec![baixo(ac.baixo)],
                            b'f' => vec![baixo(ac.notas[2])],
                            b'*' => v.clone(),
                            b'^' => v.iter().rev().copied().collect(),
                            b'x' => vec![0.0],
                            b'o' => vec![1.0],
                            b'O' => vec![2.0],
                            _ => panic!("não sei tocar: {p}"),
                        };
                        let batida = alts.len() > 1;
                        for (ordem, &alt) in alts.iter().enumerate() {
                            // O pulso pesa mais que o contratempo, e a nota aguda sai um pouco mais forte.
                            let mut f = forca * if t % self.tempos < 1e-3 { 1.06 } else if t.fract() < 1e-3 { 1.0 } else { 0.93 };
                            f *= if jeito.contains('!') { 1.25 } else if jeito.contains('?') { 0.6 } else { 1.0 };
                            if i.faixa().is_some() && !batida {
                                f *= 1.0 + 0.009 * (alt - 72.0).clamp(-14.0, 14.0);
                            }
                            // Sopro liga notas vizinhas sem bater a língua de novo.
                            let colada = anterior.filter(|n| (n.t + n.dur - t).abs() < 1e-3);
                            let sopra = matches!(i, Inst::Flauta | Inst::Pifano | Inst::Assobio | Inst::Coro | Inst::Cordas);
                            let de = colada.filter(|n| jeito.contains('~') || sopra && t.fract() > 1e-3 && (n.alt - alt).abs() < 4.5 && n.alt != alt).map_or(0.0, |n| n.alt);
                            let mut dur = if jeito.contains('\'') { d * 0.45 } else { d };
                            // Dedilhado e piano com pedal ficam soando até o acorde mudar ou a mesma nota voltar.
                            if !batida && dur == d && matches!(i, Inst::Violao | Inst::Viola | Inst::Piano) && !s.starts_with(|c| ('A'..='G').contains(&c)) {
                                notas.iter_mut().filter(|n| n.alt == alt && n.t + n.dur > t).for_each(|n| n.dur = t - n.t);
                                dur = (ac.t + ac.dur - t).max(d);
                            }
                            notas.push(Nota { t, dur, alt, forca: f.min(1.2), de, atraso: ordem as f32 * 0.013 });
                        }
                    }
                }
            }
        }
        if graus != 0 {
            for k in 0..notas.len() {
                let n = notas[k];
                notas[k].alt = segunda_voz(n.alt, graus, self.acorde(n.t), self.forte(n.t) || n.dur >= 1.0);
                if n.de > 0.0 {
                    notas[k].de = notas[k - 1].alt;
                }
            }
        }
        if let Some(v) = vozes {
            self.vozes.retain(|x| x.0 != i);
            self.vozes.push((i, v));
        }
        match self.faixas.iter_mut().find(|f| f.0 == i) {
            Some(f) => f.1.extend(notas),
            None => self.faixas.push((i, notas)),
        }
        self
    }

    /// Fundo contínuo da peça toda (lareira, ar da noite): notas longas que se cobrem pela metade e dão a volta
    /// na emenda, mais uns estalos soltos por compasso. Chamar depois da última parte.
    pub fn fundo(&mut self, i: Inst, forca: f32, estalos: f32) -> &mut Self {
        let total = self.compassos as f32 * self.tempos;
        let n = (self.duracao() / 2.0).round();
        let d = total / n;
        let nota = |t, dur, alt, forca| Nota { t, dur, alt, forca, de: 0.0, atraso: 0.0 };
        let mut notas: Vec<Nota> = (0..n as usize).map(|k| nota(k as f32 * d, 2.0 * d, 1.0, forca)).collect();
        let mut s = Dado::novo(7);
        notas.extend((0..(estalos * self.compassos as f32) as usize).map(|_| nota(s.f() * total, 0.2, 0.0, s.entre(0.25, 1.0))));
        self.faixas.push((i, notas));
        self
    }

    /// Tempo forte: o primeiro do compasso e, nos compassos pares, o do meio.
    fn forte(&self, t: f32) -> bool {
        let passo = if self.tempos % 2.0 == 0.0 { self.tempos / 2.0 } else { self.tempos };
        (t / passo).fract() < 1e-3
    }

    /// Segundos desde o começo, já com balanço e mudanças de andamento.
    fn segundos(&self, t: f32) -> f32 {
        let (par, onde) = self.balanco;
        let (base, x) = ((t / par).floor(), (t / par).fract());
        let x = if x < 0.5 { x * 2.0 * onde } else { onde + (x - 0.5) * 2.0 * (1.0 - onde) };
        let c = (base + x) * par / self.tempos;
        if self.andamento.is_empty() {
            return c * self.tempos * 60.0 / self.bpm;
        }
        // Soma compasso a compasso em fatias finas: sobra precisão e dispensa fórmula.
        let n = (c * 24.0) as usize;
        let resto = c - n as f32 / 24.0;
        let soma: f64 = (0..n).map(|k| 1.0 / (24.0 * self.vezes((k as f32 + 0.5) / 24.0)) as f64).sum::<f64>() + (resto / self.vezes(c - resto * 0.5)) as f64;
        soma as f32 * self.tempos * 60.0 / self.bpm
    }
    /// Multiplicador da velocidade no compasso `c`.
    fn vezes(&self, c: f32) -> f32 {
        let a = &self.andamento;
        match a.partition_point(|p| p.0 <= c) {
            _ if a.is_empty() => 1.0,
            0 => a[0].1,
            i if i == a.len() => a[i - 1].1,
            i => mistura(a[i - 1].1, a[i].1, (c - a[i - 1].0) / (a[i].0 - a[i - 1].0)),
        }
    }
    /// A corda da caixinha acabando: enquanto ela anda mais devagar que o normal, o pente desafina um fio. Em semitons.
    fn cansa(&self, t: f32) -> f32 {
        0.7 * self.vezes(t / self.tempos).min(1.0).log2()
    }

    /// Duração de uma volta, em segundos.
    pub fn duracao(&self) -> f32 {
        self.segundos(self.compassos as f32 * self.tempos)
    }

    /// Grava uma volta inteira. O que passa do fim (cordas soando, eco da sala) volta para o começo, então a
    /// emenda não existe. `so` grava um instrumento sozinho, para conferir.
    pub fn gravar(&self, so: Option<Inst>) -> Vec<[i16; 2]> {
        let fs = TAXA_MUSICA;
        let n = (self.duracao() * fs) as usize;
        let mut toques = vec![];
        for (i, notas) in &self.faixas {
            if so.is_some_and(|s| s != *i) {
                continue;
            }
            let c = self.canais.iter().find(|c| c.0 == *i).unwrap_or_else(|| panic!("{}: {i:?} sem canal", self.nome)).1;
            // Cada músico tem o seu relógio: uns puxam, outros atrasam, e ninguém acerta em cheio. Máquina acerta.
            let (solto, puxa) = match i {
                Inst::Quadrada | Inst::Arpejo | Inst::Sub | Inst::Pad | Inst::Chimbal => (0.0, 0.0),
                Inst::Zabumba | Inst::Triangulo | Inst::Ganza | Inst::Pandeiro | Inst::Baixo | Inst::Bumbo | Inst::Caixa | Inst::Timpano | Inst::Lata | Inst::Catraca => (0.004, 0.0),
                Inst::Caixinha | Inst::Fogo | Inst::Ar => (0.003, 0.0),
                Inst::Sanfona | Inst::Assobio | Inst::Coro => (0.009, 0.010),
                // Quem demora a encher a nota começa antes, para ela chegar na hora.
                Inst::Cordas | Inst::Metais => (0.006, -0.012),
                _ => (0.007, 0.003),
            };
            for nota in notas {
                // A semente sai da própria nota: ela soa igual em qualquer arranjo, e um andar da noite entra por cima do
                // outro sem que o que eles têm em comum se mexa.
                let mut d = Dado::novo((*i as u64) << 40 | ((nota.t * 48.0).round() as u64) << 8 | nota.alt as u64);
                let ini = self.segundos(nota.t) + nota.atraso + puxa + (d.mm(solto) + d.mm(solto)) * 0.7;
                let dur = self.segundos(nota.t + nota.dur) - self.segundos(nota.t);
                let caixinha = *i == Inst::Caixinha;
                let alt = if i.faixa().is_some() { nota.alt + self.tom + if caixinha { self.cansa(nota.t) } else { 0.0 } } else { nota.alt };
                let de = if nota.de > 0.0 { nota.de + self.tom } else { 0.0 };
                let forca = (nota.forca * d.entre(0.9, 1.1)).min(1.2);
                // Quem ouve está diante do pente: os dentes graves ficam de um lado e os agudos do outro.
                let c = Canal { lado: c.lado + if caixinha { 0.025 * (alt - 79.0) } else { 0.0 }, ..c };
                toques.push(((ini * fs) as i64, *i, Tecla { alt, dur, forca, de }, c, d));
            }
        }
        toques.sort_by_key(|t| t.0.rem_euclid(n as i64));
        let mut fita = Fita::nova(n, db(self.volume), self.sala);
        for (ini, i, t, c, mut d) in toques {
            let ini = ini.rem_euclid(n as i64) as usize;
            fita.escoar(ini);
            let s = i.tocar(t, &mut d, fs);
            let a = (c.lado.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
            fita.somar(ini, &s, [db(c.db) * a.cos(), db(c.db) * a.sin(), db(c.db) * c.sala]);
        }
        fita.acabar()
    }

    /// Quem toca na peça.
    pub fn banda(&self) -> Vec<Inst> {
        self.faixas.iter().map(|f| f.0).collect()
    }

    /// Erros de escrita: nota forte fora do acorde que não resolve por grau, nota fora do alcance do
    /// instrumento e terças emboladas no grave.
    pub fn conferir(&self) -> Vec<String> {
        let mut e = vec![];
        let onde = |t: f32| format!("compasso {} tempo {:.2}", (t / self.tempos) as usize + 1, t % self.tempos + 1.0);
        let mut graves: Vec<Nota> = vec![];
        for (i, notas) in &self.faixas {
            let Some((a, b)) = i.faixa() else { continue };
            for (k, n) in notas.iter().enumerate() {
                let (ac, alt) = (self.acorde(n.t), n.alt + self.tom);
                if !(a..=b).contains(&alt) {
                    e.push(format!("{i:?} não alcança {} no {}", nome(alt), onde(n.t)));
                }
                if self.forte(n.t) && !ac.aceita(n.alt) && *i != Inst::Baixo {
                    let resolve = notas[k + 1..].iter().find(|p| p.t > n.t + 1e-3).is_some_and(|p| {
                        let passo = (p.alt - n.alt).abs();
                        p.t - n.t <= self.tempos && passo > 0.5 && passo < 2.5 && (ac.tem(p.alt) || self.acorde(p.t).tem(p.alt))
                    });
                    if !resolve {
                        e.push(format!("{i:?} {} solto sobre {} no {}", nome(alt), ac.nome, onde(n.t)));
                    }
                }
                if alt < 50.0 {
                    graves.push(Nota { alt, ..*n });
                }
            }
        }
        for (k, a) in graves.iter().enumerate() {
            for b in &graves[k + 1..] {
                let junto = a.t < b.t + b.dur - 0.3 && b.t < a.t + a.dur - 0.3;
                if junto && (1.0..5.0).contains(&(a.alt - b.alt).abs()) && a.alt.max(b.alt) < 48.0 {
                    e.push(format!("{} e {} emboladas no {}", nome(a.alt), nome(b.alt), onde(a.t.max(b.t))));
                }
            }
        }
        e
    }

    /// A partitura em texto, compasso por compasso, no tom em que soa.
    pub fn texto(&self) -> String {
        let mut s = format!("{} — {} compassos de {}, {:.1} s, tom {:+}\n", self.nome, self.compassos, self.tempos, self.duracao(), self.tom);
        for c in 0..self.compassos {
            let (a, b) = (c as f32 * self.tempos - 1e-3, (c + 1) as f32 * self.tempos - 1e-3);
            let ac: Vec<&str> = self.acordes.iter().filter(|x| x.t >= a && x.t < b).map(|x| x.nome.as_str()).collect();
            s += &format!("{:>3} [{}]", c + 1, ac.join(" "));
            for (i, notas) in self.faixas.iter().filter(|f| f.0.faixa().is_some()) {
                let l: Vec<String> = notas.iter().filter(|n| n.t >= a && n.t < b).map(|n| format!("{}{}", nome(n.alt + self.tom), if self.forte(n.t) { "*" } else { "" })).collect();
                if !l.is_empty() {
                    s += &format!("  {i:?}: {}", l.join(" "));
                }
            }
            s.push('\n');
        }
        s
    }
}

/// Vozes do acorde na região do instrumento, na posição que menos mexe os dedos em relação à anterior.
fn abrir(ac: &Acorde, (lo, hi, n, _): (i32, i32, usize, i32), antes: Option<&[f32]>) -> Vec<f32> {
    let l: Vec<f32> = (lo..=hi).map(|m| m as f32).filter(|m| ac.tem(*m)).collect();
    let custo = |w: &[f32]| {
        let anda = match antes {
            Some(a) => w.iter().zip(a).map(|(x, y)| (x - y).abs()).sum::<f32>(),
            None => (w.iter().sum::<f32>() / n as f32 - (lo + hi) as f32 * 0.5).abs() * n as f32,
        };
        // Sem a terça o acorde não diz se é maior ou menor; meio-tom colado embola, e três notas espremidas mais ainda.
        let terca = if w.iter().any(|x| (*x as i32).rem_euclid(12) == ac.notas[1]) { 0.0 } else { 8.0 };
        let junto = w.windows(2).filter(|p| p[1] - p[0] < 1.5).count() as f32 * 2.5;
        let cacho = w.windows(3).filter(|p| p[2] - p[0] < 4.5).count() as f32 * 9.0;
        anda + terca + junto + cacho
    };
    l.windows(n).min_by(|a, b| custo(a).total_cmp(&custo(b))).unwrap_or(&l).to_vec()
}

/// A nota `graus` da escala abaixo (ou acima), na escala de sol com as alterações que o acorde pede.
fn segunda_voz(alt: f32, graus: i32, ac: &Acorde, firme: bool) -> f32 {
    // Fá natural sobre fá maior, mi bemol sobre dó menor, ré sustenido sobre si com sétima...
    let mut escala = [0, 2, 4, 6, 7, 9, 11];
    for &n in &ac.notas {
        let sai = match n {
            1 => 0,
            3 if ac.notas.contains(&11) => 2,
            3 => 4,
            5 => 6,
            8 => 7,
            10 if ac.notas.contains(&6) => 9,
            10 => 11,
            _ => continue,
        };
        escala.iter_mut().filter(|e| **e == sai).for_each(|e| *e = n);
    }
    let m = alt.round() as i32;
    let todas: Vec<i32> = (3..9).flat_map(|o| escala.iter().map(move |c| o * 12 + c)).collect();
    let i = (0..todas.len()).min_by_key(|&k| (todas[k] - m).abs()).unwrap() as i32;
    let em = |g: i32| todas[(i + g).clamp(0, todas.len() as i32 - 1) as usize] as f32;
    let v = em(graus);
    if !firme || ac.tem(v) {
        return v;
    }
    // Terça que não é do acorde abre para quarta, quinta ou sexta, sem nunca encostar na melodia.
    (3..6).map(|g| em(g * graus.signum())).find(|v| ac.tem(*v)).unwrap_or(v)
}

/// Gravador: uma janela corrediça em ponto flutuante. O que ficou para trás passa pela sala e vira 16 bits,
/// então gravar uma música inteira custa poucos megabytes além dela mesma.
struct Fita {
    janela: Vec<[f32; 3]>,
    pos: usize,
    n: usize,
    sala: Sala,
    grave: [Polo; 2],
    ganho: f32,
    saida: Vec<[i16; 2]>,
}

impl Fita {
    /// Cabe a nota mais longa (perto de 7 s em 32 kHz).
    const TAM: usize = 1 << 18;

    fn nova(n: usize, ganho: f32, t60: f32) -> Self {
        Fita { janela: vec![[0.0; 3]; Self::TAM], pos: 0, n, sala: Sala::nova(t60, 4200.0, TAXA_MUSICA), grave: [Polo::novo(32.0, TAXA_MUSICA); 2], ganho, saida: Vec::with_capacity(n) }
    }

    fn somar(&mut self, ini: usize, s: &[f32], ganhos: [f32; 3]) {
        assert!(ini >= self.pos && ini + s.len() < self.pos + Self::TAM, "nota longa demais para a fita");
        for (k, x) in s.iter().enumerate() {
            let q = &mut self.janela[(ini + k) & (Self::TAM - 1)];
            for (o, g) in q.iter_mut().zip(ganhos) {
                *o += x * g;
            }
        }
    }

    fn escoar(&mut self, ate: usize) {
        while self.pos < ate {
            let q = std::mem::take(&mut self.janela[self.pos & (Self::TAM - 1)]);
            let eco = self.sala.passo(q[2]);
            let v: [i16; 2] = std::array::from_fn(|c| {
                let x = self.grave[c].alta(q[c] + eco[c]) * self.ganho;
                (amaciar(x) * 32767.0).round() as i16
            });
            match self.pos.checked_sub(self.n) {
                None => self.saida.push(v),
                Some(volta) => {
                    let o = &mut self.saida[volta];
                    *o = [o[0].saturating_add(v[0]), o[1].saturating_add(v[1])];
                }
            }
            self.pos += 1;
        }
    }

    fn acabar(mut self) -> Vec<[i16; 2]> {
        // Depois do fim ainda soam as últimas cordas e o eco: dão a volta e entram no começo.
        self.escoar(self.n + Self::TAM.min(self.n));
        self.saida
    }
}

/// Teto macio: reto até metade, e daí em diante aperta sem passar de -1,9 dB.
#[inline]
pub fn amaciar(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.5 { x } else { (0.5 + 0.3 * ((a - 0.5) / 0.3).tanh()) * x.signum() }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn peca() -> Peca {
        let mut p = Peca::nova("teste", 2.0, 120.0, 0.0, -6.0);
        p.canal(Inst::Kalimba, 0.0, 0.0, 0.2);
        p
    }

    #[test]
    fn notacao_divide_segura_e_repete() {
        let mut p = peca();
        p.parte("G | C").toca(Inst::Kalimba, 1.0, "G4 -/A4 . B4'");
        let n = &p.faixas[0].1;
        assert_eq!(n.len(), 6);
        assert_eq!((n[0].t, n[0].dur, n[0].alt), (0.0, 0.75, 67.0));
        assert_eq!((n[1].t, n[1].dur, n[1].alt), (0.75, 0.25, 69.0));
        assert!((n[2].t, n[3].t) == (1.5, 2.0) && n[2].dur < 0.25);
    }

    #[test]
    fn vozes_andam_pouco() {
        let mut p = peca();
        p.parte("G | C | D7 | G").toca(Inst::Kalimba, 1.0, "1+2+3+4");
        let v: Vec<Vec<f32>> = p.faixas[0].1.chunks(4).map(|c| c.iter().map(|n| n.alt).collect()).collect();
        for w in v.windows(2) {
            let anda: f32 = w[0].iter().zip(&w[1]).map(|(a, b)| (a - b).abs()).sum();
            assert!(anda <= 9.0, "salto de {anda} entre {w:?}");
        }
    }

    #[test]
    fn segunda_voz_cai_no_acorde() {
        let (g, f) = (Acorde::ler("G", 0.0, 1.0), Acorde::ler("F", 0.0, 1.0));
        assert_eq!(segunda_voz(74.0, -2, &g, true), 71.0); // ré -> si
        assert_eq!(segunda_voz(69.0, -2, &f, true), 65.0); // lá -> fá natural
        assert_eq!(segunda_voz(71.0, -2, &g, true), 67.0); // si -> sol
        assert_eq!(segunda_voz(67.0, -2, &f, false), 64.0); // sol -> mi
        assert_eq!(segunda_voz(72.0, -2, &Acorde::ler("C", 0.0, 1.0), true), 67.0); // dó -> sol, a quarta
        let (b7, cm) = (Acorde::ler("B7/D#", 0.0, 1.0), Acorde::ler("Cm6", 0.0, 1.0));
        assert_eq!(segunda_voz(78.0, -2, &b7, true), 75.0); // fá sustenido -> ré sustenido
        assert_eq!(segunda_voz(79.0, -2, &cm, true), 75.0); // sol -> mi bemol
    }

    #[test]
    fn andamento_muda_a_duracao() {
        let mut p = peca();
        p.parte("G | G | G | G");
        assert!((p.duracao() - 4.0).abs() < 1e-3);
        assert_eq!(p.cansa(3.0), 0.0);
        p.andamento(0.0, 1.0).andamento(2.0, 1.0).andamento(4.0, 0.5);
        assert!((p.duracao() - (2.0 + 4.0 * 2f32.ln())).abs() < 0.02, "{}", p.duracao());
        // No fim, à metade da velocidade, o pente já desceu; correr mais que o normal não o faz subir.
        assert!(p.cansa(3.0) == 0.0 && (p.cansa(8.0) + 0.7).abs() < 1e-3);
        p.andamento(5.0, 1.5);
        assert_eq!(p.cansa(10.0), 0.0);
    }
}
