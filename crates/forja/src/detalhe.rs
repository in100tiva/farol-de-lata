//! Detalhes de artesanato: costura, remendo, prego, tábua, tora, telha, musgo, corda, botão…
//! São eles que fazem a peça parecer construída à mão por alguém pequeno e sem régua.
use crate::barro::Barro;
use crate::cor;
use crate::formas::*;
use crate::malha::{Malha, Vert, juntar};
use crate::material::Mat;
use crate::ruido::*;
use glam::{Mat3, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

// ---------- linha e pano ----------

/// Um ponto de costura de `a` até `b`, com barriga para fora na direção `n`.
pub fn ponto(a: Vec3, b: Vec3, n: Vec3, r: f32) -> Malha {
    let alto = n * r * 1.4;
    tubo(&[a - n * r * 0.6, a.lerp(b, 0.25) + alto, a.lerp(b, 0.75) + alto, b - n * r * 0.6], |_| r, 5, Ponta::Redonda).mat(Mat::Corda)
}

/// Pespunte ao longo de um caminho sobre uma superfície. `normal` diz para onde é fora.
pub fn costura(caminho: &[Vec3], normal: impl Fn(Vec3) -> Vec3, passo: f32, r: f32, c: Vec3) -> Malha {
    let n = ((comprimento(caminho) / passo).round() as usize).max(1);
    let p = reamostrar(caminho, n * 4 + 1);
    juntar((0..n).map(|k| {
        let (a, b) = (p[k * 4 + 1], p[k * 4 + 3]);
        let (a, b) = (a.lerp(b, -0.12), b.lerp(a, -0.12));
        ponto(a, b, normal((a + b) * 0.5).normalize_or(Vec3::Y), r)
    }))
    .cor(c)
}

/// Remendo de pano no plano XY olhando para +Z, com pontos atravessando a borda.
/// Leve ao lugar com `girar(olhar(normal, cima))`, `mover_v` e, se a superfície for curva, `grudar_em`.
pub fn remendo(larg: f32, alt: f32, m: Mat, c: Vec3, linha: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let q: Vec<Vec2> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|&(x, y)| vec2(x * larg * d.entre(0.42, 0.54), y * alt * d.entre(0.42, 0.54))).collect();
    let borda = arredondar(&q, larg.min(alt) * 0.22, 4, true);
    let esp = larg.min(alt) * 0.09;
    let pano = chapa(&borda, &[], esp, esp * 0.45).refinar(larg.min(alt) * 0.3).tremer(esp * 0.35, 3.0 / larg, semente as u32).pintar(m, c);
    let mut volta: Vec<Vec3> = borda.iter().map(|p| p.extend(esp * 0.5)).collect();
    volta.push(volta[0]);
    let n = ((comprimento(&volta) / (larg.min(alt) * 0.24)).round() as usize).max(6);
    let p = reamostrar(&volta, n + 1);
    let r = larg.min(alt) * 0.022;
    let linhas = juntar((0..n).map(|k| {
        let fora = p[k].truncate().normalize_or(Vec2::X).rotate(Vec2::from_angle(d.mm(0.25))).extend(0.0);
        let c = larg.min(alt) * d.entre(0.10, 0.15);
        ponto(p[k] - fora * c, p[k] + fora * c * 0.9 - Vec3::Z * esp, Vec3::Z, r)
    }))
    .cor(linha);
    pano.com(linhas)
}

/// Corda de três pernas torcidas.
pub fn corda(caminho: &[Vec3], r: f32, c: Vec3) -> Malha {
    let l = comprimento(caminho);
    let n = ((l / (r * 1.6)) as usize).clamp(6, 400);
    let p = reamostrar(caminho, n + 1);
    let voltas = l / (r * 7.0);
    let mut lado = (p[1] - p[0]).any_orthonormal_vector();
    let mut eixos = vec![];
    for k in 0..=n {
        let t = (p[(k + 1).min(n)] - p[k.saturating_sub(1)]).normalize_or(Vec3::Y);
        lado = (lado - t * lado.dot(t)).normalize_or(t.any_orthonormal_vector());
        eixos.push((lado, t.cross(lado)));
    }
    juntar((0..3).map(|f| {
        let q: Vec<Vec3> = (0..=n)
            .map(|k| {
                let a = TAU * (f as f32 / 3.0 + voltas * k as f32 / n as f32);
                p[k] + (eixos[k].0 * a.cos() + eixos[k].1 * a.sin()) * r * 0.5
            })
            .collect();
        tubo(&q, |_| r * 0.58, 6, Ponta::Redonda)
    }))
    .pintar(Mat::Corda, c)
}

