//! Formas de base. Todas nascem centradas na origem, com UV em unidades do mundo.
use crate::malha::{Malha, Vert};
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

// ---------- curvas ----------

/// Curva suave que passa por todos os pontos, amostrada em `n` pontos com passo uniforme.
pub fn curva(pts: &[Vec3], n: usize) -> Vec<Vec3> {
    assert!(pts.len() >= 2 && n >= 2, "curva precisa de 2 pontos ou mais");
    let mut d = Vec::with_capacity(pts.len() * 16);
    let g = |k: isize| {
        let l = pts.len() as isize;
        if k < 0 {
            pts[0] * 2.0 - pts[1]
        } else if k >= l {
            pts[l as usize - 1] * 2.0 - pts[l as usize - 2]
        } else {
            pts[k as usize]
        }
    };
    for s in 0..pts.len() as isize - 1 {
        let [a, b, c, e] = [g(s - 1), g(s), g(s + 1), g(s + 2)];
        for k in 0..16 {
            let t = k as f32 / 16.0;
            d.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - e) * t * t + (3.0 * b - a - 3.0 * c + e) * t * t * t));
        }
    }
    d.push(*pts.last().unwrap());
    reamostrar(&d, n)
}

/// Redistribui os pontos de uma linha em `n` passos de mesmo comprimento.
pub fn reamostrar(d: &[Vec3], n: usize) -> Vec<Vec3> {
    let mut ac = vec![0.0f32];
    for w in d.windows(2) {
        ac.push(ac.last().unwrap() + w[0].distance(w[1]));
    }
    let total = *ac.last().unwrap();
    let mut k = 0;
    (0..n)
        .map(|i| {
            let s = total * i as f32 / (n - 1) as f32;
            while k + 2 < d.len() && ac[k + 1] < s {
                k += 1;
            }
            let t = ((s - ac[k]) / (ac[k + 1] - ac[k]).max(1e-9)).clamp(0.0, 1.0);
            d[k].lerp(d[k + 1], t)
        })
        .collect()
}

pub fn comprimento(p: &[Vec3]) -> f32 {
    p.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Corda pendurada entre dois pontos, com barriga de `folga` u no meio.
pub fn pendurada(a: Vec3, b: Vec3, folga: f32, n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|k| {
            let t = k as f32 / (n - 1) as f32;
            a.lerp(b, t) - Vec3::Y * folga * 4.0 * t * (1.0 - t)
        })
        .collect()
}

/// Círculo no plano XZ, fechado (o último ponto repete o primeiro).
pub fn circulo(r: f32, n: usize) -> Vec<Vec3> {
    (0..=n).map(|k| Quat::from_rotation_y(TAU * k as f32 / n as f32) * Vec3::X * r).collect()
}

/// Arredonda os cantos de um polígono 2D (fechado) ou de um perfil (aberto).
pub fn arredondar(p: &[Vec2], raio: f32, n: usize, fechado: bool) -> Vec<Vec2> {
    let l = p.len();
    let mut s = Vec::with_capacity(l * (n + 1));
    for k in 0..l {
        if !fechado && (k == 0 || k == l - 1) {
            s.push(p[k]);
            continue;
        }
        let (a, b, c) = (p[(k + l - 1) % l], p[k], p[(k + 1) % l]);
        let (da, dc) = ((a - b).length(), (c - b).length());
        let r = raio.min(da * 0.49).min(dc * 0.49);
        let (p0, p1) = (b + (a - b) / da.max(1e-9) * r, b + (c - b) / dc.max(1e-9) * r);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            s.push(p0.lerp(b, t).lerp(b.lerp(p1, t), t));
        }
    }
    s
}

/// Contorno fechado a partir de uma função do ângulo que devolve o raio.
pub fn contorno(n: usize, f: impl Fn(f32) -> f32) -> Vec<Vec2> {
    (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            Vec2::from_angle(a) * f(a)
        })
        .collect()
}

// ---------- superfícies ----------

