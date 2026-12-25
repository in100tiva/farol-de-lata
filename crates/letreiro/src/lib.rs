//! Letreiro da tela de título: qualquer texto vira letras de lata com lampadinhas, como as de fachada de parque, presas
//! numa baliza de latão que sai da água. Cada letra é uma parte que balança em volta do trilho atrás dela.
use forja::prelude::*;

mod armacao;
mod fila;
mod lata;
mod letras;
use lata::{Azar, RECUO, Tinta};
use letras::Letra;

/// Largura e altura que o texto pode ocupar, em u; onde ele começa, acima da água; e o vão entre as linhas.
const CAIXA: Vec2 = vec2(8.6, 4.6);
const AGUA: f32 = 0.75;
const VAO: f32 = 0.24;
/// Quantos triângulos o letreiro pode ter.
const ORCAMENTO: usize = 60_000;
/// Altura do trilho, em partes da maiúscula: passa atrás da barriga da minúscula e do meio da maiúscula, e não aparece.
const GANCHO: f32 = 0.66;

const CREME: Tinta = Tinta { chapa: cor::hex(0xC2B79C), poca: cor::hex(0xFFEBC2), beira: cor::PANO_VERMELHO, lado: cor::hex(0xA83A2A), vidro: cor::hex(0xFFB24E) };
const VERMELHA: Tinta = Tinta { chapa: cor::hex(0xC8412E), poca: cor::hex(0xFF7A3C), beira: cor::hex(0xFBF1DA), lado: cor::hex(0xE0D6BA), vidro: cor::hex(0xFFE7BE) };

/// Uma linha do texto na medida dela.
struct Linha {
    /// Cada letra e onde cai a origem dela, com a primeira encostada em zero.
    letras: Vec<(f32, Letra)>,
    /// Altura da maiúscula.
    alt: f32,
}
impl Linha {
    fn nova(texto: &str, alt: f32, finura: usize) -> Linha {
        let (mut letras, mut espaco) = (Vec::<(f32, Letra)>::new(), 0.0);
        for c in texto.chars() {
            if c.is_whitespace() {
                espaco = alt * 0.26;
            } else if let Some(l) = Letra::nova(c, alt, finura) {
                let x = letras.last().map_or(-l.limites().0.x, |(x, antes)| x + antes.ate(&l, alt) + espaco);
                letras.push((x, l));
                espaco = 0.0;
            }
        }
        Linha { letras, alt }
    }
    fn largura(&self) -> f32 {
        self.letras.last().map_or(0.1, |(x, l)| x + l.limites().1.x)
    }
    /// Até onde as letras descem e sobem, contando cedilha e acento.
    fn altura(&self) -> (f32, f32) {
        self.letras.iter().map(|l| l.1.limites()).fold((0.0, self.alt * 0.7), |(f, t), (a, b)| (f.min(a.y), t.max(b.y)))
    }
}

