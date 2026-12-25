//! A cara da interface inteira: cores, letras e materiais. Para o jogo ter outro visual, mude só este arquivo.
//! Cada nome diz para que serve, não que cor é. O teste do fim recusa letra que não se lê no fundo dela.
use forja::material::Mat;
use tela::*;

/// Letra em fundo claro, que é também o preto da impressão; a segunda é para apoio.
pub const TINTA: Cor = cor(0x1E1B17, 1.0);
pub const TINTA2: Cor = cor(0x4A3F30, 1.0);
/// A tinta de carimbo: vermelho tão escuro que se lê no creme e na luz.
pub const CARIMBO: Cor = cor(0x6E271B, 1.0);
/// Letra em fundo escuro; a segunda é para apoio.
pub const GIZ: Cor = cor(0xFFF6DF, 1.0);
pub const GIZ2: Cor = cor(0xE4D6B4, 1.0);
/// O creme da tampa, a chapa dos botões comuns, a do que não tem volta, a etiqueta de papelão e o botão desligado.
pub const CLARO: Cor = cor(0xF2E3BF, 1.0);
pub const ESCURO: Cor = cor(0x234F75, 1.0);
pub const PERIGO: Cor = cor(0xB23320, 1.0);
pub const PAPELAO: Cor = cor(0xD8B47C, 1.0);
pub const DESLIGADO: Cor = cor(0xD9CCAC, 1.0);
/// O que enche, na régua e na chave.
pub const MEDIDA: Cor = cor(0xE8563F, 1.0);
/// O acento, que é sempre luz: a ação principal da tela, o facho e o que ele acende.
pub const ACESO: Cor = cor(0xFFA23C, 1.0);
/// As tintas da litografia, além do acento e do preto.
pub const VERMELHA: Cor = cor(0xE8563F, 1.0);
pub const AZUL: Cor = cor(0x2C5F8A, 1.0);
pub const MOSTARDA: Cor = cor(0xD9A02E, 1.0);
/// Lata de onde a tinta saiu, latão de rebite e trilho, o fio de metal na quina e o barbante.
pub const GASTA: Cor = cor(0x9C9585, 1.0);
pub const LATAO: Cor = cor(0xD0A24C, 1.0);
pub const QUINA: Cor = cor(0xF1EEE6, 1.0);
pub const BARBANTE: Cor = cor(0x9A7440, 1.0);
/// Escurece o mundo atrás de painel aberto, e o fundo da tela de carregar.
pub const VEU: Cor = cor(0x0C0C0C, 0.60);
pub const NOITE: Cor = cor(0x0C0C0C, 1.0);

/// Quanto a cor cai fora do traço preto, e a grossura dele.
pub const FORA: Vec2 = vec2(1.8, -1.4);
pub const TRACO: f32 = 2.4;

pub const fn titulo(tam: f32, c: Cor) -> Letra {
    Letra::nova(Fonte::Titulo, tam, c)
}
pub const fn corpo(tam: f32, c: Cor) -> Letra {
    Letra::nova(Fonte::Texto, tam, c)
}
pub const fn forte(tam: f32, c: Cor) -> Letra {
    Letra::nova(Fonte::Forte, tam, c)
}

