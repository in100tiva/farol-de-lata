//! Folha de prova da interface: cada forma, material, costura, letra e figura em um quadro só.
//! Uso: cargo run -p tela --example ver_tela
use forja::material::{MATERIAIS, Mat};
use motor::Reserva;
use tela::*;

const PINHO: Cor = cor(0x2A3D33, 1.0);
const LINHO: Cor = cor(0xE6D9BC, 1.0);
const TINTA: Cor = cor(0x2B2118, 1.0);
const GIZ: Cor = cor(0xF3ECDC, 1.0);
const LINHA: Cor = cor(0xEADFC4, 1.0);
const VERMELHO: Cor = cor(0xC8452F, 1.0);

fn main() {
    let mt = vitrine::motor(Reserva::default(), 64, 64, 1.0);
    let mut t = Tela::nova(&mt.gpu, mt.texturas(), wgpu::TextureFormat::Rgba8Unorm);
    t.guardar_figura(&mt.gpu, "bola", 256, 256, &bola());
    for (w, h) in [(1920, 1080), (1280, 720)] {
        for (nome, f) in [("formas", formas as fn(&mut Tela)), ("letras", letras), ("fundos", fundos), ("recortes", recortes), ("impressos", impressos)] {
            t.comecar(w, h, 1.0, 0.016, Rato::default());
            f(&mut t);
            let a = mt.gpu.alvo("prova", w, h, wgpu::TextureFormat::Rgba8Unorm);
            let mut e = mt.gpu.dev.create_command_encoder(&Default::default());
            t.pintar(&mt.gpu, &mut e, &a.v);
            mt.gpu.fila.submit([e.finish()]);
            let arq = vitrine::arquivo(&format!("tela_{nome}_{h}"));
            motor::salvar_png(&arq, w, h, &mt.gpu.ler_pixels(&a)).expect("gravar foto");
            println!("{}", arq.display());
        }
    }
}

/// Bola vermelha com margem transparente e meia-luz, já multiplicada pela opacidade.
fn bola() -> Vec<u8> {
    (0..256 * 256)
        .flat_map(|k| {
            let p = vec2((k % 256) as f32 + 0.5, (k / 256) as f32 + 0.5) - 128.0;
            let a = (118.0 - p.length()).clamp(0.0, 1.0);
            let l = 0.55 + 0.45 * (-(p.x + p.y) / 170.0).clamp(-1.0, 1.0);
            [0.86, 0.30, 0.20, 1.0].map(|c: f32| ((c * if c < 1.0 { l } else { 1.0 }).min(1.0) * a * 255.0 + 0.5) as u8)
        })
        .collect()
}

