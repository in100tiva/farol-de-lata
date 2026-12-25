//! Sorteio e ruído determinísticos: mesma semente, mesmo resultado em qualquer PC.
use glam::{IVec3, Vec2, Vec3};

/// Dado de sortear valores (splitmix64).
#[derive(Clone)]
pub struct Dado(u64);

impl Dado {
    pub fn novo(semente: u64) -> Self {
        Dado(semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn u(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 32) as u32
    }
    /// 0.0 <= x < 1.0
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 / 16_777_216.0
    }
    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Entre -a e +a.
    pub fn mm(&mut self, a: f32) -> f32 {
        self.entre(-a, a)
    }
    pub fn indice(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
    pub fn escolhe<'a, T>(&mut self, l: &'a [T]) -> &'a T {
        &l[self.indice(l.len())]
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn vec3(&mut self, a: f32) -> Vec3 {
        Vec3::new(self.mm(a), self.mm(a), self.mm(a))
    }
    /// Ponto uniforme dentro do círculo de raio `r`, no plano XZ.
    pub fn disco(&mut self, r: f32) -> Vec2 {
        Vec2::from_angle(self.entre(0.0, std::f32::consts::TAU)) * self.f().sqrt() * r
    }
}

#[inline]
pub fn embaralha(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

#[inline]
fn hash3(x: i32, y: i32, z: i32, s: u32) -> u32 {
    embaralha(x as u32 ^ embaralha(y as u32 ^ embaralha((z as u32).wrapping_add(s.wrapping_mul(0x9E37_79B1)))))
}

#[inline]
fn f01(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

/// Valor 0..1 fixo para uma célula inteira.
#[inline]
pub fn h2(x: i32, y: i32, s: u32) -> f32 {
    f01(hash3(x, y, 0, s))
}

#[inline]
fn grad3(h: u32, d: Vec3) -> f32 {
    // 12 arestas do cubo (Perlin).
    let (a, b) = match h % 12 {
        0 => (d.x, d.y),
        1 => (-d.x, d.y),
        2 => (d.x, -d.y),
        3 => (-d.x, -d.y),
        4 => (d.x, d.z),
        5 => (-d.x, d.z),
        6 => (d.x, -d.z),
        7 => (-d.x, -d.z),
        8 => (d.y, d.z),
        9 => (-d.y, d.z),
        10 => (d.y, -d.z),
        _ => (-d.y, -d.z),
    };
    a + b
}

#[inline]
fn suave(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn perlin(p: Vec3, s: u32, per: Option<(i32, i32)>) -> f32 {
    let i = p.floor();
    let f = p - i;
    let i = IVec3::new(i.x as i32, i.y as i32, i.z as i32);
    let g = |dx: i32, dy: i32, dz: i32| {
        let (mut x, mut y) = (i.x + dx, i.y + dy);
        if let Some((nx, ny)) = per {
            (x, y) = (x.rem_euclid(nx), y.rem_euclid(ny));
        }
        grad3(hash3(x, y, i.z + dz, s), f - Vec3::new(dx as f32, dy as f32, dz as f32))
    };
    let (u, v, w) = (suave(f.x), suave(f.y), suave(f.z));
    let m = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let c0 = m(m(g(0, 0, 0), g(1, 0, 0), u), m(g(0, 1, 0), g(1, 1, 0), u), v);
    let c1 = m(m(g(0, 0, 1), g(1, 0, 1), u), m(g(0, 1, 1), g(1, 1, 1), u), v);
    m(c0, c1, w)
}

/// Ruído suave 3D, aproximadamente -1..1.
pub fn ruido3(p: Vec3, s: u32) -> f32 {
    perlin(p, s, None)
}

/// Soma de oitavas de `ruido3`, aproximadamente -1..1.
pub fn fbm3(mut p: Vec3, oitavas: u32, s: u32) -> f32 {
    let (mut a, mut t, mut n) = (1.0, 0.0, 0.0);
    for o in 0..oitavas {
        t += a * ruido3(p, s.wrapping_add(o * 101));
        n += a;
        a *= 0.5;
        p *= 2.03;
    }
    t / n
}

/// Deslocamento 3D suave: um vetor de ruído por ponto.
pub fn ruido_vec(p: Vec3, s: u32) -> Vec3 {
    Vec3::new(ruido3(p, s), ruido3(p + 17.3, s ^ 0xA5A5), ruido3(p - 31.7, s ^ 0x5A5A))
}

/// Ruído 2D que emenda: `uv` em 0..1 repete, com `freq` células por volta. Resultado -1..1.
pub fn ruido2(uv: Vec2, freq: i32, s: u32) -> f32 {
    perlin((uv * freq as f32).extend(0.5), s, Some((freq, freq)))
}

/// Oitavas de ruído esticado: `fx` células em U e `fy` em V (veio de madeira: fx pequeno, fy grande).
pub fn fbm2a(uv: Vec2, fx: i32, fy: i32, oitavas: u32, s: u32) -> f32 {
    let (mut a, mut t, mut n) = (1.0, 0.0, 0.0);
    for o in 0..oitavas {
        let (x, y) = (fx << o, fy << o);
        t += a * perlin(Vec3::new(uv.x * x as f32, uv.y * y as f32, 0.5), s.wrapping_add(o * 57), Some((x, y)));
        n += a;
        a *= 0.5;
    }
    t / n
}

/// Oitavas de `ruido2`; continua emendando. Resultado aproximadamente -1..1.
pub fn fbm2(uv: Vec2, freq: i32, oitavas: u32, s: u32) -> f32 {
    let (mut a, mut t, mut n, mut f) = (1.0, 0.0, 0.0, freq);
    for o in 0..oitavas {
        t += a * ruido2(uv, f, s.wrapping_add(o * 57));
        n += a;
        a *= 0.5;
        f *= 2;
    }
    t / n
}

pub struct Celula {
    /// Distância ao ponto mais próximo, em células.
    pub d1: f32,
    /// Distância ao segundo mais próximo.
    pub d2: f32,
    /// Número 0..1 fixo da célula.
    pub id: f32,
    /// Vetor do ponto da célula até a amostra.
    pub v: Vec2,
}

/// Células de Worley que emendam. `solto` 0 = grade, 1 = bem irregular.
pub fn celulas(uv: Vec2, freq: i32, solto: f32, s: u32) -> Celula {
    let p = uv * freq as f32;
    let b = p.floor();
    let mut r = Celula { d1: 9.0, d2: 9.0, id: 0.0, v: Vec2::ZERO };
    for dy in -1..=1 {
        for dx in -1..=1 {
            let c = b + Vec2::new(dx as f32, dy as f32);
            let (ix, iy) = ((c.x as i32).rem_euclid(freq), (c.y as i32).rem_euclid(freq));
            let o = Vec2::new(h2(ix, iy, s), h2(ix, iy, s ^ 0x77)) - 0.5;
            let v = p - (c + 0.5 + o * solto);
            let d = v.length();
            if d < r.d1 {
                r.d2 = r.d1;
                r.d1 = d;
                r.id = h2(ix, iy, s ^ 0x1234);
                r.v = v;
            } else if d < r.d2 {
                r.d2 = d;
            }
        }
    }
    r
}

// ---------- ruído 2D barato, para as texturas ----------

/// Maior inteiro que não passa de `x`, sem chamar a biblioteca de matemática.
#[inline]
pub fn piso(x: f32) -> i32 {
    let i = x as i32;
    i - i32::from(x < i as f32)
}

/// Número sorteado de uma célula 2D. Cada metade dos bits serve como um sorteio à parte.
#[inline]
pub fn sorteio2(x: i32, y: i32, s: u32) -> u32 {
    embaralha((x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D))
}

/// Ruído suave: `p` em células, repetindo a cada `nx` × `ny`. Quase sempre em -1..1 (desvio 0,4).
#[inline]
pub fn ruido_grade(p: Vec2, nx: i32, ny: i32, s: u32) -> f32 {
    let (i, j) = (piso(p.x), piso(p.y));
    let f = p - Vec2::new(i as f32, j as f32);
    let (x0, y0) = (i.rem_euclid(nx), j.rem_euclid(ny));
    let (x1, y1) = (if x0 + 1 == nx { 0 } else { x0 + 1 }, if y0 + 1 == ny { 0 } else { y0 + 1 });
    let g = |x, y, dx: f32, dy: f32| {
        let h = sorteio2(x, y, s);
        ((h & 0xFFFF) as f32 * dx + (h >> 16) as f32 * dy) / 32_768.0 - dx - dy
    };
    let (u, v) = (suave(f.x), suave(f.y));
    let a = mistura(g(x0, y0, f.x, f.y), g(x1, y0, f.x - 1.0, f.y), u);
    let b = mistura(g(x0, y1, f.x, f.y - 1.0), g(x1, y1, f.x - 1.0, f.y - 1.0), u);
    mistura(a, b, v) * 2.0
}

/// Oitavas de `ruido_grade`, com `fx` × `fy` células por volta de `uv`; emenda. O desvio fica em 0,4
/// com qualquer número de oitavas.
pub fn nuvem(uv: Vec2, fx: i32, fy: i32, oitavas: u32, s: u32) -> f32 {
    let (mut a, mut t, mut n) = (1.0, 0.0, 0.0);
    for o in 0..oitavas {
        let (x, y) = (fx << o, fy << o);
        t += a * ruido_grade(uv * Vec2::new(x as f32, y as f32), x, y, s.wrapping_add(o * 57));
        n += a * a;
        a *= 0.5;
    }
    t / f32::sqrt(n)
}

pub struct Favo {
    /// Distância ao ponto da célula, em células.
    pub d: f32,
    /// Distância até a divisa com a célula vizinha, em células.
    pub borda: f32,
    /// Número 0..1 fixo da célula.
    pub id: f32,
    /// Vetor do ponto da célula até a amostra.
    pub v: Vec2,
}

/// Como `celulas`, com grade `fx` × `fy`, divisas de largura parelha e sorteio mais barato.
pub fn favo(uv: Vec2, fx: i32, fy: i32, solto: f32, s: u32) -> Favo {
    let p = uv * Vec2::new(fx as f32, fy as f32);
    let (i, j) = (piso(p.x), piso(p.y));
    let (mut d1, mut d2, mut v1, mut v2, mut h1) = (9.0f32, 9.0f32, Vec2::ZERO, Vec2::ONE, 0);
    for y in j - 1..=j + 1 {
        for x in i - 1..=i + 1 {
            let h = sorteio2(x.rem_euclid(fx), y.rem_euclid(fy), s);
            let o = Vec2::new((h & 0xFFFF) as f32, (h >> 16) as f32) / 65_536.0 - 0.5;
            let v = p - Vec2::new(x as f32, y as f32) - 0.5 - o * solto;
            let d = v.length_squared();
            if d < d1 {
                (d2, v2) = (d1, v1);
                (d1, v1, h1) = (d, v, h);
            } else if d < d2 {
                (d2, v2) = (d, v);
            }
        }
    }
    Favo { d: d1.sqrt(), borda: (d2 - d1) * 0.5 / (v1 - v2).length().max(1e-6), id: f01(embaralha(h1)), v: v1 }
}

/// Transição suave de 0 a 1 entre `a` e `b` (aceita a > b).
#[inline]
pub fn degrau(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn mistura(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ruido_2d_emenda_nas_bordas() {
        for k in 0..50 {
            let y = k as f32 / 50.0;
            assert!((ruido2(Vec2::new(0.0, y), 8, 3) - ruido2(Vec2::new(1.0, y), 8, 3)).abs() < 1e-3);
            assert!((celulas(Vec2::new(1e-6, y), 6, 1.0, 3).d1 - celulas(Vec2::new(1.0 - 1e-6, y), 6, 1.0, 3).d1).abs() < 1e-3);
        }
    }

    #[test]
    fn dado_cobre_a_faixa_e_repete() {
        let (mut a, mut b) = (Dado::novo(7), Dado::novo(7));
        let v: Vec<f32> = (0..4000).map(|_| a.f()).collect();
        assert!(v.iter().all(|x| (0.0..1.0).contains(x)));
        let media = v.iter().sum::<f32>() / v.len() as f32;
        assert!((media - 0.5).abs() < 0.03, "media {media}");
        assert_eq!(v[10], (0..11).map(|_| b.f()).last().unwrap());
    }
}
