//! Barro: escultura por campo de distância. Junta bolas, tocos e tubos que se fundem como massa de
//! modelar e transforma o resultado em malha lisa. É a ferramenta das formas orgânicas: rostos,
//! mãos, roupas, raízes, pedras, montes de terra.
//!
//! ```
//! use forja::prelude::*;
//! let mut b = Barro::novo();
//! b.elipsoide(vec3(0.0, 0.0, 0.0), vec3(0.5, 0.45, 0.45)).cor(cor::PELE);
//! b.esfera(vec3(0.0, -0.05, 0.45), 0.16).fundir(0.06).cor(cor::PELE_ROSADA); // nariz
//! let cabeca = b.esculpir(0.04).mat(Mat::Pele);
//! assert!(cabeca.triangulos() > 500);
//! ```
use crate::malha::{Malha, Vert};
use crate::material::Mat;
use crate::ruido::fbm3;
use glam::{Quat, Vec2, Vec3};
use rayon::prelude::*;
use std::sync::Arc;

type Campo = Arc<dyn Fn(Vec3) -> f32 + Send + Sync>;

#[derive(Clone)]
enum Forma {
    Elipsoide(Vec3),
    /// Toco de ponta redonda da origem até `b`.
    Toco { b: Vec3, ra: f32, rb: f32 },
    Caixa { meia: Vec3, r: f32 },
    /// Rosca deitada no plano XZ.
    Rosca { r: f32, g: f32 },
    /// Cilindro em pé, centrado.
    Pastilha { r: f32, meia: f32, quina: f32 },
    Tubo(Vec<(Vec3, f32)>),
    Livre(Campo),
}

#[derive(Clone)]
pub struct Peca {
    forma: Forma,
    centro: Vec3,
    giro: Quat,
    env: f32,
    corte: bool,
    k: f32,
    cor: Vec3,
    osso: u8,
}

impl Peca {
    /// Funde com o que já existe; `k` é a largura da emenda em u (0 = encosta sem fundir).
    pub fn fundir(&mut self, k: f32) -> &mut Self {
        self.k = k;
        self
    }
    /// Em vez de somar, escava o que já existe.
    pub fn cavar(&mut self) -> &mut Self {
        self.corte = true;
        self
    }
    pub fn cor(&mut self, c: Vec3) -> &mut Self {
        self.cor = c;
        self
    }
    /// Gira a peça em torno do próprio centro.
    pub fn girar(&mut self, q: Quat) -> &mut Self {
        self.giro = q;
        self
    }
    pub fn graus(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.girar(Quat::from_euler(glam::EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians()))
    }
    pub fn osso(&mut self, o: u8) -> &mut Self {
        self.osso = o;
        self
    }

    fn dist(&self, p: Vec3) -> f32 {
        let q = self.giro.inverse() * (p - self.centro);
        match &self.forma {
            Forma::Elipsoide(r) => {
                let k0 = (q / *r).length();
                let k1 = (q / (*r * *r)).length();
                if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
            }
            Forma::Toco { b, ra, rb } => toco(q, Vec3::ZERO, *b, *ra, *rb),
            Forma::Caixa { meia, r } => {
                let d = q.abs() - (*meia - Vec3::splat(*r));
                d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - r
            }
            Forma::Rosca { r, g } => Vec2::new(Vec2::new(q.x, q.z).length() - r, q.y).length() - g,
            Forma::Pastilha { r, meia, quina } => {
                let d = Vec2::new(Vec2::new(q.x, q.z).length() - (r - quina), q.y.abs() - (meia - quina));
                d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - quina
            }
            Forma::Tubo(l) => l.windows(2).map(|w| toco(q, w[0].0, w[1].0, w[0].1, w[1].1)).reduce(|a, d| smin(a, d, 0.01).0).unwrap_or(f32::MAX),
            Forma::Livre(f) => f(q),
        }
    }
}

