//! A letra de lata: caixa rasa de beira enrolada, com um fio de lata nua na quina, a chapa pintada no fundo e as
//! lampadinhas em fila no meio do traço. Por trás, lata sem tinta e as garras que abraçam o trilho.
use crate::fila::fila;
use crate::letras::{Letra, Pedaco};
use forja::prelude::*;

pub const NUA: Vec3 = cor::hex(0xCBD3D6);
pub const LATAO: Vec3 = cor::hex(0xE3AE48);
/// Raio do trilho que passa atrás das letras, e a distância do meio dele até as costas delas: é a folga do balanço.
pub const TRILHO: f32 = 0.055;
pub const RECUO: f32 = 0.17;

/// As tintas de uma letra: a chapa do fundo, longe e perto de uma lâmpada acesa, a beira enrolada, o lado da caixa e o vidro.
pub struct Tinta {
    pub chapa: Vec3,
    pub poca: Vec3,
    pub beira: Vec3,
    pub lado: Vec3,
    pub vidro: Vec3,
}

/// O que o tempo fez com a letra.
#[derive(Clone, Copy, Default)]
pub struct Azar {
    pub torta: bool,
    pub amassada: bool,
    pub queimada: bool,
}

/// Linha paralela ao contorno, `e` para dentro da lata, com os mesmos pontos. Curva mais fechada que `e` se junta num só.
fn recuar(l: &[Vec2], e: f32) -> Vec<Vec2> {
    let n = l.len();
    let retas: Vec<(Vec2, Vec2)> = (0..n).map(|k| (l[k], (l[(k + 1) % n] - l[k]).normalize_or(Vec2::X))).map(|(p, d)| (p + d.perp() * e, d)).collect();
    let mut some = vec![false; n];
    loop {
        // Cada ponto é o cruzamento da última reta que ficou antes dele com a primeira que ficou depois.
        let cruza = |k: usize| {
            let (a, da) = (1..=n).map(|j| (k + n - j) % n).find(|j| !some[*j]).map_or(retas[k], |j| retas[j]);
            let (b, db) = (0..n).map(|j| (k + j) % n).find(|j| !some[*j]).map_or(retas[k], |j| retas[j]);
            let c = da.perp_dot(db);
            let q = if c.abs() > 0.15 { a + da * ((b - a).perp_dot(db) / c) } else { (a + da * (l[k] - a).dot(da) + b + db * (l[k] - b).dot(db)) * 0.5 };
            l[k] + (q - l[k]).clamp_length_max(e.abs() * 2.4)
        };
        let p: Vec<Vec2> = (0..n).map(cruza).collect();
        // Reta que ficou de trás para a frente é a que a curva engoliu.
        let engolidas: Vec<usize> = (0..n).filter(|&k| !some[k] && (p[(k + 1) % n] - p[k]).dot(retas[k].1) < -1e-6).collect();
        if engolidas.is_empty() {
            return p;
        }
        engolidas.iter().for_each(|k| some[*k] = true);
    }
}

/// Corre um perfil em volta do contorno. Cada ponto do perfil traz quanto entra na letra e a que altura fica, para onde
/// olha e a cor.
fn friso(linha: &[Vec2], perfil: &[(Vec2, Vec2, Vec3)]) -> Malha {
    let (mut m, mut s, mut sai) = (Malha::nova(), 0.0, 0);
    let (n, w) = (linha.len(), perfil.len() as u32);
    let aneis: Vec<Vec<Vec2>> = perfil.iter().map(|p| recuar(linha, p.0.x)).collect();
    let para_dentro = |k: usize| (linha[(k + 1) % n] - linha[k % n]).normalize_or(Vec2::X).perp();
    for k in 0..=n {
        let (a, b) = (para_dentro(k + n - 1), para_dentro(k));
        s += if k > 0 { linha[k - 1].distance(linha[k % n]) } else { 0.0 };
        // Canto vivo tem duas colunas, uma para cada lado; na curva, uma só.
        let chega = m.v.len() as u32;
        for lado in if a.dot(b) < 0.8 { vec![a, b] } else { vec![(a + b).normalize()] } {
            let mut t = 0.0;
            for (j, &(p, olha, cor)) in perfil.iter().enumerate() {
                t += perfil[j.max(1) - 1].0.distance(p);
                m.v.push(Vert { p: aneis[j][k % n].extend(p.y), n: (lado * olha.x).extend(olha.y), uv: vec2(s, t), cor, mat: Mat::Lata, ..Default::default() });
            }
        }
        for (a, b) in (0..w - 1).filter(|_| k > 0).map(|j| (sai + j, chega + j)) {
            for t in [[a, b, b + 1], [a, b + 1, a + 1]] {
                let p = t.map(|k| m.v[k as usize].p);
                if (p[1] - p[0]).cross(p[2] - p[0]).length() > 1e-7 {
                    m.i.extend(t);
                }
            }
        }
        sai = m.v.len() as u32 - w;
    }
    m
}

