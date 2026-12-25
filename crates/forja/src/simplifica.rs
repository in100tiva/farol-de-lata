//! Reduz triângulos onde a forma é lisa, preservando silhueta, cores e emendas.
//! Colapso de arestas por erro quadrático (Garland e Heckbert).
use crate::malha::{Malha, entre};
use glam::{DVec3, Vec3};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

#[derive(Clone, Copy, Default)]
struct Quad {
    a: [f64; 10],
}
impl Quad {
    fn plano(n: DVec3, d: f64, w: f64) -> Self {
        let (x, y, z) = (n.x, n.y, n.z);
        Quad { a: [x * x, x * y, x * z, x * d, y * y, y * z, y * d, z * z, z * d, d * d].map(|v| v * w) }
    }
    fn mais(mut self, o: &Quad) -> Self {
        self.a.iter_mut().zip(o.a).for_each(|(a, b)| *a += b);
        self
    }
    fn erro(&self, p: DVec3) -> f64 {
        let q = &self.a;
        q[0] * p.x * p.x + 2.0 * q[1] * p.x * p.y + 2.0 * q[2] * p.x * p.z + 2.0 * q[3] * p.x + q[4] * p.y * p.y + 2.0 * q[5] * p.y * p.z + 2.0 * q[6] * p.y + q[7] * p.z * p.z + 2.0 * q[8] * p.z + q[9]
    }
}

