//! As receitas dos sons curtos, com os pincéis de `tela`. Cada variante é o mesmo gesto feito de novo por outra mão. Os
//! que têm nota ficam na escala de `musicas`, lá menor, então muitos juntos viram música. Os da base, que este jogo ainda
//! não toca, seguem na pentatônica de sol.
// Um nome tirado da lista `Efeito` viraria aqui "qualquer efeito", e engoliria as receitas de baixo: que seja erro.
#![deny(unreachable_patterns, unused_variables)]
use crate::Efeito::{self, *};
use crate::base::*;
use crate::instrumentos::Inst;
use crate::musicas::ASSINATURA;
use crate::tela::{Tela, sino};
use crate::voz::*;
use std::f32::consts::TAU;

/// Sol, lá, si, ré, mi, a partir do sol acima do dó central.
const PENTA: [f32; 10] = [67.0, 69.0, 71.0, 74.0, 76.0, 79.0, 81.0, 83.0, 86.0, 88.0];

/// Quantas versões cada som tem: mais para o que se ouve toda hora.
pub fn variantes(e: Efeito) -> u32 {
    match e {
        Passo => 10,
        PassoPedra | PassoNeve | PassoAgua => 8,
        Corda | Toque | Conquista | Ronco | Machado | Martelo | Moita | Clicar | Passar | Golpe | Dano => 5,
        Sino | Bote | Asas | Manivela | Gira | Acende | Amanhece | Anoitece | Pronto | Alarme | Despedida | Festa | Vitoria | Derrota => 2,
        Apito | Chamado | Po | OndaPuxa | OndaBate | Raio | Bocejo | Espirro | Coruja | Fogueira | Moinho | Motor | PortaAbre | PortaFecha | Fuga | Roubo | Erro | Aviso | Cumprido | Assobio | Achou | AbrirPainel | FecharPainel | Relincho | Rugido | Trovao | Onda => 3,
        _ => 4,
    }
}

/// Sons com nota certa: quem toca não pode sortear a altura deles.
pub fn afinado(e: Efeito) -> bool {
    matches!(
        e,
        Corda | Apito | Chamado | Sino | Bote | Revela | Acende | AbrirPainel | FecharPainel | Aviso | Cumprido | Conquista | Amanhece | Anoitece | Assobio | Pronto | GanhaMadeira | GanhaComida | GanhaSucata | GanhaLuz | Roubo | Alarme | Chegada | Despedida | Festa | Achou | Moeda | Vitoria | Derrota | Feitico
    )
}

/// Cada barco apita sempre na sua nota: o `tom` de `Apito`, `Chamado` e `Despedida` para o barco `id`. São cinco notas da
/// escala da casa, e vizinhos de número ficam longe um do outro.
pub fn tom_do_barco(id: u32) -> f32 {
    hz([69.0, 76.0, 71.0, 81.0, 74.0][id as usize % 5]) / hz(APITO)
}
/// Nota em que os apitos são gravados.
const APITO: f32 = 74.0;

/// Os que nascem laço, para soar sem parar com `Som::manter`. A receita deles termina em `fecha`.
pub fn laco(e: Efeito) -> bool {
    matches!(e, Motor | Asas | Manivela | Gira)
}

/// Força do trecho mais alto, em LUFS. A música fica perto de -20.
fn volume(e: Efeito) -> f32 {
    match e {
        Passar => -36.0,
        Passo | PassoPedra | PassoNeve | PassoAgua | Gira => -33.0,
        Revela => -27.0,
        Raspa => -25.0,
        Corda | Chamado => -24.0,
        Sino => -22.0,
        Asas | Manivela => -21.0,
        Acende | Amanhece => -19.5,
        Po => -18.0,
        Batida | OndaBate => -17.0,
        Raio => -16.0,
        Clicar | AbrirPainel | FecharPainel | VirarPagina | Moita | Tilintar => -28.0,
        Fogueira | Coruja | Sapo | Moinho | Colher | PortaAbre | Pulo => -27.0,
        Serra | Cavar | Erro | PortaFecha | Pouso | Motor => -26.0,
        Ronco | Assobio | Largar | Barril | Estilingue | Resmungo | Onda => -24.5,
        Aviso | GanhaMadeira | GanhaComida | GanhaSucata | GanhaLuz | Bocejo | Moeda => -24.0,
        Festa | Pronto | Alarme | Susto | Derrota | Dano | Bloqueio | Relincho => -20.5,
        Vitoria | Rugido | Tiro | Trovao => -18.0,
        Explosao => -16.0,
        _ => -22.5,
    }
}

/// Um efeito em mono, 48 kHz. Qualquer variante vale; o jogo usa as primeiras `variantes(e)`.
pub fn sintetizar(e: Efeito, variante: u32) -> Vec<f32> {
    // A semente sai do nome: pôr, tirar ou mudar de lugar um som na lista não mexe nos outros.
    let semente = format!("{e:?}").bytes().fold(variante as u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3));
    let mut t = Tela { s: vec![], d: Dado::novo(semente) };
    desenhar(e, variante as usize, &mut t);
    let mut s = t.s;
    let mut grave = Polo::novo(30.0, TAXA);
    if laco(e) {
        // Uma volta antes, para o filtro chegar na emenda como vai sair dela.
        s.iter().for_each(|v| _ = grave.alta(*v));
    }
    s.iter_mut().for_each(|v| *v = grave.alta(*v));
    let e_max = energia_ouvida(&s, 0.08, TAXA).into_iter().fold(1e-9, f32::max);
    let pico = s.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    let g = (10f32.powf((volume(e) + 0.691) / 10.0) / e_max).sqrt().min(db(-6.6) / pico);
    s.iter_mut().for_each(|v| *v *= g);
    if laco(e) {
        // Começa onde a onda cruza o zero, para também servir tocado uma vez só.
        let zero = (1..4800).min_by(|&a, &b| (s[a].abs() + s[a - 1].abs()).total_cmp(&(s[b].abs() + s[b - 1].abs()))).unwrap();
        s.rotate_left(zero);
        return s;
    }
    // O rabo que ninguém ouve só ocupa memória.
    let fim = s.iter().rposition(|v| v.abs() > 0.0004).map_or(s.len(), |i| i + 1);
    s.truncate(fim);
    apagar(&mut s, 12.0, TAXA);
    s
}

