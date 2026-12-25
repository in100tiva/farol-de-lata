//! Árvore de triângulos: serve para assar a sombra de contato em cada vértice, para grudar
//! detalhes (remendo, costura, musgo) em cima de outra peça e para achar peça solta.
use crate::malha::Malha;
use crate::ruido::h2;
use glam::Vec3;
use rayon::prelude::*;
use std::f32::consts::TAU;

struct No {
    min: Vec3,
    max: Vec3,
    /// Folha: primeiro triângulo. Galho: índice do segundo filho (o primeiro vem logo depois).
    a: u32,
    /// 0 = galho.
    n: u32,
}

pub struct Arvore {
    nos: Vec<No>,
    /// (a, b-a, c-a, triângulo original)
    tri: Vec<(Vec3, Vec3, Vec3, u32)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Toque {
    pub t: f32,
    pub tri: u32,
    pub u: f32,
    pub v: f32,
}

impl Arvore {
    pub fn nova(m: &Malha) -> Self {
        let mut tri: Vec<_> = m
            .i
            .as_chunks::<3>().0.iter()
            .enumerate()
            .map(|(k, t)| {
                let [a, b, c] = [0, 1, 2].map(|k| m.v[t[k] as usize].p);
                (a, b - a, c - a, k as u32)
            })
            .collect();
        let mut nos = Vec::with_capacity(tri.len());
        if !tri.is_empty() {
            dividir(&mut nos, &mut tri, 0);
        }
        Arvore { nos, tri }
    }

    /// Primeiro triângulo na linha `o + d*t`, com t entre 0 e `max`.
    pub fn acertar(&self, o: Vec3, d: Vec3, max: f32) -> Option<Toque> {
        self.acertar_se(o, d, max, |_| true)
    }

    /// Como `acertar`, mas só conta triângulos em que `vale(indice)` é verdadeiro.
    pub fn acertar_se(&self, o: Vec3, d: Vec3, max: f32, vale: impl Fn(u32) -> bool) -> Option<Toque> {
        let inv = d.recip();
        let mut melhor: Option<Toque> = None;
        let mut lim = max;
        let mut pilha = [0u32; 64];
        let mut topo = usize::from(!self.nos.is_empty());
        while topo > 0 {
            topo -= 1;
            let k = pilha[topo] as usize;
            let no = &self.nos[k];
            let (t0, t1) = ((no.min - o) * inv, (no.max - o) * inv);
            let (e, s) = (t0.min(t1).max_element().max(0.0), t0.max(t1).min_element().min(lim));
            if e > s {
                continue;
            }
            if no.n == 0 {
                pilha[topo] = no.a;
                pilha[topo + 1] = k as u32 + 1;
                topo += 2;
                continue;
            }
            for &(a, e1, e2, id) in &self.tri[no.a as usize..(no.a + no.n) as usize] {
                let p = d.cross(e2);
                let det = e1.dot(p);
                if det.abs() < 1e-12 {
                    continue;
                }
                let s = o - a;
                let u = s.dot(p) / det;
                let q = s.cross(e1);
                let v = d.dot(q) / det;
                let t = e2.dot(q) / det;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1e-5 && t < lim && vale(id) {
                    lim = t;
                    melhor = Some(Toque { t, tri: id, u, v });
                }
            }
        }
        melhor
    }

    /// Quanto do céu um ponto enxerga, 0..1. Paredes a mais de `raio` não contam; `chao` considera
    /// um piso em y = 0; `semente` gira os raios para não marcar listra.
    pub fn abertura(&self, p: Vec3, n: Vec3, raio: f32, chao: bool, semente: u32) -> f32 {
        const RAIOS: u32 = 48;
        let (t, b) = n.any_orthonormal_pair();
        let o = p + n * 0.012;
        let gira = h2(semente as i32, 7, 1) * TAU;
        let mut som = 0.0;
        for r in 0..RAIOS {
            // Espiral de Fibonacci com peso de cosseno.
            let u = (r as f32 + 0.5) / RAIOS as f32;
            let a = gira + r as f32 * 2.399_963;
            let s = u.sqrt();
            let d = t * (s * a.cos()) + b * (s * a.sin()) + n * (1.0 - u).sqrt();
            let mut dist = raio;
            if chao && d.y < -1e-4 && o.y > 0.0 {
                dist = dist.min(-o.y / d.y);
            }
            if let Some(q) = self.acertar(o, d, dist) {
                dist = q.t;
            }
            som += (1.0 - dist / raio).max(0.0);
        }
        (1.0 - som / RAIOS as f32 * 1.25).clamp(0.0, 1.0)
    }

