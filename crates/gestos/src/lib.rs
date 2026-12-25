//! Gestos de gente e de bicho: poses calculadas por código, uma função por gesto.
//!
//! Um gesto é uma sequência de poses-chave com tempo marcado em quadros de 1/12 s, o mesmo passo em que
//! o jogo as mostra. Cada pose diz onde estão o tronco, as mãos e os pés (`corpo::Jeito`); a conta que
//! dobra cotovelos e joelhos roda por último e mantém o contato com ferramenta, corpo e chão.
//!
//! O jogo chama [`pose`] 12 vezes por segundo e [`seguir`] a cada quadro, para o que balança sozinho:
//! cabelo, barba, capa, rabo. [`bateu`] diz quando tocar o som, soltar a poeira e descontar a vida.
//!
//! Quem decide se é gente ou bicho é o corpo: o mesmo `Gesto::Andar` num repouso de quatro patas
//! (`Medidas::de_quatro`) vira andar de bicho, com a mesma duração, o mesmo passo e a mesma batida. O jogo
//! não precisa saber quem é quem. Veja `bicho`.
mod bicho;
mod corpo;
mod luta;
mod marcha;
mod molas;
mod ritmo;
mod servico;
mod sono;
#[cfg(test)]
mod testes;
mod vida;

use corpo::Jeito;
use forja::esqueleto::{Pose, Repouso, de_quatro};
pub use molas::{Molas, seguir};
use ritmo::{Instante, QPS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesto {
    Parado,
    Andar,
    Correr,
    /// Corrida de pânico, com os braços para o alto.
    Fugir,
    Carregar,
    /// A carga sai das mãos em [`SOLTA`] e cai na pilha na batida.
    Descarregar,
    Furtivo,
    /// Sobe [`SUBIDA`] u por segundo numa escada 0,22 u à frente, em pé no espaço do modelo: quem chama
    /// inclina o corpo todo com ela.
    Escalar,
    /// Pulo no lugar: os pés saem do chão em [`DECOLA`] e voltam na batida. A altura está em
    /// `pose.t[Raiz].y`; quem já tem física de pulo zera esse campo.
    Pular,
    /// Cambalhota para a frente. Quem move o corpo por [`rolado`] não escorrega na saída nem na chegada.
    Rolar,
    /// A origem é a linha d'água, no nado e boiando.
    Nadar,
    Boiar,
    /// Sentado ao volante ou de rédea na mão. A origem é o assento.
    Pilotar,
    Cortar,
    Serrar,
    Regar,
    Cavucar,
    /// A colheita vai presa ao osso `Item`, que encolhe até sumir quando não há nada na mão.
    Colher,
    Mexer,
    Rezar,
    Costurar,
    Construir,
    Vigiar,
    Atirar,
    Puxar,
    Interagir,
    /// Corte de espada. Uma volta corta da direita para a esquerda, a seguinte volta por onde veio.
    Golpear,
    Estocar,
    /// Ergue o escudo e aguenta a pancada, que vem na batida. Quem só quer a guarda para o tempo antes dela.
    Bloquear,
    /// Arco na mão esquerda. A flecha sai na batida.
    Disparar,
    /// Junta força, ergue o cajado e solta o feitiço na batida. Sem cajado também serve.
    Conjurar,
    Ferido,
    /// Cai e fica no chão.
    Morrer,
    Bocejar,
    Deitar,
    Dormir,
    DormirSentado,
    DormirEmPe,
    Espreguicar,
    Acordar,
    Fingir,
    Espiar,
    Conversar,
    Admirar,
    Birra,
    /// Seguro pelo alto da cabeça: a ponta da corrente do topo fica na origem e o resto pende.
    Pendurado,
    Voar,
    Tombo,
    Levantar,
    Comemorar,
    Assustado,
    Tremer,
    Esconder,
    Comer,
    Sentar,
    Dancar,
    Acenar,
    Despedir,
    Tchau,
}

#[rustfmt::skip]
pub const TODOS: [Gesto; 59] = {
    use Gesto::*;
    [
        Parado, Andar, Correr, Fugir, Carregar, Descarregar, Furtivo, Escalar, Pular, Rolar, Nadar, Boiar, Pilotar,
        Cortar, Serrar, Regar, Cavucar, Colher, Mexer, Rezar, Costurar, Construir, Vigiar, Atirar, Puxar, Interagir,
        Golpear, Estocar, Bloquear, Disparar, Conjurar, Ferido, Morrer,
        Bocejar, Deitar, Dormir, DormirSentado, DormirEmPe, Espreguicar, Acordar, Fingir, Espiar,
        Conversar, Admirar, Birra, Pendurado, Voar, Tombo, Levantar, Comemorar, Assustado, Tremer, Esconder, Comer, Sentar,
        Dancar, Acenar, Despedir, Tchau,
    ]
};

/// Quem faz o gesto.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ator {
    /// De 0 a 1, própria de cada um: escolhe manias, lado e hora de piscar e adianta o ciclo dos gestos
    /// que se fazem em bando, para dois vizinhos não andarem iguais.
    pub fase: f32,
    /// 0 = descansado, 1 = exausto: ombro caído, olho a meio pau, movimento curto. Não muda a duração;
    /// para ficar mais lento, ande com o tempo mais devagar.
    pub cansaco: f32,
    /// 0 a 1: corcunda e pescoço para a frente. Acima de 0,5 anda com o dobro de passos, bem curtos.
    pub velho: f32,
    /// 1 = normal, 1,3 = pesado: pés abertos e tronco para trás.
    pub peso: f32,
}

