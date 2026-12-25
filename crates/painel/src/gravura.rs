//! A tampa da caixa e o que vem impresso nela: a noite, o mar penteado, o farol com o facho, as peças e os barcos.
use crate::estilo::*;
use crate::pecas::ident;
use simula::{Peca, Tipo};
use std::f32::consts::{PI, TAU};
use tela::*;

/// Largura da dobra em volta da tampa.
pub const DOBRA: f32 = 20.0;
/// Largura do quadrinho para cada ponto de altura.
pub const QUADRO: f32 = 1.2;

/// A dobra em volta da tampa. O clique na tampa não chega ao mundo. Devolve onde vai o campo, que quem chama põe na cor dele.
pub fn tampa(t: &mut Tela, r: Ret) -> Ret {
    // Em pixel inteiro: várias tintas acabam juntas nestas beiras, e em meio pixel cada uma deixaria um fiapo.
    let k = t.k;
    let inteiro = |r: Ret| {
        let [x, y, dir, baixo] = [r.x, r.y, r.dir(), r.baixo()].map(|v| (v * k).round() / k);
        ret(x, y, dir - x, baixo - y)
    };
    let r = inteiro(r);
    let c = inteiro(r.dentro(DOBRA));
    t.tapar(r);
    // Debaixo do campo ela custaria caro à placa sem ninguém ver.
    t.fora_de(c.dentro(8.0), |t| t.pano(r, &dobra()));
    c
}
/// Tampa deste tamanho no meio da janela.
pub fn no_meio(t: &mut Tela, w: f32, h: f32) -> Ret {
    tampa(t, Ret::em_volta(vec2(t.w, t.h) * 0.5, w, h))
}
/// Cabeça de rebite. Miúda, é só a cúpula e um brilho: o reflexo do metal viraria um risco no meio dela.
pub fn rebite(t: &mut Tela, c: Vec2, lado: f32) {
    let (r, p) = (Ret::em_volta(c, lado, lado), latao(Forma::Redondo, 0.0));
    if lado >= 20.0 {
        return t.pano(r, &p);
    }
    t.pano(r, &Pano { mat: None, bisel: lado * 0.5, sombra: 4.0, ..p });
    t.halo(c - lado * 0.16, lado * 0.42, alfa(GIZ, 0.9));
}

/// Mar penteado: as cristas sobem da beira de cima de `r` e os sulcos somem para baixo, na cor do mar.
pub fn mar(t: &mut Tela, r: Ret, larga: f32, cor: Cor, sulco: Cor) {
    onda(t, r, 0, larga, cor, sulco);
}
/// Este mar da fileira `n` de cristas para baixo. Pintado em cima dele mesmo não se nota, e é assim que um barco entra na água.
pub fn onda(t: &mut Tela, r: Ret, n: usize, larga: f32, cor: Cor, sulco: Cor) {
    // Fileira ímpar corre meia crista para o lado.
    let (desce, lado) = (n as f32 * larga * 0.25, (n % 2) as f32 * larga * 0.5);
    t.tinta(ret(r.x + lado, r.y + desce, r.w, r.h - desce), &Tinta { padrao: Padrao::Ondas(larga, sulco), ..Tinta::nova(cor) });
    t.tinta(ret(r.x, r.y + r.h * 0.4, r.w, r.h * 0.6 + 1.0), &Tinta { padrao: Padrao::Reticula(-0.1, 1.0), ..Tinta::nova(cor) });
}

/// Título em duas chapas: a vermelha sai um pouco fora do lugar, por baixo da outra.
pub fn letreiro(t: &mut Tela, p: Vec2, l: &Letra, s: &str) {
    t.texto(p + vec2(0.045, 0.04) * l.tam, &l.com_cor(VERMELHA), s);
    t.texto(p, l, s);
}

