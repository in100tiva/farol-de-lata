//! A identidade do som de Farol de Lata, e as músicas que a contam. Som novo, seja nota ou pancada, sai daqui.
//!
//! **Quem toca.** Cinco, e mais ninguém: a caixinha de música, que canta em toda peça; o baixo de corda, que é o mar; o
//! tambor de lata; a catraca que dá corda em tudo; e um acordeão pequeno, só de manhã. De noite o apito é dos barcos, o
//! sino é das pedras e a catraca é de quem acertou: a música da noite nunca usa esses três, para o ouvido poder confiar
//! neles.
//!
//! **Escala.** Lá menor harmônica, e tudo no mesmo tom, músicas e efeitos. O sol sustenido mora embaixo do si da
//! assinatura: é dele o frio na barriga.
//!
//! **Assinatura.** Lá, dó, si, mi. Inteira no título; de longe na noite; uma nota por compasso no perigo; em maior, de
//! manhã; correndo, com a última uma oitava acima, na vitória; sem corda, parando antes da última, na derrota.
//!
//! **Balanço.** Seis por oito de barco: o compasso vai e volta como o casco na água. Dois tempos, três colcheias em cada.
//!
//! Escrito em mi menor, soa em lá menor: `TOM` semitons acima.
use crate::Musica;
use crate::instrumentos::Inst::*;
use crate::partitura::Peca;

/// A assinatura do jogo, nas notas em que soa: lá, dó, si, mi.
pub const ASSINATURA: [f32; 4] = [69.0, 72.0, 71.0, 76.0];

/// Semitons acima do escrito. Um só para o jogo inteiro: nenhuma troca de música briga com a outra, nem com um efeito.
const TOM: f32 = 5.0;

pub fn peca(m: Musica) -> Peca {
    match m {
        Musica::Titulo => titulo(),
        Musica::Manha => manha(),
        _ => noite(m),
    }
}

