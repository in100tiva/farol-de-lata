//! Som do jogo: tudo sintetizado por código, sem um arquivo sequer.
//!
//! Do pedido à caixa de som: `base` tem as peças da síntese; `instrumentos` e `voz` são a banda e a garganta;
//! `partitura` e `musicas` compõem; `tela` tem os pincéis e `efeitos` as receitas dos sons curtos; `ambiente` faz
//! o que soa sem parar. No fundo, `banco` sintetiza tudo uma vez só, e `mesa` mistura ao vivo o que o jogo pede
//! por `Som`. Como inventar som novo e como conferir sem ouvir: `docs/guia-do-som.md`.

/// Cria a enumeração e a lista `TODOS` juntas, para as duas nunca saírem de sincronia.
macro_rules! lista {
    ($(#[$doc:meta])* $nome:ident: $($(#[$dv:meta])* $v:ident),+ $(,)?) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum $nome { $($(#[$dv])* $v),+ }
        impl $nome {
            pub const TODOS: &'static [$nome] = &[$($nome::$v),+];
        }
    };
}

pub mod ambiente;
pub mod banco;
pub mod base;
pub mod efeitos;
pub mod fila;
pub mod instrumentos;
pub mod mesa;
pub mod musicas;
pub mod partitura;
mod saida;
mod sala;
mod tela;
pub mod voz;

pub use efeitos::sintetizar;

use banco::Banco;
use base::Dado;
use mesa::{Mesa, Painel, Pedido, segura};
use saida::Recado;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

lista! {
    /// Sons curtos do jogo. A receita de cada um está em `efeitos`.
    Efeito:
    // O farol e o mar dele.
    Corda, Apito, Chamado, Sino, Batida, Bote, Raspa, Revela, Asas, Farfalho, Po, Manivela, Acende, OndaPuxa, OndaBate, Raio, Gira,
    // Botões e avisos.
    Passar, Clicar, AbrirPainel, FecharPainel, VirarPagina, Erro, Aviso, Cumprido, Conquista, Alarme, Achou,
    // Prêmios e grandes momentos.
    Moeda, GanhaMadeira, GanhaComida, GanhaSucata, GanhaLuz, Pronto, Chegada, Despedida, Festa, Vitoria, Derrota,
    Amanhece, Anoitece,
    // Mão e corpo.
    Toque, Pegar, Soltar, Passo, PassoPedra, PassoNeve, PassoAgua, Pulo, Pouso,
    // Gente.
    Ronco, Bocejo, Susto, Resmungo, Risada, RisadaMa, Assobio, Espirro,
    // Trabalho e coisas.
    Machado, Serra, Cavar, Colher, Martelo, Largar, Tilintar, Fogueira, Moinho, Motor, PortaAbre, PortaFecha, Barril, Moita,
    // Luta.
    Golpe, Bloqueio, Flecha, Estilingue, Tiro, Explosao, Feitico, Acerto, Dano, Morte, Fuga, Roubo,
    // Bichos, tempo e mar.
    Coruja, Sapo, Relincho, Rugido, Trovao, Onda,
}

lista! {
    /// As músicas do jogo. As da noite e o perigo são andares de uma peça só: têm o mesmo tamanho e tocam na mesma agulha,
    /// então trocar um pelo outro é só gente entrando ou saindo.
    Musica: Titulo, Noite, Noite2, Noite3, Noite4, Perigo, Manha,
}

impl Musica {
    /// A noite com `camadas` a mais, de 0 a 3: cada grupo de barcos traz uma.
    pub fn noite(camadas: usize) -> Musica {
        [Musica::Noite, Musica::Noite2, Musica::Noite3, Musica::Noite4][camadas.min(3)]
    }
    /// De quem é a agulha em que esta peça toca.
    fn agulha(self) -> Musica {
        if matches!(self, Musica::Titulo | Musica::Manha) { self } else { Musica::Noite }
    }
    /// O título e a manhã tocam sozinhos e vêm para a frente; a noite fica atrás dos avisos.
    fn frente(self) -> f32 {
        if matches!(self, Musica::Titulo | Musica::Manha) { 1.7 } else { 1.0 }
    }
}

lista! {
    /// Humor de quem fala: muda melodia, pressa e força da fala.
    Humor: Feliz, Bravo, Sonolento, Assustado, Neutro, Triste,
}

/// Timbre próprio de cada personagem.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Voz {
    /// 0.6 = velho de voz grossa, 1.0 = adulto, 1.8 = criança.
    pub tom: f32,
    pub aspereza: f32,
    pub velocidade: f32,
    pub nasal: f32,
}

