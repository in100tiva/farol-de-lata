//! Jogadores automáticos. O atento e o descuidado medem a dificuldade; os três preguiçosos provam que não há
//! jogada que dispense jogar. No modo `--robo`, é daqui que sai para onde o mouse de mentira aponta.
//!
//! Eles só sabem o que quem joga sabe: pedra que a luz ainda não mostrou não existe até o sino tocar.
use crate::mar::{Pedra, a_frente};
use crate::mundo::{ENXERGA, Mundo};
use crate::noite::Tipo;
use crate::{graus, rumo, volta};
use forja::ruido::Dado;
use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jeito {
    Atento,
    /// Pensa devagar, mira torto, esquece as pedras e demora a desconfiar.
    Descuidado,
    /// Luz parada em um lado só.
    Parado,
    /// Luz rodando na velocidade que mais rende sem olhar.
    Girando,
    /// Não acende.
    Apagado,
}
impl Jeito {
    pub const TODOS: [Jeito; 5] = [Jeito::Atento, Jeito::Descuidado, Jeito::Parado, Jeito::Girando, Jeito::Apagado];
    /// Joga sem olhar.
    pub fn preguica(self) -> bool {
        !matches!(self, Jeito::Atento | Jeito::Descuidado)
    }
}

pub struct Robo {
    pub jeito: Jeito,
    espera: f32,
    alvo: Option<u32>,
    dado: Dado,
}
impl Default for Robo {
    fn default() -> Self {
        Robo::novo(Jeito::Atento, 7)
    }
}

impl Robo {
    pub fn novo(jeito: Jeito, semente: u64) -> Self {
        Robo { jeito, espera: 0.0, alvo: None, dado: Dado::novo(semente ^ 0xb0b0) }
    }

    pub fn passo(&mut self, m: &mut Mundo, dt: f32) {
        m.apagada = self.jeito == Jeito::Apagado;
        m.rodar_manivela(dt);
        match self.jeito {
            Jeito::Apagado | Jeito::Parado => {}
            Jeito::Girando => m.quer = m.giro + m.largura() / m.pavio() * 0.98 * dt,
            Jeito::Atento | Jeito::Descuidado => m.quer = self.mira(m, dt).unwrap_or(m.quer),
        }
    }

    /// Para onde a mão vai agora, em graus, já com o tremor dela. `None` = ainda não pensou de novo, ou nada mudou.
    pub fn mira(&mut self, m: &Mundo, dt: f32) -> Option<f32> {
        self.espera -= dt;
        if self.espera > 0.0 {
            return None;
        }
        let atento = self.jeito == Jeito::Atento;
        self.espera = if atento { 0.22 } else { 0.45 };
        let p = self.escolher(m, atento)?;
        Some(graus(p) + self.dado.mm(if atento { 2.0 } else { 5.0 }))
    }

