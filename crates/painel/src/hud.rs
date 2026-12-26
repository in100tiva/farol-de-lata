//! A tela durante a noite: nada, a não ser a manivela quando a lâmpada apaga e o aviso do que deu errado no disco. Tudo no
//! pé da tela, porque em cima o olho procura barco.
use crate::estilo::*;
use crate::gravura::rebite;
use crate::pecas::*;
use crate::{Painel, Vista};
use simula::mundo::MANIVELA;
use std::f32::consts::TAU;
use tela::*;

/// Avisos na tela ao mesmo tempo, e segundos que cada um leva para entrar e para sair.
const AVISOS: usize = 3;
const ENTRA: f32 = 0.18;
const SAI: f32 = 0.25;
const LARGO: f32 = 400.0;
/// Lampadinhas em volta da manivela. Doze seriam as horas de um relógio.
const LUZES: usize = 10;

pub struct Aviso {
    texto: String,
    /// 0 = comum, 1 = notícia boa, 2 = perigo.
    tom: usize,
    t: f32,
}

/// Segundos na tela: o bastante para ler duas vezes com calma.
fn leitura(s: &str) -> f32 {
    2.2 + s.chars().count() as f32 * 0.055
}

impl Painel {
    /// Põe um aviso na fila. `tom`: 0 comum, 1 notícia boa, 2 perigo, que passa na frente dos que ainda não apareceram.
    pub fn avisar(&mut self, texto: &str, tom: usize) {
        if !self.avisos.iter().any(|a| a.texto == texto) {
            let onde = if tom == 2 { self.avisos.len().min(AVISOS - 1) } else { self.avisos.len() };
            self.avisos.insert(onde, Aviso { texto: texto.into(), tom, t: 0.0 });
        }
    }
    /// Há um aviso com este trecho na fila? É como o robô confere que se avisou.
    pub fn avisa(&self, trecho: &str) -> bool {
        self.avisos.iter().any(|a| a.texto.contains(trecho))
    }

    /// `fora` de 0 a 1 tira tudo da tela atrás de um painel grande.
    pub(crate) fn hud(&mut self, t: &mut Tela, v: &Vista, fora: f32) {
        t.grupo(1.0, vec2(-440.0 * fora, 0.0), |t| self.pintar_avisos(t));
        let falta = v.m.manivela / MANIVELA;
        if falta > 0.0 && v.m.fim.is_none() {
            t.grupo(1.0 - fora, Vec2::ZERO, |t| {
                recado(t, "A lâmpada apagou. Mexa o mouse sem parar para dar manivela.", 1.0);
                // Encostada na placa: as duas são uma coisa só.
                manivela(t, vec2(t.w * 0.5, t.h - 130.0), 1.0 - falta);
            });
        }
    }

    /// Flâmulas de lata preta que saem da beira da tela, a mais antiga no pé.
    fn pintar_avisos(&mut self, t: &mut Tela) {
        let dt = if self.parado() { 0.0 } else { t.dt };
        let mut y = t.h - 100.0;
        for (k, q) in self.avisos.iter_mut().take(AVISOS).enumerate() {
            // Só o mais antigo gasta o tempo de leitura; os outros entram e esperam a vez.
            if k == 0 || q.t < ENTRA {
                q.t += dt;
            }
            let (entra, some) = ((q.t / ENTRA).min(1.0), ((leitura(&q.texto) - q.t) / SAI).clamp(0.0, 1.0));
            let l = corpo(20.0, GIZ);
            let linhas = t.quebrar(&l, &q.texto, LARGO - 88.0);
            let alto = 28.0 + linhas.len() as f32 * 26.0;
            // O rabo de andorinha do outro lado fica para fora da tela.
            let r = ret(-30.0, y - alto, LARGO + 50.0, alto);
            t.grupo(entra * some, vec2(-40.0 * (1.0 - entra), 0.0), |t| {
                chapinha(t, r, Forma::Fita(16.0), 0.0);
                sinal(t, vec2(44.0, r.meio().y), q.tom);
                for (k, s) in linhas.iter().enumerate() {
                    t.texto(vec2(78.0, r.y + 33.0 + k as f32 * 26.0), &l, s);
                }
            });
            // Quem sai encolhe, e os de cima descem para o lugar dele sem pular.
            y -= (r.h + 10.0) * some;
        }
        self.avisos.retain(|q| q.t < leitura(&q.texto));
    }
}