impl Default for Ator {
    fn default() -> Self {
        Ator { fase: 0.0, cansaco: 0.0, velho: 0.0, peso: 1.0 }
    }
}

/// O que vai preso ao osso `Item`: pegada na origem, cabo em +Y, fio (ou bico) em +Z.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ferramenta {
    Nenhuma,
    Machado,
    Serrote,
    Regador,
    Enxada,
    Concha,
    Martelo,
    Agulha,
    Luneta,
    Espada,
    Arco,
    Cajado,
}

/// Uma linha da tabela de gestos. Tempos em quadros de 1/12 s.
struct Ficha {
    quadros: f32,
    repete: bool,
    passo: f32,
    batida: Option<f32>,
    ferramenta: Ferramenta,
    /// A `fase` adianta o ciclo: quem anda ou festeja em bando não fica igual ao vizinho.
    solto: bool,
    jeito: fn(&Instante) -> Jeito,
    /// A versão de quatro patas. Quem não tem uma própria fica parado ou, se anda, anda.
    bicho: fn(&Instante) -> Jeito,
}

/// Gesto que repete, sem batida, sem ferramenta e que começa sempre do começo.
const fn volta(quadros: f32, jeito: fn(&Instante) -> Jeito) -> Ficha {
    Ficha { quadros, repete: true, passo: 0.0, batida: None, ferramenta: Ferramenta::Nenhuma, solto: false, jeito, bicho: bicho::parado }
}
/// Gesto que acontece uma vez e segura a última pose.
const fn uma_vez(quadros: f32, jeito: fn(&Instante) -> Jeito) -> Ficha {
    Ficha { repete: false, ..volta(quadros, jeito) }
}

impl Ficha {
    const fn bate(self, quadro: f32) -> Ficha {
        Ficha { batida: Some(quadro), ..self }
    }
    const fn com(self, ferramenta: Ferramenta) -> Ficha {
        Ficha { ferramenta, ..self }
    }
    const fn anda(self, passo: f32) -> Ficha {
        Ficha { passo, bicho: bicho::andar, ..self }
    }
    const fn solto(self) -> Ficha {
        Ficha { solto: true, ..self }
    }
    const fn bicho(self, bicho: fn(&Instante) -> Jeito) -> Ficha {
        Ficha { bicho, ..self }
    }
}

