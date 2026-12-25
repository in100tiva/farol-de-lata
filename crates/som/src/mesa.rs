//! A mesa de som ao vivo: junta efeitos, falas, ambiente e música em blocos curtos de 48 kHz e entrega na
//! taxa do aparelho. Roda dentro do fio de áudio: nada aqui aloca, trava ou espera (ver `fila`).
use crate::ambiente::{CAMADAS, TAXA_AMBIENTE};
use crate::banco::{Banco, MUSICAS};
use crate::base::*;
use crate::efeitos::variantes;
use crate::fila::Saida;
use crate::partitura::TAXA_MUSICA;
use crate::sala::Sala;
use crate::voz::{Fala, GOLE};
use crate::{Ambiente, Efeito, Humor, Musica, Voz};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

const BLOCO: usize = 192;
/// O mesmo bloco na taxa em que música e ambiente estão gravados: eles são somados lá, e só a soma muda de
/// taxa.
const FITA: usize = 128;
const _: () = assert!(TAXA_MUSICA * 3.0 == TAXA * 2.0 && TAXA_AMBIENTE == TAXA_MUSICA && BLOCO * 2 == FITA * 3 && BLOCO.is_multiple_of(GOLE));
const SONS: usize = 42;
const FALAS: usize = 6;
/// Sons que o jogo segura soando (`Som::manter`).
pub const VAGAS: usize = 8;
/// Teto do limitador: a folga até -1 dB é do pico que nasce entre duas amostras.
const TETO: f32 = 0.78;
/// Segundos que cada música leva para sair ou entrar na troca.
const TROCA: f32 = 1.8;
/// Quanto de efeitos e de falas vai para a sala.
const ECO: [f32; 2] = [0.16, 0.20];
/// Acerto da fala com o resto da mesa.
const VOLUME_FALA: f32 = 0.7;
/// O que sobe o jogo inteiro até perto de -23 LUFS, a força comum de jogo de computador. O limitador vem depois.
const GANHO: f32 = 2.0;
/// Um passo de uma amostra, nas posições com 32 bits de fração.
const UM: f64 = 4_294_967_296.0;

/// O que o jogo quer que esteja soando agora. São alvos, não pedidos: nada se perde se o aparelho sumir.
pub struct Painel {
    /// Geral, música, efeitos, vozes.
    volumes: [AtomicU32; 4],
    ambiente: [AtomicU32; CAMADAS],
    musica: AtomicUsize,
    abafa: AtomicU32,
    /// Efeito, volume, lado e passo de cada som contínuo.
    seguros: [[AtomicU32; 4]; VAGAS],
}

impl Painel {
    pub fn novo() -> Self {
        let p = Painel { volumes: Default::default(), ambiente: Default::default(), musica: AtomicUsize::new(MUSICAS), abafa: Default::default(), seguros: Default::default() };
        p.volumes([1.0; 4]);
        p
    }
    /// Cada volume vai de 0 a 1 em escala de ouvido (metade do botão = metade da força ouvida).
    pub fn volumes(&self, v: [f32; 4]) {
        self.volumes.iter().zip(v).for_each(|(a, v)| a.store(segura(v, 0.0, 1.0).powi(2).to_bits(), Relaxed));
    }
    pub fn ambiente(&self, a: Ambiente) {
        self.ambiente.iter().zip(a.niveis()).for_each(|(a, v)| a.store(segura(v, 0.0, 1.0).to_bits(), Relaxed));
    }
    pub fn manter(&self, vaga: usize, e: Efeito, volume: f32, pan: f32, passo: f32) {
        let pede = [e as u32, segura(volume, 0.0, 2.0).to_bits(), pan.to_bits(), segura(passo, 0.25, 4.0).to_bits()];
        self.seguros.get(vaga).into_iter().flatten().zip(pede).for_each(|(a, v)| a.store(v, Relaxed));
    }
    pub fn musica(&self, m: Option<Musica>) {
        self.musica.store(m.map_or(MUSICAS, |m| m as usize), Relaxed);
    }
    pub fn abafar(&self, quanto: f32) {
        self.abafa.store(segura(quanto, 0.0, 1.0).to_bits(), Relaxed);
    }
    /// Índice da música desejada; fora da lista = nenhuma.
    pub fn quer(&self) -> usize {
        self.musica.load(Relaxed)
    }
}

