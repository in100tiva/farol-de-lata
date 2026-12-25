//! Árvore, pedras, banco, semente e o mato miúdo. É a família que serve de molde para as outras.
use forja::prelude::*;

mod arvore;
mod banco;
mod miudo;
mod pedras;
mod semente;

/// Nome do modelo e a função que o esculpe.
pub type Receita = (&'static str, fn() -> Modelo);
/// Tudo que a família tem, para a vitrine e para o jogo.
pub const CATALOGO: &[Receita] = &[
    ("arvore_a", || arvore::arvore("arvore_a", 3)),
    ("arvore_b", || arvore::arvore("arvore_b", 8)),
    ("banco", banco::banco),
    ("pedregulho", pedras::pedregulho),
    ("rocha", pedras::rocha),
    ("semente", semente::semente),
];

/// Mato miúdo, desenhado aos milhares: nome, malha e quantos nascem por u² de clareira.
/// O motor mostra os dois lados de cada triângulo, então não use `dois_lados`.
pub type Mato = (&'static str, fn() -> Malha, f32);
pub const MIUDO: &[Mato] = &[("grama", miudo::grama, 4.4), ("relva", miudo::relva, 3.6), ("flor", miudo::flor, 0.22), ("folha_seca", miudo::folha_seca, 0.35)];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let m = faz();
            let teto = if nome.starts_with("arvore") { 17_500 } else { 6_500 };
            let cheia = m.montada(0.0);
            let problemas = cheia.inspecionar(0.4).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
            let base = cheia.limites().0.y;
            assert!((-0.4..=0.05).contains(&base), "{nome}: base em {base} u");
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos", m.triangulos());
        }
        for (nome, faz, _) in MIUDO {
            let m = faz();
            assert!(m.triangulos() <= 70, "{nome}: {} triângulos", m.triangulos());
            assert!(m.v.iter().all(|v| v.p.y > 0.01 || v.vento < 0.05), "{nome}: pé solto ao vento");
        }
    }
}
