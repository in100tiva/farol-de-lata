//! Forja: oficina de modelos 3D por código.
//!
//! Uma peça do jogo é uma função curta em Rust que combina formas de base (`formas`), escultura em
//! barro (`barro`) e detalhes de artesanato (`detalhe`). A forja cuida do trabalho repetido: UV,
//! normais, sombra de contato, inspeção de defeitos e texturas.
//!
//! Escala: 1 u = a altura de um personagem comum. Y é para cima, a frente da peça olha +Z.
pub mod barro;
pub mod cor;
pub mod detalhe;
pub mod enxuga;
pub mod esqueleto;
pub mod estampa;
pub mod formas;
pub mod malha;
pub mod material;
pub mod modelo;
pub mod oclusao;
pub mod ruido;
pub mod simplifica;
pub mod texturas;
pub mod validar;

pub mod prelude {
    pub use crate::barro::Barro;
    pub use crate::cor;
    pub use crate::detalhe::*;
    pub use crate::formas::*;
    pub use crate::malha::{Malha, Vert, juntar};
    pub use crate::material::Mat;
    pub use crate::modelo::{Luz, Modelo, Parte, Ponto};
    pub use crate::oclusao::Arvore;
    pub use crate::ruido::*;
    pub use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
    pub use std::f32::consts::{PI, TAU};
}
