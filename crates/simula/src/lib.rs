//! As regras do Farol de Lata em números: o facho, os barcos que vêm atrás dele e o mar que atrapalha.
//!
//! Não sabe nada de janela, desenho ou som. O jogo chama `Mundo::passar(dt)`, diz para onde a mão aponta
//! (`mirar`) e gira a manivela; depois lê de volta o estado e a lista de `Evento`.
//! Com a mesma semente e as mesmas ações, o resultado é sempre o mesmo. Medidas em u, com o farol no zero.
pub mod mar;
pub mod mundo;
pub mod noite;
pub mod robo;

pub use mar::Pedra;
pub use mundo::{Barco, Mundo, Partida};
pub use noite::{LUA, NOITES, Noite, Peca, Tipo, noite};
pub use robo::{Jeito, Robo};

use glam::Vec2;

/// O que o jogo mostra, toca ou escreve. Some depois de lido. O número é o do barco.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Evento {
    Anoiteceu,
    Chegou(u32),
    /// A luz tocou pela primeira vez: o barco ganha cor; a mariposa, não.
    Mostrou { id: u32, tipo: Tipo },
    DeuCorda(u32),
    SemCorda(u32),
    /// A mariposa abriu as asas e vem para a lâmpada.
    Acordou(u32),
    /// Perdeu a luz de vista e pousou de novo.
    Pousou(u32),
    /// Cobriu a lâmpada e apagou lanternas da parede.
    Cobriu { id: u32, lanternas: u32 },
    /// Faltam poucos segundos para o barco bater.
    Sino(u32),
    /// Escorregou por uma pedra, sem afundar.
    Raspou(u32),
    /// `true` = o bote salvou quem estava nele.
    Bateu { id: u32, p: Vec2, bote: bool },
    /// Foi embora sem ninguém chamar.
    Sumiu(u32),
    Salvou { id: u32, lanternas: u32 },
    /// A onda vem deste lado, em graus.
    OndaArma(f32),
    /// Bateu no vidro. `true` = a lâmpada apagou.
    OndaBate(bool),
    Acendeu,
    /// O clarão mostra as pedras no lugar novo.
    Raio,
    /// Fim da noite; `false` = perdeu barcos demais e a noite se repete.
    Amanheceu(bool),
}

/// Direção no mar (0 = +Z, 90 = +X) a partir de graus.
pub fn rumo(graus: f32) -> Vec2 {
    let (s, c) = graus.to_radians().sin_cos();
    Vec2::new(s, c)
}
/// Graus de uma direção, na mesma convenção de `rumo`.
pub fn graus(d: Vec2) -> f32 {
    d.x.atan2(d.y).to_degrees()
}
/// Diferença entre dois rumos pelo lado mais curto, de -180 a 180.
pub fn volta(graus: f32) -> f32 {
    (graus + 540.0).rem_euclid(360.0) - 180.0
}