fn formas(t: &mut Tela) {
    // Um verde de mato em volta, para ver as peças sobre um mundo.
    t.liso(ret(0.0, 0.0, t.w, t.h), 0.0, cor(0x66704A, 1.0));
    t.pano(ret(0.0, 0.0, t.w, 300.0), &Pano { sombra: 0.0, bisel: 0.0, raio: 0.0, ..Pano::novo(PINHO, Some(Mat::Feltro)) });
    let l = Letra::nova(Fonte::Texto, 18.0, GIZ).meio();
    let linho = Pano::novo(LINHO, Some(Mat::Linho));
    let feltro = Pano::novo(VERMELHO, Some(Mat::Feltro));
    let papel = Pano::novo(cor(0xEFE7D2, 1.0), Some(Mat::Papel));
    let lista = [
        ("Caixa", ret(30.0, 40.0, 180.0, 130.0), linho.costurado(VERMELHO, 9.0, 12.0, 3.0)),
        ("Redondo", ret(240.0, 40.0, 130.0, 130.0), feltro.com(Forma::Redondo, 0.0).costurado(LINHA, 9.0, 12.0, 3.0)),
        ("Argola", ret(400.0, 40.0, 130.0, 130.0), Pano::novo(cor(0xC9A06C, 1.0), Some(Mat::Madeira)).com(Forma::Argola(48.0), 0.0)),
        ("Picote", ret(560.0, 40.0, 190.0, 130.0), feltro.com(Forma::Picote(7.0, 13.0), 6.0).costurado(LINHA, 16.0, 11.0, 2.6)),
        ("Etiqueta", ret(780.0, 40.0, 240.0, 130.0), Pano::novo(cor(0xC79B62, 1.0), Some(Mat::Papel)).com(Forma::Etiqueta(34.0, 10.0), 8.0).costurado(TINTA, 9.0, 10.0, 2.0)),
        ("Balão para baixo", ret(1050.0, 40.0, 220.0, 130.0), papel.com(Forma::Balao(60.0, 18.0), 22.0)),
        ("Balão para cima", ret(1300.0, 70.0, 220.0, 100.0), papel.com(Forma::Balao(-50.0, -28.0), 22.0)),
        ("Fita", ret(1550.0, 50.0, 330.0, 70.0), feltro.com(Forma::Fita(26.0), 4.0).costurado(LINHA, 8.0, 12.0, 2.6)),
        ("Rasgado", ret(1550.0, 172.0, 330.0, 74.0), papel.com(Forma::Rasgado(9.0), 4.0)),
    ];
    for (n, r, p) in lista {
        t.pano(r, &p);
        t.texto(vec2(r.meio().x, r.baixo() + 34.0), &l, n);
    }
    // Materiais do mundo no tamanho em que a interface os usa.
    for (i, m) in MATERIAIS.into_iter().enumerate() {
        let r = ret(30.0 + (i % 16) as f32 * 117.0, 315.0 + (i / 16) as f32 * 100.0, 105.0, 62.0);
        let c = match m {
            Mat::Linho | Mat::Papel => LINHO,
            Mat::Feltro => VERMELHO,
            Mat::Madeira => cor(0xA9794C, 1.0),
            Mat::Metal => cor(0xA9AAA5, 1.0),
            Mat::Trico => cor(0xC98F2B, 1.0),
            Mat::Couro => cor(0x8A5230, 1.0),
            Mat::Jeans => cor(0x46658A, 1.0),
            _ => cor(0xC4AE86, 1.0),
        };
        t.pano(r, &Pano::novo(c, Some(m)));
        t.texto(vec2(r.meio().x, r.baixo() + 24.0), &l, &format!("{m:?}"));
    }
    // Costuras: do ponto miúdo ao graúdo, reto e em volta do redondo.
    let mut x = 30.0;
    for (rec, pt, g) in [(6.0, 7.0, 1.6), (8.0, 10.0, 2.2), (9.0, 13.0, 3.0), (11.0, 17.0, 4.0)] {
        t.pano(ret(x, 635.0, 200.0, 110.0), &Pano::novo(PINHO, Some(Mat::Feltro)).costurado(LINHA, rec, pt, g));
        t.pano(ret(x + 45.0, 760.0, 110.0, 110.0), &Pano::novo(cor(0x6A3F5B, 1.0), Some(Mat::Feltro)).com(Forma::Redondo, 0.0).costurado(LINHA, rec, pt, g));
        t.texto(vec2(x + 100.0, 895.0), &l, &format!("{rec} {pt} {g}"));
        x += 225.0;
    }
    // O fio que costura, do nada ao completo.
    t.pano(ret(950.0, 635.0, 420.0, 230.0), &linho);
    t.pano(ret(1390.0, 635.0, 420.0, 230.0), &Pano::novo(PINHO, Some(Mat::Feltro)));
    for (i, f) in [0.0, 0.2, 0.5, 0.83, 1.0].into_iter().enumerate() {
        let y = 660.0 + i as f32 * 40.0;
        t.fio(ret(970.0, y, 380.0, 8.0), f, VERMELHO, cor(0x8A7658, 0.6));
        t.fio(ret(1410.0, y, 380.0, 8.0), f, cor(0xE0563D, 1.0), cor(0xF3ECDC, 0.4));
    }
    // Figuras do tamanho de cartaz ao de ícone, viradas em silhueta, sombra e luz.
    let mut x = 30.0;
    for s in [160.0, 96.0, 64.0, 40.0, 24.0] {
        t.figura(ret(x, 910.0, s, s), "bola", [1.0; 4], 0.0);
        x += s + 20.0;
    }
    t.figura_tingida(ret(x, 910.0, 96.0, 96.0), "bola", [1.0; 4], 0.2, alfa(TINTA, 0.8));
    t.sombra(ret(x + 160.0, 930.0, 160.0, 90.0), 12.0, 16.0, cor(0x0B1410, 0.6));
    t.halo(vec2(x + 460.0, 975.0), 120.0, cor(0xFFD98A, 0.7));
}