/// Quanta tinta o facho deita por onde passa. A luz cheia é só do botão principal e da peça que a mão pode levar.
pub const LUZ: f32 = 0.30;
/// O facho impresso na tampa: sai da lâmpada, corre atrás do alvo e acaba numa poça de luz com este raio. Se a beira `ate` fica
/// depois do alvo, a luz segue até ela, na mesma altura. `forca` de 0 a 1 é quanta tinta ele leva.
pub fn facho(t: &mut Tela, lampada: Vec2, alvo: Vec2, raio: f32, forca: f32, ate: f32) {
    let mut m = |k, v| t.mola(ident("facho", k), v, 16.0);
    let (alvo, raio, forca) = (vec2(m(0, alvo.x), m(1, alvo.y)), m(2, raio), m(3, forca));
    let (d, bico, tinta) = ((alvo - lampada).normalize_or(Vec2::X), 6.0, Tinta::nova(alfa(ACESO, forca)));
    // A beirada mole é retícula; o miolo é cor cheia, para a letra em cima dele se ler. Facho fino fica sem ela: seria só serrilha.
    let tintas = [(1.12, Padrao::Reticula(0.42, 0.42)), (1.0, Padrao::Cheio)];
    let cone = |t: &mut Tela| {
        for (larga, padrao) in tintas.into_iter().skip(usize::from(raio < 40.0)) {
            let (raio, longe) = (raio * larga, alvo.distance(lampada) + raio * larga + bico);
            let r = Ret::em_volta(lampada + d * (longe * 0.5 - bico), raio * 2.0, longe);
            t.tinta(r, &Tinta { giro: (-d.x).atan2(d.y), padrao, ..tinta.com(Forma::Gota(bico), 0.0) });
        }
    };
    if ate <= alvo.x {
        return cone(t);
    }
    // Uma camada só de luz em cada ponto: onde as duas se cobrissem ficaria uma mancha.
    let faixa = ret(alvo.x, alvo.y - raio, ate - alvo.x, raio * 2.0);
    t.recortado(faixa, |t| t.tinta(ret(faixa.x - 9.0, faixa.y, faixa.w + 9.0, faixa.h), &tinta.com(Forma::Caixa, 8.0)));
    t.fora_de(faixa, cone);
}

/// Quanto o sol ocupa em volta do meio dele, em raios do disco.
pub const RAIOS: f32 = 1.94;
/// O sol nascendo, com os raios em volta. Os que passariam da `beira`, à direita, encurtam até caber: cortados, virariam tocos.
pub fn sol(t: &mut Tela, c: Vec2, raio: f32, cor: Cor, beira: f32) {
    for k in 0..18 {
        let d = Vec2::from_angle((k as f32 + 0.5) / 18.0 * TAU);
        let cabe = if d.x > 0.0 { (beira - c.x) / d.x } else { f32::MAX };
        let longe = cabe.min(raio * if k % 2 == 0 { RAIOS } else { 1.66 }) - raio * 1.16;
        if longe > raio * 0.2 {
            let r = Ret::em_volta(c + d * (raio * 1.16 + longe * 0.5), raio * 0.17, longe);
            t.tinta(r, &Tinta { giro: d.x.atan2(-d.y), ..Tinta::nova(cor).com(Forma::Ponta(1.0), 0.0) });
        }
    }
    lua(t, c, raio, cor);
}
/// O disco sozinho é a lua.
pub fn lua(t: &mut Tela, c: Vec2, raio: f32, cor: Cor) {
    let (r, q) = (Ret::em_volta(c, raio * 2.0, raio * 2.0), Tinta::nova(cor).com(Forma::Redondo, 0.0));
    t.tinta(r, &q);
    t.tinta(r, &Tinta { cor: TINTA, padrao: Padrao::ReticulaDeLado(-0.7, 0.8), ..q });
}

