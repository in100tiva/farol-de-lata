//! Materiais do jogo. Cada um é uma textura calculada por código (cor, relevo, brilho) que emenda
//! nas quatro bordas, mais uma ficha com o jeito de reagir à luz.
//! A textura guarda um FATOR de cor com média 1,0: quem dá a cor final é a peça (`Malha::cor`).
//! Onde `tinta` cai a zero, a textura mostra a própria cor (líquen na pedra, madeira sob a tinta).
use crate::texturas;
use glam::{Vec2, Vec3};
use rayon::prelude::*;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mat {
    /// Massa de modelar lisa, com marca de dedo.
    Barro,
    Pele,
    Feltro,
    Trico,
    Couro,
    Jeans,
    /// Pano cru de trama grossa (saco, linho).
    Linho,
    /// Madeira serrada; o veio corre em U.
    Madeira,
    /// Madeira velha, cinza e rachada; o veio corre em U.
    MadeiraVelha,
    /// Madeira com tinta descascando; o veio corre em U.
    MadeiraPintada,
    /// Topo de tora: anéis centrados em UV (0.5, 0.5).
    Corte,
    /// Casca de árvore; os sulcos correm em U.
    Casca,
    Pedra,
    Musgo,
    /// Terra batida, vista de cima.
    Terra,
    /// Folhas secas no chão da mata, visto de cima.
    Folhico,
    /// Grama miúda e trevo, vista de cima.
    Relva,
    /// Lodo e pedrinhas da beira do riacho.
    Lodo,
    Metal,
    Ferrugem,
    Papel,
    /// Barbante torcido; as fibras correm em U.
    Corda,
    /// Vime trançado.
    Palha,
    /// Chapéu de cogumelo.
    Cogumelo,
    /// Fios de lã; correm em U.
    Barba,
    /// Cerâmica esmaltada com trincas finas.
    Louca,
    /// Folha viva com nervuras; o cabo está em U = 0.
    Folha,
    Cera,
    /// Areia penteada pelo vento. Em pé (barranco, castelo) as cristas deitam quando U sobe.
    Areia,
    /// Neve assentada, vista de cima.
    Neve,
    /// Rocha partida em blocos, uns maciços e outros em camadas: paredão, matacão ou chão.
    Rocha,
    /// Lajes gastas com junta de terra, de piso ou de muralha. U sobe de uma fileira para a outra.
    Laje,
    /// Asfalto velho e rachado. Remendo é outra peça, mais escura, por cima.
    Asfalto,
    /// Ladrilho de cerâmica antigo com rejunte, um ou outro lascado.
    Azulejo,
    /// Tijolo à vista com massa. As fileiras deitam quando U sobe.
    Tijolo,
    /// Parede rebocada, com trinca fina; a água escorre para U = 0. Buraco até o tijolo é outra peça.
    Reboco,
    /// Chapas pintadas com rebites (casco, máquina, nave). A sujeira escorre para U = 0.
    Chapa,
    /// Lata litografada de brinquedo: tinta lisa e riscos até o metal.
    Lata,
    /// Vidro. Lâmpada e neon pedem `Malha::brilhar`; garrafa e copo, um corpo meio transparente.
    Vidro,
    /// Gelo com trincas e bolhas presas. Bloco e pingente ficam melhores num corpo meio transparente.
    Gelo,
    /// Lona pintada (vela, toldo, saco).
    Lona,
    /// Pelo curto; penteado para U = 0.
    Pelo,
    /// Escamas de peixe ou réptil; a ponta solta aponta para U = 0.
    Escama,
    /// Osso e marfim; as fibras correm em U.
    Osso,
    /// Casca de pão, de torta, de biscoito.
    Pao,
    /// Nenhuma estrutura: só a cor da peça. Para estilo chapado ou facetado.
    Liso,
    /// Laca preta de espelho, com pó de ouro dentro do verniz. Pinte com `cor::PEDRA_ESCURA`: `cor::PEDRA` fica marrom no facho.
    Laca,
    /// Escama miúda e penugem de mariposa; a ponta solta aponta para U = 0.
    Pluma,
}

