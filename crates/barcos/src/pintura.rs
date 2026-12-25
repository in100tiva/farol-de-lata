//! O que vai impresso nos barcos: os desenhos, a gente nas janelas e a tinta com que se imprime.
use crate::estampa::{carimbar, forma, quadro, risco, roda};
use forja::prelude::*;

/// Preto de gráfica: azul fechado, que não some no mar nem suja o creme.
pub const PRETO: Vec3 = cor::hex(0x2A3442);
/// Lata sem tinta, na dobra da borda e onde ela saiu. Vai em `Mat::Lata`: metal puro, no mar preto, só reflete preto.
pub const NUA: Vec3 = cor::hex(0xCBD3D6);
/// Latão da chave e do tope do mastro, pelo mesmo motivo mais claro que `cor::LATAO`.
pub const LATAO: Vec3 = cor::hex(0xE3AE48);

type Beira = Box<dyn Fn(Vec2) -> f32>;

/// Um desenho em três passadas da máquina: a sombra, que sobra fora do registro, a forma cheia em creme e o miúdo por
/// cima. Tem 1 u de comprido, com o meio na origem e a frente em +X.
pub struct Desenho {
    pub cheio: Beira,
    pub miudo: Beira,
    pub sombra: Vec3,
    pub miuda: Vec3,
}
impl Desenho {
    /// Impresso sobre `fundo`, com a sombra e o miúdo na mesma tinta, mais carregada.
    fn novo(fundo: Vec3, cheio: impl Fn(Vec2) -> f32 + 'static, miudo: impl Fn(Vec2) -> f32 + 'static) -> Self {
        Desenho { cheio: Box::new(cheio), miudo: Box::new(miudo), sombra: fundo * 0.40, miuda: fundo * 0.40 }
    }
}

/// Uma pintura de pesqueiro.
pub struct Pintura {
    pub tinta: Vec3,
    pub flamula: Vec3,
    pub desenho: Desenho,
    /// Comprimento do desenho no costado, em u: a altura livre ali é de 0,27.
    pub no_costado: f32,
}

pub fn peixe() -> Pintura {
    let corpo = arredondar(&[vec2(0.50, 0.0), vec2(0.34, 0.15), vec2(0.06, 0.23), vec2(-0.20, 0.12), vec2(-0.31, 0.05), vec2(-0.50, 0.24), vec2(-0.41, 0.0), vec2(-0.50, -0.24), vec2(-0.31, -0.05), vec2(-0.20, -0.12), vec2(0.06, -0.23), vec2(0.34, -0.15)], 0.10, 6, true);
    let guelra = linha(&[(0.20, 0.15), (0.13, 0.0), (0.20, -0.15)], 12);
    let desenho = Desenho::novo(cor::PANO_VERMELHO, move |p| forma(p, &corpo), move |p| roda(p, vec2(0.33, 0.05), 0.042).min(risco(p, &guelra, 0.018)));
    Pintura { tinta: cor::PANO_VERMELHO, flamula: cor::PANO_MOSTARDA, desenho, no_costado: 0.54 }
}
/// Estrela de navegar: cada ponta tem um lado claro e um escuro.
pub fn estrela() -> Pintura {
    let na_volta = |k: i32, r: f32| Vec2::from_angle((k as f32 * 36.0 + 8.0).to_radians()) * r;
    let pontas = arredondar(&(0..10).map(|k| na_volta(k, if k % 2 == 0 { 0.50 } else { 0.22 })).collect::<Vec<_>>(), 0.03, 2, true);
    let lados: Vec<[Vec2; 3]> = (0..5).map(|k| [Vec2::ZERO, na_volta(2 * k, 0.42), na_volta(2 * k + 1, 0.175)]).collect();
    let desenho = Desenho::novo(cor::PANO_AZUL, move |p| forma(p, &pontas), move |p| lados.iter().map(|t| forma(p, t)).fold(f32::MAX, f32::min));
    // Mais claro que a sombra: de longe a estrela continua inteira.
    Pintura { tinta: cor::PANO_AZUL, flamula: cor::PANO_VERMELHO, desenho: Desenho { miuda: cor::hex(0x9FB4C4), ..desenho }, no_costado: 0.32 }
}
/// Uma crista que se enrola para a proa, com três respingos.
pub fn onda() -> Pintura {
    let costas = linha(&[(-0.50, -0.25), (-0.35, -0.17), (-0.24, -0.01), (-0.12, 0.16), (0.04, 0.26), (0.20, 0.25), (0.32, 0.15), (0.35, 0.00)], 22);
    let tubo = linha(&[(0.35, 0.00), (0.26, 0.10), (0.14, 0.11), (0.05, 0.03), (0.04, -0.08), (0.12, -0.155), (0.28, -0.165), (0.50, -0.14), (0.50, -0.25)], 24);
    let volta: Vec<Vec2> = costas.into_iter().chain(tubo).collect();
    let risca = linha(&[(-0.30, -0.18), (-0.16, -0.03), (-0.04, 0.12), (0.10, 0.185)], 9);
    let respingos = [vec3(0.46, 0.06, 0.036), vec3(0.42, 0.19, 0.028), vec3(0.30, 0.29, 0.022)];
    let desenho = Desenho::novo(cor::PANO_MOSTARDA, move |p| respingos.iter().map(|r| roda(p, r.truncate(), r.z)).fold(forma(p, &volta), f32::min), move |p| risco(p, &risca, 0.020));
    Pintura { tinta: cor::PANO_MOSTARDA, flamula: cor::PANO_AZUL, desenho, no_costado: 0.48 }
}