/// Meio, pé, largura e altura em centésimos da torre, para cima a partir do pé dela.
fn na_torre(pe: Vec2, k: f32) -> impl Fn(f32, f32, f32, f32) -> Ret {
    move |x, y, w, a| ret(pe.x + (x - w * 0.5) * k, pe.y - (y + a) * k, w * k, a * k)
}
/// O farol impresso na noite. `pe` é o meio do pé da torre e `h`, dali até a lâmpada; `acesa` de 0 a 1.
pub fn farol(t: &mut Tela, pe: Vec2, h: f32, acesa: f32) {
    rocha(t, pe, h);
    torre(t, pe, h, acesa);
}
/// A rocha em que esta torre está.
pub fn rocha(t: &mut Tela, pe: Vec2, h: f32) {
    let k = h / 100.0;
    let r = na_torre(pe, k);
    // De lascas tortas, com a luz pegando de um lado: as de trás primeiro.
    for (x, w, a, bico, giro) in [(-36.0, 38.0, 68.0, 6.0, -0.13), (42.0, 36.0, 60.0, 7.0, 0.15), (66.0, 36.0, 44.0, 6.0, 0.14), (-64.0, 38.0, 46.0, 7.0, -0.12), (17.0, 60.0, 52.0, 26.0, 0.05), (-14.0, 62.0, 54.0, 34.0, -0.04), (40.0, 44.0, 36.0, 11.0, 0.20), (-43.0, 50.0, 39.0, 13.0, -0.17)] {
        let (lasca, q) = (r(x, -50.0, w, a), Tinta { giro, ..Tinta::nova(TINTA).com(Forma::Ponta(bico * k), 0.0) });
        t.tinta(lasca, &q);
        t.tinta(lasca, &Tinta { cor: GIZ2, padrao: Padrao::ReticulaDeLado(0.34, -0.30), ..q });
        t.tinta(lasca, &Tinta { cor: GIZ2, traco: 1.6, ..q });
    }
}
/// A luz que as lanternas da parede deixam em volta da torre, `meia` para cada lado.
pub fn poca(t: &mut Tela, pe: Vec2, meia: f32) {
    for (larga, tom) in [(1.0, 0.24), (0.70, 0.55)] {
        let r = Ret::em_volta(pe + vec2(0.0, 6.0), 2.0 * meia * larga, 0.72 * meia * larga);
        t.tinta(r, &Tinta { padrao: Padrao::Reticula(tom, tom), ..Tinta::nova(ACESO).com(Forma::Redondo, 0.0) });
    }
}
/// A torre, com a lâmpada `acesa` de 0 a 1.
pub fn torre(t: &mut Tela, pe: Vec2, h: f32, acesa: f32) {
    use Forma::*;
    let k = h / 100.0;
    let r = na_torre(pe, k);
    let (torre, corpo) = (r(0.0, 0.0, 34.0, 86.0), Tinta::nova(CLARO).com(Ponta(20.0 * k), 0.0));
    t.tinta(torre, &corpo);
    for y in [10.0, 46.0] {
        t.recortado(r(0.0, y, 60.0, 18.0), |t| t.tinta(torre, &Tinta { cor: VERMELHA, ..corpo }));
    }
    t.tinta(torre, &Tinta { cor: TINTA, padrao: Padrao::ReticulaDeLado(-0.8, 0.9), ..corpo });
    t.tinta(r(0.0, 0.0, 9.0, 15.0), &Tinta::nova(TINTA).com(Morro, 0.0));
    for y in [33.0, 69.0] {
        t.tinta(r(0.0, y, 5.0, 8.0), &Tinta::nova(TINTA).com(Morro, 0.0));
    }
    // A casa da lâmpada: varanda, vidro, cúpula e a bola no alto.
    t.tinta(r(0.0, 92.0, 15.0, 15.0), &Tinta::nova(misto(GASTA, ACESO, acesa)));
    for x in [-3.7, 3.7] {
        t.tinta(r(x, 92.0, 1.2, 15.0), &Tinta::nova(TINTA));
    }
    t.tinta(r(0.0, 88.0, 32.0, 1.6), &Tinta::nova(CLARO));
    for x in -3..=3 {
        t.tinta(r(x as f32 * 4.9, 88.0, 1.0, 7.0), &Tinta::nova(CLARO));
    }
    t.tinta(r(0.0, 94.4, 31.0, 1.2), &Tinta::nova(CLARO));
    t.tinta(r(0.0, 84.6, 30.0, 3.6), &Tinta::nova(VERMELHA));
    t.tinta(r(0.0, 106.0, 21.0, 11.0), &Tinta::nova(VERMELHA).com(Morro, 0.0));
    t.tinta(r(0.0, 106.0, 21.0, 11.0), &Tinta { padrao: Padrao::ReticulaDeLado(-0.8, 0.9), ..Tinta::nova(TINTA).com(Morro, 0.0) });
    t.tinta(r(0.0, 116.0, 4.6, 4.6), &Tinta::nova(MOSTARDA).com(Redondo, 0.0));
}
/// Onde fica a lâmpada deste farol.
pub fn lampada(pe: Vec2, h: f32) -> Vec2 {
    pe - vec2(0.0, h * 0.995)
}

