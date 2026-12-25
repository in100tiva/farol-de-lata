//! As peças que todas as telas usam: botão, tecla, régua, chave e escolha. Como elas se parecem é com o `estilo`.
use crate::estilo::*;
use crate::gravura::{lanterna, rebite};
use tela::*;

/// Identidade de uma peça que se repete.
pub fn ident(nome: &str, k: u32) -> u64 {
    id(nome).wrapping_add((k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}
/// Anota onde ficou o que se aperta com este nome, para o robô achar pelo rótulo: mudar a tela de lugar não
/// quebra as cenas dele.
fn anotar(t: &mut Tela, rotulo: &str, p: Vec2) {
    for (k, v) in [p.x + t.desloca.x, p.y + t.desloca.y, t.t].into_iter().enumerate() {
        t.soltar_mola(ident(rotulo, 900 + k as u32), v);
    }
}
/// Meio do botão, régua ou chave com este rótulo, em pontos. `None` se não está na tela.
pub fn onde(t: &mut Tela, rotulo: &str) -> Option<Vec2> {
    let [x, y, quando] = [900, 901, 902].map(|k| t.mola(ident(rotulo, k), -9.0, 0.0));
    (t.t - quando < 0.1).then_some(vec2(x, y))
}
/// Guarda o que está debaixo da mão, ou com o foco do teclado, para o facho da tampa ir lá: o lugar e o raio da luz. De
/// manhã `quem` é a peça da bancada; nas outras telas, o botão. No quadro vale o primeiro: a linha das opções fala antes do
/// botão que está nela.
pub fn mirar(t: &mut Tela, quem: &str, (p, raio): (Vec2, f32)) {
    if t.mola(ident(quem, 803), -9.0, 0.0) < t.t {
        for (k, v) in [p.x, p.y, raio, t.t].into_iter().enumerate() {
            t.soltar_mola(ident(quem, 800 + k as u32), v);
        }
    }
}
pub fn mirado(t: &mut Tela, quem: &str) -> Option<(Vec2, f32)> {
    let [x, y, raio, quando] = [800, 801, 802, 803].map(|k| t.mola(ident(quem, k), -9.0, 0.0));
    (t.t - quando < 0.1).then_some((vec2(x, y), raio))
}
/// Quanto uma coisa já abriu, de 0 a 1, sem ricochete.
pub fn abre(t: &mut Tela, i: u64, aberta: bool) -> f32 {
    t.mola(i, f32::from(u8::from(aberta)), 18.0)
}
/// Número que corre até o valor de verdade e dá um pulinho enquanto muda. Devolve o que mostrar e quantos pontos subir.
pub fn numero(t: &mut Tela, i: u64, v: u32) -> (u32, f32) {
    let agora = t.mola(i, v as f32, 14.0).round();
    let (antes, pulo) = (i.wrapping_add(1), i.wrapping_add(2));
    if t.mola(antes, agora, 0.0) != agora {
        t.soltar_mola(antes, agora);
        t.soltar_mola(pulo, 7.0);
    }
    (agora as u32, t.mola(pulo, 0.0, 14.0))
}

/// A mesma letra, menor se for preciso para `s` caber nesta largura, até 17 pontos.
pub fn caber(t: &mut Tela, l: Letra, s: &str, larg: f32) -> Letra {
    Letra { tam: (l.tam * (larg / t.largura(&l, s)).min(1.0)).max(17.0), ..l }
}
/// 9999 vira 9.999.
pub fn milhar(n: u32) -> String {
    if n < 1000 { n.to_string() } else { format!("{}.{:03}", n / 1000, n % 1000) }
}

/// "1 lanterna", "7 lanternas".
pub fn lanternas(n: u32) -> String {
    format!("{} {}", milhar(n), if n == 1 { "lanterna" } else { "lanternas" })
}

/// Contorno de quem está com o foco do teclado: luz com uma beira preta, que se vê na tampa e na noite.
fn foco(t: &mut Tela, i: u64, r: Ret, forma: Forma, raio: f32) {
    if t.em_foco(i) {
        for (f, c) in [(8.0, TINTA), (5.0, ACESO)] {
            t.pano(r.dentro(-f), &Pano { mat: None, bisel: 0.0, sombra: 0.0, ..Pano::novo(c, None).com(forma, raio + f) });
        }
    }
}
/// Tudo que se aperta responde igual: debaixo da mão sobe e clareia; apertado, afunda, escurece e quase perde a sombra.
fn ergue(r: Ret, q: &Toque) -> Ret {
    r.mais(vec2(0.0, if q.segura { 3.5 } else { -3.0 * q.calor }))
}
fn acende(p: Pano, q: &Toque) -> Pano {
    if q.segura {
        return Pano { cor: misto(p.cor, TINTA, 0.10), sombra: p.sombra * 0.12, ..p };
    }
    // O creme e o papelão pegam a cor da luz, que já clara clareia mais. A chapa de letra clara muda pouco, para ela
    // continuar se lendo.
    let (luz, quanto) = match p.cor {
        ESCURO | PERIGO => (GIZ, 0.10),
        ACESO => (GIZ, 0.22),
        _ => (ACESO, 0.22),
    };
    Pano { cor: misto(p.cor, luz, quanto * q.calor), sombra: p.sombra * (1.0 + 0.4 * q.calor), ..p }
}

pub struct Botao<'a> {
    pub rotulo: &'a str,
    /// Segunda linha, miúda.
    pub sub: &'a str,
    /// `Principal`, ou `Volta`, é um só por tela: o Enter aperta ele, e as setas partem dele.
    pub peso: Peso,
    pub ligado: bool,
    pub tam: f32,
    /// Onde a mão vale, quando é mais que o botão pintado.
    pub area: Option<Ret>,
}
impl<'a> Botao<'a> {
    pub fn novo(rotulo: &'a str, peso: Peso) -> Self {
        Botao { rotulo, sub: "", peso, ligado: true, tam: 25.0, area: None }
    }
}
pub fn botao(t: &mut Tela, i: u64, r: Ret, b: &Botao) -> bool {
    botao_com(t, i, r, b, b.rotulo)
}
/// Botão que o robô acha por outro nome, porque o que está escrito nele muda.
pub fn botao_com(t: &mut Tela, i: u64, r: Ret, b: &Botao, nome: &str) -> bool {
    let q = t.toque(i, b.area.unwrap_or(r), b.ligado);
    if matches!(b.peso, Peso::Principal | Peso::Volta) {
        t.principal(i);
    }
    if q.sobre {
        mirar(t, "botão", no_botao(r));
    }
    anotar(t, nome, r.meio());
    let r = ergue(r, &q);
    let (pano, tinta) = cara_de(b.peso, b.ligado);
    foco(t, i, r, pano.forma, pano.raio);
    t.pano(r, &acende(pano, &q));
    // A placa que aponta tem o rebite no lado reto; a etiqueta, o furo e, depois do preço, uma lanterna. A letra fica no meio do
    // que sobra.
    let (esq, dir, moeda) = match b.peso {
        Peso::Principal => (30.0, 26.0, 0.0),
        Peso::Volta => (26.0, 30.0, 0.0),
        Peso::Etiqueta => (24.0, 6.0, 32.0),
        _ => (0.0, 0.0, 0.0),
    };
    match b.peso {
        Peso::Principal => rebite(t, vec2(r.x + 21.0, r.meio().y), 13.0),
        Peso::Volta => rebite(t, vec2(r.dir() - 21.0, r.meio().y), 13.0),
        _ => {}
    }
    let l = ret(r.x + esq, r.y, r.w - esq - dir - moeda, r.h);
    let alto = if b.sub.is_empty() { l.h } else { l.h - 26.0 };
    let letra = caber(t, titulo(b.tam, tinta).meio(), b.rotulo, l.w - 8.0);
    let larga = t.texto_em(ret(l.x, l.y, l.w, alto), &letra, b.rotulo);
    if moeda > 0.0 {
        lanterna(t, l.meio() + vec2(larga * 0.5 + 19.0, 0.0), 27.0, f32::from(u8::from(b.ligado)));
    }
    t.texto(vec2(l.meio().x, r.baixo() - 18.0), &corpo(20.0, tinta).meio(), b.sub);
    q.clicou
}
/// Onde o facho mostra um botão: ele chega na ponta esquerda, já da altura dela, e acaba por baixo.
pub fn no_botao(r: Ret) -> (Vec2, f32) {
    let raio = r.h * 0.5;
    (vec2(r.x + raio, r.meio().y), raio)
}

/// Tecla ou gesto numa plaquinha. `p` é a esquerda e o meio da altura. Devolve a largura.
pub fn tecla(t: &mut Tela, p: Vec2, s: &str) -> f32 {
    let l = forte(18.0, GIZ).meio();
    let r = ret(p.x, p.y - 15.0, (t.largura(&l, s) + 20.0).max(32.0), 30.0);
    t.pano(r, &Pano { sombra: 4.0, bisel: 3.0, ..lata(TINTA) });
    t.texto_em(r, &l, s);
    r.w
}

/// Numa linha das opções, da largura do nome até o controle.
const NOME: f32 = 236.0;
/// Onde o facho entra numa linha das opções: antes do nome, já da altura dela. Dali a luz corre até o controle.
pub fn beira(r: Ret) -> (Vec2, f32) {
    (vec2(r.x - 27.0, r.meio().y), r.h * 0.5)
}
/// Uma linha das opções: o nome à esquerda, com a explicação miúda embaixo se houver. Com a mão `sobre` ela, chama o facho.
fn rotulo(t: &mut Tela, r: Ret, nome: &str, explica: &str, sobre: bool) {
    if sobre {
        mirar(t, "botão", beira(r));
    }
    let alto = if explica.is_empty() { r.h } else { r.h - 20.0 };
    t.texto_em(ret(r.x, r.y, 0.0, alto), &corpo(22.0, TINTA), nome);
    t.texto(vec2(r.x, r.baixo() - 7.0), &corpo(18.0, TINTA2), explica);
}
/// Trilho com um pino de latão que corre por ele, de 0 a 1. No teclado, as setas para os lados mexem nele.
pub fn regua(t: &mut Tela, r: Ret, nome: &str, v: &mut f32) {
    let x = r.x + NOME;
    let trilho = ret(x + 16.0, r.meio().y - 4.0, r.dir() - x - 16.0 - 72.0, 8.0);
    let (i, area) = (id(nome), ret(x - 4.0, r.y + 5.0, trilho.w + 40.0, r.h - 10.0));
    let q = t.toque(i, area, true);
    anotar(t, nome, trilho.meio());
    rotulo(t, r, nome, "", q.sobre);
    // De cinco em cinco, para o mesmo valor poder ser escolhido de novo.
    let passo = |v: f32| (v * 20.0).round().clamp(0.0, 20.0) / 20.0;
    // Toque rápido aperta e solta no mesmo quadro. O Enter também clica, e não pode levar o pino para onde o mouse ficou.
    if q.segura || q.clicou && t.rato.soltou {
        *v = passo((t.rato.p.x - trilho.x) / trilho.w);
    } else if t.em_foco(i) && t.rato.anda.x != 0.0 {
        *v = passo(*v + 0.05 * t.rato.anda.x);
    }
    if t.em_foco(i) {
        foco(t, i, area, Forma::Caixa, 6.0);
        t.liso(area, 6.0, CLARO);
    }
    for k in 0..=10 {
        let alto = if k % 5 == 0 { 26.0 } else { 16.0 };
        t.tinta(Ret::em_volta(vec2(trilho.x + trilho.w * k as f32 / 10.0, trilho.meio().y), 1.8, alto), &Tinta::nova(TINTA2));
    }
    t.liso(trilho, 4.0, TINTA);
    t.liso(ret(trilho.x, trilho.y, trilho.w * *v, trilho.h).dentro(1.5), 2.5, MEDIDA);
    rebite(t, vec2(trilho.x + trilho.w * *v, trilho.meio().y), 28.0 + 4.0 * q.calor);
    t.texto_em(ret(r.dir(), r.y, 0.0, r.h), &titulo(25.0, TINTA).dir(), &format!("{:.0}", *v * 100.0));
}
/// Liga e desliga: a posição do pino e a palavra dizem como está.
pub fn chave(t: &mut Tela, r: Ret, nome: &str, explica: &str, v: &mut bool) {
    let casa = ret(r.dir() - 72.0, r.meio().y - 17.0, 72.0, 34.0);
    let i = id(nome);
    let q = t.toque(i, r, true);
    anotar(t, nome, casa.meio());
    rotulo(t, r, nome, explica, q.sobre);
    if q.clicou {
        *v = !*v;
    }
    foco(t, i, casa, Forma::Caixa, 17.0);
    let f = abre(t, ident(nome, 1), *v);
    t.pano(casa, &Pano { sombra: 0.0, bisel: 3.0, raio: 17.0, ..lata(misto(TINTA, MEDIDA, f)) });
    rebite(t, vec2(casa.x + 17.0 + 38.0 * f, casa.meio().y), 28.0 + 4.0 * q.calor);
    t.texto_em(ret(casa.x - 14.0, r.y, 0.0, r.h), &titulo(25.0, TINTA).dir(), if *v { "Sim" } else { "Não" });
}
/// Uma entre poucas: a escolhida é a chapa azul, com um rebite. `tams` é o tamanho da letra de cada uma.
pub fn escolha(t: &mut Tela, r: Ret, nome: &str, opcoes: &[&str], tams: &[f32], v: &mut u8) {
    let (x, i) = (r.x + NOME, |k: usize| ident(nome, k as u32));
    let w = (r.dir() - x + 8.0) / opcoes.len() as f32;
    let lugar = |k: usize| ret(x + k as f32 * w, r.meio().y - 21.0, w - 8.0, 42.0);
    let sobre = (0..opcoes.len()).any(|k| t.aponta(i(k), lugar(k)));
    rotulo(t, r, nome, "", sobre);
    for (k, s) in opcoes.iter().enumerate() {
        let (minha, lugar) = (*v == k as u8, lugar(k));
        if botao(t, i(k), lugar, &Botao { tam: tams[k], ..Botao::novo(s, if minha { Peso::Comum } else { Peso::Claro }) }) {
            *v = k as u8;
        }
        if minha {
            rebite(t, vec2(lugar.x + 13.0, lugar.meio().y), 10.0);
        }
    }
}
/// Chapa preta com a beira de latão, que é como tudo aparece de noite.
pub fn chapinha(t: &mut Tela, r: Ret, forma: Forma, raio: f32) {
    t.pano(r, &Pano { sombra: 12.0, ..latao(forma, raio) });
    t.pano(r.dentro(2.5), &laca().com(forma, (raio - 2.5).max(0.0)));
}
/// Placa no pé da tela, para um recado de passagem.
pub fn recado(t: &mut Tela, s: &str, opaco: f32) {
    if opaco > 0.0 {
        let l = caber(t, corpo(22.0, GIZ).meio(), s, t.w - 160.0);
        let r = Ret::em_volta(vec2(t.w * 0.5, t.h - 52.0), t.largura(&l, s) + 84.0, 50.0);
        t.grupo(opaco, Vec2::ZERO, |t| {
            chapinha(t, r, Forma::Caixa, 8.0);
            for x in [r.x + 20.0, r.dir() - 20.0] {
                rebite(t, vec2(x, r.meio().y), 11.0);
            }
            t.texto_em(r, &l, s);
        });
    }
}
