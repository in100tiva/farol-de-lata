//! A manhã: como foi a noite e que peça levar. E o fim do jogo, quando a noite 24 passa.
use crate::estilo::*;
use crate::gravura::*;
use crate::pecas::*;
use crate::{Painel, Pedido, Vista};
use simula::{Mundo, Partida, Peca, Tipo};
use std::f32::consts::TAU;
use tela::*;

/// Segundos até a manhã obedecer: quem vinha clicando na manivela não leva uma peça sem querer.
const ASSENTA: f32 = 0.8;

/// Nome da peça e o que ela faz, para quem vai pagar com lanternas.
fn conta(p: Peca) -> (&'static str, &'static str) {
    match p {
        Peca::Lente => ("Lente", "O facho fica mais largo."),
        Peca::Rolamento => ("Rolamento", "A luz gira mais depressa."),
        Peca::Pavio => ("Pavio", "Dá corda mais depressa. Na mariposa também."),
        Peca::Vidro => ("Vidro", "A lâmpada aguenta mais uma onda por noite."),
        Peca::Boia => ("Boia", "Mais uma pedra perto fica acesa a noite toda."),
        Peca::Bote => ("Bote", "Salva a tripulação de mais um naufrágio por noite."),
    }
}
/// Quantos quadrinhos por fileira, e a largura da vaga de cada um, para `n` caberem nesta parede o maior possível.
fn parede(n: usize, cabe: Vec2) -> (usize, f32) {
    let vaga = |filas: usize| (cabe.x / n.div_ceil(filas) as f32).min(cabe.y / filas as f32 * QUADRO).min(190.0);
    // Entre dois tamanhos quase iguais, menos fileiras.
    let nota = |filas: usize| vaga(filas) * (1.0 - 0.06 * filas as f32);
    let filas = (1..=n.min(5)).max_by(|a, b| nota(*a).total_cmp(&nota(*b))).unwrap_or(1);
    (n.div_ceil(filas).max(1), vaga(filas))
}
/// Onde fica a peça `k` das `n` da bancada.
fn lugar(banca: Ret, k: usize, n: usize) -> Ret {
    let w = banca.w / 3.0;
    ret(banca.meio().x + (k as f32 - n as f32 * 0.5) * w + 6.0, banca.y, w - 16.0, banca.h)
}
/// Meio e lado do desenho de uma peça neste lugar. A levada cresce, com `foi` de 0 a 1.
fn desenho(r: Ret, foi: f32) -> (Vec2, f32) {
    // Ao lado dele o nome mais comprido precisa caber. O que sobra de altura fica em cima e embaixo.
    let lado = (r.h - 116.0).min(164.0 + 40.0 * foi).min(r.w * (0.53 + 0.2 * foi));
    (vec2(r.x, r.y + (r.h - 116.0 - lado) * 0.4) + lado * 0.5, lado)
}
/// Quanto a peça levada já cresceu, de 0 a 1, estes segundos depois do clique.
fn cresce(levou: f32) -> f32 {
    1.0 - (1.0 - (levou / 0.2).min(1.0)).powi(3)
}

/// Metade da frota do fim, de trás para a frente: a que distância do meio, em cristas; atrás de que fileira delas; e o tamanho
/// do barco. A outra metade é o espelho desta.
const FROTA: [(f32, usize, f32); 12] = [(3.5, 2, 0.80), (4.5, 2, 0.80), (5.5, 2, 0.80), (6.5, 2, 0.80), (7.5, 2, 0.80), (4.0, 5, 0.92), (5.0, 5, 0.92), (6.0, 5, 0.92), (7.0, 5, 0.92), (5.0, 9, 1.10), (7.0, 9, 1.10), (6.0, 13, 1.30)];
/// Largura da placa do fim.
const PLACA: f32 = 540.0;

