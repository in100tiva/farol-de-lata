//! As camadas contínuas do lugar, cada uma um laço que emenda sem costura: o que é ruído funde o fim com o
//! começo, e o que é acontecimento (pio, bolha, estalo) dá a volta. O nome da função é o nome do campo em `Ambiente`.
use crate::base::*;
use crate::efeitos::sintetizar;
use crate::instrumentos::{Inst, Tecla};
use crate::sala::Sala;
use crate::voz::Fala;
use crate::{Ambiente, Efeito, Humor, Voz};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const CAMADAS: usize = Ambiente::CAMADAS.len();
/// Taxa em que os laços são guardados.
pub const TAXA_AMBIENTE: f32 = 32_000.0;
const FS: f32 = TAXA_AMBIENTE;

/// Um laço em construção.
struct Laco {
    s: Vec<f32>,
    d: Dado,
}

impl Laco {
    fn novo(seg: f32, semente: u64) -> Self {
        Laco { s: vec![0.0; (seg * FS) as usize], d: Dado::novo(semente) }
    }
    fn volta(&self) -> f32 {
        self.s.len() as f32 / FS
    }

    /// Soma ruído contínuo: `f` recebe o ruído branco e onde está no laço (0..1). A sobra depois do fim funde
    /// com o começo em força constante.
    fn ruido(&mut self, mut f: impl FnMut(f32, f32) -> f32) {
        let (n, x) = (self.s.len(), (0.6 * FS) as usize);
        for i in 0..n + x {
            let v = f(self.d.mm(1.0), (i % n) as f32 / n as f32);
            let t = |k: usize| k as f32 / x as f32 * FRAC_PI_2;
            if i < x {
                self.s[i] += v * t(i).sin();
            } else if i < n {
                self.s[i] += v;
            } else {
                self.s[i - n] += v * t(i - n).cos();
            }
        }
    }

    /// Cola um som em `t` segundos; o que passar do fim volta para o começo.
    fn cola(&mut self, t: f32, som: &[f32], v: f32) {
        let n = self.s.len();
        let ini = (t * FS) as usize;
        for (k, x) in som.iter().enumerate() {
            self.s[(ini + k) % n] += x * v;
        }
    }
    fn nota(&mut self, t: f32, i: Inst, alt: f32, dur: f32, forca: f32, v: f32) {
        let s = i.tocar(Tecla { alt, dur, forca, de: 0.0 }, &mut self.d, FS);
        self.cola(t, &s, v);
    }
    /// Um efeito do jogo ouvido de longe: o ar come o que está acima de `corte`.
    fn efeito(&mut self, t: f32, e: Efeito, variante: u32, corte: f32, v: f32) {
        let mut ar = [Polo::novo(corte, TAXA); 2];
        let s: Vec<f32> = sintetizar(e, variante).iter().map(|x| ar.iter_mut().fold(*x, |x, p| p.baixa(x))).collect();
        // Da taxa dos efeitos para a do laço: três amostras viram duas.
        let s: Vec<f32> = (0..s.len() / 3 * 2).map(|i| if i % 2 == 0 { s[i / 2 * 3] } else { (s[i / 2 * 3 + 1] + s[i / 2 * 3 + 2]) * 0.5 }).collect();
        self.cola(t, &s, v);
    }
    /// Alguém falando, já com o que a distância come.
    fn fala(&mut self, t: f32, corte: f32, v: f32) {
        let voz = Voz { tom: self.d.entre(0.7, 1.45), aspereza: self.d.f() * 0.4, velocidade: self.d.entre(0.85, 1.25), nasal: self.d.f() * 0.5 };
        let humor = [Humor::Neutro, Humor::Feliz, Humor::Feliz, Humor::Bravo][self.d.indice(4)];
        let mut fala = Fala::nova(voz, humor, 5 + self.d.indice(14) as u32, (self.d.f() * 1e6) as u64, FS);
        let mut ar = Polo::novo(corte, FS);
        let s: Vec<f32> = std::iter::from_fn(|| fala.mais()).flatten().map(|x| ar.baixa(x)).collect();
        self.cola(t, &s, v);
    }