/// A caixinha inteira, sozinha. No fim a corda acaba antes da última nota; alguém dá corda, e ela recomeça.
fn titulo() -> Peca {
    let mut p = Peca::nova("Farol de Lata", 2.0, 54.0, TOM, 2.0);
    p.sala(1.5).canal(Caixinha, 0.0, 0.0, 0.30).canal(Catraca, -10.0, 0.15, 0.20);
    let tema = "E5/-/G5 F#5/-/- | B5/-/- -/A5/G5 | A5/-/G5 E5/-/- | F#5/-/E5 D#5/-/- | E5/-/G5 F#5/-/- | B5/-/- C6/-/B5 | A5/-/G5 F#5/-/D#5 | E5/-/- -/-/.";
    let embalo = "E4/B4/G4 D#4/A4/F#4 | E4/B4/G4 E4/G4/B4 | C4/A4/E4 C4/E4/A4 | D#4/B4/A4 F#4/A4/B4 | E4/B4/G4 D#4/A4/F#4 | E4/B4/G4 C4/G4/E4 | C4/A4/E4 D#4/A4/F#4 | E4/B4/G4 E4/-/-";
    let volta = "Em B7 | Em | Am | B7 | Em B7 | Em C | Am B7 | Em";

    p.parte("Em | B7 Em | Em | Em");
    p.toca(Caixinha, 0.8, "E5 G5 | F#5 B5 | - - | . .");
    p.toca(Caixinha, 0.4, ". . | . . | E4/B4/G4 B4/G4/B4 | E4/B4/G4 B4/-/-");

    p.parte(volta);
    p.toca(Caixinha, 0.85, tema);
    p.toca(Caixinha, 0.42, embalo);

    p.parte(volta);
    p.toca(Caixinha, 0.85, "E5/-/G5 F#5/-/- | B5/-/E6 B5/A5/G5 | C6/-/B5 A5/-/E5 | F#5/-/A5 B5/-/- | E5/-/G5 F#5/-/B5 | E6/-/D6 C6/-/G5 | A5/-/C6 B5/-/D#5 | E5/-/- ./B5?/E6?");
    p.toca(Caixinha, 0.45, embalo);

    // Clareia: vai para o maior e os dentes graves descansam.
    p.parte("G | D | C | G | Am | Em | F#m7b5 | B7");
    p.toca(Caixinha, 0.8, "B4/-/D5 G5/-/- | F#5/-/G5 A5/-/- | G5/-/E5 C6/-/- | B5/-/A5 G5/-/- | A5/-/B5 C6/-/E6 | B5/-/G5 E5/-/- | F#5/-/A5 C6/-/B5 | A5/-/F#5 D#5/-/-");
    p.toca(Caixinha, 0.36, "D4/-/B4 G4/-/- | D4/-/A4 F#4/-/- | C4/-/G4 E4/-/- | D4/-/B4 G4/-/- | C4/-/A4 E4/-/- | E4/-/B4 G4/-/- | C4/-/A4 F#4/-/- | D#4/-/A4 B4/-/-");

    p.parte(volta);
    p.toca(Caixinha, 0.9, tema);
    p.dupla(Caixinha, 0.45, -2, tema);
    p.toca(Caixinha, 0.5, embalo);

    let fim = p.aqui();
    p.andamento(fim, 1.0).andamento(fim + 4.0, 0.5).andamento(fim + 4.01, 1.0);
    p.parte("Em B7 | Em | C | B7 | B7");
    p.toca(Caixinha, 0.8, "E5/-/G5 F#5/-/- | B5/-/- -/-/- | E5 G5 | F#5 . | . .");
    p.toca(Caixinha, 0.4, "E4/B4/G4 D#4/A4/F#4 | E4/-/B4 G4/-/- | C4/-/- G4/-/- | D#4/-/- . | . .");
    p.toca(Catraca, 0.8, ". . | . . | . . | . . | x?/x?/x/x/x/x/x/x/./. x/x/x/x/x/x/x!/O!/./.");
    p
}