/// Amarração: `voltas` anéis de corda em volta de um eixo Y de raio `r`.
pub fn amarracao(r: f32, voltas: usize, g: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    juntar((0..voltas).map(|k| {
        let (ix, iz) = (d.mm(0.12), d.mm(0.12));
        let y = (k as f32 - (voltas - 1) as f32 * 0.5) * g * 1.8;
        let p: Vec<Vec3> = circulo(r + g * 0.6, 20).iter().map(|q| vec3(q.x, y + q.x * ix + q.z * iz, q.z)).collect();
        tubo(&p, |_| g, 6, Ponta::Aberta)
    }))
    .pintar(Mat::Corda, c)
}

/// Laço de fita ou cadarço, no plano XY olhando para +Z. `t` é a largura total.
pub fn laco(t: f32, c: Vec3, m: Mat) -> Malha {
    let alca = |s: f32| {
        let p: Vec<Vec3> = [(0.0, 0.0, 0.0), (0.28, 0.20, 0.05), (0.50, 0.16, 0.08), (0.46, -0.06, 0.09), (0.22, -0.06, 0.06), (0.0, 0.0, 0.02)].iter().map(|&(x, y, z)| vec3(x * s, y, z) * t).collect();
        tubo(&curva(&p, 18), |_| t * 0.045, 6, Ponta::Redonda)
    };
    let pontas = [(-0.16, -0.42), (0.2, -0.36)].map(|(x, y)| tubo(&curva(&[Vec3::ZERO, vec3(x * 0.4, y * 0.6, 0.05) * t, vec3(x, y, 0.03) * t], 9), |_| t * 0.04, 6, Ponta::Redonda));
    juntar([alca(1.0), alca(-1.0), elipsoide(t * 0.08, t * 0.07, t * 0.07, 4).mover(0.0, 0.0, t * 0.03)]).com(juntar(pontas)).pintar(m, c)
}

/// Fivela quadrada no plano XY olhando para +Z.
pub fn fivela(larg: f32, alt: f32, c: Vec3) -> Malha {
    let g = larg.min(alt) * 0.13;
    let (x, y) = (larg * 0.5, alt * 0.5);
    let fora = arredondar(&[vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x, y)], g * 1.4, 3, true);
    let dentro = arredondar(&[vec2(-x + g, -y + g), vec2(x - g, -y + g), vec2(x - g, y - g), vec2(-x + g, y - g)], g * 0.7, 2, true);
    chapa(&fora, &[dentro], g * 0.9, g * 0.35).com(capsula(vec3(-x + g * 0.5, 0.0, g * 0.45), vec3(x - g * 0.6, 0.0, g * 0.5), g * 0.32, 6)).pintar(Mat::Metal, c)
}

// ---------- miudezas ----------

/// Cabeça de prego olhando para +Y.
pub fn prego(r: f32) -> Malha {
    torno(&[vec2(r, -r * 0.4), vec2(r, r * 0.15), vec2(r * 0.7, r * 0.45), vec2(0.0, r * 0.55)], 9, 60.0).pintar(Mat::Ferrugem, cor::FERRO)
}

/// Botão de roupa no plano XY olhando para +Z.
pub fn botao(r: f32, furos: usize, c: Vec3) -> Malha {
    let f: Vec<Vec<Vec2>> = (0..furos)
        .map(|k| {
            let q = Vec2::from_angle(TAU * (k as f32 + 0.5) / furos as f32) * r * 0.26;
            contorno(12, |_| r * 0.11).iter().map(|p| *p + q).collect()
        })
        .collect();
    let disco = chapa(&contorno(36, |_| r), &f, r * 0.2, r * 0.07);
    let aro = rosca(r * 0.86, r * 0.1, 36, 8).girar_x(90.0).mover(0.0, 0.0, r * 0.1);
    disco.com(aro).pintar(Mat::Louca, c)
}