    fn quando(&mut self) -> f32 {
        self.d.f() * self.volta()
    }

    /// Longe: o som passa pela sala e volta só com o eco misturado. Duas voltas, para o eco também dar a volta.
    fn longe(&mut self, t60: f32, eco: f32) {
        let mut sala = Sala::nova(t60, 3200.0, FS);
        for x in &self.s {
            sala.passo(*x);
        }
        self.s.iter_mut().for_each(|x| *x += sala.passo(*x)[0] * eco);
    }

    /// Fecha o laço no volume pedido (LUFS médio no laço todo). Estalo solto que passar de -7 dB amassa macio.
    fn fechar(mut self, volume: f32) -> Vec<i16> {
        // Pancada empurra a onda para um lado só: tira o que está abaixo do que se ouve. Uma volta antes, para o
        // filtro chegar na emenda como vai sair dela.
        let mut grave = Polo::novo(30.0, FS);
        self.s.iter().for_each(|v| _ = grave.alta(*v));
        self.s.iter_mut().for_each(|v| *v = grave.alta(*v));
        let e = energia_ouvida(&self.s, 0.4, FS);
        let media = e.iter().sum::<f32>() / e.len() as f32;
        let g = (10f32.powf((volume + 0.691) / 10.0) / media.max(1e-12)).sqrt();
        self.s.iter().map(|v| (0.45 * (v * g / 0.45).tanh() * 32767.0) as i16).collect()
    }
}

/// Rajada: ondas lentas que dão voltas inteiras no laço, de 0 a 1.
fn rajada(x: f32, a: f32) -> f32 {
    let o = |k: f32, f: f32| (TAU * (k * x + f)).sin();
    (0.5 + 0.28 * o(1.0, a) + 0.17 * o(3.0, a * 2.7) + 0.11 * o(5.0, a * 5.1)).clamp(0.0, 1.0)
}

/// Distância até `q` no laço, pelo lado mais curto: de -0.5 (vai chegar) a 0.5 (já passou).
fn perto_de(x: f32, q: f32) -> f32 {
    (x - q + 0.5).rem_euclid(1.0) - 0.5
}

/// Pio: assobio curtinho que anda por estes pontos (fração do tempo, hertz).
fn pio(pontos: &[(f32, f32)], dur: f32, rouco: f32, d: &mut Dado) -> Vec<f32> {
    let n = (dur * FS) as usize;
    let mut fase = 0.0f32;
    (0..n)
        .map(|k| {
            let x = k as f32 / n as f32;
            fase = (fase + curva(pontos, x) * (1.0 + d.mm(rouco)) / FS).fract();
            let w = fase * TAU;
            (w.sin() + 0.10 * (2.0 * w).sin()) * (PI * x).sin().max(0.0).powf(0.7)
        })
        .collect()
}

/// Vento na grade do farol: o corpo, e dois ferros que uivam em quinta quando a rajada aperta. `forca` 1 = brisa; 2 =
/// vendaval.
fn venta(l: &mut Laco, forca: f32) {
    let (mut corpo, mut ferros, mut veu) = (Filtro::novo(200.0, 0.6, FS), [Filtro::novo(300.0, 11.0, FS); 2], Polo::novo(1500.0, FS));
    let mut k = 0u32;
    let mut g = 0.0;
    l.ruido(|r, x| {
        if k & 31 == 0 {
            g = rajada(x, 0.13);
            corpo.afinar((150.0 + 210.0 * g) * forca.sqrt(), 0.6, FS);
            let f = (230.0 + 130.0 * rajada(x, 0.41)) * forca.sqrt();
            ferros.iter_mut().zip([1.0, 1.49]).for_each(|(ferro, sobe)| ferro.afinar(f * sobe, 11.0, FS));
        }
        k += 1;
        veu.baixa(corpo.faixa(r)) * (0.35 + 1.1 * g) + ferros.iter_mut().map(|ferro| ferro.faixa(r)).sum::<f32>() * 3.0 * forca * g * g
    });
}

