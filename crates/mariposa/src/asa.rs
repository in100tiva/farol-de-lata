//! As quatro asas: pele fina, prensada entre as nervuras que saem da raiz, com o desenho impresso em cima, franja na
//! margem e o pó que solta dela.
//!
//! Enquanto o desenho não está pronto, a UV de cada ponto guarda o lugar dele na asa: `x` vai da raiz (0) à margem (1) e
//! `y`, do bordo da frente (0) ao de trás (1).
use crate::pluma::{Fio, Raiz, fileira, pena, penteada};
use forja::estampa::roda;
use forja::prelude::*;

/// Os tons são frios de propósito: a luz do farol é quente e devolve o pardo. Do mais escuro ao mais claro.
const RISCO: Vec3 = cor::hex(0x2B2827);
const SOMBRA: Vec3 = cor::hex(0x4C4846);
const CINZA: Vec3 = cor::hex(0x6F6B69);
const CASCA: Vec3 = cor::hex(0x928D87);
const CLARO: Vec3 = cor::hex(0xC4BFB5);
const PALIDO: Vec3 = cor::hex(0xEFE8D8);

/// Contorno em (x, z) de uma asa aberta para +X: os dois bordos saem da raiz e a margem liga as pontas deles.
struct Planta {
    frente: Vec<Vec3>,
    margem: Vec<Vec3>,
    tras: Vec<Vec3>,
    /// Quantas nervuras chegam à margem, e para onde a escama aponta.
    nervos: f32,
    rumo: Vec2,
    /// Se é a de cima, que tem o bordo da frente à vista, e se falta o pedaço da margem que se queimou numa lâmpada.
    de_cima: bool,
    queimada: bool,
}
fn linha(p: &[(f32, f32)]) -> Vec<Vec3> {
    curva(&p.iter().map(|&(x, z)| vec3(x, 0.0, z)).collect::<Vec<_>>(), 48)
}
fn na(l: &[Vec3], t: f32) -> Vec3 {
    let k = t.clamp(0.0, 1.0) * (l.len() - 1) as f32;
    let i = (k as usize).min(l.len() - 2);
    l[i].lerp(l[i + 1], k - i as f32)
}
impl Planta {
    fn em(&self, u: f32, v: f32) -> Vec3 {
        let reta = na(&self.frente, 1.0).lerp(na(&self.tras, 1.0), v);
        na(&self.frente, u).lerp(na(&self.tras, u), v) + (na(&self.margem, v) - reta) * u * u
    }
    /// Quantos u há da raiz à margem, e do bordo da frente ao de trás.
    fn raio(&self, v: f32) -> f32 {
        mistura(comprimento(&self.frente), comprimento(&self.tras), v)
    }
    fn corda(&self, u: f32) -> f32 {
        self.em(u, 0.0).distance(self.em(u, 1.0))
    }
    /// 0 em cima da nervura, 1 no meio do vão.
    fn vao(&self, v: f32) -> f32 {
        ((v * self.nervos).rem_euclid(1.0) * PI).sin()
    }
    /// A quantos u `q` está da beira do que o fogo levou, negativo dentro: três mordidas que se emendam.
    fn fogo(&self, q: Vec2) -> f32 {
        if !self.queimada {
            return f32::MAX;
        }
        let c = chao(self.em(1.0, 0.27));
        [(0.02, 0.02, 0.20), (-0.13, 0.13, 0.12), (-0.10, -0.13, 0.14)].iter().map(|&(x, z, r)| roda(q, c + vec2(x, z), r)).fold(f32::MAX, f32::min)
    }
    /// Pinta tudo que fica além de uma linha que cruza as nervuras; `linha` recebe `v` e devolve `u`.
    fn alem(&self, m: Malha, linha: impl Fn(f32) -> f32, c: Vec3) -> Malha {
        m.carimbar(0.10, |v| (linha(v.uv.y) - v.uv.x) * self.raio(v.uv.y), tinta(c))
    }
    /// Rachas de casca: compridas, seguem as nervuras e são mais largas no meio. [v, de que u, até que u, meia largura].
    fn rachar(&self, m: Malha, rachas: &[[f32; 4]]) -> Malha {
        let ate_a = |q: Vec2, [v, de, ate, larg]: [f32; 4]| {
            let lado = (q.y - v - 0.012 * (q.x * 19.0 + v * 40.0).sin()) * self.corda(q.x);
            let ponta = (de - q.x).max(q.x - ate).max(0.0) * self.raio(v);
            vec2(lado, ponta).length() - larg * (PI * ((q.x - de) / (ate - de)).clamp(0.0, 1.0)).sin()
        };
        m.carimbar(0.09, |v| rachas.iter().map(|r| ate_a(v.uv, *r)).fold(f32::MAX, f32::min), tinta(RISCO))
    }
}
/// Serra de ponta de escama: 0 a 1 e de volta, `n` vezes.
fn serra(v: f32, n: f32) -> f32 {
    1.0 - ((v * n).rem_euclid(1.0) * 2.0 - 1.0).abs()
}

