//! O lugar: a reverberação que põe música, efeitos e vozes na mesma sala, da saleta de madeira ao vão de caverna.
use crate::base::Polo;

/// Linha de atraso circular.
struct Eco {
    b: Vec<f32>,
    i: usize,
}

impl Eco {
    fn novo(ms: f32, fs: f32) -> Self {
        Eco { b: vec![0.0; (ms * fs / 1000.0) as usize | 1], i: 0 }
    }
    #[inline]
    fn le(&self) -> f32 {
        self.b[self.i]
    }
    #[inline]
    fn por(&mut self, x: f32) {
        self.b[self.i] = x;
        self.i = if self.i + 1 == self.b.len() { 0 } else { self.i + 1 };
    }
}

pub struct Sala {
    antes: Eco,
    difusor: [Eco; 2],
    linhas: [Eco; 8],
    ganho: [f32; 8],
    abafo: [Polo; 8],
    corte: Polo,
}

impl Sala {
    /// `t60` em segundos; `brilho` em hertz é até onde as paredes devolvem o som.
    pub fn nova(t60: f32, brilho: f32, fs: f32) -> Self {
        // Lugar que ecoa mais tem paredes mais longe: eco comprido entre paredes juntas soa a cano de lata.
        let longe = (t60 / 0.85).clamp(1.0, 2.6);
        // Tempos sem divisor comum: sem isso a sala apita.
        let ms = [11.31, 13.73, 16.91, 19.07, 22.37, 25.93, 29.27, 33.13f32].map(|m| m * longe);
        Sala {
            antes: Eco::novo(9.0 * longe, fs),
            difusor: [Eco::novo(4.7, fs), Eco::novo(1.63, fs)],
            linhas: ms.map(|m| Eco::novo(m, fs)),
            ganho: ms.map(|m| 10f32.powf(-3.0 * m / 1000.0 / t60)),
            abafo: [Polo::novo(brilho, fs); 8],
            corte: Polo::novo(160.0, fs),
        }
    }

    pub fn passo(&mut self, x: f32) -> [f32; 2] {
        // O empurrãozinho evita números minúsculos demais, que o processador faz devagar.
        let mut x = self.corte.alta(x) + 1e-15;
        let e = self.antes.le();
        self.antes.por(x);
        x = e;
        for d in &mut self.difusor {
            let v = d.le();
            let y = v - 0.6 * x;
            d.por(x + 0.6 * y);
            x = y;
        }
        let mut y = [0.0; 8];
        for i in 0..8 {
            y[i] = self.abafo[i].baixa(self.linhas[i].le()) * self.ganho[i];
        }
        let soma = y.iter().sum::<f32>() * 0.25;
        for i in 0..8 {
            self.linhas[i].por(y[i] - soma + if i % 2 == 0 { x } else { -x });
        }
        [(y[0] - y[1] + y[2] - y[3] + y[4] - y[5] + y[6] - y[7]) * 0.4, (y[0] + y[1] - y[2] - y[3] + y[4] + y[5] - y[6] - y[7]) * 0.4]
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sala_morre_no_tempo_e_abre_os_dois_lados() {
        let fs = 48_000.0;
        let mut s = Sala::nova(0.8, 20_000.0, fs);
        let r: Vec<[f32; 2]> = (0..96_000).map(|k| s.passo(if k == 0 { 1.0 } else { 0.0 })).collect();
        let e = |a: f32, b: f32| r[(a * fs) as usize..(b * fs) as usize].iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum::<f32>();
        let queda = 10.0 * (e(0.5, 0.6) / e(0.1, 0.2)).log10();
        assert!((queda + 30.0).abs() < 5.0, "em meio T60 caiu {queda} dB");
        let (ll, rr, lr) = r.iter().fold((0.0, 0.0, 0.0), |a, v| (a.0 + v[0] * v[0], a.1 + v[1] * v[1], a.2 + v[0] * v[1]));
        assert!((lr / f32::sqrt(ll * rr)).abs() < 0.4, "lados iguais demais");
    }
}