pub const BARCOS: [&str; 3] = ["ico_barco1", "ico_barco2", "ico_barco3"];
/// A figura de um barco. O pesqueiro tem três pinturas, e o número dele diz qual.
pub fn retrato(id: u32, tipo: Tipo) -> &'static str {
    match tipo {
        Tipo::Cargueiro => "ico_cargueiro",
        Tipo::Espelho => "ico_espelho",
        Tipo::Lancha => "ico_lancha",
        Tipo::Pesqueiro | Tipo::Mariposa => BARCOS[id as usize % 3],
    }
}

/// Quadrinho de lata de um barco. O salvo tem a pintura dele, debaixo da luz; o perdido ficou torto no prego e gasto, só com
/// a silhueta.
pub fn quadrinho(t: &mut Tela, c: Vec2, w: f32, (id, salvo, tipo): (u32, bool, Tipo)) {
    let giro = if salvo { 0.0 } else { [0.11, -0.09][id as usize % 2] };
    let v = vec2(w, w / QUADRO);
    let em = |x: f32, y: f32, l: f32, a: f32| Ret::em_volta(c + Vec2::from_angle(giro).rotate(vec2(x, y) * v), l * v.x, a * v.y);
    let chapa = Pano { giro, bisel: 2.5, raio: 3.0, sombra: 6.0, ..lata(if salvo { CLARO } else { GASTA }) };
    let (nome, lado) = (retrato(id, tipo), v.x * 0.90);
    let figura = Ret::em_volta(em(0.0, -0.02, 0.0, 0.0).meio(), lado, lado);
    let tinta = |cor, forma| Tinta { giro, ..Tinta::nova(cor).com(forma, 2.0) };
    t.em_chapa(em(0.0, 0.0, 1.0, 1.0), &chapa, |t| {
        if salvo {
            t.tinta(em(0.0, 0.0, 0.90, 0.88), &tinta(TINTA, Forma::Caixa));
            // Luz apagada: a cheia é só do botão principal e da peça apontada.
            t.tinta(em(0.0, -0.01, 0.78, 0.84), &tinta(misto(TINTA, ACESO, 0.45), Forma::Gota(w * 0.05)));
            t.impressa(figura, nome, giro, FORA * 0.6);
            // No quadrinho miúdo três fileiras de onda competiriam com o barco: fica uma, maior, e água lisa.
            let (larga, alta) = if w < 92.0 { (0.30, 0.09) } else { (0.225, 0.22) };
            t.tinta(em(0.0, 0.22 + alta * 0.5, 0.90, alta), &Tinta { padrao: Padrao::Ondas(w * larga, GIZ2), ..tinta(TINTA, Forma::Caixa) });
            if alta < 0.22 {
                t.tinta(em(0.0, 0.33 + alta * 0.5, 0.90, 0.22 - alta), &tinta(TINTA, Forma::Caixa));
            }
        } else {
            t.tinta(em(0.0, 0.0, 0.90, 0.88), &Tinta { padrao: Padrao::Reticula(0.12, 0.40), ..tinta(TINTA, Forma::Caixa) });
            t.figura_tingida(figura, nome, [1.0, 1.0, 1.0, 0.62], giro, TINTA);
        }
    });
}