/// Engrenagem no plano XY olhando para +Z.
pub fn engrenagem(r: f32, dentes: usize, esp: f32, c: Vec3) -> Malha {
    let passo = TAU / dentes as f32;
    let mut p = vec![];
    for k in 0..dentes {
        let a = passo * k as f32;
        for (da, q) in [(0.0, 0.80), (0.12, 0.82), (0.20, 1.0), (0.48, 1.0), (0.56, 0.82), (0.8, 0.80)] {
            p.push(Vec2::from_angle(a + passo * da) * r * q);
        }
    }
    let raios = 4;
    let mut furos = vec![contorno(18, |_| r * 0.14)];
    for k in 0..raios {
        let q = Vec2::from_angle(TAU * k as f32 / raios as f32) * r * 0.46;
        furos.push(contorno(14, |_| r * 0.15).iter().map(|v| *v + q).collect());
    }
    chapa(&p, &furos, esp, esp * 0.22).com(rosca(r * 0.2, esp * 0.22, 20, 6).girar_x(90.0).mover(0.0, 0.0, esp * 0.5)).pintar(Mat::Metal, c)
}

// ---------- madeira ----------

/// Tábua torta deitada em X, espessura em Y. Pontas com anéis, quinas gastas, leve empeno.
pub fn tabua(comp: f32, larg: f32, esp: f32, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let c = cor::variar(c, &mut d, 0.10);
    let (e, w) = (d.mm(0.02) * comp, d.mm(4.0));
    let corte = [d.mm(0.25), d.mm(0.25)];
    let m = caixa(comp, esp, larg, esp.min(larg) * 0.16).refinar(larg.max(comp * 0.09).min(comp * 0.34));
    m.cada(|v| {
        // A ponta mostra os anéis; a quina fica mais clara, de tanto roçar.
        if v.n.x.abs() > 0.9 {
            v.mat = Mat::Corte;
            v.uv = vec2(v.p.z / larg, v.p.y / larg) * 0.7 + 0.5;
            v.cor = c * 1.12;
        } else {
            v.mat = Mat::Madeira;
            let gasto = 1.0 - v.n.abs().max_element();
            v.cor = c * (1.0 + gasto * 0.55);
        }
    })
    .cada({
        let o = vec2(d.f() * 9.0, d.f() * 9.0);
        move |v| {
            if v.mat == Mat::Madeira {
                v.uv += o;
            }
        }
    })
    .deformar(|p| {
        let t = p.x / comp;
        let ponta = degrau(0.40, 0.5, t.abs());
        let z = p.z + ruido3(vec3(p.x * 1.3, p.z.signum() * 4.0, 0.3), s) * larg * 0.07;
        let x = p.x + ponta * (corte[usize::from(t > 0.0)] * p.z + ruido3(vec3(p.z * 5.0 / larg, 3.0, 0.7), s ^ 9) * larg * 0.10);
        vec3(x, p.y + e * 4.0 * (t * t - 0.08), z)
    })
    .torcer(Vec3::X, w)
}

/// Tora de `a` até `b`, com casca, topo serrado, nós e um toco de galho.
pub fn tora(a: Vec3, b: Vec3, r: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let s = semente as u32;
    let dir = (b - a).normalize_or(Vec3::Y);
    let l = a.distance(b);
    let n = ((l / (r * 1.4)) as usize).clamp(3, 24);
    let torto = r * 0.25;
    let p: Vec<Vec3> = (0..=n).map(|k| vec3(0.0, l * k as f32 / n as f32, 0.0)).map(|q| q + ruido_vec(q * 0.7 / r.max(0.05), s) * torto * vec3(1.0, 0.0, 1.0)).collect();
    let lados = if r > 0.15 { 16 } else { 10 };
    let casca = tubo(&p, |t| r * (1.0 + ruido3(vec3(t * l * 1.5 / r, 1.0, 2.0), s) * 0.10), lados, Ponta::Aberta)
        .deformar(|q| {
            let e = vec3(q.x, 0.0, q.z).normalize_or_zero();
            q + e * (ruido3(vec3(q.x / r * 1.6, q.y * 0.6 / r, q.z / r * 1.6), s ^ 5) * r * 0.10)
        })
        .pintar(Mat::Casca, cor::variar(cor::CASCA, &mut d, 0.12));
    let topo = |q: Vec3, sinal: f32| {
        let t = disco(r * 0.99, lados).pintar(Mat::Corte, cor::variar(cor::MADEIRA_CLARA, &mut Dado::novo(semente ^ 3), 0.08));
        let t = if sinal < 0.0 { t.girar_x(180.0) } else { t };
        t.mover_v(q + Vec3::Y * sinal * 0.002)
    };
    let mut m = casca.com(topo(p[0], -1.0)).com(topo(p[n], 1.0));
    if d.chance(0.6) {
        let (g, h) = (d.f() * TAU, l * d.entre(0.25, 0.75));
        let fora = vec3(g.cos(), 0.35, g.sin()).normalize();
        let o = vec3(0.0, h, 0.0) + fora * r * 0.7;
        m.somar(tubo(&[o, o + fora * r * 0.9], |t| r * 0.28 * (1.0 - t * 0.25), 8, Ponta::Plana).pintar(Mat::Casca, cor::CASCA));
    }
    m.apontar_y(dir).mover_v(a)
}

