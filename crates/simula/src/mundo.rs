//! A noite e a passagem do tempo: o facho, os barcos, a mariposa, a onda, o raio e a manhã.
//!
//! `Partida` é o que se grava; `Mundo` é uma noite dela. Quem fecha o jogo no meio recomeça a noite.
use crate::mar::{self, CAIS, MAR, Pedra, a_frente};
use crate::noite::{NOITES, Noite, Peca, Tipo, noite};
use crate::{Evento, graus, rumo, volta};
use forja::ruido::Dado;
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Lanternas com que se começa, e quantas a mariposa apaga quando cobre a lâmpada.
pub const COMECO: u32 = 3;
pub const COBRE: u32 = 3;
/// Segundos em que os barcos lembram de uma pedra iluminada, e de um casco velho, que serve de boia.
pub const PEDRA_ACESA: f32 = 3.0;
pub const CASCO_ACESO: f32 = 10.0;
/// Segundos entre a espuma e a pancada, meia largura do lado da onda em graus, e segundos de manivela.
pub const AVISO: f32 = 3.0;
pub const LADO_DA_ONDA: f32 = 45.0;
pub const MANIVELA: f32 = 4.0;
/// A mariposa acordada: u por segundo, segundos até desistir sem luz, e a que distância do facho, em graus, ela o enxerga.
pub const VOA: f32 = 2.2;
pub const DESISTE: f32 = 4.0;
pub const ENXERGA: f32 = 60.0;
/// Até onde vai a luz que o casco polido rebate, em u, e quantos graus ela abre para cada lado.
pub const REFLEXO: (f32, f32) = (14.0, 10.0);
/// Cascos que ficam no mar, e a que distância um do outro: mais perto, a mariposa pousada fica presa entre os dois. O mais velho se
/// desfaz, e o que cai em cima de outro também.
const CASCOS: usize = 6;
const ENTRE_CASCOS: f32 = 3.5;
/// Segundos de água livre na frente de quem acaba de chegar e entre um barco e a pedra que o raio muda de lugar: é o que a mão leva
/// para virar a luz até lá.
const LIVRE: f32 = 5.0;
/// A que distância da pedra a mariposa pousada passa: meia asa. E do farol: acordada ali, ainda leva 2 s até a lâmpada.
const MEIA_ASA: f32 = 0.9;
const LONGE: f32 = 7.6;

/// O que se grava entre uma noite e outra.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Partida {
    pub semente: u64,
    /// Noite a jogar, a partir de zero.
    pub noite: usize,
    pub lanternas: u32,
    /// Nível de cada peça, na ordem de `Peca::TODAS`.
    pub pecas: [u8; 6],
    pub cascos: Vec<Vec2>,
    /// Derrotas seguidas nesta noite: cada uma dá um barco de folga, até três.
    pub derrotas: u32,
    /// Já escolheu uma peça esta manhã.
    pub comprou: bool,
    /// Barcos salvos nas noites vencidas: é o total que a última tela conta.
    pub salvos: u32,
}

impl Default for Partida {
    fn default() -> Self {
        Partida { semente: 1, noite: 0, lanternas: COMECO, pecas: [0; 6], cascos: vec![], derrotas: 0, comprou: false, salvos: 0 }
    }
}