/// Chuva em chapa: o telhado do farol tem oito folhas de lata, cada uma com a sua nota surda, e o pingo escolhe em qual
/// cai; muitos fracos e uns poucos aqui em cima. Por baixo, a chuva no mar.
fn chove(l: &mut Laco, forca: f32) {
    let (mut longe, mut veu) = (Filtro::novo(620.0, 0.5, FS), Polo::novo(2600.0, FS));
    l.ruido(|r, x| veu.baixa(longe.faixa(r)) * 0.09 * (0.75 + 0.25 * rajada(x, 0.5)) * forca);
    let chapas: [f32; 8] = std::array::from_fn(|i| 430.0 * 2.7f32.powf((i as f32 + l.d.f()) / 8.0));
    for _ in 0..(110.0 * forca * l.volta()) as u32 {
        let (t, f, v) = (l.quando(), chapas[l.d.indice(8)], 0.05 + 0.6 * l.d.f().powi(6));
        let g = golpe(l.d.entre(0.4, 1.1), 0.3, &mut l.d, FS);
        let mut s = vec![0.0; (0.06 * FS) as usize];
        ressoar(&mut s, &g, &[(f, 0.5, 0.045), (f * 1.66, 0.4, 0.034), (f * 2.64, 0.2, 0.022), (f * 4.1, 0.08, 0.012)], FS);
        l.cola(t, &s, v);
    }
}

pub fn vento() -> Vec<i16> {
    let mut l = Laco::novo(17.0, 1);
    venta(&mut l, 1.0);
    l.fechar(-28.0)
}

pub fn passaros() -> Vec<i16> {
    let mut l = Laco::novo(26.0, 2);
    // Sabiá: frases redondas de flauta, cada nota entortando para um lado.
    for ini in [0.8, 9.3, 17.2] {
        let mut t = ini;
        for _ in 0..5 + l.d.indice(4) {
            let (f, dur, vira) = (l.d.entre(1850.0, 2750.0), l.d.entre(0.11, 0.25), l.d.entre(0.86, 1.22));
            let s = pio(&[(0.0, f), (0.45, f * vira), (1.0, f * mistura(vira, 1.0, l.d.f()))], dur, 0.0, &mut l.d);
            let v = l.d.entre(0.35, 0.6);
            l.cola(t, &s, v);
            t += dur + l.d.entre(0.02, 0.13);
        }
    }
    // Bem-te-vi, no galho de sempre.
    for ini in [6.4, 7.5, 22.6] {
        for (t, dur, p) in [(0.0, 0.11, [(0.0, 2350.0), (0.5, 2950.0), (1.0, 2800.0)]), (0.15, 0.09, [(0.0, 2250.0), (0.5, 2600.0), (1.0, 2450.0)]), (0.27, 0.36, [(0.0, 2700.0), (0.35, 3650.0), (1.0, 2500.0)])] {
            let s = pio(&p, dur, 0.09, &mut l.d);
            l.cola(ini + t, &s, 0.42);
        }
    }
    // Tico-tico: dois assobios e um trinado.
    for ini in [4.1, 14.2, 20.4] {
        for (t, f) in [(0.0, 3550.0), (0.30, 3200.0)] {
            let s = pio(&[(0.0, f * 1.04), (1.0, f * 0.97)], 0.22, 0.0, &mut l.d);
            l.cola(ini + t, &s, 0.22);
        }
        for i in 0..8 {
            let s = pio(&[(0.0, 2900.0), (1.0, 2350.0)], 0.055, 0.0, &mut l.d);
            l.cola(ini + 0.60 + 0.072 * i as f32, &s, 0.18);
        }
    }
    // Bicharada miúda conversando no mato, longe.
    for _ in 0..34 {
        let (t, f, v) = (l.quando(), l.d.entre(3000.0, 5200.0), l.d.entre(0.03, 0.10));
        let s = pio(&[(0.0, f), (0.5, f * 1.15), (1.0, f * 0.9)], 0.05, 0.0, &mut l.d);
        l.cola(t, &s, v);
        l.cola(t + 0.09, &s, v * 0.7);
    }
    l.longe(1.4, 0.5);
    l.fechar(-32.0)
}

