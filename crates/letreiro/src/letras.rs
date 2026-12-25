//! Da fonte ao recorte: o contorno de cada letra vira linhas fechadas, já separadas em pedaços e furos.
use forja::estampa::forma;
use forja::prelude::*;
use ttf_parser::{Face, OutlineBuilder};

/// A letra do letreiro, a mesma dos títulos da interface. As outras que vêm no projeto estão em `tela/src/letras.rs`.
const FONTE: &[u8] = include_bytes!("../../tela/fontes/BarlowCondensed-Bold.ttf");
/// Quanto a letra daqui é mais larga que a da fonte: a da interface é estreita, e a lampadinha pede traço gordo.
const LARGA: f32 = 1.25;

/// Linhas já em u: `escala` leva da medida da fonte para a do mundo, e `erro` é quanto a curva cortada em retas pode fugir
/// da curva de verdade.
struct Tracado {
    linhas: Vec<Vec<Vec2>>,
    escala: Vec2,
    erro: f32,
}
impl Tracado {
    fn por(&mut self, x: f32, y: f32) {
        let l = self.linhas.last_mut().expect("todo traço começa com move_to");
        l.push(vec2(x, y) * self.escala);
    }
}
impl OutlineBuilder for Tracado {
    fn move_to(&mut self, x: f32, y: f32) {
        self.linhas.push(vec![vec2(x, y) * self.escala]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.por(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let a = *self.linhas.last().and_then(|l| l.last()).expect("todo traço começa com move_to") / self.escala;
        let (b, c) = (vec2(x1, y1), vec2(x, y));
        let n = (((a - b * 2.0 + c) * self.escala).length() / (4.0 * self.erro)).sqrt().ceil().max(1.0);
        for t in (1..=n as u32).map(|k| k as f32 / n) {
            let p = a.lerp(b, t).lerp(b.lerp(c, t), t);
            self.por(p.x, p.y);
        }
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        unreachable!("fonte TrueType só tem curva de segundo grau");
    }
    fn close(&mut self) {}
}

/// Contorno de fora, que gira para a esquerda, e os furos dele, que giram para a direita: quem anda pela linha tem
/// sempre a lata à esquerda.
pub struct Pedaco {
    pub fora: Vec<Vec2>,
    pub furos: Vec<Vec<Vec2>>,
}

impl Pedaco {
    pub fn linhas(&self) -> impl Iterator<Item = &Vec<Vec2>> {
        std::iter::once(&self.fora).chain(&self.furos)
    }
    pub fn limites(&self) -> (Vec2, Vec2) {
        self.fora.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)))
    }
    /// Distância de um ponto da lata até a beira mais perto; fora dela é negativa.
    pub fn fundura(&self, p: Vec2) -> f32 {
        self.furos.iter().map(|f| forma(p, f)).fold(-forma(p, &self.fora), f32::min)
    }
}

/// Letra em pé no plano XY, com a linha de base em y = 0. O maior pedaço vem primeiro: num "ã", o til é o segundo; num
/// "!", o ponto.
pub struct Letra {
    pub pedacos: Vec<Pedaco>,
}

