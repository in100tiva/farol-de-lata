//! O que muda entre Windows e Linux: a caixa de aviso, a pasta do jogador e como a janela se apresenta.
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use winit::window::WindowAttributes;

/// Nome do jogo (o `description` do Cargo.toml), como a pessoa lê.
pub const NOME: &str = env!("CARGO_PKG_DESCRIPTION");
/// Nome do programa (o `[[bin]] name`): serve também para o ícone, o atalho e a pasta de gravação, porque só tem letra,
/// número e hífen.
pub const PROGRAMA: &str = env!("CARGO_BIN_NAME");

#[cfg(windows)]
mod aqui {
    use super::*;
    use winit::dpi::PhysicalSize;
    use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
    use winit::window::Icon;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(dono: *mut std::ffi::c_void, texto: *const u16, titulo: *const u16, tipo: u32) -> i32;
    }

    /// Triângulo de atenção, na frente das outras janelas. A do jogo espera: um clique nela esconderia a caixa atrás de uma tela parada.
    pub const JEITO: u32 = 0x30 | 0x2000 | 0x1_0000;

    pub fn caixa(texto: &str) {
        let [texto, titulo] = [texto, NOME].map(|t| t.encode_utf16().chain([0]).collect::<Vec<u16>>());
        // SAFETY: os dois textos terminam em zero e vivem até a caixa fechar.
        unsafe { MessageBoxW(std::ptr::null_mut(), texto.as_ptr(), titulo.as_ptr(), JEITO) };
    }

    pub fn pasta_do_jogador() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("APPDATA")?).join(PROGRAMA))
    }

    pub fn vestir(at: WindowAttributes) -> WindowAttributes {
        let icone = |lado| Icon::from_resource(1, Some(PhysicalSize::new(lado, lado))).ok();
        at.with_window_icon(icone(32)).with_taskbar_icon(icone(256))
    }
}

#[cfg(not(windows))]
mod aqui {
    use super::*;
    use winit::platform::x11::WindowAttributesExtX11;

    pub fn caixa(texto: &str) {
        // O zenity já vem no Mint e no Ubuntu. Sem ele, fica só a frase no terminal.
        let _ = std::process::Command::new("zenity").args(["--warning", "--no-markup", "--width=420", &format!("--title={NOME}"), &format!("--text={texto}")]).status();
    }

    pub fn pasta_do_jogador() -> Option<PathBuf> {
        let dados = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
        Some(dados.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?.join(PROGRAMA))
    }

    /// A barra de tarefas junta janela, ícone e atalho pelo nome do programa.
    pub fn vestir(at: WindowAttributes) -> WindowAttributes {
        at.with_name(PROGRAMA, PROGRAMA)
    }
}

/// Quantas vezes se avisou. O robô não vê a caixa: é por aqui que ele confere.
pub static AVISOS: AtomicU32 = AtomicU32::new(0);
/// Linha no terminal e caixa de aviso: sem console, um erro fecharia o jogo sem explicação nenhuma. Os modos invisíveis, os
/// únicos que recebem argumento, ficam só com a linha: não há ninguém para fechar a caixa.
pub fn avisar(texto: &str) {
    AVISOS.fetch_add(1, Relaxed);
    // `eprintln!` entra em pânico quando a saída de erro recusa, como num disco cheio. Quem avisa pode ser `guarda::pasta()`, e o
    // aviso de pânico pede a mesma pasta: o jogo travaria calado.
    let _ = writeln!(std::io::stderr(), "{texto}");
    if std::env::args().len() == 1 {
        aqui::caixa(texto);
    }
}
/// Onde fica a partida quando não dá para gravar ao lado do programa.
pub use aqui::pasta_do_jogador;
/// Ícone na janela e na barra de tarefas.
pub use aqui::vestir;

#[cfg(all(test, windows))]
mod testes {
    /// Abrir a caixa pediria gente para fechar: aqui só se confere o que se pede ao Windows.
    #[test]
    fn a_caixa_faz_a_janela_do_jogo_esperar() {
        assert_eq!(super::aqui::JEITO & 0x2000, 0x2000);
    }
}