/// O contorno e os furos numa linha só: um corte de ida e volta liga cada furo à beira. `triangular`, da forja, também liga,
/// mas não olha os furos que faltam ligar nem por que lado o corte chega, e com tanto furo acaba tapando o vazado da letra.
fn recortar(p: &Pedaco) -> Vec<Vec2> {
    let lado = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    let ponta = |f: &[Vec2]| (0..f.len()).max_by(|a, b| f[*a].x.total_cmp(&f[*b].x)).unwrap_or(0);
    let mut furos: Vec<&Vec<Vec2>> = p.furos.iter().collect();
    furos.sort_by(|a, b| b[ponta(b)].x.total_cmp(&a[ponta(a)].x));
    let mut linha = p.fora.clone();
    for f in &furos {
        let i = ponta(f);
        let (de, n) = (f[i], linha.len());
        let serve = |k: &usize| {
            let (antes, q, depois) = (linha[(k + n - 1) % n], linha[*k], linha[(k + 1) % n]);
            let (a, b) = (lado(antes, q, de) > 0.0, lado(q, depois, de) > 0.0);
            let por_dentro = if lado(antes, q, depois) > 0.0 { a && b } else { a || b };
            let cruza = |l: &Vec<Vec2>| (0..l.len()).map(|j| (l[j], l[(j + 1) % l.len()])).any(|(c, d)| lado(de, q, c) * lado(de, q, d) < 0.0 && lado(c, d, de) * lado(c, d, q) < 0.0);
            por_dentro && !cruza(&linha) && !furos.iter().any(|f| cruza(f))
        };
        let k = (0..n).filter(serve).min_by(|a, b| linha[*a].distance(de).total_cmp(&linha[*b].distance(de))).unwrap_or(0);
        let q = linha[k];
        linha.splice(k + 1..k + 1, f[i..].iter().chain(&f[..=i]).copied().chain([q]));
    }
    linha
}

/// Chapa plana deitada na altura `z`, olhando para a frente.
fn plana(p: &Pedaco, z: f32, cor: Vec3) -> Malha {
    let (pts, tri) = forja::formas::triangular(&recortar(p), &[]);
    // Cada corte repete dois pontos; na malha eles são um só.
    let primeiro = |k: &usize| pts.iter().position(|p| *p == pts[*k]).unwrap_or(*k) as u32;
    let v = pts.iter().map(|p| Vert { p: p.extend(z), n: Vec3::Z, uv: *p, cor, mat: Mat::Lata, ..Default::default() }).collect();
    Malha { v, i: tri.iter().flatten().map(primeiro).collect() }.compactar()
}

fn torneada(perfil: &[(f32, f32)], r: f32, lados: usize) -> Malha {
    torno(&perfil.iter().map(|p| vec2(p.0, p.1) * r).collect::<Vec<_>>(), lados, 40.0).girar_x(90.0)
}

/// Raio de uma lampadinha, na letra com maiúscula de `alt` u.
fn bolha(alt: f32) -> f32 {
    0.010 + alt * 0.018
}

