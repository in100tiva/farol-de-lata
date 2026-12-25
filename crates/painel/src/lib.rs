//! Tudo que o jogador lê e aperta por cima do mundo.
//!
//! O jogo chama uma função por quadro com o que está acontecendo (`Vista`) e recebe de volta o que o jogador
//! pediu (`Pedido`). O painel não muda o mundo: só mostra e pergunta. A aparência toda mora em `estilo.rs`.
use serde::{Deserialize, Serialize};
use simula::{Evento, Mundo, Partida, Peca, Tipo};
use som::Efeito;
use tela::{Ouve, Tela, id, ret, vec2};

pub mod estilo;
mod figura;
mod gravura;
mod hud;
mod manha;
mod pecas;
mod telas;

pub use figura::{Olhar, figura};
pub use gravura::retrato;
pub use pecas::onde;
pub use telas::carregando;

/// Escolhas do jogador, gravadas fora da partida.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Opcoes {
    /// Geral, música e efeitos, de 0 a 1.
    pub volumes: [f32; 3],
    /// 0 = leve, 1 = boa, 2 = linda.
    pub qualidade: u8,
    pub tela_cheia: bool,
    /// Tamanho da interface: 0,85 a 1,4.
    pub tamanho: f32,
    /// O clarão do raio sem piscar forte. Quem obedece é o jogo.
    pub relampago_suave: bool,
}
impl Default for Opcoes {
    fn default() -> Self {
        Opcoes { volumes: [1.0, 0.4, 0.8], qualidade: 1, tela_cheia: false, tamanho: 1.0, relampago_suave: false }
    }
}
impl Opcoes {
    /// Arquivo mexido à mão não pode deixar a tela ilegível.
    pub fn no_limite(self) -> Self {
        Opcoes { volumes: self.volumes.map(|v| v.clamp(0.0, 1.0)), qualidade: self.qualidade.min(2), tamanho: self.tamanho.clamp(0.85, 1.4), ..self }
    }
}

/// O que o painel vê neste quadro.
pub struct Vista<'a> {
    pub m: &'a Mundo,
    /// A partida como ficou na última manhã, já com o que se comprou.
    pub partida: &'a Partida,
    /// Modo foto: a tela fica limpa.
    pub foto: bool,
}

/// O que o jogador pediu.
#[derive(Clone, PartialEq, Debug)]
pub enum Pedido {
    /// Do título: abrir a partida gravada.
    Continuar,
    Novo,
    /// Da manhã: levar uma peça da bancada, e ir para a noite que vem (ou a mesma, se perdeu).
    Comprar(Peca),
    Noite,
    IrAoTitulo,
    /// Fechar o programa.
    Sair,
    Opcoes(Opcoes),
    Som(Efeito),
}

/// Resumo da partida gravada, para o botão de continuar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Resumo {
    /// Noite a jogar, a partir de um.
    pub noite: usize,
    pub lanternas: u32,
}
impl Resumo {
    pub fn de(p: &Partida) -> Resumo {
        Resumo { noite: p.noite + 1, lanternas: p.lanternas }
    }
}

/// Painel grande na frente do mundo, um só por vez.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Aberto {
    #[default]
    Nada,
    Pausa,
    Opcoes {
        da_pausa: bool,
    },
    Manha,
}

/// Segundos de céu clareando, com a noite riscada no mar, antes de o painel da manhã entrar.
const CLAREIA: f32 = 3.6;
/// Segundos em que a tela que acabou de abrir não ouve ninguém: o foco do teclado não passa da anterior para ela. Do clique duplo
/// cuida `Tela::toque`.
const SURDA: f32 = 0.15;

