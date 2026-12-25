//! Tudo que já foi sintetizado, e os fios que sintetizam no fundo sem pesar no jogo.
//!
//! Cada som aparece quando fica pronto (`OnceLock`): ler é só uma olhada atômica, então a mesa ao vivo pode
//! perguntar sem esperar. Em 16 bits, tudo junto fica perto de 105 MB, mais da metade em músicas.
use crate::ambiente::CAMADAS;
use crate::efeitos::{sintetizar, variantes};
use crate::mesa::Painel;
use crate::musicas::peca;
use crate::{Ambiente, Efeito, Musica};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};

pub const MUSICAS: usize = Musica::TODOS.len();
const FIOS: usize = 3;

pub struct Banco {
    efeitos: Vec<Vec<OnceLock<Vec<i16>>>>,
    camadas: [OnceLock<Vec<i16>>; CAMADAS],
    musicas: [OnceLock<Vec<[i16; 2]>>; MUSICAS],
    /// Músicas que algum fio já pegou para gravar.
    pegas: [AtomicBool; MUSICAS],
    /// O jogo fechou: ninguém começa tarefa nova.
    pub fechado: AtomicBool,
}

enum Tarefa {
    Efeito(Efeito, u32),
    Camada(usize),
    Musica(Musica),
}

impl Banco {
    pub fn novo() -> Self {
        Banco {
            efeitos: Efeito::TODOS.iter().map(|&e| (0..variantes(e)).map(|_| OnceLock::new()).collect()).collect(),
            camadas: Default::default(),
            musicas: Default::default(),
            pegas: Default::default(),
            fechado: AtomicBool::new(false),
        }
    }

    pub fn efeito(&self, e: Efeito, variante: usize) -> Option<&[i16]> {
        self.efeitos[e as usize][variante].get().map(Vec::as_slice)
    }
    pub fn camada(&self, k: usize) -> Option<&[i16]> {
        self.camadas[k].get().map(Vec::as_slice)
    }
    pub fn musica(&self, k: usize) -> Option<&[[i16; 2]]> {
        self.musicas[k].get().map(Vec::as_slice)
    }

    pub fn fazer_efeito(&self, e: Efeito, v: u32) {
        let _ = self.efeitos[e as usize][v as usize].set(sintetizar(e, v).iter().map(|x| (x * 32767.0) as i16).collect());
    }
    /// Grava a música, se nenhum outro fio já a pegou.
    pub fn fazer_musica(&self, m: Musica) {
        if !self.pegas[m as usize].swap(true, Relaxed) {
            let _ = self.musicas[m as usize].set(peca(m).gravar(None));
        }
    }

    /// Faz tudo, nesta ordem: efeitos, ambiente e músicas. A música que o jogo já pediu fura a fila.
    pub fn trabalhar(&self, painel: &Painel) {
        let efeitos = Efeito::TODOS.iter().flat_map(|&e| (0..variantes(e)).map(move |v| Tarefa::Efeito(e, v)));
        let tarefas = efeitos.chain((0..CAMADAS).map(Tarefa::Camada)).chain(Musica::TODOS.iter().map(|&m| Tarefa::Musica(m)));
        tarefas.par_bridge().for_each(|t| {
            if self.fechado.load(Relaxed) {
                return;
            }
            match t {
                Tarefa::Efeito(e, v) => self.fazer_efeito(e, v),
                Tarefa::Camada(k) => drop(self.camadas[k].set((Ambiente::CAMADAS[k].1)())),
                Tarefa::Musica(m) => self.fazer_musica(m),
            }
            if let Some(&m) = Musica::TODOS.get(painel.quer()) {
                self.fazer_musica(m);
            }
        });
    }

    pub fn carregar(self: &Arc<Self>, painel: &Arc<Painel>) {
        let (b, p) = (self.clone(), painel.clone());
        // Sem fios novos, ou se a síntese tropeçar, o jogo só fica mudo (sem o panic_handler o rayon derruba o
        // processo). Os fios acabam junto com o trabalho.
        let fios = rayon::ThreadPoolBuilder::new().num_threads(FIOS).start_handler(|_| prioridade(-1)).panic_handler(|_| {}).build();
        if let Ok(fios) = fios {
            fios.spawn(move || b.trabalhar(&p));
        }
    }
}

/// Vez deste fio no processador: -1 trabalha nas sobras, depois do jogo; 15 passa na frente de tudo.
/// Só no Windows: no Linux, subir a vez pede permissão que jogo não tem.
#[cfg_attr(not(windows), allow(unused_variables))]
pub fn prioridade(p: i32) {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(fio: isize, prioridade: i32) -> i32;
        }
        // SAFETY: mexe só no próprio fio; se falhar, fica como estava.
        unsafe { SetThreadPriority(GetCurrentThread(), p) };
    }
}