pub fn grilos() -> Vec<i16> {
    let mut l = Laco::novo(13.0, 3);
    // (hertz, cantos por volta, volume): cada grilo no seu compasso, que fecha certo no laço.
    for (f, cantos, v) in [(4310.0, 25, 0.5), (4630.0, 21, 0.32), (4080.0, 31, 0.2)] {
        for c in 0..cantos {
            // De vez em quando ele descansa.
            if l.d.chance(0.12) {
                continue;
            }
            let forca = v * l.d.entre(0.7, 1.0);
            for p in 0..3 {
                let s = pio(&[(0.0, f * 0.985), (0.4, f), (1.0, f * 0.97)], 0.021, 0.02, &mut l.d);
                l.cola(l.volta() * (c as f32 + 0.3) / cantos as f32 + p as f32 * 0.030, &s, forca * [0.55, 0.85, 1.0][p]);
            }
        }
    }
    // O coro lá no fundo do mato.
    let mut f = Filtro::novo(3900.0, 14.0, FS);
    l.ruido(|r, x| f.faixa(r) * 0.16 * (0.6 + 0.4 * (TAU * x * 13.0 * 31.0).sin()) * (0.6 + 0.4 * rajada(x, 0.3)));
    l.longe(1.2, 0.35);
    l.fechar(-36.0)
}

pub fn riacho() -> Vec<i16> {
    let mut l = Laco::novo(15.0, 4);
    let (mut fundo, mut meio, mut treme) = (Filtro::novo(420.0, 0.7, FS), Filtro::novo(1350.0, 0.8, FS), Polo::novo(5.0, FS));
    let mut outro = Dado::novo(44);
    l.ruido(|r, x| {
        let t = 1.0 + 22.0 * treme.baixa(outro.mm(1.0));
        fundo.faixa(r) * 0.30 * (0.7 + 0.3 * rajada(x, 0.7)) + meio.faixa(r) * 0.11 * t
    });
    for _ in 0..520 {
        let (t, f, v) = (l.quando(), 380.0 * 4.2f32.powf(l.d.f()), l.d.f().powi(2) * 0.48 + 0.04);
        let s = bolha(f, (l.d.entre(7.0, 16.0) / f).max(0.008), FS);
        l.cola(t, &s, v);
    }
    l.fechar(-31.0)
}

pub fn fogo() -> Vec<i16> {
    let mut l = Laco::novo(16.0, 5);
    for i in 0..8 {
        l.nota(i as f32 * 2.0, Inst::Fogo, 1.0, 4.0, 0.9, 0.32);
    }
    let mut chia = Filtro::novo(5200.0, 0.7, FS);
    l.ruido(|r, x| chia.faixa(r) * 0.010 * (0.4 + rajada(x, 0.2)));
    for _ in 0..130 {
        // Muitos estalinhos, poucos estalos.
        let (t, forca) = (l.quando(), 0.12 + 0.5 * l.d.f().powi(3));
        l.nota(t, Inst::Fogo, 0.0, 0.2, forca, 0.9);
    }
    l.fechar(-30.0)
}