/// Lata impressa de uma cor só, com a quina virada.
pub const fn lata(c: Cor) -> Pano {
    Pano { ladrilho: 520.0, trama: 0.55, relevo: 0.6, bisel: 5.0, raio: 6.0, sombra: 8.0, ..Pano::novo(c, Some(Mat::Lata)) }
}
/// A tampa: a dobra grossa em volta, com o fio de metal na quina, e o campo onde se imprime, creme ou já todo de noite.
pub const fn dobra() -> Pano {
    Pano { ladrilho: 1500.0, bisel: 11.0, raio: 22.0, sombra: 46.0, ..lata(AZUL) }.costurado(QUINA, 4.5, 0.0, 2.2)
}
pub const fn campo(c: Cor) -> Pano {
    // Com esta semente os riscos compridos da lata caem fora da tampa, e os outros, longe do que se lê e do amassado do canto.
    Pano { ladrilho: 1400.0, trama: 0.7, relevo: 0.8, bisel: 0.0, raio: 7.0, sombra: 0.0, semente: 82.292, ..lata(c) }.costurado(TINTA, 0.5, 0.0, 2.4)
}
/// Rebite, trilho e pino.
pub const fn latao(forma: Forma, raio: f32) -> Pano {
    Pano { ladrilho: 90.0, trama: 0.5, relevo: 0.4, bisel: 4.0, sombra: 5.0, ..Pano::novo(LATAO, Some(Mat::Metal)).com(forma, raio) }
}
/// Preto espelhado, para o que aparece de noite sem clarear o mar.
pub const fn laca() -> Pano {
    Pano { ladrilho: 420.0, trama: 0.0, relevo: 0.0, bisel: 0.0, sombra: 0.0, ..Pano::novo(NOITE, Some(Mat::Laca)) }
}

/// Que peso tem o botão: a ação principal da tela, uma só, que é uma placa apontando para a frente, ou para trás quando ela é
/// voltar; ação comum; ação que não tem volta; escolha em cima do creme; etiqueta de preço, presa por um barbante.
#[derive(Clone, Copy, PartialEq)]
pub enum Peso {
    Principal,
    Volta,
    Comum,
    Perigo,
    Claro,
    Etiqueta,
}
/// Material e cor da letra do botão.
pub const fn cara_de(peso: Peso, ligado: bool) -> (Pano, Cor) {
    let pano = match peso {
        Peso::Principal | Peso::Volta => lata(ACESO).com(Forma::Etiqueta(if matches!(peso, Peso::Volta) { 30.0 } else { -30.0 }, 0.0), 5.0).costurado(TINTA, 6.0, 0.0, 1.6),
        Peso::Comum => lata(ESCURO).costurado(GIZ2, 5.0, 0.0, 1.2),
        Peso::Perigo => lata(PERIGO).costurado(GIZ2, 5.0, 0.0, 1.2),
        Peso::Claro => lata(CLARO).costurado(TINTA2, 4.0, 0.0, 1.2),
        Peso::Etiqueta => Pano { ladrilho: 300.0, bisel: 1.5, ..Pano::novo(PAPELAO, Some(Mat::Papel)) }.com(Forma::Etiqueta(17.0, 5.0), 3.0).costurado(TINTA2, 4.5, 0.0, 1.2),
    };
    match peso {
        _ if !ligado => (Pano { cor: DESLIGADO, bisel: 0.0, sombra: 0.0, costura: Some((alfa_de(TINTA2, 0.55), 1.0, 0.0, 1.2)), ..pano }, TINTA2),
        Peso::Comum | Peso::Perigo => (pano, GIZ),
        _ => (pano, TINTA),
    }
}
const fn alfa_de(c: Cor, k: f32) -> Cor {
    [c[0], c[1], c[2], c[3] * k]
}

/// Contraste como manda a WCAG, de 1 a 21.
pub fn contraste(a: Cor, b: Cor) -> f32 {
    let clara = |c: Cor| {
        let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2]) + 0.05
    };
    let (a, b) = (clara(a), clara(b));
    a.max(b) / a.min(b)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toda_letra_se_le_no_fundo_dela() {
        // A WCAG pede 4,5; a folga é para as manchas do material.
        for (nome, letra, fundo) in [
            ("tinta", TINTA, CLARO),
            ("tinta2", TINTA2, CLARO),
            ("tinta no facho", TINTA, ACESO),
            ("tinta2 no facho", TINTA2, ACESO),
            ("carimbo no facho", CARIMBO, ACESO),
            ("giz", GIZ, ESCURO),
            ("giz na noite", GIZ2, TINTA),
            ("perigo", GIZ, PERIGO),
            ("etiqueta", TINTA, PAPELAO),
            ("desligado", TINTA2, DESLIGADO),
            ("carregando", GIZ2, NOITE),
        ] {
            assert!(contraste(letra, fundo) > 4.9, "{nome}: {:.2}", contraste(letra, fundo));
        }
    }
}
