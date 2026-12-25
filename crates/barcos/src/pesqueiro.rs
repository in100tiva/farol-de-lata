//! O pesqueiro e o que se faz dele: as três pinturas, o espelho e o encalhado.
use crate::casco::Casco;
use crate::enxuga::enxugar;
use crate::estampa::{Chapa, carimbar, lisa, montar, quadro, risco, roda};
use crate::ferragens::*;
use crate::pintura::*;
use forja::prelude::*;

const CASCO: Casco = Casco { meio: 1.45, boca: 0.52, borda: 0.45, sobe: [0.32, 0.13], curva: 2.2, fundo: 0.24, pe: [0.62, 0.84], bojo: -0.15, proa: [2.9, 0.74], popa: [4.0, 0.5], dobra: 0.062 };
/// Onde a chave entra no casco e onde a bandeira se prende no mastro.
const EIXO: Vec3 = vec3(0.49, 0.25, -0.10);
const ADRICA: Vec3 = vec3(0.0, 1.22, 0.78);
/// Altura da emenda da chapa pintada com a creme, do fundo à borda.
const EMENDA: f32 = 0.74;

/// 3,0 × 1,1 u.
pub fn pesqueiro(p: Pintura) -> Modelo {
    completo("pesqueiro", montar(chapas(&p, true), 0.16, 0.5, |m| m), p.flamula)
}

/// O que fugiu da fábrica antes da tinta: chapa polida, com a solda à mostra e queimada em volta.
pub fn espelho() -> Modelo {
    let p = peixe();
    let mut l: Vec<Chapa> = vec![];
    for (k, c) in chapas(&p, true).into_iter().enumerate() {
        // Na ordem de `chapas`: as duas do casco, o convés, a cabine, o telhado e a chaminé.
        let imprime: Box<dyn Fn(Malha) -> Malha> = match k {
            0 | 1 => Box::new(|m| queimada(horizonte(m))),
            2 | 7 => Box::new(espelhada),
            6 => Box::new(horizonte),
            8 => Box::new(em_pe),
            _ => Box::new(|m| m),
        };
        l.push(Chapa { malha: c.malha.cada(|v| v.cor = if v.cor == NUA { CLARAO } else { PRATA }), lugar: c.lugar, imprime });
    }
    let emenda = |s: f32| (0..=60).map(|k| CASCO.costado(mistura(0.03, 0.97, k as f32 / 60.0), EMENDA) * vec3(s, 1.0, 1.0)).collect::<Vec<_>>();
    l.extend([1.0, -1.0].map(|s| lisa(solda(&emenda(s)))));
    for (x, z) in [(0.335, 0.385), (-0.335, 0.385), (0.335, -0.385), (-0.335, -0.385)] {
        l.push(Chapa { lugar: cabine_torta(), ..lisa(solda(&[vec3(x, 0.02, z), vec3(x, 0.69, z)])) });
    }
    completo("espelho", montar(l, 0.16, 0.5, |m| m), PRATA)
}

/// O pesqueiro que se perdeu: a proa no ar, a popa no fundo, e ninguém nas janelas. Sem a chave nem a bandeira, a silhueta é
/// outra de qualquer lado, e não se confunde com a de quem ainda precisa de luz.
pub fn encalhado() -> Modelo {
    let p = peixe();
    let casco = montar(chapas(&p, false), 0.12, 0.5, |m| enferrujar(desbotar(m.refinar(0.07).deformar(amassar))));
    Modelo::novo("encalhado", enxugar(casco, 0.006).simplificar(13_900, 0.02).girar_z(40.0).girar_x(-34.0).mover(0.20, -0.16, 0.10))
}

/// As partes e os pontos, os mesmos em tudo que boia com este casco.
fn completo(nome: &'static str, malha: Malha, cor: Vec3) -> Modelo {
    Modelo::novo(nome, malha)
        .parte("chave", chave(0.25, 0.20, 0.38), EIXO, Vec3::X)
        .parte("bandeira", flamula(0.5, cor), ADRICA, Vec3::Y)
        .ponto("luz_verde", vec3(-0.60, 0.52, 0.30), 0.0)
        .ponto("luz_vermelha", vec3(0.60, 0.52, 0.30), 0.0)
        .ponto("luz_branca", vec3(0.0, 1.50, 0.78), 0.0)
        .ponto("esteira", vec3(0.0, 0.05, -1.5), 0.0)
        .ponto("fumaca", chamine_torta().transform_point3(Vec3::Y * BOCA), 0.0)
        .ponto("lanterna", vec3(0.0, 0.80, 0.20), 0.0)
}