impl Painel {
    /// Os barcos da noite na ordem em que apareceram, se cada um chegou e o tipo dele.
    fn da_noite(&self, m: &Mundo) -> Vec<(u32, bool, Tipo)> {
        let mut v: Vec<_> = self.barcos.iter().map(|b| (b.0, b.1, self.tipos.get(&b.0).copied().unwrap_or(Tipo::Pesqueiro))).collect();
        // Quem ainda estava no mar achou o caminho com a luz do dia.
        v.extend(m.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa).map(|b| (b.id, true, b.tipo)));
        v.sort_unstable_by_key(|b| b.0);
        // Noite montada à mão, em prova, só tem os números: completa até eles.
        for (chegou, n) in [(true, m.salvos), (false, m.perdidos)] {
            let tem = v.iter().filter(|b| b.1 == chegou).count() as u32;
            v.extend((tem..n).map(|k| (k, chegou, Tipo::Pesqueiro)));
        }
        v
    }

    pub(crate) fn pintar_manha(&mut self, t: &mut Tela, v: &Vista, ped: &mut Vec<Pedido>) {
        let (m, p) = (v.m, v.partida);
        // E o segundo clique de quem levou uma peça não passa adiante.
        if self.entrou < ASSENTA || self.comprada.is_some() && self.levou < 0.35 {
            t.ouve = Ouve::Nada;
        }
        if p.venceu() {
            return self.pintar_fim(t, m, p, ped);
        }
        let (ganhou, barcos) = (m.fim == Some(true), self.da_noite(m));
        let c = no_meio(t, (t.w - 40.0).min(1340.0), (t.h - 36.0).min(900.0));

        // A noite é impressa em L: a faixa dos quadrinhos e a coluna do farol. No canto que sobra já é dia.
        let coluna = c.w * 0.2;
        let linha = c.y + c.h * if barcos.is_empty() { 0.26 } else { 0.46 };
        let dia = ret(c.x + coluna, linha, c.w - coluna, c.baixo() - linha);
        // O creme só vai onde se vê, e um pouco por baixo da noite, que tem os cantos redondos.
        t.recortado(ret(dia.x - 8.0, linha - 8.0, dia.w + 8.0, dia.h + 8.0), |t| t.chapa(c, &campo(CLARO)));
        for r in [ret(c.x, c.y, c.w, linha - c.y), ret(c.x, linha - 9.0, coluna, dia.h + 9.0)] {
            t.tinta(r, &Tinta::nova(TINTA).com(Forma::Caixa, 7.0));
        }
        // Noite perdida tem o mar mais alto e um sol sem cor.
        let (sobe, larga, tom) = if ganhou { (34.0, 68.0, MOSTARDA) } else { (52.0, 104.0, GASTA) };
        let (x, crista) = (c.x + 36.0, linha - sobe);
        let muro = ret(x, c.y + 92.0, c.w - 72.0, crista - 10.0 - c.y - 92.0);
        // Ele nasce à direita. Com poucos barcos os quadrinhos abrem lugar; com muitos, ele fica por baixo da última fileira.
        let (com_sol, sem) = (parede(barcos.len(), vec2(muro.w - 190.0, muro.h)), parede(barcos.len(), vec2(muro.w, muro.h)));
        let (por_fila, vaga) = if com_sol.1 >= 96.0 { com_sol } else { sem };
        let (alto, livre) = (barcos.len().div_ceil(por_fila) as f32 * vaga / QUADRO, c.dir() - x - por_fila as f32 * vaga);
        let ceu = crista + 6.0 - if barcos.is_empty() { c.y + 26.0 } else { muro.y };
        // Embaixo dos quadrinhos os raios sairiam cortados: ali só o disco aparece.
        let aberto = livre > 170.0;
        let (dista, raio, desce) = if aberto { ((livre * 0.5).min(190.0), (livre * 0.45).min(ceu / RAIOS), (muro.h - alto) * 0.4) } else { (190.0, ceu - alto - 6.0, 0.0) };
        // Os três pontos que faltam no sol e no mar são o risco preto na beira do creme.
        let (meio, raio) = (vec2(c.dir() - dista, crista + 6.0), raio.min(120.0));
        t.recortado(ret(c.x, c.y, c.w - 3.0, linha - c.y), |t| match aberto {
            true => sol(t, meio, raio, tom, c.dir() - 9.0),
            false if raio > 30.0 => lua(t, meio, raio, tom),
            false => {}
        });
        mar(t, ret(dia.x, crista, dia.w - 3.0, sobe + 26.0), larga, CLARO, TINTA);

        // Janela alta tem folga para a bancada respirar.
        let topo = if c.h > 800.0 { 74.0 } else { 64.0 };
        let banca = ret(dia.x + 28.0, linha + topo, dia.w - 56.0, dia.h - topo - 94.0);
        // A lâmpada fica abaixo do título da bancada, para o facho não passar por cima dele.
        let pe = vec2(c.x + coluna * 0.5, c.baixo() - 126.0);
        let alta = pe.y - banca.y;
        let (pecas, tem) = (p.bancada(), |q: &Peca| p.lanternas >= p.custo(*q));
        let onde = |k: usize| lugar(banca, k, pecas.len());
        // A luz vai na peça que a mão aponta. Sem ela, descansa na primeira que dá para levar.
        let descanso = pecas.iter().position(tem).map(|k| desenho(onde(k), 0.0));
        let mira = mirado(t, "peça").or(descanso.map(|(c, lado)| (c, lado * 0.53)));
        let ((alvo, raio), forca) = mira.map_or(((banca.meio(), 80.0), 0.0), |a| (a, LUZ));
        t.recortado(ret(c.x, linha, c.w, dia.h), |t| facho(t, lampada(pe, alta), alvo, raio, forca, 0.0));

        // Paga-se com a luz da parede: a poça no pé da torre encolhe com a peça que a mão aponta, e o saldo diz com quantas se fica.
        let aponta = |t: &Tela, k: usize| tem(&pecas[k]) && t.aponta(ident(conta(pecas[k]).0, 0), onde(k));
        let gasta = (0..pecas.len()).find(|k| aponta(t, *k)).map_or(0, |k| p.custo(pecas[k]));
        let claro = |lanternas: u32| Partida { lanternas, cascos: vec![], ..*p }.claro();
        // Cada jogo tem a sua mola: a primeira manhã de um jogo novo não vem contando das lanternas do antigo.
        let deste = |nome| ident(nome, p.semente as u32);
        let clarao = t.mola(deste("clarão"), claro(p.lanternas - gasta) / claro(u32::MAX), 14.0);
        t.recortado(ret(c.x, c.y, coluna, c.h), |t| {
            rocha(t, pe, alta);
            poca(t, pe, coluna * 0.46 * clarao);
            // A lâmpada só apaga quando há peça na bancada e nenhuma se pode pagar.
            torre(t, pe, alta, if pecas.is_empty() { 1.0 } else { (forca / LUZ).min(1.0) });
            // A rocha some no preto, para as lanternas que se tem se lerem à altura das etiquetas de preço.
            t.tinta(ret(c.x, c.baixo() - 122.0, coluna, 130.0), &Tinta { padrao: Padrao::Reticula(-0.4, 4.0), ..Tinta::nova(TINTA) });
        });
        let (n, pulo) = numero(t, deste("lanternas"), p.lanternas);
        lanterna(t, vec2(pe.x - 60.0, c.baixo() - 46.0), 66.0, 1.0);
        t.texto(vec2(pe.x - 24.0, c.baixo() - 43.0 - pulo), &titulo(50.0, GIZ), &milhar(n));
        let (cor, sobra) = match p.lanternas - gasta {
            1 if gasta == 0 => (GIZ2, "lanterna".into()),
            _ if gasta == 0 => (GIZ2, "lanternas".into()),
            0 => (GIZ, "vão todas".into()),
            1 => (GIZ, "fica 1".into()),
            n => (GIZ, format!("ficam {}", milhar(n))),
        };
        t.texto(vec2(pe.x - 23.0, c.baixo() - 18.0), &corpo(20.0, cor), &sobra);

        let grande = titulo(62.0, CLARO);
        let nome = if ganhou { "Amanheceu" } else { "O mar levou demais" };
        letreiro(t, vec2(x, c.y + 70.0), &grande, nome);
        let depois = x + t.largura(&grande, nome) + 28.0;
        let (quantos, de_que, regra) = frase(m, p);
        let larga = t.texto(vec2(depois, c.y + 42.0), &titulo(36.0, CLARO), &quantos);
        t.texto(vec2(depois + larga + 9.0, c.y + 42.0), &corpo(23.0, GIZ2), de_que);
        t.texto(vec2(depois, c.y + 70.0), &corpo(23.0, GIZ2), &regra);
        self.quadros(t, vec2(x, muro.y + desce), (por_fila, vaga), &barcos);

        let larga = t.texto(vec2(banca.x, linha + 46.0), &titulo(27.0, TINTA), &self.recado_da_bancada(p, descanso.is_some()));
        if pecas.iter().any(|q| tem(q) && claro(p.lanternas - p.custo(*q)) < claro(p.lanternas)) {
            t.texto(vec2(banca.x + larga + 24.0, linha + 46.0), &corpo(20.0, TINTA2), "Cada lanterna gasta escurece o mar em volta.");
        }
        self.bancada(t, banca, p, ped);

        let y = c.baixo() - 78.0;
        if botao(t, id("Ir para o título"), ret(dia.dir() - 28.0 - 300.0 - 24.0 - 190.0, y + 8.0, 190.0, 44.0), &Botao { tam: 21.0, ..Botao::novo("Ir para o título", Peso::Claro) }) {
            ped.push(Pedido::IrAoTitulo);
        }
        let segue = if ganhou { "Próxima noite" } else { "Repetir a noite" };
        if botao(t, id(segue), ret(dia.dir() - 28.0 - 300.0, y, 300.0, 60.0), &Botao { tam: 31.0, ..Botao::novo(segue, Peso::Principal) }) {
            ped.push(Pedido::Noite);
        }
    }

    /// Uma vaga por barco, pendurada nos trilhos na ordem em que eles apareceram.
    fn quadros(&self, t: &mut Tela, r: Vec2, (por_fila, vaga): (usize, f32), barcos: &[(u32, bool, Tipo)]) {
        let (alto, vao) = (vaga / QUADRO, (vaga * 0.09).max(4.0));
        for (f, fila) in barcos.chunks(por_fila).enumerate() {
            let y = r.y + f as f32 * alto;
            t.pano(ret(r.x - 8.0, y + vao * 0.5 + 2.0, fila.len() as f32 * vaga + 16.0 - vao, 5.0), &latao(Forma::Caixa, 2.5));
            for (k, barco) in fila.iter().enumerate() {
                // Um a um, depressa: a fila inteira entra em um segundo.
                let entra = ((self.entrou - 0.2 - (f * por_fila + k) as f32 * 0.018) / 0.14).clamp(0.0, 1.0);
                if entra > 0.0 {
                    let c = vec2(r.x + (k as f32 + 0.5) * vaga - vao * 0.5, y + alto * 0.5 - 10.0 * (1.0 - entra));
                    t.grupo(entra, Vec2::ZERO, |t| quadrinho(t, c, vaga - vao, *barco));
                }
            }
        }
    }

    fn recado_da_bancada(&self, p: &Partida, paga: bool) -> String {
        match p.lanternas {
            0 if self.comprada.is_some() => "Não sobrou lanterna para clarear o mar.".into(),
            1 if self.comprada.is_some() => "Sobrou 1 lanterna clareando o mar.".into(),
            n if self.comprada.is_some() => format!("Sobraram {} clareando o mar.", lanternas(n)),
            _ if p.comprou => "A peça de hoje já é do farol. Amanhã a bancada abre de novo.".into(),
            _ if p.noite == 0 => "Vença a primeira noite e a bancada abre.".into(),
            _ if p.bancada().is_empty() => "Não falta mais nada neste farol.".into(),
            _ if paga => "Leve uma peça para o farol".into(),
            _ => "Hoje não dá para nenhuma. As lanternas seguem clareando o mar.".into(),
        }
    }

    /// Três peças para levar uma. A levada vai para o meio e as outras saem. Sem escolha a fazer, mostra o que o farol tem.
    fn bancada(&mut self, t: &mut Tela, r: Ret, p: &Partida, ped: &mut Vec<Pedido>) {
        if !p.comprou {
            self.bancada = p.bancada().into_iter().map(|q| (q, p.custo(q).saturating_sub(p.lanternas))).collect();
        }
        if self.bancada.is_empty() || p.comprou && self.comprada.is_none() {
            return inventario(t, r, p);
        }
        self.levou = if self.comprada.is_some() { self.levou + t.dt } else { 0.0 };
        let (foi, n) = (cresce(self.levou), self.bancada.len());
        for (k, (q, falta)) in self.bancada.clone().into_iter().enumerate() {
            let (minha, lugar) = (self.comprada == Some(q), lugar(r, k, n));
            // Com o carimbo do lado, a levada fica no meio um pouco para a esquerda.
            let (opaco, anda) = if minha { (1.0, (r.meio().x - 86.0 - lugar.meio().x) * foi) } else { (1.0 - foi, 0.0) };
            if t.grupo(opaco, Vec2::ZERO, |t| mostrar(t, lugar.mais(vec2(anda, 0.0)), q, p, falta, minha.then_some(self.levou))) {
                self.comprada = Some(q);
                self.sons.push(som::Efeito::Conquista);
                ped.push(Pedido::Comprar(q));
            }
        }
    }

    /// A noite 24 passou: a tampa inteira impressa, com a frota ancorada dos dois lados do farol, um barco por noite.
    fn pintar_fim(&mut self, t: &mut Tela, m: &Mundo, p: &Partida, ped: &mut Vec<Pedido>) {
        let c = no_meio(t, (t.w - 40.0).min(1340.0), (t.h - 36.0).min(900.0));
        t.chapa(c, &campo(TINTA));
        let (pe, alta) = (vec2(c.meio().x, c.y + c.h * 0.60), c.h * 0.40);
        let (luz, agua) = (lampada(pe, alta), ret(c.x, c.y + c.h * 0.56, c.w, c.h * 0.44));
        // Raios em volta da lâmpada, um cheio e um de retícula, até onde o mar tapa.
        t.recortado(ret(c.x, c.y, c.w, agua.y + 46.0 - c.y), |t| {
            for k in 0..14 {
                let a = k as f32 / 14.0 * TAU + 0.224;
                let (d, longe) = (Vec2::from_angle(a), c.w * 0.8);
                let padrao = if k % 2 == 0 { Padrao::Reticula(0.9, 0.35) } else { Padrao::Reticula(0.35, 0.05) };
                t.tinta(Ret::em_volta(luz + d * longe * 0.5, longe * 0.30, longe), &Tinta { giro: (-d.x).atan2(d.y), padrao, ..Tinta::nova(ACESO).com(Forma::Gota(3.0), 0.0) });
            }
        });
        // A crista tem a medida da frota: cada barco fica atrás de uma.
        let crista = c.w / 16.0;
        mar(t, agua, crista, CLARO, TINTA);
        // O que está na água leva por cima, neste pedaço, o mesmo mar da fileira `n` para a frente: some o pé e não aparece emenda.
        let molhar = |t: &mut Tela, n: usize, meio: f32, larga: f32, alta: f32| {
            let r = ret(meio - larga * 0.5, agua.y + n as f32 * crista * 0.25, larga, alta);
            t.recortado(r, |t| onda(t, agua, n, crista, CLARO, TINTA));
        };
        let mut nomes = BARCOS.into_iter().cycle();
        let mut par = |t: &mut Tela, &(x, n, lado): &(f32, usize, f32)| {
            for (lado_do_mar, nome) in [-1.0, 1.0].into_iter().zip(&mut nomes) {
                let (p, lado) = (vec2(pe.x + lado_do_mar * x * crista, agua.y + n as f32 * crista * 0.25), lado * crista);
                t.impressa(Ret::em_volta(p - vec2(0.0, lado * 0.27), lado, lado), nome, 0.0, FORA);
                molhar(t, n, p.x, lado, lado * 0.24);
            }
        };
        let (tras, frente) = FROTA.split_at(5);
        tras.iter().for_each(|b| par(t, b));
        farol(t, pe, alta, 1.0);
        molhar(t, 4, pe.x, c.h * 0.72, c.h * 0.26);
        frente.iter().for_each(|b| par(t, b));

        let r = Ret::em_volta(vec2(pe.x, c.baixo() - 128.0), PLACA, 212.0);
        t.pano(r, &lata(CLARO).costurado(TINTA, 7.0, 0.0, 1.6));
        for (x, y) in [(18.0, 18.0), (r.w - 18.0, 18.0), (18.0, r.h - 18.0), (r.w - 18.0, r.h - 18.0)] {
            rebite(t, vec2(r.x + x, r.y + y), 12.0);
        }
        letreiro(t, vec2(pe.x, r.y + 66.0), &titulo(58.0, TINTA).meio(), "O farol é seu");
        let total = match m.salvos + m.perdidos {
            _ if self.frota > 0 => format!("{} barcos acharam o caminho.", milhar(self.frota)),
            // Jogo vencido e aberto de novo: da última noite só ficaram as lanternas.
            0 => format!("A parede guarda {}.", lanternas(p.lanternas)),
            n => format!("Na última noite, {} de {n} barcos.", m.salvos),
        };
        t.texto(vec2(pe.x, r.y + 100.0), &forte(23.0, TINTA).meio(), &total);
        t.texto(vec2(pe.x, r.y + 126.0), &corpo(20.0, TINTA2).meio(), "Vinte e quatro noites, e ninguém mais tem medo deste mar.");
        if botao(t, id("Ir para o título"), ret(pe.x - 140.0, r.baixo() - 72.0, 280.0, 54.0), &Botao { tam: 28.0, ..Botao::novo("Ir para o título", Peso::Principal) }) {
            ped.push(Pedido::IrAoTitulo);
        }
    }
}