/// Entre `a` e `b`, e `a` se vier um número inválido: um NaN na sala nunca mais sairia dela.
#[allow(clippy::manual_clamp)]
pub fn segura(x: f32, a: f32, b: f32) -> f32 {
    x.max(a).min(b)
}

/// Força em cada lado para um lugar entre -1 e 1: a soma das potências é sempre 1.
pub fn lados(pan: f32) -> [f32; 2] {
    let (s, c) = ((segura(pan, -1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
    [c, s]
}

#[derive(Clone, Copy)]
pub enum Pedido {
    Nada,
    Tocar { efeito: Efeito, variante: usize, volume: f32, pan: f32, passo: f32 },
    Falar { voz: Voz, humor: Humor, silabas: u32, volume: f32, pan: f32, semente: u64 },
}

struct Tocando {
    efeito: Efeito,
    variante: usize,
    /// Posição e passo em amostras, com 32 bits de fração.
    pos: u64,
    passo: u64,
    ganho: [f32; 2],
}

/// Som contínuo: anda aos poucos até o que o painel pede.
#[derive(Clone, Copy)]
struct Seguro {
    efeito: Efeito,
    pos: u64,
    passo: f32,
    ganho: [f32; 2],
}

struct Falando {
    fala: Fala,
    ganho: [f32; 2],
    ultimo: f32,
}

pub struct Mesa {
    banco: Arc<Banco>,
    painel: Arc<Painel>,
    pedidos: Saida<Pedido>,
    sons: [Option<Tocando>; SONS],
    falas: [Option<Falando>; FALAS],
    seguros: [Seguro; VAGAS],
    /// Próxima fala a ser cortada quando todas as vagas estão cheias.
    vez: usize,
    /// O valor em que parou quem foi cortado: some em milésimos, e o corte não estala.
    sobra: [f32; 2],
    volumes: [f32; 4],
    /// (posição, nível)
    camadas: [(usize, f32); CAMADAS],
    /// A posição tem 32 bits de fração: a música pode andar mais devagar.
    musicas: [(u64, f32); MUSICAS],
    /// Música e ambiente somados. Na frente ficam os três últimos quadros do bloco passado, de que a curva
    /// precisa como vizinhos.
    fita: [[f32; 2]; FITA + 3],
    /// Quanto o ouvido está tapado agora, e o ar grosso de cada lado.
    abafa: f32,
    ar: [Filtro; 2],
    sala: Sala,
    /// Limitador: o bloco que espera a vez, o ganho que ele aguenta, e o ganho na borda em que estamos.
    espera: [[f32; 2]; BLOCO],
    aguenta: f32,
    borda: f32,
    pronto: [[f32; 2]; BLOCO],
    lido: usize,
    /// Conversão para a taxa do aparelho: quatro quadros vizinhos e onde estamos entre eles.
    perto: [[f32; 2]; 4],
    fracao: f32,
    passo: f32,
}

/// Curva suave por quatro amostras vizinhas (Catmull-Rom), entre a segunda e a terceira.
#[inline]
fn entre([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
}

/// Amostra de um som de 16 bits numa posição quebrada. Além das pontas é silêncio, ou a outra ponta se for laço.
#[inline]
fn ler(s: &[i16], pos: u64, laco: bool) -> f32 {
    let i = (pos >> 32) as usize;
    let q = match s.get(i.wrapping_sub(1)..i + 3) {
        Some(w) => [w[0], w[1], w[2], w[3]],
        None if laco => std::array::from_fn(|k| s[(i + s.len() - 1 + k) % s.len()]),
        None => std::array::from_fn(|k| (i + k).checked_sub(1).and_then(|k| s.get(k)).copied().unwrap_or(0)),
    };
    entre(q.map(f32::from), pos as u32 as f32 / 4_294_967_296.0)
}

impl Mesa {
    pub fn nova(banco: Arc<Banco>, painel: Arc<Painel>, pedidos: Saida<Pedido>) -> Self {
        Mesa {
            banco,
            painel,
            pedidos,
            sons: [const { None }; SONS],
            falas: [const { None }; FALAS],
            seguros: [Seguro { efeito: Efeito::TODOS[0], pos: 0, passo: 1.0, ganho: [0.0; 2] }; VAGAS],
            vez: 0,
            sobra: [0.0; 2],
            volumes: [0.0; 4],
            camadas: [(0, 0.0); CAMADAS],
            musicas: [(0, 0.0); MUSICAS],
            fita: [[0.0; 2]; FITA + 3],
            abafa: 0.0,
            ar: [Filtro::novo(20_000.0, 0.7, TAXA); 2],
            sala: Sala::nova(0.7, 4200.0, TAXA),
            espera: [[0.0; 2]; BLOCO],
            aguenta: 1.0,
            borda: 1.0,
            pronto: [[0.0; 2]; BLOCO],
            lido: BLOCO,
            perto: [[0.0; 2]; 4],
            fracao: 0.0,
            passo: 1.0,
        }
    }
    /// Aparelho novo, nesta taxa. O que ficou na fila enquanto não havia som já passou da hora.
    pub fn recomecar(&mut self, taxa: f32) {
        self.passo = TAXA / taxa;
        while self.pedidos.tirar().is_some() {}
    }

    /// Enche o pedaço que o aparelho pediu: um canal recebe a mistura, o resto usa os dois primeiros.
    pub fn encher<T: cpal::SizedSample + cpal::FromSample<f32>>(&mut self, saida: &mut [T], canais: usize) {
        for quadro in saida.chunks_mut(canais) {
            let [e, d] = self.proximo();
            for (c, o) in quadro.iter_mut().enumerate() {
                *o = T::from_sample(match (canais, c) {
                    (1, _) => (e + d) * 0.5,
                    (_, 0) => e,
                    (_, 1) => d,
                    _ => 0.0,
                });
            }
        }
    }

    pub fn proximo(&mut self) -> [f32; 2] {
        while self.fracao >= 1.0 {
            self.fracao -= 1.0;
            if self.lido == BLOCO {
                self.bloco();
                self.lido = 0;
            }
            self.perto = [self.perto[1], self.perto[2], self.perto[3], self.pronto[self.lido]];
            self.lido += 1;
        }
        let v = std::array::from_fn(|c| entre(self.perto.map(|q| q[c]), self.fracao));
        self.fracao += self.passo;
        v
    }

    fn atender(&mut self, p: Pedido) {
        match p {
            Pedido::Nada => {}
            Pedido::Tocar { efeito, variante, volume, pan, passo } => {
                // Vaga livre pesa menos que tudo; com a mesa cheia sai quem está mais baixo ou mais no fim.
                let peso = |i: usize| {
                    self.sons[i].as_ref().map_or(-1.0, |t| {
                        let falta = self.banco.efeito(t.efeito, t.variante).map_or(0, |s| s.len() as u64 - (t.pos >> 32));
                        (t.ganho[0] + t.ganho[1]) * falta as f32
                    })
                };
                let i = (0..SONS).min_by(|&a, &b| peso(a).total_cmp(&peso(b))).unwrap();
                if let Some(t) = &self.sons[i] {
                    let v = self.banco.efeito(t.efeito, t.variante).map_or(0.0, |s| ler(s, t.pos, false));
                    self.sobra = std::array::from_fn(|c| self.sobra[c] + v * t.ganho[c] * self.volumes[2]);
                }
                self.sons[i] = Some(Tocando { efeito, variante, pos: 0, passo: (passo as f64 * UM) as u64, ganho: lados(pan).map(|g| g * volume / 32768.0) });
            }
            Pedido::Falar { voz, humor, silabas, volume, pan, semente } => {
                let i = self.falas.iter().position(Option::is_none).unwrap_or_else(|| {
                    self.vez = (self.vez + 1) % FALAS;
                    self.vez
                });
                if let Some(f) = &self.falas[i] {
                    self.sobra = std::array::from_fn(|c| self.sobra[c] + f.ultimo * f.ganho[c] * self.volumes[3]);
                }
                self.falas[i] = Some(Falando { fala: Fala::nova(voz, humor, silabas, semente, TAXA), ganho: lados(pan).map(|g| g * volume * VOLUME_FALA), ultimo: 0.0 });
            }
        }
    }

    /// Mistura mais um bloco e solta o anterior, já limitado.
    fn bloco(&mut self) {
        while let Some(p) = self.pedidos.tirar() {
            self.atender(p);
        }
        let antes = self.volumes;
        for (v, alvo) in self.volumes.iter_mut().zip(&self.painel.volumes) {
            *v += 0.12 * (f32::from_bits(alvo.load(Relaxed)) - *v);
        }
        let agora = self.volumes;
        self.abafa += 0.03 * (f32::from_bits(self.painel.abafa.load(Relaxed)) - self.abafa);
        let corte = 20_000.0 * 0.03f32.powf(self.abafa);
        self.ar.iter_mut().for_each(|f| f.afinar(corte, 0.7, TAXA));

        let (mut fx, mut boca, mut preso) = ([[0.0f32; 2]; BLOCO], [[0.0f32; 2]; BLOCO], [[0.0f32; 2]; BLOCO]);
        for vaga in &mut self.sons {
            let Some(t) = vaga else { continue };
            let s = self.banco.efeito(t.efeito, t.variante).unwrap_or(&[]);
            let fim = (s.len() as u64) << 32;
            for o in &mut fx {
                if t.pos >= fim {
                    break;
                }
                let x = ler(s, t.pos, false);
                *o = [o[0] + x * t.ganho[0], o[1] + x * t.ganho[1]];
                t.pos += t.passo;
            }
            if t.pos >= fim {
                *vaga = None;
            }
        }
        self.segurar(&mut preso);
        for vaga in &mut self.falas {
            let Some(f) = vaga else { continue };
            let mut acabou = false;
            for gole in boca.chunks_mut(GOLE) {
                let Some(s) = f.fala.mais() else {
                    acabou = true;
                    break;
                };
                for (o, x) in gole.iter_mut().zip(s) {
                    *o = [o[0] + x * f.ganho[0], o[1] + x * f.ganho[1]];
                }
                f.ultimo = s[GOLE - 1];
            }
            if acabou {
                *vaga = None;
            }
        }
        self.fita.copy_within(FITA.., 0);
        self.fita[3..].fill([0.0; 2]);
        self.soprar_ambiente([antes[2], agora[2]]);
        self.tocar_musica([antes[1], agora[1]]);

        let mut pico = 0.0f32;
        let novo: [[f32; 2]; BLOCO] = std::array::from_fn(|k| {
            let volume = |qual: usize| mistura(antes[qual], agora[qual], k as f32 / BLOCO as f32);
            let (geral, ve, vf) = (volume(0), volume(2), volume(3));
            // Só o que é seco vai para a sala: música e ambiente já trazem o eco deles. De ouvido tapado a sala some, e tudo
            // parece perto.
            let seco = fx[k][0] + fx[k][1] + preso[k][0] + preso[k][1];
            let eco = self.sala.passo((seco * ve * ECO[0] + (boca[k][0] + boca[k][1]) * vf * ECO[1]) * (1.0 - 0.7 * self.abafa));
            self.sobra = self.sobra.map(|s| if s.abs() > 1e-5 { s * 0.992 } else { 0.0 });
            let (i, t) = (2 * k / 3, (2 * k % 3) as f32 / 3.0);
            let o = std::array::from_fn(|c| {
                let fundo = entre(std::array::from_fn(|j| self.fita[i + j][c]), t);
                let longe = self.ar[c].baixa(fx[k][c] * ve + boca[k][c] * vf + eco[c] + self.sobra[c] + fundo);
                (longe + preso[k][c] * ve) * geral * GANHO
            });
            pico = pico.max(o[0].abs()).max(o[1].abs());
            o
        });

        // O ganho de cada borda serve aos dois blocos que ela separa; no meio ele anda em linha reta, então
        // nenhuma amostra passa do teto. A volta é devagar.
        let cabe = (TETO / pico.max(1e-9)).min(1.0);
        let borda = self.aguenta.min(cabe).min(self.borda + (1.0 - self.borda) * 0.075 + 1e-4);
        self.pronto = std::array::from_fn(|k| {
            let g = mistura(self.borda, borda, (k + 1) as f32 / BLOCO as f32);
            self.espera[k].map(|x| x * g)
        });
        (self.espera, self.aguenta, self.borda) = (novo, cabe, borda);
    }

    fn segurar(&mut self, fx: &mut [[f32; 2]; BLOCO]) {
        for (v, (t, painel)) in self.seguros.iter_mut().zip(&self.painel.seguros).enumerate() {
            let [e, volume, pan, passo] = std::array::from_fn(|k| painel[k].load(Relaxed));
            let (e, volume, passo) = (Efeito::TODOS[e as usize], f32::from_bits(volume), f32::from_bits(passo));
            let antes = t.ganho;
            // Outro som na mesma vaga só entra depois que o de antes sumiu.
            if antes[0] + antes[1] < 1e-3 {
                if t.efeito != e || volume == 0.0 {
                    t.pos = 0;
                }
                (t.efeito, t.passo) = (e, passo);
                if volume == 0.0 {
                    continue;
                }
            }
            // Cada vaga toca a sua variante: dois motores lado a lado não são o mesmo.
            let Some(s) = self.banco.efeito(t.efeito, v % variantes(t.efeito) as usize) else { continue };
            let alvo = if t.efeito == e { lados(f32::from_bits(pan)).map(|g| g * volume) } else { [0.0; 2] };
            t.ganho = std::array::from_fn(|c| antes[c] + 0.06 * (alvo[c] - antes[c]));
            t.passo += 0.06 * (passo - t.passo);
            let (anda, fim) = ((t.passo as f64 * UM) as u64, (s.len() as u64) << 32);
            for (k, o) in fx.iter_mut().enumerate() {
                let x = ler(s, t.pos, true) / 32768.0;
                *o = std::array::from_fn(|c| o[c] + x * mistura(antes[c], t.ganho[c], k as f32 / BLOCO as f32));
                t.pos = (t.pos + anda) % fim;
            }
        }
    }

    fn soprar_ambiente(&mut self, volume: [f32; 2]) {
        for (c, (pos, nivel)) in self.camadas.iter_mut().enumerate() {
            let antes = *nivel;
            *nivel += 0.006 * (f32::from_bits(self.painel.ambiente[c].load(Relaxed)) - antes);
            let Some(s) = self.banco.camada(c).filter(|_| nivel.max(antes) > 1e-4) else { continue };
            // O mesmo laço em dois pontos distantes: cada ouvido escuta uma hora diferente do lugar.
            let meia = (*pos + s.len() / 2) % s.len();
            let pares = s[*pos..].iter().chain(s).zip(s[meia..].iter().chain(s));
            for ((k, o), (&a, &b)) in self.fita[3..].iter_mut().enumerate().zip(pares) {
                let g = mistura(antes * volume[0], *nivel * volume[1], k as f32 / FITA as f32) / 32768.0;
                let (a, b) = (a as f32 * g, b as f32 * g);
                *o = [o[0] + 0.8 * a + 0.35 * b, o[1] + 0.35 * a + 0.8 * b];
            }
            *pos = (*pos + FITA) % s.len();
        }
    }

    /// Cada peça tem a sua agulha, e os andares da noite dividem uma. A peça pedida sobe quando as outras já baixaram; as
    /// outras descem.
    fn tocar_musica(&mut self, volume: [f32; 2]) {
        let (quer, antes) = (self.painel.quer(), self.musicas);
        let irmas = |a: usize, b: usize| Musica::TODOS[a].agulha() == Musica::TODOS[b].agulha();
        let casa = |quem: &[(u64, f32); MUSICAS], m: usize| (0..MUSICAS).filter(|&i| irmas(i, m)).map(|i| quem[i].1).sum::<f32>();
        for (m, (pos, ganho)) in self.musicas.iter_mut().enumerate().filter(|(m, _)| self.banco.musica(*m).is_some()) {
            let dela = casa(&antes, m);
            let outras = antes.iter().map(|a| a.1).sum::<f32>() - dela;
            let sobe = m == quer && (dela > 0.0 || outras < 0.45);
            if *ganho <= 0.0 && sobe {
                // Quem chega num andar entra no ponto em que a noite está.
                *pos = (0..MUSICAS).find(|&i| irmas(i, m) && antes[i].1 > 0.0).map_or(0, |i| antes[i].0);
            }
            // Saindo do silêncio não há troca a fazer: entra inteira, para não comer as primeiras notas.
            let passo = if dela <= 0.0 && outras <= 0.0 { 1.0 } else { BLOCO as f32 / TAXA / TROCA };
            *ganho = (*ganho + if sobe { passo } else { -passo }).clamp(0.0, 1.0);
        }
        // Com o ouvido tapado de vez, a corda da caixinha também cansa.
        let anda = ((1.0 - 0.1 * degrau(0.5, 1.0, self.abafa)) as f64 * UM) as u64;
        let agora = self.musicas;
        for (m, (pos, _)) in self.musicas.iter_mut().enumerate().filter(|(m, _)| antes[*m].1.max(agora[*m].1) > 0.0) {
            let Some(s) = self.banco.musica(m) else { continue };
            // Um quarto de seno: no meio da troca, duas peças juntas soam tão alto quanto uma. Entre andares é uma reta,
            // porque o que eles têm em comum é a mesma nota.
            let nivel = |quem: &[(u64, f32); MUSICAS]| {
                let toda = casa(quem, m).max(1e-6);
                (toda.min(1.0) * std::f32::consts::FRAC_PI_2).sin() * quem[m].1 / toda * Musica::TODOS[m].frente()
            };
            let (de, ate, n) = (nivel(&antes) * volume[0], nivel(&agora) * volume[1], s.len());
            for (k, o) in self.fita[3..].iter_mut().enumerate() {
                let g = mistura(de, ate, k as f32 / FITA as f32) / 32768.0;
                let (i, t) = ((*pos >> 32) as usize, (*pos as u32 as f64 / UM) as f32);
                let perto: [[i16; 2]; 4] = std::array::from_fn(|j| s[(i + n - 1 + j) % n]);
                *o = std::array::from_fn(|c| o[c] + entre(perto.map(|q| q[c] as f32), t) * g);
                *pos = (*pos + anda) % ((n as u64) << 32);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::fila::{Entrada, fila};
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    /// Alocador que conta, por fio, para provar que a mesa não aloca.
    struct Conta;
    thread_local!(static PEDIDOS: Cell<usize> = const { Cell::new(0) });
    // SAFETY: repassa tudo ao alocador do sistema.
    unsafe impl GlobalAlloc for Conta {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let _ = PEDIDOS.try_with(|p| p.set(p.get() + 1));
            unsafe { System.alloc(l) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            let _ = PEDIDOS.try_with(|p| p.set(p.get() + 1));
            unsafe { System.dealloc(p, l) }
        }
    }
    #[global_allocator]
    static CONTA: Conta = Conta;

    const VOZ: Voz = Voz { tom: 1.0, aspereza: 0.2, velocidade: 1.0, nasal: 0.1 };

    fn mesa(sons: &[Efeito]) -> (Mesa, Entrada<Pedido>, Arc<Painel>) {
        let (b, p) = (Arc::new(Banco::novo()), Arc::new(Painel::novo()));
        sons.iter().for_each(|&e| b.fazer_efeito(e, 0));
        let (e, s) = fila(256, Pedido::Nada);
        let mut m = Mesa::nova(b, p.clone(), s);
        // Os volumes sobem do zero ao abrir.
        anda(&mut m, 48_000);
        (m, e, p)
    }

    /// Deixa a mesa tocar uns quadros e diz o maior pico deles.
    fn anda(m: &mut Mesa, quadros: usize) -> f32 {
        (0..quadros).map(|_| m.proximo()).fold(0.0, |p, [e, d]| p.max(e.abs()).max(d.abs()))
    }

    fn toca(e: Efeito, volume: f32, pan: f32) -> Pedido {
        Pedido::Tocar { efeito: e, variante: 0, volume, pan, passo: 1.0 }
    }

    #[test]
    fn lados_tem_sempre_a_mesma_forca() {
        for k in 0..=20 {
            let [e, d] = lados(k as f32 / 10.0 - 1.0);
            assert!((e * e + d * d - 1.0).abs() < 1e-5 && e >= -1e-6 && d >= -1e-6);
        }
        assert!(lados(-1.0)[1].abs() < 1e-6 && lados(1.0)[0].abs() < 1e-6);
        assert!((lados(0.0)[0] - lados(0.0)[1]).abs() < 1e-6);
        assert_eq!(lados(f32::NAN), lados(-1.0));
    }

    #[test]
    fn nao_aloca_nao_estoura_e_volta_ao_silencio() {
        let (mut m, mut e, p) = mesa(&[Efeito::Machado, Efeito::Pronto, Efeito::Motor]);
        let antes = PEDIDOS.get();
        let mut pico = 0.0f32;
        for k in 0..96_000 {
            p.manter(0, Efeito::Motor, if k < 60_000 { 1.0 } else { 0.0 }, 0.0, 1.0 + k as f32 / 96_000.0);
            if k % 400 == 0 && k < 48_000 {
                e.por(toca(if k % 800 == 0 { Efeito::Machado } else { Efeito::Pronto }, 1.0, 0.0));
                e.por(Pedido::Falar { voz: VOZ, humor: Humor::Bravo, silabas: 3, volume: 1.0, pan: 0.2, semente: k });
            }
            let v = m.proximo();
            pico = pico.max(v[0].abs()).max(v[1].abs());
        }
        assert_eq!(PEDIDOS.get(), antes, "a mesa mexeu na memória");
        assert!(pico > 0.5 && pico <= TETO + 0.02, "pico {pico}");
        anda(&mut m, 96_000);
        let resto = anda(&mut m, 4800);
        assert!(resto < 1e-3, "sobrou {resto}");
    }

    /// Mesa lotada de som contínuo: cortar alguém não pode dar salto maior que os do próprio som.
    #[test]
    fn corte_nao_estala() {
        let (mut m, mut e, _) = mesa(&[Efeito::Bocejo]);
        for _ in 0..SONS {
            e.por(toca(Efeito::Bocejo, 0.05, 0.0));
        }
        let mut s: Vec<f32> = (0..40_000).map(|_| m.proximo()[0]).collect();
        let normal = s[30_000..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        for _ in 0..8 {
            e.por(toca(Efeito::Bocejo, 0.05, 0.0));
            s.extend((0..700).map(|_| m.proximo()[0]));
        }
        let corte = s[40_000..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        assert!(corte < normal * 1.6, "salto de {corte}, o normal é {normal}");
    }

    /// Todo efeito, toda fala, toda vaga e toda camada no volume máximo, com a música trocando sem parar: nem assim o
    /// pico passa de -1 dB, em nenhuma taxa de aparelho.
    #[test]
    fn com_tudo_ao_mesmo_tempo_nao_passa_de_menos_um_db() {
        let (b, p) = (Arc::new(Banco::novo()), Arc::new(Painel::novo()));
        b.trabalhar(&p);
        p.ambiente(Ambiente::todas(1.0));
        (0..VAGAS).for_each(|v| p.manter(v, Efeito::Motor, 2.0, 0.0, 1.0));
        for taxa in [44_100.0, 48_000.0, 96_000.0] {
            let (mut e, s) = fila(256, Pedido::Nada);
            let mut m = Mesa::nova(b.clone(), p.clone(), s);
            m.recomecar(taxa);
            let mut pico = 0.0f32;
            for vez in 0..60 {
                p.musica(Some(Musica::TODOS[vez / 10 % MUSICAS]));
                for &efeito in Efeito::TODOS {
                    e.por(Pedido::Tocar { efeito, variante: vez % variantes(efeito) as usize, volume: 2.0, pan: 0.0, passo: 1.0 });
                }
                e.por(Pedido::Falar { voz: VOZ, humor: Humor::Bravo, silabas: 9, volume: 2.0, pan: 0.0, semente: vez as u64 });
                pico = pico.max(anda(&mut m, taxa as usize / 10));
            }
            assert!((0.7..db(-1.0)).contains(&pico), "{taxa} Hz: pico {pico}");
        }
    }

    #[test]
    fn som_mantido_da_a_volta_troca_e_some() {
        let (mut m, _e, p) = mesa(&[Efeito::Motor, Efeito::Assobio]);
        p.manter(VAGAS, Efeito::Motor, 1.0, 0.0, 1.0);
        assert!(anda(&mut m, 48_000) < 1e-6, "vaga que não existe não toca");
        p.manter(0, Efeito::Motor, 1.0, 0.0, 1.0);
        let s: Vec<f32> = (0..240_000).map(|_| m.proximo()[0]).collect();
        let salto = |s: &[f32]| s.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0f32, f32::max);
        // A volta do motor tem menos de 80 mil quadros: a primeira ainda não passou pela emenda, as outras sim.
        let normal = salto(&s[..70_000]);
        assert!(salto(&s[70_000..]) < normal * 1.1, "estala na emenda");
        // Outro som na mesma vaga: um sai, o outro entra, sem degrau.
        p.manter(0, Efeito::Assobio, 1.0, 0.0, 1.0);
        let s: Vec<f32> = (0..48_000).map(|_| m.proximo()[0]).collect();
        assert!(m.seguros[0].efeito == Efeito::Assobio && salto(&s) < normal * 1.1, "estala na troca");
        p.manter(0, Efeito::Assobio, 0.0, 0.0, 1.0);
        anda(&mut m, 96_000);
        assert!(anda(&mut m, 4800) < 1e-3, "não parou");
    }

    #[test]
    fn troca_de_musica_leva_uns_tres_segundos_sem_buraco() {
        let (mut m, _e, p) = mesa(&[]);
        for k in [Musica::Titulo, Musica::Noite] {
            m.banco.fazer_musica(k);
        }
        p.musica(Some(Musica::Titulo));
        anda(&mut m, 96_000);
        p.musica(Some(Musica::Noite));
        let mut seg = 0.0;
        while m.musicas[Musica::Noite as usize].1 < 1.0 || m.musicas[Musica::Titulo as usize].1 > 0.0 {
            anda(&mut m, 480);
            seg += 0.01;
            assert!(seg < 5.0, "a troca não acaba");
            assert!(m.musicas.iter().map(|x| x.1).sum::<f32>() > 0.35, "buraco na troca");
        }
        assert!((2.0..4.0).contains(&seg), "troca de {seg} s");
        p.musica(None);
        anda(&mut m, 120_000);
        assert!(anda(&mut m, 480) < 1e-4);
    }

    /// Subir um andar da noite não recomeça a peça, e a força de quem já tocava não muda no caminho.
    #[test]
    fn andar_da_noite_entra_na_agulha_do_outro() {
        let (mut m, _e, p) = mesa(&[]);
        for k in [Musica::Noite, Musica::Noite2] {
            m.banco.fazer_musica(k);
            p.musica(Some(k));
            anda(&mut m, 48_000);
        }
        let [a, b] = [Musica::Noite, Musica::Noite2].map(|k| m.musicas[k as usize]);
        assert!(a.0 == b.0 && a.0 >> 32 > 40_000, "agulhas em {} e {}", a.0 >> 32, b.0 >> 32);
        assert!(a.1 > 0.0 && b.1 > 0.0 && (a.1 + b.1 - 1.0).abs() < 1e-3, "{} e {}", a.1, b.1);
    }

    /// De ouvido tapado o agudo some de tudo, menos do que o jogo segura soando: esse perde só o eco.
    #[test]
    fn abafar_tira_o_agudo_mas_nao_do_que_e_mantido() {
        let pico = |abafa: f32, preso: bool| {
            let (mut m, mut e, p) = mesa(&[Efeito::Assobio]);
            p.abafar(abafa);
            anda(&mut m, 48_000);
            if preso {
                p.manter(0, Efeito::Assobio, 0.3, 0.0, 1.0);
            } else {
                e.por(toca(Efeito::Assobio, 0.3, 0.0));
            }
            anda(&mut m, 48_000)
        };
        let [solto, tapado, preso, preso_tapado] = [(0.0, false), (1.0, false), (0.0, true), (1.0, true)].map(|(a, p)| pico(a, p));
        assert!(tapado < solto * 0.3 && preso_tapado > preso * 0.6, "solto {solto} > {tapado}; mantido {preso} > {preso_tapado}");
    }

    #[test]
    fn qualquer_aparelho_recebe_o_mesmo_som() {
        for (taxa, canais) in [(44_100.0, 2), (48_000.0, 1), (48_000.0, 6), (96_000.0, 8)] {
            let (mut m, mut e, _) = mesa(&[Efeito::Assobio]);
            m.recomecar(taxa);
            e.por(toca(Efeito::Assobio, 1.0, 0.0));
            let mut s = vec![0i16; taxa as usize * canais];
            m.encher(&mut s, canais);
            let um: Vec<f32> = s.chunks(canais).map(|q| q[0] as f32 / 32768.0).collect();
            // A terceira nota do assobio é um mi: a taxa não pode mudar a altura.
            let ini = (0.30 * taxa) as usize;
            let f = crate::base::testes::altura(&um[ini..], hz(88.0), taxa);
            assert!((1200.0 * (f / hz(88.0)).log2()).abs() < 60.0, "{taxa}: {f} Hz");
            assert!(s.chunks(canais).all(|q| q.iter().skip(2).all(|v| *v == 0)));
        }
    }
}