/// O casco vem nas duas primeiras. `viva` põe gente nas janelas.
fn chapas(p: &Pintura, viva: bool) -> Vec<Chapa<'_>> {
    let mut l = vec![];
    for s in [1.0, -1.0] {
        let m = CASCO.metade(&[(EMENDA, p.tinta), (1.0, cor::CREME)], 32);
        l.push(Chapa { malha: if s > 0.0 { m } else { m.espelhada_x().deslocar_uv(0.6, 0.3) }, lugar: Mat4::IDENTITY, imprime: Box::new(move |m| costado(m, p, s)) });
    }
    l.push(Chapa { malha: CASCO.conves(0.05, 28, 6).pintar(Mat::Lata, p.tinta), lugar: Mat4::IDENTITY, imprime: Box::new(|m| conves(m, p)) });
    l.push(lisa(CASCO.quilhas()));
    l.push(lisa(mastro(vec3(0.0, 0.38, 0.82), vec3(0.0, 1.42, 0.78), 0.046)));
    l.push(lisa(arruela(EIXO, 0.105)));
    let planta = arredondar(&[vec2(-0.42, -0.48), vec2(0.42, -0.48), vec2(0.42, 0.48), vec2(-0.42, 0.48)], 0.15, 4, true);
    let telhado = chapa(&planta, &[], 0.11, 0.05).girar_x(-90.0).mover(0.0, 0.74, 0.0).pintar(Mat::Lata, p.tinta);
    l.push(Chapa { malha: creme(caixa(0.70, 0.70, 0.80, 0.045).mover(0.0, 0.35, 0.0)), lugar: cabine_torta(), imprime: Box::new(move |m| cabine(m, p, viva)) });
    l.push(Chapa { malha: telhado, lugar: cabine_torta(), imprime: Box::new(|m| carimbar(m, f32::MAX, |v| v.p.y - 0.762, tinta(cor::CREME))) });
    l.push(chamine(chamine_torta(), 1.0, 1.0, cor::CREME, p.tinta));
    l
}
/// Onde a cabine e a chaminé assentam: tortas, como quem soldou deixou.
fn cabine_torta() -> Mat4 {
    Mat4::from_translation(vec3(0.03, 0.37, -0.72)) * Mat4::from_rotation_z(7.5f32.to_radians()) * Mat4::from_rotation_y(-4f32.to_radians())
}
fn chamine_torta() -> Mat4 {
    cabine_torta() * Mat4::from_translation(vec3(0.13, 0.78, -0.22)) * Mat4::from_rotation_z(-5f32.to_radians())
}

fn costado(m: Malha, p: &Pintura, s: f32) -> Malha {
    let m = emblema(m, &p.desenho, p.no_costado, |v| (v.p.y < 0.40 && v.p.y > -0.06).then(|| vec2(v.p.z, v.p.y) - vec2(0.68, 0.145)));
    let m = CASCO.rebites(CASCO.luz_de_bordo(m, s, 0.30, 0.075), 0.112, 0.24);
    if s > 0.0 { m } else { raspada(m, s, vec3(-0.34, 0.30, 0.98), 1.0) }
}
/// O desenho no meio do convés e, na proa, o rolo de corda preso no mastro.
fn conves(m: Malha, p: &Pintura) -> Malha {
    let palha = cor::hex(0xE2CF9E);
    let m = emblema(m, &p.desenho, 0.84, |v| Some(vec2(v.p.z - 0.18, v.p.x)));
    let onde = |v: &Vert| vec2(v.p.x + 0.02, v.p.z - 1.07);
    let ponta = linha(&[(0.115, 0.0), (0.135, -0.09), (0.11, -0.18), (0.03, -0.24)], 9);
    let m = carimbar(m, 0.045, |v| roda(onde(v), Vec2::ZERO, 0.132).min(risco(onde(v), &ponta, 0.018)), tinta(palha));
    carimbar(m, 0.034, |v| [0.045, 0.092].map(|r| (onde(v).length() - r).abs() - 0.009).into_iter().fold(f32::MAX, f32::min), tinta(palha * 0.45))
}
fn cabine(mut m: Malha, p: &Pintura, viva: bool) -> Malha {
    for (lado, meia) in [(Vec3::Z, vec2(0.25, 0.135)), (Vec3::X, vec2(0.19, 0.135)), (Vec3::NEG_X, vec2(0.19, 0.135))] {
        let c = vec2(-0.13 * lado.x, 0.45);
        m = vidraca(m, lado, c, meia, p.tinta);
        if viva {
            m = gente(m, Gente::Pescador, lado, c - vec2(0.02, 0.005), 0.24, |q| quadro(q, c, meia, 0.05), p.flamula);
        }
    }
    for lado in [Vec3::X, Vec3::NEG_X] {
        m = vidraca(m, lado, vec2(0.22 * lado.x, 0.45), vec2(0.075, 0.135), p.tinta);
    }
    passagem(m, Vec3::NEG_Z, 0.0, 0.58, p.tinta)
}

