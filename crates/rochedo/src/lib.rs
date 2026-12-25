//! O rochedo do farol e tudo que mora nele. Origem de tudo na linha d'água, no meio.
use forja::prelude::*;

mod farol;
mod faroleiro;
mod lata;
mod miudo;
mod pedras;
mod rochedo;
mod vaga;

/// Nome do modelo e a função que o esculpe.
pub type Receita = (&'static str, fn() -> Modelo);
/// Tudo que a família tem, para a vitrine e para o jogo. Uma linha por modelo, um arquivo por modelo ou por
/// grupo parecido: `("bigorna", bigorna::bigorna),`. O nome não pode repetir o de outra família.
pub const CATALOGO: &[Receita] = &[
    ("farol", farol::farol),
    ("faroleiro", faroleiro::faroleiro),
    ("rochedo", rochedo::rochedo),
    // Uma tampa para cada pintura de pesqueiro.
    ("lanterna", || miudo::lanterna("lanterna", cor::PANO_VERMELHO)),
    ("lanterna2", || miudo::lanterna("lanterna2", cor::PANO_AZUL)),
    ("lanterna3", || miudo::lanterna("lanterna3", cor::PANO_MOSTARDA)),
    ("relogio", miudo::relogio),
    ("pedra1", pedras::pedra1),
    ("pedra2", pedras::pedra2),
    ("pedra3", pedras::pedra3),
    ("pedra4", pedras::pedra4),
    ("pedra5", pedras::pedra5),
    ("boia", miudo::boia),
    ("vaga", vaga::vaga),
];

#[cfg(test)]
mod testes {
    use super::*;

    /// O que a encomenda pediu diferente da conta da casa, que é até 8 mil triângulos e base no chão:
    /// `("farol", 45_000, [-0.4, 0.05]),` = nome, teto de triângulos, onde a base pode ficar.
    const PEDIDO: &[(&str, usize, [f32; 2])] = &[
        ("farol", 45_000, [-0.4, 0.25]),
        ("faroleiro", 6_000, [-0.4, 0.05]),
        ("rochedo", 30_000, [-1.0, -0.8]),
        ("lanterna", 900, [-0.4, 0.05]),
        ("lanterna2", 900, [-0.4, 0.05]),
        ("lanterna3", 900, [-0.4, 0.05]),
        ("relogio", 4_000, [-0.4, 0.05]),
        ("pedra1", 3_000, [-0.4, 0.05]),
        ("pedra2", 3_000, [-0.4, 0.05]),
        ("pedra3", 3_000, [-0.4, 0.05]),
        ("pedra4", 3_000, [-0.4, 0.05]),
        ("pedra5", 3_000, [-0.4, 0.05]),
        ("boia", 3_000, [-0.4, 0.05]),
        ("vaga", 5_000, [-0.4, 0.05]),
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

    fn acha(nome: &str) -> Modelo {
        (CATALOGO.iter().find(|r| r.0 == nome).unwrap().1)()
    }

    /// O jogo procura parte e ponto pelo nome: um que falte some da tela sem avisar.
    #[test]
    fn partes_pontos_e_luzes_como_a_encomenda_pede() {
        for (nome, partes) in [("farol", &["lanterna"][..]), ("faroleiro", &["braco_esquerdo", "braco_direito", "chave"]), ("relogio", &["ponteiro"]), ("boia", &["sino"])] {
            assert_eq!(acha(nome).partes.iter().map(|p| p.nome).collect::<Vec<_>>(), partes, "{nome}");
        }
        assert_eq!(acha("farol").pontos.iter().map(|p| p.nome).collect::<Vec<_>>(), ["lampada", "manivela"]);
        for nome in ["lanterna", "lanterna2", "lanterna3"] {
            assert_eq!(acha(nome).luzes.iter().map(|l| (l.raio, l.forca)).collect::<Vec<_>>(), [(2.2, 0.8)], "{nome}");
        }
    }

    /// O jogo pendura a lanterna 1,9 vez maior: 0,2 u de raio, com o meio 0,25 u abaixo do gancho.
    #[test]
    fn o_varal_sobe_em_volta_da_torre_sem_bater_nela() {
        let (varal, torre) = (acha("rochedo").pontos, acha("farol").montada(0.0));
        let torre = Arvore::nova(&torre);
        assert_eq!(varal.len(), 30);
        for (k, p) in varal.iter().enumerate() {
            assert_eq!(p.nome, format!("lanterna{}", k + 1));
            assert!(k == 0 || p.p.y > varal[k - 1].p.y, "{} não sobe", p.nome);
            assert!(p.p.with_y(0.0).length() < 2.8, "{} passa da beira do rochedo", p.nome);
            assert!(torre.mais_perto(p.p - Vec3::Y * 0.25, 0.2, |_| true).is_none(), "{} entra na torre", p.nome);
        }
    }
}