/// Superfícies que levam texto, em várias escalas da trama, e o que se prende nelas.
fn fundos(t: &mut Tela) {
    t.liso(ret(0.0, 0.0, t.w, t.h), 0.0, cor(0x66704A, 1.0));
    let texto = "Fecha sozinha ao pôr do sol. Quem ficar do lado de fora espera.";
    let lista = [
        (Mat::Linho, LINHO, [60.0, 90.0, 130.0, 180.0], [0.9, 0.7, 0.5, 0.9]),
        (Mat::Feltro, PINHO, [160.0, 220.0, 300.0, 220.0], [0.9, 0.9, 0.9, 0.5]),
        (Mat::Papel, LINHO, [220.0, 420.0, 420.0, 420.0], [0.9, 0.9, 0.9, 0.9]),
    ];
    for (j, (m, c, lad, rel)) in lista.into_iter().enumerate() {
        for i in 0..4 {
            let r = ret(30.0 + i as f32 * 350.0, 30.0 + j as f32 * 200.0, 330.0, 180.0);
            let semente = if j == 2 && i > 1 { i as f32 * 0.95 - 0.95 } else { 0.0 };
            t.pano(r, &Pano { ladrilho: lad[i], relevo: rel[i], semente, ..Pano::novo(c, Some(m)) });
            let tinta = if j == 1 { GIZ } else { TINTA };
            t.texto(vec2(r.x + 20.0, r.y + 40.0), &Letra::nova(Fonte::Titulo, 30.0, tinta), "Porta de Vó Ana");
            t.paragrafo(vec2(r.x + 20.0, r.y + 56.0), &Letra::nova(Fonte::Texto, 20.0, tinta), texto, 290.0, 27.0);
            t.texto(vec2(r.x + 20.0, r.baixo() - 14.0), &Letra::nova(Fonte::Texto, 17.0, tinta), &format!("ladrilho {} relevo {} semente {semente}", lad[i], rel[i]));
        }
    }
    // Uma volta inteira do papel, para saber onde ficam as manchas e os vincos.
    t.pano(ret(1440.0, 30.0, 420.0, 420.0), &Pano { ladrilho: 420.0, sombra: 0.0, bisel: 0.0, raio: 0.0, ..Pano::novo(LINHO, Some(Mat::Papel)) });
    t.cordao(vec2(1450.0, 480.0), vec2(1600.0, 640.0), vec2(1880.0, 470.0), 6.0, LINHA);
    t.cordao(vec2(1450.0, 560.0), vec2(1660.0, 560.0), vec2(1880.0, 600.0), 3.0, VERMELHO);
    for (i, f) in [0.0, 0.3, 0.75, 1.0].into_iter().enumerate() {
        let c = vec2(1500.0 + i as f32 * 100.0, 700.0);
        t.pano(Ret::em_volta(c, 76.0, 76.0), &Pano::novo(PINHO, Some(Mat::Feltro)).com(Forma::Redondo, 0.0));
        t.anel(c, 30.0, 3.0, f, cor(0xE0563D, 1.0), alfa(GIZ, 0.4));
    }
}