/// Quebra o texto em até três linhas e dá a cada uma a altura que a faz encher a caixa. Fica o jeito em que a menor letra
/// sai maior.
/// shortcut: só tenta quebrar entre as 12 primeiras palavras; título de verdade não passa disso.
fn arrumar(titulo: &str, finura: usize) -> Vec<Linha> {
    let palavras: Vec<&str> = titulo.split_whitespace().collect();
    let tentativas = (0u32..1 << (palavras.len().clamp(1, 12) - 1)).filter(|m| m.count_ones() < 3).map(|m| {
        // Cada bit de `m` é uma quebra depois da palavra daquele lugar.
        let mut textos = vec![String::new()];
        for (k, p) in palavras.iter().enumerate() {
            let l = textos.last_mut().expect("sempre há uma linha");
            *l = format!("{l}{}{p}", if l.is_empty() { "" } else { " " });
            if m >> k & 1 == 1 {
                textos.push(String::new());
            }
        }
        // Largura e altura de cada linha com a maiúscula de 1 u.
        let medidas: Vec<Vec2> = textos.iter().map(|t| Linha::nova(t, 1.0, finura)).map(|l| vec2(l.largura(), l.altura().1 - l.altura().0)).collect();
        let menor = medidas.iter().map(|m| CAIXA.x / m.x).fold(f32::MAX, f32::min);
        let alturas: Vec<f32> = medidas.iter().map(|m| (CAIXA.x / m.x).min(menor * 1.6)).collect();
        let cabe = CAIXA.y - VAO * (textos.len() - 1) as f32;
        let sobra = (cabe / alturas.iter().zip(&medidas).map(|(a, m)| a * m.y).sum::<f32>()).min(1.0);
        (textos, alturas.iter().map(|a| a * sobra).collect::<Vec<_>>(), menor * sobra)
    });
    let (textos, alturas, _) = tentativas.reduce(|a, b| if b.2 > a.2 { b } else { a }).expect("há sempre a tentativa sem quebra");
    textos.iter().zip(alturas).map(|(t, alt)| Linha::nova(t, alt, finura)).collect()
}

/// Sai com as curvas mais finas que cabem no orçamento: título comprido tem letra miúda, e nela não faz falta.
pub fn letreiro(titulo: &str) -> Modelo {
    [3, 2].into_iter().map(|finura| montar(titulo, finura)).find(|m| m.triangulos() <= ORCAMENTO).unwrap_or_else(|| montar(titulo, 1))
}