const fn ficha(g: Gesto) -> Ficha {
    use Ferramenta::*;
    match g {
        Gesto::Parado => volta(96.0, vida::parado),
        Gesto::Andar => volta(8.0, marcha::andar).anda(marcha::ANDAR).bate(1.0).solto(),
        Gesto::Correr => volta(6.0, marcha::correr).anda(marcha::CORRER).bate(1.0).solto().bicho(bicho::trotar),
        Gesto::Fugir => volta(6.0, marcha::fugir).anda(marcha::CORRER).bate(1.0).solto().bicho(bicho::trotar),
        Gesto::Carregar => volta(8.0, marcha::carregar).anda(marcha::CARREGAR).bate(1.0).solto(),
        Gesto::Descarregar => uma_vez(13.0, servico::descarregar).bate(9.0),
        Gesto::Furtivo => volta(12.0, marcha::furtivo).anda(marcha::FURTIVO).bate(1.0).solto(),
        Gesto::Escalar => volta(4.0, marcha::escalar).bate(1.0),
        Gesto::Pular => uma_vez(14.0, marcha::pular).bate(marcha::POUSA),
        Gesto::Rolar => uma_vez(10.0, luta::rolar).anda(luta::ROLAR).bate(3.0).bicho(bicho::trotar),
        Gesto::Nadar => volta(16.0, marcha::nadar).anda(marcha::NADAR).bate(2.0).solto(),
        Gesto::Boiar => volta(24.0, marcha::boiar).solto(),
        Gesto::Pilotar => volta(48.0, vida::pilotar).solto(),
        Gesto::Cortar => volta(18.0, servico::cortar).bate(13.0).com(Machado),
        Gesto::Serrar => volta(12.0, servico::serrar).bate(1.0).com(Serrote),
        Gesto::Regar => volta(36.0, servico::regar).com(Regador),
        Gesto::Cavucar => volta(16.0, servico::cavucar).bate(1.0),
        Gesto::Colher => volta(24.0, servico::colher).bate(9.0),
        Gesto::Mexer => volta(24.0, servico::mexer).com(Concha),
        Gesto::Rezar => volta(48.0, servico::rezar),
        Gesto::Costurar => volta(24.0, servico::costurar).bate(3.0).com(Agulha),
        Gesto::Construir => volta(9.0, servico::construir).bate(5.0).com(Martelo),
        Gesto::Vigiar => volta(72.0, servico::vigiar).com(Luneta),
        Gesto::Atirar => uma_vez(15.0, servico::atirar).bate(11.0),
        Gesto::Puxar => volta(16.0, servico::puxar).bate(8.0),
        Gesto::Interagir => uma_vez(11.0, servico::interagir).bate(5.0),
        Gesto::Golpear => volta(10.0, luta::golpear).bate(5.0).com(Espada).bicho(bicho::atacar),
        Gesto::Estocar => volta(10.0, luta::estocar).bate(5.0).com(Espada).bicho(bicho::atacar),
        Gesto::Bloquear => uma_vez(12.0, luta::bloquear).bate(6.0).com(Espada),
        Gesto::Disparar => volta(20.0, luta::disparar).bate(13.0).com(Arco),
        Gesto::Conjurar => volta(18.0, luta::conjurar).bate(11.0).com(Cajado),
        Gesto::Ferido => uma_vez(8.0, luta::ferido).bate(1.0).bicho(bicho::ferido),
        Gesto::Morrer => uma_vez(20.0, luta::morrer).bate(12.0).bicho(bicho::morrer),
        Gesto::Bocejar => uma_vez(16.8, sono::bocejar).bate(5.0),
        Gesto::Deitar => uma_vez(14.4, sono::deitar).bate(6.0).bicho(bicho::deitar),
        Gesto::Dormir => volta(42.0, sono::dormir).bate(4.0).bicho(bicho::dormir),
        Gesto::DormirSentado => volta(72.0, sono::dormir_sentado).bate(50.0).bicho(bicho::dormir),
        Gesto::DormirEmPe => volta(48.0, sono::dormir_em_pe).bate(18.0).com(Enxada).bicho(bicho::dormir),
        Gesto::Espreguicar => uma_vez(24.0, sono::espreguicar).bate(18.0),
        Gesto::Acordar => uma_vez(7.2, sono::acordar).bate(5.0).bicho(bicho::acordar),
        Gesto::Fingir => volta(12.0, servico::fingir).com(Martelo),
        Gesto::Espiar => volta(48.0, vida::espiar),
        Gesto::Conversar => volta(48.0, vida::conversar),
        Gesto::Admirar => volta(48.0, vida::admirar),
        Gesto::Birra => volta(48.0, vida::birra).bate(40.0),
        Gesto::Pendurado => volta(16.0, vida::pendurado),
        Gesto::Voar => volta(6.0, vida::voar).solto(),
        Gesto::Tombo => uma_vez(10.8, vida::tombo).bate(1.0).bicho(bicho::ferido),
        Gesto::Levantar => uma_vez(18.0, vida::levantar).bate(10.0),
        Gesto::Comemorar => volta(9.0, vida::comemorar).bate(6.0).solto(),
        Gesto::Assustado => uma_vez(10.0, vida::assustado).bate(1.0).bicho(bicho::ferido),
        Gesto::Tremer => volta(12.0, vida::tremer).solto(),
        Gesto::Esconder => volta(48.0, vida::esconder),
        Gesto::Comer => volta(24.0, vida::comer).bate(10.0).com(Concha).bicho(bicho::comer),
        Gesto::Sentar => volta(36.0, vida::sentar).solto(),
        Gesto::Dancar => volta(48.0, vida::dancar).bate(6.0).solto(),
        Gesto::Acenar => volta(12.0, vida::acenar).solto(),
        Gesto::Despedir => uma_vez(60.0, sono::despedir).bicho(bicho::morrer),
        Gesto::Tchau => uma_vez(24.0, vida::tchau),
    }
}