/// Lanterna de papel, com o alto em +X, para as tampas do cargueiro: ele vale três.
pub fn lanterna(fundo: Vec3) -> Desenho {
    let bojo = |p: Vec2| (p * vec2(1.0, 0.86)).length() - 0.36;
    let tampa = |p: Vec2| quadro(vec2(p.x.abs(), p.y), vec2(0.39, 0.0), vec2(0.06, 0.17), 0.03);
    let alca = linha(&[(0.44, 0.10), (0.56, 0.0), (0.44, -0.10)], 7);
    let gomo = move |p: Vec2| [-0.21, -0.07, 0.07, 0.21].map(|x| (p.x - x * (1.0 - 0.6 * p.y * p.y)).abs() - 0.016).into_iter().fold(f32::MAX, f32::min).max(bojo(p) + 0.015);
    Desenho::novo(fundo, move |p| bojo(p).min(tampa(p)).min(risco(p, &alca, 0.022)), move |p| gomo(p).min(tampa(p) + 0.018))
}
/// Âncora, com a argola em +Y.
pub fn ancora(fundo: Vec3) -> Desenho {
    let bracos: Vec<Vec2> = (0..=12).map(|k| Vec2::from_angle((205.0 + 130.0 * k as f32 / 12.0).to_radians()) * 0.40 + vec2(0.0, 0.02)).collect();
    let unha = |p: Vec2| forma(vec2(p.x.abs(), p.y), &[vec2(0.47, 0.01), vec2(0.24, -0.09), vec2(0.42, -0.27)]);
    let haste = |p: Vec2| risco(p, &[vec2(0.0, 0.31), vec2(0.0, -0.38)], 0.045).min(risco(p, &[vec2(-0.20, 0.18), vec2(0.20, 0.18)], 0.038));
    Desenho::novo(fundo, move |p| (roda(p, vec2(0.0, 0.38), 0.075).abs() - 0.032).min(haste(p)).min(risco(p, &bracos, 0.048)).min(unha(p)), |_| 1.0)
}
/// Envelope fechado.
pub fn envelope(fundo: Vec3) -> Desenho {
    let abas = [vec2(-0.44, 0.28), vec2(0.0, -0.08), vec2(0.44, 0.28)];
    let cantos = |p: Vec2| risco(vec2(p.x.abs(), p.y), &[vec2(0.44, -0.28), vec2(0.20, 0.08)], 0.016);
    Desenho::novo(fundo, |p| quadro(p, Vec2::ZERO, vec2(0.50, 0.34), 0.05), move |p| risco(p, &abas, 0.024).min(cantos(p)))
}