/// Superfície por fórmula: `f(u, v)` com u e v em 0..1. O lado de fora é `df/du × df/dv`.
pub fn superficie(nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3) -> Malha {
    let (fu, fv) = (nu as f32, nv as f32);
    let p: Vec<Vec3> = (0..=nv).flat_map(|j| (0..=nu).map(move |i| (i, j))).map(|(i, j)| f(i as f32 / fu, j as f32 / fv)).collect();
    let at = |i: usize, j: usize| p[j * (nu + 1) + i];
    // UV = distância média percorrida na própria superfície.
    let mut us = vec![0.0f32; nu + 1];
    for i in 1..=nu {
        us[i] = us[i - 1] + (0..=nv).map(|j| at(i, j).distance(at(i - 1, j))).sum::<f32>() / (nv + 1) as f32;
    }
    let mut vs = vec![0.0f32; nv + 1];
    for j in 1..=nv {
        vs[j] = vs[j - 1] + (0..=nu).map(|i| at(i, j).distance(at(i, j - 1))).sum::<f32>() / (nu + 1) as f32;
    }
    let e = 1e-3;
    let mut m = Malha::nova();
    for (j, vj) in vs.iter().enumerate() {
        for (i, ui) in us.iter().enumerate() {
            let (u, v) = ((i as f32 / fu).clamp(2.0 * e, 1.0 - 2.0 * e), (j as f32 / fv).clamp(2.0 * e, 1.0 - 2.0 * e));
            let n = (f(u + e, v) - f(u - e, v)).cross(f(u, v + e) - f(u, v - e)).normalize_or(Vec3::Y);
            m.v.push(Vert { p: at(i, j), n, uv: Vec2::new(*ui, *vj), ..Default::default() });
        }
    }
    grade(&mut m, 0, nu, nv);
    m
}

/// Costura uma grade de (nu+1)×(nv+1) vértices a partir de `base`, pulando triângulos sem área.
fn grade(m: &mut Malha, base: usize, nu: usize, nv: usize) {
    for j in 0..nv {
        for i in 0..nu {
            let a = base + j * (nu + 1) + i;
            let (b, c, d) = (a + 1, a + nu + 2, a + nu + 1);
            for t in [[a, b, c], [a, c, d]] {
                let q = t.map(|k| m.v[k].p);
                if (q[1] - q[0]).cross(q[2] - q[0]).length_squared() > 1e-16 {
                    m.i.extend(t.map(|k| k as u32));
                }
            }
        }
    }
}

impl Malha {
    /// Troca o lado de fora.
    pub fn virar(mut self) -> Self {
        self.v.iter_mut().for_each(|v| v.n = -v.n);
        self.i.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
        self
    }
}

/// Esfera com triângulos parelhos (cubo inflado). `n` = divisões por lado (6 = simples, 12 = lisa).
pub fn esfera(r: f32, n: usize) -> Malha {
    let mut m = Malha::nova();
    for (nx, a, b) in faces() {
        let base = m.v.len();
        for j in 0..=n {
            for i in 0..=n {
                let (s, t) = ((i as f32 / n as f32 * 2.0 - 1.0) * FRAC_PI_4, (j as f32 / n as f32 * 2.0 - 1.0) * FRAC_PI_4);
                let d = (nx + a * s.tan() + b * t.tan()).normalize();
                m.v.push(Vert { p: d * r, n: d, uv: Vec2::new(s, t) * r, ..Default::default() });
            }
        }
        grade(&mut m, base, n, n);
    }
    m
}

pub fn elipsoide(rx: f32, ry: f32, rz: f32, n: usize) -> Malha {
    esfera(1.0, n).escalar(rx, ry, rz)
}

/// (normal, a, b) com a × b = normal.
fn faces() -> [(Vec3, Vec3, Vec3); 6] {
    use Vec3 as V;
    [(V::X, V::Y, V::Z), (V::NEG_X, V::Z, V::Y), (V::Y, V::Z, V::X), (V::NEG_Y, V::X, V::Z), (V::Z, V::X, V::Y), (V::NEG_Z, V::Y, V::X)]
}