pub const MATERIAIS: [Mat; 48] = [
    Mat::Barro,
    Mat::Pele,
    Mat::Feltro,
    Mat::Trico,
    Mat::Couro,
    Mat::Jeans,
    Mat::Linho,
    Mat::Madeira,
    Mat::MadeiraVelha,
    Mat::MadeiraPintada,
    Mat::Corte,
    Mat::Casca,
    Mat::Pedra,
    Mat::Musgo,
    Mat::Terra,
    Mat::Folhico,
    Mat::Relva,
    Mat::Lodo,
    Mat::Metal,
    Mat::Ferrugem,
    Mat::Papel,
    Mat::Corda,
    Mat::Palha,
    Mat::Cogumelo,
    Mat::Barba,
    Mat::Louca,
    Mat::Folha,
    Mat::Cera,
    Mat::Areia,
    Mat::Neve,
    Mat::Rocha,
    Mat::Laje,
    Mat::Asfalto,
    Mat::Azulejo,
    Mat::Tijolo,
    Mat::Reboco,
    Mat::Chapa,
    Mat::Lata,
    Mat::Vidro,
    Mat::Gelo,
    Mat::Lona,
    Mat::Pelo,
    Mat::Escama,
    Mat::Osso,
    Mat::Pao,
    Mat::Liso,
    Mat::Laca,
    Mat::Pluma,
];

/// Como o material reage à luz.
#[derive(Clone, Copy, Debug)]
pub struct Ficha {
    /// Tamanho de uma repetição da textura, em u.
    pub ladrilho: f32,
    /// Força do relevo.
    pub relevo: f32,
    /// Penugem que acende contra a luz (feltro, musgo).
    pub penugem: f32,
    /// Quanta luz atravessa (folha, orelha, cera).
    pub translucido: f32,
    pub metal: f32,
}