/// Como foi a noite: a conta, que vai em letra grande; de que ela é; e quantos barcos o mar pode levar dali em diante, que é a
/// regra. Dizer quantos salvar erraria: com o mar cheio, os últimos da noite nem aparecem.
fn frase(m: &Mundo, p: &Partida) -> (String, &'static str, String) {
    let mut vem = m.clone();
    (vem.partida, vem.noite) = (p.clone(), simula::noite(p.noite));
    let (antes, agora, total) = (m.folga(), vem.folga(), m.salvos + m.perdidos);
    let pode = match agora {
        0 => format!("não pode levar nenhum dos {} barcos.", vem.noite.barcos),
        n => format!("só pode levar {n} dos {} barcos.", vem.noite.barcos),
    };
    // Quem abriu o jogo de novo cai direto na bancada: da noite que passou só ficaram as lanternas.
    if total == 0 {
        return (format!("Noite {}", p.noite + 1), "vem aí", format!("O mar {pode}"));
    }
    // Na noite perdida quem fala é o título: "O mar levou demais".
    let regra = match antes {
        _ if m.fim == Some(true) => format!("Na próxima, o mar {pode}"),
        _ if antes == agora => format!("Continua podendo levar só {agora}."),
        0 => format!("Não podia levar nenhum; agora pode {agora}."),
        _ => format!("Só podia levar {antes}; agora pode {agora}."),
    };
    (format!("{} de {total}", m.salvos), "barcos salvos", format!("Noite {}. {regra}", m.partida.noite + 1))
}