/// Metal de verdade, no mar preto, só reflete preto. O polido é impresso, como em qualquer brinquedo: chapa cinza, clarão
/// branco e sombra.
const PRATA: Vec3 = cor::hex(0x89939A);
const CLARAO: Vec3 = Vec3::splat(1.35);
/// Nas paredes, a faixa escura do horizonte e o céu claro em cima dela.
fn horizonte(m: Malha) -> Malha {
    let (de, ate) = m.faixa(Vec3::Y);
    let faixa = |v: &Vert, em: f32, meia: f32| if v.n.y.abs() < 0.6 { (v.p.y - mistura(de, ate, 0.42) - em - 0.02 * (v.p.z * 6.0 + v.p.x * 4.0).sin()).abs() - meia } else { 1.0 };
    let m = carimbar(m, 0.10, |v| faixa(v, 0.0, 0.05), tinta(PRATA * 0.25));
    carimbar(m, 0.10, |v| faixa(v, 0.105, 0.055), tinta(CLARAO))
}
/// No convés e no telhado, os dois clarões de través que todo mundo lê como espelho.
fn espelhada(m: Malha) -> Malha {
    let clarao = |v: &Vert| {
        let s = (v.p.z * 0.8 + v.p.x * 0.6 - 0.10).rem_euclid(1.1);
        ((s - 0.15).abs() - 0.12).min((s - 0.39).abs() - 0.055)
    };
    carimbar(m, 0.09, |v| if v.n.y > 0.7 { clarao(v) } else { 1.0 }, tinta(CLARAO))
}
/// No que é redondo e está em pé o reflexo também fica em pé.
fn em_pe(m: Malha) -> Malha {
    let risca = |v: &Vert, em: f32, meia: f32| ((v.p.x.atan2(v.p.z) - em).abs() - meia) * 0.15;
    let m = carimbar(m, 0.06, |v| risca(v, -0.5, 0.45).min(risca(v, 2.2, 0.45)), tinta(PRATA * 0.25));
    goela(carimbar(m, 0.06, |v| risca(v, 0.75, 0.35).min(risca(v, -1.9, 0.30)), tinta(CLARAO)), 1.0, 1.0)
}
/// O calor da solda dos dois lados da emenda: cada gota queimou o seu tanto, azul encostado nela e palha mais longe.
fn queimada(m: Malha) -> Malha {
    let onde = |v: &Vert| if v.n.y.abs() < 0.8 { vec2(v.p.z, v.p.y - mistura(-CASCO.fundo, CASCO.altura(v.p.z), EMENDA)) } else { Vec2::splat(9.0) };
    let gota = |q: Vec2| {
        let k = (q.x / 0.16).round();
        vec2(q.x - k * 0.16, q.y).length() - 0.105 - 0.02 * (k * 2.3).sin()
    };
    let m = carimbar(m, 0.06, |v| gota(onde(v)), tinta(cor::hex(0xA99C84)));
    carimbar(m, 0.10, |v| onde(v).y.abs() - 0.046, tinta(cor::hex(0x6C7084)))
}
/// A pedra ganhou: a proa encolhe, vira de lado e enruga, e o mastro dobra no pé.
fn amassar(p: Vec3) -> Vec3 {
    if p.x.abs() < 0.15 && (0.2..0.95).contains(&p.z) && p.y > 0.58 {
        let pe = vec3(0.0, 0.58, 0.80);
        return pe + Quat::from_rotation_x(-0.75 * degrau(0.0, 0.30, p.y - pe.y)) * (p - pe);
    }
    let s = degrau(0.60, 1.45, p.z);
    let ruga = 0.045 * s * (p.z * 24.0 + p.y * 6.0).sin();
    vec3(p.x * (1.0 + 0.3 * s) + 0.30 * s * s + ruga, p.y - 0.12 * s + ruga * 0.6, p.z - 0.40 * s * s)
}
/// Anos de sal: a tinta escurece, esfria e quase perde a cor, e de longe não se confunde com a de barco vivo.
fn desbotar(m: Malha) -> Malha {
    m.cada(|v| v.cor = cor::saturar(v.cor, 0.35) * vec3(0.56, 0.61, 0.70))
}
/// A ferrugem come mais em baixo, onde fica molhado, e na proa batida; e escorre pela tinta.
fn enferrujar(m: Malha) -> Malha {
    let podre = |p: Vec3| 0.30 * (0.20 - fbm3(p * 2.4, 3, 11) - 0.35 * degrau(0.5, 1.1, p.z) - 0.25 * degrau(0.20, -0.20, p.y));
    let escorre = |v: &Vert| (0..4).map(|k| podre(v.p + Vec3::Y * (0.06 * k as f32)) + 0.008 * k as f32).fold(f32::MAX, f32::min);
    let m = carimbar(m, 0.10, |v| escorre(v) - 0.010, tinta(cor::FERRUGEM * 0.55));
    carimbar(m, 0.10, |v| podre(v.p), |v| (v.mat, v.cor) = (Mat::Ferrugem, cor::FERRUGEM * 1.15))
}
