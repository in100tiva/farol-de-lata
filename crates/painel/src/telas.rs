//! As telas de menu: carregando, título, pausa e opções.
use crate::estilo::*;
use crate::gravura::*;
use crate::pecas::*;
use crate::{Aberto, Opcoes, Painel, Pedido, Resumo, SURDA};
use simula::{Mundo, NOITES, Peca};
use tela::*;

/// Gestos e teclas que a pausa ensina.
const CONTROLES: [(&[&str], &str); 4] = [
    (&["Mouse"], "Aponta a luz"),
    (&["Mexer o mouse", "Clique"], "Dá manivela no escuro"),
    (&["F", "F11"], "Modo foto e tela cheia"),
    (&["Espaço", "Esc"], "Pausa"),
];

const TAMANHOS: [f32; 4] = [0.85, 1.0, 1.2, 1.4];

/// A primeira abertura, enquanto os modelos são esculpidos: a tampa passando pelo rolo da prensa. `f` de 0 a 1.
pub fn carregando(t: &mut Tela, f: f32, texto: &str) {
    t.liso(ret(0.0, 0.0, t.w, t.h), 0.0, NOITE);
    let c = tampa(t, Ret::em_volta(vec2(t.w * 0.5, t.h * 0.42), 860.0, 470.0));
    t.chapa(c, &campo(CLARO));
    let f = t.mola(id("carregando"), f, 6.0).clamp(0.0, 1.0);
    let x = c.x + c.w * f;
    t.recortado(ret(c.x, c.y, c.w * f, c.h), |t| {
        t.tinta(c, &Tinta::nova(TINTA).com(Forma::Caixa, 7.0));
        let (pe, alta) = (vec2(c.x + 170.0, c.y + 330.0), 226.0);
        facho(t, lampada(pe, alta), vec2(c.dir() - 210.0, c.y + 250.0), 108.0, 1.0, 0.0);
        mar(t, ret(c.x, c.y + 300.0, c.w, c.h - 300.0), 76.0, CLARO, TINTA);
        peca(t, Peca::Boia, vec2(c.dir() - 120.0, c.y + 290.0), 116.0, 1.0);
        peca(t, Peca::Bote, vec2(c.dir() - 330.0, c.y + 330.0), 150.0, 1.0);
        farol(t, pe, alta, 1.0);
    });
    // O rolo: preto, com ponta de latão, e um risco de tinta que dá a volta nele enquanto há trabalho.
    let rolo = ret(x - 25.0, c.y - 46.0, 50.0, c.h + 92.0);
    for y in [rolo.y - 26.0, rolo.baixo() - 6.0] {
        t.pano(ret(x - 9.0, y, 18.0, 32.0), &latao(Forma::Caixa, 4.0));
    }
    t.pano(rolo, &Pano { bisel: 20.0, raio: 5.0, sombra: 18.0, ..laca() });
    for k in 0..3 {
        let a = t.t * 1.8 + k as f32 * 2.1;
        if a.cos() > 0.0 {
            t.liso(ret(x - a.sin() * 23.0 - 1.5, rolo.y + 4.0, 3.0 * a.cos() + 0.5, rolo.h - 8.0), 1.0, alfa(ACESO, 0.75));
        }
    }
    let y = rolo.baixo() + 78.0;
    t.texto(vec2(t.w * 0.5, y), &titulo(30.0, GIZ).meio(), texto);
    // Só na primeira vez demora tanto que alguém leia isto.
    let calma = ((t.t - 3.0) / 0.2).clamp(0.0, 1.0);
    t.texto(vec2(t.w * 0.5, y + 34.0), &corpo(21.0, alfa(GIZ2, calma)).meio(), "Só a primeira vez demora. Nas outras é um piscar.");
}

/// O lado esquerdo da tampa: a noite impressa, com o farol desta altura. O facho vai para onde a mão está; sem ela, para
/// `descanso`, que é um lugar e o raio da luz nele. `ate` é a beira em que a luz acaba, quando ela segue por uma linha.
fn noite_do_lado(t: &mut Tela, c: Ret, larga: f32, alta: f32, descanso: (Vec2, f32), ate: f32) {
    let (pe, lado) = (vec2(c.x + larga * 0.5, c.baixo() - 88.0), ret(c.x, c.y, larga, c.h));
    t.chapa(c, &campo(CLARO));
    // Canto redondo só do lado da dobra: no meio da tampa a noite acaba reta.
    t.recortado(lado, |t| t.tinta(Ret { w: larga + 9.0, ..lado }, &Tinta::nova(TINTA).com(Forma::Caixa, 7.0)));
    lua(t, vec2(c.x + larga * 0.22, c.y + 52.0), 22.0, GIZ2);
    t.tinta(ret(c.x, pe.y - 22.0, larga, c.baixo() - pe.y + 22.0), &Tinta { padrao: Padrao::Ondas(54.0, GIZ2), ..Tinta::nova(TINTA) });
    let (alvo, raio) = mirado(t, "botão").unwrap_or(descanso);
    t.recortado(c, |t| facho(t, lampada(pe, alta), alvo, raio, LUZ, ate));
    t.recortado(lado, |t| farol(t, pe, alta, 1.0));
}