/// Galho que afina ao longo dos pontos, com brotos secos.
pub fn galho(pts: &[Vec3], r0: f32, r1: f32, brotos: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let l = comprimento(pts);
    let p = curva(pts, ((l / (r0 * 2.2)) as usize).clamp(6, 40));
    let raio = |t: f32| (r0 + (r1 - r0) * t) * (1.0 + ruido3(vec3(t * l * 2.0 / r0.max(0.03), 0.5, 0.5), semente as u32) * 0.14);
    let lados = if r0 > 0.2 { 14 } else { 8 };
    let mut m = tubo(&p, raio, lados, Ponta::Redonda);
    for _ in 0..brotos {
        let t = d.entre(0.2, 0.9);
        let k = (t * (p.len() - 2) as f32) as usize;
        let eixo = (p[k + 1] - p[k]).normalize_or(Vec3::Y);
        let fora = (Quat::from_axis_angle(eixo, d.f() * TAU) * eixo.any_orthonormal_vector() + eixo * 0.6).normalize();
        let r = raio(t) * d.entre(0.35, 0.55);
        let c = r * d.entre(3.0, 7.0);
        m.somar(tubo(&curva(&[p[k], p[k] + fora * c * 0.5, p[k] + (fora + Vec3::Y * 0.3) * c], 5), |t| r * (1.0 - t * 0.55), 6, Ponta::Redonda));
    }
    m.pintar(Mat::Casca, cor::variar(cor::CASCA, &mut d, 0.12))
}

/// Escada de gravetos amarrados, em pé no plano XY, base em y = 0.
pub fn escada(alt: f32, larg: f32, degraus: usize, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = larg * 0.055;
    let mut m = Malha::nova();
    for s in [-1.0, 1.0] {
        let x = s * larg * 0.5;
        m.somar(galho(&[vec3(x * 1.08, 0.0, 0.0), vec3(x + d.mm(r), alt * 0.5, d.mm(r)), vec3(x * 0.92, alt, 0.0)], r * 1.15, r * 0.9, 0, semente + (s as i64 + 2) as u64));
    }
    for k in 0..degraus {
        let y = alt * (k as f32 + 0.7) / (degraus as f32 + 0.35) + d.mm(r);
        let i = d.mm(r * 1.2);
        m.somar(galho(&[vec3(-larg * 0.6, y - i, r * 0.9), vec3(larg * 0.6, y + i, r * 0.9)], r * 0.9, r * 0.8, 0, semente + 10 + k as u64).cor(cor::variar(cor::MADEIRA, &mut d, 0.15)));
        for s in [-1.0, 1.0] {
            m.somar(amarracao(r * 1.25, 2, r * 0.32, cor::LINHO, semente + k as u64).girar_x(35.0).mover(s * larg * 0.505, y + s * i, r * 0.45));
        }
    }
    m
}

// ---------- telhado ----------