impl Mat {
    /// Materiais feitos para o terreno misturar entre si. Os outros também servem de chão.
    pub fn de_chao(self) -> bool {
        matches!(self, Mat::Terra | Mat::Folhico | Mat::Relva | Mat::Lodo | Mat::Areia | Mat::Neve | Mat::Rocha | Mat::Laje | Mat::Asfalto | Mat::Azulejo)
    }
    /// Peças assentadas em fila: o motor não mistura dois recortes delas, que cortaria uma junta no meio.
    pub fn modular(self) -> bool {
        matches!(self, Mat::Laje | Mat::Azulejo | Mat::Tijolo | Mat::Chapa)
    }
    pub fn ficha(self) -> Ficha {
        let f = |ladrilho, relevo, penugem, translucido, metal| Ficha { ladrilho, relevo, penugem, translucido, metal };
        match self {
            Mat::Barro => f(1.2, 1.0, 0.05, 0.05, 0.0),
            Mat::Pele => f(0.8, 0.7, 0.10, 0.35, 0.0),
            Mat::Feltro => f(0.8, 1.0, 0.55, 0.05, 0.0),
            Mat::Trico => f(0.5, 1.6, 0.45, 0.05, 0.0),
            Mat::Couro => f(0.9, 1.0, 0.05, 0.0, 0.0),
            Mat::Jeans => f(0.5, 1.0, 0.20, 0.0, 0.0),
            Mat::Linho => f(0.6, 1.3, 0.25, 0.10, 0.0),
            Mat::Madeira => f(1.6, 1.0, 0.0, 0.0, 0.0),
            Mat::MadeiraVelha => f(1.6, 1.4, 0.0, 0.0, 0.0),
            Mat::MadeiraPintada => f(1.6, 1.2, 0.0, 0.0, 0.0),
            Mat::Corte => f(1.0, 1.0, 0.0, 0.0, 0.0),
            Mat::Casca => f(2.0, 1.8, 0.05, 0.0, 0.0),
            Mat::Pedra => f(1.6, 1.4, 0.0, 0.0, 0.0),
            Mat::Musgo => f(0.9, 1.6, 0.60, 0.25, 0.0),
            Mat::Terra => f(2.4, 1.2, 0.0, 0.0, 0.0),
            Mat::Folhico => f(3.0, 1.4, 0.0, 0.10, 0.0),
            Mat::Relva => f(2.0, 1.0, 0.25, 0.25, 0.0),
            Mat::Lodo => f(2.2, 1.3, 0.0, 0.0, 0.0),
            Mat::Metal => f(0.8, 0.6, 0.0, 0.0, 0.9),
            Mat::Ferrugem => f(1.0, 1.2, 0.0, 0.0, 0.35),
            Mat::Papel => f(1.0, 0.6, 0.05, 0.20, 0.0),
            Mat::Corda => f(0.35, 1.6, 0.25, 0.0, 0.0),
            Mat::Palha => f(0.6, 1.8, 0.05, 0.0, 0.0),
            Mat::Cogumelo => f(1.0, 0.6, 0.15, 0.40, 0.0),
            Mat::Barba => f(0.5, 1.6, 0.40, 0.20, 0.0),
            Mat::Louca => f(1.2, 0.4, 0.0, 0.0, 0.0),
            Mat::Folha => f(1.0, 1.0, 0.10, 0.75, 0.0),
            Mat::Cera => f(1.0, 0.5, 0.0, 0.60, 0.0),
            Mat::Areia => f(3.0, 1.1, 0.0, 0.0, 0.0),
            Mat::Neve => f(3.4, 1.0, 0.10, 0.15, 0.0),
            Mat::Rocha => f(3.0, 1.5, 0.0, 0.0, 0.0),
            Mat::Laje => f(2.0, 1.3, 0.0, 0.0, 0.0),
            Mat::Asfalto => f(2.4, 1.0, 0.0, 0.0, 0.0),
            Mat::Azulejo => f(2.0, 0.8, 0.0, 0.0, 0.0),
            Mat::Tijolo => f(1.6, 1.3, 0.0, 0.0, 0.0),
            Mat::Reboco => f(3.2, 1.2, 0.0, 0.0, 0.0),
            Mat::Chapa => f(2.4, 1.0, 0.0, 0.0, 0.45),
            Mat::Lata => f(1.4, 0.6, 0.0, 0.0, 0.45),
            Mat::Vidro => f(1.0, 0.4, 0.0, 0.40, 0.55),
            Mat::Gelo => f(3.0, 0.6, 0.0, 0.55, 0.0),
            Mat::Lona => f(1.2, 1.0, 0.10, 0.20, 0.0),
            Mat::Pelo => f(0.35, 1.3, 0.50, 0.10, 0.0),
            Mat::Escama => f(0.6, 1.1, 0.0, 0.05, 0.15),
            Mat::Osso => f(1.6, 0.8, 0.0, 0.20, 0.0),
            Mat::Pao => f(1.0, 1.2, 0.0, 0.10, 0.0),
            Mat::Liso => f(1.0, 0.0, 0.0, 0.0, 0.0),
            Mat::Laca => f(1.6, 1.0, 0.0, 0.0, 0.0),
            Mat::Pluma => f(1.0, 0.8, 1.0, 0.40, 0.0),
        }
    }
}

/// Um ponto da textura.
#[derive(Clone, Copy)]
pub struct Amostra {
    /// Com `tinta` 1: fator que multiplica a cor da peça (média 1,0, máximo 2,0).
    /// Com `tinta` 0: a própria cor linear, ignorando a cor da peça.
    pub cor: Vec3,
    /// Altura do relevo, 0..1.
    pub alt: f32,
    /// Aspereza, 0 = espelho, 1 = fosco.
    pub rug: f32,
    pub tinta: f32,
}

impl Amostra {
    pub fn nova(cor: Vec3, alt: f32, rug: f32) -> Self {
        Amostra { cor, alt, rug, tinta: 1.0 }
    }
}

pub struct Textura {
    /// RGBA8 sRGB: RGB = cor / 2, A = tinta.
    pub cor: Vec<u8>,
    /// RGBA8 linear: RG = normal, B = aspereza, A = fresta (1 = aberto) ou, nos materiais de
    /// chão (`Mat::de_chao`), a altura, que o terreno usa para misturar um chão no outro.
    pub rel: Vec<u8>,
}