impl Painel {
    /// A beira da tampa aparece no pé da tela, debaixo do letreiro.
    pub(crate) fn pintar_titulo(&mut self, t: &mut Tela, gravado: Option<Resumo>, ped: &mut Vec<Pedido>) {
        let c = tampa(t, ret(40.0, t.h - 242.0, 640.0, 320.0));
        t.chapa(c, &campo(TINTA));
        mar(t, ret(c.x, t.h - 36.0, c.w, 90.0), 76.0, CLARO, TINTA);
        let (x, y) = (c.x + 24.0, t.h - 202.0);
        let (x2, w2) = (x + 386.0, 166.0);
        // A pergunta e a volta dela só ouvem depois de assentar, e fica texto onde a mão estava: o clique duplo não passa.
        let assentou = abre(t, id("pergunta"), self.novo) == f32::from(u8::from(self.novo));
        t.ouve = if assentou && self.entrou > SURDA { Ouve::Tudo } else { Ouve::Nada };
        if let Some(g) = gravado.filter(|_| self.novo) {
            let qual = if g.noite > NOITES { "já vencido".into() } else { format!("da noite {}", g.noite) };
            t.texto(vec2(x + 6.0, y + 42.0), &titulo(38.0, GIZ), "Começar outro jogo?");
            t.paragrafo(vec2(x + 6.0, y + 60.0), &corpo(22.0, GIZ2), &format!("O {qual} sai de cena. Fica uma cópia dele na pasta do jogo."), 350.0, 28.0);
            if botao(t, id("Voltar"), ret(x2, y + 12.0, w2, 60.0), &Botao { tam: 28.0, ..Botao::novo("Voltar", Peso::Volta) }) {
                self.novo = false;
            }
            if botao(t, id("Começar outro"), ret(x2, y + 98.0, w2, 52.0), &Botao { tam: 23.0, ..Botao::novo("Começar outro", Peso::Perigo) }) {
                self.novo = false;
                ped.push(Pedido::Novo);
            }
            return;
        }
        let grande = ret(x, y, 372.0, 84.0);
        if let Some(g) = gravado {
            let sub = if g.noite > NOITES { "O farol é seu".into() } else { format!("Noite {}, {}", g.noite, lanternas(g.lanternas)) };
            if botao(t, id("Continuar"), grande, &Botao { sub: &sub, tam: 36.0, ..Botao::novo("Continuar", Peso::Principal) }) {
                ped.push(Pedido::Continuar);
            }
            if botao(t, id("Novo jogo"), ret(x, y + 98.0, 372.0, 52.0), &Botao::novo("Novo jogo", Peso::Comum)) {
                self.novo = true;
            }
        } else if botao(t, id("Novo jogo"), ret(x, y + 33.0, 372.0, 100.0), &Botao { tam: 44.0, ..Botao::novo("Novo jogo", Peso::Principal) }) {
            ped.push(Pedido::Novo);
        }
        if botao(t, id("Opções"), ret(x2, y + 16.0, w2, 52.0), &Botao::novo("Opções", Peso::Comum)) {
            self.abrir(Aberto::Opcoes { da_pausa: false });
        }
        if botao(t, id("Sair"), ret(x2, y + 98.0, w2, 52.0), &Botao::novo("Sair", Peso::Comum)) {
            ped.push(Pedido::Sair);
        }
    }