fn desenhar(e: Efeito, v: usize, t: &mut Tela) {
    // Tamanho do objeto (ou da garganta) desta variante, bem espalhado entre elas.
    let k = mistura(0.9, 1.13, (v as f32 * 0.618 + t.d.f() * 0.1).fract());
    match e {
        // ---- O farol e o mar dele ----
        Corda => {
            // A chave dá um terço de volta: três dentes, cada um mais alto e mais junto, e o pente responde em lá menor.
            let notas = [[81.0, 84.0, 88.0], [76.0, 81.0, 84.0], [84.0, 86.0, 88.0], [81.0, 86.0, 88.0], [86.0, 88.0, 93.0]][v % 5];
            let passo = t.d.entre(0.056, 0.066);
            for (i, n) in notas.into_iter().enumerate() {
                let i = i as f32;
                let x = passo * i * (1.0 - 0.08 * i);
                t.dente(x, 1.0 + 0.16 * i, 0.9, 0.75 + 0.12 * i);
                t.pente(x + 0.004, n, 0.16 + 0.14 * i, 0.40 + 0.16 * i);
            }
        }
        Apito => {
            // Tu-tuuu: um barco de lata pedindo licença.
            let sopros: &[(f32, f32)] = [&[(0.0, 0.13), (0.19, 0.46)][..], &[(0.0, 0.52)], &[(0.0, 0.10), (0.15, 0.10), (0.30, 0.40)]][v % 3];
            for &(x, dur) in sopros {
                t.apito(x, dur, APITO, 1.0, |y| (0.0, 0.75 + 0.25 * sino(y)));
            }
        }
        Chamado => {
            // A corda acaba com o apito na boca: a nota cansa, treme e escorre para baixo, e a chave dá o último dente.
            let (antes, dur, cai) = [(0.0, 0.85, 2.6), (0.0, 1.05, 3.4), (0.17, 0.72, 2.2)][v % 3];
            if antes > 0.0 {
                t.apito(0.0, 0.12, APITO, 0.9, |_| (0.0, 1.0));
            }
            t.apito(antes, dur, APITO, 1.0, |y| (-cai * degrau(0.35, 1.0, y), (1.0 - 0.5 * degrau(0.4, 1.0, y)) * (1.0 - 0.3 * degrau(0.4, 0.8, y) * (1.0 + (TAU * 7.0 * y).sin()))));
            t.dente(antes + dur + 0.05, 0.8, 0.9, 0.4);
        }
        Sino => {
            // Sininho aflito: pares a meio-tom um do outro, cada vez mais juntos. Mora acima dos apitos, para não cobrir nenhum.
            let par = if v.is_multiple_of(2) { [88.0, 89.0] } else { [89.0, 88.0] };
            for i in 0..8 {
                let (x, f, g) = (0.40 * (i / 2) as f32 - 0.018 * ((i / 2) * (i / 2)) as f32 + 0.105 * (i % 2) as f32, hz(par[i % 2]), golpe(0.22, 0.3, &mut t.d, TAXA));
                let v = 0.7 + 0.04 * i as f32;
                t.ressoa(x, &g, &[(f, 0.28 * v, 0.30), (f * 1.19, 0.10 * v, 0.22), (f * 2.0, 0.34 * v, 0.34), (f * 2.74, 0.20 * v, 0.20), (f * 3.76, 0.12 * v, 0.12), (f * 5.4, 0.05 * v, 0.06)]);
            }
        }
        Batida => {
            // O casco vazio leva o tranco, a chapa amassa aos estalos, e a mola da corda salta fora: boi-oi-oing.
            t.bate(0.0, 2.2, &[(101.0 * k, 0.8, 0.12), (187.0 * k, 0.7, 0.10), (351.0 * k, 0.55, 0.10), (655.0 * k, 0.45, 0.14), (1090.0 * k, 0.35, 0.16), (1730.0 * k, 0.2, 0.10)]);
            t.sopra(0.0, 0.05, |x| (2100.0, 0.6, 0.7 * (-x / 0.008).exp()));
            let mut x = 0.025f32;
            for _ in 0..15 {
                let (f, v) = (480.0 * 6f32.powf(t.d.f()) * k, t.d.entre(0.3, 0.8) * (1.0 - x / 0.55).max(0.08));
                t.bate(x, 0.5, &[(f, 0.45 * v, 0.045), (f * 1.62, 0.32 * v, 0.035), (f * 2.71, 0.16 * v, 0.022), (f * 0.43, 0.30 * v, 0.040)]);
                x += 0.006 * 12f32.powf(t.d.f());
            }
            t.amassa(3.0);
            let (f, treme) = (t.d.entre(205.0, 255.0), t.d.entre(11.0, 14.0));
            for (n, v, cai) in [(1.0, 0.55, 0.26), (2.76, 0.18, 0.14), (5.4, 0.07, 0.08)] {
                t.canta(0.17, 0.85, |x| (f * n * (1.0 + 0.5 * degrau(0.0, 0.7, x)) * (1.0 + 0.2 * (-x / 0.35).exp() * (TAU * treme * x * (1.0 + 0.5 * x)).sin()), v * degrau(0.0, 0.004, x) * (-x / cai).exp()));
            }
        }
        Bote => {
            // Meio segundo depois da batida: o bote desce pela catraca, cai na água, e a gente dele responde com duas notas.
            for i in 0..9 {
                t.dente(0.45 + 0.042 * i as f32, 1.3 - 0.05 * i as f32, 0.4, 0.55);
            }
            t.sopra(0.84, 0.30, |x| (curva(&[(0.0, 2400.0), (0.06, 900.0), (0.3, 1700.0)], x), 0.6, 0.55 * degrau(0.0, 0.005, x) * (-x / 0.07).exp()));
            t.bate(0.84, 3.0, &[(142.0 * k, 0.4, 0.09), (655.0 * k, 0.18, 0.08)]);
            let (a, b) = [(76.0, 81.0), (72.0, 76.0)][v % 2];
            t.nota(1.04, Inst::Caixinha, a, 0.3, 0.7);
            t.nota(1.20, Inst::Caixinha, b, 0.3, 0.9);
        }
        Raspa => {
            // A chapa arrasta na pedra: gruda, solta, e grita fino.
            let dur = t.d.entre(0.22, 0.32);
            t.bate(0.0, 1.6, &[(150.0 * k, 0.4, 0.07), (351.0 * k, 0.3, 0.06)]);
            t.range(0.0, dur, |x| mistura(98.0, 62.0, x / dur) * k, &[(520.0 * k, 0.22, 0.030), (1190.0 * k, 0.30, 0.040), (2140.0 * k, 0.28, 0.035), (3480.0 * k, 0.12, 0.020)]);
            t.sopra(0.0, dur, |x| (2700.0 * k, 1.4, 0.10 * sino(x / dur)));
        }
        Revela => {
            // A cor acende na chapa: um dente fino do pente, e o estalinho da lata que esquenta.
            t.pente(0.0, [88.0, 93.0, 84.0, 86.0][v % 4], 0.5, 0.8);
            let (x, f) = (t.d.entre(0.05, 0.11), t.d.entre(1500.0, 2300.0));
            t.pingo(x, f, 0.25);
        }
        Asas => {
            // Pano grosso, grave, perto demais. Nenhuma batida cai na hora certa nem tem a força da outra.
            let (ritmo, n) = (5.6, 12);
            for i in 0..n {
                let (x, forca) = ((i as f32 + 0.1 + t.d.mm(0.08)) / ritmo, t.d.entre(0.7, 1.1));
                asa(t, x, k, forca);
            }
            t.fecha(n as f32 / ritmo);
        }
        Farfalho => {
            // As asas se descolam devagar, e o ar que elas empurram já chega no rosto.
            t.estronda(0.0, 0.35, |x| (mistura(300.0, 900.0, x / 0.35) * k, 0.5 * sino((x / 0.35).powf(0.5)).powi(2)));
            let mut x = 0.12;
            for i in 0..4 + v % 2 {
                asa(t, x, k, 0.6 + 0.12 * i as f32);
                x += t.d.entre(0.19, 0.25) * (1.0 - 0.07 * i as f32);
            }
            t.graos(0.0, 0.7, 16, (420.0, 1300.0), 0.16);
        }
        Po => {
            // O corpo mole bate no vidro, o vidro responde uma vez, e o pó escorre por cima da luz.
            t.bate(0.0, 7.0, &[(84.0 * k, 1.3, 0.16), (152.0 * k, 1.3, 0.12), (284.0 * k, 0.9, 0.09)]);
            t.estronda(0.0, 0.55, |x| (curva(&[(0.0, 1300.0), (0.12, 520.0), (0.55, 180.0)], x) * k, 1.0 * degrau(0.0, 0.010, x) * (-x / [0.10, 0.17, 0.13][v % 3]).exp()));
            t.bate(0.004, 1.0, &[(1245.0 * k, 0.12, 0.26), (3310.0 * k, 0.04, 0.16)]);
            t.sopra(0.10, 1.1, |x| (mistura(3200.0, 600.0, x / 1.1), 0.8, 0.07 * sino((x / 1.1).powf(0.6))));
            for x in [0.25, 0.43, 0.59] {
                asa(t, x, 0.9 * k, 0.45);
            }
        }
        Manivela => {
            // Ferro com dente: dezesseis na volta, um deles torto, e o eixo que reclama duas vezes.
            let (ritmo, n) = (11.0, 16);
            for i in 0..n {
                let (x, forca) = ((i as f32 + 0.1 + t.d.mm(0.05)) / ritmo, if i % 4 == 0 { 1.0 } else { 0.72 });
                t.dente(x, if i == 11 { 0.55 } else { 0.68 } * k, 1.5, forca);
                t.bate(x, 1.4, &[(182.0 * k, 0.45 * forca, 0.06), (373.0 * k, 0.35 * forca, 0.05), (790.0 * k, 0.2 * forca, 0.035)]);
            }
            for x in [0.32, 1.02] {
                t.range(x, 0.26, |y| mistura(120.0, 210.0, sino(y / 0.26)) * k, &[(910.0 * k, 0.14, 0.03), (1640.0 * k, 0.12, 0.025), (2750.0 * k, 0.05, 0.015)]);
            }
            t.fecha(n as f32 / ritmo);
            t.amassa(3.5);
        }
        Acende => {
            // A manivela pega: a trava cai, a chama enche o vidro, e a assinatura sai correndo.
            t.dente(0.0, 0.6, 2.0, 0.8);
            t.bate(0.0, 1.8, &[(147.0 * k, 0.5, 0.10), (318.0 * k, 0.4, 0.08), (655.0 * k, 0.2, 0.08)]);
            t.amassa(3.0);
            t.estronda(0.03, 0.75, |x| (curva(&[(0.0, 300.0), (0.14, 2200.0), (0.75, 420.0)], x), 1.1 * sino((x / 0.75).powf(0.4)).powi(2)));
            let passo = [0.085, 0.10][v % 2];
            for (i, n) in ASSINATURA.into_iter().enumerate() {
                t.nota(0.12 + passo * i as f32, Inst::Caixinha, n + 12.0, 0.3, 0.7 + 0.1 * i as f32);
            }
        }
        OndaPuxa => {
            // Um soluço de água avisa; o mar se recolhe com as pedrinhas correndo para trás, e o ronco engrossa até faltar ar.
            // No fim ele cala e prende o fôlego: é nesse vazio que o tapa cai.
            let dur = 2.7;
            t.estronda(0.0, 0.6, |x| (mistura(1900.0, 380.0, (x / 0.6).sqrt()) * k, 1.1 * degrau(0.0, 0.03, x) * (-x / 0.17).exp()));
            t.canta(0.0, 0.5, |x| (mistura(230.0, 88.0, degrau(0.0, 0.45, x)) * k, 0.55 * degrau(0.0, 0.02, x) * (-x / 0.18).exp()));
            t.estronda(0.10, dur, |x| (curva(&[(0.0, 1500.0), (dur * 0.35, 480.0), (dur, 1700.0)], x) * k, 0.62 * degrau(0.0, 0.3, x) * mistura(0.35, 1.0, (x / dur).powi(2)) * degrau(dur, dur - 0.55, x)));
            t.estronda(0.30, dur - 0.2, |x| (mistura(130.0, 340.0, x / dur), 0.8 * (x / dur).powf(1.5) * degrau(dur - 0.2, dur - 0.75, x)));
            // As pedrinhas, cada vez mais juntas.
            for i in 0..54 {
                let (x, f) = (0.3 + (dur - 0.45) * (i as f32 / 54.0).powf(0.6) + t.d.f() * 0.05, 700.0 * 3f32.powf(t.d.f()));
                t.bate(x, 0.4, &[(f, 0.22, 0.014), (f * 1.83, 0.12, 0.009)]);
            }
        }
        OndaBate => {
            // Tapa de água na lata: a chapa do farol inteira soa, e o que subiu cai de volta em pingos.
            t.bate(0.0, 3.0, &[(92.0 * k, 1.5, 0.20), (165.0 * k, 1.5, 0.16), (351.0 * k, 1.1, 0.20), (655.0 * k, 0.7, 0.22), (1090.0 * k, 0.4, 0.16)]);
            t.estronda(0.0, 0.8, |x| (mistura(2000.0, 220.0, (x / 0.8).sqrt()), 1.2 * degrau(0.0, 0.004, x) * (-x / 0.15).exp()));
            t.amassa(2.0);
            t.sopra(0.0, 1.3, |x| (curva(&[(0.0, 3200.0), (0.12, 1300.0), (1.3, 2400.0)], x), 0.5, 0.34 * degrau(0.0, 0.004, x) * (1.0 - x / 1.3) * (0.6 * (-x / 0.06).exp() + 0.4 * (-x / 0.36).exp())));
            for _ in 0..30 {
                let (y, f, v) = (t.d.f(), 620.0 * 2.6f32.powf(t.d.f()), t.d.entre(0.10, 0.32));
                t.pingo(0.22 + 1.5 * y * y, f, v * (1.0 - 0.7 * y));
            }
        }
        Raio => {
            // Seco e perto: um rasgo de milésimos que faz a chapa do farol tremer. A cauda rola para longe, cada volta mais grave.
            t.sopra(0.0, 0.02, |x| (6500.0, 0.4, 2.2 * (-x / 0.0022).exp()));
            let mut x = 0.004f32;
            while x < 0.30 {
                let (hz, forca, cai) = (t.d.entre(1300.0, 5200.0), t.d.entre(0.5, 1.3) * (1.0 - x / 0.31).powi(3), t.d.entre(0.004, 0.012));
                t.sopra(x, 0.05, |y| (hz, 0.5, forca * (-y / cai).exp()));
                x += 0.003 * 16f32.powf(t.d.f());
            }
            t.estronda(0.0, 0.32, |x| (mistura(800.0, 6000.0, (-x / 0.03).exp()), 1.5 * (-x / 0.05).exp()));
            t.canta(0.0, 0.30, |x| (mistura(48.0, 150.0, (-x / 0.03).exp()) * k, 0.9 * degrau(0.0, 0.002, x) * (-x / 0.09).exp()));
            t.amassa(2.6);
            t.bate(0.012, 0.4, &[(655.0 * k, 0.16, 0.30), (1090.0 * k, 0.14, 0.34), (1730.0 * k, 0.09, 0.24)]);
            let mut x = t.d.entre(0.16, 0.26);
            for i in 0..5 {
                let (longe, sobe, cai) = (0.72f32.powi(i), t.d.entre(0.05, 0.16), t.d.entre(0.28, 0.46));
                t.estronda(x, 1.6, |y| (1100.0 * longe * (0.4 + 0.6 * (-y / 0.4).exp()) * k, 0.62 * longe * degrau(0.0, sobe, y) * (-y / cai).exp()));
                x += t.d.entre(0.34, 0.62);
            }
        }
        Gira => {
            // Engrenagem de latão no óleo: só se nota quando para.
            let (ritmo, n) = (17.0, 24);
            for i in 0..n {
                let (x, v) = ((i as f32 + 0.12 + t.d.mm(0.1)) / ritmo, t.d.entre(0.5, 1.0) * if i % 8 == 0 { 1.3 } else { 1.0 });
                t.bate(x, 1.2, &[(318.0 * k, 0.30 * v, 0.040), (612.0 * k, 0.26 * v, 0.030), (1480.0 * k, 0.06 * v, 0.016)]);
            }
            t.fecha(n as f32 / ritmo);
        }

        // ---- Botões e avisos ----
        Passar => t.bate(0.0, 0.5, &[(655.0 * k, 0.3, 0.030), (1090.0 * k, 0.4, 0.022), (1730.0 * k, 0.22, 0.016)]),
        Clicar => {
            // Sapinho de lata: a língua de chapa afunda e volta. Cric-crac.
            t.bate(0.0, 0.5, &[(420.0 * k, 0.45, 0.040), (1090.0 * k, 0.5, 0.030), (1730.0 * k, 0.40, 0.024), (2620.0 * k, 0.2, 0.016)]);
            t.bate(0.048, 0.4, &[(520.0 * k, 0.22, 0.030), (1310.0 * k, 0.32, 0.024), (2140.0 * k, 0.24, 0.018)]);
        }
        AbrirPainel | FecharPainel => {
            // A tampa da caixa de lata: abre com um estalo de ar e a dobradiça canta; na volta a dobradiça vem antes, e a borda
            // encaixa.
            let chapa = [(220.0 * k, 0.5, 0.06), (655.0 * k, 0.34, 0.16), (1090.0 * k, 0.30, 0.20), (1730.0 * k, 0.20, 0.14), (2620.0 * k, 0.1, 0.08)];
            let dobradica = [(1480.0 * k, 0.12, 0.020), (2430.0 * k, 0.09, 0.015)];
            if e == AbrirPainel {
                t.rolha(0.0, 240.0 * k, 520.0 * k, 0.05, 0.35);
                t.bate(0.012, 0.6, &chapa);
                t.range(0.06, 0.17, |x| mistura(60.0, 130.0, x / 0.17), &dobradica);
                t.pente(0.15, 81.0, 0.35, 0.4);
            } else {
                t.range(0.0, 0.13, |x| mistura(130.0, 70.0, x / 0.13), &dobradica);
                t.bate(0.13, 1.0, &chapa);
                t.bate(0.165, 0.5, &[(420.0 * k, 0.3, 0.04), (1310.0 * k, 0.15, 0.02)]);
                t.pente(0.13, 76.0, 0.3, 0.35);
            }
        }
        VirarPagina => {
            let dur = t.d.entre(0.24, 0.32);
            t.sopra(0.0, dur, |x| (curva(&[(0.0, 1500.0), (dur * 0.6, 4600.0), (dur, 2400.0)], x), 0.8, 0.45 * sino(x / dur).powi(2)));
            t.graos(0.0, dur, 16, (2200.0, 7500.0), 0.5);
            t.sopra(dur * 0.85, 0.07, |x| (420.0, 0.7, 0.5 * (-x / 0.018).exp()));
        }
        Erro => {
            // "Hm-hm", de boca fechada, com a cabeça dizendo não.
            let f = 215.0 * k;
            t.boca(0.0, 0.42, 1.25, |x| Boca {
                f0: f * if x < 0.2 { 1.12 } else { 0.92 } * (1.0 - 0.3 * (x % 0.21)),
                voz: 0.8 * sino((x % 0.21) / 0.165).powf(0.6),
                f: [300.0, 1000.0, 2300.0],
                nariz: 0.85,
                aspereza: 0.08,
                ..Default::default()
            });
            t.bate(0.0, 2.2, &[(196.0 * k, 0.12, 0.08), (440.0 * k, 0.05, 0.04)]);
            t.bate(0.21, 2.2, &[(165.0 * k, 0.12, 0.08), (370.0 * k, 0.05, 0.04)]);
        }
        Aviso => {
            t.rolha(0.0, 380.0 * k, 900.0 * k, 0.055, 0.35);
            let (a, b) = [(74.0, 79.0), (71.0, 76.0), (76.0, 81.0)][v % 3];
            t.nota(0.06, Inst::Kalimba, a, 0.3, 0.75);
            t.nota(0.20, Inst::Kalimba, b, 0.3, 0.9);
            t.nota(0.23, Inst::Caixinha, b + 12.0, 0.3, 0.35);
        }
        Cumprido => {
            let sobe: [f32; 4] = [[67.0, 71.0, 74.0, 79.0], [71.0, 74.0, 76.0, 83.0], [67.0, 74.0, 76.0, 79.0]][v % 3];
            for (i, n) in sobe.into_iter().enumerate() {
                t.nota(i as f32 * 0.088, Inst::Kalimba, n, 0.3, 0.7 + 0.08 * i as f32);
            }
            for (i, n) in [83.0, 86.0, 91.0].into_iter().enumerate() {
                t.nota(0.36 + i as f32 * 0.12, Inst::Caixinha, n, 0.3, 0.55 - 0.1 * i as f32);
            }
            t.nota(0.35, Inst::Triangulo, 2.0, 0.3, 0.16);
        }
        Conquista => {
            // A peça de latão corre no trilho, encaixa em dois estalos, e a bancada aprova com uma nota.
            t.range(0.0, 0.09, |x| mistura(90.0, 180.0, x / 0.09), &[(2140.0 * k, 0.12, 0.020), (3480.0 * k, 0.08, 0.015)]);
            t.dente(0.09, 0.72, 1.4, 1.0);
            t.bate(0.09, 1.2, &[(196.0 * k, 0.5, 0.07), (420.0 * k, 0.4, 0.06)]);
            t.dente(0.135, 1.0, 0.8, 0.7);
            t.pente(0.14, [81.0, 84.0, 86.0, 88.0, 76.0][v % 5], 0.55, 0.8);
            t.amassa(3.5);
        }
        Alarme => {
            for i in 0..16 {
                t.nota(i as f32 * 0.058, Inst::Triangulo, 0.0, 0.1, 0.35 + 0.03 * i as f32);
            }
            t.nota(0.93, Inst::Triangulo, 2.0, 0.6, 0.6);
            let par: [f32; 2] = if v.is_multiple_of(2) { [79.0, 74.0] } else { [76.0, 83.0] };
            for i in 0..6 {
                let f = hz(par[i % 2]);
                t.bate(i as f32 * 0.165, 0.8, &[(f, 0.5, 0.24), (f * 2.74, 0.12, 0.10), (f * 5.1, 0.04, 0.05), (f * 0.5, 0.10, 0.08)]);
            }
        }
        Achou => {
            let sobe: [f32; 3] = [[74.0, 79.0, 83.0], [71.0, 76.0, 79.0], [79.0, 83.0, 86.0]][v % 3];
            for (i, n) in sobe.into_iter().enumerate() {
                t.nota(0.06 * i as f32, Inst::Pizz, n, 0.2, 0.8);
                t.nota(0.06 * i as f32, Inst::Kalimba, n, 0.2, 0.5);
            }
            t.nota(0.20, Inst::Caixinha, sobe[2] + 8.0 - (sobe[2] + 8.0 - 91.0).max(0.0), 0.3, 0.45);
            // "A-há!"
            let f = 300.0 * k;
            t.boca(0.10, 0.44, 1.3, |x| {
                let segunda = x > 0.15;
                let y = if segunda { (x - 0.15) / 0.29 } else { x / 0.13 };
                Boca {
                    f0: f * if segunda { curva(&[(0.0, 1.35), (0.3, 1.75), (1.0, 1.15)], y) } else { 1.0 },
                    voz: if segunda { 0.95 } else { 0.55 } * sino(y).powf(0.6) * degrau(0.0, 0.25, y),
                    sopro: if segunda { 0.7 * degrau(0.35, 0.0, y) + 0.12 } else { 0.2 } * degrau(1.0, 0.8, y),
                    f: VA,
                    ..Default::default()
                }
            });
        }

        // ---- Prêmios e grandes momentos ----
        Moeda => {
            // Duas batidas de metal: a primeira acorda, a segunda fica no ar. Sem sorteio de altura: é nota.
            let (a, b) = [(83.0, 88.0), (86.0, 91.0), (81.0, 86.0), (83.0, 91.0)][v % 4];
            for (x, n, vida) in [(0.0, a, 0.16), (0.075, b, 0.65)] {
                let (f, g) = (hz(n), golpe(0.3, 0.3, &mut t.d, TAXA));
                t.ressoa(x, &g, &[(f, 0.5, vida), (f * 1.004, 0.25, vida * 0.8), (f * 2.76, 0.16, vida * 0.45), (f * 5.4, 0.09, vida * 0.2), (f * 8.9, 0.05, vida * 0.1)]);
            }
        }
        GanhaMadeira => {
            let f = 260.0 * k;
            t.toco(0.0, f, 0.35);
            t.toco(0.06, f * 1.27, 0.28);
            t.nota(0.05, Inst::Marimba, PENTA[1 + v % 4], 0.3, 0.9);
        }
        GanhaComida => {
            t.rolha(0.0, 300.0 * k, 640.0 * k, 0.05, 0.25);
            t.nota(0.035, Inst::Kalimba, PENTA[2 + v % 4], 0.3, 0.9);
        }
        GanhaSucata => {
            for i in 0..3 {
                let (x, f) = (i as f32 * 0.045, t.d.entre(1700.0, 2900.0));
                t.bate(x, 0.4, &[(f, 0.05, 0.07), (f * 2.3, 0.025, 0.05), (f * 0.41, 0.06, 0.05)]);
            }
            t.nota(0.05, Inst::Pizz, PENTA[3 + v % 4], 0.3, 0.9);
        }
        GanhaLuz => {
            let brilha: [f32; 3] = [[79.0, 83.0, 86.0], [81.0, 86.0, 88.0], [83.0, 86.0, 91.0], [86.0, 83.0, 88.0]][v % 4];
            for (i, n) in brilha.into_iter().enumerate() {
                t.nota(i as f32 * 0.075, Inst::Caixinha, n, 0.3, 0.8 - 0.18 * i as f32);
            }
            t.sopra(0.0, 0.4, |x| (5200.0, 1.5, 0.035 * sino(x / 0.4)));
        }
        Pronto => {
            let (a, b) = [(74.0, 74.0), (71.0, 74.0)][v % 2];
            t.nota(0.0, Inst::Sanfona, a, 0.10, 0.8);
            t.nota(0.15, Inst::Sanfona, b, 0.10, 0.85);
            for n in [59.0, 67.0, 71.0, 74.0, 79.0] {
                t.nota(0.30, Inst::Sanfona, n, 0.62, if n > 78.0 { 0.9 } else { 0.55 });
            }
            t.nota(0.0, Inst::Marimba, a, 0.2, 0.8);
            t.nota(0.15, Inst::Marimba, b, 0.2, 0.8);
            t.nota(0.30, Inst::Marimba, 79.0, 0.2, 0.9);
            t.nota(0.30, Inst::Zabumba, 2.0, 0.2, 0.8);
            t.nota(0.31, Inst::Triangulo, 2.0, 0.2, 0.22);
            t.nota(0.31, Inst::Palmas, 2.0, 0.2, 0.5);
            t.nota(0.62, Inst::Palmas, 0.0, 0.2, 0.4);
            t.nota(0.77, Inst::Palmas, 0.0, 0.2, 0.45);
        }
        Chegada => {
            // O casco encosta, a lanterna pega num sopro, e a assinatura passa em duas notas: a primeira e a última. Às vezes
            // as do meio vão correndo entre elas.
            t.bate(0.0, 1.8, &[(142.0 * k, 0.4, 0.08), (351.0 * k, 0.28, 0.07), (655.0 * k, 0.18, 0.09)]);
            t.sopra(0.03, 0.32, |x| (curva(&[(0.0, 900.0), (0.07, 3400.0), (0.32, 1200.0)], x), 0.8, 0.28 * sino((x / 0.32).powf(0.5)).powi(2)));
            let [a, b, c, d] = ASSINATURA.map(|n| n + 12.0);
            t.nota(0.09, Inst::Caixinha, a, 0.3, 0.8);
            match v % 4 {
                1 => t.nota(0.30, Inst::Caixinha, d - 12.0, 0.3, 0.6),
                2 => [(0.19, b), (0.245, c)].into_iter().for_each(|(x, n)| t.pente(x, n, 0.2, 0.5)),
                3 => t.nota(0.09, Inst::Caixinha, a - 12.0, 0.3, 0.6),
                _ => {}
            }
            t.nota(0.30, Inst::Caixinha, d, 0.3, 1.0);
        }
        Despedida => {
            // O mar leva o barco para fora: ele apita uma última vez, cada vez mais longe, e a chave gasta os dentes que tinha.
            let dur = [1.2, 1.5][v % 2];
            t.apito(0.0, dur, APITO, 0.9, |y| (-4.5 * y * y, sino(y.powf(0.45)).powf(0.7)));
            for i in 0..3 {
                t.dente(dur - 0.1 + 0.2 * i as f32 + 0.07 * (i * i) as f32, 0.85 - 0.08 * i as f32, 1.0, 0.45 - 0.1 * i as f32);
            }
            t.ecoa(1.1, 0.35);
        }
        Festa => {
            let p = 0.165;
            let canto: &[(f32, f32, f32)] = if v.is_multiple_of(2) {
                &[(0.0, 74.0, 1.0), (1.0, 74.0, 1.0), (2.0, 76.0, 1.0), (3.0, 74.0, 2.6), (6.0, 76.0, 1.0), (7.0, 76.0, 1.0), (8.0, 79.0, 1.0), (9.0, 76.0, 2.6), (12.0, 74.0, 1.0), (13.0, 76.0, 1.0), (14.0, 78.0, 1.0), (15.0, 81.0, 1.0), (16.0, 79.0, 4.0)]
            } else {
                &[(0.0, 71.0, 1.0), (1.0, 74.0, 1.0), (2.0, 74.0, 1.0), (3.0, 71.0, 2.6), (6.0, 72.0, 1.0), (7.0, 76.0, 1.0), (8.0, 76.0, 1.0), (9.0, 72.0, 2.6), (12.0, 74.0, 1.0), (13.0, 72.0, 1.0), (14.0, 69.0, 1.0), (15.0, 78.0, 1.0), (16.0, 79.0, 4.0)]
            };
            for &(x, n, dur) in canto {
                t.nota(x * p, Inst::Sanfona, n, dur * p * 0.9, 0.85);
                t.nota(x * p, Inst::Marimba, n, 0.2, 0.7);
            }
            for (x, notas) in [(0.0, [55.0, 62.0, 67.0]), (6.0, [48.0, 60.0, 67.0]), (12.0, [50.0, 60.0, 66.0]), (16.0, [55.0, 62.0, 71.0])] {
                for (i, n) in notas.into_iter().enumerate() {
                    t.nota(x * p + 0.012 * i as f32, Inst::Violao, n, 0.7, 0.7);
                }
                t.nota(x * p, Inst::Zabumba, 2.0, 0.2, 0.7);
            }
            for x in [4.0, 10.0, 16.0, 18.0, 19.0, 20.0] {
                t.nota(x * p, Inst::Palmas, 0.0, 0.2, 0.55);
            }
            t.nota(16.0 * p, Inst::Coro, 74.0, 0.55, 0.6);
            t.nota(16.0 * p, Inst::Coro, 79.0, 0.55, 0.6);
        }
        Vitoria | Amanhece => {
            // A assinatura sai correndo e a última nota pula uma oitava, já em dó maior: rufa a lata, o acordeão abre, e os
            // barcos salvos apitam no cais. A noite ganha é curta; a última do jogo traz a frota inteira.
            let quando: [f32; 4] = [[0.0, 0.17, 0.34, 0.56], [0.0, 0.26, 0.39, 0.56]][v % 2];
            for (i, n) in ASSINATURA.into_iter().enumerate() {
                let (x, dur) = (quando[i], if i == 3 { 1.5 } else { (quando[i + 1] - quando[i]) * 0.8 });
                t.nota(x, Inst::Caixinha, n + 12.0, 0.3, 1.0);
                t.nota(x, Inst::Sanfona, if i == 3 { n + 12.0 } else { n }, dur, 0.7);
                t.nota(x, Inst::Lata, if i == 3 { 2.0 } else { 1.0 }, 0.2, 0.6 + 0.12 * i as f32);
            }
            for n in [48.0, 55.0, 60.0, 64.0, 67.0] {
                t.nota(quando[3], Inst::Sanfona, n, 1.5, 0.5);
            }
            t.nota(quando[3], Inst::Baixo, 36.0, 1.5, 0.9);
            for i in 1..13 {
                t.nota(quando[3] + 0.083 * i as f32, Inst::Lata, (i % 2) as f32, 0.1, 0.55 - 0.03 * i as f32);
            }
            // Lá e mi: com a terça menor do apito, caem dentro do acorde.
            let frota: &[(f32, f32)] = if e == Vitoria { &[(1.0, 69.0), (1.25, 76.0), (1.6, 64.0), (1.9, 81.0), (2.3, 57.0)] } else { &[(1.0, 69.0), (1.3, 76.0)] };
            for &(x, n) in frota {
                t.apito(x, 0.55, n, 0.28, |y| (0.0, sino(y.powf(0.5))));
            }
            for (i, n) in [88.0, 91.0, 96.0].into_iter().enumerate() {
                t.nota(quando[3] + 0.5 + 0.14 * i as f32, Inst::Caixinha, n, 0.3, 0.6);
            }
            t.ecoa(1.2, 0.25);
        }
        Derrota => {
            // A caixinha sem corda: a assinatura uma oitava abaixo, cada nota mais tarde e um fio mais baixa, e ela para antes da
            // última. O cilindro ainda tenta.
            let mut x = 0.0;
            for i in 0..3 {
                let q = i as f32;
                t.nota(x, Inst::Caixinha, ASSINATURA[i] - 0.22 * q, 0.3, 0.9 - 0.1 * q);
                t.nota(x, Inst::Baixo, [45.0, 41.0, 40.0][i], 1.0, 0.6);
                x += [0.50, 0.58][v % 2] + 0.24 * q;
            }
            t.dente(x, 0.8, 1.2, 0.55);
            t.pente(x + 0.02, 75.0, 0.05, 0.4);
            t.dente(x + 0.46, 0.66, 1.4, 0.4);
            t.ecoa(1.5, 0.30);
        }
        Anoitece => {
            // Alguém dá corda no farol: duas meias voltas de catraca e a trava. O pente responde de longe, no escuro. O primeiro
            // barco apita aos 2 s: até lá a assinatura já passou, e uma oitava acima dele.
            for volta in 0..2 {
                for i in 0..6 {
                    t.nota(0.32 * volta as f32 + 0.048 * i as f32, Inst::Catraca, 0.0, 0.1, 0.30 + 0.04 * i as f32);
                }
            }
            t.nota(0.66, Inst::Catraca, 2.0, 0.1, 0.5);
            for (i, n) in ASSINATURA.into_iter().enumerate() {
                t.nota(0.86 + [0.23, 0.26][v % 2] * i as f32, Inst::Caixinha, n + 12.0, 0.3, 1.0);
            }
            t.nota(0.86, Inst::Baixo, 33.0, 1.4, 0.8);
            t.ecoa(1.6, 0.40);
        }

        // ---- Mão e corpo ----
        Toque => {
            // Dedo em coisa macia: afunda, e ela devolve.
            let (f, w) = (235.0 * k, t.d.entre(15.0, 21.0));
            t.canta(0.0, 0.30, |x| (f * (1.0 - 0.34 * sino(x / 0.07) + 0.55 * degrau(0.05, 0.13, x)) * (1.0 + 0.07 * (TAU * w * x).sin() * degrau(0.09, 0.14, x)), 0.6 * degrau(0.0, 0.006, x) * ((-x / 0.06).exp() + 0.55 * degrau(0.05, 0.11, x) * (-x / 0.12).exp())));
            t.sopra(0.0, 0.06, |x| (480.0, 0.6, 0.5 * (-x / 0.012).exp()));
        }
        Pegar => {
            t.rolha(0.0, 330.0 * k, 980.0 * k, 0.06, 0.6);
            t.graos(0.0, 0.05, 3, (900.0, 2600.0), 0.15);
        }
        Soltar => {
            t.rolha(0.0, 640.0 * k, 185.0 * k, 0.10, 0.6);
            t.bate(0.085, 3.0, &[(118.0 * k, 0.45, 0.07), (230.0 * k, 0.15, 0.04)]);
        }
        Passo => passo(t, 0.0, k * if v.is_multiple_of(2) { 1.0 } else { 1.13 }, 1.0),
        PassoPedra => {
            // Salto, ponta e areia raspando. Quase nada de grave: a pedra não cede.
            let gira = t.d.entre(0.045, 0.07);
            t.bate(0.0, 0.8, &[(330.0 * k, 0.35, 0.030), (890.0 * k, 0.50, 0.022), (1720.0 * k, 0.36, 0.016), (3300.0 * k, 0.14, 0.010)]);
            t.sopra(0.0, 0.03, |x| (2600.0 * k, 0.8, 0.5 * (-x / 0.004).exp()));
            t.sopra(0.015, gira + 0.03, |x| (mistura(3000.0, 4600.0, x / 0.09), 1.2, 0.10 * sino(x / (gira + 0.03))));
            t.bate(gira, 0.7, &[(480.0 * k, 0.16, 0.022), (1250.0 * k, 0.20, 0.015), (2500.0 * k, 0.10, 0.010)]);
        }
        PassoNeve => {
            // A neve cede aos estalinhos, cada vez mais apertada, e geme um tico no fim.
            let dur = t.d.entre(0.17, 0.23);
            let solta = |x: f32| degrau(dur * 1.05, dur * 0.45, x);
            t.bate(0.0, 6.0, &[(105.0 * k, 0.30, 0.05)]);
            t.sopra(0.0, dur, |x| (mistura(900.0, 2300.0, x / dur) * k, 0.9, 0.30 * degrau(0.0, 0.02, x) * solta(x)));
            for i in 0..26 {
                let x = dur * (i as f32 / 26.0).powf(0.8);
                let (f, forca) = (1300.0 * 4.5f32.powf(t.d.f()) * k, t.d.entre(0.3, 1.0) * (0.12 + solta(x)));
                t.sopra(x, 0.011, |y| (f, 1.3, forca * sino(y / 0.011)));
            }
            t.range(dur * 0.5, 0.07, |x| mistura(190.0, 260.0, x / 0.07) * k, &[(1450.0 * k, 0.20, 0.012), (2600.0 * k, 0.12, 0.008)]);
        }
        PassoAgua => {
            // Tapa na água, a coluna que se fecha em bolhas, e os respingos caindo de volta.
            t.sopra(0.0, 0.24, |x| (curva(&[(0.0, 2800.0), (0.05, 1100.0), (0.24, 2000.0)], x) * k, 0.6, 0.7 * degrau(0.0, 0.005, x) * (0.8 * (-x / 0.035).exp() + 0.2 * (-x / 0.10).exp()) * degrau(0.24, 0.10, x)));
            t.bate(0.0, 4.0, &[(165.0 * k, 0.30, 0.05)]);
            for i in 0..9 {
                let (x, f) = (t.d.entre(0.03, 0.12) + 0.022 * i as f32, 420.0 * 3.2f32.powf(t.d.f()) * k);
                let b = bolha(f, (t.d.entre(6.0, 11.0) / f).max(0.006), TAXA);
                let v = t.d.entre(0.10, 0.28);
                t.cola(x, &b.iter().map(|x| x * v).collect::<Vec<_>>());
            }
        }
        Pulo => {
            // Empurrão do pé, a roupa pega o vento e o corpo sobe.
            t.bate(0.0, 4.0, &[(125.0 * k, 0.40, 0.05), (270.0 * k, 0.15, 0.03)]);
            t.sopra(0.0, 0.20, |x| (mistura(600.0, 2300.0, x / 0.20) * k, 1.0, 0.34 * sino((x / 0.20).powf(0.6))));
            t.canta(0.0, 0.17, |x| (mistura(220.0, 540.0, (x / 0.17).powf(0.7)) * k, 0.34 * degrau(0.0, 0.010, x) * degrau(0.17, 0.05, x)));
        }
        Pouso => {
            // Os dois pés quase juntos, os joelhos absorvendo, e a poeira.
            let outro = t.d.entre(0.018, 0.034);
            t.bate(0.0, 4.5, &[(82.0 * k, 0.9, 0.11), (158.0 * k, 0.5, 0.07), (340.0 * k, 0.16, 0.035)]);
            t.bate(outro, 3.5, &[(97.0 * k, 0.5, 0.08), (205.0 * k, 0.25, 0.05)]);
            t.sopra(0.0, 0.14, |x| (620.0 * k, 0.6, 0.45 * (-x / 0.028).exp()));
            t.graos(0.03, 0.18, 9, (900.0, 3800.0), 0.22);
        }

        // ---- Gente ----
        Ronco => ronco(t, v, k),
        Bocejo => {
            let (f, dur) = (235.0 * k, t.d.entre(1.45, 1.75));
            // Uns sobem e escorregam, outros desafinam no meio.
            let melodia: &[(f32, f32)] = [&[(0.0, 0.95), (0.18, 1.45), (0.42, 1.30), (1.0, 0.56)][..], &[(0.0, 0.80), (0.32, 1.60), (0.55, 1.15), (1.0, 0.50)], &[(0.0, 1.0), (0.14, 1.28), (0.32, 1.08), (0.48, 1.52), (1.0, 0.60)]][v % 3];
            t.sopra(0.0, 0.50, |x| (mistura(650.0, 1500.0, x / 0.5), 1.3, 0.30 * sino(x / 0.5)));
            t.boca(0.36, dur, 1.22, |x| {
                let y = x / dur;
                Boca {
                    f0: f * curva(melodia, y),
                    voz: 0.55 * curva(&[(0.0, 0.0), (0.12, 0.8), (0.4, 1.0), (0.8, 0.5), (1.0, 0.0)], y),
                    sopro: 0.55 * curva(&[(0.0, 0.8), (0.3, 0.4), (0.8, 0.9), (1.0, 0.0)], y),
                    f: if y < 0.5 { entre_vogais(VA_FRACO, VA, degrau(0.0, 0.2, y)) } else { entre_vogais(VA, VU, degrau(0.5, 0.95, y)) },
                    nariz: 0.7 * degrau(0.82, 0.98, y),
                    aspereza: 0.05 + 0.25 * degrau(0.6, 1.0, y),
                    ..Default::default()
                }
            });
            // Nham, nham.
            t.rolha(0.45 + dur, 420.0, 260.0, 0.03, 0.12);
            t.rolha(0.64 + dur, 380.0, 240.0, 0.03, 0.09);
        }
        Susto => {
            let (f, vogais) = (330.0 * k, [(VU, VI), (VO, VI), (VI, VI), (VU, VE)][v % 4]);
            t.boca(0.0, 0.34, 1.32, |x| Boca {
                f0: f * curva(&[(0.0, 1.0), (0.10, 1.95), (0.34, 1.25)], x),
                voz: 1.0 * degrau(0.0, 0.02, x) * degrau(0.34, 0.14, x),
                sopro: 0.3 * degrau(0.34, 0.1, x),
                f: entre_vogais(vogais.0, vogais.1, degrau(0.04, 0.13, x)),
                ..Default::default()
            });
        }
        Resmungo => {
            // Reclama de boca fechada, em três ou quatro soluços graves, e bufa.
            let (f, n) = (148.0 * k, 3 + v % 2);
            let p = t.d.entre(0.17, 0.21);
            t.boca(0.0, p * n as f32, 1.15, |x| {
                let (i, y) = ((x / p).floor(), (x / p).fract());
                Boca {
                    f0: f * [1.0, 1.22, 0.94, 0.8][i as usize % 4] * (1.06 - 0.16 * y),
                    voz: sino(y * 1.08).powf(0.55),
                    f: entre_vogais([330.0, 780.0, 2300.0], [420.0, 1150.0, 2300.0], sino(y)),
                    nariz: 0.72 - 0.35 * sino(y),
                    aspereza: 0.45,
                    ..Default::default()
                }
            });
            t.sopra(p * n as f32, 0.22, |x| (820.0, 0.9, 0.22 * degrau(0.0, 0.02, x) * (-x / 0.06).exp()));
        }
        Risada => {
            let (f, n, p) = (318.0 * k, 4 + v % 3, t.d.entre(0.145, 0.175));
            let vogal = [VE_ABERTO, VA, VI, VO_ABERTO][v % 4];
            t.risos(0.0, n, p, 1.26, vogal, 0.0, |i, y| f * (1.12 - 0.055 * i) * (1.10 - 0.22 * y));
        }
        RisadaMa => {
            let (f, n, p) = (505.0 * k, 7 + v % 3, t.d.entre(0.088, 0.104));
            let m = n as f32;
            t.risos(0.0, n, p, 1.46, VI, 0.35, |i, y| f * (1.0 + 0.22 * sino(i / m)) * (1.12 - 0.25 * y));
        }
        Assobio => {
            let canto: &[(f32, f32)] = [&[(86.0, 0.17), (83.0, 0.13), (88.0, 0.30), (86.0, 0.44)][..], &[(83.0, 0.14), (86.0, 0.14), (91.0, 0.30), (88.0, 0.14), (86.0, 0.40)], &[(84.0, 0.14), (84.0, 0.14), (83.0, 0.15), (81.0, 0.15), (83.0, 0.42)]][v % 3];
            let (mut x, mut de) = (0.0, 0.0);
            for &(n, dur) in canto {
                t.ligada(x, Inst::Assobio, n, dur - 0.015, 0.85, if (de - n).abs() > 0.5 { de } else { 0.0 });
                x += dur;
                de = n;
            }
        }
        Espirro => {
            let f = 285.0 * k;
            // "A... a...", com o suspense de cada um.
            let (antes, estoura): (&[(f32, f32, f32)], f32) = [(&[(0.0, 0.20, 1.22), (0.33, 0.27, 1.55)][..], 0.74), (&[(0.0, 0.42, 1.60)], 0.62), (&[(0.0, 0.14, 1.12), (0.22, 0.14, 1.28), (0.46, 0.26, 1.62)], 0.98)][v % 3];
            for &(x, dur, sobe) in antes {
                t.boca(x, dur, 1.28, |y| Boca { f0: f * mistura(1.0, sobe, y / dur), voz: 0.42 * sino(y / dur), sopro: 0.7 * sino(y / dur), f: VA_FRACO, ..Default::default() });
            }
            // "...TCHIM!"
            t.boca(estoura, 0.40, 1.28, |x| Boca {
                f0: f * curva(&[(0.0, 2.1), (0.10, 1.9), (0.40, 1.05)], x),
                voz: 0.8 * degrau(0.05, 0.085, x) * degrau(0.40, 0.16, x),
                sopro: 0.3 * degrau(0.40, 0.1, x),
                chiado: 0.75 * degrau(0.0, 0.004, x) * (0.2 + 0.8 * (-x / 0.035).exp()) * degrau(0.12, 0.05, x),
                chiado_hz: 3900.0,
                f: VI,
                nariz: 0.5 * degrau(0.16, 0.26, x),
                ..Default::default()
            });
        }

        // ---- Trabalho e coisas ----
        Machado => {
            t.bate(0.0, 0.5, &[(172.0 * k, 0.6, 0.09), (318.0 * k, 0.55, 0.075), (640.0 * k, 0.55, 0.05), (1180.0 * k, 0.42, 0.034), (2350.0 * k, 0.2, 0.018)]);
            t.sopra(0.0, 0.07, |x| (2300.0 * k, 0.8, 0.7 * (-x / 0.010).exp()));
            // Lascas voltando ao chão.
            for i in 0..v % 3 {
                let (x, f) = (0.13 + 0.07 * i as f32 + t.d.f() * 0.05, t.d.entre(1100.0, 1900.0));
                t.bate(x, 0.5, &[(f, 0.10, 0.022), (f * 1.83, 0.06, 0.015)]);
            }
        }
        Serra => {
            for (i, x) in [0.0, 0.34].into_iter().enumerate() {
                let (dur, dentes, hz) = (0.29, t.d.entre(78.0, 96.0), [1500.0, 1950.0][i] * k);
                t.sopra(x, dur, |y| (hz * (0.85 + 0.4 * y / dur), 1.2, 0.5 * sino(y / dur).powf(0.7) * (0.25 + 0.75 * (1.0 - (y * dentes).fract()).powi(2))));
                t.sopra(x, dur, |y| (330.0 * k, 3.0, 0.20 * sino(y / dur) * (0.4 + 0.6 * (1.0 - (y * dentes).fract()))));
            }
        }
        Cavar => {
            t.sopra(0.0, 0.17, |x| (mistura(800.0, 2100.0, x / 0.17) * k, 0.8, 0.55 * degrau(0.0, 0.03, x) * degrau(0.17, 0.07, x)));
            t.graos(0.0, 0.15, 8, (700.0, 2600.0), 0.5);
            t.bate(0.10, 4.5, &[(92.0 * k, 0.8, 0.09), (165.0 * k, 0.35, 0.06)]);
            t.graos(0.24, 0.24, 9, (900.0, 3600.0), 0.28);
        }
        Colher => {
            t.graos(0.0, 0.03, 2, (2200.0, 6200.0), 0.35);
            t.graos(0.0, 0.13, 8, (2200.0, 6200.0), 0.35);
            t.rolha(0.09, 360.0 * k, 760.0 * k, 0.045, 0.5);
        }
        Martelo => {
            t.bate(0.0, 0.6, &[(415.0 * k, 0.5, 0.055), (930.0 * k, 0.46, 0.045), (1640.0 * k, 0.3, 0.03), (2790.0 * k, 0.14, 0.018), (210.0 * k, 0.35, 0.05)]);
            t.bate(0.0, 0.3, &[(3950.0 * k, 0.025, 0.07)]);
        }
        Largar => {
            let mut x = 0.0;
            for i in 0..3 + v % 2 {
                let f = t.d.entre(175.0, 330.0);
                t.toco(x, f, 1.0 / (1.0 + 0.5 * i as f32));
                x += t.d.entre(0.045, 0.12);
            }
            t.graos(0.02, 0.2, 5, (500.0, 1800.0), 0.15);
        }
        Tilintar => {
            let mut x = 0.0;
            for i in 0..3 + v % 3 {
                let f = t.d.entre(1900.0, 3300.0);
                t.bate(x, 0.35, &[(f, 0.2 / (1.0 + 0.4 * i as f32), 0.20), (f * 2.71, 0.06, 0.12), (f * 0.52, 0.05, 0.09)]);
                x += t.d.entre(0.04, 0.13);
            }
        }
        Fogueira => {
            t.sopra(0.0, 1.2, |x| (mistura(170.0, 460.0, sino(x / 1.2)), 0.6, 0.6 * sino((x / 1.2).powf(0.6)).powf(1.4)));
            for _ in 0..9 {
                let (x, f) = (t.d.f() * 1.05, t.d.entre(0.15, 0.6));
                t.nota(x, Inst::Fogo, 0.0, 0.2, f);
            }
        }
        Moinho => {
            // Cada volta no seu tempo.
            let p = [1.0, 1.25, 0.8][v % 3];
            t.sopra(0.0, 1.7 * p, |x| (mistura(260.0, 420.0, sino(x / 1.7 / p)), 0.8, 0.16 * sino(x / 1.7 / p)));
            let modos = [(395.0 * k, 0.32, 0.035), (760.0 * k, 0.36, 0.028), (1310.0 * k, 0.2, 0.018), (2250.0 * k, 0.05, 0.01)];
            t.range(0.1 * p, 0.55 * p, |x| curva(&[(0.0, 24.0), (0.3, 58.0), (0.55, 36.0)], x / p), &modos);
            t.range(0.92 * p, 0.5 * p, |x| curva(&[(0.0, 30.0), (0.25, 50.0), (0.5, 22.0)], x / p), &modos);
            t.toco(0.74 * p, 170.0 * k, 0.28);
        }
        Motor => {
            // Carro, caminhão e moto em marcha lenta. Cada estouro é um tranco no cano e um chiado de lata, e nenhum dos
            // quatro cilindros bate igual ao outro: é o que dá o balanço. A volta tem ciclos inteiros, então fecha.
            let (ritmo, cano) = [(41.0, 1.0), (27.0, 0.72), (56.0, 1.4)][v % 3];
            let jeito: [(f32, f32); 4] = std::array::from_fn(|_| (t.d.entre(0.65, 1.0), t.d.f() * 0.12));
            let estouros = (1.7f32 * ritmo) as usize / 4 * 4;
            for i in 0..estouros {
                let (forca, atraso) = jeito[i % 4];
                let (x, forca) = ((i as f32 + atraso) / ritmo, forca * t.d.entre(0.85, 1.1));
                t.bate(x, 3.0, &[(84.0 * cano, 0.45 * forca, 0.075), (166.0 * cano, 0.5 * forca, 0.055), (300.0 * cano, 0.65 * forca, 0.040), (590.0 * cano, 0.60 * forca, 0.028), (1130.0 * cano, 0.36 * forca, 0.018), (1900.0, 0.16 * forca, 0.012)]);
                t.sopra(x, 0.022, |y| (1900.0 * cano, 0.7, 0.20 * forca * (-y / 0.006).exp()));
            }
            t.fecha(estouros as f32 / ritmo);
            t.amassa(1.8);
        }
        PortaAbre => {
            t.bate(0.0, 0.5, &[(690.0 * k, 0.16, 0.03), (1850.0 * k, 0.10, 0.02), (3050.0 * k, 0.04, 0.014)]);
            t.range(0.07, 0.52, |x| curva(&[(0.0, 42.0), (0.3, 118.0), (0.52, 84.0)], x) * k, &[(470.0 * k, 0.3, 0.03), (905.0 * k, 0.34, 0.022), (1460.0 * k, 0.2, 0.015), (2380.0 * k, 0.07, 0.01)]);
        }
        PortaFecha => {
            t.range(0.0, 0.2, |x| mistura(105.0, 58.0, x / 0.2) * k, &[(470.0 * k, 0.12, 0.03), (905.0 * k, 0.12, 0.022), (1460.0 * k, 0.06, 0.015)]);
            t.bate(0.21, 2.2, &[(104.0 * k, 0.6, 0.09), (188.0 * k, 0.5, 0.07), (410.0 * k, 0.7, 0.05), (790.0 * k, 0.45, 0.03)]);
            t.bate(0.255, 0.5, &[(760.0 * k, 0.14, 0.03), (2050.0 * k, 0.07, 0.02)]);
        }
        Barril => {
            for (i, x) in [0.0, 0.17, 0.31, 0.42].into_iter().enumerate().take(2 + v % 3) {
                let q = k * if i % 2 == 0 { 1.0 } else { 1.09 };
                let a = 1.0 / (1.0 + 0.7 * i as f32);
                t.bate(x, 1.2, &[(131.0 * q, 0.7 * a, 0.17), (209.0 * q, 0.6 * a, 0.12), (357.0 * q, 0.48 * a, 0.08), (612.0 * q, 0.34 * a, 0.05), (1090.0 * q, 0.15 * a, 0.025)]);
            }
        }
        Moita => {
            t.graos(0.0, 0.05, 4, (1700.0, 5200.0), 0.5);
            t.graos(0.0, 0.40, 26, (1700.0, 6800.0), 0.5);
            t.graos(0.05, 0.3, 6, (600.0, 1400.0), 0.25);
            let (x, f) = (t.d.entre(0.08, 0.3), t.d.entre(1900.0, 2900.0));
            t.bate(x, 0.3, &[(f, 0.07, 0.012), (f * 0.6, 0.05, 0.014)]);
        }

        // ---- Luta ----
        Golpe => {
            // O braço corta o ar, o fio assobia no auge, e a lâmina fica cantando depois que passou.
            let dur = t.d.entre(0.17, 0.23);
            let vira = if v.is_multiple_of(2) { 0.75 } else { 1.2 };
            t.sopra(0.0, dur, |x| (curva(&[(0.0, 620.0), (dur * 0.4, 2700.0), (dur, 900.0 * vira)], x) * k, 1.2, 0.9 * sino((x / dur).powf(0.62)).powi(2)));
            t.sopra(dur * 0.18, 0.12, |x| (mistura(5200.0, 7600.0, x / 0.12) * k, 4.0, 0.22 * sino(x / 0.12)));
            // Quem toca a lâmina é o próprio ar: um sopro nos modos dela, sem pancada.
            let ar: Vec<f32> = (0..2900).map(|i| t.d.mm(0.011) * sino(i as f32 / 2900.0)).collect();
            t.ressoa(dur * 0.25, &ar, &[(1890.0 * k, 0.5, 0.25), (2970.0 * k, 1.0, 0.45), (4480.0 * k, 1.0, 0.40), (6270.0 * k, 0.8, 0.30), (8600.0 * k, 0.5, 0.20)]);
        }
        Bloqueio => {
            // Chapa grossa: o braço segura o tranco, o metal responde torto, a faísca chia, e os rebites tremem.
            let treme = t.d.entre(0.05, 0.09);
            t.bate(0.0, 2.6, &[(96.0 * k, 0.8, 0.10), (178.0 * k, 0.5, 0.08)]);
            t.bate(0.0, 0.35, &[(382.0 * k, 0.50, 0.24), (627.0 * k, 0.46, 0.34), (1015.0 * k, 0.40, 0.38), (1590.0 * k, 0.34, 0.32), (2310.0 * k, 0.26, 0.26), (3420.0 * k, 0.18, 0.18), (5150.0 * k, 0.10, 0.10)]);
            t.sopra(0.0, 0.05, |x| (4200.0, 0.7, 0.8 * (-x / 0.007).exp()));
            t.bate(treme, 0.4, &[(1240.0 * k, 0.09, 0.09), (2790.0 * k, 0.07, 0.06)]);
        }
        Flecha => {
            // A corda solta e bate no arco; a flecha vai embora com as penas tremendo.
            let (f, pena, some) = (165.0 * k * k, t.d.entre(26.0, 46.0), t.d.entre(0.07, 0.15));
            t.canta(0.0, 0.16, |x| (f * (1.0 + 0.7 * (-x / 0.012).exp()), 0.7 * degrau(0.0, 0.002, x) * (-x / 0.035).exp()));
            t.bate(0.0, 0.6, &[(430.0 * k, 0.40, 0.035), (1020.0 * k, 0.34, 0.024), (2150.0 * k, 0.16, 0.014)]);
            t.sopra(0.012, 0.36, |x| (mistura(4300.0, 1500.0, (x / 0.36).sqrt()) * k, 2.2, 0.50 * degrau(0.0, 0.012, x) * (-x / some).exp() * degrau(0.36, 0.2, x) * (0.65 + 0.35 * (TAU * pena * x).sin())));
        }
        Estilingue => {
            t.range(0.0, 0.16, |x| mistura(38.0, 85.0, x / 0.16), &[(720.0 * k, 0.12, 0.02), (1350.0 * k, 0.08, 0.014)]);
            let f = 285.0 * k;
            t.canta(0.17, 0.42, |x| (f * (1.0 + 0.45 * (-x / 0.02).exp()) * (1.0 + 0.13 * (TAU * 15.0 * x).sin() * (-x / 0.16).exp()), 0.55 * degrau(0.0, 0.003, x) * (-x / 0.10).exp()));
            t.sopra(0.17, 0.22, |x| (mistura(2600.0, 900.0, x / 0.22), 1.6, 0.30 * sino((x / 0.22).sqrt())));
        }
        Tiro => {
            // Estalo de milésimos, o gás empurrando, o coice no ombro. Depois as paredes longe devolvem e o ferrolho bate.
            let cai = t.d.entre(0.022, 0.052);
            t.sopra(0.0, 0.012, |x| (5200.0, 0.4, 2.6 * (-x / 0.0016).exp()));
            t.estronda(0.0, 0.24, |x| (mistura(700.0, 7000.0, (-x / 0.018).exp()) * k * k, 1.7 * (-x / cai).exp()));
            t.canta(0.0, 0.18, |x| (mistura(58.0, 210.0, (-x / 0.016).exp()) * k * k, 1.1 * degrau(0.0, 0.002, x) * (-x / 0.05).exp()));
            t.amassa(3.0);
            let mut x = 0.0;
            for v in [0.13, 0.08, 0.05] {
                x += t.d.entre(0.05, 0.13);
                t.estronda(x, 0.35, |x| (1500.0 * k, v * degrau(0.0, 0.012, x) * (-x / 0.09).exp()));
            }
            t.bate(0.115, 0.3, &[(1900.0 * k, 0.05, 0.025), (3150.0 * k, 0.04, 0.018)]);
        }
        Explosao => {
            // Estalo, massa de ar que vai se fechando, um empurrão que se sente no peito, e o que voou caindo de volta.
            t.sopra(0.0, 0.03, |x| (2600.0, 0.4, 2.2 * (-x / 0.005).exp()));
            if !v.is_multiple_of(2) {
                // Em dois tempos: o tanque vai atrás.
                let depois = if v == 1 { 0.11 } else { 0.30 };
                t.estronda(depois, 0.9, |x| (curva(&[(0.0, 2600.0), (0.9, 220.0)], x), 1.1 * degrau(0.0, 0.004, x) * (-x / 0.16).exp()));
            }
            t.estronda(0.0, 1.9, |x| (curva(&[(0.0, 5200.0), (0.07, 1700.0), (0.45, 480.0), (1.9, 130.0)], x) * k, 1.5 * (0.75 * (-x / 0.15).exp() + 0.25 * (-x / 0.55).exp())));
            t.canta(0.0, 0.8, |x| (mistura(36.0, 115.0, (-x / 0.07).exp()) * k, 1.2 * degrau(0.0, 0.004, x) * (-x / 0.24).exp()));
            t.amassa(2.4);
            for _ in 0..11 {
                let (x, f) = (0.28 + 1.15 * t.d.f(), t.d.entre(240.0, 1300.0));
                let v = 0.10 * t.d.entre(0.4, 1.0) * (1.6 - x);
                t.toco(x, f, v);
            }
            t.graos(0.2, 1.3, 40, (900.0, 5200.0), 0.07);
        }
        Feitico => {
            // Junta força subindo em espiral, solta, e o acorde fica brilhando no ar.
            let notas: [f32; 4] = [[67.0, 74.0, 79.0, 83.0], [71.0, 76.0, 79.0, 86.0], [69.0, 74.0, 81.0, 86.0], [67.0, 71.0, 76.0, 83.0]][v % 4];
            let carga = t.d.entre(0.26, 0.34);
            t.sopra(0.0, carga + 0.10, |x| (mistura(500.0, 5200.0, (x / carga).powi(2)) * (1.0 + 0.25 * (TAU * 11.0 * x).sin()), 3.5, 0.50 * sino((x / (carga + 0.10)).powf(1.6))));
            t.canta(0.0, carga + 0.05, |x| (hz(notas[0]) * 2f32.powf(x / carga - 1.0) * (1.0 + 0.03 * (TAU * 13.0 * x).sin()), 0.30 * sino((x / (carga + 0.05)).powf(1.5))));
            t.estronda(carga, 0.35, |x| (mistura(300.0, 2600.0, (-x / 0.05).exp()), 0.5 * (-x / 0.07).exp()));
            for (i, n) in notas.into_iter().enumerate() {
                t.nota(carga + 0.022 * i as f32, Inst::Eletrico, n, 0.9, 0.7);
                t.nota(carga + 0.12 + 0.07 * i as f32, Inst::Caixinha, notas[3 - i] + 12.0, 0.3, 0.42 - 0.07 * i as f32);
            }
            t.sopra(carga, 0.9, |x| (6400.0 * (1.0 + 0.2 * (TAU * 7.0 * x).sin()), 2.0, 0.08 * (-x / 0.3).exp() * degrau(0.9, 0.4, x)));
            t.ecoa(1.3, 0.35);
        }
        Acerto => {
            // Coco oco, e o galo que sobe na testa.
            t.bate(0.0, 1.1, &[(515.0 * k, 0.6, 0.075), (1140.0 * k, 0.36, 0.045), (1980.0 * k, 0.1, 0.02), (240.0 * k, 0.2, 0.05)]);
            t.canta(0.07, 0.26, |x| (mistura(250.0, 560.0, (x / 0.26).sqrt()) * k * (1.0 + 0.06 * (TAU * 24.0 * x).sin()), 0.09 * sino(x / 0.26)));
        }
        Dano => {
            // Soco no corpo, o estalo do que protegia, e a dor: uma nota que desce tremendo. Sem voz, serve a qualquer um.
            t.bate(0.0, 2.4, &[(112.0 * k, 1.0, 0.09), (214.0 * k, 0.65, 0.06), (460.0 * k, 0.35, 0.035)]);
            t.sopra(0.0, 0.08, |x| (1700.0 * k, 0.7, 0.9 * (-x / 0.012).exp()));
            t.canta(0.012, 0.26, |x| (mistura(440.0, 150.0, (x / 0.26).powf(0.6)) * k * (1.0 + 0.05 * (TAU * 31.0 * x).sin()), 0.45 * degrau(0.0, 0.006, x) * (-x / 0.09).exp()));
            t.amassa(1.8);
        }
        Morte => {
            // Pancada, a nota despenca perdendo o fôlego, o ar escapa, e o corpo encosta no chão.
            let dur = t.d.entre(0.62, 0.78);
            t.bate(0.0, 3.0, &[(94.0 * k, 0.8, 0.11), (185.0 * k, 0.5, 0.07)]);
            t.sopra(0.0, 0.06, |x| (1500.0 * k, 0.7, 0.6 * (-x / 0.012).exp()));
            t.canta(0.02, dur, |x| {
                let y = x / dur;
                (curva(&[(0.0, 540.0), (0.18, 460.0), (1.0, 92.0)], y) * k * (1.0 + 0.06 * (TAU * (11.0 - 3.0 * y) * x).sin()), 0.55 * degrau(0.0, 0.01, x) * degrau(1.0, 0.35, y))
            });
            t.sopra(0.08, dur, |x| (mistura(2100.0, 380.0, x / dur), 0.9, 0.28 * sino((x / dur).powf(0.5))));
            t.bate(dur, 5.5, &[(74.0 * k, 0.55, 0.12), (139.0 * k, 0.25, 0.07)]);
            t.graos(dur, 0.22, 10, (900.0, 3600.0), 0.16);
        }
        Fuga => {
            for i in 0..13 {
                let x = i as f32 * (0.074 + 0.0006 * i as f32);
                passo(t, x, 1.5 * k * if i % 2 == 0 { 1.0 } else { 1.14 }, 0.8 * (-(i as f32) / 6.0).exp());
            }
            // "Fiuuu": some na esquina.
            t.canta(0.12, 0.62, |x| (mistura(1650.0, 520.0, degrau(0.05, 0.62, x)) * k, 0.10 * sino(x / 0.62)));
            t.sopra(0.12, 0.62, |x| (mistura(1650.0, 520.0, degrau(0.05, 0.62, x)) * k, 7.0, 0.10 * sino(x / 0.62)));
        }
        Roubo => {
            t.sopra(0.0, 0.14, |x| (mistura(700.0, 3300.0, (x / 0.14).powi(2)), 1.4, 0.4 * sino(x / 0.14)));
            for (i, n) in [64.0, 67.0, 71.0, 76.0].into_iter().enumerate() {
                t.nota(0.02 + 0.042 * i as f32, Inst::Pizz, n + [0.0, 2.0, -2.0][v % 3], 0.2, 0.75);
            }
            let f = 520.0 * k;
            t.risos(0.30, 3, 0.10, 1.46, VI, 0.35, |i, y| f * (1.0 + 0.08 * i) * (1.1 - 0.2 * y));
        }

        // ---- Bichos, tempo e mar ----
        Coruja => {
            let f = 388.0 * k;
            hu(t, 0.0, 0.17, f, 0.45);
            if !v.is_multiple_of(3) {
                hu(t, 0.30, 0.15, f, 0.4);
            }
            hu(t, 0.52, 0.52, f, 0.6);
        }
        Sapo => {
            // Um só comprido, dois, três, e quatro apressados.
            let (f, n, dur) = [(60.0, 1, 0.34), (68.0, 2, 0.20), (64.0, 3, 0.18), (74.0, 4, 0.13)][v % 4];
            for i in 0..n {
                t.boca(i as f32 * (dur + 0.11), dur, 1.2, |x| Boca {
                    f0: f * mistura(0.85, 1.35, x / dur),
                    voz: sino((x / dur).powf(0.7)).powf(0.8),
                    f: entre_vogais([420.0, 980.0, 2300.0], [610.0, 1420.0, 2500.0], x / dur),
                    aspereza: 0.35,
                    ..Default::default()
                });
            }
        }
        Relincho => {
            // Sobe num grito, desce tremendo cada vez mais, e bufa pelos beiços. Cavalo canta duas notas de uma vez: a da
            // garganta e um apito por cima.
            let (f, dur, treme) = (430.0 * k, t.d.entre(1.25, 1.55), t.d.entre(10.5, 13.0));
            let nota = |x: f32| f * curva(&[(0.0, 0.8), (0.09, 1.7), (0.22, 2.05), (0.55, 1.7), (1.0, 0.8)], x / dur) * (1.0 + 0.075 * degrau(0.12, 0.35, x / dur) * (TAU * treme * x).sin());
            let pulsa = |x: f32| 1.0 - 0.65 * degrau(0.15, 0.4, x / dur) * (0.5 + 0.5 * (TAU * treme * x + 0.8).sin());
            t.boca(0.0, dur, 0.92, |x| Boca {
                f0: nota(x),
                voz: 0.9 * degrau(0.0, 0.05, x) * degrau(dur, dur * 0.72, x) * pulsa(x),
                sopro: 0.30 * degrau(dur, dur * 0.8, x) * pulsa(x),
                f: entre_vogais(VE_ABERTO, VE, x / dur),
                nariz: 0.25,
                aspereza: 0.35,
                ..Default::default()
            });
            t.canta(0.05, dur * 0.75, |x| (nota(x + 0.05) * 2.94, 0.045 * sino(x / (dur * 0.75)) * pulsa(x + 0.05)));
            bufa(t, dur + 0.04, 0.42, 26.0, 0.30);
        }
        Rugido => {
            // Duas gargantas grandes que não combinam, o peito cheio de ar, e tudo passando do ponto.
            let (f, dur) = (92.0 * k, [1.9, 1.35, 1.65][v % 3] * t.d.entre(0.95, 1.05));
            let melodia: [f32; 4] = [[0.8, 1.4, 1.2, 0.6], [1.25, 1.0, 1.45, 0.75], [0.7, 0.95, 1.5, 0.5]][v % 3];
            // De uma vez; ameaça e depois solta; vem crescendo.
            let folego: &[(f32, f32)] = [&[(0.0, 0.0), (0.10, 1.0), (0.55, 0.85), (1.0, 0.0)][..], &[(0.0, 0.0), (0.08, 0.7), (0.24, 0.22), (0.36, 1.0), (0.6, 0.8), (1.0, 0.0)], &[(0.0, 0.1), (0.2, 0.35), (0.55, 1.0), (0.75, 0.7), (1.0, 0.0)]][v % 3];
            let forca = |x: f32| curva(folego, x / dur);
            for (abaixo, cabeca) in [(1.0, 0.66), (0.67, 0.58)] {
                t.boca(0.0, dur, cabeca, |x| Boca {
                    f0: f * abaixo * curva(&[(0.0, melodia[0]), (0.14, melodia[1]), (0.5, melodia[2]), (1.0, melodia[3])], x / dur),
                    voz: forca(x),
                    sopro: 0.7 * forca(x),
                    f: if x < dur * 0.3 { entre_vogais(VO, VA, x / (dur * 0.3)) } else { entre_vogais(VA, VO_ABERTO, (x / dur - 0.3) / 0.7) },
                    aspereza: 1.0,
                    ..Default::default()
                });
            }
            let rasga = t.d.entre(22.0, 33.0);
            t.sopra(0.0, dur, |x| (1700.0, 0.4, 0.30 * forca(x) * (0.35 + 0.65 * (TAU * rasga * x).sin().max(0.0))));
            t.amassa(2.6);
        }
        Trovao => {
            // O raio rasga em vários estalos, e o estrondo rola pelas nuvens em ondas que chegam cada vez de mais longe.
            let mut x = 0.0;
            while x < 0.34 {
                let (hz, forca, cai) = (t.d.entre(1200.0, 4200.0), t.d.entre(0.3, 1.2) * (1.0 - 2.2 * x), t.d.entre(0.006, 0.022));
                t.sopra(x, 0.09, |y| (hz, 0.5, forca * (-y / cai).exp()));
                // Em cachos: a pausa é sorteada na razão, de 4 a 100 ms.
                x += 0.004 * 25f32.powf(t.d.f());
            }
            let ondas: [(f32, f32, f32); 6] = std::array::from_fn(|i| (0.02 + 0.52 * i as f32 + t.d.f() * 0.25, t.d.entre(0.5, 1.0) / (1.0 + 0.45 * i as f32), t.d.entre(0.22, 0.45)));
            let rola = |y: f32| ondas.iter().map(|&(ini, v, cai)| if y > ini { v * degrau(0.0, 0.05, y - ini) * (-(y - ini) / cai).exp() } else { 0.0 }).sum::<f32>();
            t.estronda(0.0, 4.2, |y| (curva(&[(0.0, 1500.0), (0.35, 520.0), (4.2, 130.0)], y) * k, 1.1 * rola(y)));
            t.amassa(2.0);
        }
        Onda => {
            // Cresce de longe, quebra, e a espuma volta chiando pela areia.
            let (quebra, volta) = [(1.1, 2.4), (1.6, 2.9), (0.75, 1.7)][v % 3];
            let quebra = quebra * t.d.entre(0.93, 1.07);
            t.estronda(0.0, quebra + volta, |x| (curva(&[(0.0, 260.0), (quebra, 1000.0), (quebra + 0.25, 2100.0), (quebra + volta, 350.0)], x) * k, curva(&[(0.0, 0.07), (quebra * 0.8, 0.30), (quebra + 0.10, 0.75), (quebra + volta * 0.4, 0.25), (quebra + volta, 0.0)], x)));
            t.sopra(quebra - 0.6, volta + 1.1, |x| (mistura(5600.0, 2600.0, x / (volta + 1.1)), 0.5, 0.46 * degrau(0.0, 0.78, x).powi(2) * (1.0 - x / (volta + 1.1)).powi(2)));
            t.graos(quebra + 0.4, volta, 70, (2600.0, 8200.0), 0.10);
        }
    }
}