/// Recortes de feltro e o risco de giz deles, metal de vários tamanhos, verniz e trama calma.
fn recortes(t: &mut Tela) {
    t.pano(ret(0.0, 0.0, t.w, t.h), &Pano { sombra: 0.0, bisel: 0.0, raio: 0.0, ..Pano::novo(cor(0x33406A, 1.0), Some(Mat::Feltro)) });
    let f = |c: u32| Pano::novo(cor(c, 1.0), Some(Mat::Feltro));
    let lista = [
        (ret(40.0, 40.0, 150.0, 200.0), f(0x47603C).com(Forma::Ponta(0.0), 8.0)),
        (ret(230.0, 40.0, 90.0, 200.0), f(0x7A5236).com(Forma::Ponta(50.0), 8.0)),
        (ret(360.0, 90.0, 240.0, 150.0), f(0xC8452F).com(Forma::Morro, 10.0)),
        (ret(640.0, 40.0, 200.0, 200.0), f(0x47603C).com(Forma::Colina(-30.0, 30.0), 0.0)),
        (ret(880.0, 60.0, 420.0, 170.0), f(0x6A3F5B).com(Forma::Meia(120.0, 60.0), 18.0)),
    ];
    // A meia de tricô, com punho, listras, calcanhar e bico de outra cor.
    let meia = ret(880.0, 290.0, 420.0, 170.0);
    let trico = |c: u32| Pano { ladrilho: 120.0, ..Pano::novo(cor(c, 1.0), Some(Mat::Trico)) }.com(Forma::Meia(120.0, 60.0), 14.0);
    t.pano(meia, &trico(0x6A3F5B));
    for (r, c) in [(ret(meia.x, meia.y, 34.0, 200.0), 0xF3ECDC), (ret(meia.x + 46.0, meia.y, 14.0, 200.0), 0xC8452F), (ret(meia.dir() - 54.0, meia.y, 60.0, 54.0), 0xC8452F), (ret(meia.dir() - 130.0, meia.baixo() - 40.0, 140.0, 50.0), 0xC8452F)] {
        t.recortado(r, |t| t.pano(meia, &Pano { sombra: 0.0, ..trico(c) }));
    }
    for (r, p) in lista {
        if matches!(p.forma, Forma::Meia(..)) {
            t.pano(r, &p);
            continue;
        }
        t.pano(r, &p.costurado(LINHA, 8.0, 10.0, 2.4));
        t.pano(ret(r.x, r.y + 240.0, r.w, r.h), &Pano { sombra: 0.0, bisel: 0.0, ..Pano::novo(alfa(GIZ, 0.0), None) }.com(p.forma, p.raio).costurado(alfa(GIZ, 0.7), 5.0, 9.0, 2.0));
    }
    let metal = Pano::novo(cor(0xB9BAB4, 1.0), Some(Mat::Metal));
    let latao = Pano::novo(cor(0xC9A25A, 1.0), Some(Mat::Metal));
    for (j, m) in [metal, latao].into_iter().enumerate() {
        let y = 540.0 + j as f32 * 130.0;
        t.pano(ret(40.0, y, 60.0, 90.0), &m.com(Forma::Caixa, 6.0));
        t.pano(ret(120.0, y + 20.0, 220.0, 26.0), &m.com(Forma::Caixa, 5.0));
        t.pano(ret(370.0, y, 80.0, 80.0), &m.com(Forma::Redondo, 0.0));
        t.pano(ret(480.0, y, 80.0, 80.0), &m.com(Forma::Argola(26.0), 0.0));
        t.pano(ret(590.0, y + 20.0, 30.0, 30.0), &Pano { bisel: 3.0, ..m.com(Forma::Argola(8.0), 0.0) });
        t.pano(ret(650.0, y + 25.0, 380.0, 22.0), &m.com(Forma::Agulha, 0.0));
        t.pano(ret(650.0, y + 65.0, 200.0, 12.0), &Pano { bisel: 3.0, ..m.com(Forma::Agulha, 0.0) });
    }
    for (i, (m, c)) in [(Mat::Cera, 0xE3B53C), (Mat::Louca, 0xC8452F), (Mat::Louca, 0xF3ECDC)].into_iter().enumerate() {
        t.pano(ret(1080.0 + i as f32 * 110.0, 540.0, 90.0, 90.0), &Pano { bisel: 30.0, ..Pano::novo(cor(c, 1.0), Some(m)) }.com(Forma::Redondo, 0.0));
        t.pano(ret(1080.0 + i as f32 * 110.0, 660.0, 34.0, 34.0), &Pano { bisel: 14.0, ..Pano::novo(cor(c, 1.0), Some(m)) }.com(Forma::Redondo, 0.0));
    }
    for (i, trama) in [1.0, 0.6, 0.35, 0.15].into_iter().enumerate() {
        for (j, p) in [Pano { ladrilho: 420.0, semente: 3.0, ..Pano::novo(cor(0xEFE7D2, 1.0), Some(Mat::Papel)) }, Pano { ladrilho: 90.0, relevo: 0.7, ..Pano::novo(LINHO, Some(Mat::Linho)) }].into_iter().enumerate() {
            let r = ret(1430.0 + j as f32 * 240.0, 30.0 + i as f32 * 210.0, 220.0, 190.0);
            t.pano(r, &Pano { trama, relevo: p.relevo * (0.4 + 0.6 * trama), ..p });
            t.paragrafo(vec2(r.x + 16.0, r.y + 16.0), &Letra::nova(Fonte::Texto, 20.0, TINTA), &format!("Trama {trama}: fecha sozinha ao pôr do sol. Quem ficar do lado de fora espera."), 190.0, 27.0);
        }
    }
}