/// Uma asa antes da tinta: a face de cima, e o resto já pronto.
pub struct Crua {
    pub cima: Malha,
    pub resto: Malha,
}

fn planta_alta(queimada: bool) -> Planta {
    Planta {
        frente: linha(&[(0.16, 0.92), (0.80, 1.06), (1.60, 1.02), (2.45, 0.68), (3.00, 0.24), (3.25, -0.12)]),
        margem: linha(&[(3.25, -0.12), (3.15, -0.40), (3.02, -0.70), (2.80, -0.96), (2.46, -1.02), (2.16, -0.82)]),
        tras: linha(&[(0.16, -0.02), (0.80, -0.30), (1.50, -0.54), (2.16, -0.82)]),
        nervos: 7.0,
        rumo: vec2(0.96, -0.28),
        de_cima: true,
        queimada,
    }
}
fn planta_baixa() -> Planta {
    Planta {
        frente: linha(&[(0.14, 0.20), (1.20, 0.00), (2.00, -0.45), (2.46, -0.86)]),
        margem: linha(&[(2.46, -0.86), (2.44, -1.25), (2.08, -1.60), (1.50, -1.75), (0.95, -1.71), (0.48, -1.48)]),
        tras: linha(&[(0.14, -0.22), (0.24, -0.80), (0.48, -1.48)]),
        nervos: 6.0,
        rumo: vec2(0.62, -0.78),
        de_cima: false,
        queimada: false,
    }
}
/// Altura da pele em cima da raiz: abaulada, prensada entre as nervuras, e a ponta cai.
fn alto_alta(p: &Planta, u: f32, v: f32) -> f32 {
    0.10 + 0.06 * u - 0.30 * u * u + 0.10 * (PI * v).sin() * u.sqrt() * (1.0 - 0.4 * u) - 0.016 * u * (1.0 - 2.0 * p.vao(v))
}
fn alto_baixa(p: &Planta, u: f32, v: f32) -> f32 {
    0.04 * u - 0.16 * u * u + 0.07 * (PI * v).sin() * u.sqrt() - 0.016 * u * (1.0 - 2.0 * p.vao(v))
}