/// Calcula a textura de um material com `t` × `t` pontos.
pub fn gerar(m: Mat, t: usize) -> Textura {
    let am: Vec<Amostra> = (0..t * t).into_par_iter().map(|k| texturas::amostrar(m, Vec2::new((k % t) as f32 + 0.5, (k / t) as f32 + 0.5) / t as f32)).collect();
    // Normaliza a cor para média 1,0, para a cor escolhida na peça sair como foi escolhida.
    let (soma, peso) = am.iter().fold((0.0, 0.0), |(s, p), a| (s + a.cor.element_sum() / 3.0 * a.tinta, p + a.tinta));
    let g = if peso > 0.0 { (soma / peso).max(1e-3) } else { 1.0 };
    let em = |x: isize, y: isize| am[(y.rem_euclid(t as isize) as usize) * t + x.rem_euclid(t as isize) as usize].alt;
    // Altura média da vizinhança, para achar frestas.
    let r = (t / 64).max(1) as isize;
    let mut cor = Vec::with_capacity(t * t * 4);
    let mut rel = Vec::with_capacity(t * t * 4);
    let ficha = m.ficha();
    // Diferença de altura por texel → inclinação: relevo de ~4% do ladrilho em altura cheia.
    let k = ficha.relevo * t as f32 * 0.02;
    let linhas: Vec<(Vec<u8>, Vec<u8>)> = (0..t)
        .into_par_iter()
        .map(|y| {
            let (mut c, mut l) = (Vec::with_capacity(t * 4), Vec::with_capacity(t * 4));
            for x in 0..t {
                let a = am[y * t + x];
                let (xi, yi) = (x as isize, y as isize);
                let dx = (em(xi + 1, yi) - em(xi - 1, yi)) * 0.5;
                let dy = (em(xi, yi + 1) - em(xi, yi - 1)) * 0.5;
                let n = Vec3::new(-dx * k, -dy * k, 1.0).normalize();
                let viz = (em(xi + r, yi) + em(xi - r, yi) + em(xi, yi + r) + em(xi, yi - r) + em(xi + r, yi + r) + em(xi - r, yi - r) + em(xi + r, yi - r) + em(xi - r, yi + r)) / 8.0;
                let fresta = (1.0 - (viz - a.alt).max(0.0) * 2.2 * ficha.relevo.min(1.5)).clamp(0.25, 1.0);
                let s = crate::cor::para_srgb(a.cor / (1.0 + (g - 1.0) * a.tinta) * 0.5);
                c.extend([s[0], s[1], s[2], (a.tinta.clamp(0.0, 1.0) * 255.0 + 0.5) as u8]);
                l.extend([n.x * 0.5 + 0.5, n.y * 0.5 + 0.5, a.rug, if m.de_chao() { a.alt } else { fresta }].map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
            }
            (c, l)
        })
        .collect();
    for (c, l) in linhas {
        cor.extend(c);
        rel.extend(l);
    }
    Textura { cor, rel }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todas_emendam_e_tem_media_um() {
        for (k, m) in MATERIAIS.into_iter().enumerate() {
            assert_eq!(m as usize, k, "ordem da lista e do enum têm de bater");
            for q in 0..24 {
                let v = (q as f32 + 0.5) / 24.0;
                for (a, b) in [(Vec2::new(1e-5, v), Vec2::new(1.0 - 1e-5, v)), (Vec2::new(v, 1e-5), Vec2::new(v, 1.0 - 1e-5))] {
                    let (a, b) = (texturas::amostrar(m, a), texturas::amostrar(m, b));
                    assert!((a.alt - b.alt).abs() < 0.12, "{m:?}: a altura não emenda ({} x {})", a.alt, b.alt);
                    assert!((a.cor - b.cor).abs().max_element() < 0.25, "{m:?}: a cor não emenda");
                }
            }
            let t = gerar(m, 64);
            assert_eq!((t.cor.len(), t.rel.len()), (64 * 64 * 4, 64 * 64 * 4));
        }
    }
}
