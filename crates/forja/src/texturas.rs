//! As receitas das texturas: uma função por material, que responde cor, relevo e brilho de um ponto.
//! Para ver o resultado: `cargo run -p forja --example materiais`.
//!
//! As medidas estão em texels de uma textura de 512, o tamanho que o jogo gera. Tudo emenda nas quatro
//! bordas porque só há dois jeitos de desenhar: ruído periódico (`nuvem`, `favo`, `listras`) e peças
//! numa grade que dá a volta, espalhadas (`vizinhas`, `empilhadas`) ou assentadas (`fileiras`).
use crate::cor::{CASCA, FERRUGEM, FOLHA, JEANS, PEDRA, hex};
use crate::material::{Amostra, Mat};
use crate::ruido::*;
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

const LADO: f32 = 512.0;
/// Período do ruído que mora dentro de uma peça: grande o bastante para nunca repetir.
const SOLTO: i32 = 1 << 12;

pub fn amostrar(m: Mat, uv: Vec2) -> Amostra {
    match m {
        Mat::Barro => barro(uv),
        Mat::Pele => pele(uv),
        Mat::Feltro => feltro(uv),
        Mat::Trico => trico(uv),
        Mat::Couro => couro(uv),
        Mat::Jeans => jeans(uv),
        Mat::Linho => linho(uv),
        Mat::Madeira => madeira(uv),
        Mat::MadeiraVelha => madeira_velha(uv),
        Mat::MadeiraPintada => madeira_pintada(uv),
        Mat::Corte => corte(uv),
        Mat::Casca => casca(uv),
        Mat::Pedra => pedra(uv),
        Mat::Musgo => musgo(uv),
        Mat::Terra => terra(uv),
        Mat::Folhico => folhico(uv),
        Mat::Relva => relva(uv),
        Mat::Lodo => lodo(uv),
        Mat::Metal => metal(uv),
        Mat::Ferrugem => ferrugem(uv),
        Mat::Papel => papel(uv),
        Mat::Corda => corda(uv),
        Mat::Palha => palha(uv),
        Mat::Cogumelo => cogumelo(uv),
        Mat::Barba => barba(uv),
        Mat::Louca => louca(uv),
        Mat::Folha => folha(uv),
        Mat::Cera => cera(uv),
        Mat::Areia => areia(uv),
        Mat::Neve => neve(uv),
        Mat::Rocha => rocha(uv),
        Mat::Laje => laje(uv),
        Mat::Asfalto => asfalto(uv),
        Mat::Azulejo => azulejo(uv),
        Mat::Tijolo => tijolo(uv),
        Mat::Reboco => reboco(uv),
        Mat::Chapa => chapa(uv),
        Mat::Lata => lata(uv),
        Mat::Vidro => vidro(uv),
        Mat::Gelo => gelo(uv),
        Mat::Lona => lona(uv),
        Mat::Pelo => pelo(uv),
        Mat::Escama => escama(uv),
        Mat::Osso => osso(uv),
        Mat::Pao => pao(uv),
        Mat::Liso => Amostra::nova(Vec3::ONE, 0.5, 0.5),
        Mat::Laca => laca(uv),
        Mat::Pluma => pluma(uv),
    }
}

// ---------- ferramentas ----------

fn cinza(x: f32) -> Vec3 {
    Vec3::splat(x)
}
fn tom(t: f32, a: Vec3, b: Vec3) -> Vec3 {
    a.lerp(b, t.clamp(0.0, 1.0))
}
fn fracao(x: f32) -> f32 {
    x - piso(x) as f32
}
/// Diferença mais curta numa volta de 0 a 1: resultado em -0,5..0,5.
fn perto(x: f32) -> f32 {
    x - piso(x + 0.5) as f32
}
/// Seno com o ângulo em voltas, sem trigonometria.
fn seno(voltas: f32) -> f32 {
    let x = fracao(voltas);
    let p = if x < 0.5 { 16.0 * x * (0.5 - x) } else { -16.0 * (x - 0.5) * (1.0 - x) };
    p * (0.775 + 0.225 * p.abs())
}
/// Perfil redondo de fio e pedrinha: 1 no meio, 0 em |x| >= 1.
fn domo(x: f32) -> f32 {
    (1.0 - x * x).max(0.0).sqrt()
}
/// Corte de um risco feito em massa mole: -1 no fundo, uma rebarba dos lados, 0 além de |y| = 2,2.
fn risco(y: f32) -> f32 {
    let k = (1.0 - y * y / 4.8).max(0.0);
    (y * y - 1.0) * k * k * k
}
/// Rumo sorteado, sem trigonometria: tangente do meio ângulo por polinômio, círculo por fração.
fn rumo(d: &mut Dado) -> Vec2 {
    let h = d.u();
    let x = (h >> 9) as f32 / 4_194_304.0 - 1.0;
    let t = x * (std::f32::consts::FRAC_PI_4 + x * x * (0.1615 + 0.0531 * x * x));
    let k = 2.0 / (1.0 + t * t);
    vec2(k - 1.0, k * t) * if h & 1 == 0 { 1.0 } else { -1.0 }
}
/// `v` nos eixos de `e`: x ao longo, y através.
fn eixos(e: Vec2, v: Vec2) -> Vec2 {
    vec2(e.dot(v), e.perp_dot(v))
}

/// Empurra a amostra com ruído de `n` células e `forca` texels, para nada sair reto demais.
fn torcer(uv: Vec2, n: i32, oitavas: u32, forca: f32, s: u32) -> Vec2 {
    uv + vec2(nuvem(uv, n, n, oitavas, s), nuvem(uv, n, n, oitavas, s ^ 0x5A5A)) * (forca / LADO)
}

/// Um sorteio por texel, -1..1. Material espelhado soma `chuvisco * 0.0008 / relevo` à altura: a normal só tem
/// 8 bits, e sem isto a ondulação rasa vira escada no brilho.
fn chuvisco(uv: Vec2, s: u32) -> f32 {
    let texel = |x: f32| piso(x * LADO).rem_euclid(LADO as i32);
    h2(texel(uv.x), texel(uv.y), s) * 2.0 - 1.0
}

/// Ruído esticado num rumo de números inteiros, que por isso continua emendando: `m` células ao
/// longo de `e` e `n` através.
fn listras(uv: Vec2, e: (f32, f32), m: i32, n: i32, s: u32) -> f32 {
    ruido_grade(vec2((uv.x * e.0 + uv.y * e.1) * m as f32, (uv.y * e.0 - uv.x * e.1) * n as f32), m, n, s)
}

/// Emaranhado fechado de fibras finas em oito rumos, as de cima cobrindo as de baixo. Quase sempre 0,3..1.
fn emaranhado(uv: Vec2, s: u32) -> f32 {
    const RUMOS: [((f32, f32), i32, i32); 8] = [((1.0, 0.0), 7, 72), ((0.0, 1.0), 7, 72), ((1.0, 1.0), 5, 51), ((1.0, -1.0), 5, 51), ((2.0, 1.0), 3, 32), ((1.0, 2.0), 3, 32), ((2.0, -1.0), 3, 32), ((1.0, -2.0), 3, 32)];
    let w = torcer(uv, 5, 2, 12.0, s);
    let vez = nuvem(uv, 7, 7, 1, s + 9);
    // Cada fibra corre por onde o ruído esticado passa por zero; `vez` troca quem fica por cima.
    let fibra = |(k, (e, m, n)): (usize, ((f32, f32), i32, i32))| (1.0 - 2.9 * listras(w, e, m, n, s + 1 + k as u32).abs()) * (0.74 + 0.26 * seno(k as f32 * 0.37 + vez));
    RUMOS.into_iter().enumerate().map(fibra).fold(0.0, f32::max)
}

/// Chama `f(v, dado)` para as peças perto do ponto: uma por célula de uma grade que dá a volta.
/// `v` vai do centro da peça ao ponto. Peça com até `alc` células de raio nunca sai cortada.
#[inline]
fn vizinhas(uv: Vec2, grade: [i32; 2], alc: [i32; 2], s: u32, mut f: impl FnMut(Vec2, Dado)) {
    let n = vec2(grade[0] as f32, grade[1] as f32);
    let (p, k) = (uv * n, LADO / n);
    let (i, j) = (piso(p.x), piso(p.y));
    for y in j - alc[1]..=j + alc[1] {
        for x in i - alc[0]..=i + alc[0] {
            let h = sorteio2(x.rem_euclid(grade[0]), y.rem_euclid(grade[1]), s);
            let c = vec2(x as f32 + (h & 0xFFFF) as f32 / 65_536.0, y as f32 + (h >> 16) as f32 / 65_536.0);
            f((p - c) * k, Dado::novo(h as u64));
        }
    }
}

/// As peças de `vizinhas` a menos de `raio` do ponto, da mais alta para a mais baixa, até `f`
/// devolver `true` (o ponto já está coberto).
fn empilhadas(uv: Vec2, grade: [i32; 2], alc: [i32; 2], raio: f32, s: u32, mut f: impl FnMut(Vec2, &mut Dado) -> bool) {
    let mut l: [(f32, Vec2, Dado); 25] = std::array::from_fn(|_| (0.0, Vec2::ZERO, Dado::novo(0)));
    let mut n = 0;
    vizinhas(uv, grade, alc, s, |v, mut d| {
        if v.length_squared() < raio * raio {
            let mut k = n;
            l[n] = (d.f(), v, d);
            n += 1;
            while k > 0 && l[k - 1].0 < l[k].0 {
                l.swap(k - 1, k);
                k -= 1;
            }
        }
    });
    for (_, v, d) in &mut l[..n] {
        if f(*v, d) {
            return;
        }
    }
}

/// Peças empilhadas vistas de cima, somadas da mais alta para a mais baixa.
struct Monte {
    a: Amostra,
    /// Quanto do ponto ainda está descoberto.
    falta: f32,
    /// Luz que chega às peças de baixo.
    luz: f32,
}

impl Monte {
    fn novo() -> Self {
        Monte { a: Amostra { cor: Vec3::ZERO, alt: 0.0, rug: 0.0, tinta: 0.0 }, falta: 1.0, luz: 1.0 }
    }
    /// Põe uma peça por baixo das que já estão. `fora` = distância do ponto à borda dela (negativa
    /// dentro); a sombra que ela faz em volta alcança `larg` texels com força `forca`.
    fn por(&mut self, fora: f32, larg: f32, forca: f32, p: Amostra) {
        let k = self.falta * (0.5 - fora).clamp(0.0, 1.0);
        self.a.cor += p.cor * (self.luz * k);
        self.a.alt += p.alt * k;
        self.a.rug += p.rug * k;
        self.a.tinta += p.tinta * k;
        self.falta -= k;
        let s = (1.0 - fora.max(0.0) / larg).max(0.0);
        self.luz *= 1.0 - forca * s * s;
    }
    fn cheio(&self) -> bool {
        self.falta < 0.01
    }
    /// O que aparece no fundo, entre as peças.
    fn fundo(mut self, p: Amostra) -> Amostra {
        self.por(-9.0, 1.0, 0.0, p);
        self.a
    }
}

/// Troca o material tingido `a` por `b`, de cor própria, conforme `k` vai de 0 a 1 (dê uns 5 texels a
/// essa rampa). Misturar cor e tinta em separado deixaria um fio claro na divisa; por isso a cor do meio
/// do caminho sai da conta que dá a mistura certa numa peça de cor `peca`, a mais comum do material.
fn revelar(a: Amostra, b: Amostra, k: f32, peca: Vec3) -> Amostra {
    let m = degrau(0.1, 0.9, k);
    let tinta = a.tinta * (1.0 - m);
    Amostra { cor: (a.cor * Vec3::ONE.lerp(peca, a.tinta)).lerp(b.cor, m) / Vec3::ONE.lerp(peca, tinta), alt: mistura(a.alt, b.alt, m), rug: mistura(a.rug, b.rug, m), tinta }
}

/// Fios soltos em toda direção, `n` por lado da grade, com meio comprimento `c` e meia largura `l`.
/// Devolve a altura do fio de cima (0 = nenhum) e o tom dele (-1..1).
fn fios(uv: Vec2, n: i32, c: f32, l: f32, chance: f32, s: u32) -> (f32, f32) {
    let mut r = (0.0f32, 0.0);
    vizinhas(uv, [n, n], [1, 1], s, |v, mut d| {
        if v.length_squared() < c * c && d.chance(chance) {
            let q = eixos(rumo(&mut d), v) / c;
            let y = (q.y + d.mm(0.5) * (q.x * q.x - 0.4)) * c / l;
            if y.abs() < 1.0 {
                let h = d.entre(0.35, 1.0) * domo(y) * (1.0 - q.x.powi(4));
                if h > r.0 {
                    r = (h, d.mm(1.0));
                }
            }
        }
    });
    r
}

/// Marcas de dedo: quanto a polpa apertou o ponto (0..1) e a linha da digital ali (-1..1).
fn dedos(uv: Vec2, n: i32, chance: f32, s: u32) -> (f32, f32) {
    let (mut marca, mut linha) = (0.0f32, 0.0);
    let (treme, falha) = (nuvem(uv, 8, 8, 2, s) * 0.06, nuvem(uv, 14, 14, 2, s + 1));
    vizinhas(uv, [n, n], [1, 1], s, |v, mut d| {
        if d.chance(chance) {
            let r = d.entre(54.0, 74.0);
            let q = eixos(rumo(&mut d), v) / r;
            let m = degrau(1.0, 0.35, q.x * q.x * 1.9 + q.y * q.y + falha * 0.22) * d.entre(0.45, 1.0);
            if m > 0.0 {
                // Laço: arcos por cima do miolo, linhas que descem pelos lados.
                let y = q.y - d.entre(-0.2, 0.3);
                let raio = vec2(q.x, if y < 0.0 { y } else { y * 0.25 }).length() + treme;
                linha = mistura(linha, seno(raio * r / 6.6), m);
                marca = marca.max(m);
            }
        }
    });
    (marca, linha * marca)
}

/// Pedrinha rolada de raio `r`: distância até a borda e altura 0..1.
fn seixo(v: Vec2, r: f32, d: &mut Dado) -> (f32, f32) {
    let q = eixos(rumo(d), v) / r;
    let q = vec2(q.x, q.y * d.entre(1.05, 1.6));
    let k = q.length() * (1.0 + 0.16 * ruido_grade(q * 1.3 + 40.0, SOLTO, SOLTO, d.u()));
    ((k - 1.0) * r, domo(k))
}

/// Distância de `v` à borda de um retângulo de meia medida `meia` e canto de raio `r`; negativa dentro.
fn retangulo(v: Vec2, meia: Vec2, r: f32) -> f32 {
    let q = v.abs() - meia + r;
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - r
}

/// Um bloco assentado em fileiras: U sobe de uma fileira para a outra, V corre ao longo dela.
struct Bloco {
    /// Do centro do bloco ao ponto, em texels.
    v: Vec2,
    /// Metade do tamanho dele, de divisa a divisa.
    meia: Vec2,
    fil: i32,
    d: Dado,
}

/// `fil` fileiras com `n` blocos cada; as ímpares começam `desvio` de bloco adiante. `solto` 0 = todos
/// iguais, 1 = cada um de uma medida.
fn fileiras(uv: Vec2, fil: i32, n: i32, desvio: f32, solto: f32, s: u32) -> Bloco {
    // As duas divisas em volta do ponto e o número do vão entre elas.
    let vao = |x: f32, n: i32, s: u32| {
        let divisa = |k: i32| k as f32 + (h2(k.rem_euclid(n), 0, s) - 0.5) * 0.66 * solto;
        let k = piso(x);
        let k = k - i32::from(x < divisa(k)) + i32::from(x >= divisa(k + 1));
        (divisa(k), divisa(k + 1), k.rem_euclid(n))
    };
    let x = uv.x * fil as f32;
    let (a, b, i) = vao(x, fil, s);
    let y = uv.y * n as f32 + desvio * (i % 2) as f32;
    let (c, e, j) = vao(y, n, s + 1 + i as u32);
    let t = vec2(LADO / fil as f32, LADO / n as f32);
    Bloco { v: (vec2(x, y) - vec2(a + b, c + e) * 0.5) * t, meia: vec2(b - a, e - c) * 0.5 * t, fil: i, d: Dado::novo(sorteio2(i, j, s) as u64) }
}

/// Líquen em crosta: pintas miúdas que crescem em bando até se juntar, `n` por lado. Devolve a rampa de
/// `revelar` (0..1) e a cor própria delas.
fn liquen(uv: Vec2, n: i32, s: u32) -> (f32, Vec3) {
    let bando = nuvem(uv, 3, 3, 3, s + 2) * 24.0 - 15.0;
    // Quantos texels faltam até a borda da união das pintas, e o sorteio da que manda no ponto.
    let mut k = (-9.0f32, 0.0);
    vizinhas(torcer(uv, 24, 3, 6.0, s), [n, n], [1, 1], s + 1, |v, mut d| {
        let id = d.f();
        let dentro = bando + id * 11.0 - v.length();
        if dentro > k.0 {
            k = (dentro, id);
        }
    });
    let miudo = nuvem(uv, 70, 70, 2, s + 3);
    let base = tom(nuvem(uv, 4, 4, 1, s + 4) * 2.0 + k.1 * 0.5, vec3(0.25, 0.28, 0.20), vec3(0.31, 0.27, 0.15));
    ((k.0 / 5.0 + 1.0).clamp(0.0, 1.0), base * (0.88 + 0.30 * miudo + 0.014 * k.0.min(12.0)))
}

