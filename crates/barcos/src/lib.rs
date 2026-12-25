//! Os barcos de corda. Origem na linha d'água, no meio do casco, proa em +Z. A chave fica a bombordo (+X), e as partes e
//! os pontos têm o mesmo nome em todos: são os que o jogo procura.
use forja::prelude::*;

mod cargueiro;
mod casco;
mod enxuga;
mod estampa;
mod ferragens;
mod lancha;
mod pesqueiro;
mod pintura;

/// Nome do modelo e a função que o esculpe.
pub type Receita = (&'static str, fn() -> Modelo);
/// Tudo que a família tem, para a vitrine e para o jogo.
pub const CATALOGO: &[Receita] = &[
    ("pesqueiro1", || pesqueiro::pesqueiro(pintura::peixe())),
    ("pesqueiro2", || pesqueiro::pesqueiro(pintura::estrela())),
    ("pesqueiro3", || pesqueiro::pesqueiro(pintura::onda())),
    ("cargueiro", cargueiro::cargueiro),
    ("lancha", lancha::lancha),
    ("espelho", pesqueiro::espelho),
    ("encalhado", pesqueiro::encalhado),
];

#[cfg(test)]
mod testes {
    use super::*;

    /// O que a encomenda pediu diferente da conta da casa, que é até 8 mil triângulos e base no chão:
    /// `("farol", 45_000, [-0.4, 0.05]),` = nome, teto de triângulos, onde a base pode ficar.
    const PEDIDO: &[(&str, usize, [f32; 2])] = &[
        ("pesqueiro1", 14_000, [-0.4, 0.05]),
        ("pesqueiro2", 14_000, [-0.4, 0.05]),
        ("pesqueiro3", 14_000, [-0.4, 0.05]),
        ("cargueiro", 22_000, [-0.4, 0.05]),
        ("lancha", 9_000, [-0.4, 0.05]),
        ("espelho", 12_000, [-0.4, 0.05]),
        ("encalhado", 14_000, [-1.2, 0.05]),
    ];

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let (_, teto, [de, ate]) = PEDIDO.iter().find(|p| p.0 == *nome).copied().unwrap_or((nome, 8_000, [-0.4, 0.05]));
            let m = faz();
            let cheia = m.montada(0.0);
            let problemas = cheia.inspecionar(0.4).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
            let base = cheia.limites().0.y;
            assert!((de..=ate).contains(&base), "{nome}: base em {base} u, fora de {de} a {ate}");
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos, e a conta é {teto}", m.triangulos());
        }
    }
}