/// A noite em andares, todos do mesmo tamanho e na mesma agulha. O primeiro é quase nada: o baixo balança e a assinatura
/// passa de longe. Cada andar soma um músico ao de baixo. No perigo, o pente engasga no lá, o tambor galopa e a
/// assinatura vem a uma nota por compasso.
fn noite(m: Musica) -> Peca {
    let andar = [Musica::Noite, Musica::Noite2, Musica::Noite3, Musica::Noite4].iter().position(|n| *n == m);
    let (perigo, andar) = (andar.is_none(), andar.unwrap_or(0));
    let mut p = Peca::nova("Mar Preto", 2.0, 44.0, TOM, 2.5);
    p.sala(1.9).canal(Baixo, 0.0, 0.0, 0.12).canal(Caixinha, -5.0, 0.1, 0.55).canal(Lata, -6.0, -0.25, 0.35);

    // O texto de cada músico, em três partes de oito compassos.
    let acordes = ["Em | Em | Em B7 | Em | Am | C | F#m7b5 | B7", "C | G/B | Am6 | Em/G | F#m7b5 | B7 | Em B7 | Em", "Am | C | F#m7b5 | B7 | C | G/B | Am6 | B7"];
    let baixo = [
        "E2/-/- -/-/- | E2/-/- -/-/B1 | E2/-/- B1/-/- | E2/-/- -/-/G2 | A2/-/- -/-/E2 | C2/-/- -/-/G2 | F#2/-/- -/-/C2 | B1/-/- -/-/-",
        "C2/-/- -/-/- | B1/-/- -/-/D2 | A1/-/- -/-/E2 | G1/-/- -/-/B1 | F#1/-/- -/-/C2 | B1/-/- -/-/D#2 | E2/-/- B1/-/- | E2/-/- -/-/-",
        "A1/-/- -/-/E2 | C2/-/- -/-/G2 | F#2/-/- -/-/- | B1/-/- -/-/- | C2/-/- -/-/- | B1/-/- -/-/- | A1/-/- -/-/C2 | B1/-/- -/-/D#2",
    ];
    let longe = [
        ". . | . . | E5/-/G5 F#5/-/- | B5 - | . . | . . | . . | . ./B5?/.",
        ". . | . . | . . | . . | . . | . ./B5?/. | E4/-/G4 F#4/-/- | B4 -",
        ". . | . . | . . | . ./F#5?/. | . . | . . | . . | . ./D#5?/.",
    ];
    let embalo = [
        "E4/-/B4 G4/-/- | E4/-/B4 G4/-/- | E4/-/B4 D#4/-/A4 | E4/-/B4 G4/-/- | C4/-/A4 E4/-/- | C4/-/G4 E4/-/- | C4/-/A4 F#4/-/- | D#4/-/A4 F#4/-/-",
        "C4/-/G4 E4/-/- | D4/-/B4 G4/-/- | C4/-/F#4 E4/-/- | E4/-/B4 G4/-/- | C4/-/A4 F#4/-/- | D#4/-/A4 F#4/-/- | E4/-/B4 D#4/-/A4 | E4/-/B4 G4/-/-",
        "C4/-/A4 E4/-/- | C4/-/G4 E4/-/- | C4/-/A4 F#4/-/- | D#4/-/A4 F#4/-/- | C4/-/G4 E4/-/- | D4/-/B4 G4/-/- | C4/-/F#4 E4/-/- | D#4/-/A4 B4/-/-",
    ];
    let canto = [
        ". . | . . | . . | . . | E5/-/- C5/-/E5 | G5/-/- E5/-/G5 | F#5/-/- A5/-/C6 | B5/-/A5 F#5/-/-",
        "G5/-/- E5/-/- | D5/-/G5 B5/-/- | A5/-/F#5 E5/-/- | G5/-/- B4/-/- | E5/-/- C5/-/A4 | B4/-/- D#5/-/F#5 | . . | . .",
        "E5/-/A5 C6/-/- | C6/-/B5 G5/-/- | A5/-/G5 F#5/-/- | F#5/-/- D#5/-/- | E5/-/G5 E5/-/- | D5/-/- G5/-/- | F#5/-/E5 C5/-/- | B4/-/- -/-/-",
    ];
    let chama = [
        "E5+E4 - | G5+G4 - | . F#5+F#4 | B5+B4 - | E5+E4 - | G5+G4 - | F#5+F#4 - | B5+B4 -",
        "E5+E4 - | G5+G4 - | F#5+F#4 - | B5+B4 - | A5+A4 - | D#5+D#4 - | . . | . .",
        "E5+E4 - | G5+G4 - | F#5+F#4 - | B5+B4 - | E5+E4 - | G5+G4 - | F#5+F#4 - | B5+B4 -",
    ];
    let anda = [
        ". B2/-/. | . B2/-/. | . . | . B2/-/. | . E3/-/. | . G2/-/. | . E3/-/. | . F#2/-/.",
        ". G2/-/. | . G2/-/. | . C3/-/. | . E2/-/. | . E2/-/. | . F#2/-/. | . . | . B2/-/.",
        ". C3/-/. | . E3/-/. | . E3/-/. | . F#2/-/. | . G2/-/. | . G2/-/. | . F#2/-/. | . A2/-/.",
    ];
    for k in 0..3 {
        p.parte(acordes[k]);
        p.toca(Baixo, 0.8, baixo[k]);
        p.toca(Caixinha, 0.6, longe[k]);
        if andar >= 1 {
            p.toca(Caixinha, 0.45, embalo[k]);
        }
        if andar >= 2 {
            p.toca(Lata, 0.65, "o/./x? ./x?/. | o/./x? x?/./x?");
            p.toca(Baixo, 0.5, anda[k]);
        }
        if andar >= 3 {
            p.toca(Caixinha, 0.7, canto[k]);
        }
        if perigo {
            p.toca(Caixinha, 0.85, chama[k]);
            p.toca(Caixinha, 0.4, "./E5/E5 ./E5/E5");
            p.toca(Baixo, 0.55, "b'/./b'/b'/./b' b'/./b'/b'/./b'");
            p.toca(Lata, 0.8, "O/./x/x?/./x o/./x/x?/./x | O/./x/x?/./x o/./x/o/./x!");
        }
    }
    p
}

