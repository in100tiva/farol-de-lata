//! Motor gráfico do jogo sobre wgpu (Vulkan, com DirectX 12 de reserva).
pub mod agua;
pub mod cena;
pub mod clima;
pub mod desenho;
pub mod facho;
pub mod gpu;
pub mod malhas;
pub mod relogio;
pub mod texturas;
pub mod vez;

pub use cena::*;
pub use clima::{Clima, Dia};
pub use desenho::Motor;
pub use facho::Facho;
pub use gpu::{Gpu, salvar_png};
pub use malhas::{Id, Reserva};
pub use vez::esperar_a_vez;