/// Cobre uma superfície com telhas arredondadas em fileiras. `f(u, v)`: u dá a volta, v desce da
/// cumeeira (0) até o beiral (1). `telha(cor, semente)` é a peça deitada no XZ, ponta em +Z.
pub fn escamas(f: impl Fn(f32, f32) -> Vec3, fileiras: usize, larg: f32, cores: &[Vec3], semente: u64, telha: impl Fn(Vec3, u64) -> Malha) -> Malha {
    let mut d = Dado::novo(semente);
    let mut m = Malha::nova();
    for j in (0..fileiras).rev() {
        let v = (j as f32 + 0.45) / fileiras as f32;
        let linha: Vec<Vec3> = (0..=64).map(|k| f(k as f32 / 64.0, v)).collect();
        let n = (comprimento(&linha) / larg).round().max(1.0) as usize;
        for i in 0..n {
            let u = ((i as f32 + 0.5 * (j % 2) as f32 + d.mm(0.12)) / n as f32).rem_euclid(1.0);
            let p = f(u, v);
            let desce = (f(u, (v + 0.02).min(1.0)) - f(u, (v - 0.02).max(0.0))).normalize_or(Vec3::Z);
            let lado = f((u + 0.01).min(1.0), v) - f((u - 0.01).max(0.0), v);
            let n = desce.cross(lado).normalize_or(Vec3::Y);
            let n = if n.y < 0.0 { -n } else { n };
            let q = Quat::from_mat3(&Mat3::from_cols(n.cross(desce).normalize_or(Vec3::X), n, desce));
            let c = cor::variar(*d.escolhe(cores), &mut d, 0.14);
            let t = telha(c, semente + (j * 100 + i) as u64).girar_y(d.mm(7.0)).girar_x(-d.entre(4.0, 13.0));
            m.somar(t.girar(q).mover_v(p + n * larg * 0.05));
        }
    }
    m
}

/// Telha de escama (barro, casca ou couro): ponta redonda em +Z.
pub fn telha(larg: f32, comp: f32, esp: f32, m: Mat, c: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let (w, a) = (larg * 0.5 * d.entre(0.92, 1.1), d.mm(0.08));
    let mut p = vec![vec2(-w * 0.86, -comp * 0.5), vec2(w * 0.86, -comp * 0.5)];
    for k in 0..=10 {
        let t = PI * k as f32 / 10.0;
        p.push(vec2(t.cos() * w * (1.0 + a), comp * 0.12 + t.sin() * comp * d.entre(0.36, 0.40)));
    }
    chapa(&p, &[], esp, esp * 0.42)
        .girar_x(90.0)
        .refinar(larg * 0.4)
        .dobrar(Vec3::X, Vec3::Y, d.entre(-26.0, -10.0))
        .tremer(esp * 0.25, 2.0 / larg, semente as u32)
        .pintar(m, c)
        .tingir(|v| Vec3::splat(0.8 + 0.3 * degrau(-comp * 0.5, comp * 0.5, v.p.z)))
}

// ---------- natureza ----------

/// Pedra rolada com lados lascados, apoiada em y = 0 e um pouco enterrada.
pub fn pedra(tam: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let mut b = Barro::novo();
    let r = tam * 0.5;
    b.elipsoide(Vec3::ZERO, r).cor(cor::variar(cor::PEDRA, &mut d, 0.14));
    for _ in 0..7 {
        let n = d.vec3(1.0).normalize_or(Vec3::Y);
        let m = r.min_element();
        // Plano que lasca um lado.
        let longe = (n * r).length() * d.entre(0.72, 0.92);
        b.livre(n * (longe + m), m * 6.0, move |p| -p.dot(n) - m).fundir(m * 0.18).cavar();
    }
    b.amassar(r.min_element() * 0.10, 1.4 / r.min_element(), semente as u32);
    let c = (tam.min_element() * 0.09).clamp(0.012, 0.12);
    let m = b.esculpir(c).mat(Mat::Pedra);
    let alvo = m.triangulos() / 3;
    m.simplificar(alvo, c * 0.5).tingir(|v| Vec3::splat(0.82 + 0.25 * v.n.y.max(0.0))).assentar().mover(0.0, -tam.y * 0.08, 0.0)
}