/// Caixa com quinas arredondadas. Medidas totais. O veio (U) corre no lado mais comprido.
pub fn caixa(x: f32, y: f32, z: f32, bisel: f32) -> Malha {
    let h = Vec3::new(x, y, z) * 0.5;
    let r = bisel.clamp(1e-4, h.min_element() * 0.98);
    let nb = if r < 0.012 { 1 } else if r < 0.05 { 2 } else { 4 };
    let longo = if h.x >= h.y && h.x >= h.z { Vec3::X } else if h.y >= h.z { Vec3::Y } else { Vec3::Z };
    let dentro = h - Vec3::splat(r);
    let mut m = Malha::nova();
    for (f, (nx, a, b)) in faces().into_iter().enumerate() {
        // Coordenadas do arco da quina: de 45 graus até a face plana, e o espelho.
        let lista = |eixo: Vec3| -> Vec<(f32, f32)> {
            let lim = dentro.dot(eixo.abs());
            let meio = (0..=nb).map(|k| FRAC_PI_4 * (1.0 - k as f32 / nb as f32)).map(|t| (lim + r * t.tan(), lim + r * t));
            let pos: Vec<_> = meio.collect();
            let mut l: Vec<_> = pos.iter().map(|&(c, s)| (-c, -s)).collect();
            l.extend(pos.iter().rev());
            l
        };
        let (la, lb) = (lista(a), lista(b));
        let base = m.v.len();
        let gira = b.abs() == longo;
        for &(cb, sb) in &lb {
            for &(ca, sa) in &la {
                let p = nx * h.dot(nx.abs()) + a * ca + b * cb;
                let q = p.clamp(-dentro, dentro);
                let n = (p - q).normalize();
                let uv = if gira { Vec2::new(sb, sa) } else { Vec2::new(sa, sb) } + Vec2::new(0.37, 0.61) * f as f32;
                m.v.push(Vert { p: q + n * r, n, uv, ..Default::default() });
            }
        }
        grade(&mut m, base, la.len() - 1, lb.len() - 1);
    }
    m
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ponta {
    Aberta,
    /// Tampa reta com quina levemente quebrada.
    Plana,
    /// Meia esfera.
    Redonda,
}

/// Tubo ao longo de um caminho. `raio(t)` recebe 0..1. O veio (U) corre ao longo do caminho.
pub fn tubo(caminho: &[Vec3], raio: impl Fn(f32) -> f32, lados: usize, ponta: Ponta) -> Malha {
    let n = caminho.len();
    assert!(n >= 2, "tubo precisa de 2 pontos ou mais");
    let tang: Vec<Vec3> = (0..n).map(|k| (caminho[(k + 1).min(n - 1)] - caminho[k.saturating_sub(1)]).normalize_or(Vec3::Y)).collect();
    let mut lado = tang[0].any_orthonormal_vector();
    // Anéis: (centro, eixo, lado, raio, normal (para fora, no eixo), distância percorrida)
    let mut aneis: Vec<(Vec3, Vec3, Vec3, f32, Vec2, f32)> = vec![];
    let mut s = 0.0;
    for k in 0..n {
        if k > 0 {
            lado = Quat::from_rotation_arc(tang[k - 1], tang[k]) * lado;
            lado = (lado - tang[k] * lado.dot(tang[k])).normalize_or(tang[k].any_orthonormal_vector());
            s += caminho[k].distance(caminho[k - 1]);
        }
        let t = k as f32 / (n - 1) as f32;
        let (ta, tb) = ((k.max(1) - 1) as f32 / (n - 1) as f32, ((k + 1).min(n - 1)) as f32 / (n - 1) as f32);
        let ds = caminho[(k + 1).min(n - 1)].distance(caminho[k.saturating_sub(1)]).max(1e-6);
        let inc = -(raio(tb) - raio(ta)) / ds;
        aneis.push((caminho[k], tang[k], lado, raio(t).max(1e-4), Vec2::new(1.0, inc), s));
    }
    let (ini, fim) = (aneis[0], aneis[n - 1]);
    if ponta == Ponta::Redonda {
        let q = (lados / 4).max(2);
        let calota = |a: (Vec3, Vec3, Vec3, f32, Vec2, f32), sinal: f32| {
            (1..=q).map(move |k| {
                let f = FRAC_PI_2 * k as f32 / q as f32;
                let r = (a.3 * f.cos()).max(a.3 * 0.004);
                (a.0 + a.1 * sinal * a.3 * f.sin(), a.1, a.2, r, Vec2::new(f.cos(), sinal * f.sin()), a.5 + sinal * a.3 * f)
            })
        };
        let mut todos: Vec<_> = calota(ini, -1.0).collect();
        todos.reverse();
        todos.append(&mut aneis);
        todos.extend(calota(fim, 1.0));
        aneis = todos;
    }
    let vmed = aneis.iter().map(|a| a.3).fold(0.0, f32::max) * TAU;
    let mut m = Malha::nova();
    for &(c, eixo, l, r, nn, s) in &aneis {
        let outro = eixo.cross(l);
        for j in 0..=lados {
            let a = TAU * j as f32 / lados as f32;
            let d = l * a.cos() + outro * a.sin();
            m.v.push(Vert { p: c + d * r, n: (d * nn.x + eixo * nn.y).normalize_or(d), uv: Vec2::new(s, vmed * j as f32 / lados as f32), ..Default::default() });
        }
    }
    // Grade com U no caminho: linhas = anéis.
    let w = lados as u32 + 1;
    for k in 0..aneis.len() as u32 - 1 {
        for j in 0..lados as u32 {
            let a = k * w + j;
            m.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
        }
    }
    if ponta == Ponta::Plana {
        for (a, sinal) in [(ini, -1.0), (fim, 1.0)] {
            m.somar(tampa(a.0, a.1 * sinal, a.2, a.3, lados));
        }
    }
    m
}

/// Disco com quina quebrada fechando a ponta de um tubo.
fn tampa(c: Vec3, eixo: Vec3, lado: Vec3, r: f32, lados: usize) -> Malha {
    let b = (r * 0.12).min(0.03);
    let outro = eixo.cross(lado);
    let mut m = Malha::nova();
    for (raio, alt, inc) in [(r, 0.0, 0.6), (r - b, b * 0.6, 3.0), (r - b, b * 0.6, 1e3), (r * 0.5, b * 0.6, 1e3), (r * 0.01, b * 0.6, 1e3)] {
        for j in 0..=lados {
            let a = TAU * j as f32 / lados as f32;
            let d = lado * a.cos() + outro * a.sin();
            m.v.push(Vert { p: c + d * raio + eixo * alt, n: (d + eixo * inc).normalize(), uv: Vec2::new(a.cos(), a.sin()) * raio / (2.2 * r) + 0.5, ..Default::default() });
        }
    }
    let w = lados as u32 + 1;
    for k in [0u32, 2, 3] {
        for j in 0..lados as u32 {
            let a = k * w + j;
            m.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
        }
    }
    m
}

/// Bastão reto de ponta redonda entre dois pontos.
pub fn capsula(a: Vec3, b: Vec3, r: f32, lados: usize) -> Malha {
    tubo(&[a, b], |_| r, lados, Ponta::Redonda)
}

/// Disco virado para cima, com UV centrada para o material `Corte` (anéis da madeira).
pub fn disco(r: f32, lados: usize) -> Malha {
    let mut m = Malha::nova();
    for k in 0..4 {
        for j in 0..=lados {
            let d = Vec2::from_angle(-TAU * j as f32 / lados as f32) * (1.0 - k as f32 / 3.0).max(0.004);
            m.v.push(Vert { p: Vec3::new(d.x, 0.0, d.y) * r, n: Vec3::Y, uv: d * 0.45 + 0.5, ..Default::default() });
        }
    }
    let w = lados as u32 + 1;
    for k in 0..3u32 {
        for j in 0..lados as u32 {
            let a = k * w + j;
            m.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
        }
    }
    m
}

/// Peça de torno: gira o perfil (raio, altura) em volta de Y. O perfil vai de baixo para cima.
/// Cantos mais fechados que `vivo` graus continuam vivos.
pub fn torno(perfil: &[Vec2], lados: usize, vivo: f32) -> Malha {
    let seg: Vec<Vec2> = perfil.windows(2).map(|w| (w[1] - w[0]).normalize_or(Vec2::Y)).map(|d| Vec2::new(d.y, -d.x)).collect();
    let lim = vivo.to_radians().cos();
    let mut m = Malha::nova();
    let mut s = 0.0;
    let rm = perfil.iter().map(|p| p.x).fold(0.0, f32::max);
    for k in 0..seg.len() {
        let liga = |o: Option<&Vec2>| o.filter(|o| o.dot(seg[k]) >= lim).map_or(seg[k], |o| (*o + seg[k]).normalize_or(seg[k]));
        let na = liga(k.checked_sub(1).and_then(|j| seg.get(j)));
        let nb = liga(seg.get(k + 1));
        let base = m.v.len() as u32;
        let s1 = s + perfil[k].distance(perfil[k + 1]);
        for (p, n, u) in [(perfil[k], na, s), (perfil[k + 1], nb, s1)] {
            for j in 0..=lados {
                let (sn, cs) = (TAU * j as f32 / lados as f32).sin_cos();
                m.v.push(Vert { p: Vec3::new(p.x * cs, p.y, p.x * sn), n: Vec3::new(n.x * cs, n.y, n.x * sn), uv: Vec2::new(u, rm * TAU * j as f32 / lados as f32), ..Default::default() });
            }
        }
        s = s1;
        let w = lados as u32 + 1;
        for j in 0..lados as u32 {
            let a = base + j;
            for t in [[a, a + w + 1, a + 1], [a, a + w, a + w + 1]] {
                let q = t.map(|k| m.v[k as usize].p);
                if (q[1] - q[0]).cross(q[2] - q[0]).length_squared() > 1e-16 {
                    m.i.extend(t);
                }
            }
        }
    }
    m
}

/// Chapa recortada: contorno no plano XY (sentido anti-horário), espessura em Z, quinas arredondadas.
pub fn chapa(contorno: &[Vec2], furos: &[Vec<Vec2>], esp: f32, bisel: f32) -> Malha {
    let area = |p: &[Vec2]| (0..p.len()).map(|k| p[k].perp_dot(p[(k + 1) % p.len()])).sum::<f32>();
    let certo = |p: &[Vec2], anti: bool| -> Vec<Vec2> {
        let mut v = p.to_vec();
        if (area(p) > 0.0) != anti {
            v.reverse();
        }
        v
    };
    let fora = certo(contorno, true);
    let furos: Vec<Vec<Vec2>> = furos.iter().map(|f| certo(f, false)).collect();
    let h = esp * 0.5;
    let b = bisel.clamp(1e-4, h * 0.95);
    let nb = if b < 0.012 { 1 } else { 3 };
    // Normal para fora em cada ponto, com compensação de canto.
    let normais = |p: &[Vec2]| -> Vec<Vec2> {
        let l = p.len();
        (0..l)
            .map(|k| {
                let e = |a: Vec2, b: Vec2| {
                    let d = (b - a).normalize_or(Vec2::X);
                    Vec2::new(d.y, -d.x)
                };
                let (n0, n1) = (e(p[(k + l - 1) % l], p[k]), e(p[k], p[(k + 1) % l]));
                let m = (n0 + n1).normalize_or(n0);
                m / m.dot(n0).max(0.45)
            })
            .collect()
    };
    let mut m = Malha::nova();
    let mut aneis = vec![];
    for linha in std::iter::once(&fora).chain(furos.iter()) {
        let nn = normais(linha);
        let l = linha.len();
        // Perfil da borda: da frente (+Z) para trás.
        let mut perf = vec![];
        for k in 0..=nb {
            let a = FRAC_PI_2 * k as f32 / nb as f32;
            perf.push((b * (1.0 - a.sin()), h - b * (1.0 - a.cos()), Vec2::new(a.sin(), a.cos())));
        }
        for k in (0..=nb).rev() {
            let a = FRAC_PI_2 * k as f32 / nb as f32;
            perf.push((b * (1.0 - a.sin()), -h + b * (1.0 - a.cos()), Vec2::new(a.sin(), -a.cos())));
        }
        let mut s = 0.0;
        let base = m.v.len() as u32;
        for j in 0..=l {
            let k = j % l;
            if j > 0 {
                s += linha[k].distance(linha[j - 1]);
            }
            let mut t = 0.0;
            for (i, &(rec, z, nz)) in perf.iter().enumerate() {
                let p = linha[k] - nn[k] * rec;
                if i > 0 {
                    t += Vec2::new(rec, z).distance(Vec2::new(perf[i - 1].0, perf[i - 1].1));
                }
                let n2 = nn[k].normalize_or(Vec2::X);
                m.v.push(Vert { p: p.extend(z), n: Vec3::new(n2.x * nz.x, n2.y * nz.x, nz.y).normalize(), uv: Vec2::new(s, t), ..Default::default() });
            }
        }
        let w = perf.len() as u32;
        for j in 0..l as u32 {
            for i in 0..w - 1 {
                let a = base + j * w + i;
                m.i.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
        aneis.push(linha.iter().zip(&nn).map(|(p, n)| *p - *n * b).collect::<Vec<_>>());
    }
    let (pts, tri) = triangular(&aneis[0], &aneis[1..]);
    for z in [h, -h] {
        let base = m.v.len() as u32;
        m.v.extend(pts.iter().map(|p| Vert { p: p.extend(z), n: Vec3::Z * z.signum(), uv: *p, ..Default::default() }));
        for t in &tri {
            let t = t.map(|k| k as u32 + base);
            m.i.extend(if z > 0.0 { t } else { [t[0], t[2], t[1]] });
        }
    }
    m
}

/// Triangula um polígono com furos (corte de orelhas). Devolve os pontos e os triângulos.
pub fn triangular(fora: &[Vec2], furos: &[Vec<Vec2>]) -> (Vec<Vec2>, Vec<[usize; 3]>) {
    let mut pts: Vec<Vec2> = fora.to_vec();
    let mut laco: Vec<usize> = (0..pts.len()).collect();
    // Liga cada furo ao contorno por uma ponte, do mais à direita para o mais à esquerda.
    let mut ordem: Vec<&Vec<Vec2>> = furos.iter().collect();
    let dir = |f: &[Vec2]| f.iter().map(|p| p.x).fold(f32::MIN, f32::max);
    ordem.sort_by(|a, b| dir(b).total_cmp(&dir(a)));
    for f in ordem {
        let ini = (0..f.len()).max_by(|&a, &b| f[a].x.total_cmp(&f[b].x)).unwrap();
        let alvo = f[ini];
        let cruza = |a: Vec2, b: Vec2, c: Vec2, d: Vec2| {
            let o = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
            o(a, b, c) * o(a, b, d) < -1e-14 && o(c, d, a) * o(c, d, b) < -1e-14
        };
        let melhor = (0..laco.len())
            .filter(|&k| {
                let q = pts[laco[k]];
                (0..laco.len()).all(|e| !cruza(alvo, q, pts[laco[e]], pts[laco[(e + 1) % laco.len()]])) && (0..f.len()).all(|e| !cruza(alvo, q, f[e], f[(e + 1) % f.len()]))
            })
            .min_by(|&a, &b| pts[laco[a]].distance_squared(alvo).total_cmp(&pts[laco[b]].distance_squared(alvo)))
            .unwrap_or(0);
        let base = pts.len();
        pts.extend(f.iter().copied());
        let mut ponte: Vec<usize> = (0..=f.len()).map(|k| base + (ini + k) % f.len()).collect();
        ponte.push(laco[melhor]);
        laco.splice(melhor + 1..melhor + 1, ponte);
    }
    let mut tri = vec![];
    let mut giro = 0;
    let mut k = 0;
    while laco.len() > 3 {
        let l = laco.len();
        let (ia, ib, ic) = (laco[(k + l - 1) % l], laco[k % l], laco[(k + 1) % l]);
        let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
        let ar = (b - a).perp_dot(c - a);
        let livre = || {
            laco.iter().all(|&q| {
                let p = pts[q];
                if p == a || p == b || p == c {
                    return true;
                }
                !((b - a).perp_dot(p - a) > 0.0 && (c - b).perp_dot(p - b) > 0.0 && (a - c).perp_dot(p - c) > 0.0)
            })
        };
        // Depois de uma volta sem achar orelha, aceita a próxima convexa (contorno quase degenerado).
        if (ar > 1e-12 && livre()) || giro > 2 * l {
            if ar.abs() > 1e-12 {
                tri.push([ia, ib, ic]);
            }
            laco.remove(k % l);
            giro = 0;
            k = if k % l == 0 { laco.len() - 1 } else { k % l - 1 };
        } else {
            k = (k + 1) % l;
            giro += 1;
        }
    }
    if laco.len() == 3 {
        tri.push([laco[0], laco[1], laco[2]]);
    }
    (pts, tri)
}

/// Rosca. `r` = raio grande no plano XZ, `g` = grossura.
pub fn rosca(r: f32, g: f32, nr: usize, ng: usize) -> Malha {
    superficie(nr, ng, |u, v| {
        let (a, b) = (-u * TAU, v * TAU);
        Vec3::new((r + g * b.cos()) * a.cos(), g * b.sin(), (r + g * b.cos()) * a.sin())
    })
}

/// Cone de ponta arredondada, base em y = 0.
pub fn cone(r: f32, h: f32, lados: usize) -> Malha {
    let p = arredondar(&[Vec2::new(0.0, 0.0), Vec2::new(r, 0.0), Vec2::new(r * 0.04, h), Vec2::new(0.0, h)], r * 0.08, 3, false);
    torno(&p, lados, 50.0)
}

/// Cilindro em pé com quinas arredondadas, base em y = 0. O veio (U) corre na altura.
pub fn cilindro(r: f32, h: f32, bisel: f32, lados: usize) -> Malha {
    let p = arredondar(&[Vec2::ZERO, Vec2::new(r, 0.0), Vec2::new(r, h), Vec2::new(0.0, h)], bisel, 3, false);
    torno(&p, lados, 50.0)
}

/// Folha simples no plano XZ, com o cabo na origem e a ponta em +X.
/// `dobra` levanta as bordas (0..1); `queda` curva a ponta para baixo, em graus.
/// A UV vai de 0 a 1 na folha inteira, para as nervuras do material `Folha` caírem no lugar.
pub fn folha(comp: f32, larg: f32, dobra: f32, queda: f32, nu: usize) -> Malha {
    let k = queda.to_radians() / comp;
    let m = superficie(nu, 4, |u, v| {
        let w = larg * 0.5 * (PI * u.powf(0.75)).sin().max(0.0).powf(0.8);
        let lado = 1.0 - v * 2.0;
        let y = lado.abs() * w * dobra;
        let (s, c) = if k.abs() < 1e-5 { (u * comp, 0.0) } else { ((k * u * comp).sin() / k, (1.0 - (k * u * comp).cos()) / k) };
        Vec3::new(s, y - c, lado * w)
    });
    let mut k = 0;
    m.cada(|x| {
        x.uv = Vec2::new((k % (nu + 1)) as f32 / nu as f32, (k / (nu + 1)) as f32 / 4.0);
        k += 1;
    })
}

/// Orienta uma peça feita no plano XY (como `chapa`) para olhar na direção `n`, com o topo em `cima`.
pub fn olhar(n: Vec3, cima: Vec3) -> Quat {
    let z = n.normalize_or(Vec3::Z);
    let x = cima.cross(z).normalize_or(z.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn volume(m: &Malha) -> f32 {
        m.i.as_chunks::<3>().0.iter()
            .map(|t| {
                let [a, b, c] = [0, 1, 2].map(|k| m.v[t[k] as usize].p);
                a.dot(b.cross(c)) / 6.0
            })
            .sum()
    }
    /// Toda face tem de concordar com as normais dos próprios vértices.
    fn coerente(nome: &str, m: &Malha) {
        for t in m.i.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|k| m.v[t[k] as usize]);
            let n = (b.p - a.p).cross(c.p - a.p);
            if n.length() > 1e-7 {
                assert!(n.normalize().dot(a.n + b.n + c.n) > 0.0, "{nome}: face virada em {:?}", a.p);
            }
        }
        assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite() && v.uv.is_finite()), "{nome}: NaN");
    }

    #[test]
    fn volumes_e_orientacao() {
        let perto = |nome: &str, m: Malha, v: f32, tol: f32| {
            coerente(nome, &m);
            let q = volume(&m);
            assert!((q - v).abs() < v * tol, "{nome}: volume {q}, esperado {v}");
        };
        perto("esfera", esfera(1.0, 10), 4.0 / 3.0 * PI, 0.03);
        perto("caixa", caixa(2.0, 1.0, 0.5, 0.02), 1.0, 0.03);
        perto("capsula", capsula(Vec3::ZERO, Vec3::Y, 0.25, 24), PI * 0.0625 + 4.0 / 3.0 * PI * 0.015625, 0.03);
        perto("tubo plano", tubo(&[Vec3::ZERO, Vec3::X * 2.0], |_| 0.3, 32, Ponta::Plana), PI * 0.09 * 2.0, 0.05);
        perto("cilindro", cilindro(0.5, 1.0, 0.01, 40), PI * 0.25, 0.03);
        perto("rosca", rosca(1.0, 0.2, 40, 20), 2.0 * PI * PI * 0.04, 0.03);
        let quad = [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)];
        perto("chapa", chapa(&quad, &[], 0.2, 0.01), 0.8, 0.03);
        let furo = contorno(24, |_| 0.4);
        perto("chapa com 2 furos", chapa(&quad, &[furo.iter().map(|p| *p + Vec2::new(0.5, 0.0)).collect(), furo.iter().map(|p| *p - Vec2::new(0.5, 0.1)).collect()], 0.2, 0.01), 0.8 - 2.0 * 0.2 * PI * 0.16, 0.05);
        coerente("cone", &cone(0.5, 1.0, 20));
        coerente("disco", &disco(0.5, 20));
        coerente("folha", &folha(1.0, 0.4, 0.3, 40.0, 8));
    }

    #[test]
    fn deformar_e_refinar_mantem_a_forma() {
        let m = caixa(4.0, 0.2, 0.6, 0.02).refinar(0.2);
        assert!((volume(&m) - 0.48).abs() < 0.02);
        for t in m.i.as_chunks::<3>().0 {
            for e in 0..3 {
                assert!(m.v[t[e] as usize].p.distance(m.v[t[(e + 1) % 3] as usize].p) <= 0.2001);
            }
        }
        let d = m.dobrar(Vec3::X, Vec3::Y, 90.0).tremer(0.01, 2.0, 1);
        coerente("dobrada", &d);
        assert!((volume(&d) - 0.48).abs() < 0.05, "volume {}", volume(&d));
        // Dobrada em 90 graus, a ponta subiu mais ou menos 4 / (pi/2).
        assert!(d.limites().1.y > 2.3 && d.limites().1.y < 2.9, "{:?}", d.limites());
        coerente("espelhada", &esfera(0.5, 5).mover(1.0, 0.0, 0.0).espelhada_x());
    }
}