/// Uma peça: o desenho, o nome, o nível, o que ela faz e a etiqueta com o preço, ou com as lanternas que faltam para ele. A
/// levada, há `levou` segundos, cresce e ganha o carimbo. Devolve se foi levada agora.
fn mostrar(t: &mut Tela, r: Ret, q: Peca, p: &Partida, falta: u32, levou: Option<f32>) -> bool {
    let (nome, faz) = conta(q);
    let (custo, i) = (p.custo(q), ident(nome, 0));
    let (c, lado) = desenho(r, levou.map_or(0.0, cresce));
    let x = r.x + lado + 18.0;
    let l = titulo(33.0, TINTA);
    let l = if levou.is_some() { l } else { caber(t, l, conta(Peca::Rolamento).0, r.dir() - x - 10.0) };
    let nivel = format!("nível {} de {}", p.nivel(q), Peca::NIVEIS);

    // O facho só mostra onde a mão está. A peça que se pode levar acende inteira, do desenho até o fim do nome.
    let (apontada, raio) = (levou.is_some() || t.aponta(i, r), lado * 0.53);
    if apontada {
        mirar(t, "peça", (c, raio));
    }
    let acesa = abre(t, ident(nome, 700), apontada && falta == 0);
    let miudo = corpo(18.0, misto(TINTA2, TINTA, acesa));
    let fim = x + t.largura(&l, nome).max(t.largura(&miudo, &nivel)) + 24.0;
    t.tinta(ret(c.x - raio, c.y - raio, 2.0 * raio + (fim - c.x - raio) * acesa, 2.0 * raio), &Tinta::nova(alfa(ACESO, acesa)).com(Forma::Caixa, raio));

    peca(t, q, c, lado * 0.94, f32::from(u8::from(falta == 0)));
    t.texto(vec2(x, c.y - 16.0), &l, nome);
    niveis(t, vec2(x + 8.0, c.y + 5.0), p.nivel(q));
    t.texto(vec2(x, c.y + 38.0), &miudo, &nivel);
    t.paragrafo(vec2(r.x, c.y + lado * 0.5 + 9.0), &corpo(20.0, TINTA), faz, r.w, 25.0);

    if let Some(s) = levou {
        let bate = ((s - 0.2) / 0.12).clamp(0.0, 1.0);
        t.grupo(bate, vec2(0.0, -16.0 * (1.0 - bate)), |t| carimbo(t, vec2(fim + 74.0, c.y), "Já é do farol"));
        return false;
    }
    // Na bancada alta a etiqueta sobe um pouco, para ficar com a peça dela, e não com os botões do pé.
    let e = ret(r.x + 22.0, r.baixo() - 44.0 - (r.h - 116.0 - lado) * 0.25, (r.w - 22.0).min(232.0), 44.0);
    let escrito = match falta {
        0 => format!("Levar por {custo}"),
        1 => format!("Custa {custo}, falta 1"),
        n => format!("Custa {custo}, faltam {n}"),
    };
    // O robô acha pelo nome da peça; quem joga lê o preço. A vaga inteira acende debaixo da mão, então ela inteira obedece.
    let levou = botao_com(t, i, e, &Botao { tam: 23.0, ligado: falta == 0, area: Some(r), ..Botao::novo(&escrito, Peso::Etiqueta) }, nome);
    let prego = vec2(r.x + 6.0, e.y - 4.0);
    t.cordao(prego, vec2(prego.x + 2.0, e.meio().y + 4.0), vec2(e.x + 16.0, e.meio().y), 2.4, BARBANTE);
    rebite(t, prego, 11.0);
    levou
}
/// Um rebite por nível que a peça já tem, e o furo dos que faltam.
fn niveis(t: &mut Tela, p: Vec2, nivel: u8) {
    for n in 0..Peca::NIVEIS {
        let c = p + vec2(22.0 * n as f32, 0.0);
        t.tinta(Ret::em_volta(c, 15.0, 15.0), &Tinta { traco: 2.0, ..Tinta::nova(TINTA2).com(Forma::Redondo, 0.0) });
        if n < nivel {
            rebite(t, c, 16.0);
        }
    }
}
/// O que o farol já tem, em miúdo, quando não há o que escolher.
fn inventario(t: &mut Tela, r: Ret, p: &Partida) {
    let vaga = r.w / Peca::TODAS.len() as f32;
    let lado = (vaga * 0.80).min(r.h - 74.0);
    let y = r.y + (r.h - lado - 74.0) * 0.35;
    for (k, q) in Peca::TODAS.into_iter().enumerate() {
        let c = vec2(r.x + (k as f32 + 0.5) * vaga, y + lado * 0.5 + 6.0);
        peca(t, q, c, lado, f32::from(p.nivel(q).min(1)));
        t.texto(vec2(c.x, y + lado + 36.0), &titulo(25.0, TINTA).meio(), conta(q).0);
        niveis(t, vec2(c.x - 22.0, y + lado + 57.0), p.nivel(q));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_quadrinho_cabe_na_parede_e_se_ve() {
        // A menor parede que a manhã tem, com o mar alto da noite perdida.
        let cabe = vec2(919.0, 166.0);
        for n in 1..=45 {
            let (por_fila, vaga) = parede(n, cabe);
            assert!(por_fila as f32 * vaga <= cabe.x + 0.1 && n.div_ceil(por_fila) as f32 * vaga / QUADRO <= cabe.y + 0.1, "{n} não cabem");
            assert!(vaga > 60.0, "{n} ficam com {vaga} pontos");
        }
        assert_eq!(parede(8, vec2(1228.0, 260.0)).0, 8, "oito cabem numa fila só");
    }

    #[test]
    fn a_frota_do_fim_tem_um_barco_por_noite_e_nenhum_some() {
        assert_eq!(2 * FROTA.len(), simula::NOITES);
        // Na janela larga, na baixa e na estreita. O desenho do barco não chega à beira do quadrado dele.
        for c in [vec2(1300.0, 860.0), vec2(1291.0, 695.0), vec2(991.0, 727.0)] {
            let crista = c.x / 16.0;
            for (k, (x, n, lado)) in FROTA.into_iter().enumerate() {
                let (x, meio) = (x * crista, lado * crista * 0.46);
                assert!(x - meio > 180.0, "o barco {k} some atrás da torre");
                assert!(x - meio > PLACA * 0.5 || c.y * 0.56 + n as f32 * crista * 0.25 < c.y - 234.0, "o barco {k} some atrás da placa");
                assert!(x + meio < c.x * 0.5, "o barco {k} sai da tampa");
                assert!(FROTA[k + 1..].iter().all(|o| o.1 != n || (o.0 * crista - x).abs() > 2.0 * meio), "o barco {k} bate no vizinho");
            }
        }
    }

    #[test]
    fn cada_tipo_de_barco_tem_o_quadrinho_dele() {
        use simula::Evento::*;
        let mut p = Painel::default();
        for (id, tipo) in [(3, Tipo::Lancha), (1, Tipo::Pesqueiro), (0, Tipo::Cargueiro), (2, Tipo::Espelho)] {
            p.evento(&Mostrou { id, tipo });
            p.evento(&Salvou { id, lanternas: 1 });
        }
        p.evento(&Sumiu(4));
        let mut m = Mundo::novo(Partida::nova(3));
        (m.salvos, m.perdidos) = (4, 1);
        let parede: Vec<_> = p.da_noite(&m).into_iter().map(|b| (retrato(b.0, b.2), b.1)).collect();
        assert_eq!(parede, [("ico_cargueiro", true), ("ico_barco2", true), ("ico_espelho", true), ("ico_lancha", true), ("ico_barco2", false)]);
    }

    #[test]
    fn a_frase_diz_a_regra_que_o_mar_cobra() {
        let conta = |noite, antes, perdidos| {
            let mut m = Mundo::novo(Partida { noite, derrotas: antes, ..Partida::nova(3) });
            (m.salvos, m.perdidos, m.fim) = (m.noite.barcos - perdidos, perdidos, Some(perdidos <= m.folga()));
            let (quantos, de_que, regra) = frase(&m, &m.amanhecer());
            format!("{quantos} {de_que}. {regra}")
        };
        assert_eq!(conta(7, 0, 8), "20 de 28 barcos salvos. Noite 8. Só podia levar 3; agora pode 4.");
        assert_eq!(conta(7, 3, 8), "20 de 28 barcos salvos. Noite 8. Continua podendo levar só 6.");
        assert_eq!(conta(0, 0, 1), "3 de 4 barcos salvos. Noite 1. Não podia levar nenhum; agora pode 1.");
        assert_eq!(conta(4, 0, 2), "16 de 18 barcos salvos. Noite 5. Na próxima, o mar só pode levar 2 dos 21 barcos.");
        let reaberta = |noite| frase(&Mundo::novo(Partida { noite, ..Partida::nova(3) }), &Partida { noite, ..Partida::nova(3) }).2;
        assert_eq!(reaberta(1), "O mar só pode levar 1 dos 8 barcos.");
        assert_eq!(reaberta(0), "O mar não pode levar nenhum dos 4 barcos.");
    }
}