    /// Ponto mais próximo na malha até `max` de distância: (distância, triângulo, ponto).
    pub fn mais_perto(&self, p: Vec3, max: f32, vale: impl Fn(u32) -> bool) -> Option<(f32, u32, Vec3)> {
        let mut lim = max * max;
        let mut r = None;
        let mut pilha = vec![0u32];
        if self.nos.is_empty() {
            return None;
        }
        while let Some(k) = pilha.pop() {
            let no = &self.nos[k as usize];
            if p.clamp(no.min, no.max).distance_squared(p) > lim {
                continue;
            }
            if no.n == 0 {
                pilha.extend([no.a, k + 1]);
                continue;
            }
            for &(a, e1, e2, id) in &self.tri[no.a as usize..(no.a + no.n) as usize] {
                if !vale(id) {
                    continue;
                }
                let q = perto_no_triangulo(p, a, e1, e2);
                let d = q.distance_squared(p);
                if d < lim {
                    lim = d;
                    r = Some((d.sqrt(), id, q));
                }
            }
        }
        r
    }
}

fn dividir(nos: &mut Vec<No>, tri: &mut [(Vec3, Vec3, Vec3, u32)], base: u32) {
    let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
    let (mut cmin, mut cmax) = (Vec3::MAX, Vec3::MIN);
    for &(a, e1, e2, _) in tri.iter() {
        min = min.min(a).min(a + e1).min(a + e2);
        max = max.max(a).max(a + e1).max(a + e2);
        let c = a + (e1 + e2) / 3.0;
        cmin = cmin.min(c);
        cmax = cmax.max(c);
    }
    let eu = nos.len();
    nos.push(No { min, max, a: base, n: tri.len() as u32 });
    let tam = cmax - cmin;
    if tri.len() <= 4 || tam.max_element() < 1e-7 {
        return;
    }
    let eixo = tam.max_position();
    let meio = tri.len() / 2;
    let c = |t: &(Vec3, Vec3, Vec3, u32)| (t.0 + (t.1 + t.2) / 3.0)[eixo];
    tri.select_nth_unstable_by(meio, |x, y| c(x).total_cmp(&c(y)));
    let (e, d) = tri.split_at_mut(meio);
    dividir(nos, e, base);
    let seg = nos.len() as u32;
    dividir(nos, d, base + meio as u32);
    nos[eu].a = seg;
    nos[eu].n = 0;
}

/// Ericson, Real-Time Collision Detection, 5.1.5.
fn perto_no_triangulo(p: Vec3, a: Vec3, ab: Vec3, ac: Vec3) -> Vec3 {
    let ap = p - a;
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = ap - ab;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return a + ab;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = ap - ac;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return a + ac;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return a + ab + (ac - ab) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let k = 1.0 / (va + vb + vc);
    a + ab * (vb * k) + ac * (vc * k)
}

impl Malha {
    /// Assa a luz ambiente em cada vértice. `raio` é até onde uma parede faz sombra (em u);
    /// `forca` 0..1; `chao` considera um piso em y = 0. Rode `refinar` antes em peças grandes.
    pub fn assar_ao(mut self, raio: f32, forca: f32, chao: bool) -> Malha {
        let arv = Arvore::nova(&self);
        let ao: Vec<f32> = self.v.par_iter().enumerate().map(|(k, v)| 1.0 - forca * (1.0 - arv.abertura(v.p, v.n, raio, chao, k as u32))).collect();
        // O que tem luz própria (janela, brasa) não escurece no canto.
        for (v, a) in self.v.iter_mut().zip(ao).filter(|(v, _)| v.brilho <= 0.0) {
            v.ao *= a;
        }
        self
    }

    /// Empurra cada vértice na direção `dir` até encostar em `alvo`, ficando `folga` u acima.
    /// Vértices que não acham o alvo a até `max` ficam onde estão.
    pub fn grudar_em(mut self, alvo: &Arvore, dir: Vec3, max: f32, folga: f32) -> Malha {
        let d = dir.normalize();
        let base = self.faixa(d).1;
        for v in &mut self.v {
            if let Some(t) = alvo.acertar(v.p - d * max * 0.5, d, max) {
                // Mantém a espessura da própria peça.
                let esp = base - v.p.dot(d);
                v.p = v.p - d * max * 0.5 + d * (t.t - folga - esp);
            }
        }
        self
    }
}

#[cfg(test)]
mod testes {
    use crate::formas::*;
    use crate::oclusao::Arvore;
    use glam::vec3;

    #[test]
    fn raio_e_ponto_mais_perto() {
        let m = esfera(1.0, 12);
        let a = Arvore::nova(&m);
        let t = a.acertar(vec3(0.02, 0.01, 5.0), vec3(0.0, 0.0, -1.0), 10.0).unwrap();
        assert!((t.t - 4.0).abs() < 0.02);
        assert!(a.acertar(vec3(0.0, 3.0, 5.0), vec3(0.0, 0.0, -1.0), 10.0).is_none());
        let (d, ..) = a.mais_perto(vec3(0.0, 3.0, 0.0), 9.0, |_| true).unwrap();
        assert!((d - 2.0).abs() < 0.02);
    }

    #[test]
    fn fresta_escurece_e_topo_fica_claro() {
        // Bola quase encostada no chão: embaixo escuro, em cima claro.
        let m = esfera(0.5, 10).mover(0.0, 0.5, 0.0).assar_ao(1.0, 1.0, true);
        let ao = |y: f32| {
            let l: Vec<f32> = m.v.iter().filter(|v| (v.p.y - y).abs() < 0.08).map(|v| v.ao).collect();
            l.iter().sum::<f32>() / l.len() as f32
        };
        assert!(ao(0.02) < 0.35, "embaixo {}", ao(0.02));
        assert!(ao(0.98) > 0.95, "em cima {}", ao(0.98));
    }
}