/// Chapas de lata em várias escalas e tudo que se imprime nelas: forma cheia, contorno, retícula, mar penteado e foto.
fn impressos(t: &mut Tela) {
    const PRETO: Cor = cor(0x1E1B17, 1.0);
    const LUZ: Cor = cor(0xFFA23C, 1.0);
    t.liso(ret(0.0, 0.0, t.w, t.h), 0.0, cor(0x0C0C0C, 1.0));
    let lata = |c: u32| Pano { bisel: 7.0, raio: 14.0, sombra: 24.0, ..Pano::novo(cor(c, 1.0), Some(Mat::Lata)) };
    for (i, (c, ladrilho, trama)) in [(0xF2E3BF, 420.0, 1.0), (0xF2E3BF, 700.0, 0.7), (0x2C5F8A, 700.0, 0.7), (0xE8563F, 900.0, 0.5)].into_iter().enumerate() {
        t.pano(ret(30.0 + i as f32 * 470.0, 24.0, 450.0, 170.0), &Pano { ladrilho, trama, ..lata(c) });
    }
    let campo = ret(30.0, 220.0, 1160.0, 830.0);
    t.chapa(campo, &Pano { ladrilho: 700.0, trama: 0.7, ..lata(0xF2E3BF) });
    t.recortado(campo.dentro(20.0), |t| {
        t.tinta(ret(campo.x, campo.y, campo.w, 330.0), &Tinta::nova(PRETO));
        t.tinta(ret(campo.x, campo.y + 300.0, campo.w, 130.0), &Tinta { padrao: Padrao::Ondas(96.0, PRETO), ..Tinta::nova(LINHO) });
        for (k, giro) in [-0.75f32, -1.1, -1.4].into_iter().enumerate() {
            let (de, longe) = (vec2(150.0, 330.0), 760.0);
            let meio = de + vec2(-giro.sin(), giro.cos()) * longe * 0.5;
            let padrao = [Padrao::Cheio, Padrao::Reticula(1.0, 0.3), Padrao::Reticula(0.6, 0.0)][k];
            t.tinta(Ret::em_volta(meio, 160.0, longe), &Tinta { giro, padrao, ..Tinta::nova(LUZ).com(Forma::Gota(10.0), 0.0) });
        }
        // A mesma forma com a cor fora do lugar e o traço preto no lugar.
        for (k, forma) in [Forma::Ponta(60.0), Forma::Gota(4.0), Forma::Redondo, Forma::Argola(30.0), Forma::Morro, Forma::Etiqueta(-26.0, 0.0), Forma::Etiqueta(26.0, 7.0)].into_iter().enumerate() {
            let r = ret(80.0 + k as f32 * 155.0, 700.0, 120.0, 130.0);
            let r = if k > 4 { ret(r.x, r.y + 40.0, 140.0, 54.0) } else { r };
            t.tinta(r.mais(vec2(2.0, -1.5)), &Tinta::nova([VERMELHO, cor(0x2C5F8A, 1.0), cor(0xD9A02E, 1.0)][k % 3]).com(forma, 4.0));
            t.tinta(r, &Tinta { padrao: Padrao::ReticulaDeLado(0.0, 0.7), ..Tinta::nova(PRETO).com(forma, 4.0) });
            t.tinta(r, &Tinta { traco: 2.5, ..Tinta::nova(PRETO).com(forma, 4.0) });
        }
        for (k, (a, b)) in [(0.0, 1.0), (0.1, 0.1), (0.5, 0.5), (0.9, 0.9)].into_iter().enumerate() {
            t.tinta(ret(80.0 + k as f32 * 190.0, 880.0, 170.0, 120.0), &Tinta { padrao: Padrao::ReticulaDeLado(a, b), ..Tinta::nova(PRETO) });
        }
    });
    for (k, lado) in [220.0, 110.0, 60.0, 44.0].into_iter().enumerate() {
        t.pano(ret(1230.0, 230.0 + k as f32 * 200.0, 470.0, 190.0), &lata(0xF2E3BF));
        t.impressa(ret(1235.0, 235.0 + k as f32 * 200.0, lado, lado), "bola", 0.0, vec2(1.5, -1.0));
        t.impressa_no_papel(ret(1470.0, 235.0 + k as f32 * 200.0, lado, lado), "bola", 0.0, Vec2::ZERO, cor(0xF2E3BF, 1.0));
    }
}