#[derive(Default)]
pub struct Painel {
    /// Barcos salvos na campanha inteira, para a tampa da noite 24. Quem conta é o jogo; zero = não contou, e a tampa
    /// fala só da última noite.
    pub frota: u32,
    aberto: Aberto,
    /// Segundos desde que o painel grande abriu.
    entrou: f32,
    /// Jogo novo pedido no título e ainda não confirmado.
    novo: bool,
    avisos: Vec<hud::Aviso>,
    sons: Vec<Efeito>,
    /// Número de cada barco que já saiu do mar nesta noite, e se chegou.
    barcos: Vec<(u32, bool)>,
    /// O tipo de cada barco que esteve no mar, que diz a figura do quadrinho dele.
    tipos: std::collections::BTreeMap<u32, Tipo>,
    /// As peças que apareceram esta manhã com as lanternas que faltavam para cada uma, a que se levou e há quantos segundos.
    bancada: Vec<(Peca, u32)>,
    comprada: Option<Peca>,
    levou: f32,
    /// Segundos de modo foto e desde o fim da noite.
    foto: f32,
    fim: f32,
}

impl Painel {
    /// Guarda da noite o que a manhã vai mostrar. À noite nada aparece na tela: a parede de lanternas é o placar.
    pub fn evento(&mut self, e: &Evento) {
        match *e {
            Evento::Mostrou { id, tipo } => _ = self.tipos.insert(id, tipo),
            Evento::Salvou { id, .. } => self.barcos.push((id, true)),
            Evento::Bateu { id, bote, .. } => self.barcos.push((id, bote)),
            Evento::Sumiu(id) => self.barcos.push((id, false)),
            _ => {}
        }
    }

    /// Interface durante a partida, com pausa, opções e manhã quando estão abertas.
    pub fn jogo(&mut self, t: &mut Tela, v: &Vista, o: &Opcoes) -> Vec<Pedido> {
        let mut ped = vec![];
        // Quem a luz nunca tocou também sai na foto da manhã.
        self.tipos.extend(v.m.barcos.iter().map(|b| (b.id, b.tipo)));
        self.foto = if v.foto { self.foto + t.dt } else { 0.0 };
        if v.foto {
            pecas::recado(t, "Clique tira a foto. F volta.", ((3.0 - self.foto) / 0.3).clamp(0.0, 1.0));
            return ped;
        }
        self.fim = if v.m.fim.is_some() { self.fim + t.dt } else { 0.0 };
        match self.aberto {
            // Aviso, aqui, é sempre do que não gravou, e atrás da manhã ninguém leria: ela espera a fila acabar, e volta depois.
            Aberto::Nada if self.fim > CLAREIA && self.avisos.is_empty() => self.abrir(Aberto::Manha),
            Aberto::Manha if v.m.fim.is_none() || !self.avisos.is_empty() => self.abrir(Aberto::Nada),
            _ => {}
        }
        // Atrás de um painel aberto nada reage.
        t.ouve = if self.aberto == Aberto::Nada { Ouve::Mouse } else { Ouve::Nada };
        let fora = pecas::abre(t, id("fora"), self.aberto != Aberto::Nada);
        self.hud(t, v, fora);
        self.grande(t, Some(v), o, &mut ped);
        self.tocar(t, ped)
    }

    /// Botões da tela de título. O letreiro é um modelo 3D da cena: não desenhe o nome do jogo aqui.
    pub fn titulo(&mut self, t: &mut Tela, gravado: Option<Resumo>, o: &Opcoes) -> Vec<Pedido> {
        let mut ped = vec![];
        if self.aberto == Aberto::Nada {
            self.pintar_titulo(t, gravado, &mut ped);
        }
        self.grande(t, None, o, &mut ped);
        self.tocar(t, ped)
    }

