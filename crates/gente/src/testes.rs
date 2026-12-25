use crate::bicho::LOBO;
use crate::*;
use forja::esqueleto::{Osso, Pose, Repouso};
use gestos::{Ator, Gesto};

/// O que vale para qualquer um: malha sã, dentro do orçamento e com a sola no chão.
fn conferir(nome: &str, m: &Malha) {
    assert_eq!(m.inspecionar(0.4).problemas(), Vec::<String>::new(), "{nome}");
    assert!(m.triangulos() < 12_000, "{nome}: {} triângulos", m.triangulos());
    assert!(m.limites().0.y.abs() < 0.006, "{nome}: base em {}", m.limites().0.y);
}

#[test]
fn elenco_inteiro() {
    for (nome, faz) in CATALOGO {
        conferir(nome, &faz().malha);
    }
}

#[test]
fn qualquer_semente_serve() {
    for s in 0..8 {
        conferir(&format!("semente {s}"), &pessoa(&Aparencia::sortear(s)));
    }
}

#[test]
fn a_mesma_semente_da_a_mesma_pessoa() {
    let [a, b, c] = [7, 7, 8].map(|s| pessoa(&Aparencia::sortear(s)).v.iter().map(|v| (v.p, v.cor)).collect::<Vec<_>>());
    assert!(a == b && a != c);
}

#[test]
fn a_sombra_do_braco_nao_fica_no_tronco() {
    let tronco = esfera(0.3, 8).mover(0.0, 0.6, 0.0).osso(Osso::Peito as u8);
    let braco = esfera(0.2, 8).mover(0.4, 0.6, 0.0).osso(Osso::BracoE as u8);
    let (so, junto) = (assar(tronco.clone()), assar(tronco.com(braco)));
    assert!(so.v.iter().zip(&junto.v).all(|(a, b)| a.ao == b.ao));
}

/// Altura do ponto mais baixo dos pés (e das mãos, que no bicho são pés).
fn pisada(m: &Malha, rep: &Repouso, p: &Pose) -> f32 {
    use Osso::*;
    let ossos = p.matrizes(rep);
    let pe = |v: &&Vert| v.peso == 0.0 && [PeE, PeD, MaoE, MaoD].iter().any(|o| *o as u8 == v.ossos[0]);
    m.v.iter().filter(pe).map(|v| ossos[v.ossos[0] as usize].transform_point3(v.p).y).fold(f32::MAX, f32::min)
}

#[test]
fn quem_anda_pisa_no_chao() {
    let gente = elenco().map(|(nome, a)| (nome, pessoa(&a), a.medidas().repouso(), Ator { velho: a.velho(), peso: a.peso(), ..Ator::default() }));
    for (nome, m, rep, ator) in gente.into_iter().chain([("lobo", LOBO.malha(), LOBO.medidas.repouso(), Ator::default())]) {
        for i in 0..12 {
            let t = gestos::duracao(Gesto::Andar) * i as f32 / 12.0;
            // O bico passa do ponto em que o pé gira: na saída do passo ele entra no chão, como sapato que dobra.
            let y = pisada(&m, &rep, &gestos::pose(Gesto::Andar, t, &rep, &ator)) / m.limites().1.y;
            assert!((-0.055..0.055).contains(&y), "{nome}, pose {i}: sola a {y} da altura");
        }
    }
}