#[derive(PartialEq)]
struct Custo(f64);
impl Eq for Custo {}
impl PartialOrd for Custo {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Custo {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

impl Malha {
    /// Simplifica até `alvo` triângulos ou até o erro passar de `erro_max` (em u). Emendas de
    /// textura e bordas abertas ficam travadas, então nada se abre.
    pub fn simplificar(self, alvo: usize, erro_max: f32) -> Malha {
        self.simplificar_por(alvo, erro_max, |area| area)
    }
    /// Igual, mas cada face pesa o mesmo na conta do erro. Pesando por área, a borda fina de um disco
    /// some perto do tampo e o disco vira hexágono; é o que serve para as versões vistas de longe.
    pub fn simplificar_parelho(self, erro_max: f32) -> Malha {
        self.simplificar_por(0, erro_max, |_| 1.0)
    }
    fn simplificar_por(mut self, alvo: usize, erro_max: f32, peso: impl Fn(f64) -> f64) -> Malha {
        if self.triangulos() <= alvo {
            return self;
        }
        let n = self.v.len();
        let mut quad = vec![Quad::default(); n];
        let mut faces: Vec<Vec<u32>> = vec![vec![]; n];
        for (f, t) in self.i.as_chunks::<3>().0.iter().enumerate() {
            let p = [0, 1, 2].map(|k| self.v[t[k] as usize].p.as_dvec3());
            let c = (p[1] - p[0]).cross(p[2] - p[0]);
            let area = c.length();
            if area > 1e-14 {
                let nn = c / area;
                let q = Quad::plano(nn, -nn.dot(p[0]), peso(area));
                for &k in t {
                    quad[k as usize] = quad[k as usize].mais(&q);
                }
            }
            for &k in t {
                faces[k as usize].push(f as u32);
            }
        }
        // Trava vértices repetidos na mesma posição (emendas) e bordas.
        let mut trava = vec![false; n];
        let mut pos: HashMap<[i32; 3], u32> = HashMap::new();
        for (k, v) in self.v.iter().enumerate() {
            if let Some(o) = pos.insert((v.p * 2e4).round().as_ivec3().to_array(), k as u32) {
                trava[k] = true;
                trava[o as usize] = true;
            }
        }
        let mut lados: HashMap<(u32, u32), u32> = HashMap::new();
        for t in self.i.as_chunks::<3>().0 {
            for e in 0..3 {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                *lados.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        for (&(a, b), &q) in &lados {
            if q != 2 {
                trava[a as usize] = true;
                trava[b as usize] = true;
            }
        }

        // Maior aresta em volta de cada vértice, ao quadrado: até onde uma cor trocada se espalha.
        let mut vasto = vec![0f64; n];
        for &(a, b) in lados.keys() {
            let l2 = self.v[a as usize].p.distance_squared(self.v[b as usize].p) as f64;
            for k in [a as usize, b as usize] {
                vasto[k] = vasto[k].max(l2);
            }
        }

        let mut versao = vec![0u32; n];
        let mut viva = vec![true; self.i.len() / 3];
        let mut restam = viva.len();
        let mut fila = BinaryHeap::new();
        let lim = (erro_max as f64).powi(2);
        let avaliar = |m: &Malha, quad: &[Quad], trava: &[bool], vasto: &[f64], a: u32, b: u32| -> Option<(f64, f32)> {
            let (ia, ib) = (a as usize, b as usize);
            if trava[ia] && trava[ib] {
                return None;
            }
            let q = quad[ia].mais(&quad[ib]);
            let (va, vb) = (&m.v[ia], &m.v[ib]);
            let peso = (q.a[0] + q.a[4] + q.a[7]).max(1e-12);
            let ts: &[f32] = if trava[ia] { &[0.0] } else if trava[ib] { &[1.0] } else { &[0.5, 0.0, 1.0] };
            // Tinta trocada aparece em todas as faces em volta de quem muda, não só na aresta que some:
            // a beira de uma faixa pintada são duas fileiras coladas, e juntá-las borraria a faixa inteira.
            // Com a normal é igual: uma face plana que herda a normal do chanfro vira travesseiro.
            let olho = |c: Vec3| c.max(Vec3::ZERO).powf(0.5);
            let tinta = (olho(va.cor).distance_squared(olho(vb.cor)) + (va.ao - vb.ao).powi(2) * 0.4 + (va.brilho - vb.brilho).powi(2)) as f64 * 0.35 + (1.0 - va.n.dot(vb.n)) as f64 * 0.01 + if va.mat != vb.mat { 0.35 } else { 0.0 };
            let custo = |t: f32| {
                let s = f64::from(t);
                q.erro(va.p.lerp(vb.p, t).as_dvec3()).max(0.0) / peso + tinta * (s * s * vasto[ia] + (1.0 - s).powi(2) * vasto[ib])
            };
            let (e, t) = ts.iter().map(|&t| (custo(t), t)).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
            // Osso diferente também conta como erro.
            let l2 = va.p.distance_squared(vb.p) as f64;
            let dif = if va.ossos != vb.ossos { 0.05 } else { ((va.peso - vb.peso) as f64).powi(2) };
            Some((e + l2 * dif + l2 * 1e-4, t))
        };
        for &(a, b) in lados.keys() {
            if let Some((c, t)) = avaliar(&self, &quad, &trava, &vasto, a, b) {
                fila.push(Reverse((Custo(c), a, b, 0u32, 0u32, t.to_bits())));
            }
        }
        while restam > alvo {
            let Some(Reverse((Custo(c), a, b, ra, rb, t))) = fila.pop() else { break };
            if c > lim {
                break;
            }
            let (ia, ib) = (a as usize, b as usize);
            if versao[ia] != ra || versao[ib] != rb {
                continue;
            }
            let t = f32::from_bits(t);
            let novo = entre(&self.v[ia], &self.v[ib], t);
            // Não deixa nenhum triângulo virar do avesso.
            let vira = |k: usize, outro: u32, m: &Malha| {
                faces[k].iter().filter(|&&f| viva[f as usize]).any(|&f| {
                    let t = &m.i[f as usize * 3..f as usize * 3 + 3];
                    if t.contains(&outro) {
                        return false;
                    }
                    let p = [0, 1, 2].map(|e| m.v[t[e] as usize].p);
                    let q = [0, 1, 2].map(|e| if t[e] as usize == k { novo.p } else { p[e] });
                    let nn = |p: [Vec3; 3]| (p[1] - p[0]).cross(p[2] - p[0]);
                    let (n0, n1) = (nn(p), nn(q));
                    n0.dot(n1) < 0.35 * n0.length() * n1.length()
                })
            };
            if vira(ia, b, &self) || vira(ib, a, &self) {
                continue;
            }
            // Funde b em a.
            self.v[ia] = novo;
            quad[ia] = quad[ia].mais(&quad[ib]);
            trava[ia] |= trava[ib];
            versao[ia] += 1;
            versao[ib] = u32::MAX;
            let da_b = std::mem::take(&mut faces[ib]);
            for f in da_b {
                if !viva[f as usize] {
                    continue;
                }
                let t = &mut self.i[f as usize * 3..f as usize * 3 + 3];
                if t.contains(&a) {
                    viva[f as usize] = false;
                    restam -= 1;
                } else {
                    t.iter_mut().filter(|k| **k == b).for_each(|k| *k = a);
                    faces[ia].push(f);
                }
            }
            faces[ia].retain(|&f| viva[f as usize]);
            let mut viz: Vec<u32> = faces[ia].iter().flat_map(|&f| self.i[f as usize * 3..f as usize * 3 + 3].to_vec()).filter(|&k| k != a).collect();
            viz.sort_unstable();
            viz.dedup();
            vasto[ia] = 0.0;
            for &k in &viz {
                let l2 = self.v[ia].p.distance_squared(self.v[k as usize].p) as f64;
                (vasto[ia], vasto[k as usize]) = (vasto[ia].max(l2), vasto[k as usize].max(l2));
            }
            for k in viz {
                if let Some((c, t)) = avaliar(&self, &quad, &trava, &vasto, a, k) {
                    fila.push(Reverse((Custo(c), a, k, versao[ia], versao[k as usize], t.to_bits())));
                }
            }
        }
        let i = self.i.as_chunks::<3>().0.iter().zip(&viva).filter(|(_, v)| **v).flat_map(|(t, _)| t.to_vec()).collect();
        self.i = i;
        self.compactar()
    }
}

#[cfg(test)]
mod testes {
    use crate::prelude::*;

    #[test]
    fn reduz_sem_deformar() {
        let mut b = Barro::novo();
        b.elipsoide(vec3(0.0, 0.0, 0.0), vec3(0.6, 0.4, 0.5));
        b.esfera(vec3(0.0, 0.0, 0.5), 0.2).fundir(0.1);
        let m = b.esculpir(0.03);
        let antes = m.triangulos();
        let s = m.simplificar(antes / 4, 0.02);
        assert!(s.triangulos() <= antes / 4 + 2, "{} de {antes}", s.triangulos());
        for v in &s.v {
            assert!(b.distancia(v.p).abs() < 0.012, "vértice fugiu {}", b.distancia(v.p));
        }
    }
}