/// Cogumelo em pé. `aba` 0 = chapéu fechado, 1 = aberto.
pub fn cogumelo(alt: f32, r: f32, aba: f32, c: Vec3, pintas: bool, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let torto = vec3(d.mm(0.12), 0.0, d.mm(0.12)) * alt;
    let hc = r * (1.05 - aba * 0.45);
    let base = alt - hc * 0.55;
    let pe = tubo(&curva(&[Vec3::ZERO, torto * 0.7 + Vec3::Y * base * 0.5, torto + Vec3::Y * (base + hc * 0.2)], 9), |t| r * (0.30 - 0.10 * t + 0.10 * (1.0 - t).powi(4)), 12, Ponta::Redonda).pintar(Mat::Cogumelo, cor::CREME);
    // Chapéu: cúpula por cima, lamelas por baixo.
    let perfil = [vec2(r * 0.16, base + hc * 0.10), vec2(r * 0.70, base - hc * 0.02), vec2(r * 0.96, base - hc * 0.08), vec2(r, base + hc * 0.06), vec2(r * 0.90, base + hc * 0.36), vec2(r * 0.62, base + hc * 0.72), vec2(r * 0.30, base + hc * 0.93), vec2(0.0, base + hc)];
    let chapeu = torno(&arredondar(&perfil, r * 0.18, 2, false), 24, 80.0).pintar(Mat::Cogumelo, c).cada(|v| {
        if v.n.y < -0.35 {
            v.cor = cor::CREME * 0.8;
            v.mat = Mat::Barba;
        }
    });
    let mut topo = chapeu;
    if pintas {
        for k in 0..9 {
            let a = k as f32 * 2.4 + d.f();
            let t = 0.15 + 0.75 * (k as f32 / 9.0).sqrt();
            let n = vec3(a.cos() * t, (1.05 - t * t).max(0.05).sqrt(), a.sin() * t).normalize();
            let p = vec3(n.x * r * 0.97, base + hc * 0.06 + n.y * hc * 0.93, n.z * r * 0.97);
            topo.somar(elipsoide(r * d.entre(0.08, 0.15), r * 0.035, r * d.entre(0.08, 0.15), 3).apontar_y(n).mover_v(p).pintar(Mat::Barro, cor::hex(0xF1E8D2)));
        }
    }
    pe.com(topo.deformar(|p| p + ruido_vec(p * 1.3 / r, semente as u32) * r * 0.06).girar_z(d.mm(9.0)).girar_x(d.mm(9.0)).mover_v(torto))
}

/// Espalha cópias sobre uma malha. `aceita(ponto, normal)` filtra onde pode; `f` recebe o ponto, a
/// normal e o dado, e devolve a peça já no lugar.
pub fn espalhar(alvo: &Malha, n: usize, semente: u64, aceita: impl Fn(Vec3, Vec3) -> bool, f: impl Fn(Vec3, Vec3, &mut Dado) -> Malha) -> Malha {
    let mut d = Dado::novo(semente);
    let mut soma = 0.0;
    let ac: Vec<f32> = alvo
        .i
        .as_chunks::<3>().0.iter()
        .map(|t| {
            let [a, b, c] = [0, 1, 2].map(|k| alvo.v[t[k] as usize].p);
            soma += (b - a).cross(c - a).length();
            soma
        })
        .collect();
    let mut m = Malha::nova();
    let (mut feitos, mut tentativas) = (0, 0);
    while feitos < n && tentativas < n * 40 && soma > 0.0 {
        tentativas += 1;
        let q = d.f() * soma;
        let k = ac.partition_point(|&a| a < q).min(ac.len() - 1);
        let (mut u, mut v) = (d.f(), d.f());
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        let [a, b, c] = [0, 1, 2].map(|e| alvo.v[alvo.i[k * 3 + e] as usize]);
        let w = 1.0 - u - v;
        let (p, nn) = (a.p * w + b.p * u + c.p * v, (a.n * w + b.n * u + c.n * v).normalize_or(Vec3::Y));
        if aceita(p, nn) {
            m.somar(f(p, nn, &mut d));
            feitos += 1;
        }
    }
    m
}

