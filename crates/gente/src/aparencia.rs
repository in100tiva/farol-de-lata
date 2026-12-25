//! A ficha de um personagem: tudo que o faz diferente dos outros, e as medidas que saem disso.
use forja::esqueleto::Medidas;
use forja::prelude::*;

/// Material e cor de um pano.
pub type Tecido = (Mat, Vec3);

/// Robô não tem rosto nem roupa de gente; monstro tem chifre, presa, garra e só um saiote.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Especie {
    Gente,
    Robo,
    Monstro,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cara {
    Serena,
    Alegre,
    Brava,
    Aflita,
    Cansada,
}

/// `Rabo` e `Coque` balançam nos ossos do topo; `Trancas`, no do queixo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cabelo {
    Careca,
    Curto,
    Crespo,
    Chanel,
    Coque,
    Rabo,
    Trancas,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Barba {
    Nenhuma,
    Bigode,
    Curta,
    Longa,
}

/// Terceira camada de roupa, por cima da camisa e da calça.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cima {
    Nada,
    Colete,
    Avental,
    Casaco,
    /// Capa que cai pelas costas, no osso `Solto`.
    Capa,
    Armadura,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chapeu {
    Nada,
    Aba,
    Lenco,
    Capuz,
    Elmo,
}

/// A mesma ficha dá sempre a mesma malha.
#[derive(Clone, Copy, Debug)]
pub struct Aparencia {
    pub especie: Especie,
    /// Em anos: olho grande de criança, nariz e óculos de velho.
    pub idade: f32,
    /// Em u, e quantas cabeças cabem nela: 2,5 é brinquedo, 4 é criança, 7 é adulto de verdade.
    pub altura: f32,
    pub cabecas: f32,
    /// Largura dos ombros e grossura de braço e perna: 1 = o comum daquela altura.
    pub porte: f32,
    /// 0 = chapada, 1 = redonda.
    pub barriga: f32,
    pub pele: Vec3,
    pub cara: Cara,
    pub cabelo: Cabelo,
    pub barba: Barba,
    /// Cor do cabelo, da barba e da sobrancelha.
    pub pelo: Vec3,
    pub camisa: Tecido,
    pub calca: Tecido,
    /// Até onde desce a saia ou a túnica, no pano da calça: 0 = só calça, 1 = chão.
    pub saia: f32,
    pub cima: Cima,
    pub cima_pano: Tecido,
    pub chapeu: Chapeu,
    /// Cor de contraste: chapéu, cinto de pano, pluma, debrum.
    pub contra: Vec3,
    pub semente: u64,
}

impl Default for Aparencia {
    /// Adulto comum de camisa e calça. Mude só o que interessa: `Aparencia { idade: 70.0, ..Default::default() }`.
    fn default() -> Self {
        Aparencia {
            especie: Especie::Gente,
            idade: 30.0,
            altura: 1.0,
            cabecas: 5.0,
            porte: 1.0,
            barriga: 0.2,
            pele: PELES[1],
            cara: Cara::Serena,
            cabelo: Cabelo::Curto,
            barba: Barba::Nenhuma,
            pelo: FIOS[1],
            camisa: (Mat::Feltro, cor::hex(0xD9CBA8)),
            calca: (Mat::Jeans, cor::hex(0x5B5448)),
            saia: 0.0,
            cima: Cima::Nada,
            cima_pano: (Mat::Feltro, cor::hex(0x47706A)),
            chapeu: Chapeu::Nada,
            contra: cor::hex(0xB5542F),
            semente: 1,
        }
    }
}

const PELES: [Vec3; 7] = [cor::hex(0xF0C3A0), cor::hex(0xDDA27A), cor::hex(0xC98C66), cor::hex(0xB0764F), cor::hex(0x8C5A3C), cor::hex(0x6B432E), cor::hex(0x4E3226)];
const FIOS: [Vec3; 6] = [cor::hex(0x2A2020), cor::hex(0x523323), cor::hex(0x7A4A2A), cor::hex(0xA9552A), cor::hex(0xCF9C4E), cor::hex(0x3A2A30)];
const BRANCOS: [Vec3; 3] = [cor::hex(0xE8E2D6), cor::hex(0xCFC9BE), cor::hex(0xA8A299)];
/// Camisa, calça, camada de cima e contraste que ficam bem juntos.
const CONJUNTOS: [[Vec3; 4]; 8] = [
    [cor::hex(0xE2D3B0), cor::hex(0x5A4A3C), cor::hex(0x3E6A66), cor::hex(0xC8693A)],
    [cor::hex(0xC97B4A), cor::hex(0x3F5468), cor::hex(0x6B4A34), cor::hex(0xE0BE6A)],
    [cor::hex(0x8FA9A6), cor::hex(0x6E4A3A), cor::hex(0x9C3F3A), cor::hex(0xE6D6B4)],
    [cor::hex(0xD8B25A), cor::hex(0x4A4E63), cor::hex(0x57704A), cor::hex(0x9A4336)],
    [cor::hex(0xEDE3CF), cor::hex(0x8A3E34), cor::hex(0x35506E), cor::hex(0xD9A43C)],
    [cor::hex(0x6F8F5E), cor::hex(0x66503E), cor::hex(0xD9C49A), cor::hex(0x8A3F52)],
    [cor::hex(0xB9C4CC), cor::hex(0x39424F), cor::hex(0x7B4660), cor::hex(0xD98F4A)],
    [cor::hex(0xA8524A), cor::hex(0x55473E), cor::hex(0xC9A25A), cor::hex(0x3F6E72)],
];

