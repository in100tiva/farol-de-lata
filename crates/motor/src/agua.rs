//! A água: a fita que corre num riacho, o lençol parado de mar e lago e as ondas dele. A placa faz a mesma
//! conta das ondas (`ondas` em `efeitos.wgsl`).
use glam::{Vec2, Vec3, Vec4};
use std::f32::consts::TAU;

/// Comprimento de cada onda em u e para onde ela vai, em graus a partir de +x. O rumo é fixo: se virasse com o
/// vento, a onda longe da origem correria de lado.
const ONDAS: [(f32, f32); 5] = [(37.0, 20.0), (23.0, 47.0), (13.0, -12.0), (7.1, 71.0), (4.3, 8.0)];
/// Queda livre em u/s², com 1 u = 1,7 m: dá o passo certo a cada comprimento.
const QUEDA: f32 = 5.8;
/// Média e altura, do vale à crista, da curva exp(sen - 1), que tem vale largo e crista fina.
const MEDIA: f32 = 0.4658;
const ALTURA: f32 = 0.8647;

/// As ondas de um instante: 2π / comprimento em x e em z, fase e altura.
pub(crate) fn ondas(altura: f32, t: f32) -> [Vec4; 5] {
    // A onda comprida só cresce em mar alto; em mar calmo sobra a curta.
    let peso = ONDAS.map(|(l, _)| l * (-(l / (14.0 * altura).max(6.0)).powi(2)).exp());
    let soma: f32 = peso.iter().sum();
    std::array::from_fn(|i| {
        let (l, rumo) = ONDAS[i];
        let k = TAU / l;
        (Vec2::from_angle(rumo.to_radians()) * k).extend(-((QUEDA * k).sqrt() * t % TAU)).extend(altura * peso[i] / (soma * ALTURA))
    })
}

/// Quanto a superfície está acima de `Terreno::agua_y` neste ponto, e para onde ela aponta. `altura` é a de
/// `Clima::onda` e `t` o de `Cena::t`. Para barco e boia; na praia a onda morre com o fundo raso.
pub fn onda(altura: f32, t: f32, p: Vec2) -> (f32, Vec3) {
    let (mut h, mut n) = (0.0, Vec3::Y);
    for o in ondas(altura, t) {
        let k = o.truncate().truncate();
        let f = k.dot(p) + o.z;
        let e = (f.sin() - 1.0).exp() * o.w;
        h += e - MEDIA * o.w;
        let d = k * e * f.cos();
        n -= Vec3::new(d.x, 0.0, d.y);
    }
    (h, n.normalize())
}

/// Lençol redondo que acompanha o olho: malha fina perto dele e larga no horizonte. O 1 no fim de cada vértice
/// diz ao shader que ele acompanha.
pub(crate) fn lencol(y: f32) -> (Vec<[f32; 7]>, Vec<u32>) {
    const GOMOS: u32 = 144;
    const ANEIS: u32 = 136;
    let ponto = |a: u32, g: u32| {
        let p = Vec2::from_angle(g as f32 / GOMOS as f32 * TAU) * 4.0 * (1.046f32.powi(a as i32) - 1.0);
        [p.x, y, p.y, 0.0, 0.0, 0.0, 1.0]
    };
    let v = (0..=ANEIS).flat_map(|a| (0..GOMOS).map(move |g| ponto(a, g))).collect();
    // De fora para dentro: a onda da frente cobre a de trás.
    let i = (0..ANEIS)
        .rev()
        .flat_map(|a| {
            (0..GOMOS).flat_map(move |g| {
                let (b, c) = (a * GOMOS + g, a * GOMOS + (g + 1) % GOMOS);
                [b, c, b + GOMOS, c, c + GOMOS, b + GOMOS]
            })
        })
        .collect();
    (v, i)
}

/// Fita que segue o eixo de um riacho. Sete colunas de vértices bastam: o chão esconde o que passar da margem.
pub(crate) fn fita(eixo: &[Vec2], largura: f32, y: f32) -> (Vec<[f32; 7]>, Vec<u32>) {
    const COL: usize = 7;
    let (mut v, mut i, mut andou) = (vec![], vec![], 0.0);
    for (k, &p) in eixo.iter().enumerate() {
        let antes = eixo[k.saturating_sub(1)];
        let dir = (eixo[(k + 1).min(eixo.len() - 1)] - antes).normalize_or(Vec2::Y);
        andou += p.distance(antes);
        for c in 0..COL {
            let lado = (c as f32 / (COL - 1) as f32 - 0.5) * largura;
            let q = p + dir.perp() * lado;
            v.push([q.x, y, q.y, dir.x, dir.y, andou, lado]);
            if k + 1 < eixo.len() && c + 1 < COL {
                let a = (k * COL + c) as u32;
                let b = a + COL as u32;
                i.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
    }
    (v, i)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn onda_tem_media_zero_altura_certa_e_normal_da_inclinacao() {
        for altura in [0.15, 1.0, 3.0] {
            let (mut soma, mut lo, mut hi) = (0.0, 0f32, 0f32);
            for k in 0..200_000 {
                let h = onda(altura, 7.0, Vec2::new((k % 447) as f32, (k / 447) as f32) * 1.7).0;
                (soma, lo, hi) = (soma + h, lo.min(h), hi.max(h));
            }
            assert!((soma / 200_000.0).abs() < altura * 0.02, "média {soma}");
            assert!(hi - lo < altura * 1.001 && hi - lo > altura * 0.55, "de {lo} a {hi} com altura {altura}");
        }
        let (p, e) = (Vec2::new(31.0, -8.0), 0.01);
        let (h, n) = onda(1.5, 3.0, p);
        let dx = (onda(1.5, 3.0, p + Vec2::X * e).0 - h) / e;
        assert!((-n.x / n.y - dx).abs() < 0.01, "{} x {dx}", -n.x / n.y);
    }
}
