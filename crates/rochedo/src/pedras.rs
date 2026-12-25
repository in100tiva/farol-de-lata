//! A pedra deste mar: laca de ardósia lapidada, clara em cima e funda no pé, com a espuma pintada na linha d'água. Um fio de
//! metal nasce grosso na crista e se gasta até a água: no escuro é ele que avisa do perigo.
use crate::lata::*;
use forja::prelude::*;

/// Meio espaço: para onde a face olha e a que distância ela passa da origem.
type Plano = (Vec3, f32);

/// A tinta da face, fria para a luz quente não deixar marrom; onde o fio acaba; e quanto a pedra desce pela água.
const ARDOSIA: Vec3 = cor::hex(0x66717D);
const AGUA: f32 = 0.05;
const FUNDO: f32 = 0.36;

/// Bloco de faces planas em volta de (x, z). Cada lado é o rumo, a distância do meio na linha d'água e quantos graus deita
/// para dentro; cada topo, o rumo para onde cai, quantos graus e a altura no meio.
pub fn bloco(x: f32, z: f32, lados: &[(f32, f32, f32)], topos: &[(f32, f32, f32)]) -> Vec<Plano> {
    let meio = vec3(x, 0.0, z);
    let passa = |n: Vec3, p: Vec3| (n, n.dot(p));
    // Dentro d'água cada lado se recolhe: a água rasa clareia o que tem embaixo, e a pedra pareceria pousada num vidro.
    let lado = lados.iter().flat_map(|&(g, r, deita)| [deita.to_radians().tan(), -1.3].map(|sobe| passa((rumo(g) + Vec3::Y * sobe).normalize(), meio + rumo(g) * r)));
    let topo = topos.iter().map(|&(g, cai, y)| passa((rumo(g) * cai.to_radians().tan() + Vec3::Y).normalize(), meio + Vec3::Y * y));
    lado.chain(topo).chain([(Vec3::NEG_Y, FUNDO)]).collect()
}
/// Caco qualquer: seis lados desiguais em volta de (x, z), que tombam para o rumo `cai` e acabam em bico na altura `y`.
pub fn caco(x: f32, z: f32, r: f32, y: f32, cai: f32, d: &mut Dado) -> Vec<Plano> {
    let mut lado = |g: f32| (cai + g + d.mm(13.0), r * d.entre(0.82, 1.0), 13.0 - 15.0 * g.to_radians().cos() + d.mm(5.0));
    let lados = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0].map(&mut lado);
    bloco(x, z, &lados, &[(cai + 150.0 + d.mm(20.0), d.entre(36.0, 48.0), y), (cai - 40.0 + d.mm(20.0), d.entre(20.0, 34.0), y * 1.04)])
}

/// O pedaço do polígono que fica do lado de dentro do plano.
fn cortar(pol: Vec<Vec3>, (n, d): &Plano) -> Vec<Vec3> {
    let mut fica = vec![];
    for (k, a) in pol.iter().enumerate() {
        let c = pol[(k + 1) % pol.len()];
        let (da, dc) = (n.dot(*a) - d, n.dot(c) - d);
        if da <= 0.0 {
            fica.push(*a);
        }
        if da * dc < 0.0 {
            fica.push(a.lerp(c, da / (da - dc)));
        }
    }
    fica
}
/// O pedaço da face `p` que fica dentro de todos os planos.
fn face(p: &Plano, planos: &[Plano]) -> Vec<Vec3> {
    let (t, b) = p.0.any_orthonormal_pair();
    let quina = |x: f32, y: f32| p.0 * p.1 + (t * x + b * y) * 20.0;
    planos.iter().filter(|o| *o != p).fold(vec![quina(-1.0, -1.0), quina(1.0, -1.0), quina(1.0, 1.0), quina(-1.0, 1.0)], cortar)
}