/// Cria `Ambiente` com um campo por camada, ligado à função de mesmo nome em `ambiente`: camada nova é um nome aqui
/// e uma função lá.
macro_rules! camadas {
    ($($(#[$doc:meta])* $nome:ident),+ $(,)?) => {
        /// Camadas contínuas do lugar, cada uma de 0 a 1.
        #[derive(Clone, Copy, PartialEq, Debug, Default)]
        pub struct Ambiente { $($(#[$doc])* pub $nome: f32),+ }
        impl Ambiente {
            /// Nome e receita de cada camada, na ordem dos campos.
            pub const CAMADAS: &'static [(&'static str, fn() -> Vec<i16>)] = &[$((stringify!($nome), ambiente::$nome)),+];
            /// Todas as camadas no mesmo nível.
            pub fn todas(v: f32) -> Self {
                Ambiente { $($nome: v),+ }
            }
            fn niveis(&self) -> [f32; ambiente::CAMADAS] {
                [$(self.$nome),+]
            }
        }
    };
}

camadas! {
    /// Uivando na grade do farol.
    vento, passaros, grilos, riacho, fogo,
    /// Em telhado de lata.
    chuva,
    /// Ondas batendo em rochedo.
    mar,
    /// Goteiras e um fundo grave.
    caverna,
    /// Trânsito longe e burburinho.
    cidade,
    /// Gente falando perto, em língua inventada.
    multidao,
    /// Zumbido e batida de máquina ligada.
    maquina,
    /// Chuva forte, rajadas e trovão longe.
    tempestade,
}

/// Saída de som do jogo. Pode ser chamada de qualquer fio; o que ainda não ficou pronto não toca.
pub struct Som {
    painel: Arc<Painel>,
    banco: Arc<Banco>,
    jogo: Mutex<Jogo>,
    aparelho: Sender<Recado>,
}

/// O lado do jogo da fila, com a memória de qual variante tocou por último.
struct Jogo {
    pedidos: fila::Entrada<Pedido>,
    antes: [usize; Efeito::TODOS.len()],
    dado: Dado,
}

impl Jogo {
    fn novo(pedidos: fila::Entrada<Pedido>, semente: u64) -> Self {
        Jogo { pedidos, antes: [0; _], dado: Dado::novo(semente) }
    }
    /// Sorteia uma variante, nunca a mesma duas vezes seguidas.
    fn variante(&mut self, e: Efeito) -> usize {
        let n = efeitos::variantes(e) as usize;
        let v = (self.antes[e as usize] + 1 + self.dado.indice(n - 1)) % n;
        self.antes[e as usize] = v;
        v
    }
}

impl Som {
    /// Abre a saída padrão e começa a sintetizar no fundo. `None` se o sistema não deu nem um fio: o jogo segue
    /// mudo. Sem aparelho de som, toca quando aparecer um.
    pub fn abrir() -> Option<Som> {
        let (painel, banco) = (Arc::new(Painel::novo()), Arc::new(Banco::novo()));
        let (entrada, saida) = fila::fila(256, Pedido::Nada);
        let aparelho = saida::abrir(Mesa::nova(banco.clone(), painel.clone(), saida))?;
        banco.carregar(&painel);
        let hora = std::time::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_nanos() as u64);
        Some(Som { painel, banco, jogo: Mutex::new(Jogo::novo(entrada, hora)), aparelho })
    }

    /// Para filmar sem aparelho e sem pressa: tudo já vem sintetizado, e quem filma tira o som da mesa no passo dos quadros.
    pub fn para_filme() -> (Som, Mesa) {
        let (painel, banco) = (Arc::new(Painel::novo()), Arc::new(Banco::novo()));
        let (entrada, saida) = fila::fila(256, Pedido::Nada);
        let mut mesa = Mesa::nova(banco.clone(), painel.clone(), saida);
        mesa.recomecar(base::TAXA);
        banco.trabalhar(&painel);
        let aparelho = std::sync::mpsc::channel().0;
        (Som { painel, banco, jogo: Mutex::new(Jogo::novo(entrada, 7)), aparelho }, mesa)
    }

    /// `pan` vai de -1 (esquerda) a 1 (direita); `tom` 1.0 é a velocidade normal. Sorteia uma variante,
    /// nunca a mesma duas vezes seguidas.
    pub fn tocar(&self, e: Efeito, volume: f32, pan: f32, tom: f32) {
        let mut j = self.jogo.lock().unwrap_or_else(|e| e.into_inner());
        let variante = j.variante(e);
        j.pedidos.por(Pedido::Tocar { efeito: e, variante, volume: segura(volume, 0.0, 2.0), pan, passo: segura(tom, 0.25, 4.0) });
    }

    /// Som que não para (motor, broca, esteira): segue soando na `vaga` (0 a 7) até alguém pedir volume 0 nela. Feita
    /// para ser chamada a cada quadro: volume, lado e tom andam sem estalo. Só emenda sem costura o efeito que nasce
    /// laço, como `Efeito::Motor`.
    pub fn manter(&self, vaga: usize, e: Efeito, volume: f32, pan: f32, tom: f32) {
        self.painel.manter(vaga, e, volume, pan, tom);
    }

    /// Fala em língua inventada, com `silabas` sílabas.
    pub fn falar(&self, v: Voz, h: Humor, silabas: u32, volume: f32, pan: f32) {
        let voz = Voz { tom: segura(v.tom, 0.4, 2.2), aspereza: segura(v.aspereza, 0.0, 1.0), velocidade: segura(v.velocidade, 0.3, 3.0), nasal: segura(v.nasal, 0.0, 1.0) };
        let mut j = self.jogo.lock().unwrap_or_else(|e| e.into_inner());
        let semente = j.dado.f().to_bits() as u64;
        j.pedidos.por(Pedido::Falar { voz, humor: h, silabas: silabas.min(60), volume: segura(volume, 0.0, 2.0), pan, semente });
    }

    /// Alvo de cada camada; elas andam até lá em uns segundos.
    pub fn ambiente(&self, a: Ambiente) {
        self.painel.ambiente(a);
    }

    /// Troca a música em uns três segundos; entre os andares da noite, em dois e sem recomeçar. `None` = silêncio. Pode ser
    /// chamada a cada quadro.
    pub fn musica(&self, m: Option<Musica>) {
        self.painel.musica(m);
    }

    /// Tapa o ouvido, de 0 a 1: tudo fica perto e sem agudo, menos o que soa por `manter`. 0.5 é nevoeiro; 1 é um pano na
    /// lâmpada, e até a música perde corda. Pode ser chamada a cada quadro.
    pub fn abafar(&self, quanto: f32) {
        self.painel.abafar(quanto);
    }

    /// Botões de volume, de 0 a 1. O ambiente anda junto com os efeitos.
    pub fn volumes(&self, geral: f32, musica: f32, efeitos: f32, vozes: f32) {
        self.painel.volumes([geral, musica, efeitos, vozes]);
    }
}

impl Drop for Som {
    fn drop(&mut self) {
        self.banco.fechado.store(true, Relaxed);
        let _ = self.aparelho.send(Recado::Fim);
    }
}

/// Uma volta completa da música, em estéreo, na taxa `partitura::TAXA_MUSICA`.
pub fn sintetizar_musica(m: Musica) -> Vec<[f32; 2]> {
    musicas::peca(m).gravar(None).iter().map(|v| v.map(|x| x as f32 / 32768.0)).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn variante_nunca_se_repete_e_todas_aparecem() {
        let mut j = Jogo::novo(fila::fila(1, Pedido::Nada).0, 5);
        for &e in Efeito::TODOS {
            let v: Vec<usize> = (0..300).map(|_| j.variante(e)).collect();
            assert!(v.windows(2).all(|w| w[0] != w[1]), "{e:?} repetiu");
            assert!((0..efeitos::variantes(e) as usize).all(|k| v.contains(&k)), "{e:?} esqueceu uma");
        }
    }

    /// Com ou sem aparelho, abrir, pedir de tudo (até absurdos) e fechar não derruba o jogo. Com os volumes em
    /// zero: ninguém precisa ouvir os testes.
    #[test]
    fn abre_pede_de_tudo_e_fecha() {
        fn de_qualquer_fio(_: &(impl Send + Sync)) {}
        let Some(s) = Som::abrir() else { return };
        de_qualquer_fio(&s);
        s.volumes(0.0, 0.0, 0.0, 0.0);
        for volta in 0..20 {
            s.musica(Musica::TODOS.get(volta % 4).copied());
            s.ambiente(Ambiente { vento: f32::NAN, chuva: 9.0, ..Default::default() });
            for &e in Efeito::TODOS {
                s.tocar(e, 1.0, -7.0, f32::INFINITY);
                s.manter(volta, e, f32::NAN, 3.0, -1.0);
            }
            s.falar(Voz { tom: f32::NAN, aspereza: -1.0, velocidade: 0.0, nasal: 5.0 }, Humor::Bravo, u32::MAX, f32::NAN, f32::NAN);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}