pub fn chuva() -> Vec<i16> {
    let mut l = Laco::novo(14.0, 7);
    chove(&mut l, 1.0);
    // Goteira num balde de lata pela metade: o balde responde, e a gota fecha.
    for _ in 0..11 {
        let (t, f) = (l.quando(), l.d.entre(480.0, 900.0));
        let mut s = vec![0.0; (0.2 * FS) as usize];
        let g = golpe(1.0, 0.3, &mut l.d, FS);
        ressoar(&mut s, &g, &[(318.0, 0.25, 0.12), (735.0, 0.16, 0.10), (1240.0, 0.06, 0.06)], FS);
        l.cola(t, &s, 0.5);
        l.cola(t + 0.012, &bolha(f, 9.0 / f, FS), 0.16);
    }
    l.fechar(-27.0)
}

pub fn mar() -> Vec<i16> {
    let mut l = Laco::novo(27.0, 8);
    let volta = l.volta();
    // Três ondas de tamanhos diferentes, sem compasso: (onde quebra no laço, tamanho).
    let ondas = [(0.13, 1.0), (0.45, 0.6), (0.72, 0.8)];
    let (mut longe, mut corpo, mut espuma, mut veu) = (Filtro::novo(170.0, 0.6, FS), Filtro::novo(600.0, 0.6, FS), Filtro::novo(4600.0, 0.5, FS), Polo::novo(1700.0, FS));
    let (mut k, mut cresce, mut chia) = (0u32, 0.0, 0.0);
    l.ruido(|r, x| {
        if k & 31 == 0 {
            (cresce, chia) = ondas.iter().fold((0.0, 0.0), |(c, e), &(q, v)| {
                let t = perto_de(x, q) * volta;
                (c + v * curva(&[(-3.6, 0.0), (-1.2, 0.35), (0.1, 1.0), (1.6, 0.22), (4.0, 0.0)], t), e + v * curva(&[(-1.4, 0.0), (0.5, 1.0), (2.4, 0.42), (5.0, 0.10), (7.5, 0.0)], t))
            });
            corpo.afinar(280.0 + 1200.0 * cresce, 0.6, FS);
        }
        k += 1;
        veu.baixa(longe.faixa(r) * (0.40 + 1.3 * cresce) + corpo.faixa(r) * 0.65 * cresce) + espuma.faixa(r) * 0.07 * chia
    });
    // Rochedo não chia como areia: engole a onda em golfadas nas frestas e devolve em fio.
    for (q, tamanho) in ondas {
        for i in 0..9 {
            let i = i as f32;
            let (t, f, v) = (0.5 + 0.34 * i + l.d.f() * 0.25, 110.0 * 3.2f32.powf(l.d.f()), l.d.entre(0.30, 0.90) * tamanho / (1.0 + 0.15 * i));
            l.cola(q * volta + t, &bolha(f, 9.0 / f, FS), v);
        }
        for _ in 0..30 {
            let (x, f, v) = (l.d.f(), 500.0 * 3.2f32.powf(l.d.f()), l.d.entre(0.06, 0.22) * tamanho);
            l.cola(q * volta + 0.9 + 4.0 * x, &bolha(f, 8.0 / f, FS), v * (1.0 - 0.8 * x));
        }
    }
    l.fechar(-28.0)
}

pub fn caverna() -> Vec<i16> {
    let mut l = Laco::novo(23.0, 9);
    // Pingos em poças de tamanhos diferentes; às vezes um chama outro logo atrás.
    for _ in 0..13 {
        let (t, f) = (l.quando(), 620.0 * 3.4f32.powf(l.d.f()));
        for i in 0..1 + l.d.indice(3) {
            let (x, v) = (t + i as f32 * l.d.entre(0.11, 0.30), l.d.entre(0.12, 0.32) / (1.0 + 0.6 * i as f32));
            let s = bolha(f * l.d.entre(0.94, 1.10), 14.0 / f, FS);
            l.cola(x, &s, v);
        }
    }
    // Uma pedrinha que rola lá no fundo.
    for t in [7.3, 18.6] {
        l.efeito(t, Efeito::PassoPedra, 3, 1800.0, 1.2);
        l.efeito(t + 0.21, Efeito::PassoPedra, 5, 1400.0, 0.6);
    }
    l.longe(3.0, 0.9);
    // O vão inteiro soa grave, como quem sopra num garrafão.
    let mut vao = [(57.0, 9.0, 1.6), (86.0, 11.0, 1.1), (133.0, 12.0, 0.7), (218.0, 8.0, 0.35)].map(|(f, q, v)| (Filtro::novo(f, q, FS), v));
    l.ruido(|r, x| vao.iter_mut().enumerate().map(|(i, (f, v))| f.faixa(r) * *v * (0.35 + 0.65 * rajada(x, 0.19 * i as f32))).sum::<f32>() * 0.45);
    l.fechar(-34.0)
}

