//! Estampa: a tinta impressa na chapa. O desenho é recortado na própria malha, então não flutua, não pisca de longe e a
//! beira sai limpa de perto.
//!
//! Desenho é uma função que diz a quantos u um ponto está da beira dele, com sinal: negativa dentro. Juntar dois é `min`,
//! tirar um do outro é `a.max(-b)`.
use crate::enxuga::enxugar;
use forja::malha::entre;
use forja::prelude::*;
use std::collections::HashMap;

pub fn roda(p: Vec2, c: Vec2, r: f32) -> f32 {
    p.distance(c) - r
}
/// Retângulo de canto redondo, com o meio em `c` e `meia` medida para cada lado.
pub fn quadro(p: Vec2, c: Vec2, meia: Vec2, r: f32) -> f32 {
    let q = (p - c).abs() - meia + r;
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - r
}
/// Risco de meia largura `r` que passa pelos pontos.
pub fn risco(p: Vec2, pts: &[Vec2], r: f32) -> f32 {
    pts.windows(2).map(|w| ate_o_lado(p, w[0], w[1])).fold(f32::MAX, f32::min) - r
}
/// Forma cheia de contorno fechado.
pub fn forma(p: Vec2, pts: &[Vec2]) -> f32 {
    let lados = || pts.iter().zip(pts.iter().cycle().skip(1));
    let dentro = lados().filter(|(a, b)| (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y)).count() % 2 == 1;
    let d = lados().map(|(a, b)| ate_o_lado(p, *a, *b)).fold(f32::MAX, f32::min);
    if dentro { -d } else { d }
}
fn ate_o_lado(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    p.distance(a + ab * ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0))
}

/// Vértice e a distância dele à beira do desenho.
type Canto = (Vert, f32);

/// Passa `tinta` no que `desenho` cobre. `fino` é a maior aresta que sobra perto da beira: até o dobro da largura do
/// risco mais fino. Com `f32::MAX` nada se divide, e serve para beira reta.
pub fn carimbar(m: Malha, fino: f32, desenho: impl Fn(&Vert) -> f32, tinta: impl Fn(&mut Vert)) -> Malha {
    // Quase na beira conta como na beira: sem isso o corte deixa agulhas.
    let encosta = |d: f32| if d.abs() < fino.min(0.05) * 0.06 { 0.0 } else { d };
    let mut saida = Soldada::default();
    for t in m.i.as_chunks::<3>().0 {
        let mut pilha = vec![t.map(|k| m.v[k as usize]).map(|v| (v, desenho(&v)))];
        while let Some(t) = pilha.pop() {
            // Divide a aresta mais comprida que a beira pode cruzar. A conta só olha a aresta, então o triângulo vizinho
            // divide no mesmo lugar e nada se abre. A folga de 1,3 pega o desenho miúdo que cabe inteiro no triângulo.
            // A curta também se divide se um risco passa no meio dela: as pontas, dos dois lados dele, não o veem.
            let comp = |k: usize| t[k].0.p.distance(t[(k + 1) % 3].0.p);
            let meio = |k: usize| {
                let v = entre(&t[k].0, &t[(k + 1) % 3].0, 0.5);
                (v, desenho(&v))
            };
            let perto = |k: usize| fino < f32::MAX && t[k].1.abs() + t[(k + 1) % 3].1.abs() < 1.3 * comp(k);
            let pula = |k: usize| comp(k) > fino * 0.2 && encosta(t[k].1) >= 0.0 && encosta(t[(k + 1) % 3].1) >= 0.0 && encosta(meio(k).1) < 0.0;
            if let Some(k) = (0..3).filter(|&k| perto(k) && (comp(k) > fino || pula(k))).max_by(|a, b| comp(*a).total_cmp(&comp(*b))) {
                let (m, c) = (meio(k), t[(k + 2) % 3]);
                pilha.extend([[t[k], m, c], [m, t[(k + 1) % 3], c]]);
                continue;
            }
            let mut t = t.map(|(v, d)| (v, encosta(d)));
            if t.iter().all(|c| c.1 == 0.0) {
                t[0].1 = desenho(&entre(&entre(&t[0].0, &t[1].0, 0.5), &t[2].0, 1.0 / 3.0));
            }
            for dentro in [true, false] {
                let mut lado: Vec<Vert> = vec![];
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    if a.1 == 0.0 || (a.1 < 0.0) == dentro {
                        lado.push(a.0);
                    }
                    if a.1 * b.1 < 0.0 {
                        lado.push(na_beira(a, b, &desenho));
                    }
                }
                if dentro {
                    lado.iter_mut().for_each(&tinta);
                }
                (2..lado.len()).for_each(|k| saida.face([lado[0], lado[k - 1], lado[k]]));
            }
        }
    }
    saida.m
}

/// Faixa de beira reta, onde a medida `onde` fica entre `de` e `ate`. Não divide triângulo nenhum além do corte.
pub fn cinta(m: Malha, onde: impl Fn(&Vert) -> f32, de: f32, ate: f32, tinta: impl Fn(&mut Vert)) -> Malha {
    let m = carimbar(m, f32::MAX, |v| de - onde(v), |_| {});
    let m = carimbar(m, f32::MAX, |v| onde(v) - ate, |_| {});
    carimbar(m, f32::MAX, |v| (de - onde(v)).max(onde(v) - ate), tinta)
}

/// Uma chapa ainda lisa: onde ela vai no barco e o que se imprime nela, no lugar em que foi feita.
pub struct Chapa<'a> {
    pub malha: Malha,
    pub lugar: Mat4,
    pub imprime: Box<dyn Fn(Malha) -> Malha + 'a>,
}
/// Chapa que não leva desenho e já está no lugar.
pub fn lisa<'a>(malha: Malha) -> Chapa<'a> {
    Chapa { malha, lugar: Mat4::IDENTITY, imprime: Box::new(|m| m) }
}