impl Partida {
    pub fn nova(semente: u64) -> Self {
        Partida { semente, ..Default::default() }
    }
    pub fn salvar(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    /// Lê uma partida gravada. O arquivo pode estar estragado: confere antes de aceitar.
    pub fn abrir(texto: &str) -> Result<Self, String> {
        let p: Partida = serde_json::from_str(texto).map_err(|e| format!("o texto se perde na linha {}, coluna {}", e.line(), e.column()))?;
        let certo = p.noite <= NOITES && p.lanternas < 10_000 && p.derrotas < 10_000 && p.salvos < 10_000 && p.pecas.iter().all(|n| *n <= Peca::NIVEIS) && p.cascos.len() <= CASCOS && p.cascos.iter().all(|c| c.is_finite() && c.length() < MAR + 4.0);
        if certo { Ok(p) } else { Err("há dados fora do lugar".into()) }
    }
    pub fn nivel(&self, p: Peca) -> u8 {
        self.pecas[p as usize]
    }
    pub fn custo(&self, p: Peca) -> u32 {
        p.custa(self.nivel(p))
    }
    /// As três peças que apareceram na bancada esta manhã. Antes da primeira noite não há bancada, e o vidro só aparece quando a
    /// noite que vem tem onda.
    pub fn bancada(&self) -> Vec<Peca> {
        let mut d = Dado::novo(self.semente ^ (self.noite as u64 * 31 + self.derrotas as u64).wrapping_mul(0x2545_f491_4f6c_dd1d));
        let mut v: Vec<Peca> = Peca::TODAS.into_iter().filter(|p| self.nivel(*p) < Peca::NIVEIS && (*p != Peca::Vidro || noite(self.noite).ondas > 0)).collect();
        for k in (1..v.len()).rev() {
            v.swap(k, d.indice(k + 1));
        }
        v.truncate(if self.noite == 0 || self.comprou { 0 } else { 3 });
        v
    }
    /// Paga com lanternas da parede, uma peça por manhã. `false` = não está na bancada ou não dá.
    pub fn comprar(&mut self, p: Peca) -> bool {
        let pode = self.bancada().contains(&p) && self.lanternas >= self.custo(p);
        if pode {
            self.lanternas -= self.custo(p);
            self.pecas[p as usize] += 1;
            self.comprou = true;
        }
        pode
    }
    /// Até que distância do farol a parede de lanternas mostra o caminho sozinha.
    pub fn claro(&self) -> f32 {
        CAIS + 0.25 * self.lanternas.min(30) as f32
    }
    pub fn venceu(&self) -> bool {
        self.noite >= NOITES
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Barco {
    pub id: u32,
    pub tipo: Tipo,
    pub p: Vec2,
    /// Para onde aponta a proa, em graus.
    pub giro: f32,
    /// Segundos em que ainda lembra da luz. Na mariposa, segundos até desistir.
    pub corda: f32,
    /// Segundos seguidos de luz.
    pub luz: f32,
    /// A luz já mostrou o que é.
    pub visto: bool,
    /// Segundos até a primeira curva.
    pub demora: f32,
    /// O sino está tocando: vai bater.
    pub sino: bool,
    /// Segundos até o sino calar, depois de o perigo passar.
    pub calma: f32,
    /// Segundos até a próxima faísca de quem escorrega por uma pedra.
    pub raspou: f32,
}
impl Barco {
    /// A proa, que é quem chega primeiro em tudo.
    pub fn proa(&self) -> Vec2 {
        self.p + rumo(self.giro) * self.tipo.meio()
    }
    /// O ponto do casco mais perto de `q`. O casco é um bastão da popa à proa, da grossura de `Tipo::raio`.
    pub fn casco(&self, q: Vec2) -> Vec2 {
        casco(self.tipo, self.p, self.giro, q)
    }
    /// Quantos u o casco entrou na pedra. Negativo é a água que há entre os dois.
    pub fn entrou(&self, o: &Pedra) -> f32 {
        o.raio + self.tipo.raio() * 0.8 - self.casco(o.p).distance(o.p)
    }
    /// A pedra está na frente da proa? De costado, o barco só escorrega por ela.
    fn de_proa(&self, o: &Pedra) -> bool {
        let dir = rumo(self.giro);
        (self.casco(o.p) - o.p).normalize_or(-dir).dot(dir) < -0.5
    }
}
fn casco(tipo: Tipo, p: Vec2, giro: f32, q: Vec2) -> Vec2 {
    let (dir, meio) = (rumo(giro), tipo.meio() - tipo.raio() * 0.8);
    p + dir * (q - p).dot(dir).clamp(-meio, meio)
}

#[derive(Clone)]
pub struct Mundo {
    pub partida: Partida,
    pub noite: Noite,
    /// Segundos desde que escureceu.
    pub t: f32,
    /// Para onde a luz aponta e para onde a mão quer que ela vá, em graus.
    pub giro: f32,
    pub quer: f32,
    /// Lâmpada desligada de propósito: título e testes.
    pub apagada: bool,
    /// Segundos de manivela que faltam; zero = lâmpada acesa.
    pub manivela: f32,
    /// Para onde o vento empurra, em graus.
    pub vento: f32,
    pub pedras: Vec<Pedra>,
    pub barcos: Vec<Barco>,
    /// De que lado vem a onda e quantos segundos faltam.
    pub onda: Option<(f32, f32)>,
    pub salvos: u32,
    pub perdidos: u32,
    pub cobertas: u32,
    /// Ondas que o vidro ainda aguenta e naufrágios que o bote ainda socorre.
    pub vidro: u8,
    pub bote: u8,
    /// `Some(false)` = perdeu barcos demais.
    pub fim: Option<bool>,
    pub eventos: Vec<Evento>,
    /// Quem ainda vem e quando, do último para o primeiro.
    chegadas: Vec<(f32, Tipo)>,
    ondas: Vec<f32>,
    raios: Vec<f32>,
    afundou: Vec<Vec2>,
    /// Quem deu a primeira batida do jogo.
    aula: Option<u32>,
    proximo: u32,
    dado: Dado,
}

impl Mundo {
    pub fn novo(partida: Partida) -> Self {
        let noite = noite(partida.noite);
        let mut d = Dado::novo(partida.semente ^ (partida.noite as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((partida.derrotas as u64) << 40));
        let mut pedras = mar::sortear(&mut d, noite.pedras, &partida.cascos, noite.alcance);
        // As boias marcam as pedras mais perto do farol, onde todo mundo passa.
        pedras.sort_by(|a, b| a.p.length().total_cmp(&b.p.length()));
        for o in pedras.iter_mut().filter(|o| !o.casco).take(partida.nivel(Peca::Boia) as usize) {
            (o.boia, o.vista) = (true, true);
        }
        let ondas = (0..noite.ondas).rev().map(|k| noite.dura * (0.22 + 0.66 * (k as f32 + d.f() * 0.5) / noite.ondas as f32)).collect();
        Mundo {
            t: 0.0,
            giro: 0.0,
            quer: 0.0,
            apagada: false,
            manivela: 0.0,
            vento: d.f() * 360.0,
            pedras,
            barcos: vec![],
            onda: None,
            salvos: 0,
            perdidos: 0,
            cobertas: 0,
            vidro: partida.nivel(Peca::Vidro),
            bote: partida.nivel(Peca::Bote),
            fim: None,
            eventos: vec![Evento::Anoiteceu],
            chegadas: agenda(&mut d, &noite, partida.noite),
            ondas,
            raios: noite.raios.iter().rev().map(|f| f * noite.dura).collect(),
            afundou: vec![],
            aula: None,
            proximo: 0,
            dado: d,
            noite,
            partida,
        }
    }

    // ---------- o que a mão faz ----------

    /// Aponta para um lugar do mar.
    pub fn mirar(&mut self, p: Vec2) {
        if p.is_finite() && p.length() > 0.01 {
            self.quer = graus(p);
        }
    }
    pub fn rodar_manivela(&mut self, dt: f32) {
        if self.manivela > 0.0 {
            self.manivela = (self.manivela - dt).max(0.0);
            if self.manivela == 0.0 {
                self.eventos.push(Evento::Acendeu);
            }
        }
    }

    // ---------- números que as peças mudam ----------

    /// Largura do facho em graus.
    pub fn largura(&self) -> f32 {
        [14.0, 15.0, 16.5, 18.0][self.partida.nivel(Peca::Lente) as usize]
    }
    pub fn giro_max(&self) -> f32 {
        [160.0, 210.0, 270.0, 340.0][self.partida.nivel(Peca::Rolamento) as usize]
    }
    /// Segundos de luz parada para dar corda.
    pub fn pavio(&self) -> f32 {
        [1.0, 0.85, 0.72, 0.6][self.partida.nivel(Peca::Pavio) as usize]
    }
    /// Barcos que se pode perder sem repetir a noite.
    pub fn folga(&self) -> u32 {
        self.noite.barcos / 8 + self.partida.derrotas.min(3)
    }
    pub fn acesa(&self) -> bool {
        self.manivela == 0.0 && !self.apagada
    }

    // ---------- o tempo ----------

    /// Avança a noite. Passo grande é dividido para nada atravessar nada.
    pub fn passar(&mut self, dt: f32) {
        let n = (dt / 0.034).ceil().max(1.0);
        for _ in 0..n as u32 {
            self.quadro(dt / n);
        }
    }

    fn quadro(&mut self, dt: f32) {
        if self.fim.is_some() {
            return;
        }
        self.t += dt;
        let passo = self.giro_max() * dt;
        self.giro = (self.giro + volta(self.quer - self.giro).clamp(-passo, passo)).rem_euclid(360.0);
        self.tempestade(dt);
        self.chegar();
        self.iluminar(dt);
        self.navegar(dt);
        if self.t >= self.noite.dura {
            // Com a luz do dia, quem ainda está no mar acha o caminho. A lanterna é que só vale de noite.
            self.salvos += self.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa).count() as u32;
            let ganhou = self.perdidos <= self.folga();
            self.fim = Some(ganhou);
            self.barcos.iter_mut().for_each(|b| b.sino = false);
            self.eventos.push(Evento::Amanheceu(ganhou));
        }
    }

    /// A partida como fica de manhã. Noite perdida também paga: as lanternas ganhas ficam na parede.
    pub fn amanhecer(&self) -> Partida {
        let p = Partida { comprou: false, ..self.partida.clone() };
        if self.fim != Some(true) {
            return Partida { derrotas: p.derrotas + 1, ..p };
        }
        let mut cascos = p.cascos.clone();
        for c in &self.afundou {
            if cascos.iter().all(|o| o.distance(*c) > ENTRE_CASCOS) {
                cascos.push(*c);
            }
        }
        cascos.drain(..cascos.len().saturating_sub(CASCOS));
        Partida { noite: p.noite + 1, cascos, derrotas: 0, salvos: p.salvos + self.salvos, ..p }
    }

    fn apagar(&mut self) {
        self.manivela = MANIVELA;
    }

    fn tempestade(&mut self, dt: f32) {
        if self.ondas.last().is_some_and(|t| self.t >= *t) {
            self.ondas.pop();
            // Vem de trás do barco mais longe, que é o que mais precisa de luz: a mão escolhe entre ele e a lâmpada.
            let longe = self.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa).max_by(|a, b| a.p.length().total_cmp(&b.p.length())).map(|b| graus(b.p));
            let lado = longe.unwrap_or_else(|| self.dado.f() * 360.0);
            self.onda = Some((lado, AVISO));
            self.eventos.push(Evento::OndaArma(lado));
        }
        if let Some((lado, falta)) = self.onda {
            self.onda = Some((lado, falta - dt)).filter(|o| o.1 > 0.0);
            if self.onda.is_none() {
                let pegou = self.manivela == 0.0 && volta(self.giro - lado).abs() < LADO_DA_ONDA;
                let apaga = pegou && self.vidro == 0;
                if apaga {
                    self.apagar();
                } else if pegou {
                    self.vidro -= 1;
                }
                self.eventos.push(Evento::OndaBate(apaga));
            }
        }
        if self.raios.last().is_some_and(|t| self.t >= *t) {
            self.raios.pop();
            // Casco velho e pedra com boia ficam onde estão.
            let mut soltas: Vec<Vec2> = self.pedras.iter().filter(|o| !o.casco && !o.boia).map(|o| o.p).collect();
            for _ in 0..(3 + self.dado.indice(2)).min(soltas.len()) {
                let qual = soltas.swap_remove(self.dado.indice(soltas.len()));
                let Some(k) = self.pedras.iter().position(|o| o.p == qual) else { continue };
                let o = self.pedras.swap_remove(k);
                // Pedra não nasce embaixo de um barco nem na cara dele. Sem lugar assim, fica onde estava.
                let longe = |p: &Vec2| self.barcos.iter().all(|b| b.p.distance(*p) > LIVRE * b.tipo.anda() + b.tipo.meio() + o.raio);
                let livre = (0..40).filter_map(|_| mar::lugar(&mut self.dado, &self.pedras, o.raio, self.noite.alcance)).find(longe);
                self.pedras.push(Pedra { p: livre.unwrap_or(o.p), acesa: 0.0, vista: false, ..o });
            }
            self.eventos.push(Evento::Raio);
        }
    }

    fn chegar(&mut self) {
        while let Some((quando, tipo)) = self.chegadas.last().copied() {
            let cheio = tipo != Tipo::Mariposa && self.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa).count() >= self.noite.juntos;
            if self.t < quando || cheio {
                return;
            }
            // Longe do perigo e, se der, longe dos outros: ninguém bate antes de a mão ter tempo de virar a luz.
            let nasce = |d: &mut Dado| {
                let lado = d.f() * 360.0;
                (rumo(lado) * self.noite.alcance, lado + 180.0 + d.mm(30.0))
            };
            let lugares: Vec<(Vec2, f32)> = (0..40).map(|_| nasce(&mut self.dado)).collect();
            let longe = |p: Vec2| self.barcos.iter().all(|b| volta(graus(b.p) - graus(p)).abs() > 35.0);
            let cabe = |n: &(Vec2, f32)| self.livre(tipo, *n) && self.barcos.iter().all(|b| b.p.distance(n.0) > 5.0);
            let Some(n) = lugares.into_iter().max_by_key(|n| (cabe(n), longe(n.0))) else { return };
            // Sem lugar assim, espera um pouco: os barcos andam e o lugar aparece.
            if !cabe(&n) && self.t < quando + 8.0 {
                return;
            }
            self.chegadas.pop();
            let (p, giro) = n;
            let id = self.proximo;
            self.proximo += 1;
            self.barcos.push(Barco { id, tipo, p, giro, corda: 0.0, luz: 0.0, visto: false, demora: 0.0, sino: false, calma: 0.0, raspou: 0.0 });
            self.eventos.push(Evento::Chegou(id));
        }
    }

    /// Sem luz nenhuma, só com o vento, este barco leva mais de `LIVRE` segundos para bater?
    fn livre(&self, tipo: Tipo, (mut p, mut giro): (Vec2, f32)) -> bool {
        const PASSO: f32 = 0.1;
        let vira = self.noite.vento * PASSO;
        (0..(LIVRE / PASSO) as u32).all(|_| {
            giro += volta(self.vento - giro).clamp(-vira, vira);
            p += rumo(giro) * tipo.anda() * PASSO;
            self.pedras.iter().all(|o| o.p.distance(casco(tipo, p, giro, o.p)) > o.raio + tipo.raio())
        })
    }

    // ---------- a luz ----------

    /// Pedra grande entre o farol e `p`, nas noites em que ela faz sombra. A sombra acaba onde a luz passa por cima da pedra.
    pub fn na_sombra(&self, p: Vec2) -> bool {
        let d = p.length();
        self.noite.sombra && self.pedras.iter().any(|o| o.sombra().is_some_and(|ate| d < ate) && o.p.length() < d - o.raio && o.p.dot(p) > 0.0 && o.p.perp_dot(p.normalize_or_zero()).abs() < o.raio * 0.8)
    }
    /// O facho bate em um corpo de raio `r`?
    pub fn no_facho(&self, p: Vec2, r: f32) -> bool {
        let d = p.length().max(0.1);
        self.acesa() && d < self.noite.alcance + r && volta(graus(p) - self.giro).abs() < self.largura() * 0.5 + (r / d).atan().to_degrees() * 0.7 && !self.na_sombra(p)
    }
    /// Raios que saem dos cascos polidos: de quem, de onde e para onde.
    pub fn reflexos(&self) -> Vec<(u32, Vec2, Vec2)> {
        let polido = |b: &&Barco| b.tipo == Tipo::Espelho && self.no_facho(b.p, b.tipo.raio());
        self.barcos.iter().filter(polido).map(|b| (b.id, b.p, b.p.normalize_or_zero().reflect(rumo(b.giro).perp()))).collect()
    }

    fn iluminar(&mut self, dt: f32) {
        let (pavio, reflexos, memoria) = (self.pavio(), self.reflexos(), self.noite.corda);
        let bate = |p: Vec2, r: f32, id: u32| self.no_facho(p, r) || reflexos.iter().any(|(de, o, d)| *de != id && (p - *o).length() < REFLEXO.0 && volta(graus(p - *o) - graus(*d)).abs() < REFLEXO.1);
        let pedras: Vec<bool> = self.pedras.iter().map(|o| bate(o.p, o.raio, u32::MAX)).collect();
        let barcos: Vec<bool> = self.barcos.iter().map(|b| bate(b.p, b.tipo.raio(), b.id)).collect();
        let (acesa, giro, claro) = (self.acesa(), self.giro, self.partida.claro());
        for (o, luz) in self.pedras.iter_mut().zip(pedras) {
            o.vista |= luz;
            o.acesa = if o.boia || luz { if o.casco { CASCO_ACESO } else { PEDRA_ACESA } } else { (o.acesa - dt).max(0.0) };
        }
        for (b, luz) in self.barcos.iter_mut().zip(barcos) {
            let mariposa = b.tipo == Tipo::Mariposa;
            b.luz = if luz { b.luz + dt } else { 0.0 };
            if !b.visto && b.luz >= 0.1 {
                b.visto = true;
                self.eventos.push(Evento::Mostrou { id: b.id, tipo: b.tipo });
            }
            if b.luz >= pavio {
                if b.corda == 0.0 {
                    b.demora = b.tipo.demora();
                    self.eventos.push(if mariposa { Evento::Acordou(b.id) } else { Evento::DeuCorda(b.id) });
                }
                b.corda = if mariposa { DESISTE } else { memoria * b.tipo.memoria() };
            } else if b.corda > 0.0 {
                if mariposa && acesa && volta(graus(b.p) - giro).abs() < ENXERGA {
                    b.corda = DESISTE;
                } else if !luz {
                    b.corda = (b.corda - dt).max(0.0);
                    // Quem já enxerga o cais sozinho não precisa de ninguém, e não apita.
                    if b.corda == 0.0 && (mariposa || b.p.length() > claro) {
                        self.eventos.push(if mariposa { Evento::Pousou(b.id) } else { Evento::SemCorda(b.id) });
                    }
                }
            }
        }
    }

    // ---------- quem está no mar ----------

    fn navegar(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.barcos.len() {
            let mut b = self.barcos[k];
            if if b.tipo == Tipo::Mariposa { self.voar(&mut b, dt) } else { self.remar(&mut b, dt) } {
                self.barcos[k] = b;
                k += 1;
            } else {
                self.barcos.remove(k);
            }
        }
    }

    /// `false` = saiu do mar.
    fn voar(&mut self, b: &mut Barco, dt: f32) -> bool {
        if b.corda > 0.0 {
            b.giro = graus(-b.p);
            // Sem a luz por perto ela para no ar e procura: quem a traz é o facho.
            if b.corda == DESISTE {
                b.p += rumo(b.giro) * VOA * dt;
            }
        } else {
            b.giro += volta(self.vento - b.giro).clamp(-self.noite.vento * dt, self.noite.vento * dt);
            b.p += rumo(b.giro) * b.tipo.anda() * dt;
            // Boiando, contorna a pedra e o farol. Acordada, passa por cima; se pousar ali, desliza para fora, sem saltar.
            for (p, folga) in self.pedras.iter().map(|o| (o.p, o.raio + MEIA_ASA)).chain([(Vec2::ZERO, LONGE)]) {
                let fora = b.p - p;
                b.p += fora.normalize_or(Vec2::X) * (folga - fora.length()).clamp(0.0, VOA * dt);
            }
        }
        if b.p.length() < CAIS && b.corda > 0.0 {
            let apaga = COBRE.min(self.partida.lanternas);
            self.partida.lanternas -= apaga;
            self.cobertas += 1;
            self.apagar();
            self.eventos.push(Evento::Cobriu { id: b.id, lanternas: apaga });
            return false;
        }
        b.p.length() < self.noite.alcance + 3.0
    }

    /// A pedra em que este barco vai bater se nada mudar: refaz adiante o caminho dele, com a curva, o vento e o que ele esquece no meio.
    pub fn ameaca(&self, b: &Barco) -> Option<Pedra> {
        const PASSO: f32 = 0.2;
        let mut c = *b;
        (0..(b.tipo.sino() / PASSO) as u32).find_map(|k| {
            self.andar(&mut c, k as f32 * PASSO, PASSO);
            self.pedras.iter().find(|o| c.entrou(o) > -0.1 && c.de_proa(o)).copied()
        })
    }

    /// Vira a proa para onde o barco quer ir e anda, sem ver se bateu. `daqui` = segundos adiante de agora: o que ele lembra vai gastando.
    fn andar(&self, b: &mut Barco, daqui: f32, dt: f32) {
        let (claro, raio, meio) = (self.partida.claro(), b.tipo.raio(), b.tipo.meio());
        // Perto da parede de lanternas o barco enxerga sozinho, e quem enxerga não espera: a luz não pode atrapalhar quem vinha bem.
        let ve = b.p.length() < claro;
        let guiado = ve || b.corda > daqui && b.demora <= daqui;
        // Dentro do facho ele anda pelo meio dele; fora, segue para onde viu a luz.
        let meio_do_facho = if b.luz > 0.0 && self.no_facho(b.p, raio) { rumo(self.giro) } else { Vec2::ZERO };
        let para = |p: Vec2| graus(meio_do_facho * (p.length() - 5.0).max(0.0) - p);
        let (alvo, vira) = if guiado { (para(b.p), b.tipo.vira()) } else { (self.vento, self.noite.vento) };
        // Pedra que ele conhece ganha de tudo. Se a curva até o ponto cabe, faz a curva. Se há pedra no caminho, com a frente livre vira só até
        // onde a proa não cruza pedra, e com pedra na frente sai pelo lado mais perto. Escolher sempre o rumo livre mais perto do alvo faz
        // trocar de lado no meio da curva, e bater.
        // A que está na luz, ou tem boia, segue acesa.
        let lembra = |o: &Pedra| o.acesa > daqui || o.acesa == PEDRA_ACESA;
        let sabe: Vec<Pedra> = self.pedras.iter().filter(|o| lembra(o) || (ve && o.p.length() < claro)).copied().collect();
        let livre = |g: f32| a_frente(&sabe, b.p, rumo(g), raio + 0.35, 4.0 + meio).is_none();
        let falta = volta(alvo - b.giro);
        let quer = if sabe.is_empty() {
            alvo
        } else if let Some(lado) = manobra(&sabe, b, &para).filter(|_| guiado) {
            if falta.abs() < 10.0 { alvo } else { b.giro + 90.0 * lado }
        } else if livre(b.giro) {
            let n = (falta.abs() / 10.0).ceil().max(1.0);
            (1..=n as u32).map(|k| b.giro + falta * k as f32 / n).take_while(|g| livre(*g)).last().unwrap_or(b.giro)
        } else {
            let lado = 10.0_f32.copysign(falta);
            (1..=18).flat_map(|k| [b.giro + lado * k as f32, b.giro - lado * k as f32]).find(|g| livre(*g)).unwrap_or(alvo)
        };
        let vira = if volta(quer - alvo).abs() < 0.1 { vira } else { b.tipo.vira() };
        b.giro = (b.giro + volta(quer - b.giro).clamp(-vira * dt, vira * dt)).rem_euclid(360.0);
        b.p += rumo(b.giro) * b.tipo.anda() * dt;
    }

    /// `false` = saiu do mar.
    fn remar(&mut self, b: &mut Barco, dt: f32) -> bool {
        b.demora = (b.demora - dt).max(0.0);
        b.raspou = (b.raspou - dt).max(0.0);
        self.andar(b, 0.0, dt);
        let (dir, raio, anda) = (rumo(b.giro), b.tipo.raio(), b.tipo.anda());
        // Dois cascos não cabem no mesmo lugar: cede quem vem atrás e, lado a lado, quem chegou depois.
        for o in self.barcos.iter().filter(|o| o.id != b.id && o.tipo != Tipo::Mariposa) {
            let (mut meu, mut dele) = (b.p, o.p);
            for _ in 0..3 {
                meu = b.casco(dele);
                dele = o.casco(meu);
            }
            let falta = raio + o.tipo.raio() - meu.distance(dele);
            if falta > 0.0 && ((o.p - b.p).dot(dir) > 0.0 || o.id < b.id) {
                b.p += (meu - dele).normalize_or(dir.perp()) * falta.min((anda + 0.4) * dt);
            }
        }

        // Olhar cinco vezes por segundo basta, porque o sino só cala depois de 1 s sem perigo: no fio entre bater e passar, ele tocaria de
        // novo a cada tremida.
        let olha = (self.t * 5.0).floor() > ((self.t - dt) * 5.0).floor();
        b.calma = if olha && self.ameaca(b).is_some() { 1.0 } else { (b.calma - dt).max(0.0) };
        if b.calma > 0.0 && !b.sino {
            self.eventos.push(Evento::Sino(b.id));
        }
        b.sino = b.calma > 0.0;

        // De proa, bate; de costado, escorrega pela pedra e segue. A primeira batida do jogo só raspa, seja de quem for: ensina o sino sem
        // custar nada.
        let aprende = self.partida.noite == 0 && self.aula.is_none_or(|id| id == b.id);
        let mut bateu = false;
        for o in &self.pedras {
            if b.entrou(o) <= 0.0 {
                continue;
            }
            if b.de_proa(o) {
                if !aprende {
                    bateu = true;
                    break;
                }
                self.aula = Some(b.id);
            }
            let fora = (b.casco(o.p) - o.p).normalize_or(-dir);
            let (lado, quer) = (fora.perp(), if self.aula == Some(b.id) { -b.p } else { dir });
            let ao_longo = graus(if lado.dot(quer) > 0.0 { lado } else { -lado });
            let reto = b.giro;
            b.giro += volta(ao_longo - b.giro).clamp(-90.0 * dt, 90.0 * dt);
            // Entre duas pedras segue reto: girando, a popa entraria na outra.
            if self.pedras.iter().any(|x| x.p != o.p && b.entrou(x) > 0.0) {
                b.giro = reto;
            }
            // Gira primeiro e sai da pedra depois: ao contrário, a proa comprida do cargueiro entra nela de novo.
            b.p += (b.casco(o.p) - o.p).normalize_or(fora) * (b.entrou(o) + 0.02).max(0.0);
            if b.raspou == 0.0 {
                b.raspou = 0.4;
                self.eventos.push(Evento::Raspou(b.id));
            }
        }
        // Entalado entre duas pedras não passa.
        if bateu || !aprende && self.pedras.iter().any(|o| b.entrou(o) > 0.12) {
            let bote = self.bote > 0;
            if bote {
                self.bote -= 1;
                self.salvos += 1;
                self.partida.lanternas += 1;
            } else {
                self.perdidos += 1;
            }
            self.afundou.push(b.p);
            self.eventos.push(Evento::Bateu { id: b.id, p: b.p, bote });
            return false;
        }
        if b.proa().length() < CAIS {
            self.salvos += 1;
            self.partida.lanternas += b.tipo.lanternas();
            self.eventos.push(Evento::Salvou { id: b.id, lanternas: b.tipo.lanternas() });
            return false;
        }
        if b.p.length() > self.noite.alcance + 3.0 {
            self.perdidos += 1;
            self.eventos.push(Evento::Sumiu(b.id));
            return false;
        }
        true
    }
}

/// Para que lado virar até a proa apontar para onde `para` manda, sem o casco encostar em pedra que ele conhece: -1 ou 1; 0 = segue reto mais um
/// pouco, que logo adiante a curva cabe. Ensaia a curva inteira, do jeito que o barco a faz, e fica com a que acaba antes: a cada passo o resto
/// da curva continua cabendo, e ele não muda de ideia no meio. `None` = não cabe por lado nenhum, ou há pedra no caminho depois dela.
fn manobra(sabe: &[Pedra], b: &Barco, para: &dyn Fn(Vec2) -> f32) -> Option<f32> {
    const PASSO: f32 = 0.25;
    let (anda, vira, raio) = (b.tipo.anda() * PASSO, b.tipo.vira() * PASSO, b.tipo.raio());
    let agua = |p: Vec2, giro: f32, o: &Pedra| casco(b.tipo, p, giro, o.p).distance(o.p) - o.raio;
    // Quem já está colado numa pedra pode sair; o que não pode é chegar mais perto.
    let limite: Vec<f32> = sabe.iter().map(|o| (agua(b.p, b.giro, o) - 0.02).min(raio + 0.3)).collect();
    let toca = |p: Vec2, giro: f32| sabe.iter().zip(&limite).any(|(o, l)| agua(p, giro, o) < *l);
    let perto = 1.0_f32.copysign(volta(para(b.p) - b.giro));
    // Reto por tantos passos e depois a curva: quantos passos ao todo.
    let ensaio = |reto: u32, lado: f32, melhor: u32| {
        let (mut p, mut giro) = (b.p, b.giro);
        for k in 0..melhor {
            let falta = volta(para(p) - giro);
            if k >= reto && falta.abs() <= vira {
                // Depois da curva basta espaço para desviar da pedra seguinte.
                return a_frente(sabe, p, rumo(giro + falta), raio + 0.35, 2.5 + b.tipo.meio()).is_none().then_some(k);
            }
            giro += if k >= reto { lado * vira } else { 0.0 };
            p += rumo(giro) * anda;
            if toca(p, giro) {
                return None;
            }
        }
        None
    };
    let mut melhor = None;
    for (reto, lado) in (0..=8).flat_map(|k| [(k * 4, perto), (k * 4, -perto)]) {
        if let Some(n) = ensaio(reto, lado, melhor.map_or(80, |m: (u32, f32)| m.0)) {
            melhor = Some((n, if reto == 0 { lado } else { 0.0 }));
            if (reto, lado) == (0, perto) {
                break;
            }
        }
    }
    melhor.map(|m| m.1)
}

/// Quem chega e quando, do último para o primeiro. A novidade da noite vem sozinha; depois, grupos cada vez
/// maiores com um barco solto no meio, para dar respiro. As mariposas caem no meio dos grupos.
fn agenda(d: &mut Dado, n: &Noite, noite: usize) -> Vec<(f32, Tipo)> {
    let comuns = n.barcos - n.cargueiros - n.espelhos - n.lanchas;
    let mut quem: Vec<Tipo> = [(Tipo::Pesqueiro, comuns), (Tipo::Cargueiro, n.cargueiros), (Tipo::Espelho, n.espelhos), (Tipo::Lancha, n.lanchas)].into_iter().flat_map(|(t, k)| (0..k).map(move |_| t)).collect();
    for k in (1..quem.len()).rev() {
        quem.swap(k, d.indice(k + 1));
    }
    let novidade = [Tipo::Pesqueiro, Tipo::Pesqueiro, Tipo::Pesqueiro, Tipo::Pesqueiro, Tipo::Cargueiro, Tipo::Espelho, Tipo::Lancha].get(noite).copied().unwrap_or(Tipo::Pesqueiro);
    if let Some(k) = quem.iter().position(|q| *q == novidade) {
        quem.swap(0, k);
    }
    // Tamanho de cada grupo.
    let (mut grupos, mut resta) = (vec![1], quem.len() - 1);
    for g in [2, 1].into_iter().chain([n.juntos, 1].into_iter().cycle()) {
        if resta == 0 {
            break;
        }
        grupos.push(g.min(resta));
        resta -= g.min(resta);
    }
    let (primeiro, sobra) = (20.0, 38.0);
    // O último grupo chega `sobra` segundos antes de amanhecer: depois dele dá tempo de chegar ao cais, e o mar não fica vazio.
    let vao = (n.dura - sobra - primeiro) / grupos.len().saturating_sub(2).max(1) as f32;
    let mut v = vec![];
    for (g, tam) in grupos.iter().enumerate() {
        for k in 0..*tam {
            let t = if g == 0 { 2.0 } else { primeiro + vao * (g - 1) as f32 + 2.5 * k as f32 };
            v.push((t, quem[v.len()]));
        }
    }
    // Na noite em que ela estreia, a primeira vem sozinha.
    for k in 0..n.mariposas {
        let t = if noite == 1 && k == 0 { 9.0 } else { primeiro + (n.dura - sobra - primeiro) * (k as f32 + d.f()) / n.mariposas as f32 };
        v.push((t, Tipo::Mariposa));
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::robo::{Jeito, Robo};

    fn jogar(partida: Partida, jeito: Jeito) -> (Mundo, Vec<Evento>) {
        let (mut r, mut h) = (Robo::novo(jeito, partida.semente), vec![]);
        let mut m = Mundo::novo(partida);
        while m.fim.is_none() {
            r.passo(&mut m, 1.0 / 60.0);
            m.passar(1.0 / 60.0);
            h.append(&mut m.eventos);
        }
        (m, h)
    }

    #[test]
    fn mesma_semente_mesma_historia() {
        let conta = |s| jogar(Partida { noite: 14, ..Partida::nova(s) }, Jeito::Atento).1;
        assert_eq!(conta(4), conta(4));
        assert_ne!(conta(4), conta(5));
    }

    /// Todo barco que veio tem um fim.
    #[test]
    fn ninguem_some_da_conta() {
        let campanha = |s: u64| {
            for noite in 0..NOITES {
                for jeito in [Jeito::Atento, Jeito::Descuidado, Jeito::Apagado] {
                    let (m, _) = jogar(Partida { noite, pecas: [s as u8 % 4; 6], ..Partida::nova(s) }, jeito);
                    // Com o mar cheio, os últimos da agenda podem nem aparecer.
                    let faltaram = m.chegadas.iter().filter(|c| c.1 != Tipo::Mariposa).count() as u32;
                    assert_eq!(m.salvos + m.perdidos + faltaram, m.noite.barcos, "semente {s}, noite {noite}");
                }
            }
        };
        std::thread::scope(|t| (0..4).for_each(|s| _ = t.spawn(move || campanha(s))));
    }

    /// Da segunda noite em diante, nenhuma batida é de graça. Na primeira, só a primeira.
    #[test]
    fn a_primeira_batida_do_jogo_so_raspa() {
        let vive = |m: &mut Mundo, id| {
            m.pedras = vec![Pedra { p: Vec2::X * 15.0, raio: 1.2, acesa: 0.0, casco: false, boia: false, vista: false }];
            m.barcos = vec![Barco { id, tipo: Tipo::Pesqueiro, p: Vec2::X * 19.0, giro: 180.0, corda: 30.0, luz: 0.0, visto: true, demora: 0.0, sino: false, calma: 0.0, raspou: 0.0 }];
            (0..300).for_each(|_| m.passar(1.0 / 60.0));
            m.barcos.iter().any(|b| b.id == id)
        };
        let [mut um, mut dois] = [0, 1].map(|noite| Mundo { apagada: true, chegadas: vec![], ..Mundo::novo(Partida { noite, ..Default::default() }) });
        assert!(vive(&mut um, 7) && um.eventos.contains(&Evento::Raspou(7)));
        assert!(!vive(&mut um, 8) && !vive(&mut dois, 7));
    }

    /// Quem chega tem tempo de ser visto, mesmo com a névoa cheia de cascos: sem luz nenhuma, ninguém bate antes de 4 s de mar.
    #[test]
    fn ninguem_bate_ao_chegar() {
        for s in 0..6 {
            for noite in 0..NOITES {
                let cascos = (0..6).map(|k| rumo(k as f32 * 60.0 + s as f32 * 9.0) * (13.0 + k as f32 * 2.0)).collect();
                let mut m = Mundo::novo(Partida { noite, cascos, ..Partida::nova(s) });
                m.apagada = true;
                let mut chegou = std::collections::HashMap::new();
                while m.fim.is_none() {
                    m.passar(1.0 / 30.0);
                    for e in std::mem::take(&mut m.eventos) {
                        match e {
                            Evento::Chegou(id) => _ = chegou.insert(id, m.t),
                            Evento::Bateu { id, .. } => assert!(m.t - chegou[&id] > 4.0, "semente {s}, noite {noite}: {id} bateu em {} s", m.t - chegou[&id]),
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    /// O sino dá tempo: quem vira a luz para a pedra em 0,3 s quase sempre salva o barco.
    #[test]
    fn o_sino_da_tempo() {
        const DT: f32 = 1.0 / 30.0;
        let (mut sinos, mut bateram, mut avisos) = (0, 0, vec![]);
        for (s, noite) in (0..6).flat_map(|s| [4, 8, 15, 23].map(|n| (s, n))) {
            let partida = Partida { noite, lanternas: 30, pecas: [1, 1, 1, 1, 1, 0], ..Partida::nova(s) };
            let (mut r, mut m) = (Robo::novo(Jeito::Descuidado, s), Mundo::novo(partida));
            let mut tocou = std::collections::HashMap::new();
            while m.fim.is_none() {
                r.passo(&mut m, DT);
                m.passar(DT);
                for e in std::mem::take(&mut m.eventos) {
                    if let Evento::Bateu { id, .. } = e {
                        avisos.push(tocou.get(&id).map_or(0.0, |t| m.t - t));
                    }
                    let Evento::Sino(id) = e else { continue };
                    tocou.insert(id, m.t);
                    let Some(b) = m.barcos.iter().find(|b| b.id == id) else { continue };
                    let Some(pedra) = m.ameaca(b).map(|o| o.p) else { continue };
                    if !m.acesa() || m.na_sombra(pedra) {
                        continue;
                    }
                    let mut w = m.clone();
                    while w.fim.is_none() && w.t < m.t + 8.0 && w.barcos.iter().any(|b| b.id == id) {
                        if w.t > m.t + 0.3 {
                            w.mirar(pedra);
                        }
                        w.passar(DT);
                    }
                    sinos += 1;
                    bateram += w.eventos.iter().any(|e| matches!(e, Evento::Bateu { id: i, .. } if *i == id)) as u32;
                }
            }
        }
        avisos.sort_by(f32::total_cmp);
        let (meio, em_cima) = (avisos[avisos.len() / 2], avisos.iter().filter(|t| **t < 1.0).count());
        println!("{bateram} de {sinos} bateram com a pedra acesa em 0,3 s; {} batidas, aviso do meio {meio:.1} s, {em_cima} com menos de 1 s", avisos.len());
        assert!(bateram * 6 < sinos, "{bateram} de {sinos} bateram com a pedra acesa em 0,3 s");
        assert!(meio > 2.5 && em_cima * 10 < avisos.len(), "aviso do meio {meio} s, {em_cima} de {} com menos de 1 s", avisos.len());
    }

    /// Pedra não aparece dentro de casco nem de asa, e dois cascos não ocupam o mesmo lugar.
    #[test]
    fn nada_atravessa_nada() {
        for (s, noite) in (0..3).flat_map(|s| [4, 7, 11, 15, 19, 23].map(|n| (s, n))) {
            for jeito in [Jeito::Atento, Jeito::Descuidado] {
                let partida = Partida { noite, lanternas: 20, pecas: [1; 6], ..Partida::nova(s) };
                let (mut r, mut m, mut juntos) = (Robo::novo(jeito, s), Mundo::novo(partida), 0);
                let mut desce = std::collections::HashMap::new();
                while m.fim.is_none() {
                    r.passo(&mut m, 1.0 / 30.0);
                    m.passar(1.0 / 30.0);
                    for e in std::mem::take(&mut m.eventos) {
                        if let Evento::Pousou(id) = e {
                            desce.insert(id, m.t + 1.5);
                        }
                    }
                    for b in &m.barcos {
                        // Quem acabou de pousar em cima de uma pedra ainda está descendo pelo lado dela.
                        let voa = b.tipo == Tipo::Mariposa && (b.corda > 0.0 || desce.get(&b.id).is_some_and(|t| m.t < *t));
                        for o in m.pedras.iter().filter(|_| !voa) {
                            let entrou = b.entrou(o);
                            assert!(entrou < 0.15, "semente {s}, noite {noite}: {:?} {} entrou {entrou} u na pedra", b.tipo, b.id);
                        }
                        for o in m.barcos.iter().filter(|o| o.id < b.id && o.tipo != Tipo::Mariposa && b.tipo != Tipo::Mariposa) {
                            juntos += (o.p.distance(b.casco(o.p)) < b.tipo.raio() * 0.8) as u32;
                        }
                    }
                }
                assert!(juntos < 15, "semente {s}, noite {noite}: {juntos} quadros com um barco no meio do outro");
            }
        }
    }

    /// Casco em cima de casco viraria um monte que ninguém contorna.
    #[test]
    fn casco_nao_empilha() {
        let mut m = Mundo::novo(Partida { cascos: vec![Vec2::new(12.0, 0.0)], ..Default::default() });
        (m.fim, m.afundou) = (Some(true), vec![Vec2::new(13.4, 0.0), Vec2::new(-12.0, 0.0), Vec2::new(-12.0, 1.0)]);
        assert_eq!(m.amanhecer().cascos, [Vec2::new(12.0, 0.0), Vec2::new(-12.0, 0.0)]);
    }

    /// Girar sem olhar não segura ninguém: a volta inteira, parando para dar corda, demora mais que a memória do barco.
    #[test]
    fn girar_sem_parar_nao_segura_ninguem() {
        for n in 0..=3 {
            let w = Mundo::novo(Partida { pecas: [n; 6], ..Default::default() });
            let inteira = 360.0 / w.largura() * w.pavio();
            assert!(inteira >= 1.45 * w.noite.corda, "nível {n}: volta de {inteira} s");
        }
    }

    #[test]
    fn uma_peca_por_manha_e_so_se_couber_no_bolso() {
        let mut p = Partida { noite: 1, lanternas: 5, ..Default::default() };
        let v = p.bancada();
        assert_eq!((v.len(), v == p.bancada()), (3, true));
        let fora = Peca::TODAS.into_iter().find(|x| !v.contains(x)).unwrap();
        assert!(!p.comprar(fora));
        let cara = Partida { lanternas: 3, ..p.clone() }.comprar(v[0]);
        assert!(!cara);
        p.lanternas = 50;
        assert!(p.comprar(v[0]) && p.nivel(v[0]) == 1 && p.bancada().is_empty() && !p.comprar(v[1]));
    }

    #[test]
    fn partida_gravada_volta_igual_e_estragada_e_recusada() {
        let (m, _) = jogar(Partida { noite: 5, lanternas: 12, pecas: [1; 6], salvos: 70, ..Partida::nova(3) }, Jeito::Descuidado);
        let p = m.amanhecer();
        assert_eq!((m.fim, p.salvos), (Some(true), 70 + m.salvos));
        assert_eq!(Partida::abrir(&p.salvar()), Ok(p));
        let bom = Partida::nova(3).salvar();
        for ruim in ["", &bom[..bom.len() / 2], &bom.replace("\"noite\":0", "\"noite\":99"), &bom.replace("[0,0,0", "[0,9,0"), &bom.replace("\"cascos\":[]", "\"cascos\":[[900.0,0.0]]")] {
            assert!(Partida::abrir(ruim).is_err(), "aceitou: {ruim}");
        }
    }
}
