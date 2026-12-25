//! Os ícones da interface: os mesmos modelos do jogo, fotografados sozinhos.
use crate::acervo::Acervo;
use glam::Affine3A;
use motor::{Corpo, Motor};
use painel::{Olhar, figura};
use std::time::{Duration, Instant};
use tela::{CELULA, Tela};

const BARCO: Olhar = Olhar { giro: 58.0, inclina: 22.0, fov: 18.0 };
/// Nome da figura na interface, modelo e de onde se olha.
const FIGURAS: &[(&str, &str, Olhar)] = &[
    ("ico_barco1", "pesqueiro1", BARCO),
    ("ico_barco2", "pesqueiro2", BARCO),
    ("ico_barco3", "pesqueiro3", BARCO),
    ("ico_cargueiro", "cargueiro", BARCO),
    ("ico_espelho", "espelho", BARCO),
    ("ico_lancha", "lancha", BARCO),
];

/// Retrato de um modelo do acervo: `CELULA` × `CELULA`, com a cor já multiplicada pela opacidade.
pub fn retrato(mt: &mut Motor, a: &Acervo, modelo: &str, olhar: Olhar) -> Option<Vec<u8>> {
    let p = a.acha(modelo)?;
    let corpos: Vec<Corpo> = std::iter::once(Corpo::novo(p.id, Affine3A::IDENTITY)).chain(p.partes.iter().map(|x| Corpo::novo(x.id, Affine3A::from_translation(x.pivo)))).map(|c| Corpo { aceso: 0.7, ..c }).collect();
    Some(figura(mt, &corpos, &[], p.limites, olhar))
}

/// Tudo que a interface mostra, quando os modelos chegam. Fotografa a partir da figura `de` por uns instantes e
/// devolve em qual parou: numa placa fraca, todas num quadro só deixariam a janela sem responder.
pub fn tirar(mt: &mut Motor, tela: &mut Tela, a: &Acervo, de: usize) -> Option<usize> {
    let t = Instant::now();
    for (k, &(nome, modelo, olhar)) in FIGURAS.iter().enumerate().skip(de) {
        if t.elapsed() > Duration::from_millis(40) {
            return Some(k);
        }
        if let Some(px) = retrato(mt, a, modelo, olhar) {
            tela.guardar_figura(&mt.gpu, nome, CELULA, CELULA, &px);
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;
    use simula::Tipo;

    #[test]
    fn a_parede_da_manha_tem_figura_de_todo_barco() {
        for tipo in [Tipo::Pesqueiro, Tipo::Cargueiro, Tipo::Espelho, Tipo::Lancha] {
            for id in 0..3 {
                let nome = painel::retrato(id, tipo);
                assert!(FIGURAS.iter().any(|f| f.0 == nome), "{tipo:?} {id} pede {nome}, que ninguém fotografa");
            }
        }
    }
}