/// Distância até um toco de pontas redondas (Inigo Quilez).
fn toco(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let ba = b - a;
    let l2 = ba.length_squared();
    if l2 < 1e-10 {
        return p.distance(a) - r1.max(r2);
    }
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    if a2 <= 0.0 {
        // Uma bola engole a outra.
        return if r1 > r2 { p.distance(a) - r1 } else { p.distance(b) - r2 };
    }
    let il2 = 1.0 / l2;
    let pa = p - a;
    let y = pa.dot(ba);
    let z = y - l2;
    let x2 = (pa * l2 - ba * y).length_squared();
    let (y2, z2) = (y * y * l2, z * z * l2);
    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k {
        (x2 + z2).sqrt() * il2 - r2
    } else if y.signum() * a2 * y2 < k {
        (x2 + y2).sqrt() * il2 - r1
    } else {
        ((x2 * a2 * il2).sqrt() + y * rr) * il2 - r1
    }
}

/// União suave. Devolve a distância e quanto da segunda peça aparece (0..1).
fn smin(a: f32, b: f32, k: f32) -> (f32, f32) {
    if k <= 1e-5 {
        return if a < b { (a, 0.0) } else { (b, 1.0) };
    }
    let h = (0.5 + 0.5 * (a - b) / k).clamp(0.0, 1.0);
    (a + (b - a) * h - k * h * (1.0 - h), h)
}

struct Pinta {
    c: Vec3,
    r: f32,
    cor: Vec3,
    forca: f32,
}

#[derive(Default)]
pub struct Barro {
    pecas: Vec<Peca>,
    pintas: Vec<Pinta>,
    amassos: Vec<(f32, f32, u32)>,
    pais: &'static [u8],
}