/// Quem imprime uma figura miúda. As medidas vêm em centésimos do lado dela, a partir do meio.
struct Prensa<'a> {
    t: &'a mut Tela,
    c: Vec2,
    k: f32,
    /// Quanta cor entra, de 0 a 1. No zero sai só o traço preto.
    viva: f32,
    traco: f32,
}
impl Prensa<'_> {
    fn em(&self, [x, y, w, h]: [f32; 4]) -> Ret {
        Ret::em_volta(self.c + vec2(x, y) * self.k, w * self.k, h * self.k)
    }
    fn forma(&self, f: Forma) -> Forma {
        match f {
            Forma::Argola(d) => Forma::Argola(d * self.k),
            Forma::Ponta(l) => Forma::Ponta(l * self.k),
            Forma::Gota(a) => Forma::Gota(a * self.k),
            f => f,
        }
    }
    /// Uma cor com o traço preto por cima.
    fn cor(&mut self, r: [f32; 4], f: Forma, giro: f32, cor: Cor) {
        let (r, q) = (self.em(r), Tinta { giro, ..Tinta::nova(misto(CLARO, cor, self.viva)).com(self.forma(f), 3.0 * self.k) });
        self.t.tinta(r.mais(FORA * self.viva), &q);
        self.t.tinta(r, &Tinta { cor: TINTA, traco: self.traco, ..q });
    }
    /// Sombra em retícula, que engrossa para a direita.
    fn sombra(&mut self, r: [f32; 4], f: Forma, giro: f32, forte: f32) {
        let q = Tinta { giro, padrao: Padrao::ReticulaDeLado(-forte, forte), ..Tinta::nova(TINTA).com(self.forma(f), 3.0 * self.k) };
        self.t.tinta(self.em(r), &q);
    }
    /// Só o risco, nesta cor.
    fn risco(&mut self, r: [f32; 4], f: Forma, giro: f32, cor: Cor) {
        self.t.tinta(self.em(r), &Tinta { giro, traco: self.traco * 0.8, ..Tinta::nova(cor).com(self.forma(f), 3.0 * self.k) });
    }
    /// Mancha sem traço.
    fn mancha(&mut self, r: [f32; 4], f: Forma, giro: f32, cor: Cor) {
        self.t.tinta(self.em(r), &Tinta { giro, ..Tinta::nova(cor).com(self.forma(f), 3.0 * self.k) });
    }
}