pub fn cidade() -> Vec<i16> {
    let mut l = Laco::novo(29.0, 10);
    for _ in 0..12 {
        let t = l.quando();
        l.fala(t, 1100.0, 0.20);
    }
    // Buzinas a umas quadras daqui.
    for (t, a, b, dur) in [(5.2, 65.0, 69.0, 0.16), (5.5, 65.0, 69.0, 0.42), (19.7, 62.0, 66.0, 0.30)] {
        l.nota(t, Inst::Metais, a, dur, 0.5, 0.09);
        l.nota(t, Inst::Metais, b, dur, 0.5, 0.09);
    }
    l.longe(1.7, 0.7);
    // O trânsito que não acaba, e por cima os carros que passam: cada um chega, passa e leva o som embora mais grave.
    let volta = l.volta();
    let carros = [(0.08, 1.0, 1.0), (0.27, 0.7, 1.25), (0.49, 0.9, 0.85), (0.66, 0.6, 1.1), (0.88, 0.8, 0.95)];
    let (mut fundo, mut rua, mut pneu, mut ar) = (Filtro::novo(130.0, 0.6, FS), Filtro::novo(420.0, 0.6, FS), Filtro::novo(800.0, 1.0, FS), Polo::novo(1300.0, FS));
    let (mut k, mut g) = (0u32, 0.0);
    l.ruido(|r, x| {
        if k & 63 == 0 {
            let (mut soma, mut tom) = (1e-3, 1e-3);
            for (q, v, f) in carros {
                let t = perto_de(x, q) * volta;
                let perto = v / (1.0 + (t / 1.1).powi(2));
                soma += perto;
                tom += perto * f * (1.0 - 0.14 * (t / 0.6).tanh());
            }
            g = soma;
            pneu.afinar(760.0 * tom / soma, 1.0, FS);
        }
        k += 1;
        ar.baixa(fundo.faixa(r) * 0.55 + rua.faixa(r) * 0.12 * (0.6 + 0.4 * rajada(x, 0.6)) + pneu.faixa(r) * 0.42 * g)
    });
    l.fechar(-30.0)
}

pub fn multidao() -> Vec<i16> {
    let mut l = Laco::novo(19.0, 11);
    // Cada um começa na sua fatia da volta: assim nunca se calam todos juntos.
    for i in 0..60 {
        let (t, v) = ((i as f32 + l.d.f()) / 60.0 * l.volta(), l.d.entre(0.10, 0.30));
        l.fala(t, 2100.0, v);
    }
    // Três multidões pelo preço de uma: a mesma gente noutra hora, em outro canto.
    let gente = l.s.clone();
    l.cola(6.1, &gente, 0.75);
    l.cola(12.9, &gente, 0.6);
    for (t, v) in [(4.4, 1), (11.8, 3), (15.9, 0)] {
        l.efeito(t, Efeito::Risada, v, 1700.0, 0.5);
    }
    l.longe(1.3, 0.6);
    for i in 0..7 {
        let t = (i as f32 + l.d.f()) / 7.0 * l.volta();
        l.fala(t, 4500.0, 0.34);
    }
    l.fechar(-27.0)
}