/// Junta as chapas, assa a sombra de contato nelas lisas e só então imprime. Assada depois da tinta, a sombra mancharia:
/// cada recorte põe na malha pontos que ela não pediu. No fim enxuga o que sobrou onde a chapa é lisa e de uma cor só.
/// `aresta` e `raio` são os de `Modelo::acabar`; `gasta` recebe cada chapa já impressa e no lugar.
pub fn montar(chapas: Vec<Chapa>, aresta: f32, raio: f32, gasta: impl Fn(Malha) -> Malha) -> Malha {
    let lisas: Vec<Malha> = chapas.iter().map(|c| c.malha.clone().refinar(aresta)).collect();
    let juntas = juntar(lisas.iter().zip(&chapas).map(|(m, c)| m.clone().transformar(c.lugar))).assar_ao(raio, 0.95, false);
    let mut ao = juntas.v.iter().map(|v| v.ao);
    juntar(lisas.into_iter().zip(&chapas).map(|(m, c)| {
        let impressa = (c.imprime)(m.cada(|v| v.ao = ao.next().unwrap_or(1.0)));
        enxugar(gasta(impressa.transformar(c.lugar)), 0.002).simplificar(0, 0.0035)
    }))
}

/// Onde a beira cruza a aresta. A ordem das pontas é fixa, para os dois triângulos acharem o mesmo ponto.
fn na_beira(a: Canto, b: Canto, desenho: &impl Fn(&Vert) -> f32) -> Vert {
    let (a, b) = if a.0.p.to_array() < b.0.p.to_array() { (a, b) } else { (b, a) };
    let (mut de, mut ate) = (0.0, 1.0);
    for _ in 0..9 {
        let meio = (de + ate) * 0.5;
        if (desenho(&entre(&a.0, &b.0, meio)) < 0.0) == (a.1 < 0.0) { de = meio } else { ate = meio }
    }
    entre(&a.0, &b.0, (de + ate) * 0.5)
}

/// Lugar, normal, uv, cor e material de um vértice, em números inteiros.
type Chave = ([i32; 3], [i32; 3], [i32; 2], [i32; 3], u8);

/// Malha montada triângulo a triângulo, com os vértices iguais num só.
#[derive(Default)]
struct Soldada {
    m: Malha,
    ja: HashMap<Chave, u32>,
}
impl Soldada {
    fn face(&mut self, t: [Vert; 3]) {
        let t = t.map(|v| {
            let inteiro = |p: Vec3, k: f32| (p * k).round().as_ivec3().to_array();
            let chave = (inteiro(v.p, 2e4), inteiro(v.n, 200.0), (v.uv * 2e3).round().as_ivec2().to_array(), inteiro(v.cor, 2e3), v.mat as u8);
            *self.ja.entry(chave).or_insert_with(|| {
                self.m.v.push(v);
                self.m.v.len() as u32 - 1
            })
        });
        if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
            self.m.i.extend(t);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn area(m: &Malha, vale: impl Fn(&Vert) -> bool) -> f32 {
        m.i.as_chunks::<3>().0.iter().map(|t| t.map(|k| m.v[k as usize])).filter(|t| vale(&t[0])).map(|t| (t[1].p - t[0].p).cross(t[2].p - t[0].p).length() * 0.5).sum()
    }

    #[test]
    fn nem_a_estampa_nem_o_enxugar_abrem_fresta_ou_mudam_a_chapa() {
        let chapa = superficie(3, 2, |u, v| vec3(u * 1.2, v, 0.15 * (u * 5.0).sin()));
        let antes = area(&chapa, |_| true);
        let estrela = contorno(10, |a| if (a / TAU * 10.0).round() as i32 % 2 == 0 { 0.4 } else { 0.2 });
        let impressa = carimbar(chapa, 0.05, |v| forma(v.p.truncate() - vec2(0.6, 0.5), &estrela).max(-roda(v.p.truncate(), vec2(0.6, 0.5), 0.03)), |v| v.cor = Vec3::ZERO);
        let enxuta = enxugar(impressa.clone(), 0.002);
        assert!(enxuta.i.len() < impressa.i.len() * 9 / 10, "{} de {}", enxuta.i.len(), impressa.i.len());
        for m in [&impressa, &enxuta] {
            assert!((area(m, |_| true) - antes).abs() < antes * 0.01);
            // Área da estrela: dez triângulos do meio à ponta e ao vão, menos o furo. A chapa é ondulada, daí a folga.
            let cheia = 10.0 * 0.5 * 0.4 * 0.2 * (PI / 5.0).sin() - PI * 0.03 * 0.03;
            let tinta = area(m, |v| v.cor == Vec3::ZERO);
            assert!(tinta > cheia * 0.97 && tinta < cheia * 1.35, "{tinta} x {cheia}");
            // Cada aresta é de dois triângulos, menos a volta da chapa.
            let lugar = |k: u32| (m.v[k as usize].p * 1e4).round().as_ivec3().to_array();
            let mut lados: HashMap<_, u32> = HashMap::new();
            for t in m.i.as_chunks::<3>().0 {
                for k in 0..3 {
                    let (a, b) = (lugar(t[k]), lugar(t[(k + 1) % 3]));
                    *lados.entry((a.min(b), a.max(b))).or_default() += 1;
                }
            }
            let na_volta = |p: [i32; 3]| p[0] == 0 || p[0] == 12_000 || p[1] == 0 || p[1] == 10_000;
            for ((a, b), n) in lados {
                assert!(n == 2 || n == 1 && na_volta(a) && na_volta(b), "fresta entre {a:?} e {b:?}: {n}");
            }
        }
    }
}