/// Uma batida da mariposa: a asa empurra o ar para baixo e volta mais leve. É o único som mole do jogo: não tem estalo.
fn asa(t: &mut Tela, x: f32, k: f32, v: f32) {
    t.estronda(x, 0.17, |y| (mistura(620.0, 230.0, y / 0.17) * k, v * sino((y / 0.17).powf(0.6)).powi(2)));
    t.canta(x, 0.14, |y| (mistura(104.0, 62.0, y / 0.14) * k, 0.5 * v * sino((y / 0.14).powf(0.7)).powi(2)));
    t.estronda(x + 0.095, 0.09, |y| (360.0 * k, 0.38 * v * sino(y / 0.09).powi(2)));
}

/// Passo na terra: calcanhar, ponta e uma folha.
fn passo(t: &mut Tela, x: f32, k: f32, v: f32) {
    let (f, gira) = (t.d.entre(98.0, 124.0) * k, t.d.entre(0.022, 0.034));
    t.bate(x, 4.0, &[(f, 0.62 * v, 0.05), (f * 2.3, 0.46 * v, 0.03)]);
    t.sopra(x, 0.05, |y| (640.0 * k, 0.6, 0.22 * v * degrau(0.0, 0.004, y) * (-y / 0.012).exp()));
    t.sopra(x + gira, 0.06, |y| (1250.0 * k, 0.7, 0.14 * v * degrau(0.0, 0.006, y) * (-y / 0.014).exp()));
    t.graos(x, 0.07, 3, (1500.0, 4200.0), 0.16 * v);
}