// ---------- massa, pele e lã ----------

fn barro(uv: Vec2) -> Amostra {
    let bossa = nuvem(uv, 3, 3, 3, 1);
    // Massa alisada com o dedo: estrias largas, que mudam de rumo de uma mancha para outra.
    let estria = mistura(listras(uv, (2.0, 1.0), 2, 26, 2), listras(uv, (1.0, -1.0), 3, 40, 3), degrau(-0.2, 0.2, bossa));
    let caroco = nuvem(uv, 13, 13, 3, 7);
    let mut alt = 0.56 + bossa * 0.19 + caroco * 0.040 + estria * 0.022 + nuvem(uv, 80, 80, 1, 4) * 0.007;
    let mut claro = 1.0 + bossa * 0.045 + caroco * 0.02 + estria * 0.015;
    vizinhas(uv, [7, 7], [1, 1], 5, |v, mut d| match d.indice(7) {
        // Amassado raso, de borda mais viva de um lado.
        0..=2 => {
            let r = d.entre(14.0, 60.0);
            let q = eixos(rumo(&mut d), v) * vec2(1.0, 1.4) / r;
            alt -= degrau(1.0, mistura(0.7, 0.0, degrau(-0.6, 0.6, q.x)), q.length()) * (0.03 + r * 0.0018);
        }
        // Risco de estaca.
        3 => {
            let (c, l) = (d.entre(24.0, 72.0), d.entre(1.6, 4.5));
            let q = eixos(rumo(&mut d), v) / c;
            alt += risco((q.y + d.mm(0.3) * q.x * q.x) * c / l) * degrau(1.0, 0.6, q.x.abs()) * l * 0.011;
        }
        // Farelo grudado ou furinho de ar.
        4 | 5 => {
            let k = domo(v.length() / d.entre(1.6, 4.4)) * if d.chance(0.6) { 1.0 } else { -1.0 };
            alt += k * 0.06;
            claro += k * 0.10;
        }
        _ => {}
    });
    let (marca, linha) = dedos(uv, 4, 0.62, 6);
    alt += linha * 0.021 - marca * 0.10;
    let rug = 0.52 + nuvem(uv, 6, 6, 2, 8) * 0.06 - marca * 0.08 + linha * 0.03;
    Amostra::nova(cinza(claro + linha * 0.03 - marca * 0.025), alt, rug)
}

fn pele(uv: Vec2) -> Amostra {
    let mancha = nuvem(uv, 4, 4, 4, 11);
    let bossa = nuvem(uv, 6, 6, 3, 12);
    let mut poro = 0.0f32;
    vizinhas(uv, [40, 40], [1, 1], 13, |v, mut d| {
        if d.chance(0.55) {
            poro = poro.max(degrau(1.0, 0.0, v.length() / d.entre(1.6, 4.0)) * d.entre(0.4, 1.0));
        }
    });
    let vinco = degrau(0.20, 0.0, favo(torcer(uv, 16, 2, 10.0, 14), 26, 44, 1.0, 15).borda) * degrau(-0.4, 0.8, nuvem(uv, 5, 5, 1, 16));
    let (marca, linha) = dedos(uv, 3, 0.4, 17);
    let grao = nuvem(uv, 120, 120, 1, 19);
    let alt = 0.55 + bossa * 0.15 - poro * 0.05 - vinco * 0.030 + linha * 0.008 - marca * 0.05 + grao * 0.007;
    let cor = vec3(1.0 + mancha * 0.045, 1.0 - mancha * 0.055, 1.0 - mancha * 0.07) * (1.0 - poro * 0.09 - vinco * 0.045 + grao * 0.012);
    Amostra::nova(cor, alt, 0.55 + nuvem(uv, 5, 5, 2, 18) * 0.06 + poro * 0.12 - marca * 0.06)
}

fn feltro(uv: Vec2) -> Amostra {
    let massa = nuvem(uv, 4, 4, 4, 21);
    let la = emaranhado(uv, 22);
    let (fio, tomf) = fios(uv, 12, 40.0, 1.3, 0.8, 32);
    // Bolinhas de uso e covas da agulha.
    let mut bola = 0.0f32;
    vizinhas(uv, [9, 9], [1, 1], 33, |v, mut d| {
        let k = v.length() / d.entre(6.0, 24.0);
        bola += degrau(1.0, 0.0, k) * if d.chance(0.45) { 1.0 } else { -0.8 };
    });
    // Tufos de lã que a agulha não misturou por igual.
    let tufo = nuvem(torcer(uv, 9, 2, 12.0, 34), 17, 17, 2, 35);
    let alt = 0.32 + massa * 0.17 + la * 0.14 + bola * 0.065 + tufo * 0.04 + fio * 0.06;
    Amostra::nova(cinza(0.72 + la * 0.36 + massa * 0.06 + bola * 0.04 + tufo * 0.07 + fio * (0.14 + tomf * 0.10)), alt, 0.94)
}

fn trico(uv: Vec2) -> Amostra {
    // Ponto meia: cada malha são dois grãos deitados em V, e as carreiras sobem ao longo de U.
    const COL: i32 = 10;
    const FIL: i32 = 15;
    let w = torcer(uv, 3, 2, 4.0, 31);
    let p = w * vec2(FIL as f32, COL as f32);
    let (fil, col) = (piso(p.x), piso(p.y));
    let y = p.y - col as f32 - 0.5;
    let (mut z, mut claro) = (0.0f32, 0.0);
    for k in fil - 1..=fil + 1 {
        let h = sorteio2(k.rem_euclid(FIL), col.rem_euclid(COL) * 2 + i32::from(y > 0.0), 32);
        let r = |b: u32| ((h >> b) & 255) as f32 / 255.0 - 0.5;
        let v = vec2((p.x - k as f32 - 0.5 + r(0) * 0.10) * LADO / FIL as f32, (y.abs() - 0.25 + r(8) * 0.03) * LADO / COL as f32);
        let q = eixos(vec2(0.905, 0.425), v) / vec2(29.0, 11.6 + r(16) * 1.6);
        let alto = domo(q.length());
        if alto > z {
            // Fios torcidos dentro do grão.
            let torcao = seno(q.x * 2.1 + q.y * 0.85 + r(8)) + 0.6 * ruido_grade(vec2(q.x * 3.0 + 50.0, (q.y + q.x * 0.7) * 5.0 + 50.0), SOLTO, SOLTO, h);
            z = alto;
            claro = torcao * 0.05 + r(24) * 0.10;
        }
    }
    let la = emaranhado(uv, 33);
    let (fio, _) = fios(uv, 9, 54.0, 1.2, 0.5, 43);
    let alt = 0.10 + z * 0.62 + claro * 0.45 * z + la * 0.05 + fio * 0.05;
    Amostra::nova(cinza(0.50 + z * 0.52 + claro + la * 0.10 + fio * 0.10), alt, 0.93)
}

/// Mechas que correm sem fim ao longo de U, `n` por volta de V: ondulam, engrossam, afinam e passam umas
/// por cima das outras. Devolve a altura (1 no lombo da mecha, 0 na fresta), a folga até a mecha de baixo
/// (0 na emenda das duas) e a linha do fio, contada em mechas.
fn mechas(uv: Vec2, n: i32, s: u32) -> (f32, f32, f32) {
    let p = uv.y * n as f32;
    let (mut cima, mut baixo, mut linha) = (0.0f32, 0.0f32, 0.0);
    for j in piso(p) - 2..=piso(p) + 2 {
        let k = j.rem_euclid(n) as f32;
        let r1 = |f: i32, s: u32| ruido_grade(vec2(uv.x * f as f32, k * 5.0 + 0.5), f, n * 5, s);
        let y = p - j as f32 - 0.5 - 0.62 * r1(2, s) - 0.24 * r1(5, s + 1);
        let meia = (0.64 + 0.32 * r1(3, s + 2)).max(0.34);
        let z = 0.85 - 0.80 * (y / meia) * (y / meia) + 0.26 * r1(2, s + 3);
        if z > cima {
            (baixo, cima, linha) = (cima, z, k * 16.0 + 8.0 + y * 3.0);
        } else {
            baixo = baixo.max(z);
        }
    }
    (cima.min(1.0), cima - baixo, linha)
}

fn barba(uv: Vec2) -> Amostra {
    let w = uv + vec2(0.0, nuvem(uv, 2, 2, 2, 41) * 0.022);
    let (grande, _, _) = mechas(w, 7, 42);
    let (mecha, folga, linha) = mechas(w, 22, 46);
    // Os fios correm paralelos dentro de cada mecha; na emenda de duas e na fresta aparecem os de baixo.
    let fio = ruido_grade(vec2(w.x * 4.0, linha), 4, 22 * 16, 50) + 0.6 * ruido_grade(vec2(w.x * 7.0, linha * 2.0), 7, 22 * 32, 51);
    let fio = mistura(nuvem(w, 3, 52, 2, 52) * 1.3, fio, degrau(0.0, 0.25, folga));
    let alt = 0.06 + grande * 0.34 + mecha * 0.40 + fio * 0.07;
    Amostra::nova(cinza((0.34 + 0.72 * mecha.sqrt()) * (0.72 + 0.32 * grande) + fio * 0.12), alt, 0.72)
}

// ---------- panos e couro ----------

fn couro(uv: Vec2) -> Amostra {
    // Grão fofo de dois tamanhos: cada célula é uma almofadinha.
    let w = torcer(uv, 9, 3, 7.0, 51);
    let (g, m) = (favo(w, 46, 46, 0.95, 52), favo(w, 92, 92, 1.0, 53));
    let almofada = 1.0 - 1.9 * g.d * g.d;
    let vale = degrau(0.20, 0.0, g.borda);
    let ralado = degrau(0.15, 0.9, nuvem(uv, 7, 7, 4, 54));
    let oleo = degrau(0.0, 1.1, nuvem(uv, 3, 3, 5, 55));
    // Rugas de tanto dobrar.
    let ruga = degrau(0.16, 0.0, nuvem(torcer(uv, 5, 2, 16.0, 56), 2, 5, 2, 57).abs()) * degrau(0.0, 0.6, nuvem(uv, 3, 3, 1, 58));
    let forca = (0.55 + g.id * 0.45) * (1.0 - 0.55 * ralado);
    let alt = 0.46 + almofada * 0.085 * forca - vale * 0.035 * forca + (1.0 - m.d * m.d * 2.0) * 0.016 - ruga * 0.12 + nuvem(uv, 4, 4, 2, 59) * 0.12;
    let claro = (0.97 + almofada * 0.07 - vale * 0.11 * forca - ruga * 0.15) * (1.0 + ralado * 0.18) * (1.0 - oleo * 0.17);
    let cor = cinza(claro) * vec3(1.0, 1.0 + ralado * 0.03, 1.0 + ralado * 0.05);
    Amostra::nova(cor, alt, 0.47 + ralado * 0.20 - oleo * 0.10 + vale * 0.10)
}

fn jeans(uv: Vec2) -> Amostra {
    // Sarja: o urdume azul (ao longo de U) cobre três fios da trama clara e mergulha sob o quarto.
    const URD: i32 = 64;
    const TRA: i32 = 48;
    let w = torcer(uv, 7, 2, 1.6, 61);
    let (a, b) = (w.y * URD as f32, w.x * TRA as f32);
    let (i, j) = (piso(a), piso(b));
    let (y, x) = (a - i as f32 - 0.5, b - j as f32 - 0.5);
    let k = i.rem_euclid(URD);
    let t = ((i + j).rem_euclid(4) as f32 + x + 0.5) / 4.0;
    let sobe = degrau(0.02, 0.21, perto(t - 0.125).abs());
    let bucha = ruido_grade(vec2(w.x * 5.0, k as f32 * 3.0 + 0.5), 5, URD * 3, 62);
    let zu = domo(y * (1.84 - 0.12 * bucha)) * (0.18 + 0.82 * sobe);
    // Cada ponto da trama aparece mais ou menos, e um pouco deitado na diagonal da sarja.
    let zt = mistura(0.30, 0.66, h2(k, j.rem_euclid(TRA), 67)) * (1.0 - (x - y * 0.45) * (x - y * 0.45) * 4.2 - y * y * 4.0).max(0.0);
    let fibra = listras(uv, (3.0, 1.0), 8, 70, 63);
    // Desbote que acompanha o urdume, mais forte no alto do fio.
    let gasto = degrau(-0.9, 1.6, nuvem(uv, 3, 8, 3, 64) * 0.6 + nuvem(uv, 4, 30, 2, 65) * 0.7);
    let azul = 0.58 + 0.38 * zu + (h2(k, 0, 66) - 0.5) * 0.22 + bucha * 0.13 + fibra * 0.08 + gasto * zu * 0.26;
    let azul = Amostra::nova(cinza(azul), 0.22 + 0.42 * zu + bucha * 0.03 + fibra * 0.03, 0.90);
    let trama = Amostra::nova(vec3(0.38, 0.40, 0.42) * (0.34 + 1.1 * zt + fibra * 0.06), 0.24 + 0.42 * zt, 0.92);
    let mut r = revelar(azul, trama, ((zt - zu) / 0.34 + 0.35).clamp(0.0, 1.0) * (1.0 - sobe), JEANS);
    r.tinta *= 1.0 - gasto * zu * 0.14;
    r
}

fn linho(uv: Vec2) -> Amostra {
    // Trama simples de fios desparelhos: cada um tem grossura, cor e tremida próprias.
    const N: i32 = 26;
    let fio = |ao_longo: f32, atraves: f32, s: u32| {
        let i = piso(atraves);
        let k = i.rem_euclid(N) as f32 * 3.0 + 0.5;
        let r = |f: i32, s: u32| ruido_grade(vec2(ao_longo / N as f32 * f as f32, k), f, N * 3, s);
        // Um caroço de vez em quando engrossa o fio.
        let l = 0.30 + 0.09 * h2(i.rem_euclid(N), 2, s) + 0.07 * r(5, s) + 0.10 * degrau(0.35, 0.9, r(9, s + 1));
        let y = (atraves - i as f32 - 0.5 - 0.10 * r(6, s + 2)) / l.clamp(0.20, 0.46);
        (y, h2(i.rem_euclid(N), 1, s) - 0.5 + 0.4 * r(4, s + 3), i)
    };
    let w = uv * N as f32;
    let (ya, ta, i) = fio(w.x, w.y, 71);
    let (yb, tb, j) = fio(w.y, w.x, 75);
    // Por cima ou por baixo, alternando.
    let altura = |y: f32, t: f32, par: i32| if y.abs() < 1.0 { 0.12 + domo(y) * 0.34 + 0.20 * seno(t * 0.5 + if par % 2 == 0 { 0.5 } else { 0.0 }) } else { 0.0 };
    let (za, zb) = (altura(ya, w.x, i.rem_euclid(2)), altura(yb, w.y, j.rem_euclid(2) + 1));
    let (pelo, _) = fios(uv, 9, 54.0, 1.0, 0.6, 79);
    if za.max(zb) <= 0.0 {
        return Amostra::nova(cinza(0.26 + pelo * 0.5), 0.08 + pelo * 0.4, 0.95);
    }
    let (z, t, ao, at, s) = if za >= zb { (za, ta, w.x, ya, 80) } else { (zb, tb, w.y, yb, 81) };
    let fibra = seno(ao + at * 0.6 + t) * 0.5 + ruido_grade(vec2(ao * 2.0 + at, at * 4.0 + 60.0), N * 2, SOLTO, s);
    Amostra::nova(cinza(0.62 + 0.62 * z + t * 0.26 + fibra * 0.11 + pelo * 0.14), 0.22 + z + fibra * 0.045 + pelo * 0.05, 0.92)
}