    /// Tecla de pausa. As opções e a manhã esperam uma escolha: a tecla não tira eles da tela.
    pub fn pausa(&mut self) {
        match self.aberto {
            Aberto::Nada => self.abrir(Aberto::Pausa),
            Aberto::Pausa => self.abrir(Aberto::Nada),
            Aberto::Manha | Aberto::Opcoes { .. } => {}
        }
    }
    /// Esc: fecha o que estiver por cima. `false` = não havia nada aberto.
    pub fn voltar(&mut self) -> bool {
        match self.aberto {
            Aberto::Opcoes { da_pausa: true } => self.abrir(Aberto::Pausa),
            Aberto::Nada | Aberto::Manha => return std::mem::take(&mut self.novo),
            _ => self.abrir(Aberto::Nada),
        }
        true
    }
    /// Com pausa ou opções na tela o tempo do mundo para.
    pub fn parado(&self) -> bool {
        matches!(self.aberto, Aberto::Pausa | Aberto::Opcoes { .. })
    }
    /// Noite nova ou partida carregada: esquece avisos e painéis abertos.
    pub fn limpar(&mut self) {
        *self = Painel { frota: self.frota, ..Painel::default() };
    }
    /// Tira tudo da frente dos avisos, para o jogador ler. A manhã volta sozinha depois.
    pub fn recolher(&mut self) {
        self.novo = false;
        self.abrir(Aberto::Nada);
    }

    /// Troca o painel grande, com o som certo.
    fn abrir(&mut self, a: Aberto) {
        if a != self.aberto {
            self.sons.push(if a == Aberto::Nada { Efeito::FecharPainel } else { Efeito::AbrirPainel });
            (self.aberto, self.entrou) = (a, 0.0);
        }
    }
    fn grande(&mut self, t: &mut Tela, v: Option<&Vista>, o: &Opcoes, ped: &mut Vec<Pedido>) {
        let (aberto, tudo) = (self.aberto != Aberto::Nada, ret(0.0, 0.0, t.w, t.h));
        let f = pecas::abre(t, id("veu"), aberto);
        t.liso(tudo, 0.0, tela::alfa(estilo::VEU, f));
        if aberto {
            t.tapar(tudo);
        }
        self.entrou += t.dt;
        t.ouve = if self.entrou < SURDA { Ouve::Nada } else { Ouve::Tudo };
        let e = 1.0 - (1.0 - (self.entrou / 0.18).min(1.0)).powi(3);
        t.grupo(e, vec2(0.0, 24.0 * (1.0 - e)), |t| match (self.aberto, v) {
            (Aberto::Pausa, Some(v)) => self.pintar_pausa(t, v.m, ped),
            (Aberto::Opcoes { da_pausa }, _) => self.pintar_opcoes(t, o, da_pausa, ped),
            (Aberto::Manha, Some(v)) => self.pintar_manha(t, v, ped),
            _ => {}
        });
    }
    /// Sons do quadro. O clique que já abriu um painel não faz dois barulhos.
    fn tocar(&mut self, t: &Tela, mut ped: Vec<Pedido>) -> Vec<Pedido> {
        if self.sons.is_empty() && (t.clicou || t.passou) {
            self.sons.push(if t.clicou { Efeito::Clicar } else { Efeito::Passar });
        }
        ped.extend(self.sons.drain(..).map(Pedido::Som));
        ped
    }
}

#[cfg(test)]
mod mao;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn um_painel_por_vez_e_esc_volta_um_passo() {
        let mut p = Painel::default();
        assert!(!p.voltar() && !p.parado());
        p.pausa();
        p.abrir(Aberto::Opcoes { da_pausa: true });
        assert!(p.voltar() && p.aberto == Aberto::Pausa && p.parado());
        assert!(p.voltar() && !p.parado());
        // A manhã não some com Esc: ela espera uma escolha.
        p.abrir(Aberto::Manha);
        assert!(!p.voltar() && p.aberto == Aberto::Manha && !p.parado());
        p.pausa();
        assert_eq!(p.aberto, Aberto::Manha);
    }

    #[test]
    fn opcoes_mexidas_a_mao_voltam_para_o_limite() {
        let o = Opcoes { volumes: [9.0, -1.0, 0.5], qualidade: 77, tamanho: 0.0, ..Default::default() }.no_limite();
        assert_eq!((o.volumes, o.qualidade, o.tamanho), ([1.0, 0.0, 0.5], 2, 0.85));
    }
}