    pub(crate) fn pintar_pausa(&mut self, t: &mut Tela, m: &Mundo, ped: &mut Vec<Pedido>) {
        let c = no_meio(t, 960.0, 560.0);
        let (x, y) = (c.x + 286.0, c.y + 112.0);
        let lugar = |k: usize| ret(x, y + k as f32 * 68.0, 282.0, 56.0);
        noite_do_lado(t, c, 236.0, 316.0, no_botao(lugar(0)), 0.0);
        let grande = titulo(58.0, TINTA);
        letreiro(t, vec2(x, c.y + 76.0), &grande, "Pausa");
        // À noite nada disso aparece: quem quer saber quantos ainda se pode perder para e olha aqui, no mesmo lugar da manhã.
        let mais = if m.perdidos > 0 { "mais " } else { "" };
        let resta = match m.folga().checked_sub(m.perdidos) {
            None => "O mar já levou demais.".into(),
            Some(0) => "Todo barco tem que chegar.".into(),
            Some(1) => format!("O mar só pode levar {mais}1 barco."),
            Some(n) => format!("O mar só pode levar {mais}{n} barcos."),
        };
        let depois = x + t.largura(&grande, "Pausa") + 28.0;
        t.texto(vec2(depois, c.y + 47.0), &titulo(30.0, TINTA), &format!("Noite {}", m.partida.noite + 1));
        t.texto(vec2(depois, c.y + 76.0), &corpo(21.0, TINTA), &resta);
        for (k, s) in ["Voltar ao jogo", "Opções", "Ir para o título", "Sair do jogo"].into_iter().enumerate() {
            let peso = if k == 0 { Peso::Principal } else { Peso::Comum };
            if botao(t, id(s), lugar(k), &Botao { tam: 27.0, ..Botao::novo(s, peso) }) {
                match k {
                    0 => self.abrir(Aberto::Nada),
                    1 => self.abrir(Aberto::Opcoes { da_pausa: true }),
                    2 => ped.push(Pedido::IrAoTitulo),
                    _ => ped.push(Pedido::Sair),
                }
            }
        }
        for (k, (teclas, frase)) in CONTROLES.into_iter().enumerate() {
            let (mut tx, ty) = (x + 330.0, y + 14.0 + k as f32 * 68.0);
            for s in teclas {
                tx += tecla(t, vec2(tx, ty), s) + 7.0;
            }
            t.texto(vec2(x + 331.0, ty + 36.0), &corpo(20.0, TINTA), frase);
        }
        t.paragrafo(vec2(x, c.baixo() - 104.0), &corpo(20.0, TINTA2), "Quem sai no meio da noite volta ao começo dela. A última manhã fica guardada.", c.dir() - x - 36.0, 27.0);
    }

    pub(crate) fn pintar_opcoes(&mut self, t: &mut Tela, o: &Opcoes, da_pausa: bool, ped: &mut Vec<Pedido>) {
        let c = no_meio(t, 980.0, 650.0);
        let (x, w) = (c.x + 244.0, c.w - 244.0 - 40.0);
        let linha = |k: usize| ret(x, c.y + 94.0 + k as f32 * 58.0, w, 54.0);
        let pronto = ret(c.dir() - 40.0 - 200.0, c.baixo() - 78.0, 200.0, 56.0);
        // Farol baixo: a lâmpada fica à altura do meio das linhas, e o facho alcança a de cima e a de baixo. Ele descansa na
        // última, que leva ao "Pronto".
        let ultima = beira(ret(x, pronto.y, w, pronto.h));
        noite_do_lado(t, c, 190.0, 236.0, ultima, c.dir() - 26.0);
        letreiro(t, vec2(x, c.y + 70.0), &titulo(54.0, TINTA), "Opções");
        let mut n = o.clone();
        for (k, nome) in ["Volume geral", "Música", "Efeitos"].into_iter().enumerate() {
            regua(t, linha(k), nome, &mut n.volumes[k]);
        }
        escolha(t, linha(3), "Qualidade da imagem", &["Leve", "Boa", "Linda"], &[23.0; 3], &mut n.qualidade);
        let mut qual = TAMANHOS.iter().rposition(|v| *v <= n.tamanho + 0.01).unwrap_or(0) as u8;
        escolha(t, linha(4), "Tamanho da interface", &["P", "M", "G", "GG"], &[18.0, 22.0, 27.0, 32.0], &mut qual);
        n.tamanho = TAMANHOS[qual as usize];
        chave(t, linha(5), "Tela cheia", "", &mut n.tela_cheia);
        chave(t, linha(6), "Relâmpago suave", "O raio clareia sem piscar forte.", &mut n.relampago_suave);
        if n != *o {
            ped.push(Pedido::Opcoes(n));
        }
        if t.aponta(id("Pronto"), pronto) {
            mirar(t, "botão", ultima);
        }
        if botao(t, id("Pronto"), pronto, &Botao { tam: 29.0, ..Botao::novo("Pronto", Peso::Principal) }) {
            self.abrir(if da_pausa { Aberto::Pausa } else { Aberto::Nada });
        }
    }
}
