//! Gente e bicho: malhas inteiras feitas por código, já presas ao esqueleto da `forja` e com a sombra de contato
//! assada. Escreva uma [`Aparencia`] (ou sorteie uma), chame [`pessoa`] e mexa com o crate `gestos`.
//!
//! As partes são públicas de propósito: personagem que não sai de uma ficha se monta juntando `corpo`, `rosto`,
//! `pelo`, `roupa` e as ferramentas da `bancada`, como fazem `robo`, `monstro` e `bicho`.
pub mod aparencia;
pub mod armadura;
pub mod bancada;
pub mod bicho;
pub mod boneco;
pub mod chapeu;
pub mod corpo;
pub mod monstro;
pub mod pelo;
pub mod robo;
pub mod rosto;
pub mod roupa;
#[cfg(test)]
mod testes;

pub use aparencia::{Aparencia, Barba, Cabelo, Cara, Chapeu, Cima, Especie, Tecido};

use armadura::COTA;
use bancada::{Pano, assar};
use boneco::Boneco;
use forja::prelude::*;
use roupa::Prova;

/// Personagem inteiro no espaço do modelo: pés no chão, frente em +Z.
pub fn pessoa(a: &Aparencia) -> Malha {
    let b = Boneco::novo(a);
    assar(match a.especie {
        Especie::Gente => gente(&b),
        Especie::Robo => robo::robo(&b),
        Especie::Monstro => monstro::monstro(&b),
    })
}

fn gente(b: &Boneco) -> Malha {
    let a = &b.a;
    let armado = a.cima == Cima::Armadura;
    let manga = match a.cima {
        Cima::Casaco => a.cima_pano,
        Cima::Armadura => COTA,
        _ => a.camisa,
    };
    let bota = if armado { (Mat::Metal, armadura::ACO * 0.85) } else { (Mat::Couro, cor::hex(0x5E3B24)) };
    let calca = corpo::calca(b).pintar(a.calca.0, a.calca.1);
    // Quem usa casaco só mostra a camisa na abertura da frente.
    let fecha = |v: &mut Vert| if a.cima == Cima::Casaco && v.p.z < 2.2 * v.p.x.abs() { (v.mat, v.cor) = a.cima_pano };
    let mut corpo = if armado { corpo::tronco(b).pintar(COTA.0, COTA.1).com(armadura::couraca(b)) } else { corpo::tronco(b).pintar(a.camisa.0, a.camisa.1).cada(fecha) };
    if a.saia > 0.0 {
        corpo.somar(roupa::saia_do_corpo(b, a.saia));
    }
    let pele = if a.chapeu == Chapeu::Elmo { chapeu::vulto(b) } else { rosto::cabeca(b) };
    let cano = b.m.pe + 0.42 * b.m.perna * if a.saia > 0.0 { 0.55 } else { 0.70 };
    let p = Prova { b, corpo: Pano::novo(&corpo), manga, bota, cano };
    let rosto = Pano::novo(&pele);
    let mut m = juntar([corpo, calca, pele, corpo::pescoco(b), rosto::olhos(&b.r, b.olho * b.h, cor::hex(0x5B3A22), cor::hex(0xF1ECE0))]);
    for s in [1.0, -1.0] {
        m.somar(corpo::manga(b, s).pintar(manga.0, manga.1)).somar(corpo::bota(b, s, bota, cano));
        m.somar(corpo::mao(b, s, 1.0, 0.0).pintar(if armado { Mat::Couro } else { Mat::Pele }, if armado { cor::hex(0x3A2C22) } else { a.pele }));
    }
    m.somar(p.vestir()).somar(chapeu::chapeu(b)).somar(rosto::palpebras(&b.r, b.olho * b.h, b.palpebra, (Mat::Pele, a.pele * 0.86)));
    if a.chapeu != Chapeu::Elmo {
        m.somar(rosto::sobrancelhas(b, &rosto, 1.0)).somar(rosto::boca(b, &rosto)).somar(pelo::pelos(b, &rosto, &p.corpo));
        if a.velho() > 0.4 {
            m.somar(rosto::oculos(b));
        }
    }
    m
}