/// Lapida o bloco: faces de laca e, em cada quina fora d'água, um chanfro de metal claro, desigual como sai da lima: de uns
/// `fio` u na crista a nada na linha d'água. Bloco miúdo tem o fio mais fino, e quina quase chata não tem.
fn lapidada(planos: &[Plano], fio: f32, d: &mut Dado) -> Malha {
    let (de, ate) = planos.iter().flat_map(|p| face(p, planos)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let fio = fio * (ate - de.with_y(-0.36)).min_element().clamp(0.45, 1.0);
    let altura = |q: Vec3| (q.y / ate.y).clamp(0.0, 1.0);
    // Clara em cima e funda no pé; dali para baixo escurece até sumir.
    let ardosia = |q: Vec3, n: Vec3| ARDOSIA * mistura(0.28, 1.0, n.y.max(0.0)) * mistura(0.40, 1.0, altura(q)) * (1.0 + q.y / FUNDO).clamp(0.0, 1.0).powi(2);
    let mut chanfros = vec![];
    for (i, a) in planos.iter().enumerate() {
        let pol = face(a, planos);
        for b in &planos[i + 1..] {
            let na: Vec<Vec3> = pol.iter().filter(|p| (b.0.dot(**p) - b.1).abs() < 1e-3).copied().collect();
            let [de, .., ate] = na[..] else { continue };
            let comp = de.distance(ate);
            if comp > 0.02 && a.0.dot(b.0) < 0.91 && de.y.max(ate.y) > AGUA + 0.02 {
                let (n, meia) = ((a.0 + b.0).normalize(), (a.0 - b.0).length() / (a.0 + b.0).length().max(1e-3));
                let [mut x, mut y] = [de, ate].map(|q| meia * fio * d.entre(0.45, 1.5) * mistura(0.30, 0.90, altura(q)));
                // A ponta que está na água tem largura negativa: ali o corte passa por fora, e o fio acaba na altura de `AGUA`.
                if de.y < AGUA {
                    x = y * (de.y - AGUA) / (ate.y - AGUA);
                } else if ate.y < AGUA {
                    y = x * (ate.y - AGUA) / (de.y - AGUA);
                }
                let torto = (n + (ate - de) / comp * ((y - x) / comp).clamp(-0.4, 0.4)).normalize();
                chanfros.push((torto, torto.dot(de - n * x)));
            }
        }
    }
    let todos: Vec<Plano> = planos.iter().chain(&chanfros).copied().collect();
    let mut m = Malha::nova();
    // Cada face vai em duas, da água para cima e para baixo: a cor muda na linha.
    let partes = |p: &Plano| [(Vec3::NEG_Y, 0.0), (Vec3::Y, 0.0)].map(|corta| cortar(face(p, &todos), &corta));
    for (k, p, pol) in todos.iter().enumerate().flat_map(|(k, p)| partes(p).map(|pol| (k, p, pol))) {
        if pol.len() < 3 {
            continue;
        }
        let laca = k < planos.len();
        let canto = |q: Vec3, n: Vec3, cor: Vec3| Vert { p: q, n, mat: if laca { Mat::Laca } else { Mat::Lata }, cor, tri: true, ..Default::default() };
        // A laca é funda no meio da face e se gasta para a beira.
        let (base, meio) = (m.v.len() as u32, pol.iter().sum::<Vec3>() / pol.len() as f32);
        m.v.push(canto(meio, p.0, if laca { ardosia(meio, p.0) * 0.6 } else { NUA }));
        m.v.extend(pol.iter().map(|&q| {
            // Na beira do chanfro vale a normal da face vizinha: ele vira de uma para a outra e sempre acha a luz.
            let perto = |lim: f32| planos.iter().filter(move |o| (o.0.dot(q) - o.1).abs() < lim).map(|o| o.0).sum::<Vec3>().normalize_or_zero();
            let n = if laca { p.0 } else { [1e-3, fio * 1.6].map(perto).into_iter().find(|n| *n != Vec3::ZERO).unwrap_or(p.0) };
            canto(q, n, if laca { ardosia(q, p.0) } else { NUA })
        }));
        let l = pol.len() as u32;
        m.i.extend((0..l).flat_map(|k| [base, base + 1 + k, base + 1 + (k + 1) % l]));
    }
    m
}

/// O fio de espuma pintado em volta dos blocos, rente à linha d'água: arquinhos de pincel, um encostado no outro, que
/// engrossam, afinam e às vezes falham. Onde um bloco entra no outro ou a face é estreita, não passa pincel.
fn espuma(blocos: &[Vec<Plano>], semente: u32) -> Malha {
    const ALTO: f32 = 0.07;
    let mut m = Malha::nova();
    for (planos, p) in blocos.iter().flat_map(|b| b.iter().filter(|p| p.0.y.abs() < 0.9).map(move |p| (b, p))) {
        let pol = face(p, planos);
        let cruza: Vec<Vec3> = (0..pol.len()).map(|k| (pol[k], pol[(k + 1) % pol.len()])).filter(|(a, b)| (a.y - ALTO) * (b.y - ALTO) < 0.0).map(|(a, b)| a.lerp(b, (ALTO - a.y) / (b.y - a.y))).collect();
        let [a, b] = cruza[..] else { continue };
        let arcos = (a.distance(b) / 0.28).round();
        if arcos == 0.0 {
            continue;
        }
        let cima = (Vec3::Y - p.0 * p.0.y).normalize();
        let (a, b) = if (b - a).cross(cima).dot(p.0) > 0.0 { (a, b) } else { (b, a) };
        let n = arcos * 5.0;
        let traco = |k: f32| {
            let q = a.lerp(b, k / n);
            let (sobe, falha) = ((PI * k / 5.0).sin().abs(), ruido3(q * 1.7 + 20.0, semente) < -0.50);
            let escondido = blocos.iter().any(|o| !std::ptr::eq(o, planos) && o.iter().all(|(n, d)| n.dot(q) < *d));
            (q + p.0 * 0.012 + cima * (0.055 * sobe + 0.05 * ruido3(q * 1.3, semente)), if falha || escondido { 0.0 } else { 0.022 + 0.030 * sobe * (1.0 + ruido3(q * 3.1, semente)) })
        };
        for k in 0..n as usize {
            let ((q, l), (r, o)) = (traco(k as f32), traco(k as f32 + 1.0));
            if l.max(o) > 0.0 {
                m.somar(superficie(1, 1, |u, v| q.lerp(r, u) + cima * (v - 0.5) * mistura(l, o, u)));
            }
        }
    }
    m.pintar(Mat::Liso, ESPUMA)
}

/// Blocos encostados viram uma pedra só, com a espuma em volta.
pub fn pedra(blocos: &[Vec<Plano>], fio: f32, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    juntar(blocos.iter().map(|b| lapidada(b, fio, &mut d)).chain([espuma(blocos, semente as u32)]))
}

/// Pedra solta no mar. Enquanto o facho não a acha, o jogo a pinta com menos cor: o fio dela é mais claro que a lata nua do
/// rochedo, senão o perigo some no escuro.
fn pronta(nome: &'static str, raio: f32, semente: u64, blocos: &[Vec<Plano>]) -> Modelo {
    let m = pedra(blocos, 0.078, semente).cada(|v| {
        if v.mat == Mat::Lata {
            v.cor = cor::hex(0xF6FAFC);
        }
    });
    Modelo::novo(nome, m).ocupa(0.0, 0.0, raio).acabar(0.7, 0.6)
}

// As duas altas, de 2,4 u, são as maiores: na regra só faz sombra a pedra de raio 1,3 u para cima.

/// O dente: um caco só, de crista fina.
pub fn pedra1() -> Modelo {
    let d = &mut Dado::novo(101);
    let dente = bloco(-0.06, 0.0, &[(8.0, 0.60, 16.0), (70.0, 0.62, 30.0), (128.0, 0.60, 10.0), (190.0, 0.62, 24.0), (250.0, 0.60, 12.0), (312.0, 0.58, 28.0)], &[(62.0, 48.0, 0.98), (236.0, 34.0, 0.92)]);
    pronta("pedra1", 0.80, 11, &[dente, caco(0.48, 0.36, 0.26, 0.36, 60.0, d)])
}
/// O lombo: comprido e baixo, como casco emborcado.
pub fn pedra2() -> Modelo {
    let d = &mut Dado::novo(102);
    let lombo = bloco(-0.06, -0.06, &[(92.0, 0.86, 26.0), (270.0, 0.92, 16.0), (8.0, 0.58, 26.0), (176.0, 0.58, 14.0), (52.0, 0.82, 18.0), (226.0, 0.84, 12.0)], &[(66.0, 22.0, 0.86), (262.0, 36.0, 1.16)]);
    pronta("pedra2", 1.02, 22, &[lombo, caco(0.50, 0.54, 0.34, 0.50, 60.0, d), caco(-0.66, 0.50, 0.26, 0.34, 300.0, d)])
}
/// A mesa partida: dois lajedos com uma fenda no meio.
pub fn pedra3() -> Modelo {
    let d = &mut Dado::novo(103);
    let alto = bloco(-0.42, -0.05, &[(270.0, 0.72, 14.0), (320.0, 0.80, 24.0), (20.0, 0.82, 10.0), (84.0, 0.50, -9.0), (165.0, 0.86, 16.0), (218.0, 0.80, 8.0)], &[(290.0, 13.0, 1.02), (150.0, 38.0, 1.50)]);
    let baixo = bloco(0.58, 0.10, &[(90.0, 0.58, 20.0), (35.0, 0.72, 12.0), (345.0, 0.82, 22.0), (265.0, 0.42, 6.0), (190.0, 0.84, 14.0), (138.0, 0.66, 26.0)], &[(80.0, 17.0, 0.58), (330.0, 34.0, 0.92)]);
    pronta("pedra3", 1.25, 33, &[alto, baixo, caco(-0.62, 0.82, 0.30, 0.38, 330.0, d)])
}
/// Os dois irmãos: dois cacos altos que se afastam em cima.
pub fn pedra4() -> Modelo {
    let d = &mut Dado::novo(104);
    let maior = bloco(-0.48, 0.0, &[(262.0, 0.70, -7.0), (320.0, 0.68, 8.0), (22.0, 0.74, 15.0), (86.0, 0.60, 21.0), (150.0, 0.70, 12.0), (208.0, 0.66, 6.0)], &[(80.0, 50.0, 2.20), (232.0, 22.0, 2.42), (345.0, 44.0, 2.60)]);
    let menor = bloco(0.62, -0.12, &[(94.0, 0.58, -5.0), (38.0, 0.62, 12.0), (338.0, 0.66, 18.0), (276.0, 0.62, 24.0), (205.0, 0.64, 8.0), (150.0, 0.66, 10.0)], &[(262.0, 44.0, 1.55), (60.0, 30.0, 1.72)]);
    pronta("pedra4", 1.47, 44, &[maior, menor, caco(0.10, 0.62, 0.46, 0.62, 10.0, d), caco(-0.86, 0.68, 0.30, 0.34, 310.0, d), caco(0.98, 0.52, 0.32, 0.46, 60.0, d)])
}
/// A barbatana: lâmina alta que corta a água, entre duas cristas.
pub fn pedra5() -> Modelo {
    let d = &mut Dado::novo(105);
    let lamina = bloco(-0.40, -0.10, &[(84.0, 0.62, 7.0), (278.0, 0.60, 10.0), (0.0, 1.10, 20.0), (184.0, 0.90, 2.0), (228.0, 0.84, 5.0)], &[(176.0, 42.0, 2.34)]);
    let crista = |x: f32, z: f32, k: f32, alto: f32, g: f32| {
        bloco(x, z, &[(g + 8.0, 0.88 * k, 24.0), (g + 66.0, 0.78 * k, 12.0), (g + 118.0, 0.80 * k, 10.0), (g + 184.0, 0.88 * k, 18.0), (g + 244.0, 0.78 * k, 8.0), (g + 300.0, 0.76 * k, 20.0)], &[(g + 28.0, 46.0, alto), (g + 200.0, 36.0, alto * 0.98)])
    };
    pronta("pedra5", 1.70, 55, &[lamina, crista(0.80, -0.12, 0.88, 1.30, -12.0), crista(-1.14, 0.30, 0.64, 0.86, 30.0), caco(0.28, 0.88, 0.40, 0.56, 10.0, d), caco(1.30, 0.56, 0.32, 0.40, 60.0, d)])
}
