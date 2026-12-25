//! Os pincéis dos sons curtos. Cada um soma um gesto na tela a partir do segundo `t`: pancada, sopro, estrondo, nota
//! que anda, voz, grão. Uma receita de `efeitos` é uma lista curta deles.
use crate::base::*;
use crate::instrumentos::{Inst, Tecla, dente};
use crate::sala::Sala;
use crate::voz::*;
use std::f32::consts::{PI, TAU};

/// Rascunho de um efeito: pedaços de som colados no tempo. Cresce sozinho.
pub struct Tela {
    pub s: Vec<f32>,
    pub d: Dado,
}

/// Morro suave de 0 a 1 e de volta. Nunca negativo: quase todo uso eleva a uma potência.
pub fn sino(x: f32) -> f32 {
    (PI * x.clamp(0.0, 1.0)).sin().max(0.0)
}

impl Tela {
    pub fn cola(&mut self, t: f32, som: &[f32]) {
        let i = (t.max(0.0) * TAXA) as usize;
        if self.s.len() < i + som.len() {
            self.s.resize(i + som.len(), 0.0);
        }
        self.s[i..].iter_mut().zip(som).for_each(|(o, x)| *o += x);
    }

    pub fn nota(&mut self, t: f32, i: Inst, alt: f32, dur: f32, forca: f32) {
        self.ligada(t, i, alt, dur, forca, 0.0);
    }
    /// Nota que escorrega de outra altura.
    pub fn ligada(&mut self, t: f32, i: Inst, alt: f32, dur: f32, forca: f32, de: f32) {
        let n = i.tocar(Tecla { alt, dur, forca, de }, &mut self.d, TAXA);
        self.cola(t, &n);
    }

    /// Pancada de `ms` milissegundos num objeto: (hertz, volume, segundos até sumir). Nunca pega no mesmo
    /// lugar, então cada modo sai com uma força.
    pub fn bate(&mut self, t: f32, ms: f32, modos: &[(f32, f32, f32)]) {
        let g = golpe(ms, 0.4, &mut self.d, TAXA);
        let m: Vec<_> = modos.iter().map(|&(f, v, s)| (f * self.d.entre(0.985, 1.015), v * self.d.entre(0.55, 1.35), s)).collect();
        self.ressoa(t, &g, &m);
    }
    /// O mesmo sem sorteio: para o que tem nota certa.
    pub fn ressoa(&mut self, t: f32, g: &[f32], modos: &[(f32, f32, f32)]) {
        let fim = modos.iter().fold(0.0f32, |m, x| m.max(x.2)) * 1.2;
        let mut s = vec![0.0; g.len() + (fim * TAXA) as usize];
        ressoar(&mut s, g, modos, TAXA);
        apagar(&mut s, 5.0, TAXA);
        self.cola(t, &s);
    }

    /// Ar por uma fresta: ruído numa faixa que anda. `f` recebe os segundos do som e devolve (hertz, Q, volume).
    pub fn sopra(&mut self, t: f32, dur: f32, f: impl Fn(f32) -> (f32, f32, f32)) {
        self.ruido(t, dur, f, Filtro::faixa);
    }
    /// Massa de ar: ruído só até um corte que anda. `f` devolve (hertz, volume).
    pub fn estronda(&mut self, t: f32, dur: f32, f: impl Fn(f32) -> (f32, f32)) {
        let f = |x| {
            let (hz, v) = f(x);
            (hz, 0.7, v)
        };
        self.ruido(t, dur, f, Filtro::baixa);
    }
    fn ruido(&mut self, t: f32, dur: f32, f: impl Fn(f32) -> (f32, f32, f32), passa: impl Fn(&mut Filtro, f32) -> f32) {
        let (mut filtro, mut g, mut alvo) = (Filtro::novo(1000.0, 1.0, TAXA), 0.0, 0.0);
        let mut s = vec![0.0; (dur * TAXA) as usize];
        for (k, o) in s.iter_mut().enumerate() {
            if k % 16 == 0 {
                let (hz, q, v) = f(k as f32 / TAXA);
                filtro.afinar(hz, q, TAXA);
                // Faixa estreita deixa passar menos ruído: compensa para o volume valer igual em qualquer uma.
                alvo = v * (q * 8000.0 / hz).sqrt();
            }
            g += 0.06 * (alvo - g);
            *o = passa(&mut filtro, self.d.mm(1.0)) * g;
        }
        apagar(&mut s, 3.0, TAXA);
        self.cola(t, &s);
    }