/// Curva lisa por estes pontos.
pub fn linha(pts: &[(f32, f32)], n: usize) -> Vec<Vec2> {
    curva(&pts.iter().map(|p| vec3(p.0, p.1, 0.0)).collect::<Vec<_>>(), n).iter().map(|p| p.truncate()).collect()
}

pub fn creme(m: Malha) -> Malha {
    m.pintar(Mat::Lata, cor::CREME)
}
/// Tinta lisa por cima do material que já está lá.
pub fn tinta(c: Vec3) -> impl Fn(&mut Vert) {
    move |v| v.cor = c
}

/// Imprime o desenho com `tam` u de comprido, cada passada um pouco fora da outra. `papel` diz onde o vértice cai nele.
pub fn emblema(m: Malha, d: &Desenho, tam: f32, papel: impl Fn(&Vert) -> Option<Vec2>) -> Malha {
    let passada = |m: Malha, fino: f32, d: &Beira, desvio: Vec2, cor: Vec3| carimbar(m, fino, |v| papel(v).map_or(1.0, |q| d((q - desvio) / tam) * tam), tinta(cor));
    let m = passada(m, tam * 0.05, &d.cheio, vec2(-0.016, -0.013), d.sombra);
    let m = passada(m, tam * 0.05, &d.cheio, Vec2::ZERO, cor::CREME);
    passada(m, tam * 0.04, &d.miudo, vec2(0.007, -0.005), d.miuda)
}

/// Lugar de um vértice na parede que olha para `lado`, com a direita de quem a vê em +X. Fora dela, `None`.
pub fn na_parede(v: &Vert, lado: Vec3) -> Option<Vec2> {
    (v.n.dot(lado) > 0.9).then(|| vec2(v.p.dot(Vec3::Y.cross(lado)), v.p.y))
}

/// Janela com o vidro escuro e o batente fora do lugar.
pub fn vidraca(m: Malha, lado: Vec3, c: Vec2, meia: Vec2, batente: Vec3) -> Malha {
    let vidro = |v: &Vert, desvio: Vec2| na_parede(v, lado).map_or(1.0, |p| quadro(p - desvio, c, meia, 0.05));
    let m = carimbar(m, 0.045, |v| vidro(v, vec2(0.009, -0.011)) - 0.022, tinta(batente));
    carimbar(m, 0.045, |v| vidro(v, Vec2::ZERO), tinta(PRETO))
}
/// Porta com vigia, do chão a `alta` u.
pub fn passagem(m: Malha, lado: Vec3, x: f32, alta: f32, batente: Vec3) -> Malha {
    let na = |v: &Vert, d: &dyn Fn(Vec2) -> f32| na_parede(v, lado).map_or(1.0, |p| d(p - vec2(x, 0.0)));
    let m = carimbar(m, 0.045, |v| na(v, &|q| quadro(q, vec2(0.0, alta * 0.54), vec2(0.165, alta * 0.46), 0.06)), tinta(batente));
    let m = carimbar(m, 0.045, |v| na(v, &|q| quadro(q, vec2(0.004, alta * 0.53), vec2(0.140, alta * 0.42), 0.04)), tinta(cor::CREME));
    carimbar(m, 0.045, |v| na(v, &|q| roda(q, vec2(0.0, alta * 0.73), 0.075)), tinta(PRETO))
}
/// Vigias redondas de raio `r`, com o aro fora do lugar.
pub fn vigias(m: Malha, centros: &[Vec2], r: f32, aro: Vec3, papel: impl Fn(&Vert) -> Option<Vec2>) -> Malha {
    let perto = |v: &Vert, desvio: Vec2| papel(v).map_or(1.0, |p| centros.iter().map(|c| p.distance(*c + desvio)).fold(f32::MAX, f32::min) - r);
    let m = carimbar(m, r * 0.6, |v| perto(v, vec2(0.008, -0.010)) - 0.024, tinta(aro));
    carimbar(m, r * 0.6, |v| perto(v, Vec2::ZERO), tinta(PRETO))
}

