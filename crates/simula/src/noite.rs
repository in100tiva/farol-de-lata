//! O que muda de uma noite para outra, quem aparece no mar e as peças da bancada. São as tabelas de docs/desenho.md.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tipo {
    Pesqueiro,
    Cargueiro,
    Espelho,
    Lancha,
    /// Não é barco. Pousada na água parece um; acordada, voa para a lâmpada.
    Mariposa,
}
impl Tipo {
    /// u por segundo.
    pub fn anda(self) -> f32 {
        match self {
            Tipo::Lancha => 2.0,
            Tipo::Cargueiro => 0.85,
            _ => 1.0,
        }
    }
    /// Graus por segundo.
    pub fn vira(self) -> f32 {
        if self == Tipo::Cargueiro { 24.0 } else { 40.0 }
    }
    /// Que parte da memória da noite este barco tem.
    pub fn memoria(self) -> f32 {
        if self == Tipo::Lancha { 0.5 } else { 1.0 }
    }
    /// Segundos entre a corda e a primeira curva.
    pub fn demora(self) -> f32 {
        if self == Tipo::Cargueiro { 3.0 } else { 0.0 }
    }
    pub fn raio(self) -> f32 {
        if self == Tipo::Cargueiro { 1.1 } else { 0.6 }
    }
    /// Do meio do casco até a proa, em u, como no modelo. A popa fica à mesma distância.
    pub fn meio(self) -> f32 {
        match self {
            Tipo::Cargueiro => 3.75,
            Tipo::Lancha => 1.15,
            Tipo::Mariposa => 0.5,
            _ => 1.5,
        }
    }
    pub fn lanternas(self) -> u32 {
        if self == Tipo::Cargueiro { 3 } else { 1 }
    }
    /// Quanto antes de bater o sino toca.
    pub fn sino(self) -> f32 {
        if self == Tipo::Cargueiro { 6.0 } else { 3.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Noite {
    /// 0 = mar manso, 1 = temporal, 2 = nevoeiro.
    pub lua: usize,
    pub dura: f32,
    pub barcos: u32,
    /// Quantos barcos no mar ao mesmo tempo. As mariposas vêm por fora.
    pub juntos: usize,
    pub mariposas: u32,
    pub cargueiros: u32,
    pub espelhos: u32,
    pub lanchas: u32,
    pub ondas: u32,
    /// Em que parte da noite o raio troca as pedras de lugar.
    pub raios: &'static [f32],
    pub pedras: usize,
    /// Pedra grande faz sombra no facho.
    pub sombra: bool,
    /// Segundos em que um barco lembra da luz.
    pub corda: f32,
    /// Graus por segundo com que o vento vira quem está sem corda.
    pub vento: f32,
    /// Até onde o facho chega, que é onde o mar acaba e os barcos aparecem.
    pub alcance: f32,
}

/// Oito noites por lua, três luas: mar manso, temporal e nevoeiro.
pub const LUA: usize = 8;
pub const NOITES: usize = 3 * LUA;

pub fn noite(n: usize) -> Noite {
    let (lua, k) = ((n / LUA).min(2), n % LUA);
    // Na primeira lua cada noite traz uma coisa nova; nas outras tudo já é conhecido e vem misturado.
    let tem = |estreia: usize| lua > 0 || k >= estreia;
    let de = |estreia: usize, quantos: [u32; 3]| if tem(estreia) { quantos[lua] } else { 0 };
    let j = k as u32;
    Noite {
        lua,
        dura: [[85.0, 130.0, 155.0, 190.0, 200.0, 215.0, 240.0, 270.0], [110.0, 150.0, 180.0, 210.0, 225.0, 240.0, 260.0, 290.0]][lua.min(1)][k],
        barcos: [[4, 8, 11, 15, 18, 21, 24, 28], [18, 21, 24, 27, 29, 32, 34, 38], [19, 23, 26, 30, 32, 35, 38, 42]][lua][k],
        juntos: if lua == 0 { [3, 3, 4, 4, 5, 5, 5, 5][k] } else { 5 + lua + k / 3 },
        mariposas: de(1, [2 + j / 4, 3 + j / 4, 4 + j / 3]),
        cargueiros: de(4, [2, 2, 3]),
        espelhos: de(5, [2, 2, 2]),
        lanchas: de(6, [2, 3, 4]),
        ondas: de(2, [2, 4, 3]),
        raios: if tem(3) { &[0.40, 0.75] } else { &[] },
        pedras: [[6, 7, 8, 9, 10, 11, 11, 12], [11, 11, 12, 12, 13, 13, 14, 14], [12, 12, 13, 13, 14, 14, 15, 15]][lua][k],
        sombra: tem(5),
        corda: [8.0, 7.0, 5.5][lua],
        vento: [14.0, 24.0, 16.0][lua],
        alcance: [30.0, 30.0, 23.0][lua],
    }
}

/// Peças da bancada. Todas trabalham sozinhas: nenhuma pede tecla nova. Três níveis cada.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Peca {
    Lente,
    Rolamento,
    Pavio,
    Vidro,
    Boia,
    Bote,
}
impl Peca {
    pub const TODAS: [Peca; 6] = [Peca::Lente, Peca::Rolamento, Peca::Pavio, Peca::Vidro, Peca::Boia, Peca::Bote];
    pub const NIVEIS: u8 = 3;
    /// Lanternas da parede para subir do nível `nivel` ao seguinte.
    pub fn custa(self, nivel: u8) -> u32 {
        [6, 6, 8, 7, 9, 10][self as usize] * [2, 5, 10][nivel.min(2) as usize] / 2
    }
}