    /// Corpo macio cuja nota anda (rolha, elástico, bolha): `f` devolve (hertz, volume).
    pub fn canta(&mut self, t: f32, dur: f32, f: impl Fn(f32) -> (f32, f32)) {
        let mut s = vec![0.0; (dur * TAXA) as usize];
        let (mut fase, mut g, mut passo, mut alvo) = (0.0f32, 0.0, 0.0, 0.0);
        for (k, o) in s.iter_mut().enumerate() {
            if k % 8 == 0 {
                let (hz, v) = f(k as f32 / TAXA);
                (passo, alvo) = (hz / TAXA, v);
            }
            g += 0.025 * (alvo - g);
            fase = (fase + passo).fract();
            let w = fase * TAU;
            *o = (w.sin() + 0.24 * (2.0 * w).sin() + 0.09 * (3.0 * w).sin()) * g;
        }
        apagar(&mut s, 4.0, TAXA);
        self.cola(t, &s);
    }

    /// Garganta: `f` diz o que a boca faz em cada instante. `escala` é o tamanho da cabeça: 1 = adulto, 1.5 = bicho
    /// miúdo, 0.6 = fera.
    pub fn boca(&mut self, t: f32, dur: f32, escala: f32, f: impl Fn(f32) -> Boca) {
        let mut s = vec![0.0; ((dur + 0.02) * TAXA) as usize];
        vocalizar(&mut s, escala, self.d.f().to_bits() as u64, TAXA, |x| if x < dur { f(x) } else { Boca { f0: 200.0, ..f(dur) } });
        apagar(&mut s, 18.0, TAXA);
        self.cola(t, &s);
    }

    /// Folhas, papel, terra: grãos de ruído soltos, mais juntos no meio.
    pub fn graos(&mut self, t: f32, dur: f32, n: u32, (lo, hi): (f32, f32), v: f32) {
        for _ in 0..n {
            let x = (self.d.f() + self.d.f()) * 0.5 * dur;
            let (hz, seg, v) = (lo * (hi / lo).powf(self.d.f()), self.d.entre(0.008, 0.032), v * self.d.entre(0.25, 1.0));
            self.sopra(t + x, seg, |y| (hz, 1.6, v * sino(y / seg).powi(2)));
        }
    }

    /// Madeira que range: gruda e solta, `ritmo` vezes por segundo.
    pub fn range(&mut self, t: f32, dur: f32, ritmo: impl Fn(f32) -> f32, modos: &[(f32, f32, f32)]) {
        let mut g = vec![0.0; (dur * TAXA) as usize];
        let mut x = 0.0;
        while x < dur {
            let v = sino(x / dur).powf(0.7) * self.d.entre(0.5, 1.0);
            let i = (x * TAXA) as usize;
            g[i..].iter_mut().take(28).enumerate().for_each(|(k, o)| *o += v * sino(k as f32 / 28.0) / 18.0);
            x += self.d.entre(0.86, 1.14) / ritmo(x);
        }
        self.ressoa(t, &g, modos);
    }

    /// Pedaço de madeira caindo ou batendo em outro.
    pub fn toco(&mut self, t: f32, f: f32, v: f32) {
        self.bate(t, 1.4, &[(f, 0.7 * v, 0.075), (f * 2.41, 0.42 * v, 0.045), (f * 4.57, 0.2 * v, 0.026), (f * 7.3, 0.08 * v, 0.014)]);
    }
    /// Rolha: um estalinho de ar e a nota que sobe ou desce.
    pub fn rolha(&mut self, t: f32, de: f32, ate: f32, dur: f32, v: f32) {
        self.canta(t, dur * 2.2, |x| (de * (ate / de).powf((x / dur).min(1.0).powf(0.7)), v * degrau(0.0, 0.004, x) * (-1.7 * (x / dur).powi(2)).exp()));
        self.sopra(t, 0.02, |x| (ate.max(de) * 2.2, 0.8, 0.35 * v * (-x / 0.004).exp()));
    }