/// Uma peça da bancada impressa na tampa. `viva` de 0 a 1 é quanta cor ela tem: sem cor, está fora do alcance.
pub fn peca(t: &mut Tela, p: Peca, c: Vec2, lado: f32, viva: f32) {
    use Forma::*;
    let mut e = Prensa { t, c, k: lado / 100.0, viva, traco: TRACO };
    match p {
        // O olho de vidro do farol, de anéis, no aro de latão.
        Peca::Lente => {
            e.cor([0.0, 43.0, 46.0, 14.0], Ponta(30.0), 0.0, MOSTARDA);
            e.cor([0.0, -5.0, 90.0, 90.0], Redondo, 0.0, MOSTARDA);
            e.cor([0.0, -5.0, 72.0, 72.0], Redondo, 0.0, AZUL);
            e.sombra([0.0, -5.0, 72.0, 72.0], Redondo, 0.0, 0.75);
            for d in [56.0, 40.0] {
                e.risco([0.0, -5.0, d, d], Redondo, 0.0, GIZ);
            }
            e.cor([0.0, -5.0, 22.0, 22.0], Redondo, 0.0, GIZ);
            e.mancha([-22.0, -28.0, 7.0, 17.0], Redondo, 0.75, GIZ);
        }
        // Dois anéis e as bolas que correm entre eles.
        Peca::Rolamento => {
            e.cor([0.0, 0.0, 92.0, 92.0], Argola(33.0), 0.0, AZUL);
            e.sombra([0.0, 0.0, 92.0, 92.0], Argola(33.0), 0.0, 0.8);
            e.mancha([0.0, 0.0, 66.0, 66.0], Argola(20.0), 0.0, TINTA);
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU + 0.2;
                e.cor([a.cos() * 26.5, a.sin() * 26.5, 15.0, 15.0], Redondo, 0.0, MOSTARDA);
            }
            e.cor([0.0, 0.0, 40.0, 40.0], Argola(11.0), 0.0, VERMELHA);
            e.sombra([0.0, 0.0, 40.0, 40.0], Argola(11.0), 0.0, 0.8);
            e.mancha([-24.0, -30.0, 6.0, 18.0], Redondo, 0.7, GIZ);
        }
        // O bico do lampião: a chama, o pavio e a rodinha que o sobe.
        Peca::Pavio => {
            e.cor([0.0, -27.0, 34.0, 46.0], Gota(2.0), 0.0, VERMELHA);
            e.mancha([0.0, -19.0, 17.0, 27.0], Gota(1.5), 0.0, misto(CLARO, MOSTARDA, e.viva));
            e.cor([0.0, 7.0, 20.0, 26.0], Caixa, 0.0, GIZ);
            e.sombra([0.0, 7.0, 20.0, 26.0], Caixa, 0.0, 0.6);
            e.cor([34.0, 29.0, 26.0, 6.0], Caixa, 0.0, MOSTARDA);
            e.cor([45.0, 29.0, 8.0, 24.0], Caixa, 0.0, VERMELHA);
            e.cor([0.0, 27.0, 58.0, 24.0], Ponta(34.0), 0.0, MOSTARDA);
            e.sombra([0.0, 27.0, 58.0, 24.0], Ponta(34.0), 0.0, 0.8);
            e.cor([0.0, 43.0, 74.0, 10.0], Caixa, 0.0, MOSTARDA);
        }
        // A manga de vidro do lampião, com a chama dentro.
        Peca::Vidro => {
            let claro = misto(AZUL, GIZ, 0.55);
            e.cor([0.0, -26.0, 28.0, 46.0], Caixa, 0.0, claro);
            e.cor([0.0, 10.0, 62.0, 56.0], Redondo, 0.0, claro);
            e.mancha([0.0, -17.0, 23.0, 26.0], Caixa, 0.0, misto(CLARO, claro, e.viva));
            e.sombra([0.0, 10.0, 62.0, 56.0], Redondo, 0.0, 0.7);
            e.sombra([0.0, -26.0, 28.0, 46.0], Caixa, 0.0, 0.7);
            e.cor([0.0, 9.0, 25.0, 40.0], Gota(1.5), 0.0, VERMELHA);
            e.mancha([0.0, 16.0, 12.0, 22.0], Gota(1.0), 0.0, misto(CLARO, MOSTARDA, e.viva));
            e.mancha([-20.0, 4.0, 6.0, 24.0], Redondo, 0.30, GIZ);
            e.cor([0.0, 38.0, 40.0, 12.0], Caixa, 0.0, MOSTARDA);
            e.cor([0.0, 46.0, 58.0, 8.0], Caixa, 0.0, MOSTARDA);
            e.cor([0.0, -48.0, 35.0, 6.0], Caixa, 0.0, claro);
        }
        // Boia de luz: a gaiola em cima do flutuador e a lâmpada acesa no alto. Encolhe para os riscos da luz caberem.
        Peca::Boia => {
            (e.c.y, e.k) = (e.c.y + 4.5 * e.k, e.k * 0.9);
            for a in [-2.6f32, -2.1, -1.0, -0.5] {
                let d = Vec2::from_angle(a) * 21.0;
                e.mancha([d.x, d.y - 36.0, 12.0, 3.2], Caixa, a, TINTA);
            }
            e.cor([0.0, -37.0, 20.0, 20.0], Morro, 0.0, MOSTARDA);
            e.cor([0.0, 1.0, 54.0, 46.0], Ponta(24.0), 0.0, GIZ);
            for lado in [-1.0, 1.0] {
                e.mancha([lado * 2.0, 1.0, 50.0, 3.2], Caixa, lado * 0.80, TINTA);
            }
            e.sombra([0.0, 1.0, 54.0, 46.0], Ponta(24.0), 0.0, 0.7);
            e.cor([0.0, -24.0, 36.0, 7.0], Caixa, 0.0, AZUL);
            e.cor([0.0, 30.0, 88.0, 24.0], Ponta(66.0), 0.0, VERMELHA);
            e.sombra([0.0, 30.0, 88.0, 24.0], Ponta(66.0), 0.0, 0.7);
            agua(&mut e, 38.0);
        }
        // Bote a remo, com alguém de capa remando e o salva-vidas no costado.
        Peca::Bote => {
            e.cor([-9.0, -16.0, 27.0, 30.0], Morro, 0.0, MOSTARDA);
            e.cor([-9.0, -36.0, 16.0, 16.0], Redondo, 0.0, GIZ);
            e.cor([-9.0, -43.0, 23.0, 9.0], Morro, 0.0, MOSTARDA);
            e.cor([0.0, 17.0, 98.0, 38.0], Morro, PI, VERMELHA);
            // De cabeça para baixo, a sombra também vira.
            e.sombra([0.0, 17.0, 98.0, 38.0], Morro, PI, -0.7);
            e.cor([0.0, -1.0, 104.0, 8.0], Caixa, 0.0, GIZ);
            e.cor([-21.0, 15.0, 23.0, 23.0], Argola(5.5), 0.0, GIZ);
            // O remo passa por cima da borda e a pá entra na água.
            e.cor([15.0, 7.0, 60.0, 5.0], Caixa, 0.93, GIZ);
            e.cor([31.0, 29.0, 24.0, 11.0], Redondo, 0.93, AZUL);
            agua(&mut e, 36.0);
        }
    }
}
/// Uma lanterna da parede, que é com o que se paga: a mesma nas etiquetas e no saldo.
pub fn lanterna(t: &mut Tela, c: Vec2, lado: f32, viva: f32) {
    use Forma::*;
    // Miúda, o traço de uma peça da bancada taparia a chama.
    let mut e = Prensa { t, c, k: lado / 100.0, viva, traco: (lado * 0.035).clamp(1.4, TRACO) };
    e.cor([0.0, -35.0, 40.0, 40.0], Argola(10.0), 0.0, MOSTARDA);
    e.cor([0.0, 12.0, 56.0, 50.0], Caixa, 0.0, misto(MOSTARDA, GIZ, 0.45));
    e.sombra([0.0, 12.0, 56.0, 50.0], Caixa, 0.0, 0.6);
    e.cor([0.0, 13.0, 25.0, 38.0], Gota(1.5), 0.0, VERMELHA);
    e.cor([0.0, -17.0, 78.0, 22.0], Ponta(30.0), 0.0, VERMELHA);
    e.sombra([0.0, -17.0, 78.0, 22.0], Ponta(30.0), 0.0, 0.7);
    e.cor([0.0, 42.0, 72.0, 14.0], Caixa, 0.0, VERMELHA);
}