/// Pio de coruja: sopro redondo, quase flauta.
fn hu(t: &mut Tela, x: f32, dur: f32, f: f32, v: f32) {
    let nota = |y: f32| f * (0.94 + 0.08 * sino(y / dur * 0.8));
    t.canta(x, dur, |y| (nota(y), v * sino(y / dur).powf(0.6)));
    t.sopra(x, dur, |y| (nota(y), 3.5, 0.30 * v * sino(y / dur).powf(0.6)));
}

/// Ar soltando os beiços: "pu-pu-pu-puff", cada vez mais espaçado e mais fraco.
fn bufa(t: &mut Tela, ini: f32, dur: f32, ritmo: f32, v: f32) {
    let mut x = 0.0;
    while x < dur {
        let forca = v * (1.0 - 0.8 * x / dur);
        t.canta(ini + x, 0.07, |y| (mistura(190.0, 120.0, y / 0.07), forca * degrau(0.0, 0.004, y) * (-y / 0.018).exp()));
        t.sopra(ini + x, 0.05, |y| (780.0, 0.8, forca * 0.8 * (-y / 0.012).exp()));
        x += mistura(1.0, 2.2, x / dur) / ritmo;
    }
}

/// Ronco: puxa o ar com o céu da boca batendo, para um instante, e solta num assobio que sobe e cai.
fn ronco(t: &mut Tela, v: usize, k: f32) {
    // Do velho de barriga ao caçula.
    let k = k * [1.0, 0.86, 1.05, 0.78, 1.3][v % 5];
    let (puxa, pausa, solta) = (t.d.entre(0.95, 1.2), t.d.entre(0.10, 0.2), t.d.entre(0.95, 1.2));
    let ritmo = t.d.entre(27.0, 34.0) * k.sqrt();
    let mut seco = vec![0.0f32; (puxa * TAXA) as usize];
    let (mut fase, mut forca, mut erro) = (0.0, 1.0, 1.0);
    let mut ar = Polo::novo(3800.0, TAXA);
    for (i, o) in seco.iter_mut().enumerate() {
        let x = i as f32 / TAXA / puxa;
        fase += ritmo * erro * (0.82 + 0.45 * x) / TAXA;
        if fase >= 1.0 {
            fase -= 1.0;
            erro = t.d.entre(0.84, 1.2);
            forca = t.d.entre(0.55, 1.0);
        }
        // Cada batida: o palato abre de uma vez e o ar passa raspando.
        let abre = degrau(0.0, 0.05, fase) * (-fase * 4.5).exp();
        let cresce = (0.04 + degrau(0.0, 0.75, x).powf(0.8)) * degrau(1.0, 0.93, x);
        *o = ar.baixa(t.d.mm(1.0) * 0.9 + 0.8 * degrau(0.0, 0.1, fase) * (1.0 - fase)) * (abre * forca + 0.035) * cresce;
    }
    let mut s = vec![0.0; seco.len()];
    for (hz, q, g) in [(270.0, 2.6, 0.9), (610.0, 4.5, 1.7), (1230.0, 5.0, 1.5), (2350.0, 4.0, 0.8)] {
        let mut f = Filtro::novo(hz * k, q, TAXA);
        s.iter_mut().zip(&seco).for_each(|(o, x)| *o += g * 2.8 * f.faixa(*x));
    }
    apagar(&mut s, 15.0, TAXA);
    t.cola(0.0, &s);

    let ini = puxa + pausa;
    let nota = |x: f32| k.powf(0.4) * curva(&[(0.0, 1350.0), (0.35, 1780.0), (0.6, 1560.0), (1.0, 820.0)], x / solta) * (1.0 + 0.012 * (TAU * 6.5 * x).sin());
    t.sopra(ini, solta, |x| (curva(&[(0.0, 700.0), (0.4, 1000.0), (1.0, 520.0)], x / solta) * k, 0.9, 0.12 * sino((x / solta).powf(0.6))));
    if v % 5 == 2 {
        // Este solta pelos beiços.
        return bufa(t, ini, solta * 0.8, 13.0, 0.34);
    }
    t.canta(ini, solta, |x| (nota(x), 0.13 * sino((x / solta).powf(0.75)).powf(1.5)));
    t.sopra(ini, solta, |x| (nota(x), 14.0, 0.16 * sino((x / solta).powf(0.75)).powf(1.5)));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_efeito_e_limpo_e_cada_variante_e_outra() {
        for &e in Efeito::TODOS {
            let todas: Vec<Vec<f32>> = (0..variantes(e)).map(|v| sintetizar(e, v)).collect();
            for (v, s) in todas.iter().enumerate() {
                let pico = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                assert!(s.iter().all(|x| x.is_finite()), "{e:?} {v}: número inválido");
                assert!((0.004..db(-6.0)).contains(&pico), "{e:?} {v}: pico {pico}");
                let meio = s.iter().sum::<f32>() / s.len() as f32;
                assert!(meio.abs() < 0.002, "{e:?} {v}: fora do centro {meio}");
                assert!(s[0].abs() < 0.02 && s.last().unwrap().abs() < 0.002, "{e:?} {v}: estala na ponta");
                let seg = s.len() as f32 / TAXA;
                assert!((0.02..7.5).contains(&seg), "{e:?} {v}: {seg} s");
            }
            for (a, x) in todas.iter().enumerate() {
                for y in &todas[a + 1..] {
                    let (dif, soma) = x.iter().zip(y).fold((0.0, 0.0), |s, (p, q)| (s.0 + (p - q) * (p - q), s.1 + p * p + q * q));
                    assert!(dif > soma * 0.02, "{e:?}: duas variantes iguais");
                }
            }
        }
    }

    /// Cada aviso deixa lugar para o outro: o sino mora acima dos apitos, e a puxada da onda se cala antes da pancada, que o
    /// jogo dá aos três segundos.
    #[test]
    fn aviso_nao_cobre_aviso() {
        let grave = |e| {
            let (s, mut f) = (sintetizar(e, 0), [Filtro::novo(1150.0, 0.7, TAXA); 2]);
            let baixo: f32 = s.iter().map(|x| f.iter_mut().fold(*x, |x, f| f.baixa(x)).powi(2)).sum();
            baixo / s.iter().map(|x| x * x).sum::<f32>()
        };
        let [sino, apito, chamado] = [Sino, Apito, Chamado].map(grave);
        assert!(sino < 0.1 && apito > 0.7 && chamado > 0.7, "embaixo: sino {sino}, apito {apito}, chamado {chamado}");
        assert!((0..variantes(OndaPuxa)).all(|v| (2.6..2.9).contains(&(sintetizar(OndaPuxa, v).len() as f32 / TAXA))));
    }
}