fn crua(p: &Planta, alto: impl Fn(f32, f32) -> f32, nu: usize, nv: usize, semente: u64) -> Crua {
    // A margem estufa em cada vão e recolhe em cada nervura.
    let em = |u: f32, v: f32| {
        let q = p.em(u, v);
        q + (q - p.em(u - 0.05, v)).normalize_or_zero() * (0.05 * p.vao(v) - 0.03) * u.powi(6) + Vec3::Y * alto(u, v)
    };
    let mut k = 0;
    let cima = superficie(nu, nv, em).pintar(Mat::Pluma, CINZA).cada(|v| {
        v.uv = vec2((k % (nu + 1)) as f32 / nu as f32, (k / (nu + 1)) as f32 / nv as f32);
        k += 1;
    });
    // Por baixo quase não há desenho, e a pele é tão fina que a luz passa.
    let fino = |u: f32, v: f32| em(u, v) - Vec3::Y * 0.022 * (1.0 - u.powi(4)) * (PI * v.clamp(0.02, 0.98)).sin().sqrt();
    let baixo = superficie(nu / 2, nv / 2, fino).virar().pintar(Mat::Pluma, CASCA);
    let fura = |m: Malha| if p.queimada { m.carimbar(0.10, |v| p.fogo(chao(v.p)), |_| {}).manter(|q| p.fogo(chao(q)) > 0.0) } else { m };
    let (cima, baixo) = (fura(cima), fura(baixo));
    let mut d = Dado::novo(semente);
    let mut resto = penteada(baixo, p.rumo);
    if p.de_cima {
        // Nervura grossa e clara no bordo da frente, com penugem: fechada a asa, é ela que faz a borda do casco.
        let linha: Vec<Vec3> = (0..=12).map(|k| em(k as f32 / 12.0, 0.0) - Vec3::Y * 0.012).collect();
        resto.somar(tubo(&linha, |t| mistura(0.030, 0.012, t), 5, Ponta::Redonda).pintar(Mat::Pluma, CLARO));
        for (ate, comp) in [(0.62, 0.07), (0.30, 0.10)] {
            let f = Fio { n: (ate * 26.0) as usize, comp, larg: ate * p.raio(0.0), ergue: 0.01 };
            resto.somar(fileira(f, &mut d, |s| Raiz { p: em(s * ate, 0.0) + Vec3::Y * 0.02, dir: vec3(0.7, -0.5, 0.8), fora: vec3(0.0, 0.8, 0.6) }, |_| CLARO));
        }
    }
    let fora = |v: f32| (em(1.0, v) - em(0.94, v)).normalize();
    // Franja: no vão entre as nervuras ela é clara; em cima delas, escura. Onde queimou não há.
    let n = (comprimento(&p.margem) / 0.038) as usize;
    for v in (0..=n).map(|k| k as f32 / n as f32) {
        let c = if p.vao(v) > 0.60 { CLARO } else { SOMBRA };
        let raiz = em(1.0, v) - fora(v) * 0.05 + Vec3::Y * d.entre(0.0, 0.01);
        if p.fogo(chao(raiz)) > 0.05 {
            resto.somar(pena(raiz, fora(v) + d.vec3(0.16), Vec3::Y, d.entre(0.12, 0.20), d.entre(0.050, 0.068)).cor(cor::variar(c, &mut d, 0.12)));
        }
    }
    // Pó: escamas que se soltaram dos vãos claros. Quanto mais longe, menores e mais para trás.
    for _ in 0..32 {
        let v = ((d.indice(p.nervos as usize) as f32 + 0.5 + d.mm(0.3)) / p.nervos).clamp(0.0, 1.0);
        let longe = d.f().powf(1.6);
        let onde = em(1.0, v) + fora(v) * (0.14 + 0.24 * longe) - Vec3::Z * 0.10 * longe + d.vec3(0.05);
        let t = mistura(0.13, 0.05, longe) * d.entre(0.8, 1.2);
        if p.fogo(chao(em(1.0, v))) > 0.05 {
            resto.somar(pena(onde, fora(v) + d.vec3(0.8), (Vec3::Y + d.vec3(0.7)).normalize(), t, t * 0.42).cor(cor::variar(CLARO, &mut d, 0.15)));
        }
    }
    // Penugem que cobre a junta com o corpo. Escura, para o corpo claro saltar.
    for u in [0.13, 0.07, 0.01] {
        let f = Fio { n: 15, comp: 0.24, larg: p.corda(u), ergue: 0.025 };
        resto.somar(fileira(f, &mut d, |v| Raiz { p: em(u, v) + Vec3::Y * 0.012, dir: em(u + 0.1, v) - em(u, v), fora: Vec3::Y }, |_| SOMBRA));
    }
    Crua { cima, resto }
}
pub fn alta(semente: u64, queimada: bool) -> Crua {
    let p = planta_alta(queimada);
    crua(&p, |u, v| alto_alta(&p, u, v), 22, 28, semente)
}
pub fn baixa(semente: u64) -> Crua {
    let p = planta_baixa();
    crua(&p, |u, v| alto_baixa(&p, u, v), 18, 24, semente)
}

fn tinta(c: Vec3) -> impl Fn(&mut Vert) {
    move |v| v.cor = c
}
/// Lugar na asa vista de cima. A direita é espelho da esquerda.
fn chao(p: Vec3) -> Vec2 {
    vec2(p.x.abs(), p.z)
}