/// A caixa de um pedaço, com as costas em z = 0, e onde ficam as lampadinhas dela.
fn caixinha(p: &Pedaco, alt: f32, finura: usize, tinta: &Tinta) -> (Malha, Vec<Vec3>) {
    // Beira enrolada, fundura da caixa e altura da chapa pintada dentro dela.
    let (b, alto) = (0.004 + alt * 0.018, 0.16 + alt * 0.07);
    let (chao, r) = (alto * 0.58, bolha(alt));
    let volta = |g: f32, c: Vec3| {
        let v = Vec2::from_angle(g.to_radians()) * vec2(-1.0, 1.0);
        (vec2(b * 0.8, alto - b) + v * b, v, c)
    };
    let dobra = |de: f32, ate: f32| (0..=finura).map(move |k| volta(mistura(de, ate, k as f32 / finura as f32), tinta.beira));
    let (fora, dentro) = (volta(-38.0, tinta.lado), volta(200.0, tinta.beira));
    let recuo = dentro.0.x;
    // Do lado da caixa corre uma cinta impressa, da cor da chapa.
    let lado = |f: f32, c: Vec3| (vec2(fora.0.x * f, fora.0.y * f), Vec2::NEG_X, c);
    let perfil: Vec<_> = [lado(0.0, tinta.lado), lado(0.22, tinta.lado), lado(0.22, tinta.chapa), lado(0.42, tinta.chapa), lado(0.42, tinta.lado), lado(1.0, tinta.lado)]
        .into_iter()
        .chain(dobra(-38.0, 66.0))
        .chain([66.0, 114.0].map(|g| volta(g, NUA)))
        .chain(dobra(114.0, 200.0))
        .chain([(dentro.0, Vec2::X, tinta.beira * 0.8), (vec2(recuo, chao), Vec2::X, tinta.beira * 0.8)])
        .collect();
    let mut m = juntar(p.linhas().map(|l| friso(l, &perfil)));

    // A chapa pintada vai até onde a beira desce. Tem um furo por lampadinha, e em volta dele uma rodela que apanha a luz.
    let beira = |l: &Vec<Vec2>| {
        let mut l = recuar(l, recuo);
        l.dedup_by(|a, b| a.distance(*b) < 1e-4);
        l
    };
    let mut chapa = Pedaco { fora: beira(&p.fora), furos: p.furos.iter().map(beira).collect() };
    let lampadas = fila(p, alt, recuo + r * 1.3);
    let vizinha = |q: Vec2| lampadas.iter().map(|o| o.distance(q)).filter(|d| *d > 0.0).fold(f32::MAX, f32::min);
    let raios: Vec<f32> = lampadas.iter().map(|q| (r * 2.4).min(chapa.fundura(*q) * 0.93).min(vizinha(*q) * 0.47)).collect();
    let lados = 4 + 2 * finura;
    let volta = |u: f32| Vec2::from_angle(u * TAU);
    chapa.furos.extend(lampadas.iter().zip(&raios).map(|(q, raio)| (0..lados).rev().map(|j| volta(j as f32 / lados as f32) * *raio + *q).collect()));
    m.somar(plana(&chapa, chao, tinta.chapa).refinar(alt * 0.27 / finura as f32));
    for (q, raio) in lampadas.iter().zip(&raios) {
        let rodela = superficie(lados, 1, |u, v| (volta(u) * mistura(*raio, r.min(*raio * 0.9), v) + *q).extend(chao));
        m.somar(rodela.pintar(Mat::Lata, tinta.chapa).cada(|v| v.uv = v.p.truncate()));
    }
    // As costas são de lata nua, um pouco para dentro da dobra.
    m.somar(plana(p, 0.0, NUA * 0.7).virar());
    (m, lampadas.iter().map(|q| q.extend(chao)).collect())
}