/// Musgo rente em `n` manchas de raio perto de `tam`, só onde a peça olha para cima. Copia a pele da peça,
/// estufa o meio e afunda a borda, que some numa linha irregular. Bola de musgo pousada em cima vira alface.
pub fn musgo_em(alvo: &Malha, n: usize, tam: f32, semente: u64, aceita: impl Fn(Vec3, Vec3) -> bool) -> Malha {
    let s = semente as u32;
    // O meio de cada mancha, com o raio em `uv.x`.
    let meio = |p: Vec3, n: Vec3, d: &mut Dado| Malha { v: vec![Vert { p, n, uv: Vec2::X * tam * d.entre(0.7, 1.4), ..Default::default() }], i: vec![] };
    let meios = espalhar(alvo, n, semente, |p, q| q.y > 0.35 && aceita(p, q), meio).v;
    // Quanto falta para a borda da mancha mais perto: positivo dentro dela.
    let dentro = |p: Vec3, n: Vec3| meios.iter().filter(|m| m.n.dot(n) > 0.2).map(|m| m.uv.x * (1.0 + 0.55 * ruido3(p * 1.5 / tam, s)) - m.p.distance(p)).fold(-1.0, f32::max);
    let so = |m: Malha, vale: &dyn Fn([Vert; 3]) -> bool| {
        let i = m.i.as_chunks::<3>().0.iter().filter(|t| vale([0, 1, 2].map(|k| m.v[t[k] as usize]))).flatten().copied().collect();
        Malha { i, ..m }.compactar()
    };
    let perto = so(alvo.clone(), &|t| {
        let c = (t[0].p + t[1].p + t[2].p) / 3.0;
        dentro(c, t[0].n) > -t.iter().map(|v| v.p.distance(c)).fold(0.0, f32::max)
    });
    let pele = so(perto.refinar(tam * 0.5), &|t| t.iter().any(|v| dentro(v.p, v.n) > 0.0)).normais(180.0);
    pele.cada(|v| {
        let e = dentro(v.p, v.n);
        let fofo = degrau(-tam * 0.2, tam * 0.45, e) * (0.7 + 0.6 * ruido3(v.p * 2.6 / tam, s + 1));
        v.cor = verde_musgo(v.p, degrau(tam * 0.35, 0.0, e)) * (0.60 + 0.38 * fofo);
        v.p += v.n * if e > 0.0 { tam * 0.36 * fofo } else { e.max(-0.02) };
        (v.mat, v.tri) = (Mat::Musgo, true);
    })
    .normais(180.0)
}

/// Verde fechado, com manchas secas e a beirada queimada de sol. `beira` vai de 0 a 1 na borda.
pub fn verde_musgo(p: Vec3, beira: f32) -> Vec3 {
    let tom = 0.62 + 0.20 * ruido3(p * 1.7, 12) + 0.14 * ruido3(p * 5.0, 13);
    let seco = degrau(0.10, 0.50, ruido3(p * 1.1, 14)) * 0.5 + beira * 0.35;
    // O verde puro da Forja acende no sol, no meio de uma relva cor de oliva.
    cor::MUSGO.lerp(cor::hex(0x7A6A34), seco.min(0.8)) * vec3(0.86, 0.72, 0.84) * tom
}

// ---------- casa ----------

/// Janela redonda no plano XY olhando para +Z: aro, cruzeta e vidro que acende.
pub fn janela(r: f32, aro: Vec3, semente: u64) -> Malha {
    let s = semente as u32;
    let moldura = rosca(r, r * 0.17, 32, 10).girar_x(90.0).escalar(1.0, 1.0, 0.8).pintar(Mat::Madeira, aro).tremer(r * 0.03, 2.0 / r, s);
    let vidro = chapa(&contorno(28, |_| r * 0.98), &[], r * 0.06, r * 0.02).pintar(Mat::Cera, cor::LUZ_QUENTE).brilhar(1.0);
    let barra = |g: f32| tabua(r * 1.95, r * 0.13, r * 0.12, aro, semente + g as u64).girar_x(90.0).girar_z(g);
    juntar([moldura, vidro.mover(0.0, 0.0, -r * 0.02), barra(2.0).mover(0.0, 0.0, r * 0.05), barra(91.0).mover(0.0, 0.0, r * 0.06)])
}