/// O tom do aviso pela forma, não só pela cor: rebite é recado, lâmpada acesa é notícia boa e triângulo é perigo.
fn sinal(t: &mut Tela, c: Vec2, tom: usize) {
    match tom {
        0 => rebite(t, c, 22.0),
        1 => {
            t.halo(c, 34.0, alfa(ACESO, 0.5));
            t.pano(Ret::em_volta(c, 24.0, 24.0), &lata(ACESO).com(Forma::Redondo, 0.0));
        }
        _ => {
            t.pano(Ret::em_volta(c, 40.0, 36.0), &Pano { bisel: 3.0, ..lata(VERMELHA) }.com(Forma::Ponta(6.0), 2.0));
            t.texto(c + vec2(0.0, 13.0), &titulo(27.0, TINTA).meio(), "!");
        }
    }
}

/// A manivela, que gira com o trabalho feito, e as lampadinhas na beira, que enchem de baixo para cima pelos dois lados. Com a
/// mão parada, uma seta mostra o gesto. `f` de 0 a 1.
fn manivela(t: &mut Tela, c: Vec2, f: f32) {
    chapinha(t, Ret::em_volta(c, 118.0, 118.0), Forma::Redondo, 0.0);
    for k in 0..LUZES {
        let (par, lado) = ((k / 2) as f32, if k % 2 == 0 { -1.0 } else { 1.0 });
        let p = c + Vec2::from_angle(TAU * (0.25 + lado * (par + 0.5) / LUZES as f32)) * 50.0;
        let acesa = (f * LUZES as f32 * 0.5 - par).clamp(0.0, 1.0);
        t.halo(p, 12.0 * acesa, alfa(ACESO, 0.55 * acesa));
        t.pano(Ret::em_volta(p, 7.0, 7.0), &Pano { bisel: 1.5, sombra: 0.0, ..lata(misto(TINTA2, ACESO, acesa)) }.com(Forma::Redondo, 0.0));
    }
    let giro = f * 2.5 * TAU;

    // Entra devagar e sai depressa: entre dois tremores do mouse ela não pisca.
    let parada = t.mola(id("manivela"), f, 0.0) == f;
    t.soltar_mola(id("manivela"), f);
    let seta = t.mola(id("gesto"), f32::from(u8::from(parada)), if parada { 5.0 } else { 24.0 });
    let na_volta = |a: f32| (c + Vec2::from_angle(giro + a) * 33.0, giro + a + TAU * 0.25);
    for k in 0..6 {
        let (p, giro) = na_volta(0.62 + 0.24 * k as f32);
        t.tinta(Ret::em_volta(p, 8.6, 4.0), &Tinta { giro, ..Tinta::nova(alfa(GIZ, seta)) });
    }
    let (p, giro_da_ponta) = na_volta(2.10);
    t.tinta(Ret::em_volta(p, 17.0, 15.0), &Tinta { giro: giro_da_ponta + TAU * 0.25, ..Tinta::nova(alfa(GIZ, seta)).com(Forma::Ponta(1.0), 0.0) });

    let braco = Vec2::from_angle(giro) * 34.0;
    t.pano(Ret::em_volta(c + braco * 0.5, 44.0, 11.0), &Pano { giro, ..latao(Forma::Caixa, 5.5) });
    rebite(t, c, 13.0);
    t.pano(Ret::em_volta(c + braco, 18.0, 18.0), &lata(VERMELHA).com(Forma::Redondo, 0.0));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn perigo_fura_a_fila_de_quem_ainda_nao_apareceu() {
        let mut p = Painel::default();
        for (s, tom) in [("a", 0), ("b", 1), ("c", 0), ("d", 0), ("1", 2), ("a", 0)] {
            p.avisar(s, tom);
        }
        assert_eq!(p.avisos.iter().map(|a| a.texto.as_str()).collect::<String>(), "ab1cd");
    }
}