/// Letra pronta, com o meio do trilho na origem e a frente para +Z. `gancho` é a altura do trilho na letra.
pub fn letra(l: &Letra, alt: f32, finura: usize, gancho: f32, tinta: &Tinta, azar: Azar, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let r = bolha(alt);
    let (a, b) = l.limites();
    let meio = (a.x + b.x) * 0.5;
    let (caixas, lampadas): (Vec<Malha>, Vec<Vec<Vec3>>) = l.pedacos.iter().map(|p| caixinha(p, alt, finura, tinta)).unzip();
    let mut m = juntar(caixas);

    // Atrás: garra onde o trilho passa pela letra. Pedaço que ele não cruza se pendura numa barra, até o vizinho ou até o trilho.
    let garra = |x: f32| {
        let (v, n) = (TRILHO + 0.022, 2 + 2 * finura);
        let u = (0..=n).map(|k| Vec2::from_angle(PI * (0.5 + k as f32 / n as f32)) * v).map(|p| vec3(x, gancho + p.y, p.x - RECUO));
        let pontas = [1.0, -1.0].map(|s| vec3(x, gancho + s * v, 0.01));
        tubo(&[pontas[0]].into_iter().chain(u).chain([pontas[1]]).collect::<Vec<_>>(), |_| 0.024, 6, Ponta::Aberta)
    };
    let mut ferragem = Malha::nova();
    for (k, p) in l.pedacos.iter().enumerate() {
        let (c, e) = p.limites();
        // Só onde a letra é funda o bastante para esconder a garra.
        let funda = |x: f32| p.fundura(vec2(x, gancho));
        let atras: Vec<f32> = (0..=40).map(|k| mistura(c.x, e.x, k as f32 / 40.0)).collect();
        let basta = atras.iter().map(|x| funda(*x)).fold(0.03, f32::max) * 0.75;
        let em_cima: Vec<f32> = atras.into_iter().filter(|x| funda(*x) >= basta).collect();
        if let (Some(i), Some(f)) = (em_cima.first(), em_cima.last()) {
            let n = em_cima.len();
            for k in if f - i > 0.5 { vec![n / 6, n - 1 - n / 6] } else { vec![n / 2] } {
                ferragem.somar(garra(em_cima[k]));
            }
            continue;
        }
        let de = lampadas[k].first().map_or((c + e) * 0.5, |q| q.truncate());
        let sobe = (gancho - de.y).signum();
        let mut y = de.y;
        while (gancho - y) * sobe > 0.0 && !l.pedacos.iter().enumerate().any(|(j, o)| j != k && o.fundura(vec2(de.x, y)) > 0.06) {
            y += 0.02 * sobe;
        }
        ferragem.somar(caixa(0.075, (y - de.y).abs() + 0.06, 0.024, 0.006).mover(de.x, (y + de.y) * 0.5, -0.008));
        if (gancho - y) * sobe <= 0.0 {
            ferragem.somar(garra(de.x));
        }
    }
    m.somar(ferragem.pintar(Mat::Lata, LATAO));

    // As lampadinhas: um anel de latão e a bolha de vidro, que afina na ponta.
    let acesas: Vec<Vec3> = lampadas.into_iter().flatten().collect();
    let queimada = azar.queimada.then_some(acesas.len() / 2);
    for (k, q) in acesas.iter().enumerate() {
        let vidro = torneada(&[(0.80, 0.25), (1.0, 0.95), (0.70, 1.62), (0.0, 1.90)], r, 4 + 2 * finura);
        let vidro = if Some(k) == queimada { vidro.pintar(Mat::Vidro, cor::hex(0x4A3A30)) } else { vidro.pintar(Mat::Vidro, tinta.vidro).brilhar(1.0) };
        let anel = torneada(&[(1.42, 0.0), (1.30, 0.34), (0.80, 0.42)], r, 4 + 2 * finura).pintar(Mat::Lata, LATAO);
        m.somar(anel.com(vidro).mover_v(*q));
    }

    if azar.amassada {
        // Uma pancada no canto de baixo, do lado direito: a caixa inteira cede para trás.
        let onde = l.pedacos[0].fora.iter().copied().max_by(|a, b| (a.x - a.y).total_cmp(&(b.x - b.y))).unwrap_or(b);
        let t = alt.min(1.7);
        m = m.deformar(|p| p + vec3(-0.041, 0.029, -0.059) * t * (-(p.truncate().distance(onde) / (t * 0.176)).powi(2)).exp());
    }
    let sujo = semente as u32;
    let m = m.assar_ao(0.45, 0.85, false).cada(|v| {
        if v.brilho > 0.0 || v.cor == NUA {
            return;
        }
        v.cor *= 1.0 + 0.10 * fbm3(v.p * 1.6, 2, sujo);
        // A luz que cada lampadinha joga na chapa e na beira em volta dela. Para trás das costas não passa nada.
        if v.p.z < 0.02 {
            return;
        }
        let luz = |(k, q): (usize, &Vec3)| {
            let ate = *q + Vec3::Z * r * 1.3 - v.p;
            let d2 = ate.length_squared();
            if Some(k) == queimada { 0.0 } else { v.n.dot(ate).max(0.0) / d2.sqrt() * r * r / d2 }
        };
        let luz = acesas.iter().enumerate().map(luz).sum::<f32>();
        v.cor = v.cor.lerp(tinta.poca, (luz * 1.6).min(0.5));
        v.brilho = (luz * 2.2).min(0.5);
    });
    let giro = if azar.torta { -5.5 } else { d.mm(1.8) };
    m.mover(-meio, -gancho, RECUO).girar_z(giro)
}