fn lona(uv: Vec2) -> Amostra {
    // Trama simples e fechada, com tinta que entope os furos.
    const N: i32 = 168;
    let w = torcer(uv, 6, 2, 3.0, 471);
    let p = w * N as f32;
    let (i, j) = (piso(p.x), piso(p.y));
    let (x, y) = (p.x - i as f32 - 0.5, p.y - j as f32 - 0.5);
    let fio = |k: i32, ao: f32, s: u32| h2(k.rem_euclid(N), 0, s) - 0.5 + 0.7 * ruido_grade(vec2(ao / N as f32 * 6.0, k.rem_euclid(N) as f32 * 3.0 + 0.5), 6, N * 3, s + 1);
    let (tu, tv) = (fio(j, p.x, 472), fio(i, p.y, 474));
    let zu = domo(y * (1.9 - tu * 0.4)) * (0.62 + 0.38 * seno((p.x + j as f32) * 0.5));
    let zv = domo(x * (1.9 - tv * 0.4)) * (0.62 + 0.38 * seno((p.y + i as f32 + 1.0) * 0.5));
    let (z, t) = if zu > zv { (zu, tu) } else { (zv, tv) };
    // Bolsos de vento e a sombra das dobras de quando foi guardada. No alto da trama a tinta gasta e o fio
    // cru aponta, quase por igual no pano todo.
    let massa = nuvem(uv, 3, 3, 3, 476);
    let vinco = degrau(0.06, 0.0, nuvem(torcer(uv, 4, 2, 12.0, 477), 2, 2, 2, 478).abs()) * degrau(-0.4, 0.5, nuvem(uv, 4, 4, 1, 482));
    let mancha = nuvem(uv, 4, 4, 5, 480);
    let gasta = degrau(0.30, 1.20, nuvem(uv, 7, 7, 4, 479) * 0.24 + (z - 0.55) * 1.2 + t * 0.26);
    let alt = 0.34 + z * 0.20 + t * 0.03 + massa * 0.18 + vinco * 0.05;
    let pintada = Amostra::nova(cinza(0.86 + z * 0.20 + t * 0.10 + mancha * 0.06 + vinco * 0.03), alt, 0.80);
    let crua = Amostra::nova(vec3(0.52, 0.45, 0.34) * (0.70 + z * 0.40 + t * 0.16), alt, 0.94);
    revelar(pintada, crua, 0.1 + gasta * 0.20, cinza(0.3))
}

// ---------- madeira ----------

/// O desenho do tronco serrado num ponto.
struct Veio {
    /// 0 = lenho claro, 1 = linha escura do anel.
    linha: f32,
    /// Distância ao nó mais próximo, em raios dele.
    no: f32,
    /// A coordenada já desviada pelos nós, que as fibras acompanham.
    q: Vec2,
}

/// Tábua serrada ao comprido: no meio do tronco os anéis abrem em arcos de catedral, dos lados o veio
/// é reto. `meio` = altura do centro dos arcos em V; `nos` = centro em UV e raio em texels.
fn veio(uv: Vec2, meio: f32, nos: [(f32, f32, f32); 2], s: u32) -> Veio {
    /// Anéis que entram por uma ponta da tábua e saem pela outra.
    const ARCOS: i32 = 5;
    let mut q = uv + vec2(0.0, nuvem(uv, 2, 3, 2, s) * 0.014);
    let mut no = 9.0f32;
    let casca = nuvem(uv, 12, 18, 2, s + 1) * 0.10;
    for (cx, cy, r) in nos {
        let d = vec2(perto(q.x - cx), perto(q.y - cy)) * LADO;
        let k = 1.0 + vec2(d.x / (r * 3.6), d.y / (r * 2.0)).length_squared();
        q.y -= d.y / LADO / (k * k);
        no = no.min(vec2(d.x / 1.45, d.y).length() / r + casca);
    }
    let x = q.y - meio - 0.03 * seno(q.x + meio);
    let f = 7.5 * (1.0 - seno(x + 0.25)) + q.x * ARCOS as f32 + nuvem(q, 2, 5, 3, s + 2) * 0.8 + nuvem(q, 6, 40, 1, s + 3) * 0.12;
    let (i, t) = (piso(f), fracao(f));
    let linha = degrau(0.10, 0.86, t) * degrau(1.0, 0.91, t) * (0.45 + 0.55 * h2(i.rem_euclid(ARCOS), 0, s));
    Veio { linha, no, q }
}

/// Fibras e poros ao longo do veio: (fibra -1..1, poro 0..1).
fn fibras(q: Vec2, s: u32) -> (f32, f32) {
    let mut poro = 0.0f32;
    vizinhas(q, [16, 100], [1, 1], s, |v, mut d| {
        if d.chance(0.5) {
            let (x, y) = (v.x / d.entre(6.0, 22.0), v.y / d.entre(0.7, 1.1));
            if x.abs() < 1.0 && y.abs() < 1.0 {
                poro = poro.max((1.0 - x * x) * (1.0 - y * y) * d.entre(0.4, 1.0));
            }
        }
    });
    (nuvem(q, 5, 90, 2, s + 1), poro)
}

/// O miolo do nó: (quanto é nó, tom dos anéis dele, fenda no centro).
fn miolo(v: &Veio) -> (f32, f32, f32) {
    let fenda = degrau(0.16, 0.05, (nuvem(v.q, 20, 26, 1, 89) * 0.5 + (v.no - 0.35) * 0.4).abs()) * degrau(0.75, 0.45, v.no);
    (degrau(1.08, 0.90, v.no), seno(v.no * 2.8), fenda)
}

fn madeira(uv: Vec2) -> Amostra {
    let v = veio(uv, 0.52, [(0.21, 0.29, 17.0), (0.70, 0.83, 10.0)], 81);
    let (fibra, poro) = fibras(v.q, 85);
    let largo = nuvem(v.q, 2, 8, 3, 87);
    let (dentro, anel, fenda) = miolo(&v);
    let aro = degrau(0.62, 1.0, v.no) * dentro;
    // Ondas quase invisíveis da plaina, atravessadas.
    let plaina = seno(uv.x * 22.0 + nuvem(uv, 3, 5, 1, 88) * 0.5);
    let cor = tom(v.linha, vec3(1.10, 1.09, 1.07), vec3(0.76, 0.69, 0.61)) * (1.0 + fibra * 0.05 + largo * 0.06 - poro * 0.22) * (1.0 - degrau(2.4, 1.0, v.no) * 0.22);
    let cor = cor.lerp(vec3(0.64, 0.50, 0.39) * (1.0 + anel * 0.10) * (1.0 - aro * 0.45) * (1.0 - fenda * 0.6), dentro);
    let alt = 0.60 + v.linha * 0.018 + fibra * 0.012 - poro * 0.07 + plaina * 0.003 + dentro * (0.02 * anel - 0.02) - aro * 0.06 - fenda * 0.18;
    Amostra::nova(cor, alt, 0.68 - v.linha * 0.08 + poro * 0.1 - dentro * 0.12)
}

/// Rachas compridas ao longo de U: fundura 0..1. A ponta some afinando, sem serrilhar.
fn rachas(q: Vec2, grade: [i32; 2], chance: f32, larg: f32, s: u32) -> f32 {
    let mut r = 0.0f32;
    let treme = nuvem(q, 14, 14, 3, s) * 3.0;
    vizinhas(q, grade, [1, 1], s, |v, mut d| {
        if d.chance(chance) {
            let x = v.x / (LADO / grade[0] as f32 * d.entre(0.45, 0.98));
            if x.abs() < 1.0 {
                let l = larg * d.entre(0.4, 1.0) * (1.0 - x * x);
                r = r.max(degrau(1.0, 0.1, (v.y + treme + d.mm(9.0) * x).abs() / l.max(1.7)) * degrau(0.0, 1.8, l));
            }
        }
    });
    r
}

fn madeira_velha(uv: Vec2) -> Amostra {
    let v = veio(uv, 0.40, [(0.77, 0.20, 18.0), (0.30, 0.70, 11.0)], 91);
    let (fibra, poro) = fibras(v.q, 95);
    let prata = nuvem(v.q, 3, 26, 3, 97);
    let racha = rachas(v.q, [3, 9], 0.55, 5.0, 98).max(rachas(v.q, [6, 34], 0.45, 2.0, 99) * 0.7);
    let (dentro, anel, fenda) = miolo(&v);
    let cerco = degrau(0.16, 0.0, (v.no - 1.0).abs());
    // O tempo come o lenho mole e deixa a linha do anel saltada.
    let alt = 0.50 + v.linha * 0.20 + fibra * 0.07 + prata * 0.04 - poro * 0.10 + dentro * (0.07 + 0.04 * anel) - cerco * 0.14 - fenda * 0.25 - racha * 0.42;
    let cor = tom(0.5 + prata * 0.55, vec3(0.80, 0.77, 0.74), vec3(1.17, 1.18, 1.20)) * (0.94 + v.linha * 0.14 + fibra * 0.09 - poro * 0.16);
    let cor = cor * (1.0 - 0.28 * dentro - 0.24 * degrau(2.0, 1.0, v.no) - 0.22 * cerco - 0.4 * fenda) * (1.0 - racha * 0.78);
    Amostra::nova(cor, alt, 0.88)
}

fn madeira_pintada(uv: Vec2) -> Amostra {
    let v = veio(uv, 0.60, [(0.42, 0.18, 14.0), (0.87, 0.66, 10.0)], 101);
    let (fibra, poro) = fibras(v.q, 105);
    let racha = rachas(v.q, [4, 14], 0.5, 1.9, 106);
    // A tinta cai em lascas compridas, em bando, e primeiro onde já rachou.
    let bando = nuvem(uv, 3, 4, 2, 107);
    let falha = nuvem(v.q, 5, 24, 5, 108) * 0.75 + bando * 0.50 + racha * 0.35 + v.linha * 0.12 + degrau(1.8, 0.8, v.no) * 0.4;
    let beira = degrau(0.15, 0.50, falha);
    let p = uv + vec2(0.0, nuvem(uv, 3, 3, 1, 109) * 0.012);
    let pincel = nuvem(p, 3, 44, 4, 110);
    let camada = nuvem(uv, 4, 9, 4, 111);
    // Onde a mão raspa, a tinta fica mais clara e fosca.
    let gasta = degrau(0.2, 1.1, camada + pincel * 0.4);
    let tinta = Amostra::nova(cinza(0.98 + pincel * 0.13 + camada * 0.07 + gasta * 0.12 + beira * 0.08 - racha * 0.40), 0.62 + pincel * 0.022 + v.linha * 0.015 + beira * 0.08 - racha * 0.18, 0.48 + pincel * 0.07 + beira * 0.14 + gasta * 0.12);
    let crua = Amostra::nova(vec3(0.27, 0.185, 0.115) * (1.06 - v.linha * 0.36 + fibra * 0.22 - poro * 0.3 - racha * 0.6), 0.40 + v.linha * 0.06 + fibra * 0.045 - racha * 0.2, 0.86);
    // Tinta vem em qualquer cor; um cinza médio erra pouco para todas.
    revelar(tinta, crua, ((falha - 0.52) / 0.15).clamp(0.0, 1.0), cinza(0.12))
}

fn corte(uv: Vec2) -> Amostra {
    const R: f32 = 230.0;
    let p = (uv - 0.5) * LADO;
    let k = p.length() / R;
    if k > 1.03 {
        return Amostra::nova(cinza(1.0), 0.5, 0.8);
    }
    // Medula fora do centro; os anéis se ajeitam até acompanhar a casca.
    let c = p - vec2(26.0, -17.0) * (1.0 - k);
    let a = c.y.atan2(c.x) / TAU;
    let raio = c.length() / R;
    let torto = nuvem(vec2(a, 0.3), 5, 1, 3, 121) * 0.035 + nuvem(uv, 5, 5, 3, 122) * 0.010;
    let f = (raio * (1.0 + torto)).max(0.0).powf(0.88) * 17.0;
    let (i, t) = (piso(f), fracao(f));
    let linha = degrau(0.25, 0.9, t) * degrau(1.0, 0.92, t) * (0.45 + 0.55 * h2(i, 3, 123));
    let raios = nuvem(vec2(a, raio), 150, 3, 1, 124);
    let serra = seno(p.dot(vec2(0.31, 0.95)) / 11.0 + nuvem(uv, 3, 3, 1, 125) * 0.7) * degrau(-0.2, 0.5, nuvem(uv, 4, 4, 2, 126));
    // Rachas do meio para fora e umas da casca para dentro: (ângulo, começo, fim, largura).
    let mut racha = 0.0f32;
    let treme = nuvem(uv, 9, 9, 2, 127) * 5.0;
    for (onde, ini, fim, l) in [(0.11, 0.0, 0.52, 3.0), (0.43, 0.0, 0.36, 2.6), (0.76, 0.0, 0.44, 2.8), (0.31, 1.0, 0.18, 8.0), (0.62, 1.0, 0.70, 4.0), (0.92, 1.0, 0.78, 3.0)] {
        let t = (raio - fim) / (ini - fim);
        if t > 0.0 {
            let largo = l * t.sqrt();
            racha = racha.max(degrau(1.0, 0.3, (perto(a - onde) * TAU * raio * R + treme).abs() / largo.max(1.1)) * degrau(0.0, 1.3, largo));
        }
    }
    let cerne = degrau(0.62, 0.48, raio + torto);
    let casca = degrau(0.945, 0.965, k);
    let mut cor = tom(linha, vec3(1.10, 1.08, 1.04), vec3(0.74, 0.64, 0.53)) * (1.0 + raios * 0.07 + serra * 0.03) * Vec3::ONE.lerp(vec3(0.90, 0.80, 0.72), cerne);
    cor = cor.lerp(vec3(0.36, 0.30, 0.26) * (1.0 + raios * 0.25), casca) * (1.0 - racha * 0.80);
    let alt = 0.55 + linha * 0.06 + raios * 0.025 + serra * 0.022 - racha * 0.40 - casca * (0.10 - raios * 0.06);
    let fora = degrau(1.0, 1.02, k);
    Amostra::nova(cor.lerp(Vec3::ONE, fora), mistura(alt, 0.5, fora), 0.80)
}

fn casca(uv: Vec2) -> Amostra {
    let w = torcer(uv, 7, 3, 10.0, 131);
    // Os sulcos seguem o zero de ruídos esticados: linhas compridas que se abrem e se juntam. Os
    // grandes separam as cristas; os menores as racham.
    let (a, b) = (nuvem(w, 2, 7, 2, 132).abs(), nuvem(w, 4, 19, 2, 133).abs());
    let (fundo, risca) = (degrau(0.0, 0.20, a), degrau(0.0, 0.16, b));
    let quebra = degrau(0.0, 0.13, favo(w, 9, 13, 1.0, 134).borda);
    // Lascas em degraus, como cartão molhado.
    let n = nuvem(w, 7, 22, 2, 135) * 1.2 + a * 1.6;
    let lasca = degrau(0.0, 0.35, fracao(n)) * degrau(1.0, 0.72, fracao(n)) - fracao(n) * (1.0 - fracao(n));
    let (fibra, grao) = (nuvem(w, 9, 66, 2, 136), nuvem(uv, 60, 90, 2, 137));
    let crista = fundo * (0.38 + 0.28 * a.min(0.9) + 0.15 * risca + 0.09 * quebra + 0.10 * lasca);
    // No fundo do sulco aparece a fibra nua, mais marcada.
    let fibra = fibra * (1.0 + 1.6 * (1.0 - fundo));
    let alt = 0.06 + crista + fibra * 0.045 + grao * 0.030;
    let quente = nuvem(uv, 4, 7, 2, 138);
    let cor = tom(fundo * (0.45 + 0.40 * risca + 0.15 * quebra), vec3(0.34, 0.28, 0.24), cinza(1.0)) * (0.80 + 0.34 * a.min(0.9) + 0.16 * lasca + fibra * 0.15 + grao * 0.11);
    let verde = degrau(0.1, 0.9, nuvem(uv, 3, 4, 4, 139)) * fundo;
    let cor = cor * vec3(1.0 + quente * 0.06 - verde * 0.12, 1.0 + verde * 0.10, 1.0 - quente * 0.06 - verde * 0.12);
    let (l, cl) = liquen(uv, 24, 140);
    // Nas rachas o líquen só escurece; recortado ali, ele ganharia um contorno claro.
    let cl = cl * (0.25 + 0.55 * risca + lasca * 0.25 + fibra * 0.2 + grao * 0.15);
    revelar(Amostra::nova(cor, alt, 0.92), Amostra::nova(cl, alt + 0.02, 0.92), l * degrau(0.1, 0.8, fundo), CASCA)
}

// ---------- pedra, chão e mata ----------

fn pedra(uv: Vec2) -> Amostra {
    let w = torcer(uv, 6, 4, 14.0, 141);
    let massa = nuvem(uv, 4, 4, 5, 143);
    // Lascas: conchas rasas com quina viva entre uma e outra, em dois tamanhos.
    let (f, m) = (favo(w, 5, 5, 1.0, 144).d, favo(w, 13, 13, 1.0, 145).d);
    let lasca = f * f * 0.80 + m * m * 0.24;
    // Grão de cristal: cada um com seu tom.
    let c = favo(uv, 92, 92, 1.0, 146);
    let (tomc, grao) = (c.id - 0.5, nuvem(uv, 50, 50, 3, 147));
    let mineral = degrau(0.88, 0.97, c.id) - degrau(0.12, 0.03, c.id) * 1.3;
    let g = favo(torcer(uv, 9, 3, 9.0, 148), 3, 3, 1.0, 149);
    let racha = degrau(0.018, 0.002, g.borda) * degrau(-0.1, 0.5, nuvem(uv, 4, 4, 1, 150));
    let furo = degrau(0.34, 0.05, favo(uv, 30, 30, 1.0, 151).d) * degrau(0.3, 1.0, nuvem(uv, 5, 5, 2, 152));
    let alt = 0.20 + lasca + massa * 0.10 + grao * 0.040 + tomc * 0.025 - racha * 0.24 - furo * 0.13;
    let claro = 0.88 + lasca * 0.34 + massa * 0.08 + grao * 0.08 + tomc * 0.14 + mineral * 0.18 - racha * 0.5 - furo * 0.28;
    let base = Amostra::nova(cinza(claro) * vec3(1.0 + massa * 0.025, 1.0, 1.0 - massa * 0.035), alt, 0.88 - mineral.max(0.0) * 0.25);
    let (l, cl) = liquen(uv, 20, 153);
    revelar(base, Amostra::nova(cl * (1.0 + grao * 0.16 + tomc * 0.2 - racha * 0.7), alt + 0.02, 0.94), l, PEDRA)
}

