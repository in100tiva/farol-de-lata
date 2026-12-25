//! Foto sem abrir janela: `cargo run -p letreiro --example ver_letreiro -- letreiro --titulo "Ação, já!"`
fn main() {
    let faz = || letreiro::letreiro(&std::env::args().skip_while(|a| a != "--titulo").nth(1).unwrap_or("Farol de Lata".into()));
    vitrine::rodar(&[("letreiro", faz)]);
}