impl Barro {
    pub fn novo() -> Self {
        Self::default()
    }
    fn por(&mut self, forma: Forma, centro: Vec3, env: f32) -> &mut Peca {
        // A cor e o osso da peça anterior valem para a próxima, a não ser que se mude.
        let (cor, osso) = self.pecas.last().map_or((Vec3::ONE, 0), |p| (p.cor, p.osso));
        self.pecas.push(Peca { forma, centro, giro: Quat::IDENTITY, env, corte: false, k: 0.0, cor, osso });
        self.pecas.last_mut().unwrap()
    }
    pub fn esfera(&mut self, c: Vec3, r: f32) -> &mut Peca {
        self.por(Forma::Elipsoide(Vec3::splat(r)), c, r)
    }
    pub fn elipsoide(&mut self, c: Vec3, r: Vec3) -> &mut Peca {
        self.por(Forma::Elipsoide(r), c, r.max_element())
    }
    /// Toco de pontas redondas de `a` (raio `ra`) até `b` (raio `rb`).
    pub fn toco(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32) -> &mut Peca {
        self.por(Forma::Toco { b: b - a, ra, rb }, a, (b - a).length() + ra.max(rb))
    }
    /// Caixa de quinas redondas; `meia` são as meias medidas.
    pub fn caixa(&mut self, c: Vec3, meia: Vec3, quina: f32) -> &mut Peca {
        self.por(Forma::Caixa { meia, r: quina.min(meia.min_element()) }, c, meia.length())
    }
    pub fn rosca(&mut self, c: Vec3, r: f32, g: f32) -> &mut Peca {
        self.por(Forma::Rosca { r, g }, c, r + g)
    }
    /// Disco grosso em pé no eixo Y.
    pub fn pastilha(&mut self, c: Vec3, r: f32, altura: f32, quina: f32) -> &mut Peca {
        let meia = altura * 0.5;
        self.por(Forma::Pastilha { r, meia, quina: quina.min(meia).min(r) }, c, r.hypot(meia))
    }
    /// Tubo por vários pontos com raio próprio (raiz, braço, chifre, mecha).
    pub fn tubo(&mut self, l: &[(Vec3, f32)]) -> &mut Peca {
        let c = l[0].0;
        let env = l.iter().map(|(p, r)| p.distance(c) + r).fold(0.0, f32::max);
        self.por(Forma::Tubo(l.iter().map(|&(p, r)| (p - c, r)).collect()), c, env)
    }
    /// Fórmula própria de distância, em coordenadas relativas a `c`; `env` é o raio que a contém.
    pub fn livre(&mut self, c: Vec3, env: f32, f: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> &mut Peca {
        self.por(Forma::Livre(Arc::new(f)), c, env)
    }
    /// Pinta a superfície perto de um ponto, sem mudar a forma (bochecha corada, sujeira).
    pub fn pinta(&mut self, c: Vec3, r: f32, cor: Vec3, forca: f32) -> &mut Self {
        self.pintas.push(Pinta { c, r, cor, forca });
        self
    }
    /// Relevo de coisa amassada à mão: `amp` em u, `freq` em ondas por u. Pode somar vários.
    pub fn amassar(&mut self, amp: f32, freq: f32, semente: u32) -> &mut Self {
        self.amassos.push((amp, freq, semente));
        self
    }

    /// Avisa quem é pai de quem (`&esqueleto::PAI`): a junta macia só mistura ossos vizinhos, senão o
    /// braço encostado na barriga puxa a roupa junto.
    pub fn articular(&mut self, pais: &'static [u8]) -> &mut Self {
        self.pais = pais;
        self
    }

    pub fn distancia(&self, p: Vec3) -> f32 {
        let mut d = f32::MAX;
        for q in &self.pecas {
            // Longe demais para mudar o resultado: pula a conta cara.
            if !q.corte && p.distance(q.centro) - q.env > d + q.k {
                continue;
            }
            let e = q.dist(p);
            d = if q.corte { -smin(-d, e, q.k).0 } else if d == f32::MAX { e } else { smin(d, e, q.k).0 };
        }
        for &(a, f, s) in &self.amassos {
            d += a * fbm3(p * f, 2, s);
        }
        d
    }

    fn normal(&self, p: Vec3, e: f32) -> Vec3 {
        // Quatro amostras em tetraedro.
        let k = [Vec3::new(1.0, -1.0, -1.0), Vec3::new(-1.0, -1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0), Vec3::ONE];
        k.iter().map(|&k| k * self.distancia(p + k * e)).sum::<Vec3>().normalize_or(Vec3::Y)
    }

    /// Cor, ossos e peso na superfície.
    fn aparencia(&self, p: Vec3) -> (Vec3, [u8; 2], f32) {
        let (mut d, mut cor) = (f32::MAX, Vec3::ONE);
        let mut por_osso: Vec<(u8, f32)> = vec![];
        for q in &self.pecas {
            let e = q.dist(p);
            if q.corte {
                d = -smin(-d, e, q.k).0;
                continue;
            }
            if d == f32::MAX {
                (d, cor) = (e, q.cor);
            } else {
                let (nd, h) = smin(d, e, q.k.max(0.004));
                (d, cor) = (nd, cor.lerp(q.cor, h));
            }
            match por_osso.iter_mut().find(|o| o.0 == q.osso) {
                Some(o) => o.1 = o.1.min(e),
                None => por_osso.push((q.osso, e)),
            }
        }
        for t in &self.pintas {
            let k = 1.0 - (p.distance(t.c) / t.r).min(1.0);
            cor = cor.lerp(t.cor, k * k * (3.0 - 2.0 * k) * t.forca);
        }
        por_osso.sort_by(|a, b| a.1.total_cmp(&b.1));
        let a = por_osso.first().copied().unwrap_or((0, 0.0));
        let pai = |o: u8| self.pais.get(o as usize).copied();
        let vizinho = |o: u8| self.pais.is_empty() || pai(o) == Some(a.0) || pai(a.0) == Some(o);
        let b = por_osso.iter().skip(1).find(|o| vizinho(o.0)).copied().unwrap_or((a.0, f32::MAX));
        // Junta macia: perto da divisa os dois ossos puxam igual.
        let largura = if self.pais.is_empty() { 0.28 } else { 0.16 };
        let peso = (0.5 - (b.1 - a.1) / largura).clamp(0.0, 0.5);
        (cor, [a.0, b.0], peso)
    }

    /// Transforma o barro em malha. `celula` é o tamanho do detalhe em u (0.02 fino … 0.08 grosso).
    pub fn esculpir(&self, celula: f32) -> Malha {
        let (mut a, mut b) = (Vec3::MAX, Vec3::MIN);
        for q in self.pecas.iter().filter(|q| !q.corte) {
            let e = Vec3::splat(q.env + q.k * 0.3);
            // A caixa que contém a peça: esfera de envoltório em volta do centro.
            a = a.min(q.centro - e);
            b = b.max(q.centro + e);
        }
        let folga: f32 = self.amassos.iter().map(|x| x.0.abs()).sum::<f32>() + celula * 2.0;
        a -= folga;
        b += folga;
        let n = ((b - a) / celula).ceil().as_uvec3() + 1;
        let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
        assert!(nx * ny * nz < 60_000_000, "escultura grande demais para a célula {celula}: {nx}x{ny}x{nz}");
        let em = |x: usize, y: usize, z: usize| a + Vec3::new(x as f32, y as f32, z as f32) * celula;

        // Campo por blocos de 4: bloco longe da superfície é preenchido sem avaliar tudo.
        const B: usize = 4;
        let fatia = nx * ny;
        let mut d = vec![0.0f32; fatia * nz];
        d.par_chunks_mut(fatia * B).enumerate().for_each(|(bz, s)| {
            let z0 = bz * B;
            let altura = s.len() / fatia;
            for y0 in (0..ny).step_by(B) {
                for x0 in (0..nx).step_by(B) {
                    let meio = em(x0, y0, z0) + (B as f32 - 1.0) * 0.5 * celula;
                    let dm = self.distancia(meio);
                    let longe = dm.abs() > celula * B as f32 * 1.8;
                    for z in 0..altura {
                        for y in y0..(y0 + B).min(ny) {
                            for x in x0..(x0 + B).min(nx) {
                                s[z * fatia + y * nx + x] = if longe { dm } else { self.distancia(em(x, y, z0 + z)) };
                            }
                        }
                    }
                }
            }
        });

        // Redes de superfície: um vértice por célula que a superfície atravessa.
        let idx = |x: usize, y: usize, z: usize| z * fatia + y * nx + x;
        let mut de_celula = vec![u32::MAX; fatia * nz];
        let mut pos = vec![];
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let c: [f32; 8] = std::array::from_fn(|k| d[idx(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))]);
                    let dentro = c.iter().filter(|v| **v < 0.0).count();
                    if dentro == 0 || dentro == 8 {
                        continue;
                    }
                    let (mut s, mut q) = (Vec3::ZERO, 0.0);
                    for i in 0..8usize {
                        for e in 0..3 {
                            let j = i | (1 << e);
                            if j != i && (c[i] < 0.0) != (c[j] < 0.0) {
                                let t = c[i] / (c[i] - c[j]);
                                let mut p = Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32);
                                p[e] += t;
                                s += p;
                                q += 1.0;
                            }
                        }
                    }
                    de_celula[idx(x, y, z)] = pos.len() as u32;
                    pos.push(em(x, y, z) + s / q * celula);
                }
            }
        }
        let mut m = Malha::nova();
        m.v = pos
            .par_iter()
            .map(|&p0| {
                let mut p = p0;
                for _ in 0..3 {
                    p -= self.normal(p, celula * 0.2) * self.distancia(p).clamp(-celula, celula) * 0.9;
                }
                let n = self.normal(p, celula * 0.35);
                let (cor, ossos, peso) = self.aparencia(p);
                let an = n.abs();
                let uv = if an.y > an.x && an.y > an.z { Vec2::new(p.x, p.z) } else if an.x > an.z { Vec2::new(p.y, p.z) } else { Vec2::new(p.y, p.x) };
                Vert { p, n, uv, cor, ossos, peso, tri: true, mat: Mat::Barro, ..Default::default() }
            })
            .collect();
        for z in 1..nz - 1 {
            for y in 1..ny - 1 {
                for x in 1..nx - 1 {
                    let v = d[idx(x, y, z)] < 0.0;
                    for (e, (o1, o2)) in [(idx(1, 0, 0), (idx(0, 1, 0), idx(0, 0, 1))), (idx(0, 1, 0), (idx(0, 0, 1), idx(1, 0, 0))), (idx(0, 0, 1), (idx(1, 0, 0), idx(0, 1, 0)))] {
                        let k = idx(x, y, z);
                        if v == (d[k + e] < 0.0) {
                            continue;
                        }
                        let q = [de_celula[k - o1 - o2], de_celula[k - o2], de_celula[k], de_celula[k - o1]];
                        if q.contains(&u32::MAX) {
                            continue;
                        }
                        let q = if v { q } else { [q[0], q[3], q[2], q[1]] };
                        let l = |a: u32, b: u32| m.v[a as usize].p.distance_squared(m.v[b as usize].p);
                        let t = if l(q[0], q[2]) <= l(q[1], q[3]) { [q[0], q[1], q[2], q[0], q[2], q[3]] } else { [q[1], q[2], q[3], q[1], q[3], q[0]] };
                        m.i.extend(t);
                    }
                }
            }
        }
        m
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use glam::vec3;

    #[test]
    fn esfera_de_barro_fecha_e_olha_para_fora() {
        let mut b = Barro::novo();
        b.esfera(vec3(0.3, 1.0, -0.2), 0.5);
        let m = b.esculpir(0.06);
        let vol: f32 = m
            .i
            .as_chunks::<3>().0.iter()
            .map(|t| {
                let [a, b, c] = [0, 1, 2].map(|k| m.v[t[k] as usize].p);
                a.dot(b.cross(c)) / 6.0
            })
            .sum();
        assert!((vol - std::f32::consts::FRAC_PI_6).abs() < 0.02, "volume {vol}");
        for v in &m.v {
            assert!((v.p.distance(vec3(0.3, 1.0, -0.2)) - 0.5).abs() < 0.004);
            assert!(v.n.dot((v.p - vec3(0.3, 1.0, -0.2)).normalize()) > 0.98);
        }
        // Fechada: cada aresta aparece uma vez em cada sentido.
        let mut ar = std::collections::HashMap::new();
        for t in m.i.as_chunks::<3>().0 {
            for e in 0..3 {
                *ar.entry((t[e], t[(e + 1) % 3])).or_insert(0) += 1;
            }
        }
        assert!(ar.iter().all(|(&(a, b), &n)| n == 1 && ar.get(&(b, a)) == Some(&1)));
    }

    #[test]
    fn fundir_mistura_cor_e_ossos() {
        let mut b = Barro::novo();
        b.esfera(vec3(0.0, 0.0, 0.0), 0.4).cor(Vec3::X).osso(1);
        b.toco(vec3(0.0, 0.3, 0.0), vec3(0.0, 1.2, 0.0), 0.15, 0.1).fundir(0.1).cor(Vec3::Z).osso(2);
        b.esfera(vec3(0.0, 0.0, 0.42), 0.12).fundir(0.02).cavar();
        let m = b.esculpir(0.04);
        let topo = m.v.iter().max_by(|a, b| a.p.y.total_cmp(&b.p.y)).unwrap();
        assert!(topo.cor.z > 0.95 && topo.ossos[0] == 2 && topo.peso == 0.0);
        assert!(m.v.iter().any(|v| v.peso > 0.3), "sem junta macia");
        assert!(m.v.iter().all(|v| v.p.distance(vec3(0.0, 0.0, 0.42)) > 0.1), "o buraco não foi cavado");
    }
}