fn musgo(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    // Almofadas com fresta entre elas; cada uma puxa para um verde.
    let almofada = favo(torcer(uv, 6, 3, 14.0, 161), 5, 5, 1.0, 162);
    let monte = (1.0 - almofada.d * almofada.d * 1.1).max(0.0) * degrau(-0.02, 0.22, almofada.borda);
    let tufo = vec3(0.88, 0.96, 1.06).lerp(vec3(1.06, 1.02, 0.90), almofada.id);
    for (n, nivel) in [(24, 1.0), (26, 0.66), (28, 0.38)] {
        if m.cheio() {
            return m.a;
        }
        empilhadas(uv, [n, n], [1, 1], 18.2, 163 + n as u32, |v, d| {
            // Estrela de oito folhinhas pontudas, um pouco em redemoinho.
            let r = d.entre(12.0, 18.0);
            let e = rumo(d);
            let v = v + v.perp() * v.length() / r * d.mm(0.5);
            let (mut fora, mut t) = (9.0f32, 0.0);
            for g in [vec2(1.0, 0.0), vec2(0.707, 0.707), vec2(0.0, 1.0), vec2(-0.707, 0.707)] {
                let q = eixos(e.rotate(g), v);
                let x = (q.x / (r * d.entre(0.65, 1.0))).abs();
                let b = q.y.abs() - 3.1 * (1.0 - x) * (0.4 + 2.2 * x).min(1.0);
                if b < fora {
                    (fora, t) = (b, x.min(1.0));
                }
            }
            let claro = (0.54 + 0.46 * nivel) * (0.72 + 0.32 * t + d.mm(0.08)) * (0.50 + 0.52 * monte);
            let verde = tufo * vec3(0.92 + 0.16 * t, 0.97 + 0.08 * t, 1.0);
            m.por(fora, 3.5, 0.38, Amostra::nova(verde * claro, 0.12 + nivel * 0.20 + monte * 0.40 + t * 0.05, 0.88));
            m.cheio()
        });
    }
    m.fundo(Amostra::nova(vec3(0.25, 0.27, 0.24), 0.04 + monte * 0.25, 0.95))
}

fn terra(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    let massa = nuvem(uv, 3, 3, 4, 171);
    // Palhinhas e raízes por cima de tudo.
    empilhadas(uv, [7, 7], [1, 1], 26.0, 172, |v, d| {
        if d.chance(0.42) {
            let (c, l) = (d.entre(5.0, 23.0), d.entre(0.6, 1.3));
            let q = eixos(rumo(d), v);
            let y = q.y + d.mm(0.016) * q.x * q.x;
            let cor = *d.escolhe(&[vec3(1.75, 1.95, 1.9), vec3(1.45, 1.5, 1.4), vec3(0.62, 0.58, 0.6)]);
            m.por((y.abs() - l).max(q.x.abs() - c), 3.0, 0.35, Amostra::nova(cor * (0.72 + 0.3 * domo(y / l)), 0.64, 0.8));
        }
        m.cheio()
    });
    empilhadas(uv, [10, 10], [1, 1], 20.0, 173, |v, d| {
        if d.chance(0.30) {
            let r = d.entre(2.5, 13.0) * d.entre(0.5, 1.0);
            let (fora, z) = seixo(v, r, d);
            let cor = *d.escolhe(&[vec3(1.25, 1.32, 1.42), vec3(1.05, 1.08, 1.12), vec3(1.45, 1.38, 1.28), vec3(0.78, 0.8, 0.85)]);
            m.por(fora, 5.0, 0.45, Amostra::nova(cor * (0.70 + 0.36 * z), 0.46 + z * 0.30, 0.74));
        }
        m.cheio()
    });
    if m.cheio() {
        return m.a;
    }
    // Torrões quebradiços de três tamanhos; onde muita gente pisou, a terra alisa.
    let w = torcer(uv, 20, 2, 4.5, 174);
    let solto = degrau(-0.7, 0.5, massa + nuvem(uv, 9, 9, 2, 175) * 0.5);
    let (mut alt, mut claro) = (0.0, 0.0);
    for (n, k, s) in [(15, 0.30, 176), (34, 0.20, 177), (76, 0.12, 178)] {
        let f = favo(w, n, n, 1.0, s);
        let z = degrau(0.02, 0.20 + 0.15 * f.id, f.borda) * degrau(0.35, 0.9, f.id);
        alt += z * k * solto;
        // Torrão grande sobe mais, mas não clareia mais: de longe, os claros virariam desenho repetido.
        claro += ((z * 0.9 - 0.25) * solto + (f.id - 0.5) * 0.35) * k.min(0.15);
    }
    let grao = nuvem(uv, 80, 80, 3, 179);
    let racha = degrau(0.034, 0.006, favo(torcer(uv, 9, 3, 11.0, 180), 6, 6, 1.0, 181).borda) * degrau(0.1, 0.8, nuvem(uv, 3, 3, 2, 182)) * (1.0 - solto * 0.7);
    // Pó claro onde pisam, terra úmida e escura entre os torrões.
    let umido = nuvem(uv, 5, 5, 4, 183);
    let cor = cinza(0.97 + massa * 0.05 - umido * 0.07 + claro + grao * 0.09 - racha * 0.40) * vec3(1.0 + massa * 0.03, 1.0, 1.0 - massa * 0.04);
    m.fundo(Amostra::nova(cor, 0.34 + massa * 0.07 + alt + grao * 0.035 - racha * 0.20, 0.94))
}

/// Uma folha seca caída no monte. `tam` = comprimento médio, `nivel` = altura e luz da camada.
fn folha_seca(m: &mut Monte, v: Vec2, d: &mut Dado, tam: f32, nivel: f32) {
    let c = tam * d.entre(0.72, 1.12);
    let mut q = eixos(rumo(d), v) / c;
    q.x += 0.5;
    q.y += d.mm(0.5) * q.x * (1.0 - q.x);
    let (especie, h) = (d.f(), d.u());
    let rasgo = ruido_grade(q * 9.0 + 60.0, SOLTO, SOLTO, h);
    // Contorno: `fora` em fração do comprimento, `t` ao longo do eixo, `s` através (0 = nervo, 1 = borda).
    let (mut fora, mut t, mut s, mut eixo) = (9.0f32, 0.0, 1.0, 1.0f32);
    let mut lobo = |q: Vec2, meia: f32| {
        let x = q.x.clamp(0.0, 1.0);
        let b = (q.y.abs() - meia).max((q.x - x).abs());
        if b < fora {
            (fora, t, s) = (b, x, (q.y.abs() / meia.max(0.02)).min(1.0));
        }
        if q.x == x {
            eixo = eixo.min(q.y.abs());
        }
    };
    let x = q.x.clamp(0.0, 1.0);
    if especie < 0.45 {
        // Faia: oval de ponta fina e borda de serra miúda.
        lobo(q, x.sqrt() * (1.0 - x) * 0.72 + 0.010 * fracao(x * 17.0) * domo(x * 2.0 - 1.0) + rasgo * 0.008);
    } else if especie < 0.72 {
        // Carvalho: lóbulos redondos.
        lobo(q, domo(x * 2.0 - 1.0) * (0.16 + 0.10 * x + 0.07 * seno(x * 4.0 - 0.05)) + rasgo * 0.010);
    } else if especie < 0.86 {
        // Bordo: cinco pontas.
        for (g, k) in [(vec2(1.0, 0.0), 1.0), (vec2(0.76, 0.65), 0.80), (vec2(0.76, -0.65), 0.80), (vec2(0.12, 0.99), 0.52), (vec2(0.12, -0.99), 0.52)] {
            let p = eixos(g, vec2(q.x - 0.08, q.y)) / (k * 0.85);
            let x = p.x.clamp(0.0, 1.0);
            lobo(p, x.sqrt() * (1.0 - x) * 0.52 + 0.035 * seno(x * 3.0) + rasgo * 0.010);
        }
    } else {
        // Salgueiro: tira comprida.
        lobo(q, x.sqrt() * (1.0 - x) * 0.32 + rasgo * 0.006);
    }
    let cabo = if q.x < 0.03 && q.x > -0.13 { q.y.abs() - 0.010 } else { 9.0 };
    let lado = perto(t * 7.0 - s * 0.9 + if q.y > 0.0 { 0.5 } else { 0.0 }).abs();
    let nervo = degrau(0.024, 0.006, eixo).max(degrau(0.15, 0.03, lado) * degrau(1.0, 0.7, s) * 0.6);
    let mancha = ruido_grade(q * 4.0 + 60.0, SOLTO, SOLTO, h ^ 3);
    let papel = ruido_grade(q * 22.0 + 60.0, SOLTO, SOLTO, h ^ 5);
    // Ocre, ferrugem, castanho, palha e um resto de verde.
    let base = *d.escolhe(&[vec3(1.24, 1.30, 1.10), vec3(1.24, 0.97, 0.90), vec3(1.08, 0.76, 0.82), vec3(0.86, 0.88, 1.10), vec3(0.72, 0.76, 0.96), vec3(1.22, 1.36, 1.42), vec3(0.88, 1.10, 0.88), vec3(1.04, 1.02, 1.02)]);
    let claro = d.entre(0.84, 1.08) - 0.20 * s * s * s + 0.15 * mancha + 0.06 * papel + 0.20 * nervo - 0.10 * degrau(0.4, 0.05, lado) * (1.0 - nervo) - 0.30 * degrau(0.55, 0.75, mancha + rasgo * 0.3);
    // A folha seca enrola: as bordas sobem e o pano entre as nervuras estufa.
    let alt = 0.10 + nivel * 0.58 + d.entre(-0.02, 0.16) * s * s + (q.x - 0.5) * d.mm(0.18) + q.y * d.mm(0.35) + nervo * 0.030 + degrau(0.05, 0.45, lado) * 0.030 + mancha * 0.03 + papel * 0.006;
    m.por(fora.min(cabo) * c, 9.0, 0.48, Amostra::nova(base * claro * (0.48 + 0.52 * nivel), alt, 0.82 + 0.1 * mancha));
}

fn folhico(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    // Agulhas de pinheiro em par e gravetos.
    empilhadas(uv, [6, 6], [1, 1], 54.0, 191, |v, d| {
        if d.chance(0.5) {
            let graveto = d.chance(0.35);
            let (c, l) = if graveto { (d.entre(18.0, 46.0), d.entre(1.3, 2.3)) } else { (d.entre(20.0, 34.0), 0.8) };
            let q = eixos(rumo(d), v);
            let par = if graveto { 0.0 } else { (q.x + c) * 0.06 * -q.y.signum() };
            let y = q.y + d.mm(0.006) * q.x * q.x + par;
            let cor = if graveto { vec3(0.50, 0.56, 0.75) } else { vec3(1.15, 1.30, 1.15) };
            m.por((y.abs() - l).max(q.x.abs() - c), 5.0, 0.4, Amostra::nova(cor * (0.72 + 0.45 * domo(y / l)), 0.88, 0.8));
        }
        m.cheio()
    });
    for (n, tam, nivel) in [(6, 90.0, 1.0), (7, 88.0, 0.70), (8, 80.0, 0.42), (8, 80.0, 0.20), (9, 72.0, 0.06)] {
        if m.cheio() {
            return m.a;
        }
        empilhadas(uv, [n, n], [1, 1], tam * 0.72, 192 + (nivel * 50.0) as u32, |v, d| {
            if d.chance(0.86) {
                folha_seca(&mut m, v, d, tam, nivel);
            }
            m.cheio()
        });
    }
    // Folha moída e fiapos no fundo.
    let (humo, moida) = (nuvem(uv, 30, 30, 3, 260), favo(torcer(uv, 20, 2, 7.0, 261), 44, 44, 1.0, 262));
    m.fundo(Amostra::nova(vec3(0.33, 0.35, 0.40) * (0.70 + 0.9 * moida.id * degrau(0.0, 0.2, moida.borda) + 0.35 * humo), 0.03 + humo * 0.04 + moida.id * 0.05, 0.95))
}

/// Trevo de três folhas em coração visto de cima.
fn trevo(m: &mut Monte, v: Vec2, d: &mut Dado) {
    let r = d.entre(6.5, 10.0);
    let e = rumo(d);
    let base = tom(d.f(), vec3(0.74, 0.98, 1.0), vec3(1.0, 1.10, 0.88));
    for g in [vec2(1.0, 0.0), vec2(-0.5, 0.866), vec2(-0.5, -0.866)] {
        let q = eixos(e.rotate(g), v) / r;
        let y = q.y.abs();
        let fora = (vec2(q.x - 1.20, y - 0.44).length() - 0.60).min(if q.x > 0.12 && q.x < 1.3 { y - q.x * 0.74 } else { 9.0 });
        // Meia-lua clara e o vinco do meio.
        let lua = degrau(0.17, 0.05, (vec2(q.x - 0.1, y * 0.9).length() - 0.95).abs());
        let vinco = degrau(0.14, 0.0, y);
        let cor = base * (0.56 + 0.26 * q.x.clamp(0.0, 1.7) + 0.24 * lua - 0.16 * vinco + d.mm(0.06));
        m.por(fora * r, 5.0, 0.55, Amostra::nova(cor, 0.80 + 0.10 * y - 0.05 * vinco, 0.78));
    }
}

fn relva(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    let moita = nuvem(uv, 5, 5, 2, 201);
    if moita > 0.05 {
        empilhadas(uv, [15, 15], [1, 1], 20.0, 202, |v, d| {
            if d.f() < (moita - 0.05) * 2.2 {
                trevo(&mut m, v, d);
            }
            m.cheio()
        });
    }
    for k in 0..8 {
        if m.cheio() {
            return m.a;
        }
        let (n, nivel) = (26 + k % 3, 1.0 - k as f32 * 0.11);
        empilhadas(uv, [n, n], [1, 1], 18.0, 203 + k as u32, |v, d| {
            // Lâmina curva: nasce escura e larga, termina clara e fina. Os tufos penteiam mais ou menos juntos.
            let raiz = uv - v / LADO;
            let pente = vec2(seno(raiz.x * 2.0 + 0.2) + seno(raiz.y * 3.0), seno(raiz.y * 2.0 - raiz.x) + seno(raiz.x * 3.0 + 0.6));
            let e = (rumo(d) + pente * 0.45).normalize_or(Vec2::X);
            let c = d.entre(10.0, 17.0);
            let q = eixos(e, v);
            let t = q.x / c * 0.5 + 0.5;
            if (0.0..1.0).contains(&t) {
                let y = q.y + d.mm(11.0) * (t * t - 0.3);
                let l = d.entre(1.7, 3.6) * (1.0 - t).sqrt() * (0.6 + t).min(1.0);
                let base = *d.escolhe(&[vec3(1.0, 1.0, 0.94), vec3(1.14, 1.04, 0.84), vec3(0.80, 0.93, 1.10), vec3(1.0, 1.04, 1.0), vec3(0.88, 0.97, 0.94), vec3(1.28, 1.12, 1.12)]);
                let cor = base * (0.66 + 0.40 * t + if y > 0.0 { 0.06 } else { -0.05 }) * (0.30 + 0.70 * nivel);
                m.por(y.abs() - l, 4.0, 0.30, Amostra::nova(cor, 0.12 + nivel * 0.40 + t * 0.12 - 0.05 * (y / l).abs().min(1.0), 0.86));
            }
            m.cheio()
        });
    }
    // No fundo, a palha fechada do gramado, quase no escuro.
    let palha = emaranhado(uv, 240);
    m.fundo(Amostra::nova(vec3(0.38, 0.38, 0.33) * (0.35 + palha), 0.04 + palha * 0.16, 0.95))
}

fn lodo(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    let massa = nuvem(uv, 3, 3, 4, 221);
    for (n, r0, r1) in [(5, 16.0, 38.0), (11, 8.0, 17.0), (27, 2.5, 7.5)] {
        empilhadas(uv, [n, n], [1, 1], r1 * 1.2, 222 + n as u32, |v, d| {
            // A água junta os seixos em bandos.
            if d.chance(0.5 + 0.8 * ruido_grade((uv - v / LADO) * 5.0 + 5.0, 5, 5, 220)) {
                let (fora, z) = seixo(v, d.entre(r0, r1), d);
                let base = *d.escolhe(&[vec3(1.13, 1.17, 1.22), vec3(0.78, 0.82, 0.90), vec3(1.36, 1.22, 1.04), vec3(1.28, 1.11, 1.08), vec3(1.42, 1.42, 1.40), vec3(1.0, 1.0, 1.0)]);
                let (h, listra) = (d.u(), d.chance(0.25));
                let veia = ruido_grade(v * 0.16 + 60.0, SOLTO, SOLTO, h);
                let risca = if listra { degrau(0.11, 0.02, (veia * 0.12 + (v.x + v.y) / r1 * 0.6).abs()) } else { 0.0 };
                let cor = base * (0.70 + 0.34 * z + 0.12 * veia + 0.30 * risca);
                m.por(fora, 6.0, 0.55, Amostra::nova(cor, 0.34 + z * 0.5, 0.30 + 0.32 * z));
            }
            m.cheio()
        });
    }
    let onda = nuvem(uv + vec2(0.0, massa * 0.02), 5, 14, 3, 260);
    let grao = nuvem(uv, 100, 100, 1, 261);
    let seco = degrau(-0.4, 0.8, massa + onda * 0.4);
    let cor = cinza(0.62 + seco * 0.28 + grao * 0.05 + onda * 0.05) * vec3(1.0, 0.99, 0.96);
    m.fundo(Amostra::nova(cor, 0.24 + massa * 0.08 + onda * 0.05 + grao * 0.012, 0.15 + seco * 0.48))
}