impl Letra {
    /// `alt` é a altura da maiúscula em u, e `finura`, de 1 a 3, em quantas dobras se faz cada curva. Letra que a fonte não
    /// tem fica de fora do letreiro.
    pub fn nova(c: char, alt: f32, finura: usize) -> Option<Letra> {
        let f = Face::parse(FONTE, 0).expect("fonte embutida");
        let g = f.glyph_index(c)?;
        let k = alt / f.capital_height().expect("fonte com altura de maiúscula") as f32;
        let mut t = Tracado { linhas: vec![], escala: vec2(k * LARGA, k), erro: 0.0105 / finura as f32 };
        f.outline_glyph(g, &mut t);
        for l in &mut t.linhas {
            l.dedup_by(|a, b| a.distance(*b) < 1e-4);
            if l[0].distance(l[l.len() - 1]) < 1e-4 {
                l.pop();
            }
        }
        t.linhas.retain(|l| l.len() > 2);
        // Reta comprida ganha pontos no meio: é neles que a chapa se liga aos furos das lampadinhas.
        let parte = |a: Vec2, b: Vec2| {
            let n = (a.distance(b) * finura as f32 / (alt * 0.33)).ceil() as usize;
            (0..n).map(move |k| a.lerp(b, k as f32 / n as f32))
        };
        t.linhas.iter_mut().for_each(|l| *l = (0..l.len()).flat_map(|k| parte(l[k], l[(k + 1) % l.len()])).collect());
        // Três pontos numa reta perfeita confundem quem corta a chapa em triângulos: cada um sai um fio de cabelo do lugar.
        t.linhas.iter_mut().flatten().for_each(|p| *p += vec2((p.y * 7e3).sin(), (p.x * 7e3).sin()) * 1e-4);
        t.linhas.sort_by(|a, b| area(b).abs().total_cmp(&area(a).abs()));
        // Na fonte, furo gira ao contrário do contorno de fora; o contorno maior é sempre de fora.
        let sinal = t.linhas.first().map_or(1.0, |l| area(l).signum());
        let certa = |mut l: Vec<Vec2>| {
            if sinal < 0.0 {
                l.reverse();
            }
            l
        };
        let (fora, furos): (Vec<_>, Vec<_>) = t.linhas.into_iter().map(certa).partition(|l| area(l) > 0.0);
        let mut pedacos: Vec<Pedaco> = fora.into_iter().map(|fora| Pedaco { fora, furos: vec![] }).collect();
        for furo in furos {
            if let Some(p) = pedacos.iter_mut().find(|p| forma(furo[0], &p.fora) < 0.0) {
                p.furos.push(furo);
            }
        }
        Some(Letra { pedacos }).filter(|l| !l.pedacos.is_empty())
    }
    pub fn limites(&self) -> (Vec2, Vec2) {
        self.pedacos.iter().map(Pedaco::limites).fold((Vec2::MAX, Vec2::MIN), |(a, b), (c, d)| (a.min(c), b.max(d)))
    }
    /// Distância entre a origem desta letra e a da seguinte. O olho mede o branco entre as duas, não o canto delas: o "a"
    /// entra embaixo do braço do "F".
    pub fn ate(&self, b: &Letra, alt: f32) -> f32 {
        // Em cada faixa deitada, o ponto mais à direita da primeira e o mais à esquerda da segunda.
        let faixa = |y: f32| {
            let em = |l: &Letra, lado: f32| l.pedacos.iter().flat_map(|p| &p.fora).filter(|p| (p.y / alt - y).abs() < 0.07).map(|p| p.x * lado).reduce(f32::max);
            Some(-em(b, -1.0)? - em(self, 1.0)?)
        };
        let vaos: Vec<f32> = (0..26).filter_map(|k| faixa(k as f32 * 0.05 - 0.2)).collect();
        if vaos.is_empty() {
            return self.limites().1.x - b.limites().0.x + alt * 0.05;
        }
        // Anda de pouco em pouco até o branco médio chegar ao certo, sem nunca encostar uma na outra.
        let perto = vaos.iter().copied().fold(f32::MAX, f32::min);
        let branco = |d: f32| vaos.iter().map(|v| (v + d).min(alt * 0.27)).sum::<f32>() / vaos.len() as f32;
        (0..60).map(|k| alt * (0.09 + 0.005 * k as f32) - perto).find(|d| branco(*d) >= alt * 0.145).unwrap_or(alt * 0.15 - perto)
    }
}

/// Área com sinal: o sinal diz para que lado a linha gira.
fn area(l: &[Vec2]) -> f32 {
    (0..l.len()).map(|k| l[k].perp_dot(l[(k + 1) % l.len()])).sum::<f32>() * 0.5
}
