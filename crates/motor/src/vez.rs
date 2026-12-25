//! Boa vizinhança: foto, robô e vitrine rodam enquanto alguém usa o computador.
use std::fs::{File, TryLockError};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Um teste de cada vez no computador inteiro: cada um ocupa uns 500 MB e a mesma placa de vídeo do que a pessoa tem aberto.
/// A vez é do programa até ele acabar, e o sistema a solta mesmo que ele caia.
pub fn esperar_a_vez() {
    static VEZ: OnceLock<Option<File>> = OnceLock::new();
    VEZ.get_or_init(|| {
        let pasta = std::env::home_dir()?.join(".criar-jogo");
        std::fs::create_dir_all(&pasta).ok()?;
        let f = File::options().create(true).write(true).truncate(false).open(pasta.join(".vez")).ok()?;
        let ocupada = || matches!(f.try_lock(), Err(TryLockError::WouldBlock));
        if ocupada() {
            eprintln!("esperando a vez: outro teste está usando a placa de vídeo");
            let t = Instant::now();
            // Em dez minutos qualquer teste acaba: o outro travou, e este segue sem a vez.
            while ocupada() && t.elapsed().as_secs() < 600 {
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        Some(f)
    });
}

/// Abaixo do normal no processador e na fila da placa de vídeo: o que a pessoa tem aberto passa na frente.
#[cfg(windows)]
pub(crate) fn ceder() {
    use std::ffi::{c_char, c_void};
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn SetPriorityClass(programa: *mut c_void, classe: u32) -> i32;
        fn LoadLibraryA(nome: *const c_char) -> *mut c_void;
        fn GetProcAddress(biblioteca: *mut c_void, nome: *const c_char) -> Option<unsafe extern "system" fn(*mut c_void, u32) -> i32>;
    }
    const PROCESSADOR: u32 = 0x4000;
    const PLACA: u32 = 1;
    // SAFETY: mexe só neste programa; o que não existir ou falhar deixa tudo como estava.
    unsafe {
        let eu = GetCurrentProcess();
        SetPriorityClass(eu, PROCESSADOR);
        if let Some(na_placa) = GetProcAddress(LoadLibraryA(c"gdi32.dll".as_ptr()), c"D3DKMTSetProcessSchedulingPriorityClass".as_ptr()) {
            na_placa(eu, PLACA);
        }
    }
}
#[cfg(not(windows))]
pub(crate) fn ceder() {}