pub fn maquina() -> Vec<i16> {
    let mut l = Laco::novo(12.0, 12);
    let volta = l.volta();
    // O zumbido da rede e seus múltiplos: 60 ciclos por segundo cabem inteiros na volta.
    for (n, v) in [(1.0, 0.30), (2.0, 0.34), (3.0, 0.12), (4.0, 0.15), (5.0, 0.05), (6.0, 0.08), (8.0, 0.045), (10.0, 0.03), (14.0, 0.015)] {
        let ini = l.d.f();
        l.s.iter_mut().enumerate().for_each(|(k, o)| *o += 0.16 * v * (TAU * ((60.0 * n * k as f32 / FS).fract() + ini)).sin());
    }
    // Ventoinha: ar cortado 24 vezes por segundo.
    let (mut ar, mut duto) = (Filtro::novo(950.0, 0.8, FS), Filtro::novo(310.0, 1.4, FS));
    l.ruido(|r, x| (ar.faixa(r) * 0.045 + duto.faixa(r) * 0.07) * (1.0 + 0.45 * (TAU * 24.0 * x * volta).sin()));
    // Pistão: desce com peso, solta o ar. Um em cada três vem mais forte.
    for i in 0..18 {
        let (t, v) = (i as f32 * volta / 18.0, if i % 3 == 0 { 1.0 } else { 0.7 });
        let mut s = vec![0.0; (0.30 * FS) as usize];
        let g = golpe(4.0, 0.4, &mut l.d, FS);
        ressoar(&mut s, &g, &[(68.0, 0.50, 0.12), (143.0, 0.34, 0.09), (412.0, 0.12, 0.05), (980.0, 0.05, 0.04)], FS);
        let mut chia = Filtro::novo(3400.0, 0.8, FS);
        for (k, o) in s.iter_mut().enumerate().skip((0.09 * FS) as usize) {
            let x = k as f32 / FS - 0.09;
            *o += chia.faixa(l.d.mm(1.0)) * 0.16 * degrau(0.0, 0.01, x) * (-x / 0.045).exp();
        }
        l.cola(t, &s, 0.55 * v);
    }
    // Relés.
    for t in [2.15, 2.31, 7.92, 10.6] {
        l.nota(t, Inst::Tique, 0.0, 0.1, 0.5, 0.10);
    }
    l.fechar(-29.0)
}

pub fn tempestade() -> Vec<i16> {
    let mut l = Laco::novo(31.0, 13);
    for (t, v, forca) in [(2.0, 0, 1.0), (13.5, 1, 0.6), (22.4, 2, 0.8)] {
        l.efeito(t, Efeito::Trovao, v, 520.0, 3.6 * forca);
    }
    l.longe(1.8, 0.5);
    chove(&mut l, 1.7);
    venta(&mut l, 1.7);
    l.fechar(-24.0)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_laco_emenda_e_e_limpo() {
        for (nome, fazer) in Ambiente::CAMADAS {
            let s: Vec<f32> = fazer().iter().map(|v| *v as f32 / 32768.0).collect();
            let n = s.len();
            let pico = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!((0.03..0.46).contains(&pico), "{nome}: pico {pico}");
            assert!((s.iter().sum::<f32>() / n as f32).abs() < 0.002, "{nome}: fora do centro");
            // O salto na emenda é do tamanho dos saltos de sempre.
            let salto = |i: usize| (s[(i + 1) % n] - s[i % n]).abs();
            let comum = (n - 4000..n + 4000).filter(|i| *i != n - 1).map(salto).fold(0.0f32, f32::max);
            assert!(salto(n - 1) <= comum, "{nome}: estala na emenda");
            // E a força também não muda ali mais do que muda no resto da volta.
            let forca = |i: usize| s[i..i + 800].iter().map(|v| v * v).sum::<f32>() + 1e-3;
            let degrau = |antes: usize, depois: usize| (forca(depois) / forca(antes)).ln().abs();
            let comum = (0..n / 800 - 1).map(|k| degrau(k * 800, k * 800 + 800)).fold(0.0f32, f32::max);
            assert!(degrau(n - 800, 0) <= comum, "{nome}: degrau na emenda");
        }
    }
}