/// Asa de cima: casca de árvore. As faixas são largas, porque do lugar do jogador 0,1 u são dois pontos na tela.
pub fn pintar_alta(m: Malha, queimada: bool) -> Malha {
    let p = planta_alta(queimada);
    // Três linhas que serpenteiam de nervura em nervura. Cada faixa começa numa delas e cobre tudo dali até a margem.
    let raiz = |v: f32| 0.215 + 0.030 * p.vao(v + 0.07) + 0.018 * serra(v, 21.0) + 0.020 * (v * 5.0).sin();
    let meio = |v: f32| 0.600 + 0.050 * p.vao(v) + 0.016 * serra(v, 28.0) + 0.030 * (v * 4.0 + 1.0).sin();
    let fim = |v: f32| 0.865 - 0.050 * p.vao(v) + 0.012 * serra(v, 28.0);
    let m = p.alem(m.cor(SOMBRA), raiz, CLARO);
    let m = p.alem(m, |v| raiz(v) + 0.022 + 0.006 * (v * 9.0).sin(), RISCO);
    let m = p.alem(m, |v| raiz(v) + 0.065 + 0.012 * (v * 7.0).cos(), CASCA);
    let m = p.alem(m, meio, RISCO);
    let m = p.alem(m, |v| meio(v) + 0.045 + 0.010 * (v * 11.0).sin(), CLARO);
    let m = p.alem(m, |v| meio(v) + 0.072 + 0.008 * (v * 8.0).cos(), SOMBRA);
    let m = p.alem(m, fim, CLARO);
    let m = p.alem(m, |v| fim(v) + 0.026, CINZA);
    // Lua minguante no meio da faixa clara, com a borda escura. Inteira, ela viraria mais um olho.
    let q = chao(p.em(0.46, 0.30));
    let lua = |v: &Vert, r: f32| {
        let c = (chao(v.p) - q) * vec2(1.0, 0.86);
        roda(c, Vec2::ZERO, 0.145 + r).max(-roda(c, vec2(-0.105, 0.03), 0.150 - r))
    };
    let m = m.carimbar(0.07, |v| lua(v, 0.035), tinta(RISCO)).carimbar(0.07, |v| lua(v, 0.0), tinta(PALIDO * 0.9));
    let m = p.rachar(m, &[[0.13, 0.30, 0.52, 0.030], [0.47, 0.32, 0.62, 0.042], [0.62, 0.36, 0.56, 0.028], [0.78, 0.30, 0.60, 0.036], [0.21, 0.72, 0.95, 0.034], [0.36, 0.70, 0.86, 0.028], [0.50, 0.74, 0.97, 0.036], [0.65, 0.70, 0.88, 0.028], [0.90, 0.40, 0.56, 0.026]]);
    // Debrum claro no bordo da frente, mais largo perto da raiz.
    let m = m.carimbar(0.12, |v| v.uv.y * p.corda(v.uv.x) - mistura(0.075, 0.030, v.uv.x) - 0.012 * serra(v.uv.x, 30.0), tinta(CLARO));
    // Carvão em volta do que queimou. Sem marrom: na luz do farol ele vira laranja, e ela não tem cor.
    let m = if queimada { m.carimbar(0.08, |v| p.fogo(chao(v.p)) - 0.07 - 0.03 * serra(v.uv.y, 34.0), tinta(RISCO * 0.6)) } else { m };
    acabar(m, &p)
}

/// Asa de baixo: um olho pálido, do tamanho de uma luz de barco vista de longe.
pub fn pintar_baixa(m: Malha) -> Malha {
    let p = planta_baixa();
    let dentro = |v: f32| 0.300 + 0.030 * p.vao(v) + 0.018 * serra(v, 18.0);
    // No bordo da frente a faixa escura sobe até o olho.
    let faixa = |v: f32| 0.820 - 0.035 * p.vao(v) + 0.014 * serra(v, 24.0) - 0.30 * degrau(0.32, 0.12, v);
    let m = p.alem(m.cor(CINZA), dentro, SOMBRA);
    let m = p.alem(m, |v| dentro(v) + 0.045 + 0.010 * (v * 9.0).sin(), CASCA);
    let m = p.rachar(m, &[[0.70, 0.44, 0.74, 0.032], [0.80, 0.41, 0.66, 0.026], [0.90, 0.46, 0.76, 0.030]]);
    let m = p.alem(m, faixa, RISCO * 1.4);
    let olho = |v: &Vert, r: f32| {
        let q = (chao(v.p) - OLHO) * vec2(0.92, 1.0);
        q.length() - r - 0.012 * serra(q.y.atan2(q.x) / TAU, 30.0)
    };
    let m = m.carimbar(0.07, |v| olho(v, 0.47), tinta(RISCO)).carimbar(0.07, |v| olho(v, 0.385), tinta(PALIDO)).carimbar(0.07, |v| olho(v, 0.225), tinta(CLARO)).carimbar(0.05, |v| olho(v, 0.12), tinta(RISCO));
    acabar(m, &p)
}
/// Meio do olho, em (x, z).
pub const OLHO: Vec2 = vec2(1.45, -1.04);

/// Sombras largas por cima da tinta, a escama no rumo certo e só os triângulos que fazem falta.
fn acabar(m: Malha, p: &Planta) -> Malha {
    let m = m.tingir(|v| {
        let mancha = 0.94 + 0.34 * fbm3(vec3(v.uv.x * 5.0, v.uv.y * 11.0, 0.0), 2, 7);
        Vec3::splat(mancha * mistura(0.78, 1.0, p.vao(v.uv.y)) * mistura(0.75, 1.0, degrau(0.0, 0.22, v.uv.x)))
    });
    penteada(m, p.rumo).enxugar(0.002).simplificar_parelho(0.004)
}