/// A manhã na bancada: a mesma assinatura agora sobre acordes maiores, com o tambor de lata e um acordeão pequeno.
fn manha() -> Peca {
    let mut p = Peca::nova("Lanternas", 2.0, 72.0, TOM, 0.0);
    p.sala(0.9).canal(Caixinha, -1.0, 0.1, 0.25).canal(Lata, -4.0, -0.35, 0.15).canal(Sanfona, -6.0, -0.2, 0.20).canal(Baixo, -1.0, 0.0, 0.05);
    let volta = "C | D | G | Em | C | D | B7 | Em";
    let embalo = "C4/-/G4 E4/-/G4 | D4/-/A4 F#4/-/A4 | D4/-/B4 G4/-/B4 | E4/-/B4 G4/-/B4 | C4/-/G4 E4/-/G4 | D4/-/A4 F#4/-/A4 | D#4/-/B4 A4/-/B4 | E4/-/B4 G4/-/-";

    p.parte(volta);
    p.toca(Caixinha, 0.85, "E5 G5 | F#5 - | B5/-/- -/-/D6 | B5/-/G5 E5/-/- | E5/-/F#5 G5/-/C6 | A5/-/- F#5/-/D5 | D#5/-/F#5 A5/-/B5 | G5/-/F#5 E5/-/-");
    p.toca(Caixinha, 0.38, embalo);
    p.toca(Lata, 0.55, ". . | . . | o/./x ./x?/x? | o/./x o/./x?");
    p.toca(Baixo, 0.7, "b/-/- f/-/-");

    // O acordeão toma a melodia, e a caixinha voa por cima.
    let sopra = "E4 G4 | F#4 - | B4/-/- -/-/D5 | B4/-/G4 E4/-/- | E4/-/F#4 G4/-/C5 | A4/-/- F#4/-/D4 | D#4/-/F#4 A4/-/B4 | G4/-/F#4 E4/-/-";
    p.parte(volta);
    p.toca(Sanfona, 0.8, sopra);
    p.dupla(Sanfona, 0.45, -2, sopra);
    p.toca(Caixinha, 0.6, "G5/-/E6 C6/-/G5 | A5/-/- D6/-/A5 | B5/-/G5 D6/-/- | E6/-/B5 G5/-/- | C6/-/- E6/-/- | D6/-/A5 F#5/-/- | F#5/-/A5 B5/-/D#6 | E6/-/- B5/-/-");
    p.toca(Lata, 0.75, "O/./x o/x?/x | O/./x o/x/x?");
    p.toca(Baixo, 0.85, "b/-/- f/-/b");

    // Respiro: o tambor quase para.
    p.parte("Am | G/B | F#m7b5 | B7");
    p.toca(Sanfona, 0.5, "1+2+3 -");
    p.toca(Caixinha, 0.75, "C6/-/A5 E5/-/- | B5/-/G5 D5/-/- | A5/-/F#5 C5/-/- | B4/-/D#5 F#5/-/A5");
    p.toca(Lata, 0.5, "o/./. ./x?/x? | o/./. . ");
    p.toca(Baixo, 0.7, "b - | b -/-/f");

    p.parte("C D | G | Am B7 | Em");
    let corre = "E5/-/G5 F#5/-/- | B5/-/- -/-/- | E5/-/G5 F#5/-/- | B5/E6/- -/-/.";
    p.toca(Caixinha, 0.9, corre);
    p.toca(Sanfona, 0.55, "1+2+3/-/- 1+2+3/-/- | 1+2+3/-/- -/1+2+3'/1+2+3' | 1+2+3/-/- 1+2+3/-/- | 1+2+3/-/- -/-/.");
    p.toca(Lata, 0.8, "O/./x o/x/x | O/./x o/x/x | O/./x o/x/x | O/./. x?/x?/x/x/x!/x!");
    p.toca(Baixo, 0.85, "b/-/- b/-/- | b/-/- f/-/b | b/-/- b/-/- | b/-/- -/-/.");
    p
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::base::{energia_ouvida, lufs};
    use crate::partitura::TAXA_MUSICA;

    /// Nota forte no acorde ou resolvendo por grau, alcance de cada instrumento, grave limpo, duração.
    #[test]
    fn toda_peca_esta_bem_escrita() {
        let erros: Vec<String> = Musica::TODOS.iter().flat_map(|&m| peca(m).conferir().into_iter().map(move |e| format!("{m:?}: {e}"))).collect();
        assert!(erros.is_empty(), "{erros:#?}");
        for &m in Musica::TODOS {
            let s = peca(m).duracao();
            assert!((30.0..=180.0).contains(&s), "{m:?} dura {s} s: menos cansa de tanto voltar, mais pesa na memória (8 MB por minuto)");
        }
    }

    /// Quatro notas seguidas de um mesmo músico, em qualquer oitava: é o que faz as peças serem um jogo só.
    #[test]
    fn a_assinatura_volta_em_toda_peca() {
        for &m in Musica::TODOS {
            let canta = |n: &[crate::partitura::Nota]| n.windows(4).any(|w| w.iter().zip(ASSINATURA).all(|(n, a)| (n.alt + TOM - a) % 12.0 == 0.0));
            assert!(peca(m).faixas.iter().any(|(_, n)| canta(n)), "{m:?} não canta a assinatura");
        }
    }

    /// Volume combinado, sem estourar, centrada no zero, e a volta ao começo não estala. Os andares da noite são baixos de
    /// propósito, e do mesmo tamanho, porque dividem a agulha.
    #[test]
    fn toda_musica_e_limpa_e_emenda() {
        let mut volta = None;
        for &m in Musica::TODOS {
            let s = crate::sintetizar_musica(m);
            if m.agulha() == Musica::Noite {
                assert_eq!(*volta.get_or_insert(s.len()), s.len(), "{m:?} sai da agulha da noite");
            }
            let mut energia = 0.0;
            for c in 0..2 {
                let x: Vec<f32> = s.iter().map(|q| q[c]).collect();
                let n = x.len();
                let pico = x.iter().fold(0.0f32, |p, v| p.max(v.abs()));
                assert!(x.iter().all(|v| v.is_finite()) && pico < 0.86, "{m:?}: pico {pico}");
                assert!((x.iter().sum::<f32>() / n as f32).abs() < 1e-3, "{m:?}: fora do centro");
                let salto = |i: usize| (x[(i + 1) % n] - x[i % n]).abs();
                assert!(salto(n - 1) <= (n - 8000..n - 1).chain(n..n + 8000).map(salto).fold(0.0, f32::max), "{m:?}: estala na emenda");
                let e = energia_ouvida(&x, 0.4, TAXA_MUSICA);
                assert!(e.windows(25).all(|w| w.iter().any(|v| *v > 1e-6)), "{m:?}: buraco no meio");
                energia += e.iter().sum::<f32>() / e.len() as f32;
            }
            let l = lufs(energia);
            // O silêncio entra nesta média, e a noite é quase toda silêncio.
            let calma = m.agulha() == Musica::Noite && m != Musica::Perigo;
            assert!(if calma { -27.0..-20.5 } else { -21.5..-18.5 }.contains(&l), "{m:?}: {l} LUFS");
        }
    }
}