/// Elenco de mostra: um de cada silhueta. Copie uma linha e mude, é o jeito mais rápido de criar alguém.
pub fn elenco() -> [(&'static str, Aparencia); 7] {
    let a = Aparencia::default();
    let c = cor::hex;
    [
        ("camponesa", Aparencia { idade: 28.0, altura: 0.98, cabecas: 4.8, porte: 0.95, cara: Cara::Alegre, cabelo: Cabelo::Trancas, pelo: c(0x8A4A26), camisa: (Mat::Feltro, c(0xE6DABD)), calca: (Mat::Feltro, c(0x9C4633)), saia: 0.82, cima: Cima::Avental, cima_pano: (Mat::Jeans, c(0x7F9C98)), chapeu: Chapeu::Lenco, contra: c(0xD39A35), semente: 3, ..a }),
        ("menino", Aparencia { idade: 9.0, altura: 0.68, cabecas: 3.4, pele: c(0x6B432E), cara: Cara::Alegre, cabelo: Cabelo::Crespo, pelo: c(0x2A2020), camisa: (Mat::Trico, c(0xD0722F)), calca: (Mat::Jeans, c(0x4C6480)), contra: c(0x3F7A74), semente: 5, ..a }),
        ("velho", Aparencia { idade: 76.0, altura: 0.92, cabecas: 4.5, barriga: 0.55, cara: Cara::Serena, cabelo: Cabelo::Careca, barba: Barba::Curta, pelo: c(0xE8E2D6), camisa: (Mat::Feltro, c(0xCFC3A4)), calca: (Mat::Jeans, c(0x4A4640)), cima: Cima::Casaco, cima_pano: (Mat::Feltro, c(0x74323A)), semente: 7, ..a }),
        ("cavaleiro", Aparencia { altura: 1.08, cabecas: 6.0, porte: 1.2, barriga: 0.1, calca: COTA, cima: Cima::Armadura, cima_pano: (Mat::Feltro, c(0x2F4E7C)), chapeu: Chapeu::Elmo, contra: c(0xC23A2C), semente: 9, ..a }),
        ("maga", Aparencia { idade: 40.0, altura: 1.04, cabecas: 5.6, porte: 0.9, barriga: 0.05, pele: c(0xC98C66), cara: Cara::Brava, pelo: c(0x2A2020), camisa: (Mat::Feltro, c(0x6E6A9C)), calca: (Mat::Feltro, c(0x625E92)), saia: 0.97, cima: Cima::Capa, cima_pano: (Mat::Feltro, c(0x231F3D)), chapeu: Chapeu::Capuz, contra: c(0xC79A45), semente: 11, ..a }),
        ("robo", Aparencia { especie: Especie::Robo, altura: 0.95, cabecas: 3.2, porte: 1.05, camisa: (Mat::Louca, c(0x3F8F8B)), calca: (Mat::Metal, c(0x8E9499)), contra: c(0xFFC45A), semente: 13, ..a }),
        ("monstro", Aparencia { especie: Especie::Monstro, altura: 1.5, cabecas: 4.4, porte: 1.75, barriga: 0.6, pele: c(0x5F7C8C), cara: Cara::Brava, pelo: c(0x4A2E22), calca: (Mat::Couro, c(0x4E3524)), semente: 15, ..a }),
    ]
}

fn do_elenco(nome: &'static str) -> Modelo {
    let a = elenco().into_iter().find(|e| e.0 == nome).expect("nome do elenco").1;
    Modelo::novo(nome, pessoa(&a)).ocupa(0.0, 0.0, 1.3 * a.medidas().ombro)
}

/// Nome do modelo e a função que o esculpe.
pub type Receita = (&'static str, fn() -> Modelo);
pub const CATALOGO: &[Receita] = &[
    ("camponesa", || do_elenco("camponesa")),
    ("menino", || do_elenco("menino")),
    ("velho", || do_elenco("velho")),
    ("cavaleiro", || do_elenco("cavaleiro")),
    ("maga", || do_elenco("maga")),
    ("robo", || do_elenco("robo")),
    ("monstro", || do_elenco("monstro")),
    ("lobo", || Modelo::novo("lobo", bicho::LOBO.malha()).ocupa(0.0, 0.0, 0.35)),
];