/// Porta em arco no plano XY olhando para +Z, soleira em y = 0. Tábuas, moldura, dobradiças, argola.
pub fn porta(larg: f32, alt: f32, c: Vec3, moldura: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let reto = alt - larg * 0.5;
    let topo = |x: f32| reto + (larg * larg * 0.25 - x * x).max(0.0).sqrt();
    let n = 5;
    let w = larg / n as f32;
    let mut m = Malha::nova();
    for k in 0..n {
        let x = (k as f32 + 0.5) * w - larg * 0.5;
        let (h0, h1) = (topo(x - w * 0.5), topo(x + w * 0.5));
        let h = h0.max(h1);
        let t = tabua(h, w * 0.95, larg * 0.09, c, semente + 7 * k as u64).girar_x(90.0).girar_z(90.0).mover(x, h * 0.5, 0.0);
        // Encolhe cada tábua na medida do arco, para o topo acompanhar a curva.
        let arco = |x: f32| topo(x.clamp(-larg * 0.5, larg * 0.5)) / h;
        m.somar(t.deformar(|p| vec3(p.x, p.y * arco(p.x), p.z)).cada(|v| if v.mat == Mat::Madeira { v.mat = Mat::MadeiraPintada }));
    }
    let mut arco = vec![vec3(-larg * 0.56, 0.0, 0.0), vec3(-larg * 0.57, reto * 0.5, 0.0)];
    arco.extend((0..=8).map(|k| PI - PI * k as f32 / 8.0).map(|a| vec3(a.cos() * larg * 0.57, reto + a.sin() * larg * 0.57, 0.0)));
    arco.extend([vec3(larg * 0.57, reto * 0.5, 0.0), vec3(larg * 0.56, 0.0, 0.0)]);
    let g = larg * 0.085;
    m.somar(tubo(&curva(&arco, 40), |_| g, 8, Ponta::Plana).escalar(1.0, 1.0, 1.25).pintar(Mat::Madeira, moldura).tremer(g * 0.25, 2.5 / larg, semente as u32));
    for y in [reto * 0.28, reto * 0.86] {
        m.somar(capsula(vec3(-larg * 0.47, y, larg * 0.065), vec3(larg * 0.08, y + d.mm(0.02), larg * 0.065), larg * 0.022, 6).pintar(Mat::Ferrugem, cor::FERRO));
        m.somar(esfera(larg * 0.035, 3).mover(larg * 0.10, y, larg * 0.065).pintar(Mat::Ferrugem, cor::FERRO));
    }
    m.somar(rosca(larg * 0.07, larg * 0.017, 18, 6).girar_x(80.0).mover(larg * 0.30, reto * 0.58, larg * 0.085).pintar(Mat::Metal, cor::LATAO));
    m.somar(esfera(larg * 0.035, 3).mover(larg * 0.30, reto * 0.58 + larg * 0.07, larg * 0.07).pintar(Mat::Metal, cor::LATAO));
    m
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Toda peça pronta tem de passar na inspeção: sem buraco, sem avesso, sem parte solta.
    #[test]
    fn pecas_passam_na_inspecao() {
        let telhado = |u: f32, v: f32| {
            let a = -u * TAU;
            vec3(a.cos() * (0.1 + v), 1.0 - v * 0.8, a.sin() * (0.1 + v))
        };
        let lista: Vec<(&str, Malha)> = vec![
            ("costura", costura(&[Vec3::ZERO, Vec3::X], |_| Vec3::Y, 0.1, 0.01, cor::LINHA)),
            ("remendo", remendo(0.3, 0.25, Mat::Linho, cor::LINHO, cor::LINHA, 1)),
            ("corda", corda(&pendurada(Vec3::ZERO, vec3(2.0, 0.0, 0.0), 0.3, 20), 0.03, cor::LINHO)),
            ("laco", laco(0.3, cor::PANO_VERMELHO, Mat::Feltro)),
            ("fivela", fivela(0.2, 0.16, cor::LATAO)),
            ("prego", prego(0.03)),
            ("botao", botao(0.3, 4, cor::PETROLEO)),
            ("engrenagem", engrenagem(0.5, 12, 0.08, cor::LATAO)),
            ("tabua", tabua(2.0, 0.3, 0.06, cor::MADEIRA, 3)),
            ("tora", tora(Vec3::ZERO, vec3(2.0, 0.3, 0.0), 0.2, 4)),
            ("galho", galho(&[Vec3::ZERO, vec3(0.3, 1.0, 0.0), vec3(0.2, 2.0, 0.3)], 0.1, 0.04, 4, 5)),
            ("escada", escada(2.0, 0.5, 6, 6)),
            ("telhado", escamas(telhado, 4, 0.4, &[cor::FERRUGEM], 7, |c, s| telha(0.42, 0.5, 0.04, Mat::Barro, c, s))),
            ("pedra", pedra(vec3(0.6, 0.4, 0.5), 8)),
            ("cogumelo", cogumelo(0.6, 0.3, 0.7, cor::TELHA, true, 9)),
            ("janela", janela(0.3, cor::MADEIRA_CLARA, 10)),
            ("porta", porta(0.9, 1.6, cor::PETROLEO, cor::MADEIRA, 11)),
            ("musgo", esfera(1.0, 8).com(musgo_em(&esfera(1.0, 8), 20, 0.15, 12, |_, _| true))),
        ];
        for (nome, m) in lista {
            let r = m.inspecionar(0.4);
            assert!(r.problemas().is_empty(), "{nome}: {:?}", r.problemas());
            assert!(r.triangulos < 40_000, "{nome}: {} triângulos", r.triangulos);
            println!("{nome:<12} {:>6} tri", r.triangulos);
        }
    }
}