    /// Para onde a luz deve ir agora: o que tem mais pressa, descontando o tempo de girar até lá.
    fn escolher(&mut self, m: &Mundo, atento: bool) -> Option<Vec2> {
        // Quem está recebendo luz e ainda não pegou corda não se larga no meio, a não ser que seja mariposa.
        if let Some(b) = self.alvo.and_then(|id| m.barcos.iter().find(|b| b.id == id))
            && b.corda == 0.0
            && b.luz > 0.0
            && !(b.tipo == Tipo::Mariposa && b.luz > if atento { 0.35 } else { 0.9 })
        {
            return Some(b.p);
        }
        let conhece: Vec<Pedra> = m.pedras.iter().filter(|o| o.vista).copied().collect();
        let acordadas: Vec<f32> = m.barcos.iter().filter(|b| b.tipo == Tipo::Mariposa && b.corda > 0.0).map(|b| graus(b.p)).collect();
        let mut melhor: Option<(f32, u32, Vec2)> = None;
        // Ninguém acompanha tudo ao mesmo tempo: cinco coisas com atenção, três sem.
        let (n, folga) = (m.barcos.len(), if atento { 5 } else { 3 });
        let comeca = if n > folga { self.dado.indice(n) } else { 0 };
        for b in m.barcos.iter().cycle().skip(comeca).take(n.min(folga)) {
            // As duas luzes da mariposa têm a mesma cor: quem presta atenção percebe metade delas no escuro.
            let mariposa = b.tipo == Tipo::Mariposa;
            if mariposa && (b.visto || atento && b.id % 2 == 0) {
                continue;
            }
            let (d, anda, raio, meio) = (b.p.length(), b.tipo.anda(), b.tipo.raio(), b.tipo.meio());
            let chamado = b.corda > 0.0;
            let dir = if chamado { -b.p.normalize_or(Vec2::Y) } else { rumo(b.giro) };
            let pedra = a_frente(&conhece, b.p, dir, raio + 0.3, 7.0 + meio).filter(|(k, _)| conhece[*k].acesa < 0.8).map(|(k, s)| (k, (s - meio).max(0.0)));
            let (ouviu, lembra) = (atento || self.dado.chance(0.7), atento || self.dado.chance(0.5));
            let (onde, pressa) = match pedra {
                // Com o sino, um anel mostra a pedra.
                _ if b.sino && ouviu => (m.ameaca(b).map_or(b.p + rumo(b.giro) * (meio + 1.1), |o| o.p), 0.2),
                Some((k, s)) if chamado && lembra => (conhece[k].p, (s / anda - 1.5).max(0.0)),
                // Chega sozinho antes de esquecer.
                _ if chamado && d / anda < b.corda => continue,
                _ if chamado => (b.p, b.corda),
                Some((_, s)) => (b.p, (s / anda - 2.0).max(0.0)),
                None => (b.p, if d > m.noite.alcance - 3.0 && rumo(b.giro).dot(b.p) > 0.0 { 0.0 } else { 3.0 }),
            };
            let gira = volta(graus(onde) - m.giro).abs();
            // Na hora da onda, vidro virado para outro lado.
            if atento && m.onda.is_some_and(|(lado, falta)| falta < 1.0 && volta(graus(onde) - lado).abs() < 55.0) {
                continue;
            }
            let chama = atento && acordadas.iter().any(|g| volta(graus(onde) - g).abs() < ENXERGA);
            let nota = pressa + gira / m.giro_max() * 1.5 + if chama { 4.0 } else { 0.0 };
            if melhor.is_none_or(|x| nota < x.0) {
                melhor = Some((nota, b.id, onde));
            }
        }
        self.alvo = melhor.map(|x| x.1);
        // Sem nada para fazer, vira para longe da onda ou da mariposa.
        let foge = m.onda.filter(|o| o.1 < 1.0).map(|o| o.0).or(acordadas.first().copied()).filter(|_| atento);
        melhor.map(|x| x.2).or(foge.map(|g| rumo(g + 180.0)))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mundo::Partida;

    /// A noite que abre o temporal, com uma peça de cada: o atento quase sempre ganha, o descuidado repete
    /// algumas, e quem joga sem olhar não ganha nunca.
    #[test]
    fn so_ganha_quem_joga() {
        let v = Jeito::TODOS.map(|jeito| {
            let ganhou = |s: &u64| {
                let (mut m, mut r) = (Mundo::novo(Partida { noite: 8, lanternas: 30, pecas: [1; 6], ..Partida::nova(*s) }), Robo::novo(jeito, *s));
                while m.fim.is_none() {
                    r.passo(&mut m, 1.0 / 60.0);
                    m.passar(1.0 / 60.0);
                }
                m.fim == Some(true)
            };
            (0..30).filter(ganhou).count()
        });
        assert!(v[0] >= 25 && (8..=26).contains(&v[1]) && v[2..] == [0; 3], "ganharam {v:?} de 30");
    }
}