impl Aparencia {
    /// Uma pessoa comum, de qualquer idade. Cada semente dá sempre a mesma.
    pub fn sortear(semente: u64) -> Aparencia {
        let mut d = Dado::novo(semente);
        let (fase, de_saia) = (d.f(), d.chance(0.4));
        let (idade, cabecas, altura) = match fase {
            f if f < 0.16 => (d.entre(6.0, 12.0), d.entre(3.3, 3.9), d.entre(0.62, 0.78)),
            f if f < 0.34 => (d.entre(66.0, 84.0), d.entre(4.3, 4.9), d.entre(0.88, 0.97)),
            _ => (d.entre(18.0, 55.0), d.entre(4.6, 5.5), d.entre(0.93, 1.08)),
        };
        let (crianca, velho) = (idade < 14.0, idade > 60.0);
        use {Barba::*, Cabelo::*};
        let cabelo = *d.escolhe(match (de_saia, velho) {
            (true, false) => &[Chanel, Rabo, Trancas, Coque, Crespo],
            (true, true) => &[Coque, Coque, Chanel],
            (false, false) => &[Curto, Curto, Crespo, Rabo],
            (false, true) => &[Careca, Careca, Curto],
        });
        let barba = if de_saia || crianca { Nenhuma } else { *d.escolhe(if velho { &[Longa, Curta, Bigode] } else { &[Nenhuma, Nenhuma, Bigode, Curta] }) };
        let [camisa, calca, cima, contra] = d.escolhe(&CONJUNTOS).map(|c| c * d.entre(0.92, 1.06));
        let chapeu = if d.chance(0.35) { *d.escolhe(if de_saia { &[Chapeu::Lenco, Chapeu::Aba] } else { &[Chapeu::Aba] }) } else { Chapeu::Nada };
        Aparencia {
            especie: Especie::Gente,
            idade,
            altura,
            cabecas,
            porte: d.entre(0.88, 1.16),
            barriga: d.f().powi(2) * if velho { 1.0 } else { 0.8 },
            pele: cor::variar(*d.escolhe(&PELES), &mut d, 0.05),
            cara: *d.escolhe(&[Cara::Serena, Cara::Serena, Cara::Alegre, Cara::Alegre, Cara::Brava, Cara::Aflita, Cara::Cansada]),
            cabelo,
            barba,
            pelo: cor::variar(*d.escolhe(if velho { &BRANCOS[..] } else { &FIOS[..] }), &mut d, 0.06),
            camisa: (*d.escolhe(&[Mat::Linho, Mat::Trico, Mat::Feltro]), camisa),
            calca: (*d.escolhe(&[Mat::Jeans, Mat::Linho, Mat::Feltro]), calca),
            saia: if !de_saia { 0.0 } else if crianca { 0.5 } else { d.entre(0.55, 0.85) },
            cima: *d.escolhe(&[Cima::Nada, Cima::Colete, Cima::Avental, Cima::Casaco]),
            cima_pano: (*d.escolhe(&[Mat::Feltro, Mat::Linho, Mat::Couro]), cima),
            chapeu,
            contra,
            semente,
        }
    }

    /// O que `gestos::Ator` pede em `velho` (de 0 a 1) e em `peso`.
    pub fn velho(&self) -> f32 {
        degrau(55.0, 75.0, self.idade)
    }
    pub fn peso(&self) -> f32 {
        0.62 + 0.42 * self.barriga
    }
    /// Meia largura do crânio, em alturas de cabeça: quanto mais cabeças de altura, mais estreito.
    pub(crate) fn largo(&self) -> f32 {
        if self.especie == Especie::Robo { 0.52 } else { mistura(0.50, 0.415, ((self.cabecas - 3.0) / 3.0).clamp(0.0, 1.0)) }
    }

    pub fn medidas(&self) -> Medidas {
        let m = Medidas::de_cabecas(self.cabecas, self.altura);
        let (h, l) = (m.cabeca, m.ombro * self.porte);
        // O olho encosta na frente do crânio: a mesma elipse de `rosto::cabeca`.
        let olho = match self.especie {
            Especie::Gente => vec3(0.42 * self.largo(), 0.47, 0.438),
            Especie::Robo => vec3(0.21, 0.56, 0.52),
            Especie::Monstro => vec3(0.165, 0.50, 0.50),
        };
        // Corrente do alto da cabeça: antena, ponta do capuz, pluma, rabo de cavalo ou topete.
        let topo = match (self.especie, self.chapeu, self.cabelo) {
            (Especie::Robo, ..) => vec3(0.0, 0.85, 0.0),
            (Especie::Monstro, ..) => vec3(0.0, 0.10, -0.75),
            (_, Chapeu::Capuz, _) => vec3(0.0, -0.10, -1.05),
            (_, Chapeu::Elmo, _) => vec3(0.0, 0.05, -1.10),
            (_, _, Cabelo::Rabo) => vec3(0.0, -0.95, -0.80),
            _ => vec3(0.0, 0.40, -0.12),
        };
        // A mão grande carrega o gesto de longe; o pé acompanha a altura mais do que a largura.
        let pe = 0.0448 * (0.35 * self.altura + 0.6 * l / 0.175);
        // Capa, chave de corda e juba saem das costas; o resto (cachecol, crachá, colar), do peito.
        let atras = self.cima == Cima::Capa || self.especie != Especie::Gente;
        Medidas {
            ombro: l,
            quadril: m.quadril * self.porte.max(0.95),
            braco: m.braco * if self.especie == Especie::Monstro { 1.24 } else { 1.0 },
            pe,
            olho: olho * h,
            topo: topo * h,
            solto: if atras { vec3(0.0, -0.10 * m.tronco, -0.75 * l) } else { m.solto },
            ..m
        }
    }
}