fn letras(t: &mut Tela) {
    t.pano(ret(0.0, 0.0, t.w * 0.5, t.h), &Pano { sombra: 0.0, bisel: 0.0, raio: 0.0, ..Pano::novo(LINHO, Some(Mat::Linho)) });
    t.pano(ret(t.w * 0.5, 0.0, t.w * 0.5, t.h), &Pano { sombra: 0.0, bisel: 0.0, raio: 0.0, ..Pano::novo(PINHO, Some(Mat::Feltro)) });
    for (lado, c) in [(0.0, TINTA), (t.w * 0.5, GIZ)] {
        let mut y = 20.0;
        for f in [Fonte::Titulo, Fonte::Leve, Fonte::Texto, Fonte::Forte] {
            for tam in [17.0, 20.0, 22.0, 26.0, 34.0, 48.0] {
                y += tam * 0.95 + 8.0;
                t.texto(vec2(lado + 40.0, y), &Letra::nova(f, tam, c), "Porta de Vó Ana 0123456789 Relógio, Fé");
            }
            y += 14.0;
        }
    }
    let titulo = Letra { bordado: 0.10, ..Letra::nova(Fonte::Titulo, 96.0, cor(0xC8452F, 1.0)) };
    t.texto(vec2(40.0, 1040.0), &titulo, "Dia 12, Noite");
    t.texto(vec2(t.w * 0.5 + 40.0, 1040.0), &titulo.com_cor(GIZ), "Dia 12, Noite");
    let y = t.paragrafo(vec2(560.0, 60.0), &Letra::nova(Fonte::Texto, 21.0, TINTA), "Aviso da semana: a ponte velha fecha para conserto. A frase longa precisa quebrar em linhas que cabem.", 360.0, 29.0);
    t.liso(ret(560.0, 60.0 + y, 360.0, 2.0), 1.0, VERMELHO);
}