fn areia(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    // Cacos de concha e pedrinhas, poucos.
    empilhadas(uv, [7, 7], [1, 1], 12.0, 277, |v, d| {
        if d.chance(0.34) {
            let r = d.entre(2.2, 6.5);
            if d.chance(0.55) {
                let q = eixos(rumo(d), v) / r;
                let leque = q.y / (0.35 + 0.35 * (q.x + 1.0)).max(0.2);
                let fora = (q.length() - 1.0).max(leque.abs() - 1.0) * r;
                let cor = *d.escolhe(&[vec3(1.30, 1.42, 1.62), vec3(1.34, 1.22, 1.24), vec3(0.92, 1.02, 1.22)]);
                m.por(fora, 4.0, 0.4, Amostra::nova(cor * (0.86 + 0.14 * seno(leque * 2.5) + 0.10 * q.x), 0.66 + 0.10 * domo(q.length().min(1.0)), 0.45));
            } else {
                let (fora, z) = seixo(v, r * 0.7, d);
                m.por(fora, 4.0, 0.4, Amostra::nova(cinza(d.entre(0.55, 1.1)) * (0.75 + 0.35 * z), 0.58 + 0.16 * z, 0.7));
            }
        }
        m.cheio()
    });
    let massa = nuvem(uv, 3, 3, 4, 271);
    // Ondas do vento: a soma de rumos quase iguais junta e abre as cristas em forquilha, como na praia.
    // Puxar a amostra pela própria altura deixa um lado da onda comprido e o outro curto.
    let treme = nuvem(uv, 2, 3, 3, 272) * 0.32;
    let onda = |x: f32| 0.46 * seno(x * 17.0 + treme) + 0.34 * seno(x * 16.0 + uv.y * 2.0 + treme + 0.3) + 0.30 * seno(x * 18.0 - uv.y * 3.0 + treme + 0.7);
    let crista = (0.5 + 0.48 * onda(uv.x + onda(uv.x) * 0.011)) * mistura(0.35, 1.0, degrau(-0.7, 0.4, nuvem(uv, 3, 3, 2, 274)));
    let (c, grao) = (favo(uv, 160, 160, 1.0, 275), nuvem(uv, 70, 70, 3, 276));
    // Um grão ou outro é escuro ou de quartzo.
    let mineral = degrau(0.93, 0.99, c.id) * 0.5 - degrau(0.08, 0.02, c.id) * 0.7;
    let claro = 0.93 + crista * 0.14 + massa * 0.04 + (c.id - 0.5) * 0.08 + grao * 0.06 + mineral * 0.16;
    m.fundo(Amostra::nova(cinza(claro) * vec3(1.0 + massa * 0.02, 1.0, 1.0 - massa * 0.03), 0.48 + crista * 0.26 + massa * 0.08 + grao * 0.03, 0.93 - mineral.max(0.0) * 0.5))
}

fn neve(uv: Vec2) -> Amostra {
    // Assentada pelo vento: ondas baixas, tudo macio, e a pele miúda de grão socado.
    let w = torcer(uv, 4, 3, 22.0, 281);
    let massa = nuvem(w, 3, 6, 2, 282);
    let (monte, fofo) = (nuvem(uv, 12, 12, 3, 283), nuvem(uv, 48, 48, 3, 284));
    // Torrões esfarelados e as covinhas de onde outros caíram.
    let mut torrao = 0.0f32;
    vizinhas(uv, [8, 8], [1, 1], 287, |v, mut d| {
        if d.chance(0.45) {
            let k = (v.length() / d.entre(4.0, 17.0) + fofo * 0.30).max(0.0);
            torrao += (1.0 - k * k).max(0.0).powi(2) * d.entre(0.3, 1.0) * if d.chance(0.6) { 1.0 } else { -0.8 };
        }
    });
    // Cristal: cada um inclina para um lado, e o liso pega o sol.
    let c = favo(uv, 170, 170, 1.0, 285);
    let cristal = degrau(0.94, 0.98, c.id);
    let brilha = c.v.dot(rumo(&mut Dado::novo((c.id * 1e6) as u64))) * cristal;
    let alt = 0.62 + massa * 0.17 + monte * 0.075 + fofo * 0.034 + torrao * 0.085;
    // Na sombra das covas a neve é azulada.
    let claro = 0.98 + (alt - 0.62) * 0.95 + fofo * 0.03 + cristal * 0.10;
    Amostra::nova(vec3(claro, claro.powf(0.80), claro.powf(0.50)), alt + brilha * 0.05, 0.80 - cristal * 0.55)
}

fn gelo(uv: Vec2) -> Amostra {
    let (massa, miudo) = (nuvem(uv, 3, 3, 4, 451), nuvem(uv, 36, 36, 3, 452));
    // Trincas: as compridas partem a placa e as curtas morrem nelas, nunca em cruz, porque cada pedaço tem a
    // sua própria grade. Trinca é um fio branco e, de um lado só, o plano que entra no gelo e se apaga.
    let w = torcer(uv, 5, 3, 8.0, 453);
    let g = favo(w, 2, 2, 1.0, 454);
    let p = favo(w + vec2(g.id, fracao(g.id * 7.0)), 5, 5, 1.0, 455);
    let (mut fio, mut plano) = (0.0f32, 0.0f32);
    for (c, lado, s, forca) in [(g, 256.0, 460, 1.0), (p, 102.4, 461, 0.6)] {
        let x = c.borda * lado;
        let ha = degrau(0.0, 0.5, nuvem(uv, 3, 3, 2, s)) * forca;
        fio = fio.max(degrau(1.9, 0.5, x) * ha);
        plano = plano.max(degrau(34.0, 0.0, x).powi(2) * ha * f32::from(c.id < 0.5) * 0.6);
    }
    // Bolhas presas, em bando: discos cheios, umas fundas e apagadas, outras à flor.
    let mut bolha = 0.0f32;
    let onde = nuvem(uv, 4, 4, 2, 466);
    vizinhas(uv, [28, 28], [1, 1], 467, |v, mut d| {
        if d.chance(onde * 0.6) {
            let r = d.entre(1.2, 5.5) * d.entre(0.5, 1.0);
            bolha = bolha.max(degrau(1.0 + 0.6 / r, 1.0 - 0.6 / r, v.length() / r) * d.entre(0.3, 0.9));
        }
    });
    let nevoa = degrau(-0.2, 1.4, nuvem(torcer(uv, 9, 3, 16.0, 468), 3, 3, 5, 469));
    let base = Amostra::nova(vec3(0.94, 1.0, 1.03) + massa * vec3(0.44, 0.27, 0.18), 0.60 + massa * 0.07 + miudo * 0.010 - fio * 0.07, 0.10 + nevoa * 0.25 + miudo.max(0.0) * 0.04);
    let claro = Amostra::nova(vec3(0.68, 0.87, 1.0), base.alt, base.rug + 0.10 * fio);
    let k = fio.max(plano).max(bolha).max(nevoa * 0.5);
    revelar(base, claro, 0.1 + 0.8 * k.clamp(0.0, 1.0), hex(0x8CC4DC))
}

fn rocha(uv: Vec2) -> Amostra {
    // Blocos de fratura. Uns são maciços e outros têm camadas, cada um no seu rumo: a mesma textura serve de
    // paredão e de chão sem virar uma pilha de cordas.
    let b = favo(torcer(uv, 7, 4, 20.0, 331), 3, 4, 1.0, 332);
    let mut d = Dado::novo((b.id * 1e6) as u64);
    let fratura = degrau(5.0, 1.0, b.borda * 140.0) * degrau(-0.4, 0.5, nuvem(uv, 5, 5, 2, 333));
    let q = eixos(vec2(1.0, d.mm(0.9)).normalize(), b.v * LADO / vec2(3.0, 4.0));
    let c = fileiras(vec2((q.x + nuvem(uv, 14, 14, 3, 335) * 5.0) / LADO + b.id, 0.5), 15, 1, 0.0, 1.0, 336);
    // A quina de cima gasta em curva; a de baixo parte seca e faz sombra.
    let sai = h2(c.fil, 0, 337);
    let quina = degrau(0.0, 4.0, c.v.x + c.meia.x) * degrau(0.0, 14.0, c.meia.x - c.v.x) * (0.05 + 0.12 * sai);
    // O bloco maciço fica no tom médio dos outros: mais escuro, viraria pinta em fila no chão visto de longe.
    let quina = mistura(0.08, quina, degrau(0.30, 0.65, d.f()));
    // Lascas em concha de três tamanhos, com quina viva entre uma e outra.
    let concha = |n: i32, s: u32| favo(torcer(uv, 9, 3, 12.0, s), n, n, 1.0, s + 1).d.powi(2);
    let faceta = concha(6, 341) * 0.31 + concha(15, 343) * 0.17 + concha(38, 349) * 0.09;
    let (grao, massa) = (nuvem(uv, 48, 48, 4, 344), nuvem(uv, 4, 4, 3, 345));
    let alt = 0.28 + q.dot(vec2(d.mm(0.0012), d.mm(0.0012))) + quina * 0.9 + faceta + grao * 0.045 + massa * 0.08 - fratura * 0.10;
    // O que sai para fora desbota no tempo; cada bloco tem o seu barro.
    let barro = tom(d.f(), vec3(1.01, 1.0, 0.985), vec3(0.99, 1.0, 1.01)) * d.entre(0.98, 1.02);
    let claro = 0.76 + quina + faceta * 0.9 + grao * 0.12 + massa * 0.06 - fratura * 0.16;
    Amostra::nova(barro * claro, alt, 0.88 - grao * 0.05)
}

fn asfalto(uv: Vec2) -> Amostra {
    let (massa, grao) = (nuvem(uv, 4, 4, 4, 361), nuvem(uv, 100, 100, 2, 362));
    // Brita presa no piche: a que o pneu gastou aparece mais e mais clara. De um lugar para outro muda pouco:
    // mancha forte, repetida pela rua, vira camuflagem.
    let b = favo(uv, 96, 96, 1.0, 365);
    let gasto = degrau(-2.8, 2.8, massa + nuvem(uv, 9, 9, 2, 366) * 0.6);
    let pedra = degrau(0.02, 0.18, b.borda) * degrau(0.70 - 0.60 * gasto, 1.0 - 0.50 * gasto, b.id);
    let tomb = fracao(b.id * 17.0);
    // Rachadura comprida, que aqui e ali se abre em malha; a beira esfarela e clareia.
    let w = torcer(uv, 8, 4, 18.0, 367);
    let onde = degrau(0.1, 0.9, nuvem(uv, 3, 3, 2, 368));
    let (r1, r2) = (favo(w, 2, 2, 1.0, 369).borda * 256.0, favo(w, 8, 8, 1.0, 370).borda * 64.0);
    let ha = degrau(-0.35, 0.35, nuvem(uv, 3, 3, 1, 372));
    let racha = (degrau(2.2, 0.6, r1) * ha).max(degrau(1.6, 0.4, r2) * onde * 0.7);
    let beira = degrau(8.0, 2.0, r1) * ha;
    let cor = cinza(0.80 + pedra * (0.06 + 0.75 * tomb * tomb) + gasto * 0.12 + massa * 0.05 + grao * 0.08 + beira * 0.06 - racha * 0.38);
    let cor = cor * Vec3::ONE.lerp(tom(fracao(b.id * 41.0), vec3(1.12, 1.0, 0.88), vec3(0.92, 1.0, 1.10)), pedra);
    Amostra::nova(cor, 0.72 + pedra * 0.09 + grao * 0.02 + massa * 0.05 - racha * 0.26, 0.88 - pedra * 0.14)
}

// ---------- piso e parede ----------

fn laje(uv: Vec2) -> Amostra {
    let Bloco { v, meia, mut d, .. } = fileiras(torcer(uv, 9, 3, 3.5, 351), 4, 3, 0.5, 0.8, 352);
    let v = v + v.perp() * d.mm(0.012);
    let (massa, miudo, grao) = (nuvem(uv, 5, 5, 4, 353), nuvem(uv, 24, 24, 3, 354), nuvem(uv, 90, 90, 2, 355));
    // Quina comida aos bocados; o meio, onde se pisa, alisa.
    let comida = degrau(0.2, 1.3, nuvem(uv, 19, 19, 4, 356)) * 11.0;
    let fora = retangulo(v, meia - d.entre(3.0, 5.0), 9.0) + comida + miudo * 1.6;
    let pisada = degrau(-6.0, -52.0, fora);
    let h = d.u();
    // Uma ou outra partiu: linha quebrada, ora aberta, ora quase fechada.
    let trinca = if d.chance(0.35) {
        let q = eixos(rumo(&mut d), v - vec2(d.mm(30.0), d.mm(30.0)));
        let r = |f: f32, k: u32| ruido_grade(vec2(q.x * f + 60.0, 0.5), SOLTO, SOLTO, h ^ k);
        degrau(1.0, 0.0, (q.y + 11.0 * r(0.021, 1) + 6.0 * r(0.07, 2) + miudo * 2.5).abs() / (1.7 + 1.6 * r(0.05, 3)).max(0.6))
    } else {
        0.0
    };
    let furo = degrau(0.36, 0.05, favo(uv, 34, 34, 1.0, 357).d) * degrau(0.2, 1.0, nuvem(uv, 6, 6, 2, 358));
    let quina = degrau(-9.0, 0.5, fora);
    let alt = 0.80 + d.mm(0.05) + v.dot(rumo(&mut d)) * 0.0005 + massa * 0.035 + miudo * 0.030 * (1.0 - 0.6 * pisada) + grao * 0.018 - quina * 0.10 - trinca * 0.18 - furo * 0.10;
    let base = d.entre(0.86, 1.14) * vec3(1.0 + d.mm(0.04), 1.0, 1.0 + d.mm(0.05));
    let cor = base * (1.0 + massa * 0.09 + miudo * 0.07 + grao * 0.06 + pisada * 0.05 - quina * 0.10 - trinca * 0.45 - furo * 0.35);
    let pedra = Amostra::nova(cor, alt, 0.84 - pisada * 0.14 + miudo * 0.04);
    // Terra e areia nas juntas, com uns grãos claros.
    let c = favo(uv, 120, 120, 1.0, 359);
    let junta = Amostra::nova(vec3(0.50, 0.47, 0.41) * (0.90 + grao * 0.16 + (c.id - 0.5) * 0.45 + massa * 0.10), 0.36 + grao * 0.05 + c.id * 0.05 + massa * 0.05, 0.96);
    let mut m = Monte::novo();
    m.por(fora, 5.0, 0.35, pedra);
    m.fundo(junta)
}

fn azulejo(uv: Vec2) -> Amostra {
    let Bloco { v, meia, mut d, .. } = fileiras(torcer(uv, 5, 1, 1.0, 381), 8, 8, 0.0, 0.0, 382);
    let v = v + v.perp() * d.mm(0.010);
    let (nevoa, miudo, grao) = (nuvem(uv, 7, 7, 3, 383), nuvem(uv, 40, 40, 3, 384), nuvem(uv, 100, 100, 2, 385));
    let fora = retangulo(v, meia - d.entre(1.8, 2.7), 3.0);
    // Lasca no canto ou na beira: some o esmalte e aparece o biscoito de barro. É rara: numa parede inteira a
    // mesma lasca de novo a cada ladrilho denuncia a repetição.
    let lasca = if d.chance(0.08) {
        let c = vec2(if d.chance(0.5) { meia.x } else { -meia.x }, d.mm(1.0) * meia.y);
        let c = if d.chance(0.7) { vec2(c.x, meia.y.copysign(c.y)) } else { c };
        (v - c).length() - d.entre(6.0, 16.0) + miudo * 4.0
    } else {
        9.0
    };
    let h = d.u();
    let quebra = if d.chance(0.05) { degrau(1.3, 0.4, (eixos(rumo(&mut d), v).y + 5.0 * ruido_grade(v * 0.07 + 60.0, SOLTO, SOLTO, h)).abs()) } else { 0.0 };
    let craque = if d.chance(0.45) { degrau(0.06, 0.015, favo(torcer(uv, 18, 2, 4.0, 386), 40, 40, 1.0, 387).borda) * 0.6 } else { 0.0 };
    // O esmalte escorre da quina e junta logo depois dela.
    let (quina, poca) = (degrau(-4.0, 0.0, fora), degrau(-2.0, -6.0, fora) * degrau(-15.0, -6.0, fora));
    let base = d.entre(0.88, 1.10) * vec3(1.0 + d.mm(0.035), 1.0 + d.mm(0.02), 1.0 + d.mm(0.035));
    let esmalte = Amostra::nova(
        base * (1.0 + nevoa * 0.04 + quina * 0.06 - poca * 0.05 - quebra * 0.35) * Vec3::ONE.lerp(vec3(0.74, 0.66, 0.56), craque),
        0.88 + d.mm(0.03) + v.dot(rumo(&mut d)) * 0.0008 + nevoa * 0.010 - quina * 0.10 - quebra * 0.10,
        0.13 + nevoa * 0.03 + craque * 0.25 + quebra * 0.5,
    );
    let barro = Amostra::nova(vec3(0.47, 0.26, 0.16) * (0.95 + miudo * 0.16 + grao * 0.14), 0.62 + miudo * 0.05 + grao * 0.03, 0.92);
    let massa = Amostra::nova(vec3(0.36, 0.32, 0.26) * (0.95 + nevoa * 0.22 + grao * 0.20), 0.46 + grao * 0.04, 0.95);
    let mut a = revelar(esmalte, barro, (0.5 - lasca / 3.0).clamp(0.0, 1.0), cinza(0.35));
    // O corte do esmalte em volta da lasca é um fio claro.
    a.cor *= 1.0 + 0.25 * degrau(3.0, 1.0, (lasca - 1.0).abs());
    revelar(a, massa, (fora / 3.6 + 0.5).clamp(0.0, 1.0), cinza(0.35))
}

