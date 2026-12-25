//! A mariposa como o jogo a põe em cena, com os números de `mariposa`, em `crates/jogo/src/atores.rs`: `-- pousada`,
//! `-- abrindo`, `-- voando`, `-- voando_embaixo`, `-- lampada`. A vitrine só gira as partes; no jogo, a asa fechada
//! também encolhe.
use forja::prelude::*;

/// `asa` vai de 0, fechada, a 1, aberta; `bate` é quanto ela gira, em radianos; `alto` é quanto ela sobe.
fn pose(nome: &'static str, asa: f32, bate: f32, alto: f32) -> Modelo {
    let m = (mariposa::CATALOGO[0].1)();
    let cheia = m.partes.iter().fold(m.malha, |s, p| {
        let (larga, gira) = if p.nome.starts_with("asa") { (mistura(0.42, 1.0, asa), bate) } else { (1.0, 0.0) };
        s.com(p.malha.clone().transformar(Mat4::from_scale_rotation_translation(vec3(larga, 1.0, 1.0), Quat::from_axis_angle(p.eixo, gira), p.pivo)))
    });
    Modelo::novo(nome, cheia.mover(0.0, alto, 0.0))
}

fn main() {
    vitrine::rodar(&[
        ("pousada", || pose("pousada", 0.0, -0.35, 0.0)),
        ("abrindo", || pose("abrindo", 0.5, -0.02, 0.5)),
        ("voando", || pose("voando", 1.0, 0.40, 1.0)),
        ("voando_embaixo", || pose("voando_embaixo", 1.0, -0.28, 1.0)),
        ("lampada", || pose("lampada", 1.0, -0.95, 2.4)),
    ]);
}
