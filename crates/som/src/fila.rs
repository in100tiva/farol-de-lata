//! Fila de pedidos do jogo para o fio de áudio.
//!
//! O fio de áudio tem poucos milissegundos para encher cada pedaço de som: se ele alocar, pegar uma trava ou
//! esperar alguém, o som engasga. Por isso a fila é um anel de tamanho fixo com um só escritor e um só
//! leitor, combinados por dois contadores atômicos: cada lado só escreve no seu, e o par Release/Acquire
//! garante que a casa foi preenchida antes de o outro lado olhar para ela. Fila cheia recusa o pedido em vez
//! de esperar. Se o jogo chama de vários fios, quem se tranca é o lado do jogo, nunca o do áudio.
use std::cell::UnsafeCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::*};

struct Anel<T> {
    casas: Box<[UnsafeCell<T>]>,
    escritos: AtomicUsize,
    lidos: AtomicUsize,
}

// SAFETY: `Entrada` e `Saida` não se clonam e pedem `&mut self`: há um escritor e um leitor, e os contadores
// nunca deixam os dois na mesma casa.
unsafe impl<T: Send> Sync for Anel<T> {}

pub struct Entrada<T>(Arc<Anel<T>>);
pub struct Saida<T>(Arc<Anel<T>>);

/// `vazio` só preenche as casas até o primeiro uso.
pub fn fila<T: Copy>(tamanho: usize, vazio: T) -> (Entrada<T>, Saida<T>) {
    let a = Arc::new(Anel { casas: (0..tamanho).map(|_| UnsafeCell::new(vazio)).collect(), escritos: AtomicUsize::new(0), lidos: AtomicUsize::new(0) });
    (Entrada(a.clone()), Saida(a))
}

impl<T: Copy> Entrada<T> {
    /// `false` se a fila está cheia.
    pub fn por(&mut self, x: T) -> bool {
        let (e, n) = (self.0.escritos.load(Relaxed), self.0.casas.len());
        if e - self.0.lidos.load(Acquire) == n {
            return false;
        }
        // SAFETY: a casa `e` está livre e só este lado escreve.
        unsafe { *self.0.casas[e % n].get() = x };
        self.0.escritos.store(e + 1, Release);
        true
    }
}

impl<T: Copy> Saida<T> {
    pub fn tirar(&mut self) -> Option<T> {
        let l = self.0.lidos.load(Relaxed);
        if l == self.0.escritos.load(Acquire) {
            return None;
        }
        // SAFETY: a casa `l` já foi publicada e o escritor não volta a ela antes de `lidos` andar.
        let x = unsafe { *self.0.casas[l % self.0.casas.len()].get() };
        self.0.lidos.store(l + 1, Release);
        Some(x)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nada_se_perde_nem_troca_de_ordem_entre_dois_fios() {
        let (mut e, mut s) = fila(64, [0u64; 3]);
        const N: u64 = 400_000;
        let escritor = std::thread::spawn(move || {
            for k in 0..N {
                while !e.por([k, k ^ 0xABCD, k.wrapping_mul(7)]) {
                    std::hint::spin_loop();
                }
            }
        });
        for k in 0..N {
            let x = loop {
                match s.tirar() {
                    Some(x) => break x,
                    None => std::hint::spin_loop(),
                }
            };
            assert_eq!(x, [k, k ^ 0xABCD, k.wrapping_mul(7)]);
        }
        escritor.join().unwrap();
        assert!(s.tirar().is_none());
    }

    #[test]
    fn cheia_recusa() {
        let (mut e, mut s) = fila(4, 0);
        assert!((0..4).all(|k| e.por(k)) && !e.por(9));
        assert_eq!(s.tirar(), Some(0));
        assert!(e.por(4) && !e.por(9));
    }
}