fn tijolo(uv: Vec2) -> Amostra {
    let Bloco { v, meia, mut d, .. } = fileiras(torcer(uv, 13, 2, 2.6, 391), 12, 4, 0.5, 0.14, 393);
    let v = v + v.perp() * d.mm(0.014);
    let (grao, cova) = (nuvem(uv, 100, 100, 2, 394), nuvem(uv, 26, 26, 3, 395));
    let fora = retangulo(v, meia - vec2(d.entre(2.2, 4.2), d.entre(2.4, 5.2)), 5.0) + degrau(0.25, 1.1, cova) * 7.0 + grao * 0.6;
    let h = d.u();
    let dentro = |x: f32, y: f32, h: u32| ruido_grade(v * vec2(x, y) + 60.0, SOLTO, SOLTO, h);
    // Barro prensado na forma: vincos ao comprido, e a ponta que o fogo lambeu mais escura.
    let vinco = degrau(0.13, 0.0, dentro(0.15, 0.028, h).abs()) * degrau(-0.1, 0.5, dentro(0.035, 0.035, h ^ 7));
    let fogo = degrau(0.1, 0.9, dentro(0.012, 0.02, h ^ 11) + d.mm(0.5));
    let base = *d.escolhe(&[vec3(1.0, 1.0, 1.0), vec3(1.04, 0.98, 0.94), vec3(1.20, 1.30, 1.26), vec3(1.12, 1.06, 0.92), vec3(0.78, 0.74, 0.80)]) * d.entre(0.90, 1.08);
    let cor = base * (1.0 + grao * 0.10 + cova * 0.08 - vinco * 0.22) * Vec3::ONE.lerp(vec3(0.58, 0.58, 0.68), fogo * 0.7);
    // Salitre e fuligem em manchas largas e fracas.
    let cor = (cor * (1.0 + nuvem(uv, 3, 3, 3, 398) * 0.07)).lerp(vec3(1.35, 1.55, 1.75), degrau(0.45, 1.3, nuvem(uv, 5, 5, 5, 399)) * 0.40);
    let alt = 0.72 + d.mm(0.07) + v.dot(rumo(&mut d)) * 0.0012 + grao * 0.030 + cova * 0.035 - vinco * 0.05 - degrau(-6.0, 1.0, fora) * 0.12;
    let massa = Amostra::nova(vec3(0.42, 0.37, 0.30) * (0.94 + grao * 0.16 + cova * 0.12), 0.34 + grao * 0.045 + cova * 0.06, 0.95);
    revelar(Amostra::nova(cor, alt, 0.90), massa, (fora / 4.0 + 0.5).clamp(0.0, 1.0), hex(0xA85C40))
}

fn reboco(uv: Vec2) -> Amostra {
    let (massa, miudo, grao) = (nuvem(uv, 3, 3, 3, 413), nuvem(uv, 36, 36, 3, 409), nuvem(uv, 120, 120, 2, 410));
    // Desempenadeira: passadas largas que mudam de rumo; trinca fina; água que escorreu.
    let passada = mistura(listras(uv, (2.0, 1.0), 2, 24, 414), listras(uv, (1.0, -1.0), 3, 34, 415), degrau(-0.2, 0.2, massa));
    let trinca = degrau(0.022, 0.004, favo(torcer(uv, 9, 4, 12.0, 416), 5, 5, 1.0, 417).borda) * degrau(0.0, 0.8, nuvem(uv, 3, 3, 2, 418));
    let agua = degrau(0.1, 1.1, nuvem(uv, 2, 20, 3, 419));
    // A nata solta em lascas pequenas e mostra a massa grossa, quase da mesma cor. O buraco até o tijolo é
    // peça: na textura ele apareceria de novo a cada ladrilho da parede.
    let solta = nuvem(torcer(uv, 8, 4, 12.0, 411), 9, 11, 4, 412) + miudo * 0.05;
    let nua = degrau(0.95, 1.02, solta);
    let cor = cinza(1.0 + massa * 0.05 + passada * 0.03 * (1.0 - nua) + miudo * 0.025 + nua * (grao * 0.10 - 0.10) - trinca * 0.25) * Vec3::ONE.lerp(vec3(0.86, 0.80, 0.70), agua * 0.5);
    let alt = 0.80 + massa * 0.04 + passada * 0.018 * (1.0 - nua) + miudo * 0.014 + grao * (0.008 + 0.03 * nua) - nua * 0.09 - trinca * 0.10;
    Amostra::nova(cor, alt, 0.86 + nua * 0.08)
}

// ---------- metal, papel, palha e o resto ----------

fn metal(uv: Vec2) -> Amostra {
    let escova = nuvem(uv, 3, 150, 2, 241);
    let massa = nuvem(uv, 4, 4, 3, 242);
    let grao = nuvem(uv, 44, 44, 4, 245);
    // O céu do jogo é liso e quase não mostra relevo miúdo no metal: quem conta a idade da peça é a
    // pátina, granulada e escura, que junta nas baixadas e some onde a mão passa.
    let patina = degrau(-0.55, 1.0, nuvem(torcer(uv, 7, 3, 16.0, 246), 6, 6, 3, 247) * 0.6 - massa * 0.35 + grao * 0.65);
    let f = favo(uv, 40, 40, 1.0, 248);
    let ponto = degrau(0.36, 0.08, f.d) * degrau(0.70, 0.95, f.id) * (0.25 + 0.75 * patina);
    let mut alt = 0.58 + escova * 0.012 + massa * 0.08 - patina * 0.015 - ponto * 0.05 + chuvisco(uv, 249) * 0.0013;
    let mut claro = 1.14 + escova * 0.07 - patina * 0.30 - ponto * 0.26;
    let mut rug = 0.31 + escova * 0.05 + patina * 0.18 + ponto * 0.15;
    vizinhas(uv, [6, 6], [1, 1], 243, |v, mut d| {
        if d.chance(0.35) {
            // Batidinha: o fundo embaça, a beira fica polida.
            let k = v.length() / d.entre(10.0, 36.0);
            alt -= degrau(1.0, 0.0, k) * 0.09;
            claro += degrau(0.6, 0.95, k) * degrau(1.3, 1.0, k) * 0.10 - degrau(0.9, 0.2, k) * 0.07;
        } else {
            // Risco: raspa a pátina e deixa o metal vivo.
            let c = d.entre(16.0, 80.0);
            let q = eixos(rumo(&mut d), v);
            let k = domo((q.y + d.mm(0.002) * q.x * q.x) / d.entre(0.8, 1.6)) * degrau(1.0, 0.5, q.x.abs() / c) * d.entre(0.3, 1.0);
            alt -= k * 0.035;
            claro = mistura(claro, 1.55, k * 0.7);
            rug += k * 0.08;
        }
    });
    let (marca, linha) = dedos(uv, 3, 0.5, 244);
    rug += marca * 0.07 + linha * 0.05;
    Amostra::nova(cinza(claro) * Vec3::ONE.lerp(vec3(1.03, 0.90, 0.95), patina), alt, rug)
}

fn ferrugem(uv: Vec2) -> Amostra {
    let w = torcer(uv, 9, 4, 12.0, 251);
    let massa = nuvem(w, 4, 4, 5, 252);
    // Cascas que descolam em camadas: cada degrau é uma folha de ferrugem.
    let n = massa * 2.6 + nuvem(w, 11, 11, 3, 253) * 0.7 + 8.0;
    let (camada, resto) = (piso(n), fracao(n));
    let beira = degrau(0.0, 0.16, resto);
    let grao = nuvem(uv, 56, 56, 4, 254);
    // Furinhos de corrosão, em bando e de dois tamanhos.
    let (f, g) = (favo(w, 26, 26, 1.0, 255), favo(uv, 58, 58, 1.0, 259));
    let furo = (degrau(0.46, 0.06, f.d) * degrau(0.55, 0.90, f.id)).max(degrau(0.46, 0.06, g.d) * degrau(0.5, 0.9, g.id) * 0.7) * degrau(-0.9, 0.5, nuvem(uv, 5, 5, 2, 260));
    let t = 0.42 + massa * 0.45 + (h2(camada, 0, 256) - 0.5) * 0.35 + grao * 0.26;
    let cor = if t < 0.5 { tom(t * 2.0, vec3(0.38, 0.40, 0.50), vec3(0.85, 0.82, 0.84)) } else { tom(t * 2.0 - 1.0, vec3(0.85, 0.82, 0.84), vec3(1.36, 1.52, 1.10)) };
    let cor = cor * (0.72 + 0.30 * beira - furo * 0.34 + grao * 0.08);
    let alt = 0.18 + (camada as f32 - 8.0 + beira) * 0.075 + 0.25 + grao * 0.075 - furo * 0.14;
    let limpo = ((nuvem(w, 5, 5, 5, 257) + grao * 0.10 - 0.70) / 0.22).clamp(0.0, 1.0);
    let risca = nuvem(uv, 4, 120, 1, 258);
    revelar(Amostra::nova(cor, alt, 0.92), Amostra::nova(cinza(0.21 + risca * 0.03 + grao * 0.03), 0.38 + risca * 0.01, 0.45), limpo, FERRUGEM)
}

fn chapa(uv: Vec2) -> Amostra {
    let Bloco { v, meia, mut d, .. } = fileiras(uv, 2, 2, 0.5, 0.4, 421);
    let (massa, grao) = (nuvem(uv, 4, 4, 4, 422), nuvem(uv, 60, 60, 3, 423));
    let fora = retangulo(v, meia - 1.5, 5.0);
    // Rebites em fila, a um passo parelho da beira.
    let mut cabeca = 0.0f32;
    for (ao, atraves, l, m) in [(v.y, v.x, meia.y, meia.x), (v.x, v.y, meia.x, meia.y)] {
        let l = l - 13.0;
        let n = (l / 17.0).round().max(1.0);
        let passo = l / n;
        let x = ao.clamp(-l, l);
        let r = vec2(ao - (x / passo).round() * passo, atraves.abs() - (m - 13.0)).length() / 5.2;
        cabeca = cabeca.max(domo(r));
    }
    // A sujeira escorre da emenda de cima e das cabeças; mais perto de onde nasce, mais escura.
    let desce = ((meia.x - v.x) / (meia.x * 2.0)).clamp(0.0, 1.0);
    let escorre = degrau(0.0, 1.0, nuvem(uv, 2, 34, 3, 424)) * degrau(1.0, 0.0, desce) + degrau(-10.0, 0.0, fora) * 0.35;
    // A ferrugem fica só em pinta de beira e de rebite. Mancha grande é da peça (`.cada`): aqui ela se repetiria.
    let gasta = degrau(0.85, 1.40, massa * 0.5 + grao * 0.55 + degrau(-14.0, 0.0, fora) * 0.55 + cabeca * 0.35);
    let (risco, _) = fios(uv, 6, 80.0, 0.9, 0.5, 425);
    // Chapa fina estufa um pouco entre as filas de rebite.
    let estufa = (1.0 - (v.x / meia.x).powi(2)) * (1.0 - (v.y / meia.y).powi(2)) * d.entre(-0.05, 0.09);
    let base = d.entre(0.92, 1.08);
    let tinta = Amostra::nova(cinza(base * (1.0 + massa * 0.04 + grao * 0.03 + cabeca * 0.05 + risco * 0.20)) * Vec3::ONE.lerp(vec3(0.62, 0.55, 0.48), (escorre * 0.65).min(1.0)), 0.62 + d.mm(0.05) + estufa + cabeca * 0.20 + grao * 0.006 - degrau(-4.0, 0.0, fora) * 0.10 - degrau(-1.0, 1.5, fora) * 0.25, 0.42 + escorre * 0.22 + grao * 0.04);
    let ferro = Amostra::nova(vec3(0.155, 0.125, 0.105) * (1.0 + grao * 0.35), 0.58 + cabeca * 0.20 + grao * 0.02, 0.70);
    revelar(tinta, ferro, gasta, cinza(0.3))
}

fn lata(uv: Vec2) -> Amostra {
    let (massa, grao, escova) = (nuvem(uv, 4, 4, 3, 431), nuvem(uv, 70, 70, 3, 432), nuvem(uv, 3, 150, 2, 434));
    // Verniz velho: amarelou em manchas largas e perdeu o brilho onde a mão passa.
    let gasto = degrau(-0.3, 1.1, nuvem(torcer(uv, 5, 3, 24.0, 438), 3, 3, 3, 439));
    // Retícula de dois fotolitos: o tamanho do ponto leva a mancha larga, que de longe é só um tom.
    let ponto = |a: f32, b: f32, cheio: f32| degrau(-0.35, 0.35, (seno(a) + seno(b)) * 0.5 - 1.0 + cheio * 2.0);
    let escuro = ponto((uv.x + uv.y) * 60.0, (uv.x - uv.y) * 60.0, 0.12 + massa * 0.30);
    let amarelo = ponto((uv.x * 2.0 + uv.y) * 38.0, (uv.x - uv.y * 2.0) * 38.0, 0.08 + gasto * 0.30);
    let mut alt = 0.70 + massa * 0.05 + chuvisco(uv, 440) * 0.0013;
    vizinhas(uv, [2, 2], [1, 1], 433, |v, mut d| {
        if d.chance(0.7) {
            // Amassado largo e raso, de beira levemente saltada e nunca redondo de todo.
            let r = d.entre(60.0, 115.0);
            let q = eixos(rumo(&mut d), v) * vec2(1.0, d.entre(1.1, 1.9)) / r;
            alt += risco(q.length() * (1.4 + massa * 0.35)) * r * 0.0014;
        }
    });
    // Riscos de brincar: retos e finos. A maioria só arranha o verniz; três em cada dez chegam ao metal.
    let (mut nu, mut fosco) = (0.0f32, 0.0f32);
    vizinhas(uv, [9, 9], [1, 1], 435, |v, mut d| {
        if d.chance(0.30) {
            let (c, l, fundo) = (d.entre(10.0, 54.0), d.entre(0.3, 0.7), d.chance(0.3));
            let q = eixos((rumo(&mut d) * 0.55 + vec2(0.6, 0.8)).normalize_or(Vec2::X), v);
            let k = ((l * (1.0 - (q.x / c).powi(2)) - (q.y + d.mm(0.0012) * q.x * q.x).abs()) / 1.3 + 0.5).clamp(0.0, 1.0);
            if fundo { nu = nu.max(k * d.entre(0.2, 0.9)) } else { fosco = fosco.max(k * d.entre(0.3, 1.0)) }
        }
    });
    // Lascas miúdas de batida, de beira quebrada.
    let quebra = nuvem(uv, 80, 80, 2, 436) * 6.0;
    vizinhas(uv, [9, 9], [1, 1], 437, |v, mut d| {
        if d.chance(0.03) {
            nu = nu.max(((d.entre(-1.0, 4.0) + quebra - v.length()) / 2.0 + 0.5).clamp(0.0, 1.0));
        }
    });
    let cor = cinza(1.0 + grao * 0.012 + escova * 0.010 + fosco * 0.10) * Vec3::ONE.lerp(vec3(0.80, 0.79, 0.84), escuro) * Vec3::ONE.lerp(vec3(1.0, 0.95, 0.78), amarelo) * Vec3::ONE.lerp(vec3(1.0, 0.97, 0.90), gasto);
    let tinta = Amostra::nova(cor, alt, 0.20 + gasto * 0.18 + escova * 0.025 + fosco * 0.25);
    let metal = Amostra::nova(vec3(0.58, 0.57, 0.53) * (0.95 + grao * 0.12), alt - 0.012, 0.26);
    revelar(tinta, metal, 0.1 + 0.8 * nu, cinza(0.3))
}