fn montar(titulo: &str, finura: usize) -> Modelo {
    let linhas = arrumar(titulo, finura);
    let quantas: usize = linhas.iter().map(|l| l.letras.len()).sum();
    // A primeira palavra é creme, e o resto, vermelho.
    let creme = Linha::nova(titulo.split_whitespace().next().unwrap_or_default(), 1.0, finura).letras.len();
    let meia = linhas.iter().map(Linha::largura).fold(1.6, f32::max) * 0.5 + 0.40;
    let (mut partes, mut trilhos, mut base) = (vec![], vec![], AGUA);
    // De baixo para cima, e de trás para a frente em cada linha.
    let mut k = quantas;
    for l in linhas.iter().rev() {
        let (fundo, topo) = l.altura();
        base -= fundo;
        trilhos.push(base + l.alt * GANCHO);
        for (x, letra) in l.letras.iter().rev() {
            k -= 1;
            let azar = Azar { torta: quantas > 2 && k == quantas - 2, amassada: k == quantas * 2 / 3, queimada: k == quantas / 3 };
            let (a, b) = letra.limites();
            let gancho = l.alt * (GANCHO + Dado::novo(k as u64 + 40).mm(0.02));
            let malha = lata::letra(letra, l.alt, finura, gancho, if k < creme { &CREME } else { &VERMELHA }, azar, k as u64);
            partes.push((vec3(x + (a.x + b.x - l.largura()) * 0.5, trilhos[trilhos.len() - 1], 0.0), malha));
        }
        base += topo + VAO;
    }
    // A perna acaba abaixo do topo do texto, mas sempre passa do último trilho.
    let alto = (base - VAO - 0.5).max(trilhos[trilhos.len() - 1] + 0.3);
    let mut m = Modelo::novo("letreiro", armacao::armacao(meia, &trilhos, alto).assar_ao(0.6, 0.95, true));
    for (pivo, malha) in partes.into_iter().rev() {
        m = m.parte("letra", malha, pivo, Vec3::X);
    }
    // A chave entra na perna no meio do caminho entre dois trilhos, ou entre o único e a treliça.
    let corda = vec3(meia + armacao::PERNA, (trilhos[0] + trilhos.get(1).unwrap_or(&0.5)) * 0.5, 0.0);
    m = m.parte("chave", armacao::chave().refinar(0.3).assar_ao(0.4, 0.9, false), corda, Vec3::X);
    for lado in [-1.0, 0.0, 1.0] {
        m = m.luz(vec3(lado * meia * 0.72, AGUA + 0.2, RECUO + 1.3), cor::LUZ_QUENTE, 6.0, 2.0, 0.0);
    }
    m.ocupa(-meia, 0.0, 0.4).ocupa(meia, 0.0, 0.4)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Menor distância entre duas letras quando cada vizinha balança para um lado, um pouco além do que o jogo balança.
    fn folga(m: &Modelo) -> f32 {
        let mut letras: Vec<Vec<Vec3>> = vec![];
        for p in m.partes.iter().filter(|p| p.nome == "letra") {
            let giro = Quat::from_axis_angle(p.eixo, if letras.len().is_multiple_of(2) { 0.08 } else { -0.08 });
            letras.push(p.malha.v.iter().map(|v| p.pivo + giro * v.p).collect());
        }
        let perto = |a: &[Vec3], b: &[Vec3]| {
            let (de, ate) = b.iter().fold((Vec3::MAX, Vec3::MIN), |(de, ate), p| (de.min(*p), ate.max(*p)));
            a.iter().copied().filter(|p| p.cmpgt(de - 0.1).all() && p.cmplt(ate + 0.1).all()).collect::<Vec<_>>()
        };
        let mut menor = 1.0f32;
        for (k, a) in letras.iter().enumerate() {
            for b in &letras[k + 1..] {
                let dela = perto(b, a);
                menor = perto(a, b).iter().flat_map(|p| dela.iter().map(|q| p.distance(*q))).fold(menor, f32::min);
            }
        }
        menor
    }

    #[test]
    fn qualquer_titulo_fica_inteiro_em_ordem_e_no_orcamento() {
        let mut ruins = vec![];
        for titulo in ["É", "Ação, já!", "Ü: \"três\" pingüins çã?", "Um título bem comprido que pede três linhas", "Nome 100% novo \u{1F600}", "recomeçaremos", "Farol de Lata"] {
            let m = letreiro(titulo);
            let letras: Vec<_> = m.partes.iter().filter(|p| p.nome == "letra").collect();
            assert_eq!(letras.len(), titulo.chars().filter(|c| !c.is_whitespace() && *c != '\u{1F600}').count(), "{titulo}");
            // Em ordem de leitura: para a direita na linha, para baixo entre linhas.
            assert!(letras.windows(2).all(|w| w[1].pivo.y < w[0].pivo.y - 0.5 || (w[1].pivo.y == w[0].pivo.y && w[1].pivo.x > w[0].pivo.x)), "{titulo}");
            let (tri, folga) = (m.triangulos(), folga(&m));
            println!("{titulo}: {tri} triângulos, {folga:.3} u entre as letras");
            if tri > ORCAMENTO || folga < 0.03 {
                ruins.push(format!("{titulo}: {tri} triângulos, {folga:.3} u entre as letras"));
            }
            // Chapa com triângulo do avesso é chapa que tapou o furo de uma letra.
            for (k, p) in letras.iter().enumerate() {
                let faces = p.malha.i.chunks(3).map(|t| [0, 1, 2].map(|j| p.malha.v[t[j] as usize])).map(|[a, b, c]| ((b.p - a.p).cross(c.p - a.p), a.n + b.n + c.n));
                let avesso = faces.filter(|(face, n)| face.length() > 1e-6 && face.angle_between(*n) > 2.4).count();
                if avesso > 0 {
                    ruins.push(format!("{titulo}: {avesso} triângulos do avesso na letra {k}"));
                }
            }
            for graus in [5.0, -5.0] {
                let problemas = m.montada(graus).inspecionar(0.05).problemas();
                ruins.extend(problemas.iter().map(|p| format!("{titulo}, balançando {graus} graus: {p}")));
            }
        }
        assert!(ruins.is_empty(), "{ruins:#?}");
    }
}