    /// Dente de catraca, o estalo da casa: `k` é a altura e `peso`, quanto da caixa responde embaixo.
    pub fn dente(&mut self, t: f32, k: f32, peso: f32, v: f32) {
        let s: Vec<f32> = dente(k, peso, &mut self.d, TAXA).iter().map(|x| x * v).collect();
        self.cola(t, &s);
    }
    /// Dente do pente da caixinha, mas abafado: a nota morre em `vida` segundos.
    pub fn pente(&mut self, t: f32, alt: f32, vida: f32, v: f32) {
        let (f, g) = (hz(alt), golpe(0.5, 0.2, &mut self.d, TAXA));
        self.ressoa(t, &g, &[(f * 0.9994, 0.34 * v, vida), (f * 1.0008, 0.18 * v, vida * 0.7), (f * 2.002, 0.05 * v, vida * 0.45), (f * 2.994, 0.045 * v, vida * 0.3), (f * 6.27, 0.09 * v, 0.05)]);
    }
    /// Pingo que cai na chapa: a gota fecha, e a lata responde.
    pub fn pingo(&mut self, t: f32, f: f32, v: f32) {
        self.bate(t, 0.6, &[(f, 0.5 * v, 0.040), (f * 1.66, 0.34 * v, 0.030), (f * 2.64, 0.14 * v, 0.018)]);
    }
    /// Apito de lata: dois canos em terça menor, um deles sempre um fio fora, e o ar que chega antes da nota. `anda`
    /// recebe de 0 a 1 no sopro e devolve (semitons, força).
    pub fn apito(&mut self, t: f32, dur: f32, alt: f32, v: f32, anda: impl Fn(f32) -> (f32, f32)) {
        for (sobe, forca) in [(0.0, 0.42), (3.0, 0.33)] {
            let fora = self.d.mm(0.10);
            let f = |x: f32| hz(alt + sobe + fora + anda(x / dur).0 - 1.6 * (-x / 0.022).exp());
            let g = |x: f32| forca * v * anda(x / dur).1 * degrau(0.0, 0.022, x) * degrau(dur, dur - 0.05, x);
            // A bolinha de cortiça que ninguém pôs, mas a chapa treme como se houvesse.
            self.canta(t, dur, |x| (f(x), g(x) * (1.0 + 0.12 * (TAU * 27.0 * x).sin())));
            self.sopra(t, dur, |x| (f(x) * 2.0, 5.0, 0.16 * g(x)));
        }
        self.sopra(t, 0.07, |x| (2900.0, 0.8, 0.30 * v * (-x / 0.016).exp()));
    }

    /// Risada: `n` sopros com voz, um a cada `p` segundos. `f0` recebe (qual, 0..1 dentro dele).
    #[allow(clippy::too_many_arguments)]
    pub fn risos(&mut self, t: f32, n: usize, p: f32, escala: f32, vogal: [f32; 3], nasal: f32, f0: impl Fn(f32, f32) -> f32) {
        let total = n as f32;
        self.boca(t, p * total, escala, |x| {
            // Quem ri vai se afobando.
            let u = x / p * (0.88 + 0.12 * x / (p * total));
            let (i, y) = (u.floor().min(total - 1.0), u.fract());
            // "H" no começo de cada sílaba, voz logo depois, e o fôlego vai acabando.
            let cai = 1.0 - 0.45 * i / total;
            Boca {
                f0: f0(i, y),
                voz: 0.65 * cai * degrau(0.10, 0.28, y) * degrau(0.86, 0.50, y),
                sopro: cai * (0.8 * degrau(0.0, 0.08, y) * degrau(0.42, 0.18, y) + 0.12 * degrau(0.9, 0.5, y)),
                f: entre_vogais(vogal, VA_FRACO, 0.35 * y),
                nariz: nasal,
                ..Default::default()
            }
        });
    }

    /// Empurra tudo que já está na tela contra um teto macio: engrossa e gruda as camadas. `ganho` de 1 a 5.
    pub fn amassa(&mut self, ganho: f32) {
        let pico = self.s.iter().fold(1e-9f32, |m, v| m.max(v.abs()));
        self.s.iter_mut().for_each(|v| *v = (*v / pico * ganho).tanh() * pico / ganho.tanh());
    }
    /// Põe tudo que já está na tela num lugar grande. A mesa já dá a todos a mesma sala curta: isto é para o que
    /// pede mais que ela.
    pub fn ecoa(&mut self, t60: f32, v: f32) {
        let mut sala = Sala::nova(t60, 4200.0, TAXA);
        self.s.resize(self.s.len() + (t60 * TAXA) as usize, 0.0);
        self.s.iter_mut().for_each(|x| *x += sala.passo(*x)[0] * v);
    }
    /// Faz da tela um laço de `seg` segundos: o que passa do fim volta para o começo, e a emenda some. O efeito também
    /// precisa estar em `efeitos::laco`.
    pub fn fecha(&mut self, seg: f32) {
        let n = (seg * TAXA) as usize;
        self.s.resize(self.s.len().max(n), 0.0);
        for (k, x) in self.s.split_off(n).into_iter().enumerate() {
            self.s[k % n] += x;
        }
    }
}