fn laca(uv: Vec2) -> Amostra {
    let funda = nuvem(uv, 3, 3, 1, 531);
    // Pó de ouro em nuvem rala, fora de foco: quanto mais fundo o grão, maior, mais mole e mais apagado.
    let bando = degrau(-0.7, 0.9, nuvem(torcer(uv, 4, 3, 40.0, 533), 4, 4, 2, 534));
    let mut ouro = 0.0f32;
    for (k, n, forca) in [(0, 30, 0.85), (1, 14, 0.34), (2, 7, 0.15)] {
        vizinhas(uv, [n, n], [1, 1], 535 + k, |v, mut d| {
            // Na beira do bando o grão some aos poucos: sorteio seco deixaria grão cortado ao meio.
            let vivo = degrau(0.0, 0.04, bando * 0.09 - d.f());
            let r = LADO / n as f32 * d.entre(0.13, 0.25);
            ouro = ouro.max((1.0 - v.length_squared() / (r * r)).max(0.0).powi(2) * d.entre(0.3, 1.0) * forca * vivo);
        });
    }
    // Por cima, a mão que pegou, riscos de pano e poeira: tiram o espelho e quase não têm cor.
    let (marca, linha) = dedos(uv, 3, 0.4, 540);
    // Digital nenhuma fica inteira: parte já saiu no pano.
    let resta = degrau(-0.25, 0.45, nuvem(uv, 7, 7, 2, 546));
    let (risco, _) = fios(uv, 7, 70.0, 0.55, 0.4, 542);
    let mut po = 0.0f32;
    vizinhas(uv, [17, 17], [1, 1], 544, |v, mut d| {
        if d.chance(0.10) {
            po = po.max(degrau(1.0, 0.3, v.length() / d.entre(0.8, 1.7)) * d.entre(0.4, 1.0));
        }
    });
    let gasto = degrau(-0.6, 1.0, nuvem(uv, 3, 3, 2, 545));
    let rug = (0.08 + gasto * 0.07 + (marca * 0.11 + linha * 0.05) * resta + risco * 0.14).max(po * 0.7);
    // Ouro e poeira têm cor própria, mas pouca tinta sai do lugar: com ela a zero, de longe a laca viraria cinza.
    let t = (ouro * 0.25).max(po * 0.08);
    let cor = PEDRA.lerp(vec3(0.50, 0.31, 0.10), ouro).lerp(vec3(0.16, 0.15, 0.13), po) / PEDRA.lerp(Vec3::ONE, t);
    Amostra { cor: cor * (1.0 + funda * 0.06), alt: 0.5 + funda * 0.05 + chuvisco(uv, 532) * 0.0008, rug, tinta: 1.0 - t }
}

fn papel(uv: Vec2) -> Amostra {
    let (a, b) = (fios(uv, 13, 38.0, 1.1, 0.8, 261), fios(uv, 16, 30.0, 0.9, 0.8, 262));
    let (fio, tomf) = if a.0 > b.0 { a } else { b };
    let massa = nuvem(uv, 4, 4, 3, 263);
    let mut mancha = 0.0f32;
    vizinhas(uv, [2, 2], [1, 1], 264, |v, mut d| {
        if d.chance(0.6) {
            // Rodela de copo e respingo de chá.
            let k = v.length() / d.entre(40.0, 95.0) + nuvem(uv, 6, 6, 3, 265) * 0.10;
            mancha += degrau(1.05, 0.98, k) * (0.35 + 0.65 * degrau(0.80, 0.98, k));
        }
    });
    // Vincos macios de papel dobrado em quatro.
    let vinco = |x: f32| (1.0 - (perto(x) * LADO / 26.0).abs()).max(0.0);
    let (a, b) = (vinco(uv.x - 0.5 + massa * 0.002), vinco(uv.y - 0.5 + massa * 0.002));
    let amasso = 1.0 - nuvem(uv, 3, 3, 3, 266).abs();
    let alt = 0.50 + massa * 0.05 + amasso.powi(4) * 0.06 + (a * a - b * b) * 0.10 + fio * 0.028 + nuvem(uv, 100, 100, 1, 267) * 0.010;
    let claro = 0.99 + fio * 0.03 + tomf * fio * 0.06 + massa * 0.02 - (a.powi(12) + b.powi(12)) * 0.08;
    Amostra::nova(cinza(claro) * Vec3::ONE.lerp(vec3(0.93, 0.86, 0.74), (mancha * 0.45).min(1.0)), alt, 0.88)
}

fn corda(uv: Vec2) -> Amostra {
    // Seis pernas torcidas por volta de V; as fibras de cada uma correm mais deitadas em U.
    let w = torcer(uv, 4, 2, 5.0, 271);
    let f = w.y * 6.0 + w.x * 4.0;
    let k = piso(f);
    let x = (f - k as f32) * 2.0 - 1.0;
    let z = domo(x * 0.97);
    let (grossa, fina) = (listras(w, (3.0, -1.0), 2, 11, 272), listras(w, (3.0, -1.0), 4, 31, 273));
    // Fiapos soltos, quase todos no sentido da corda.
    let mut pelo = 0.0f32;
    vizinhas(uv, [7, 9], [1, 1], 274, |v, mut d| {
        if d.chance(0.6) {
            let q = eixos((rumo(&mut d) + vec2(1.2, 0.0)).normalize_or(Vec2::X), v) / d.entre(24.0, 56.0);
            let y = (q.y + d.mm(0.7) * (q.x * q.x - 0.4)) * 40.0;
            pelo = pelo.max(domo(y / 1.1) * degrau(1.0, 0.6, q.x.abs()) * d.entre(0.4, 1.0));
        }
    });
    let tomp = h2(k.rem_euclid(2), 0, 275) - 0.5;
    let cor = 0.50 + z * 0.50 + grossa * 0.11 + fina * 0.10 + pelo * 0.13 + tomp * 0.08;
    Amostra::nova(cinza(cor), 0.12 + z * 0.54 + grossa * 0.07 + fina * 0.05 + pelo * 0.05, 0.90)
}

fn palha(uv: Vec2) -> Amostra {
    // As varas correm em V e passam, uma sim, outra não, na frente das estacas, que sobem em U.
    const FIL: i32 = 16;
    const EST: i32 = 6;
    let w = torcer(uv, 4, 2, 3.4, 281);
    let (a, b) = (w.x * FIL as f32, w.y * EST as f32);
    let j = piso(a);
    // `onda` = 1 na frente da estaca, -1 atrás dela.
    let onda = seno(b * 0.5 + 0.25 + 0.5 * j.rem_euclid(2) as f32);
    let r = |f: i32, s: u32| ruido_grade(vec2(w.y * f as f32, j.rem_euclid(FIL) as f32 * 3.0 + 0.5), f, FIL * 3, s);
    let y = (a - j as f32 - 0.5 - 0.10 * r(5, 282)) * mistura(2.7, 2.06, degrau(-0.9, 0.3, onda)) * (1.0 - 0.10 * r(4, 287));
    let jj = j.rem_euclid(FIL) as f32 * 4.0;
    let fibra = ruido_grade(vec2(w.y * 7.0, y * 1.9 + jj + 2.0), 7, FIL * 4, 283);
    let fina = ruido_grade(vec2(w.y * 12.0, y * 5.0 + jj * 4.0 + 8.0), 12, FIL * 16, 284);
    let tomv = h2(j.rem_euclid(FIL), 2, 285) - 0.5 + 0.5 * r(3, 288);
    let s = perto(b) * LADO / EST as f32 / 8.5;
    // A borda de cada peça se desfaz em um texel e meio, para não serrilhar.
    let borda = |y: f32, l: f32| ((1.0 - y.abs()) * l / 1.5).clamp(0.0, 1.0);
    let (vara, estaca) = (0.24 + 0.26 * onda + 0.30 * domo(y), 0.26 + 0.26 * domo(s));
    let mut m = Monte::novo();
    let luz = degrau(-1.0, 0.5, onda);
    let filete = degrau(0.45, 0.0, (y + 0.28).abs()) * luz;
    let claro = (0.46 + 0.34 * domo(y)) * (0.55 + 0.52 * luz) + tomv * 0.20 + fibra * 0.13 + fina * 0.08 + filete * 0.15;
    let pv = Amostra::nova(cinza(claro + 0.10) * vec3(1.0 + tomv * 0.06, 1.0, 1.0 - tomv * 0.16), vara + fibra * 0.03 + fina * 0.014, 0.42 + fina * 0.06);
    let veia = ruido_grade(vec2(w.x * 7.0, s * 2.0 + piso(b + 0.5).rem_euclid(EST) as f32 * 8.0), 7, EST * 8, 286);
    let pe = Amostra::nova(cinza(0.40 + 0.34 * domo(s) + veia * 0.09), estaca + veia * 0.02, 0.60);
    let (kv, ke) = (borda(y, 13.0), borda(s, 8.5));
    if vara > estaca {
        m.por(0.5 - kv, 1.0, 0.0, pv);
        m.por(0.5 - ke, 1.0, 0.0, pe);
    } else {
        m.por(0.5 - ke, 1.0, 0.0, pe);
        m.por(0.5 - kv, 1.0, 0.0, pv);
    }
    m.fundo(Amostra::nova(cinza(0.20), 0.04, 0.9))
}

fn cogumelo(uv: Vec2) -> Amostra {
    // Manchas de aquarela em dois tamanhos: onde clareia, puxa para o amarelo.
    let mancha = nuvem(torcer(uv, 6, 3, 16.0, 290), 5, 5, 4, 291) + nuvem(uv, 14, 14, 3, 296) * 0.5;
    let veludo = nuvem(uv, 60, 60, 2, 292);
    // Escaminhas claras que sobraram do véu, e furinhos.
    let (mut escama, mut furo) = (0.0f32, 0.0f32);
    let roida = nuvem(uv, 40, 40, 2, 293) * 0.35;
    vizinhas(uv, [17, 17], [1, 1], 294, |v, mut d| {
        let k = v.length();
        if d.chance(0.30) {
            escama = escama.max(degrau(1.0, 0.45, k / d.entre(1.8, 6.5) + roida) * d.entre(0.4, 1.0));
        } else if d.chance(0.3) {
            furo = furo.max(degrau(1.0, 0.1, k / d.entre(1.4, 2.8)));
        }
    });
    let pelica = nuvem(uv, 26, 26, 3, 297);
    let alt = 0.55 + nuvem(uv, 4, 4, 3, 295) * 0.10 + mancha * 0.03 + pelica * 0.035 + veludo * 0.018 + escama * 0.06 - furo * 0.06;
    let cor = cinza(1.0 + mancha * 0.22 + pelica * 0.08 + veludo * 0.08 - furo * 0.25) * vec3(1.0, 1.0 + mancha * 0.26, 1.0 + mancha * 0.10);
    Amostra::nova(cor.lerp(vec3(1.38, 1.60, 1.50), escama * 0.75), alt, 0.55 + mancha * 0.06 + veludo * 0.04 + escama * 0.20)
}

fn louca(uv: Vec2) -> Amostra {
    let massa = nuvem(uv, 4, 4, 2, 301);
    let w = torcer(uv, 8, 3, 7.0, 302);
    let fraca = nuvem(uv, 6, 6, 2, 303);
    let a = degrau(0.022, 0.004, favo(w, 7, 7, 1.0, 304).borda) * degrau(-0.9, 0.3, fraca);
    let b = degrau(0.040, 0.010, favo(w, 16, 16, 1.0, 305).borda) * degrau(0.0, 0.6, nuvem(uv, 4, 4, 1, 306));
    let trinca = a.max(b * 0.55);
    let (mut furo, mut pinta) = (0.0f32, 0.0f32);
    vizinhas(uv, [13, 13], [1, 1], 307, |v, mut d| {
        let k = v.length();
        if d.chance(0.16) {
            furo = furo.max(degrau(1.0, 0.3, k / d.entre(1.4, 2.8)));
        } else if d.chance(0.35) {
            pinta = pinta.max(degrau(1.0, 0.2, k / d.entre(1.0, 3.2)));
        }
    });
    let cor = cinza(1.0 + massa * 0.045) * Vec3::ONE.lerp(vec3(0.68, 0.59, 0.50), trinca * 0.8) * (1.0 - furo * 0.55) * Vec3::ONE.lerp(vec3(0.72, 0.62, 0.52), pinta * 0.7);
    Amostra::nova(cor, 0.60 + massa * 0.08 - trinca * 0.03 - furo * 0.12, 0.12 + massa * 0.02 + trinca * 0.25 + furo * 0.4)
}

fn vidro(uv: Vec2) -> Amostra {
    // Quase nada: a parede do tubo um pouco desigual ao comprido, umas bolhas e poeira.
    let (onda, veu) = (nuvem(uv, 2, 5, 2, 441), nuvem(uv, 2, 16, 3, 442));
    let mut bolha = 0.0f32;
    vizinhas(uv, [11, 11], [1, 1], 443, |v, mut d| {
        if d.chance(0.22) {
            let k = eixos(vec2(1.0, 0.0), v) / (vec2(1.6, 1.0) * d.entre(1.4, 3.6));
            bolha = bolha.max(degrau(1.1, 0.7, k.length()) * (0.4 + 0.6 * k.length_squared()));
        }
    });
    let po = degrau(0.5, 1.3, nuvem(uv, 60, 60, 2, 444));
    Amostra::nova(cinza(1.0 + onda * 0.03 + veu * 0.04 + bolha * 0.22), 0.5 + onda * 0.05 + bolha * 0.05 + chuvisco(uv, 445) * 0.002, 0.05 + po * 0.10)
}

fn folha(uv: Vec2) -> Amostra {
    let y = uv.y - 0.5;
    let d = y.abs() * 2.0;
    let torto = nuvem(uv, 5, 5, 2, 311);
    // Nervuras de lado: saem do nervo do meio, curvam para a ponta e somem perto da borda.
    let fase = uv.x * 9.0 - d * (1.0 + 0.9 * d) + if y > 0.0 { 0.45 } else { 0.0 } + torto * 0.07;
    let longe = perto(fase).abs();
    let borda = degrau(0.86, 1.0, d);
    let lado = degrau(0.085 - 0.05 * d, 0.012, longe) * (1.0 - borda);
    let meio = degrau(mistura(0.018, 0.007, uv.x), 0.002, y.abs()) * degrau(0.0, 0.02, uv.x) * degrau(1.0, 0.95, uv.x);
    let nervura = lado.max(meio);
    // Malha miúda entre as nervuras e o papo de cada gomo.
    let malha = degrau(0.15, 0.02, favo(torcer(uv, 20, 2, 4.0, 312), 34, 22, 0.95, 313).borda);
    let papo = degrau(0.0, 0.36, longe) * degrau(0.0, 0.12, d) * (1.0 - borda);
    let mancha = nuvem(uv, 4, 4, 4, 314);
    let cor = vec3(1.0, 1.0, 0.95) * (0.90 + mancha * 0.08 + papo * 0.12 - malha * 0.08 - borda * 0.18);
    let cor = cor.lerp(vec3(1.55, 1.28, 1.25), nervura * 0.75);
    let alt = 0.48 + papo * 0.18 - malha * 0.028 - lado * 0.08 - meio * 0.10 + mancha * 0.04;
    // Mordidas secas de bicho: miolo palha, borda queimada, halo amarelado em volta.
    let roida = nuvem(uv, 13, 13, 3, 315) * 0.45;
    let b = [(0.63, 0.27, 17.0), (0.34, 0.80, 9.0), (0.39, 0.77, 5.0)].iter().map(|&(x, y, r)| (vec2(uv.x - x, uv.y - y) * vec2(1.0, 0.8)).length() * LADO / r + roida).fold(9.0, f32::min);
    let viva = Amostra::nova(cor.lerp(vec3(1.35, 1.10, 0.75), degrau(1.7, 1.0, b) * 0.6), alt, 0.46 + malha * 0.08 + mancha * 0.05);
    let seca = Amostra::nova(tom(degrau(0.35, 0.95, b), vec3(0.24, 0.15, 0.07), vec3(0.09, 0.045, 0.02)), alt - 0.08, 0.80);
    revelar(viva, seca, ((1.15 - b) / 0.45).clamp(0.0, 1.0), FOLHA)
}

fn cera(uv: Vec2) -> Amostra {
    let nevoa = nuvem(uv, 3, 3, 5, 321);
    let w = uv + vec2(0.0, nuvem(uv, 2, 3, 2, 322) * 0.014);
    // Escorridos: engrossam conforme descem (U cresce para cima) e param numa gota.
    let mut liso = 1.0f32;
    vizinhas(w, [2, 7], [1, 1], 323, |v, mut d| {
        if d.chance(0.6) {
            let (c, l) = (d.entre(70.0, 200.0), d.entre(14.0, 32.0));
            let t = (v.x / c * 0.5 + 0.5).clamp(0.0, 1.0);
            let l = l * (1.0 + 0.45 * degrau(0.25, 0.0, t));
            let q = vec2((-c - v.x).max(0.0), v.y);
            liso *= 1.0 - degrau(1.0, 0.0, q.length() / l) * degrau(1.0, 0.0, t) * 0.9;
        }
    });
    let pingo = 1.0 - liso;
    let alt = 0.36 + pingo * 0.48 + nuvem(uv, 5, 5, 3, 324) * 0.08;
    Amostra::nova(cinza(1.0 + nevoa * 0.06 + pingo * 0.04), alt, 0.34 + nevoa * 0.05)
}