/// Carimbo batido torto, com a beira dobrada e a tinta falhando.
pub fn carimbo(t: &mut Tela, c: Vec2, s: &str) {
    let l = Letra { falha: 0.12, ..titulo(29.0, CARIMBO).meio() };
    let r = Ret::em_volta(c, t.largura(&l, s) + 44.0, 56.0);
    t.girado(c, -0.12, |t| {
        for (f, traco) in [(0.0, 3.2), (6.0, 1.4)] {
            t.tinta(r.dentro(f), &Tinta { traco, padrao: Padrao::ReticulaDeLado(0.95, 0.62), ..Tinta::nova(CARIMBO).com(Forma::Caixa, 6.0 - f * 0.6) });
        }
        t.texto_em(r, &l, s);
    });
}

/// A água na frente do que boia: quatro cristas e, na frente delas, três. Assim ela acaba em onda, e não em quina de tapete.
fn agua(e: &mut Prensa, y: f32) {
    for (n, larga) in [104.0, 78.0].into_iter().enumerate() {
        let r = e.em([0.0, y + 0.25 + 6.5 * n as f32, larga, 6.5]);
        // A fileira da frente corre meia crista para o lado.
        let onda = Ret { w: e.k * 104.0, ..r };
        let q = Tinta { padrao: Padrao::Ondas(e.k * 26.0, TINTA), ..Tinta::nova(CLARO) };
        e.t.recortado(r, |t| t.tinta(onda, &q));
    }
}