/// Segundo de `Descarregar` em que a carga sai das mãos.
pub const SOLTA: f32 = servico::SOLTA / QPS;
/// Segundo de `Pular` em que os pés saem do chão. Eles voltam na batida.
pub const DECOLA: f32 = marcha::DECOLA / QPS;
/// Velocidade de `Escalar`, em u/s: dois degraus por volta.
pub const SUBIDA: f32 = marcha::DEGRAUS * QPS / 4.0;

/// u que a cambalhota já andou, `t` segundos depois de começar: sai e chega devagar.
pub fn rolado(t: f32) -> f32 {
    passo(Gesto::Rolar) * ritmo::sobe(t, 0.0, duracao(Gesto::Rolar))
}

/// Segundos de uma volta, ou da ação inteira.
pub fn duracao(g: Gesto) -> f32 {
    ficha(g).quadros / QPS
}
/// Repete, ou acontece uma vez e segura a última pose.
pub fn repete(g: Gesto) -> bool {
    ficha(g).repete
}
/// u andados por volta, para o pé não escorregar: mostre a pose de `andado / passo(g) * duracao(g)`. 0 em
/// quem não anda. Com 12 poses por segundo, o passo se lê até umas `3 * passo(g)` u/s, quatro poses por
/// volta; mais depressa que isso vira borrão.
pub fn passo(g: Gesto) -> f32 {
    ficha(g).passo
}
/// Em que segundo da volta o machado bate, a flecha sai, o pé pousa. Quem anda pousa o outro pé meia
/// volta depois; quem dança bate a cada 0,5 s. Para saber se bateu neste quadro, use [`bateu`].
pub fn batida(g: Gesto) -> Option<f32> {
    ficha(g).batida.map(|q| q / QPS)
}
/// Passou uma batida entre os segundos `antes` e `agora` do gesto? Já conta a `fase` de quem faz em bando e
/// os dois pés de quem anda.
pub fn bateu(g: Gesto, a: &Ator, antes: f32, agora: f32) -> bool {
    let (f, Some(b)) = (ficha(g), batida(g)) else { return false };
    if !f.repete {
        return antes < b && agora >= b;
    }
    let meia = if f.passo > 0.0 { 0.5 } else { 1.0 } * f.quadros / QPS;
    let volta = |t: f32| ((t + adianta(&f, a.fase) - b) / meia).floor();
    volta(agora) > volta(antes)
}
pub fn ferramenta(g: Gesto) -> Ferramenta {
    ficha(g).ferramenta
}

/// A pose do gesto `g`, `t` segundos depois de começar, no corpo de medidas `rep`.
pub fn pose(g: Gesto, t: f32, rep: &Repouso, a: &Ator) -> Pose {
    jeito(g, t, rep, a).montar(rep)
}

/// Segundos que a fase adianta o ciclo. Anda de quadro em quadro: as poses-chave continuam caindo no passo do jogo.
fn adianta(f: &Ficha, fase: f32) -> f32 {
    if f.solto { (fase.rem_euclid(1.0) * f.quadros).floor() / QPS } else { 0.0 }
}

fn jeito(g: Gesto, t: f32, rep: &Repouso, a: &Ator) -> Jeito {
    let f = ficha(g);
    let a = Ator { fase: a.fase.rem_euclid(1.0), cansaco: a.cansaco.clamp(0.0, 1.0), velho: a.velho.clamp(0.0, 1.0), peso: a.peso.clamp(0.5, 2.0) };
    let t = t.max(0.0) + adianta(&f, a.fase);
    let voltas = if f.repete { t * QPS / f.quadros } else { 0.0 };
    let porte = corpo::Porte::de(rep);
    let c = Instante { q: if f.repete { voltas.fract() * f.quadros } else { (t * QPS).min(f.quadros) }, fim: f.quadros, volta: voltas as u32, a, perna: porte.perna, tronco: porte.tronco, largo: porte.ombro, braco: porte.braco, altura: porte.altura, desce: porte.desce(), passo: f.passo };
    let mut j = if de_quatro(rep) { (f.bicho)(&c) } else { (f.jeito)(&c).postura(&a) };
    if f.repete {
        let k = ritmo::pisca(t, f.quadros / QPS, a.fase);
        j.olho = j.olho.map(|o| o.max(k));
    }
    j
}
