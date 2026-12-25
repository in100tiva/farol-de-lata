//! Fotografa o elenco sem abrir janela.
//!
//! ```text
//! cargo run -p gente --example ver_gente                               lista os nomes
//! cargo run -p gente --example ver_gente -- maga                       prancha com 4 vistas
//! cargo run -p gente --example ver_gente -- maga --perto 0,0.9,0.1 --dist 1.6 --giro 25
//! cargo run -p gente --example ver_gente -- fila sombra sorte          todos lado a lado; só as silhuetas; 8 sorteados
//! cargo run -p gente --example ver_gente -- tira cavaleiro golpear     o personagem fazendo gestos
//! ```
use forja::esqueleto::Repouso;
use forja::prelude::*;
use gente::bicho::LOBO;
use gente::{Aparencia, CATALOGO, elenco, pessoa};
use gestos::{Ator, Ferramenta, Gesto};

/// Lado a lado, em fileiras de quatro, a primeira na frente.
fn enfileirar(nome: &'static str, corpos: Vec<Malha>) -> Modelo {
    let fileira = |(k, corpos): (usize, &[Malha])| {
        let (mut x, mut m) = (0.0, Malha::nova());
        for c in corpos {
            let (a, b) = c.limites();
            m.somar(c.clone().mover(x - a.x, 0.0, 0.0));
            x += b.x - a.x + 0.10;
        }
        m.mover(-0.5 * x, 0.0, -1.7 * k as f32)
    };
    Modelo::novo(nome, juntar(corpos.chunks(4).enumerate().map(fileira)))
}
fn todos() -> Vec<Malha> {
    CATALOGO.iter().map(|c| c.1().malha).collect()
}

/// Espada e cajado de faz de conta: cabo em +Y, lâmina virada para +Z.
fn objeto(f: Ferramenta) -> Option<Malha> {
    let pau = |de: f32, ate: f32, g: f32| capsula(Vec3::Y * de, Vec3::Y * ate, g, 8).pintar(Mat::Madeira, cor::hex(0x8A6238));
    match f {
        Ferramenta::Espada => Some(pau(-0.09, 0.07, 0.022).com(caixa(0.030, 0.03, 0.17, 0.01).mover(0.0, 0.08, 0.0).com(caixa(0.016, 0.56, 0.06, 0.004).mover(0.0, 0.37, 0.0)).pintar(Mat::Metal, cor::hex(0xAEB5BC)))),
        Ferramenta::Cajado => Some(pau(-0.44, 0.50, 0.022).com(esfera(0.07, 5).mover(0.0, 0.56, 0.0).pintar(Mat::Cera, cor::hex(0x5BC0C8)).brilhar(0.6))),
        _ => None,
    }
}

fn tira(nome: &str, gestos: &[String]) {
    let (malha, rep, ator): (Malha, Repouso, Ator) = match elenco().into_iter().find(|e| e.0 == nome) {
        Some((_, a)) => (pessoa(&a), a.medidas().repouso(), Ator { velho: a.velho(), peso: a.peso(), ..Ator::default() }),
        None => (LOBO.malha(), LOBO.medidas.repouso(), Ator::default()),
    };
    // A tira é feita para corpos de 1 u: quem é maior encolhe, e a pose sai das medidas encolhidas.
    let k = (1.0 / malha.limites().1.y).min(1.0);
    let (malha, rep) = (malha.escalar_t(k), rep.map(|p| p * k));
    for g in gestos::TODOS.iter().filter(|g| gestos.iter().any(|n| format!("{g:?}").eq_ignore_ascii_case(n))) {
        let g: Gesto = *g;
        let poses: Vec<_> = (0..8).map(|i| gestos::pose(g, gestos::duracao(g) * i as f32 / if gestos::repete(g) { 8.0 } else { 7.0 }, &rep, &ator)).collect();
        vitrine::tira(&format!("{nome}_{}", format!("{g:?}").to_lowercase()), &malha, &rep, &poses, objeto(gestos::ferramenta(g)).as_ref(), 9.5);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "tira") {
        return tira(&args[1], &args[2..]);
    }
    let mut c = CATALOGO.to_vec();
    c.push(("fila", || enfileirar("fila", todos())));
    c.push(("sombra", || enfileirar("sombra", todos().into_iter().map(|m| m.pintar(Mat::Barro, cor::hex(0x08080A))).collect())));
    c.push(("sorte", || enfileirar("sorte", (0..8).map(|s| pessoa(&Aparencia::sortear(s))).collect())));
    vitrine::rodar(&c);
}
