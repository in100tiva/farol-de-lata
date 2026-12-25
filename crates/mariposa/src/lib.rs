//! A mariposa: o corpo de pluma, as quatro asas impressas e o pó que elas largam.
//! Origem na barriga, cabeça em +Z; a esquerda dela é +X. As asas são modeladas abertas; quem as fecha é o jogo.
mod asa;
mod corpo;
mod pluma;
use forja::prelude::*;

/// Nome do modelo e a função que o esculpe.
pub type Receita = (&'static str, fn() -> Modelo);
/// Tudo que a família tem, para a vitrine e para o jogo. Uma linha por modelo, um arquivo por modelo ou por
/// grupo parecido: `("bigorna", bigorna::bigorna),`. O nome não pode repetir o de outra família.
pub const CATALOGO: &[Receita] = &[("mariposa", mariposa)];

/// Onde as asas giram e onde as antenas nascem.
const RAIZ: Vec3 = vec3(0.0, 0.68, 0.0);
const TESTA: Vec3 = vec3(0.0, 0.68, 1.24);

fn mariposa() -> Modelo {
    // Cada asa tem a franja e o pó dela: igual dos dois lados é só o desenho. A direita já encostou numa lâmpada.
    let (ea, da, eb, db) = (asa::alta(1, false), asa::alta(2, true), asa::baixa(3), asa::baixa(4));
    let direita = |m: Malha| m.espelhada_x();
    let [corpo, antenas, ea, ea2, da, da2, eb, eb2, db, db2] = assar_juntas([(corpo::corpo(), Vec3::ZERO), (corpo::antenas(), TESTA), (ea.cima, RAIZ), (ea.resto, RAIZ), (direita(da.cima), RAIZ), (direita(da.resto), RAIZ), (eb.cima, RAIZ), (eb.resto, RAIZ), (direita(db.cima), RAIZ), (direita(db.resto), RAIZ)]);
    // A mancha é um quadrado de luz virado para a câmera: rente à asa, metade dela sumiria debaixo da pele.
    let olho = vec3(asa::OLHO.x, RAIZ.y + 0.16, asa::OLHO.y);
    // Com o eixo trocado de lado, o mesmo ângulo sobe as duas.
    Modelo::novo("mariposa", corpo)
        .parte("asa_esquerda", asa::pintar_alta(ea, false).com(ea2), RAIZ, Vec3::Z)
        .parte("asa_direita", asa::pintar_alta(da, true).com(da2), RAIZ, Vec3::NEG_Z)
        .parte("asa_baixo_esquerda", asa::pintar_baixa(eb).com(eb2), RAIZ, Vec3::Z)
        .parte("asa_baixo_direita", asa::pintar_baixa(db).com(db2), RAIZ, Vec3::NEG_Z)
        .parte("antenas", antenas, TESTA, Vec3::X)
        .ponto("olho_esquerdo", olho, 0.0)
        .ponto("olho_direito", olho * vec3(-1.0, 1.0, 1.0), 0.0)
        .ponto("patas", vec3(0.0, 0.05, 0.6), 0.0)
}

/// Sombra de contato de peças que se mexem, cada uma vista pelas outras e no seu lugar: `acabar` só olha a própria malha.
fn assar_juntas<const N: usize>(pecas: [(Malha, Vec3); N]) -> [Malha; N] {
    let assada = juntar(pecas.iter().map(|(m, onde)| m.clone().mover_v(*onde))).assar_ao(0.5, 0.9, true);
    let mut vem = assada.v.into_iter();
    pecas.map(|(m, _)| Malha { v: m.v.into_iter().zip(&mut vem).map(|(v, a)| Vert { ao: a.ao, ..v }).collect(), i: m.i })
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O que a encomenda pediu diferente da conta da casa, que é até 8 mil triângulos e base no chão:
    /// `("farol", 45_000, [-0.4, 0.05]),` = nome, teto de triângulos, onde a base pode ficar.
    const PEDIDO: &[(&str, usize, [f32; 2])] = &[("mariposa", 26_000, [-0.4, 0.05])];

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
