//! Tira os pontos que sobram na beira do que foi impresso. Ali cada cor tem o seu vértice, e em vértice repetido o
//! `simplificar` não mexe: sem isto a linha fica com todos os pontos do recorte, até onde é reta.
use crate::prelude::*;
use std::collections::{HashMap, VecDeque};

impl Malha {
    /// Tira os que não movem a linha mais que `folga` u. Vem depois de `carimbar` e antes de `simplificar`.
    pub fn enxugar(mut self, folga: f32) -> Malha {
        let mut c = Costura::nova(&self);
        for linha in c.linhas() {
            let pts: Vec<Vec3> = linha.iter().map(|a| c.p[*a]).collect();
            // Num pingo a folga é menor: ele tem de continuar redondo.
            let vasto = pts.iter().map(|p| p.distance(pts[0])).fold(0.0, f32::max);
            for (a, _) in linha.iter().zip(ficam(&pts, folga.min(vasto * 0.05))).filter(|x| !x.1) {
                let mut perto = c.na_beira(*a);
                perto.sort_by(|x, y| c.p[*a].distance(c.p[*x]).total_cmp(&c.p[*a].distance(c.p[*y])));
                perto.into_iter().any(|b| c.recolher(*a, b));
            }
        }
        self.i = c.faces.into_iter().filter(|f| f[0] != f[1]).flatten().collect();
        self.compactar()
    }
}

/// Quais pontos da linha fazem falta (Douglas-Peucker).
fn ficam(pts: &[Vec3], folga: f32) -> Vec<bool> {
    let ultimo = pts.len() - 1;
    let mut fica: Vec<bool> = (0..=ultimo).map(|k| k == 0 || k == ultimo).collect();
    let mut pilha = vec![(0, ultimo)];
    while let Some((a, b)) = pilha.pop() {
        let d = pts[b] - pts[a];
        let fora = |k: usize| {
            let p = pts[k] - pts[a];
            p.distance(d * (p.dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0))
        };
        if let Some(k) = (a + 1..b).max_by(|x, y| fora(*x).total_cmp(&fora(*y))).filter(|k| fora(*k) > folga) {
            fica[k] = true;
            pilha.extend([(a, k), (k, b)]);
        }
    }
    fica
}

/// Um lugar vizinho e, de cada face que passa pela aresta, o vértice daqui e o de lá.
type Vizinho = (usize, Vec<(u32, u32)>);