// ---------- bicho e comida ----------

fn pelo(uv: Vec2) -> Amostra {
    let mut m = Monte::novo();
    // Cada camada de tufos cobre a raiz da que nasce atrás da ponta dela.
    for k in 0..6u32 {
        if m.cheio() {
            return m.a;
        }
        let nivel = 1.0 - k as f32 * 0.17;
        empilhadas(uv, [13, 32 + k as i32 % 2], [1, 2], 39.0, 481 + k, |v, d| {
            let raiz = uv - v / LADO;
            // Pelo assentado com a mão: o rumo muda devagar de um lugar para outro.
            let a = 0.26 * (seno(raiz.x + 0.2 + 0.2 * seno(raiz.y)) + seno(raiz.y * 2.0 + 0.3 * seno(raiz.x * 2.0))) + d.mm(0.18);
            let q = eixos(vec2(-1.0, a).normalize(), v);
            let c = d.entre(24.0, 38.0);
            let t = q.x / c * 0.5 + 0.5;
            if (0.0..1.0).contains(&t) {
                let y = q.y + d.mm(7.0) * (t * t - 0.3);
                // Nasce fino, abre e termina em ponta, onde os fios se juntam.
                let l = d.entre(4.5, 8.5) * (1.0 - t).powf(0.7) * (t * 3.5).min(1.0).sqrt();
                let s = y / l.max(0.8);
                let h = d.u();
                let fio = ruido_grade(vec2(s * 3.6 + 60.0, t * 1.2 + 60.0), SOLTO, SOLTO, h);
                let lombo = 1.0 - (s * s).min(1.0);
                let cor = (0.74 + 0.34 * t + 0.06 * lombo + d.mm(0.06) + fio * 0.26) * (0.56 + 0.44 * nivel);
                // A beira desce até perto do tufo de baixo: degrau seco ali viraria serrilha no relevo.
                m.por(y.abs() - l * (1.0 + 0.3 * fio * t), 5.0, 0.26, Amostra::nova(cinza(cor) * vec3(1.0, 0.99 + 0.03 * t, 0.96 + 0.08 * t), 0.26 + nivel * 0.26 + t * 0.08 + lombo * 0.10 + fio * 0.03, 0.78));
            }
            m.cheio()
        });
    }
    m.fundo(Amostra::nova(cinza(0.42), 0.20, 0.95))
}

fn escama(uv: Vec2) -> Amostra {
    const FIL: i32 = 12;
    const COL: i32 = 10;
    let w = torcer(uv, 4, 2, 5.0, 491);
    let p = w * vec2(FIL as f32, COL as f32);
    let (luz, grao) = (nuvem(uv, 3, 3, 2, 492), nuvem(uv, 70, 70, 2, 493));
    let mut m = Monte::novo();
    // Como telhado: a escama de U maior cobre a raiz da seguinte.
    let i0 = piso(p.x);
    for i in [i0 + 1, i0] {
        let meio = 0.5 * i.rem_euclid(2) as f32;
        let j = piso(p.y - meio);
        let mut d = Dado::novo(sorteio2(i.rem_euclid(FIL), j.rem_euclid(COL), 494) as u64);
        let v = vec2(p.x - i as f32 + d.mm(0.05), p.y - meio - j as f32 - 0.5 + d.mm(0.03));
        let k = vec2(v.x.min(0.0) / 0.92, v.y / 0.56).length();
        // `t` vai da ponta solta (0) até sumir debaixo da de cima (1).
        let t = ((v.x + 0.92) / 1.4).clamp(0.0, 1.0);
        let anel = seno(k * 6.0 + d.f());
        let raio = degrau(0.5, 0.0, perto(v.y / (0.75 - v.x) * 3.0).abs()) * degrau(0.5, 0.0, t);
        let h = luz * 0.6 + d.mm(0.6);
        let cor = vec3(1.0 + h * 0.13, 1.0 + h * 0.02, 1.0 - h * 0.13) * (d.entre(0.90, 1.08) * (1.08 - 0.62 * t * t) + anel * 0.035 + raio * 0.05 + degrau(0.86, 0.98, k) * 0.20 + grao * 0.03);
        let alt = 0.34 + 0.36 * (1.0 - t) - v.y * v.y * 0.45 + anel * 0.012 - raio * 0.012 - degrau(0.90, 1.0, k) * 0.05;
        m.por((k - 1.0) * 26.0, 7.0, 0.55, Amostra::nova(cor, alt, 0.30 + 0.10 * t + grao * 0.03));
        if m.cheio() {
            break;
        }
    }
    m.fundo(Amostra::nova(cinza(0.3), 0.1, 0.6))
}

fn pluma(uv: Vec2) -> Amostra {
    const FIL: i32 = 22;
    const COL: i32 = 50;
    let n = vec2(FIL as f32, COL as f32);
    // O sentido do pelo ondula devagar, como assentado com a mão.
    let w = torcer(uv, 6, 2, 4.0, 551) + vec2(0.0, seno(uv.x + 0.2 * seno(uv.y)) * 0.028 + seno(uv.x * 2.0 + uv.y + 0.3) * 0.010);
    let (mecha, grao) = (nuvem(uv, 4, 4, 3, 552), nuvem(uv, 90, 90, 2, 554));
    let mut m = Monte::novo();
    // Fios soltos por cima, em mechas; na beira da mecha o fio afina até sumir.
    vizinhas(w, [8, 24], [1, 1], 555, |v, mut d| {
        let vivo = degrau(0.0, 0.15, 0.6 + mecha * 0.5 - d.f());
        if vivo > 0.0 {
            let c = d.entre(16.0, 50.0);
            let q = eixos(vec2(-1.0, d.mm(0.14)).normalize(), v);
            let t = q.x / c * 0.5 + 0.5;
            if (0.0..1.0).contains(&t) {
                let y = q.y + d.mm(6.0) * (t * t - 0.3);
                m.por((y.abs() - 0.9 * vivo * (1.0 - t).sqrt()) * 0.8, 2.5, 0.08, Amostra::nova(cinza(1.02 + 0.16 * t + d.mm(0.08)) * vec3(0.97, 1.0, 1.04), 0.62, 0.95));
            }
        }
    });
    // Escamas compridas de ponta dentada. A fileira de U maior cobre a raiz da seguinte; na mesma fileira, manda o sorteio.
    let p = w * n;
    let i0 = piso(p.x);
    for i in (i0..=i0 + 4).rev() {
        let meio = 0.5 * i.rem_euclid(2) as f32;
        let j0 = piso(p.y - meio);
        let mut trio = [j0 - 1, j0, j0 + 1].map(|j| {
            let mut d = Dado::novo(sorteio2(i.rem_euclid(FIL), j.rem_euclid(COL), 556) as u64);
            (d.f(), j, d)
        });
        trio.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        for (alta, j, mut d) in trio {
            let raiz = vec2(i as f32 + d.mm(0.35), j as f32 + meio + 0.5 + d.mm(0.15));
            let q = eixos(vec2(-1.0, d.mm(0.07)).normalize(), (p - raiz) * LADO / n);
            let c = d.entre(56.0, 84.0);
            let t = (q.x / c).clamp(0.0, 1.0);
            let l = d.entre(4.6, 6.6) * degrau(-0.5, 0.5, t);
            let s = q.y / l;
            let dente = 0.5 + 0.5 * seno(s * d.entre(0.7, 1.3) + d.f());
            let fora = (q.y.abs() - l).max((q.x - c * (1.0 - 0.14 * s * s) + dente * 3.5) / 1.8).max(-q.x) * 0.6;
            if fora > 5.0 {
                continue;
            }
            // Asa de mariposa: faixas esfiapadas, atravessadas ao pelo, onde há mais escama fria e escura. A cor é da
            // escama inteira, por isso a faixa é lida na raiz dela.
            let r = raiz / n;
            let onda = nuvem(r, 3, 5, 2, 553) * 0.20;
            let faixa = degrau(0.1, 1.0, seno(r.x * 2.0 + onda) * 0.65 + seno(r.x * 3.0 + onda * 0.7 + 0.3) * 0.45);
            let sorte = d.f();
            let conta = if sorte < 0.06 + faixa * 0.45 { vec3(0.73, 0.75, 0.88) } else if sorte > 0.91 { vec3(1.18, 1.17, 1.13) } else { Vec3::ONE };
            let nervo = seno(s * 1.4 + d.f());
            let cor = conta * ((1.0 + d.mm(0.08)) * (0.84 + 0.18 * t + degrau(0.7, 1.0, t) * 0.08 + nervo * 0.02) + grao * 0.05);
            m.por(fora, 5.0, 0.15, Amostra::nova(cor, 0.26 + 0.30 * t + (1.0 - s * s).max(0.0) * 0.06 + nervo * 0.010 + alta * 0.05, 0.95));
        }
        if m.cheio() {
            break;
        }
    }
    let mut a = m.fundo(Amostra::nova(cinza(0.55), 0.20, 0.97));
    a.alt += mecha * 0.12;
    // Pó solto, claro em asa de qualquer cor.
    let mut po = 0.0f32;
    vizinhas(uv, [34, 34], [1, 1], 557, |v, mut d| {
        let vivo = degrau(0.0, 0.1, 0.20 + mecha * 0.3 - d.f());
        po = po.max(degrau(1.0, 0.2, v.length() / d.entre(0.8, 2.0)) * d.entre(0.3, 1.0) * vivo);
    });
    revelar(a, Amostra::nova(vec3(0.55, 0.53, 0.50), a.alt + 0.03, 0.97), 0.1 + po * 0.6, vec3(0.26, 0.23, 0.19))
}

fn osso(uv: Vec2) -> Amostra {
    let q = uv + vec2(0.0, nuvem(uv, 2, 3, 2, 501) * 0.014);
    let (massa, fibra, miudo) = (nuvem(uv, 3, 3, 4, 502), nuvem(q, 5, 70, 2, 503), nuvem(uv, 34, 34, 3, 504));
    // Onde a casca do osso gastou aparece a esponja: furos juntos, com paredes finas entre eles.
    let gasta = degrau(1.10, 1.50, nuvem(uv, 3, 4, 4, 505) + miudo * 0.12);
    let e = favo(torcer(uv, 20, 2, 4.0, 506), 52, 60, 1.0, 507);
    let esponja = degrau(0.52, 0.20, e.d) * degrau(0.1, 0.4, e.id) * gasta;
    let mut poro = 0.0f32;
    vizinhas(q, [18, 26], [1, 1], 508, |v, mut d| {
        if d.chance(0.22) {
            poro = poro.max((1.0 - (v / vec2(d.entre(1.4, 4.0), d.entre(1.0, 1.7))).length_squared()).max(0.0) * d.entre(0.4, 1.0));
        }
    });
    // Trinca de sol, fina e rara, ao comprido.
    let trinca = rachas(q, [3, 9], 0.28, 1.5, 509);
    let velho = degrau(-0.1, 1.2, nuvem(uv, 4, 3, 5, 510) + gasta * 0.5);
    let cor = cinza(1.01 + massa * 0.03 + fibra * 0.018 + miudo * 0.02) * Vec3::ONE.lerp(vec3(0.88, 0.78, 0.62), velho * 0.6) * Vec3::ONE.lerp(vec3(0.46, 0.36, 0.27), (trinca * 0.55).max(poro * 0.55).max(esponja * 0.80));
    let alt = 0.66 + massa * 0.13 + fibra * 0.010 + miudo * 0.018 - gasta * 0.05 - poro * 0.08 - trinca * 0.08 - esponja * 0.20;
    Amostra::nova(cor, alt, 0.34 + velho * 0.14 + poro * 0.2 + gasta * 0.30)
}

fn pao(uv: Vec2) -> Amostra {
    let (massa, miudo, grao) = (nuvem(uv, 3, 3, 4, 511), nuvem(uv, 22, 22, 3, 522), nuvem(uv, 90, 90, 2, 512));
    // Bolhas que o forno levantou, macias; o alto delas toma mais cor.
    let mut bolha = 0.0f32;
    vizinhas(uv, [13, 13], [1, 1], 513, |v, mut d| {
        if d.chance(0.5) {
            let k = eixos(rumo(&mut d), v) * vec2(1.0, d.entre(1.0, 1.5)) / d.entre(7.0, 26.0);
            bolha = bolha.max((1.0 - k.length_squared()).max(0.0).powi(2) * d.entre(0.4, 1.0));
        }
    });
    // A casca seca estala em placas; no fio da trinca aparece a massa clara.
    let w = torcer(uv, 12, 3, 9.0, 514);
    let (g, f) = (favo(w, 9, 9, 1.0, 515), favo(w, 30, 30, 1.0, 516));
    let trinca = (degrau(0.034, 0.006, g.borda) * degrau(-0.3, 0.5, nuvem(uv, 4, 4, 2, 517))).max(degrau(0.08, 0.02, f.borda) * 0.5 * degrau(0.0, 0.8, nuvem(uv, 6, 6, 2, 518)));
    let furo = degrau(0.36, 0.05, favo(uv, 44, 44, 1.0, 519).d) * degrau(0.3, 1.0, nuvem(uv, 7, 7, 2, 520));
    // Topo dourado e base clara são da peça (`.tingir`): aqui a mancha cairia em qualquer lugar do pão.
    let tostado = 0.42 + massa * 0.09 + bolha * 0.26 + miudo * 0.12 + grao * 0.04 + (g.id - 0.5) * 0.10;
    let (cru, dourado, queimado) = (vec3(1.36, 1.54, 1.76), vec3(1.05, 1.03, 0.98), vec3(0.54, 0.38, 0.32));
    let cor = if tostado < 0.5 { tom(tostado * 2.0, cru, dourado) } else { tom(tostado * 2.0 - 1.0, dourado, queimado) };
    let cor = cor * (1.0 + grao * 0.07 - furo * 0.30) * Vec3::ONE.lerp(vec3(1.25, 1.42, 1.55), trinca * 0.25);
    let alt = 0.46 + massa * 0.10 + bolha * 0.15 + miudo * 0.05 + (g.id - 0.5) * 0.03 - trinca * 0.03 - furo * 0.09 + grao * 0.018;
    let casca = Amostra::nova(cor, alt, 0.60 - bolha * 0.14 + grao * 0.05);
    // Farinha: um véu ralo, que o grão e as bolhas da casca rasgam.
    let po = degrau(0.2, 1.7, nuvem(uv, 5, 5, 5, 521) * 0.8 + grao * 0.6 + miudo * 0.3 - bolha * 0.6);
    revelar(casca, Amostra::nova(vec3(0.76, 0.66, 0.50), alt + 0.01, 0.95), 0.1 + po * 0.40, hex(0xC98A48))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::material::{MATERIAIS, gerar};

    #[test]
    fn ponto_cai_dentro_do_seu_bloco_e_a_fileira_da_a_volta() {
        for k in 0..4000 {
            let uv = vec2(h2(k, 0, 1), h2(k, 1, 1));
            let [mut a, mut b] = [uv, uv + vec2(1.0, -1.0)].map(|p| fileiras(p, 6, 4, 0.5, 1.0, 9));
            assert!(a.v.abs().cmple(a.meia + 0.01).all(), "{uv}: {} fora de {}", a.v, a.meia);
            assert!(a.v.distance(b.v) < 0.05 && a.fil == b.fil && a.d.u() == b.d.u(), "{uv}: não dá a volta");
        }
    }

    /// A peça só sai da cor pedida se o fator tiver média 1 e quase nada bater no teto de 2.
    #[test]
    fn cor_e_relevo_ficam_na_faixa() {
        const T: usize = 128;
        for m in MATERIAIS {
            let (mut soma, mut peso, mut estouro) = (0.0, 0.0, 0);
            for c in gerar(m, T).cor.as_chunks::<4>().0 {
                let w = c[3] as f32 / 255.0;
                soma += c[..3].iter().map(|&b| hex(b as u32).z * 2.0).sum::<f32>() / 3.0 * w;
                peso += w;
                estouro += usize::from(c[..3].contains(&255));
            }
            let media = soma / peso;
            assert!((media - 1.0).abs() < 0.03, "{m:?}: média {media}");
            assert!(estouro * 25 < T * T, "{m:?}: {estouro} pontos no teto");
            let fora = (0..T * T)
                .map(|k| amostrar(m, vec2((k % T) as f32 + 0.5, (k / T) as f32 + 0.5) / T as f32))
                .inspect(|a| assert!(a.cor.is_finite() && a.cor.min_element() >= 0.0 && (0.0..1.001).contains(&a.tinta), "{m:?}: cor {}, tinta {}", a.cor, a.tinta))
                .filter(|a| !(0.0..=1.0).contains(&a.alt) || !(0.0..=1.0).contains(&a.rug))
                .count();
            assert!(fora * 100 < T * T, "{m:?}: {fora} pontos com relevo ou aspereza fora de 0..1");
        }
    }
}