/// Quem vai na janela. O pescador sorri; o capitão, de testa franzida, não.
#[derive(Clone, Copy, PartialEq)]
pub enum Gente {
    Pescador,
    Capitao,
}
/// Alguém da aba do chapéu ao ombro, com `alto` u e o meio em `c`. O que passa de `dentro` não sai.
pub fn gente(m: Malha, quem: Gente, lado: Vec3, c: Vec2, alto: f32, dentro: impl Fn(Vec2) -> f32, capa: Vec3) -> Malha {
    let k = alto / 0.24;
    let imprime = |m: Malha, fino: f32, cor: Vec3, d: &dyn Fn(Vec2) -> f32| carimbar(m, fino * k, |v| na_parede(v, lado).map_or(1.0, |p| (d((p - c) / k) * k).max(dentro(p) + 0.006)), tinta(cor));
    // Cada cor é uma passada da máquina, e cada passada cai um pouco para um lado.
    let ombro = |p: Vec2| (p - vec2(0.0, -0.155)).length() - 0.095;
    let m = imprime(m, 0.035, capa, &ombro);
    let m = imprime(m, 0.030, cor::hex(0xE2A079), &|p| roda(p, vec2(0.002, -0.012), 0.066));
    let barba = |p: Vec2| roda(p, vec2(-0.004, -0.034), 0.064).max(p.y + 0.030 - 0.9 * p.x.abs()).max(-roda(p, vec2(-0.004, -0.020), 0.030));
    let m = imprime(m, 0.020, cor::hex(0xF6EEDD), &barba);
    let chapeu = |p: Vec2| roda(p * vec2(1.0, 1.25), vec2(0.004, 0.045), 0.060).max(0.030 - p.y).min(quadro(p, vec2(0.004, 0.036), vec2(0.088, 0.013), 0.012));
    let m = imprime(m, 0.017, capa, &chapeu);
    let bravo = quem == Gente::Capitao;
    let boca = if bravo { [-0.047, -0.041, -0.040] } else { [-0.032, -0.043, -0.046] };
    let boca = [vec2(-0.024, boca[0]), vec2(-0.013, boca[1]), vec2(0.0, boca[2]), vec2(0.013, boca[1]), vec2(0.024, boca[0])];
    let testa = |p: Vec2| if bravo { risco(p, &[vec2(0.008, 0.009), vec2(0.040, 0.021)], 0.0055) } else { 1.0 };
    let olhos = |p: Vec2| roda(p, vec2(0.022, -0.002), 0.0085).min(testa(p));
    let m = imprime(m, 0.012, PRETO, &|p| olhos(vec2(p.x.abs(), p.y)).min(risco(p, &boca, 0.0055)));
    imprime(m, 0.016, cor::hex(0xD9593F), &|p| roda(vec2(p.x.abs(), p.y), vec2(0.040, -0.018), 0.0115))
}

/// A lataria do lado `s` bateu em `c`: entrou `0,04 k` u e a tinta saiu em lascas deitadas, de `0,4 k` u, que se juntam
/// no meio.
pub fn raspada(m: Malha, s: f32, c: Vec3, k: f32) -> Malha {
    let m = m.deformar(|p| p - vec3(0.8 * s, 0.0, 0.4) * 0.055 * k * (-(p.distance(c) / (0.13 * k)).powi(2)).exp());
    let lascas = [(-0.11, 0.10, 0.030, 0.012), (-0.25, 0.13, 0.010, 0.018), (-0.16, 0.18, -0.013, 0.016), (-0.07, 0.09, -0.034, 0.012)];
    let lascas = lascas.map(|(de, ate, y, r)| [vec2(de, y - 0.004), vec2(-0.03, y + r), vec2(0.05, y + r), vec2(ate, y), vec2(0.05, y - r), vec2(-0.03, y - r)]);
    carimbar(m, 0.026 * k, |v| lascas.iter().map(|l| forma(vec2(v.p.z - c.z, v.p.y - c.y) / k, l)).fold(f32::MAX, f32::min) * k, tinta(NUA))
}