/// A malha vista pelos lugares: em cada um se encontram os vértices de todas as cores dali.
struct Costura {
    p: Vec<Vec3>,
    /// O lugar e a normal de cada vértice, e as faces em volta de cada lugar.
    lugar: Vec<usize>,
    n: Vec<Vec3>,
    em: Vec<Vec<usize>>,
    faces: Vec<[u32; 3]>,
}
impl Costura {
    fn nova(m: &Malha) -> Self {
        let (mut p, mut ja) = (vec![], HashMap::new());
        let lugar: Vec<usize> = m.v.iter().map(|v| {
            *ja.entry((v.p * 2e4).round().as_ivec3().to_array()).or_insert_with(|| {
                p.push(v.p);
                p.len() - 1
            })
        }).collect();
        // Face que já nasceu sem área, como na ponta do casco, sai aqui.
        let cheia = |f: &[u32; 3]| {
            let [a, b, c] = f.map(|v| lugar[v as usize]);
            a != b && b != c && c != a
        };
        let faces: Vec<[u32; 3]> = m.i.as_chunks::<3>().0.iter().copied().filter(cheia).collect();
        let mut em = vec![vec![]; p.len()];
        for (k, f) in faces.iter().enumerate() {
            f.iter().for_each(|v| em[lugar[*v as usize]].push(k));
        }
        Costura { p, lugar, n: m.v.iter().map(|v| v.n).collect(), em, faces }
    }
    fn vizinhos(&self, a: usize) -> Vec<Vizinho> {
        let mut todos: Vec<Vizinho> = vec![];
        for f in self.em[a].iter().map(|k| self.faces[*k]) {
            let daqui = f.into_iter().find(|v| self.lugar[*v as usize] == a).unwrap_or(f[0]);
            for la in f.into_iter().filter(|v| *v != daqui) {
                let b = self.lugar[la as usize];
                match todos.iter_mut().find(|x| x.0 == b) {
                    Some(x) => x.1.push((daqui, la)),
                    None => todos.push((b, vec![(daqui, la)])),
                }
            }
        }
        todos
    }
    /// Os vizinhos ao longo da beira, onde os dois lados da aresta não usam os mesmos vértices.
    fn na_beira(&self, a: usize) -> Vec<usize> {
        self.vizinhos(a).iter().filter(|x| x.1.len() != 2 || x.1[0] != x.1[1]).map(|x| x.0).collect()
    }
    /// As beiras inteiras, em volta fechada ou de nó a nó, que é onde três cores se encontram.
    fn linhas(&self) -> Vec<Vec<usize>> {
        let beira: Vec<Vec<usize>> = (0..self.p.len()).map(|a| self.na_beira(a)).collect();
        let (mut visto, mut todas) = (vec![false; beira.len()], vec![]);
        for a in 0..beira.len() {
            if visto[a] || beira[a].len() != 2 {
                continue;
            }
            visto[a] = true;
            let mut linha = VecDeque::from([a]);
            for lado in [0, 1] {
                let (mut antes, mut k) = (a, beira[a][lado]);
                while linha.len() == 1 || linha.front() != linha.back() {
                    if lado == 0 { linha.push_back(k) } else { linha.push_front(k) }
                    if visto[k] || beira[k].len() != 2 {
                        break;
                    }
                    visto[k] = true;
                    (antes, k) = (k, beira[k][usize::from(beira[k][0] == antes)]);
                }
            }
            todas.push(linha.into());
        }
        todas
    }

    fn normal(&self, f: [u32; 3]) -> Vec3 {
        let [a, b, c] = f.map(|v| self.p[self.lugar[v as usize]]);
        (b - a).cross(c - a)
    }
    /// Puxa o lugar `a` para cima de `b`, vizinho dele. Se isso torcesse alguma face, não faz nada e devolve `false`.
    fn recolher(&mut self, a: usize, b: usize) -> bool {
        let (meus, dele) = (self.vizinhos(a), self.vizinhos(b));
        let Some((_, pares)) = meus.iter().find(|x| x.0 == b) else { return false };
        // Vizinho dos dois só pode ser a terceira ponta das faces que somem.
        if meus.iter().filter(|x| dele.iter().any(|y| y.0 == x.0)).count() != pares.len() {
            return false;
        }
        let (somem, ficam): (Vec<usize>, Vec<usize>) = self.em[a].iter().partition(|k| self.faces[**k].iter().any(|v| self.lugar[*v as usize] == b));
        let mut novas = vec![];
        for &k in &ficam {
            let mut f = self.faces[k];
            for v in f.iter_mut().filter(|v| self.lugar[**v as usize] == a) {
                let Some((_, la)) = pares.iter().find(|p| p.0 == *v) else { return false };
                *v = *la;
            }
            let (antes, agora) = (self.normal(self.faces[k]), self.normal(f));
            if antes.dot(agora) <= 0.9 * antes.length() * agora.length() || agora.dot(f.iter().map(|v| self.n[*v as usize]).sum()) <= 0.0 {
                return false;
            }
            novas.push(f);
        }
        for k in somem {
            for v in self.faces[k] {
                self.em[self.lugar[v as usize]].retain(|x| *x != k);
            }
            self.faces[k] = [0; 3];
        }
        for (k, f) in ficam.into_iter().zip(novas) {
            self.faces[k] = f;
            self.em[b].push(k);
        }
        self.em[a].clear();
        true
    }
}
