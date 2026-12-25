//! Os tipos de mundo que o motor desenha, cada um em uma função curta para copiar. Não abre janela: grava PNG.
//!
//! ```text
//! cargo run -q -p vitrine --example mundos                         lista os nomes
//! cargo run -q -p vitrine --example mundos -- aberto --hora 17.8   um mundo, na hora pedida
//! cargo run -q -p vitrine --example mundos -- todos
//! cargo run -q -p vitrine --example mundos -- farol --varrer       seis quadros seguidos, com os fachos girando 1 grau em cada
//! cargo run -q -p vitrine --example mundos -- medir                quanto custa cada coisa neste PC
//! ```
use forja::esqueleto::{Medidas, N, Osso, Pose, Repouso, boneco};
use forja::prelude::*;
use glam::{Affine3A, Vec4};
use motor::agua::onda;
use motor::clima::*;
use motor::*;
use std::time::Instant;
use tela::{CELULA, Fonte, Forma, Letra, Pano, Rato, Ret, Tela, cor as tinta, id, misto, ret};
use vitrine::{motor, arquivo};

const W: u32 = 1600;
const H: u32 = 900;
const ESCALA: f32 = 0.72;
/// A foto é o último destes quadros: os de antes assentam a suavização.
const QUADROS: u32 = 48;

/// O chão e o mato vão para o motor uma vez só; a cena, a cada quadro.
struct Mundo {
    terreno: Terreno,
    tipos: Vec<(Id, bool)>,
    plantas: Vec<Planta>,
    cena: Cena,
}

type Montar = fn(&mut Reserva, f32) -> Mundo;
/// Nome, hora da foto e quem monta.
const MUNDOS: &[(&str, f32, Montar)] = &[
    ("maquete", 9.5, maquete),
    ("aberto", 9.0, aberto),
    ("deserto", 16.6, deserto),
    ("neve", 9.0, neve),
    ("masmorra", 0.0, masmorra),
    ("mar", 10.0, mar),
    ("tempestade", 0.0, tempestade),
    ("de_lado", 9.0, de_lado),
    ("de_cima", 17.3, de_cima),
    ("primeira_pessoa", 16.8, primeira_pessoa),
    ("farol", -8.0, farol),
    ("lanterna", 0.0, lanterna),
    ("palco", 0.0, palco),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let hora = args.iter().position(|a| a == "--hora").and_then(|k| args.get(k + 1)).and_then(|h| h.parse().ok());
    let quer = |nome: &str| args.iter().any(|a| a == nome || a == "todos");
    if args.iter().any(|a| a == "medir") {
        return medir();
    }
    let mut fotos = 0;
    let mut mt = motor(Reserva::default(), W, H, ESCALA);
    let mut salvar = |nome: &str, foto: &[u8]| {
        let arq = arquivo(&format!("mundo_{nome}"));
        salvar_png(&arq, W, H, foto).expect("gravar foto");
        println!("{}", arq.display());
        fotos += 1;
    };
    for (nome, h, fazer) in MUNDOS.iter().filter(|m| quer(m.0)) {
        let cena = entrar(&mut mt, *fazer, hora.unwrap_or(*h));
        if args.iter().any(|a| a == "--varrer") {
            varrer(&mut mt, &cena, |k, foto| salvar(&format!("{nome}_{k}"), foto));
            continue;
        }
        salvar(nome, &mt.foto(&cena, QUADROS));
    }
    if quer("figuras") {
        salvar("figuras", &figuras(&mut mt));
    }
    if fotos == 0 {
        println!("mundos: {}, figuras", MUNDOS.iter().map(|m| m.0).collect::<Vec<_>>().join(", "));
    }
}

/// Troca o mundo que está no motor.
fn entrar(mt: &mut Motor, fazer: Montar, hora: f32) -> Cena {
    let mut r = Reserva::default();
    let m = fazer(&mut r, hora);
    mt.malhas(r);
    mt.terreno(&m.terreno);
    mt.plantar(m.tipos, &m.plantas);
    m.cena
}

/// Gira os fachos 1 grau por quadro e entrega os seis últimos: borda, sombra e luz no ar não podem piscar nem deixar
/// rastro.
fn varrer(mt: &mut Motor, cena: &Cena, mut salvar: impl FnMut(u32, &[u8])) {
    let alvo = mt.gpu.alvo("varrer", W, H, mt.formato());
    mt.cortar();
    for q in 0..QUADROS {
        let mut c = Cena { t: cena.t + q as f32 * cena.dt, ..cena.clone() };
        let giro = Quat::from_rotation_y((q as f32 - QUADROS as f32 + 3.0).to_radians());
        c.fachos.iter_mut().for_each(|f| f.rumo = giro * f.rumo);
        mt.desenhar(&c, &alvo.v, |_, _, _| {});
        if q + 6 >= QUADROS {
            salvar(q + 6 - QUADROS, &mt.gpu.ler_pixels(&alvo));
        }
    }
}

// ---------- os mundos ----------

/// Maquete: câmera no alto com lente de miniatura e a neblina da mata fechando em volta da origem.
fn maquete(r: &mut Reserva, hora: f32) -> Mundo {
    let riacho = |x: f32| -6.0 + 1.8 * (x * 0.22).sin();
    let largo = |p: Vec2| (p.y - riacho(p.x)).abs();
    let altura = |p: Vec2| fbm2(p / 96.0 + 0.5, 14, 3, 3) * 2.2 * degrau(7.0, 18.0, p.length()) - 1.1 * degrau(1.9, 0.7, largo(p));
    let terreno = Terreno::novo(96.0, 385, 1024, altura, |p| {
        let uv = p / 96.0 + 0.5;
        let terra = degrau(5.2, 3.0, p.length() + fbm2(uv, 24, 3, 8) * 3.0);
        let folhas = degrau(0.0, 0.25, fbm2(uv, 11, 3, 4)) * (1.0 - terra);
        [terra, 1.0 - terra - folhas, folhas, 1.0]
    })
    .com_riacho(&(-48..=48).map(|x| vec2(x as f32, riacho(x as f32))).collect::<Vec<_>>(), 4.0);

    let mut cena = Cena::nova(Camera::em_volta(vec3(0.3, 0.7, -0.8), 25.0, 28.0, 34.0, 30.0), FLORESTA.em(hora));
    let noite = cena.clima.noite;
    let casa = pronta(r, casa());
    cena.corpos.push(Corpo { aceso: noite, ..Corpo::novo(casa, em(vec3(-1.6, 0.0, -1.8), 24.0, 1.0)) });
    let poste = pronta(r, poste());
    cena.corpos.push(Corpo { aceso: noite, ..Corpo::novo(poste, em(vec3(2.6, 0.0, 0.6), 0.0, 1.0)) });
    if noite > 0.0 {
        cena.lampadas = vec![luz(vec3(2.6, 1.75, 0.6), 5.0 * noite, 9.0), luz(vec3(-0.9, 1.0, 0.2), 1.6 * noite, 4.0)];
    }
    let gente = Gente::nova(r);
    for (x, z, giro, f) in [(1.2, 1.9, -70.0, 0.1), (3.4, 2.3, 120.0, 0.45), (-3.6, 2.4, 40.0, 0.8)] {
        gente.por(&mut cena, em(vec3(x, 0.0, z), giro, 1.0), &andando(f), Vec3::ONE);
    }
    let mut d = Dado::novo(4);
    let arvores: Vec<Id> = (0..3).map(|s| pronta(r, arvore(s))).collect();
    let pedras: Vec<Id> = (0..3).map(|s| pronta(r, pedra(vec3(1.0, 0.7, 0.8), s))).collect();
    for k in 0..90 {
        let p = Vec2::from_angle(k as f32 * 2.4) * d.entre(8.5, 30.0);
        let (ids, k) = if d.chance(0.72) { (&arvores, d.entre(0.8, 1.5)) } else { (&pedras, d.entre(0.4, 1.3)) };
        // A frente fica livre para a câmera.
        if largo(p) > 2.4 && (p.normalize() - Vec2::from_angle(1.1)).length() > 0.9 {
            cena.corpos.push(Corpo::novo(*d.escolhe(ids), em(vec3(p.x, altura(p) - 0.05, p.y), d.f() * 360.0, k)));
        }
    }
    let capim = r.guardar(&capim());
    let plantas = semear(26_000, Vec2::ZERO, 34.0, |p, d| (p.length() > 4.4 + d.f() * 2.0 && largo(p) > 1.7).then(|| vec3(p.x, altura(p), p.y)));
    Mundo { terreno, tipos: vec![(capim, false)], plantas, cena }
}

/// Aberto: terceira pessoa. Sombra, lâmpadas e neblina seguem o personagem, e o horizonte some no céu.
fn aberto(r: &mut Reserva, hora: f32) -> Mundo {
    let aqui = vec2(40.0, 60.0);
    let torre = vec2(66.0, -52.0);
    let trilha = |p: Vec2| {
        let t = ((60.0 - p.y) / 112.0).clamp(0.0, 1.0);
        (p.x - mistura(40.6, 66.0, t) - (t * 9.0).sin() * 7.0 * t).abs()
    };
    let altura = |p: Vec2| {
        let (uv, longe) = (p / 512.0 + 0.5, p.distance(aqui));
        let colinas = fbm2(uv, 9, 4, 3) * mistura(3.0, 15.0, degrau(20.0, 120.0, longe)) + 13.0 * (-(p.distance(torre) / 26.0).powi(2)).exp();
        colinas - 1.2 * degrau(6.0, 0.0, trilha(p)) * degrau(0.0, 20.0, longe) * 0.4 + degrau(130.0, 250.0, longe) * (26.0 + 60.0 * fbm2(uv, 7, 4, 9))
    };
    let mut terreno = Terreno::novo(512.0, 513, 2048, altura, |p| {
        let n = fbm2(p / 512.0 + 0.5, 90, 3, 5);
        let terra = degrau(1.5, 0.7, trilha(p) + n * 1.6);
        let pedra = degrau(0.62, 0.95, altura(p + Vec2::X).max(altura(p + Vec2::Y)) - altura(p).min(altura(p + Vec2::ONE)) + n * 0.3) * (1.0 - terra);
        [terra, 1.0 - terra - pedra, pedra, 1.0]
    });
    terreno.camadas = [
        Camada::de(Mat::Terra, cor::hex(0x9A7852)),
        Camada { mat: Mat::Relva, tons: [cor::hex(0x55702C), cor::hex(0x8C8E3A)] },
        Camada::de(Mat::Pedra, cor::hex(0x8E8778)),
        Camada::de(Mat::Lodo, cor::TERRA),
    ];
    terreno.agua_y = f32::MIN;

    let mut cena = viajante(r, CAMPO.em(hora), aqui, &altura);
    let castelo = pronta(r, castelo());
    cena.corpos.push(Corpo { aceso: cena.clima.noite, ..Corpo::novo(castelo, em(no_chao(torre, &altura), -20.0, 2.2)) });
    let arvores: Vec<Id> = (0..3).map(|s| pronta(r, arvore(s))).collect();
    let pedras: Vec<Id> = (0..3).map(|s| pronta(r, pedra(vec3(1.0, 0.7, 0.8), s))).collect();
    let mut d = Dado::novo(12);
    for _ in 0..700 {
        let p = aqui + d.disco(190.0) - vec2(0.0, 70.0);
        // Bosques: a árvore nasce onde já há outras.
        let mata = fbm2(p / 512.0 + 0.5, 26, 2, 6) > 0.04 || d.chance(0.12);
        if mata && trilha(p) > 5.0 && p.distance(aqui - vec2(0.0, 5.0)) > 9.0 && p.distance(torre) > 14.0 {
            let (ids, k) = if d.chance(0.8) { (&arvores, d.entre(1.1, 2.2)) } else { (&pedras, d.entre(0.5, 2.2)) };
            cena.corpos.push(Corpo::novo(*d.escolhe(ids), em(no_chao(p, &altura), d.f() * 360.0, k)));
        }
    }
    let capim = r.guardar(&capim());
    // O mato do lugar todo é plantado de uma vez: longe da câmera o motor desenha cada vez menos dele.
    let plantas = semear(400_000, aqui - vec2(0.0, 50.0), 120.0, |p, d| (trilha(p) > 0.9 + d.f() * 0.7 && fbm2(p / 512.0 + 0.5, 60, 2, 7) > d.f() * 0.5 - 0.4).then(|| no_chao(p, &altura)));
    Mundo { terreno, tipos: vec![(capim, false)], plantas, cena }
}

/// Deserto: o mesmo jeito do aberto, com dunas, areia nas quatro camadas e o clima `DESERTO`.
fn deserto(r: &mut Reserva, hora: f32) -> Mundo {
    let aqui = vec2(10.0, 40.0);
    // Duna: sobe devagar de um lado, cai depressa do outro, e a crista serpenteia.
    let altura = |p: Vec2| {
        let uv = p / 512.0 + 0.5;
        let x = (p.y / 46.0 + fbm2(uv, 7, 3, 21) * 1.5 + p.x * 0.004).rem_euclid(1.0);
        let forca = degrau(-0.35, 0.35, fbm2(uv, 10, 2, 22)) * 0.75 + 0.25;
        degrau(0.0, 0.74, x) * degrau(1.0, 0.74, x) * 7.5 * forca * degrau(4.0, 26.0, p.distance(aqui)) + fbm2(uv, 40, 3, 23) * 0.8
    };
    let mut terreno = Terreno::novo(512.0, 513, 1024, altura, |p| {
        let pedregulho = degrau(0.18, 0.40, fbm2(p / 512.0 + 0.5, 34, 3, 24));
        [1.0 - pedregulho, 0.0, pedregulho * 0.75, 1.0]
    });
    let areia = Camada { mat: Mat::Areia, tons: [cor::hex(0xCFA468), cor::hex(0xE2BE86)] };
    terreno.camadas = [areia, areia, Camada::de(Mat::Terra, cor::hex(0xC79A66)), areia];
    terreno.agua_y = f32::MIN;

    let mut cena = viajante(r, DESERTO.em(hora), aqui, &altura);
    let coluna: Vec<Id> = [3.2, 2.1, 1.2].iter().map(|a| pronta(r, coluna(*a))).collect();
    let arco = pronta(r, arco());
    let ruina = vec2(18.0, 12.0);
    cena.corpos.push(Corpo::novo(arco, em(no_chao(ruina, &altura) - Vec3::Y * 0.2, 14.0, 1.6)));
    for (k, (x, z)) in [(-7.5, 3.0), (-6.4, -2.2), (6.6, 1.0), (8.6, -3.6), (-12.0, -6.0)].into_iter().enumerate() {
        cena.corpos.push(Corpo::novo(coluna[k % 3], em(no_chao(ruina + vec2(x, z), &altura) - Vec3::Y * 0.15, k as f32 * 70.0, 1.25)));
    }
    let cactos: Vec<Id> = (0..3).map(|s| pronta(r, cacto(s))).collect();
    let pedras: Vec<Id> = (0..3).map(|s| pronta(r, pedra(vec3(1.0, 0.6, 0.8), s).tingir(|_| vec3(1.35, 1.0, 0.70)))).collect();
    let mut d = Dado::novo(31);
    for _ in 0..90 {
        let p = aqui + d.disco(120.0) - vec2(0.0, 50.0);
        if p.distance(aqui - vec2(0.0, 6.0)) > 8.0 && p.distance(ruina) > 9.0 {
            let (ids, k) = if d.chance(0.5) { (&cactos, d.entre(0.8, 1.5)) } else { (&pedras, d.entre(0.3, 1.8)) };
            cena.corpos.push(Corpo::novo(*d.escolhe(ids), em(no_chao(p, &altura), d.f() * 360.0, k)));
        }
    }
    Mundo { terreno, tipos: vec![], plantas: vec![], cena }
}

/// Neve: floco é partícula solta em volta da câmera, e o personagem deixa a trilha na segunda camada.
fn neve(r: &mut Reserva, hora: f32) -> Mundo {
    let aqui = vec2(-20.0, 50.0);
    let cabana = vec2(-29.0, 28.0);
    let altura = |p: Vec2| {
        let (uv, longe) = (p / 512.0 + 0.5, p.distance(aqui));
        let chato = degrau(5.0, 14.0, p.distance(cabana));
        fbm2(uv, 11, 4, 41) * mistura(1.0, 9.0, degrau(10.0, 90.0, longe)) * chato + degrau(80.0, 230.0, longe) * (34.0 + 90.0 * fbm2(uv, 9, 5, 42).abs())
    };
    let passos = |p: Vec2| (p.x - mistura(-20.0, -27.5, degrau(50.0, 30.0, p.y)) - (p.y * 0.5).sin() * 0.3).abs();
    let mut terreno = Terreno::novo(512.0, 513, 2048, altura, |p| {
        let n = fbm2(p / 512.0 + 0.5, 120, 3, 43);
        let trilha = degrau(0.45, 0.20, passos(p) + n * 0.6) * degrau(27.0, 29.0, p.y);
        let pedra = degrau(1.0, 1.5, (altura(p + Vec2::X) - altura(p)).abs() + (altura(p + Vec2::Y) - altura(p)).abs() + n * 0.5) * (1.0 - trilha);
        [1.0 - trilha - pedra, trilha, pedra, 1.0]
    });
    let branca = cor::hex(0xEEF2F8);
    terreno.camadas = [Camada { mat: Mat::Neve, tons: [branca * 0.92, branca] }, Camada::de(Mat::Neve, cor::hex(0xB9C3D2)), Camada::de(Mat::Rocha, cor::hex(0x6F7480)), Camada::de(Mat::Neve, branca)];
    terreno.agua_y = f32::MIN;

    let mut cena = viajante(r, NEVE.em(hora), aqui, &altura);
    let gelada = |m: Malha| m.tingir(|_| Vec3::ONE).cada(|v| if v.n.y > 0.30 && v.brilho == 0.0 { (v.cor, v.mat) = (cor::hex(0xEEF2F8), Mat::Neve) });
    let casa = pronta(r, gelada(casa()));
    let onde = no_chao(cabana, &altura);
    cena.corpos.push(Corpo { aceso: 0.8, ..Corpo::novo(casa, em(onde, 40.0, 1.35)) });
    cena.lampadas.push(luz(onde + vec3(1.8, 1.2, 2.2), 2.5, 6.0));
    let pinheiros: Vec<Id> = (0..3).map(|s| pronta(r, gelada(pinheiro(s)))).collect();
    let mut d = Dado::novo(44);
    for _ in 0..900 {
        let p = aqui + d.disco(170.0) - vec2(0.0, 60.0);
        if (fbm2(p / 512.0 + 0.5, 30, 2, 45) > 0.02 || d.chance(0.1)) && p.distance(aqui - vec2(1.0, 5.0)) > 8.5 && p.distance(cabana) > 6.5 && passos(p) > 3.0 {
            cena.corpos.push(Corpo::novo(*d.escolhe(&pinheiros), em(no_chao(p, &altura), d.f() * 360.0, d.entre(0.8, 1.7))));
        }
    }
    let olho = cena.camera.olho;
    cena.particulas = (0..1400).map(|_| Particula::nova(Tipo::Cisco, olho + vec3(d.mm(14.0), d.mm(9.0), -d.f() * 26.0), d.entre(0.015, 0.035), Vec4::new(1.0, 1.0, 1.0, 0.9))).collect();
    Mundo { terreno, tipos: vec![], plantas: vec![], cena }
}

/// Masmorra: sem terreno, sem sol. Chão e parede são modelos repetidos, e tudo que se vê vem das lâmpadas.
fn masmorra(r: &mut Reserva, _: f32) -> Mundo {
    let mut cena = Cena::nova(Camera { longe: 80.0, ..Camera::nova(vec3(1.9, 2.5, 6.3), vec3(-0.35, 0.9, -5.0), 52.0) }, MASMORRA);
    let mut d = Dado::novo(51);
    let lajes: Vec<Id> = (0..4).map(|s| pronta(r, caixa(1.95, 0.3, 1.95, 0.05).mover(0.0, -0.15, 0.0).tremer(0.03, 1.4, s).pintar(Mat::Pedra, cor::hex(0x8A8378)).triplanar())).collect();
    let muros: Vec<Id> = (0..3).map(|s| pronta(r, muro(2.0, 4.8, s))).collect();
    let coluna = pronta(r, coluna(4.8));
    let tocha = pronta(r, tocha());
    let solto = |c: Corpo, d: &mut Dado| Corpo { tinta: Vec3::splat(d.entre(0.80, 1.15)), ..c };
    for z in -10..4 {
        for x in -2..=2 {
            let c = Corpo::novo(*d.escolhe(&lajes), em(vec3(x as f32 * 2.0, d.mm(0.02), z as f32 * 2.0), d.indice(4) as f32 * 90.0, 1.0));
            cena.corpos.push(solto(c, &mut d));
        }
        for lado in [-1.0, 1.0] {
            let c = Corpo::novo(*d.escolhe(&muros), em(vec3(lado * 5.1, -0.06, z as f32 * 2.0), -90.0 * lado, 1.0));
            cena.corpos.push(solto(c, &mut d));
        }
    }
    for x in [-4.0, -2.0, 2.0, 4.0] {
        cena.corpos.push(Corpo::novo(muros[1], em(vec3(x, 0.0, -20.6), 0.0, 1.0)));
    }
    let portal = pronta(r, arco());
    cena.corpos.push(Corpo::novo(portal, em(vec3(0.0, 0.0, -20.4), 0.0, 1.25)));
    // Fogo quente nas colunas, com um par atrás da câmera para acender a frente da cena; no fundo, a luz fria
    // chama para a porta.
    for z in [6.9, -1.0, -7.0, -13.0] {
        for lado in [-1.0, 1.0] {
            cena.corpos.push(Corpo::novo(coluna, em(vec3(lado * 3.1, 0.0, z), 0.0, 1.0)));
            let fogo = vec3(lado * 2.42, 2.2, z);
            cena.corpos.push(Corpo { aceso: 1.0, sombra: false, ..Corpo::novo(tocha, em(fogo, -90.0 * lado, 1.0)) });
            cena.lampadas.push(luz(fogo + vec3(-0.25 * lado, 0.35, 0.0), 4.2, 8.0));
        }
    }
    cena.lampadas.push(Lampada { p: vec3(0.0, 1.6, -19.0), cor: vec3(0.5, 1.7, 2.6) * 2.2, raio: 9.0 });
    let bau = pronta(r, bau());
    cena.corpos.push(Corpo { aceso: 1.0, ..Corpo::novo(bau, em(vec3(-1.5, 0.0, -5.0), 40.0, 1.0)) });
    cena.lampadas.push(luz(vec3(-1.4, 0.9, -4.8), 1.2, 3.0));
    let gente = Gente::nova(r);
    // Lâmpada não faz sombra: quem anda leva uma mancha debaixo dos pés.
    for (p, giro, f, tom) in [(vec3(0.5, 0.0, 1.2), 185.0, 0.2, 1.0), (vec3(0.9, 0.0, -9.5), 10.0, 0.6, 0.35), (vec3(-0.7, 0.0, -11.0), -15.0, 0.1, 0.35)] {
        gente.por(&mut cena, em(p, giro, 1.0), &andando(f), Vec3::splat(tom));
        cena.marcas.push(Marca::Sombra { p: vec2(p.x, p.z), raio: 1.0, cor: Vec4::new(0.0, 0.0, 0.0, 0.85) });
    }
    cena.particulas = (0..40).map(|_| Particula { luz: Some(1.5), ..Particula::nova(Tipo::Ponto, vec3(d.mm(4.0), d.entre(0.3, 3.5), d.entre(-16.0, 3.0)), 0.02, Vec4::new(1.0, 0.6, 0.25, 0.8)) }).collect();
    Mundo { terreno: Terreno::default(), tipos: vec![], plantas: vec![], cena }
}

/// Mar: `agua_y` marca a altura da água, `com_mar` a estende até o horizonte e o terreno é só a ilha.
fn mar(r: &mut Reserva, hora: f32) -> Mundo {
    let ilha = vec2(9.0, -34.0);
    let beira = |p: Vec2| p.distance(ilha) + fbm2(p / 160.0 + 0.5, 8, 3, 61) * 9.0;
    let altura = |p: Vec2| {
        let b = beira(p);
        3.0 - 4.4 * degrau(5.0, 32.0, b) - 11.0 * degrau(26.0, 60.0, b) + fbm2(p / 160.0 + 0.5, 30, 3, 62) * 0.5
    };
    let mut terreno = Terreno::novo(160.0, 321, 1024, altura, |p| {
        let mato = degrau(16.0, 11.0, beira(p) + fbm2(p / 160.0 + 0.5, 40, 3, 63) * 5.0);
        [1.0 - mato, mato, 0.0, 1.0]
    });
    let areia = |a, b| Camada { mat: Mat::Areia, tons: [cor::hex(a), cor::hex(b)] };
    terreno.camadas = [areia(0xD8BC8C, 0xE8D2A8), Camada { mat: Mat::Relva, tons: [cor::hex(0x4F6B2C), cor::hex(0x7F8C3A)] }, areia(0xD8BC8C, 0xE8D2A8), areia(0xB89C70, 0xCBB084)];
    terreno.agua_y = 0.0;
    let terreno = terreno.com_mar();

    let mut cena = Cena::nova(Camera { longe: 600.0, ..Camera::nova(vec3(-3.0, 2.3, 9.0), vec3(1.5, 1.5, -20.0), 48.0) }, CAMPO.em(hora));
    (cena.centro, cena.area, cena.t) = (vec2(2.0, -18.0), 110.0, 12.0);
    let barco = pronta(r, barco());
    let b = navegar(&cena, vec2(-6.2, -5.5), 140.0);
    cena.corpos.push(Corpo::novo(barco, b));
    Gente::nova(r).por(&mut cena, b * em(vec3(0.0, 0.25, -1.1), 0.0, 1.0), &Pose::nova(), Vec3::ONE);
    let palmeiras: Vec<Id> = (0..3).map(|s| pronta(r, palmeira(s))).collect();
    let pedras: Vec<Id> = (0..3).map(|s| pronta(r, pedra(vec3(1.4, 1.0, 1.1), s))).collect();
    let mut d = Dado::novo(64);
    for k in 0..22 {
        let p = ilha + Vec2::from_angle(k as f32 * 2.4) * d.entre(1.0, 15.0);
        cena.corpos.push(Corpo::novo(*d.escolhe(&palmeiras), em(no_chao(p, &altura), d.f() * 360.0, d.entre(0.9, 1.35))));
    }
    for k in 0..16 {
        let p = ilha + Vec2::from_angle(k as f32 * 2.1) * d.entre(17.0, 26.0);
        cena.corpos.push(Corpo::novo(*d.escolhe(&pedras), em(no_chao(p, &altura) - Vec3::Y * 0.1, d.f() * 360.0, d.entre(0.5, 1.6))));
    }
    let capim = r.guardar(&capim());
    let plantas = semear(5_000, ilha, 14.0, |p, _| (beira(p) < 13.5).then(|| no_chao(p, &altura)));
    Mundo { terreno, tipos: vec![(capim, false)], plantas, cena }
}

/// Tempestade: alto-mar sem terreno nenhum. O barco sobe e tomba com `agua::onda`, a mesma conta da placa.
fn tempestade(r: &mut Reserva, _: f32) -> Mundo {
    let terreno = Terreno { agua_y: 0.0, ..Default::default() }.com_mar();
    let mut cena = Cena::nova(Camera { longe: 500.0, ..Camera::nova(vec3(3.6, 2.6, 8.8), vec3(-0.6, 1.6, -4.0), 46.0) }, TEMPESTADE);
    (cena.t, cena.vento_forca) = (31.0, 3.0);
    let barco = pronta(r, barco());
    let b = navegar(&cena, vec2(-0.8, -1.0), 160.0);
    cena.corpos.push(Corpo::novo(barco, b));
    let lampiao = r.guardar(&esfera(0.09, 6).pintar(Mat::Louca, cor::LUZ_QUENTE).brilhar(1.0));
    let fogo = b * em(vec3(0.0, 1.5, 0.55), 0.0, 1.0);
    cena.corpos.push(Corpo { aceso: 1.6, sombra: false, ..Corpo::novo(lampiao, fogo) });
    cena.lampadas.push(luz(fogo.translation.into(), 5.0, 11.0));
    Gente::nova(r).por(&mut cena, b * em(vec3(0.0, 0.25, -1.1), 10.0, 1.0), &Pose::nova(), Vec3::ONE);
    // Chuva: cisco fino e muito esticado, inclinado pelo vento.
    let mut d = Dado::novo(71);
    let olho = cena.camera.olho;
    cena.particulas = (0..2600).map(|_| Particula { estica: 42.0, giro: 0.28, ..Particula::nova(Tipo::Cisco, olho + vec3(d.mm(12.0), d.mm(8.0), -d.entre(1.5, 24.0)), 0.008, Vec4::new(0.75, 0.85, 1.0, 0.45)) }).collect();
    Mundo { terreno, tipos: vec![], plantas: vec![], cena }
}

/// De lado: a lente é tão longa que quase não há perspectiva. O jogo corre em z = 0, com camadas atrás e na frente.
fn de_lado(r: &mut Reserva, hora: f32) -> Mundo {
    // Esta câmera só vê o horizonte: a cor do céu, aqui, é a da neblina.
    let clima = Clima { neblina: vec3(0.52, 1.02, 1.75), neblina_dist: 0.0, neblina_de: 8.0, neblina_ate: 110.0, neblina_alt: 200.0, neblina_max: 0.80, ..CAMPO.em(hora) };
    let mut cena = Cena::nova(Camera { longe: 400.0, ..Camera::nova(vec3(0.6, 5.0, 62.0), vec3(0.6, 4.3, 0.0), 10.0) }, clima);
    let mut d = Dado::novo(81);
    for (x, y, larg) in [(-9.0, 1.2, 6.0), (-1.6, 2.4, 4.0), (4.6, 1.0, 5.0), (10.5, 4.0, 4.0), (-5.0, 6.0, 3.0)] {
        let p = pronta(r, plataforma(larg, 5.0 + y, d.u() as u64));
        cena.corpos.push(Corpo::novo(p, em(vec3(x, y, 0.0), 0.0, 1.0)));
    }
    let moeda = pronta(r, cilindro(0.26, 0.09, 0.03, 20).mover(0.0, -0.045, 0.0).girar_x(90.0).pintar(Mat::Metal, cor::hex(0xF2B52E)).brilhar(0.3));
    for (x, y) in [(-2.8, 3.4), (-1.6, 3.8), (-0.4, 3.4), (3.0, 4.4), (4.2, 4.9), (5.4, 4.4)] {
        cena.corpos.push(Corpo { aceso: 0.6, ..Corpo::novo(moeda, em(vec3(x, y, 0.0), 25.0 + x * 30.0, 1.0)) });
    }
    let gente = Gente::nova(r);
    gente.por(&mut cena, em(vec3(1.6, 4.0, 0.0), 80.0, 1.1), &pulando(), Vec3::ONE);
    gente.por(&mut cena, em(vec3(5.8, 1.0, 0.0), -90.0, 1.0), &andando(0.2), vec3(1.6, 0.5, 0.4));
    let (arvore, pedra) = (pronta(r, arvore(2)), pronta(r, pedra(vec3(1.0, 0.7, 0.8), 5)));
    for (malha, x, y, z, k) in [(arvore, -7.9, 1.2, -0.7, 0.75), (pedra, -6.6, 1.2, 0.5, 0.5), (arvore, 9.5, 4.0, -0.6, 0.6), (pedra, 3.0, 1.0, 0.7, 0.45)] {
        cena.corpos.push(Corpo::novo(malha, em(vec3(x, y, z), x * 40.0, k)));
    }
    // Atrás, serras cada vez mais dentro da neblina; na frente, folhas escuras que o foco borra.
    for (z, y, tam, verde) in [(-14.0, -7.5, 9.0, 0x6F9440), (-34.0, -9.5, 15.0, 0x4F7B4A), (-62.0, -14.0, 23.0, 0x46707A)] {
        let serra = pronta(r, elipsoide(1.0, 1.0, 0.5, 16).tremer(0.12, 2.0, tam as u32).escalar_t(tam).pintar(Mat::Relva, cor::hex(verde)).triplanar());
        for k in -2..=2 {
            cena.corpos.push(Corpo::novo(serra, em(vec3(k as f32 * tam * 1.15 + d.mm(2.0), y + d.mm(1.5), z), d.mm(20.0), 1.0)));
        }
    }
    let moita = pronta(r, juntar((0..9).map(|k| folha(2.2, 0.7, 0.2, 50.0, 6).girar_z(35.0 + (k % 3) as f32 * 14.0).girar_y(k as f32 * 40.0))).pintar(Mat::Folha, cor::hex(0x24341C)).dois_lados());
    for (x, y) in [(-5.0, 1.2), (-3.4, 0.5), (4.4, 0.4), (6.2, 1.1)] {
        cena.corpos.push(Corpo::novo(moita, em(vec3(x, y, 26.0), x * 50.0, 0.8)));
    }
    cena.camera.desfoque = 0.8;
    Mundo { terreno: Terreno::default(), tipos: vec![], plantas: vec![], cena }
}

/// De cima: multidão. Trezentos bonecos de uma malha só, cada um com a sua pose.
fn de_cima(r: &mut Reserva, hora: f32) -> Mundo {
    let mut terreno = Terreno::novo(96.0, 193, 1024, |p| fbm2(p / 96.0 + 0.5, 12, 3, 91) * 0.5 * degrau(12.0, 24.0, p.length()), |p| {
        let n = fbm2(p / 96.0 + 0.5, 30, 3, 92);
        let praca = degrau(10.5, 9.0, p.length() + n * 3.0);
        let terra = degrau(16.0, 11.0, p.length() + n * 9.0) * (1.0 - praca);
        [terra, 1.0 - terra - praca, praca, 1.0]
    });
    terreno.camadas[2] = Camada::de(Mat::Barro, cor::hex(0x8A8272));
    terreno.agua_y = f32::MIN;
    let camera = Camera::nova(vec3(0.0, 24.5, 13.5), vec3(0.0, 0.0, 0.4), 40.0);
    // Olhando para baixo não há horizonte: qualquer névoa só lavaria a cor.
    let mut cena = Cena::nova(camera, Clima { neblina_dist: 0.0, ..CAMPO.em(hora) });
    let gente = Gente::nova(r);
    gente.por(&mut cena, em(Vec3::ZERO, 30.0, 1.25), &andando(0.2), Vec3::ONE);
    let mut d = Dado::novo(93);
    for k in 0..300 {
        let raio = 4.2 + (k as f32 / 300.0).sqrt() * 12.0 + d.mm(0.5);
        let p = Vec2::from_angle(k as f32 * 2.399_963) * raio * vec2(1.35, 0.9);
        let tom = *d.escolhe(&[vec3(1.5, 0.45, 0.35), vec3(0.5, 0.75, 0.45), vec3(1.3, 1.0, 0.4)]);
        gente.por(&mut cena, em(vec3(p.x, 0.0, p.y), (-p.x).atan2(-p.y).to_degrees() + d.mm(20.0), d.entre(0.9, 1.1)), &andando(d.f()), tom);
    }
    cena.lampadas.push(luz(vec3(0.0, 1.2, 0.0), 3.0, 6.0));
    cena.marcas = vec![
        Marca::Anel { p: Vec2::ZERO, raio: 1.1, tracos: 18.0, cor: Vec4::new(1.0, 0.92, 0.6, 1.0) },
        Marca::Onda { p: Vec2::ZERO, raio: 8.4, f: 0.45, cor: Vec4::new(1.0, 0.42, 0.10, 1.0) },
        Marca::Alcance { p: vec2(9.0, 4.5), raio: 2.4, cor: Vec4::new(1.0, 0.25, 0.15, 0.8) },
        Marca::Leque { p: vec2(-9.0, 4.5), raio: 5.0, rumo: vec2(0.8, -0.6), abre: 60.0, cor: Vec4::new(0.35, 0.75, 1.0, 0.9) },
    ];
    cena.particulas = (0..130)
        .map(|k| {
            let p = Vec2::from_angle(k as f32 * 2.399_963) * (3.6 + d.mm(0.7));
            Particula { luz: Some(3.0), ..Particula::nova(Tipo::Ponto, vec3(p.x, d.entre(0.1, 0.9), p.y), d.entre(0.12, 0.42), Vec4::new(1.0, 0.45, 0.12, 0.7)) }
        })
        .collect();
    let arvores: Vec<Id> = (0..3).map(|s| pronta(r, arvore(s))).collect();
    for k in 0..60 {
        let p = Vec2::from_angle(k as f32 * 2.4) * vec2(d.entre(22.0, 34.0), d.entre(15.0, 26.0));
        cena.corpos.push(Corpo::novo(*d.escolhe(&arvores), em(vec3(p.x, 0.0, p.y), d.f() * 360.0, d.entre(0.8, 1.3))));
    }
    let capim = r.guardar(&capim());
    let plantas = semear(16_000, Vec2::ZERO, 30.0, |p, d| (p.length() > 13.0 + d.f() * 4.0).then(|| vec3(p.x, 0.0, p.y)));
    Mundo { terreno, tipos: vec![(capim, false)], plantas, cena }
}

/// Primeira pessoa: `perto` de 5 cm deixa encostar na parede. O que está na mão é um corpo preso à câmera.
fn primeira_pessoa(r: &mut Reserva, hora: f32) -> Mundo {
    // A muralha corre para o fundo; para lá do parapeito, o vale.
    let altura = |p: Vec2| {
        let uv = p / 512.0 + 0.5;
        -9.0 + fbm2(uv, 9, 4, 101) * 12.0 + degrau(60.0, 220.0, p.length()) * (24.0 + 50.0 * fbm2(uv, 8, 4, 102))
    };
    let mut terreno = Terreno::novo(512.0, 385, 1024, altura, |p| {
        let terra = degrau(0.15, 0.35, fbm2(p / 512.0 + 0.5, 30, 3, 103));
        [terra, 1.0 - terra, 0.0, 1.0]
    });
    terreno.agua_y = f32::MIN;
    let olho = vec3(-0.80, 0.95, 0.0);
    let camera = Camera { perto: 0.05, longe: 500.0, ..Camera::nova(olho, olho + vec3(0.18, -0.06, -1.0), 68.0) };
    let mut cena = Cena { area: 40.0, ..Cena::nova(camera, CAMPO.em(hora)) };
    let mut d = Dado::novo(104);
    let muros: Vec<Id> = (0..3).map(|s| pronta(r, muro(2.0, 3.6, s))).collect();
    let lajes: Vec<Id> = (0..3).map(|s| pronta(r, caixa(1.0, 0.3, 1.0, 0.03).mover(0.0, -0.15, 0.0).tremer(0.02, 1.8, s).pintar(Mat::Pedra, cor::hex(0xA2977F)).triplanar())).collect();
    let ameia = pronta(r, caixa(0.5, 1.3, 2.02, 0.05).mover(0.0, -0.35, 0.0).com(caixa(0.5, 0.5, 1.1, 0.06).mover(0.0, 0.53, 0.0)).tremer(0.04, 1.6, 7).pintar(Mat::Pedra, cor::hex(0x9A8F78)).triplanar());
    for k in -14..2 {
        let z = k as f32 * 2.0;
        cena.corpos.push(Corpo::novo(*d.escolhe(&muros), em(vec3(-1.27, -0.6, z), 90.0, 1.0)));
        cena.corpos.push(Corpo::novo(ameia, em(vec3(1.26, 0.0, z), 0.0, 1.0)));
        for (x, dz) in [(-0.5, 0.0), (0.5, 0.0), (-0.5, 1.0), (0.5, 1.0)] {
            cena.corpos.push(Corpo { tinta: Vec3::splat(d.entre(0.85, 1.1)), ..Corpo::novo(*d.escolhe(&lajes), em(vec3(x, 0.0, z + dz), d.indice(4) as f32 * 90.0, 1.0)) });
        }
    }
    let castelo = pronta(r, castelo());
    cena.corpos.push(Corpo::novo(castelo, em(vec3(-2.0, -7.0, -46.0), 0.0, 2.4)));
    let arvores: Vec<Id> = (0..3).map(|s| pronta(r, arvore(s))).collect();
    for _ in 0..400 {
        let p = d.disco(150.0) + vec2(60.0, -70.0);
        if p.x > 6.0 {
            cena.corpos.push(Corpo::novo(*d.escolhe(&arvores), em(no_chao(p, &altura), d.f() * 360.0, d.entre(1.0, 2.0))));
        }
    }
    let tocha = pronta(r, tocha());
    // Direita, cima e frente da câmera, a 1 u do olho: o objeto da mão anda com elas.
    let [direita, cima, frente] = camera.eixos(1.0).map(Vec3::normalize);
    let mao = olho + direita * 0.24 - cima * 0.24 + frente * 0.42;
    cena.corpos.push(Corpo { aceso: 1.0, sombra: false, ..Corpo::novo(tocha, em(mao, 200.0, 0.40)) });
    cena.lampadas.push(luz(mao + cima * 0.2, 0.5, 3.0));
    Mundo { terreno, tipos: vec![], plantas: vec![], cena }
}

/// Farol: a luz do alto varre o mar de noite e devolve a cor ao que toca; fora dela o mundo é quase cinza. O lugar da
/// hora, aqui, é o do giro da luz, em graus: com `--hora 75` ela vem para a câmera e deixa o rastro na água.
fn farol(r: &mut Reserva, giro: f32) -> Mundo {
    let terreno = Terreno { agua_y: 0.0, ..Default::default() }.com_mar();
    // A noite da tempestade com metade da luz: quanto mais escuro em volta, mais o facho aparece.
    let n = TEMPESTADE;
    let clima = Clima { cor_no_escuro: 0.10, onda: 0.9, sol: vec3(-0.5, 0.55, 0.67).normalize(), sol_cor: n.sol_cor * 0.5, ceu: n.ceu * 0.5, neblina: n.neblina * 0.5, zenite: n.zenite * 0.5, halo: n.halo * 0.5, ..n };
    let mut cena = Cena::nova(Camera { longe: 500.0, ..Camera::nova(vec3(4.0, 24.0, 64.0), vec3(-1.0, 2.0, 2.0), 23.0) }, clima);
    (cena.t, cena.vento_forca, cena.area) = (31.0, 2.0, 90.0);
    let torre = pronta(r, torre_do_farol());
    let pedras: Vec<Id> = (0..3).map(|s| pronta(r, pedra(vec3(1.4, 1.0, 1.1), s))).collect();
    let casa = vec3(-14.0, 0.6, 0.0);
    cena.corpos.push(Corpo { aceso: 2.0, ..Corpo::novo(torre, em(casa, 0.0, 1.0)) });
    for (k, (x, z, tam)) in [(0.0, 0.0, 3.2), (-2.6, 1.0, 2.0), (2.2, 1.9, 1.6), (1.4, -2.2, 2.2)].into_iter().enumerate() {
        cena.corpos.push(Corpo::novo(pedras[k % 3], em(vec3(casa.x + x, -0.9, z), k as f32 * 70.0, tam)));
    }
    // A lâmpada, a 9 u do mar, aponta para baixo: a poça de luz começa a uns 15 u da torre.
    let g = giro.to_radians();
    cena.fachos.push(Facho { boca: 0.28, abre: 6.0, borda: 4.0, ar: 0.4, ..Facho::novo(casa + Vec3::Y * 8.4, vec3(g.cos(), -0.36, g.sin()), 30.0, vec3(1.0, 0.78, 0.45) * 60.0) });
    let barco = pronta(r, barco());
    let em_volta = |giro: f32, d: f32| vec2(casa.x, casa.z) + Vec2::from_angle(giro.to_radians()) * d;
    // Uma pedra alta no caminho da luz e três barcos: dentro dela, na beira e fora.
    cena.corpos.push(Corpo::novo(pedras[1], em(no_chao(em_volta(-14.5, 18.5), &|_| -0.5), 40.0, 2.6)));
    for (p, proa, cor) in [(em_volta(-5.0, 20.5), 30.0, vec3(1.6, 0.35, 0.22)), (em_volta(2.0, 26.0), 100.0, vec3(1.7, 1.15, 0.2)), (em_volta(38.0, 22.0), 70.0, vec3(0.2, 1.1, 1.25))] {
        cena.corpos.push(Corpo { tinta: cor, ..Corpo::novo(barco, navegar(&cena, p, proa)) });
    }
    // Cada gota com o seu tamanho e a sua inclinação: acesas, as iguais viram uma cerca de agulhas.
    let mut d = Dado::novo(111);
    cena.particulas = (0..5000).map(|_| Particula { estica: d.entre(14.0, 40.0), giro: 0.2 + d.mm(0.05), ..Particula::nova(Tipo::Cisco, vec3(d.mm(26.0), d.entre(0.0, 14.0), d.entre(-14.0, 30.0)), d.entre(0.012, 0.022), Vec4::new(0.75, 0.85, 1.0, 0.40)) }).collect();
    Mundo { terreno, tipos: vec![], plantas: vec![], cena }
}

/// Lanterna: a masmorra com as tochas apagadas. O facho sai da mão de quem anda, e cada coluna faz a sua sombra.
fn lanterna(r: &mut Reserva, hora: f32) -> Mundo {
    let mut m = masmorra(r, hora);
    let c = &mut m.cena;
    // As tochas são os únicos corpos sem sombra. Com sombra de verdade, as manchas debaixo dos pés sobram.
    c.corpos.retain(|b| b.sombra && b.ossos.is_none());
    c.lampadas.clear();
    c.marcas.clear();
    c.camera = Camera { longe: 80.0, ..Camera::nova(vec3(2.3, 3.2, 5.2), vec3(0.3, 0.3, -3.6), 46.0) };
    let coluna = pronta(r, coluna(4.8));
    for p in [vec3(1.7, 0.0, -3.4), vec3(-0.3, 0.0, -6.6)] {
        c.corpos.push(Corpo::novo(coluna, em(p, 30.0, 0.8)));
    }
    // O braço direito leva a lanterna à frente: a luz sai da ponta dela, e não do meio do corpo.
    let gente = Gente::nova(r);
    let (onde, mut pose) = (em(vec3(0.5, 0.0, 1.2), 185.0, 1.0), andando(0.2));
    pose.girar(Osso::BracoD, -38.0, 0.0, 0.0);
    gente.por(c, onde, &pose, Vec3::ONE);
    let palma: Vec3 = (onde * pose.mundo(&gente.rep)[Osso::Item as usize]).translation.into();
    let rumo = vec3(0.0, -0.03, -1.0).normalize();
    let ponta = palma + rumo * 0.20;
    let corpo = r.guardar(&lanterna_de_mao());
    c.corpos.push(Corpo { aceso: 2.0, ..Corpo::novo(corpo, Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, rumo), ponta)) });
    c.fachos.push(Facho::novo(ponta, rumo, 12.0, vec3(1.0, 0.9, 0.7) * 14.0));
    // Poeira sem luz própria: só o facho a mostra.
    let mut d = Dado::novo(121);
    c.particulas = (0..600).map(|_| Particula::nova(Tipo::Ponto, vec3(d.mm(4.6), d.entre(0.1, 3.5), d.entre(-14.0, 3.0)), 0.03, Vec4::new(1.0, 0.95, 0.85, 0.8))).collect();
    m
}

/// Palco: o holofote vem do alto e da frente. Atrás do biombo, de 6 cm, alguém se encosta e fica no escuro: a luz não
/// atravessa parede fina.
fn palco(r: &mut Reserva, _: f32) -> Mundo {
    let mut cena = Cena::nova(Camera { longe: 80.0, ..Camera::nova(vec3(8.6, 2.6, 3.0), vec3(0.0, 0.95, 0.0), 32.0) }, MASMORRA);
    let mut d = Dado::novo(131);
    let tabuas: Vec<Id> = (0..3).map(|s| pronta(r, caixa(3.96, 0.2, 0.46, 0.02).mover(0.0, -0.1, 0.0).tremer(0.006, 1.2, s).pintar(Mat::Madeira, cor::MADEIRA))).collect();
    for k in 0..130 {
        let (x, z) = (k % 5, k / 5);
        cena.corpos.push(Corpo { tinta: Vec3::splat(d.entre(0.8, 1.1)), ..Corpo::novo(*d.escolhe(&tabuas), em(vec3(x as f32 * 4.0 - 8.0 + (z % 2) as f32 * 1.7, 0.0, z as f32 * 0.48 - 6.0), 0.0, 1.0)) });
    }
    let prega = |u: f32, v: f32| Quat::from_rotation_y(-mistura(1.6, 5.0, u)) * vec3(6.0 + 0.16 * (u * TAU * 34.0).sin() * (1.4 - v), 5.0 * v, 0.0);
    let cortina = pronta(r, superficie(420, 6, prega).dois_lados().pintar(Mat::Feltro, cor::PANO_VERMELHO));
    cena.corpos.push(Corpo::novo(cortina, Affine3A::IDENTITY));
    // Três folhas em zigue-zague, de costas para nós.
    let folha = |x: f32, giro: f32| caixa(0.80, 1.60, 0.06, 0.01).mover(0.0, 0.80, 0.0).girar_y(giro).mover(x, 0.0, 0.0);
    let biombo = pronta(r, juntar([folha(-0.74, 25.0), folha(0.0, -25.0), folha(0.74, 25.0)]).pintar(Mat::Barro, cor::CREME));
    cena.corpos.push(Corpo::novo(biombo, em(vec3(0.5, 0.0, -0.5), -26.0, 1.0)));
    let gente = Gente::nova(r);
    let mut festa = Pose::nova();
    festa.girar(Osso::BracoE, 0.0, 0.0, 120.0).girar(Osso::BracoD, 0.0, 0.0, -120.0);
    gente.por(&mut cena, em(vec3(-0.5, 0.0, 1.2), 20.0, 1.0), &festa, Vec3::ONE);
    gente.por(&mut cena, em(vec3(0.72, 0.0, -0.76), 150.0, 1.0), &Pose::nova(), vec3(0.5, 0.9, 1.3));
    cena.fachos.push(Facho { boca: 0.15, abre: 14.0, borda: 3.0, ..Facho::novo(vec3(-3.0, 7.0, 6.0), vec3(3.0, -6.6, -6.0), 14.0, vec3(1.0, 0.95, 0.85) * 20.0) });
    Mundo { terreno: Terreno::default(), tipos: vec![], plantas: vec![], cena }
}

/// Figuras: jogo plano. Cada figura é um modelo da Forja fotografado com fundo transparente, e quem desenha o
/// quadro é a `Tela`; não há mundo atrás.
fn figuras(mt: &mut Motor) -> Vec<u8> {
    let mut r = Reserva::default();
    let gente = Gente::nova(&mut r);
    let pecas = [("arvore", pronta(&mut r, arvore(1)), 5.6), ("casa", pronta(&mut r, casa()), 4.4), ("pedra", pronta(&mut r, pedra(vec3(1.0, 0.7, 0.8), 3)), 1.3), ("nuvem", pronta(&mut r, nuvem_de_algodao()), 3.4)];
    mt.malhas(r);
    let mut t = Tela::nova(&mt.gpu, mt.texturas(), mt.formato());
    for (nome, malha, tam) in pecas {
        let mut c = estudio(tam);
        c.corpos.push(Corpo::novo(malha, em(Vec3::ZERO, -25.0, 1.0)));
        let px = mt.figura(&c, CELULA * 2);
        t.guardar_figura(&mt.gpu, nome, CELULA * 2, CELULA * 2, &px);
    }
    // O mesmo passo visto de lado, de frente e de costas: três ângulos, quatro poses cada.
    for (lado, giro) in [("lado", 80.0), ("frente", 10.0), ("costas", 190.0)] {
        for k in 0..4 {
            let mut c = estudio(1.7);
            gente.por(&mut c, em(Vec3::ZERO, giro, 1.0), &andando(k as f32 / 4.0), Vec3::ONE);
            let px = mt.figura(&c, CELULA);
            t.guardar_figura(&mt.gpu, &format!("anda_{lado}_{k}"), CELULA, CELULA, &px);
        }
    }

    // Um quadro do jogo, em pontos de uma tela de 1080 linhas.
    t.comecar(W, H, 1.0, 1.0 / 60.0, Rato { p: vec2(1470.0, 60.0), ..Default::default() });
    const BRANCO: [f32; 4] = [1.0; 4];
    let (larg, chao) = (t.w, 830.0);
    t.liso(ret(0.0, 0.0, larg, t.h), 0.0, tinta(0xF0DDB4, 1.0));
    t.halo(vec2(larg * 0.72, 250.0), 420.0, tinta(0xFFF4D8, 0.9));
    for (x, y, k) in [(120.0, 40.0, 1.0), (760.0, 90.0, 0.7), (1420.0, 20.0, 1.2)] {
        t.figura(ret(x, y, 380.0 * k, 380.0 * k), "nuvem", [1.0, 1.0, 1.0, 0.9], 0.0);
    }
    let morro = |c: u32| Pano { sombra: 0.0, bisel: 0.0, ..Pano::novo(tinta(c, 1.0), None) }.com(Forma::Morro, 0.0);
    for (x, w, h, c) in [(-200.0, 1100.0, 420.0, 0xD9C08A), (700.0, 1400.0, 520.0, 0xD3B67C), (200.0, 900.0, 260.0, 0xB9A562), (1200.0, 1000.0, 300.0, 0xAE9C58)] {
        t.pano(ret(x, chao - h + 20.0, w, h), &morro(c));
    }
    t.pano(ret(-20.0, chao, larg + 40.0, 300.0), &Pano { raio: 0.0, sombra: 0.0, ..Pano::novo(tinta(0x8A6A44, 1.0), Some(Mat::Feltro)) });
    t.pano(ret(-20.0, chao - 6.0, larg + 40.0, 46.0), &Pano::novo(tinta(0x6F8A3C, 1.0), Some(Mat::Feltro)).com(Forma::Picote(9.0, 26.0), 0.0));
    // O pé da figura fica a 98% da altura dela: a câmera do estúdio enquadra o chão ali.
    let mut por = |nome: &str, x: f32, pe: f32, k: f32| t.figura(ret(x - k * 0.5, pe - k * 0.965, k, k), nome, BRANCO, 0.0);
    por("arvore", 260.0, chao + 6.0, 560.0);
    por("casa", 1450.0, chao + 6.0, 470.0);
    por("arvore", 1760.0, chao + 10.0, 480.0);
    por("pedra", 1080.0, chao + 14.0, 150.0);
    for k in 0..4 {
        por(&format!("anda_lado_{k}"), 520.0 + k as f32 * 130.0, chao + 10.0, 210.0);
    }
    por("anda_frente_1", 1240.0, chao + 26.0, 220.0);
    por("anda_costas_1", 1650.0, chao + 26.0, 220.0);
    let placa = Ret::em_volta(vec2(larg * 0.5, 84.0), 520.0, 92.0);
    t.pano(placa, &Pano::novo(tinta(0xB5342B, 1.0), Some(Mat::Feltro)).costurado(tinta(0xEADFC4, 1.0), 9.0, 12.0, 3.0));
    t.texto_em(placa, &Letra::nova(Fonte::Titulo, 46.0, tinta(0xF3ECDC, 1.0)).meio(), "Fase 3: O moinho");
    // `toque` diz se o mouse está em cima e se clicou; pintar o botão é com você.
    let botao = ret(larg - 270.0, 40.0, 210.0, 76.0);
    let b = t.toque(id("pausa"), botao, true);
    let botao = botao.mais(vec2(0.0, -5.0 * b.calor));
    t.pano(botao, &Pano { sombra: 8.0 + 14.0 * b.calor, ..Pano::novo(misto(tinta(0x2E5E6B, 1.0), tinta(0x4A8796, 1.0), b.calor), Some(Mat::Feltro)) });
    t.texto_em(botao, &Letra::nova(Fonte::Forte, 30.0, tinta(0xF3ECDC, 1.0)).meio(), if b.clicou { "Pausado" } else { "Pausar" });

    let alvo = mt.gpu.alvo("jogo plano", W, H, mt.formato());
    let mut e = mt.gpu.dev.create_command_encoder(&Default::default());
    t.pintar(&mt.gpu, &mut e, &alvo.v);
    mt.gpu.fila.submit([e.finish()]);
    mt.gpu.ler_pixels(&alvo)
}

// ---------- o que os mundos repetem ----------

/// Lugar, giro em graus em volta de y e tamanho.
fn em(p: Vec3, giro: f32, k: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(giro.to_radians()), p)
}
fn no_chao(p: Vec2, altura: &dyn Fn(Vec2) -> f32) -> Vec3 {
    vec3(p.x, altura(p), p.y)
}
/// Luz de fogo.
fn luz(p: Vec3, forca: f32, raio: f32) -> Lampada {
    Lampada { p, cor: vec3(1.0, 0.52, 0.20) * forca, raio }
}
/// Último passo de toda peça: divide triângulo grande e assa a sombra das frestas.
fn pronta(r: &mut Reserva, m: Malha) -> Id {
    r.guardar(&Modelo::novo("", m).acabar(0.4, 0.9).malha)
}
fn semear(n: usize, meio: Vec2, raio: f32, onde: impl Fn(Vec2, &mut Dado) -> Option<Vec3>) -> Vec<Planta> {
    let mut d = Dado::novo(17);
    (0..n)
        .filter_map(|_| {
            let p = onde(meio + d.disco(raio), &mut d)?;
            Some(Planta { tipo: 0, p, escala: d.entre(0.7, 1.3), cor: cor::variar(Vec3::ONE, &mut d, 0.2), giro: d.f() * TAU })
        })
        .collect()
}
/// Personagem de costas indo para o fundo, com a câmera atrás do ombro.
fn viajante(r: &mut Reserva, clima: Clima, aqui: Vec2, altura: &dyn Fn(Vec2) -> f32) -> Cena {
    let pe = no_chao(aqui, altura);
    let camera = Camera { longe: 600.0, ..Camera::nova(pe + vec3(0.9, 1.9, 4.6), pe + vec3(0.75, 1.25, -3.0), 52.0) };
    let mut cena = Cena { centro: aqui, piso: pe.y, area: 128.0, ..Cena::nova(camera, clima) };
    Gente::nova(r).por(&mut cena, em(pe, 180.0, 1.0), &andando(0.18), Vec3::ONE);
    cena
}
/// Estúdio das figuras: câmera de lado, um pouco acima, enquadrando `tam` u a partir do chão.
fn estudio(tam: f32) -> Cena {
    let meio = Vec3::Y * tam * 0.48;
    Cena { area: tam * 2.5, ..Cena::nova(Camera::nova(meio + vec3(0.0, tam * 0.9, tam * 6.0), meio, 9.6), Clima::estudio()) }
}
/// Onde fica um barco: na altura da onda e tombado como ela. No jogo o instante é `c.t`; aqui, o da foto.
fn navegar(c: &Cena, p: Vec2, giro: f32) -> Affine3A {
    let (h, n) = onda(c.clima.onda, c.t + (QUADROS - 1) as f32 * c.dt, p);
    Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(giro.to_radians()), vec3(p.x, h, p.y))
}

/// Personagem com ossos. A malha é uma só; cada um leva a sua pose.
struct Gente {
    malha: Id,
    rep: Repouso,
}
impl Gente {
    fn nova(r: &mut Reserva) -> Gente {
        let m = Medidas::default();
        // O manequim tem 1 u. Acima disso só há a corrente solta da cabeça, que serve para testar gesto.
        Gente { malha: r.guardar(&boneco(&m).manter(|p| p.y < 1.0)), rep: m.repouso() }
    }
    fn por(&self, c: &mut Cena, onde: Affine3A, pose: &Pose, tinta: Vec3) {
        let (ini, ossos) = (c.ossos.len() as u32, pose.matrizes(&self.rep));
        // Os ossos de agora e, logo depois, os do quadro anterior. No jogo guarde a pose de antes.
        c.ossos.extend(ossos);
        c.ossos.extend(ossos);
        c.corpos.push(Corpo { ossos: Some((ini, N as u32)), tinta, ..Corpo::novo(self.malha, onde) });
    }
}
/// Caminhada: `f` vai de 0 a 1 a cada dois passos.
fn andando(f: f32) -> Pose {
    let (s, c) = (f * TAU).sin_cos();
    let mut p = Pose::nova();
    p.girar(Osso::CoxaE, -34.0 * s, 0.0, 0.0).girar(Osso::CoxaD, 34.0 * s, 0.0, 0.0);
    p.girar(Osso::CanelaE, 14.0 + 26.0 * c.max(0.0), 0.0, 0.0).girar(Osso::CanelaD, 14.0 + 26.0 * (-c).max(0.0), 0.0, 0.0);
    p.girar_par(Osso::BracoE, Osso::BracoD, 0.0, 0.0, -20.0).girar(Osso::BracoE, 38.0 * s, 0.0, 0.0).girar(Osso::BracoD, -38.0 * s, 0.0, 0.0);
    p.girar_par(Osso::AntebracoE, Osso::AntebracoD, -24.0, 0.0, 0.0).girar(Osso::Peito, 4.0, 7.0 * s, 0.0);
    p.mover(Osso::Raiz, 0.0, 0.025 * (2.0 * f * TAU).cos(), 0.0);
    p
}
fn pulando() -> Pose {
    let mut p = Pose::nova();
    p.girar(Osso::CoxaE, -70.0, 0.0, 0.0).girar(Osso::CanelaE, 80.0, 0.0, 0.0).girar(Osso::CoxaD, 25.0, 0.0, 0.0).girar(Osso::CanelaD, 35.0, 0.0, 0.0);
    p.girar(Osso::BracoE, 20.0, 0.0, 90.0).girar(Osso::BracoD, -40.0, 0.0, -110.0).girar(Osso::Peito, 8.0, 0.0, 0.0);
    p
}

// ---------- peças de palco: simples de propósito, o assunto aqui é a luz ----------

fn capim() -> Malha {
    let mut d = Dado::novo(3);
    let fios = (0..12).map(|k| {
        let tom = cor::variar(cor::hex(0x648036), &mut d, 0.15);
        let v = |p: Vec3, t: f32| Vert { p, uv: vec2(0.3 + t * 0.2, 0.5 + p.z), cor: tom * mistura(0.35, 1.2, t), ao: mistura(0.45, 1.0, t), mat: Mat::Folha, vento: t, ..Default::default() };
        let ponta = vec3(d.entre(0.05, 0.20), d.entre(0.14, 0.34), 0.0);
        Malha { v: vec![v(vec3(0.03, 0.0, 0.02), 0.0), v(vec3(0.03, 0.0, -0.02), 0.0), v(ponta, 1.0)], i: vec![1, 0, 2] }.normais(180.0).girar_y(k as f32 * 137.5)
    });
    // Normal meio virada para cima: o tufo pega a mesma luz do chão e se mistura com ele.
    juntar(fios).cada(|v| v.n = v.n.lerp(Vec3::Y, 0.5).normalize())
}
/// Folhas soltas em volta de bolas escuras, que fazem o miolo.
fn copa(bolas: &[Vec4], folhas: usize, tam: f32, c: Vec3, s: u64) -> Malha {
    let miolo = juntar(bolas.iter().map(|b| esfera(b.w, 5).mover_v(b.truncate())));
    let (a, b) = miolo.limites();
    let fora = espalhar(&miolo, folhas, s, |_, _| true, |p, n, d| {
        let luz = mistura(0.55, 1.15, (p.y - a.y) / (b.y - a.y));
        let vira = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(d.f() * TAU) * Quat::from_rotation_z(d.entre(0.1, 0.7));
        folha(tam * d.entre(0.8, 1.2), tam * 0.6, 0.2, 30.0, 2).pintar(Mat::Folha, cor::variar(c, d, 0.2) * luz).girar(vira).mover_v(p * 0.98).cada(|v| v.n = v.n.lerp(n, 0.65).normalize())
    });
    miolo.escalar_t(0.97).pintar(Mat::Musgo, c * 0.4).com(fora)
}
fn arvore(s: u64) -> Malha {
    let mut d = Dado::novo(s + 70);
    let torto = vec3(d.mm(0.35), 0.0, d.mm(0.35));
    let lenho = galho(&[Vec3::Y * -0.3, vec3(0.0, 1.1, 0.0) + torto * 0.4, vec3(0.0, 2.7, 0.0) + torto], 0.24, 0.11, 0, s);
    let bolas: Vec<Vec4> = (0..7).map(|k| (Vec2::from_angle(k as f32 * 2.4) * (0.95 - 0.12 * k as f32)).extend(0.0).extend(d.entre(0.75, 1.0) - 0.05 * k as f32)).enumerate().map(|(k, b)| Vec4::new(b.x + torto.x, 2.4 + 0.33 * k as f32, b.y + torto.z, b.w)).collect();
    lenho.com(copa(&bolas, 900, 0.30, cor::hex([0x5C7F34, 0x6E8A3A, 0x4C7038][s as usize % 3]), s))
}
fn pinheiro(s: u64) -> Malha {
    let saia = |k: usize| {
        let r = 1.35 - 0.24 * k as f32;
        cone(r, 1.35, 22).cada(|v| v.p.y += if v.p.length() > r * 0.8 { 0.12 * (v.p.x.atan2(v.p.z) * 9.0).sin() } else { 0.0 }).tremer(0.10, 2.2, s as u32 + k as u32).mover(0.0, 0.9 + 0.72 * k as f32, 0.0)
    };
    cilindro(0.16, 1.2, 0.03, 10).pintar(Mat::Casca, cor::CASCA).com(juntar((0..5).map(saia)).normais(40.0).pintar(Mat::Musgo, cor::hex(0x3E5A3A)).triplanar())
}
fn palmeira(s: u64) -> Malha {
    let mut d = Dado::novo(s + 20);
    let topo = vec3(d.entre(0.6, 1.4), d.entre(4.2, 5.4), d.mm(0.5));
    let tronco = curva(&[Vec3::Y * -0.4, vec3(0.05, 1.4, 0.0), topo * vec3(0.45, 0.65, 0.5), topo], 24);
    let anel = |t: f32| 0.17 - 0.07 * t + 0.018 * (t * 60.0).sin().max(0.0);
    let ramo = |k: usize| {
        // Folha comprida, com a beira picada em franjas.
        folha(2.5, 0.95, 0.35, 75.0, 16).pintar(Mat::Folha, cor::hex(0x5F8436)).girar_z(24.0 - (k % 3) as f32 * 17.0).girar_y(k as f32 * 40.0 + (k % 3) as f32 * 11.0).mover_v(topo)
    };
    tubo(&tronco, anel, 10, Ponta::Redonda).pintar(Mat::Casca, cor::hex(0x9A7F5E)).com(juntar((0..11).map(ramo)).dois_lados().vento(|p| p.distance(topo) * 0.3))
}
fn cacto(s: u64) -> Malha {
    let mut d = Dado::novo(s + 90);
    let gomo = |c: &[Vec3], r: f32| tubo(c, |t| r * (1.0 - 0.25 * (t - 0.6).max(0.0)), 14, Ponta::Redonda).cada(|v| v.cor = cor::hex(0x5E8248) * mistura(0.7, 1.15, 0.5 + 0.5 * (v.uv.y / r * 7.0).cos()));
    let mut m = gomo(&curva(&[Vec3::Y * -0.2, vec3(0.03, 1.2, 0.0), vec3(0.0, d.entre(2.0, 2.9), 0.0)], 14), 0.26);
    for (lado, y) in [(1.0, d.entre(0.8, 1.2)), (-1.0, d.entre(1.0, 1.5))] {
        m.somar(gomo(&curva(&[vec3(0.0, y, 0.0), vec3(0.55 * lado, y + 0.05, 0.0), vec3(0.68 * lado, y + 0.8, 0.0)], 12), 0.16));
    }
    m.mat(Mat::Feltro).triplanar()
}
fn casa() -> Malha {
    let parede = caixa(2.6, 1.7, 2.2, 0.06).mover(0.0, 0.85, 0.0).pintar(Mat::Barro, cor::hex(0xE2D3B4));
    let oitao = |z: f32| chapa(&[vec2(-1.3, 0.0), vec2(1.3, 0.0), vec2(0.0, 1.25)], &[], 0.12, 0.02).mover(0.0, 1.66, z).pintar(Mat::Barro, cor::hex(0xE2D3B4));
    // Duas águas: a de lá é a de cá girada.
    let agua = escamas(|u, v| vec3(0.02 + 1.62 * v, 3.02 - 1.52 * v, 1.42 - 2.84 * u), 6, 0.34, &[cor::TELHA, cor::FERRUGEM], 5, |c, s| telha(0.36, 0.44, 0.05, Mat::Barro, c, s));
    let vigas = juntar([-1.27, 1.27].into_iter().flat_map(|x| [-1.07, 1.07].map(|z| tora(vec3(x, 0.0, z), vec3(x, 1.75, z), 0.09, 8))));
    let chamine = caixa(0.42, 1.1, 0.42, 0.05).mover(0.7, 2.9, -0.4).pintar(Mat::Pedra, cor::PEDRA).triplanar();
    juntar([parede, oitao(1.04), oitao(-1.04), agua.clone(), agua.girar_y(180.0), vigas, chamine, porta(0.72, 1.25, cor::PETROLEO, cor::MADEIRA, 3).mover(-0.45, 0.0, 1.14), janela(0.30, cor::MADEIRA, 4).mover(0.62, 0.95, 1.13), janela(0.30, cor::MADEIRA, 6).girar_y(90.0).mover(1.32, 0.95, 0.0)])
}
fn poste() -> Malha {
    let vidro = cilindro(0.13, 0.24, 0.04, 10).mover(0.0, 1.62, 0.0).pintar(Mat::Louca, cor::LUZ_QUENTE).brilhar(1.0);
    cilindro(0.06, 1.6, 0.02, 10).pintar(Mat::Madeira, cor::MADEIRA_ESCURA).com(vidro).com(cone(0.22, 0.2, 12).mover(0.0, 1.86, 0.0).pintar(Mat::Metal, cor::FERRO))
}
/// Parede de blocos com `larg` por `alt`, de frente para +z.
fn muro(larg: f32, alt: f32, s: u64) -> Malha {
    let mut d = Dado::novo(s + 40);
    let fileiras = (alt / 0.6).round() as usize;
    juntar((0..fileiras).flat_map(|j| {
        // Junta desencontrada: uma fileira tem dois blocos, a outra três.
        let cortes: &[f32] = if j % 2 == 0 { &[0.0, 0.5, 1.0] } else { &[0.0, 0.25, 0.75, 1.0] };
        cortes.windows(2).map(|c| {
            let (w, x) = ((c[1] - c[0]) * larg, (c[0] + c[1]) * 0.5 * larg - larg * 0.5);
            let tom = cor::variar(cor::hex(0x8F8676), &mut d, 0.14);
            caixa(w - 0.03, 0.57, 0.5, 0.06).tremer(0.035, 2.2, d.u()).mover(x, 0.3 + j as f32 * 0.6, d.mm(0.03)).pintar(Mat::Pedra, tom)
        }).collect::<Vec<_>>()
    })).triplanar()
}
fn coluna(alt: f32) -> Malha {
    let anel = |r: f32, h: f32, y: f32| cilindro(r, h, 0.05, 20).mover(0.0, y, 0.0);
    let fuste = juntar((0..(alt / 0.8).ceil() as usize).map(|k| cilindro(0.42, 0.80f32.min(alt - k as f32 * 0.8), 0.04, 18).girar_y(k as f32 * 31.0).mover(0.0, k as f32 * 0.8, 0.0)));
    juntar([fuste, anel(0.62, 0.22, 0.0), anel(0.53, 0.14, 0.2)]).tremer(0.03, 1.6, alt as u32).pintar(Mat::Pedra, cor::hex(0xA0967F)).triplanar()
}
fn arco() -> Malha {
    let pedra = |p: Vec3, giro: f32, k: u32| caixa(0.62, 0.50, 0.8, 0.06).tremer(0.03, 2.0, k).girar_z(giro).mover_v(p).pintar(Mat::Pedra, cor::hex(0xA99C80) * (0.9 + 0.05 * (k % 4) as f32));
    let lados = (0..5).flat_map(|k| [-1.25, 1.25].map(|x| pedra(vec3(x, 0.25 + 0.51 * k as f32, 0.0), 0.0, k)));
    let volta = (0..9).map(|k| {
        let a = PI * (k as f32 + 0.5) / 9.0;
        pedra(vec3(a.cos() * 1.25, 2.55 + a.sin() * 1.25, 0.0), a.to_degrees(), k + 9)
    });
    juntar(lados.chain(volta)).triplanar()
}
fn tocha() -> Malha {
    let cabo = tubo(&[vec3(0.0, -0.45, -0.18), vec3(0.0, 0.0, 0.0)], |t| 0.03 + 0.015 * t, 8, Ponta::Plana).pintar(Mat::Madeira, cor::MADEIRA_ESCURA);
    let copo = cone(0.11, 0.2, 12).girar_x(180.0).mover(0.0, 0.14, 0.0).pintar(Mat::Metal, cor::FERRO);
    // Miolo claro e ponta laranja.
    let fogo = torno(&[vec2(0.0, 0.05), vec2(0.06, 0.09), vec2(0.08, 0.16), vec2(0.06, 0.26), vec2(0.03, 0.36), vec2(0.0, 0.46)], 16, 60.0).dobrar(Vec3::Y, Vec3::X, 16.0).cada(|v| (v.mat, v.cor, v.brilho) = (Mat::Cera, cor::hex(0xFFE08A).lerp(cor::hex(0xFF7A1E), degrau(0.12, 0.42, v.p.y)), 1.0));
    juntar([cabo, copo, fogo])
}
/// Aponta para +y, com o meio da lente na origem.
fn lanterna_de_mao() -> Malha {
    let cano = cilindro(0.03, 0.17, 0.004, 20).mover(0.0, -0.24, 0.0).com(cone(0.055, 0.09, 20).girar_x(180.0)).com(cilindro(0.055, 0.02, 0.004, 24).mover(0.0, -0.022, 0.0));
    cano.pintar(Mat::Louca, cor::PANO_VERMELHO).com(cilindro(0.05, 0.004, 0.0, 24).pintar(Mat::Louca, cor::hex(0xFFF3D0)).brilhar(1.0))
}
fn bau() -> Malha {
    let tampa = superficie(12, 1, |u, v| vec3(v - 0.5, 0.26 * (u * PI).sin(), 0.32 * (u * PI).cos()) * vec3(1.1, 1.0, 1.0)).dois_lados().girar_x(-62.0).mover(0.0, 0.62, -0.34);
    let caixote = caixa(1.1, 0.5, 0.66, 0.03).mover(0.0, 0.25, 0.0);
    let ouro = juntar((0..60).map(|k| cilindro(0.07, 0.02, 0.005, 10).girar_x((k * 37 % 50) as f32 - 25.0).mover(((k * 29) % 100) as f32 * 0.009 - 0.45, 0.50 + (k % 5) as f32 * 0.02, ((k * 53) % 100) as f32 * 0.005 - 0.25)));
    juntar([caixote.com(tampa).pintar(Mat::Madeira, cor::MADEIRA), ouro.pintar(Mat::Metal, cor::hex(0xF2B52E)).brilhar(0.25), caixa(1.14, 0.08, 0.70, 0.02).mover(0.0, 0.46, 0.0).pintar(Mat::Metal, cor::LATAO)])
}
/// Casco fechado por um convés: aberto, a água apareceria dentro dele.
fn barco() -> Malha {
    let boca = |t: f32| 0.80 * (1.0 - t.abs().powf(2.6));
    let casco = superficie(28, 14, |u, v| {
        let (t, a) = (u * 2.0 - 1.0, (0.5 - v) * PI);
        vec3(boca(t) * a.sin(), 0.42 + 0.30 * t * t - 0.85 * a.cos() * (1.0 - 0.45 * t * t), t * 2.1)
    });
    let conves = superficie(20, 2, |u, v| vec3(boca(u * 2.0 - 1.0) * (0.5 - v) * 1.94, 0.22 + 0.2 * (u * 2.0 - 1.0).powi(2), (u * 2.0 - 1.0) * 2.05));
    let borda = |l: f32| tubo(&(0..=20).map(|k| k as f32 / 10.0 - 1.0).map(|t| vec3(l * boca(t), 0.42 + 0.30 * t * t, t * 2.1)).collect::<Vec<_>>(), |_| 0.05, 8, Ponta::Redonda);
    let vela = superficie(36, 8, |u, v| vec3((u - 0.5) * mistura(2.3, 1.7, v), 1.05 + v * 1.9, 0.62 + 0.40 * (u * PI).sin() * (v * PI).sin().max(0.0).sqrt())).dois_lados().pintar(Mat::Lona, cor::hex(0xEFE6D2)).cada(|v| if (v.p.x * 1.1 + 0.25).rem_euclid(1.0) < 0.45 { v.cor = cor::PANO_VERMELHO });
    let vara = |y: f32, l: f32| capsula(vec3(-l, y, 0.55), vec3(l, y, 0.55), 0.04, 8);
    juntar([casco.dois_lados().pintar(Mat::Madeira, cor::MADEIRA), conves.dois_lados().pintar(Mat::Madeira, cor::MADEIRA_CLARA), borda(1.0).com(borda(-1.0)).pintar(Mat::Madeira, cor::MADEIRA_ESCURA), cilindro(0.06, 3.3, 0.02, 10).mover(0.0, 0.1, 0.5).com(vara(1.05, 1.2)).com(vara(2.95, 0.9)).pintar(Mat::Madeira, cor::MADEIRA_ESCURA), vela])
}
/// Torre listrada com a lâmpada a 8,4 u do pé.
fn torre_do_farol() -> Malha {
    let tronco = juntar((0..5).map(|k| {
        let (a, b) = (1.25 - 0.10 * k as f32, 1.15 - 0.10 * k as f32);
        torno(&[vec2(0.0, 0.0), vec2(a, 0.0), vec2(b, 1.5), vec2(0.0, 1.5)], 28, 30.0).mover(0.0, 1.5 * k as f32, 0.0).pintar(Mat::Barro, if k % 2 == 0 { cor::hex(0xE9E2D2) } else { cor::PANO_VERMELHO })
    }));
    // Baixa e curta: mais que isso, a varanda cortaria a beira de baixo do facho.
    let varanda = cilindro(0.95, 0.16, 0.04, 28).mover(0.0, 7.34, 0.0).com(cilindro(0.55, 0.12, 0.03, 20).mover(0.0, 8.92, 0.0)).com(cone(0.75, 0.7, 24).mover(0.0, 9.02, 0.0));
    let vidro = cilindro(0.30, 1.4, 0.10, 20).mover(0.0, 7.5, 0.0).pintar(Mat::Louca, cor::LUZ_QUENTE).brilhar(1.0);
    juntar([tronco, varanda.pintar(Mat::Metal, cor::FERRO), vidro])
}
/// Bloco de terra com `larg` por `alt`, de topo gramado em y = 0.
fn plataforma(larg: f32, alt: f32, s: u64) -> Malha {
    let terra = caixa(larg, alt, 2.6, 0.12).refinar(0.5).tremer(0.10, 0.9, s as u32).mover(0.0, -alt * 0.5 - 0.08, 0.0).pintar(Mat::Terra, cor::hex(0x8A6240)).triplanar();
    let grama = caixa(larg + 0.24, 0.34, 2.8, 0.14).refinar(0.3).tremer(0.07, 1.7, s as u32 + 1).mover(0.0, -0.15, 0.0).pintar(Mat::Musgo, cor::hex(0x7FA03E)).triplanar();
    let mut d = Dado::novo(s);
    let pedras = juntar((0..(larg * alt * 0.35) as usize).map(|k| pedra(vec3(0.4, 0.3, 0.3) * d.entre(0.6, 1.3), k as u64).mover(d.mm(larg * 0.42), -d.entre(0.8, alt), 1.24)));
    juntar([terra, grama, pedras])
}
fn castelo() -> Malha {
    let torre = |x: f32, z: f32, r: f32, h: f32| {
        let ameias = caixa(r * 0.42, 0.5, 0.35, 0.03).mover(0.0, h + 0.55, r * 1.02).repetir_em_volta(9);
        let telhado = cone(r * 0.98, h * 0.42, 24).mover(0.0, h + 0.4, 0.0).pintar(Mat::Barro, cor::hex(0x9C4A34));
        let luzes = juntar((0..3).map(|k| caixa(0.22, 0.5, 0.1, 0.02).mover(0.0, h * (0.35 + 0.2 * k as f32), r).girar_y(k as f32 * 50.0 - 30.0))).pintar(Mat::Louca, cor::hex(0x5A4A38)).brilhar(0.8);
        cilindro(r, h, 0.05, 28).com(cilindro(r * 1.14, 0.6, 0.05, 28).mover(0.0, h - 0.1, 0.0)).com(ameias).pintar(Mat::Pedra, cor::hex(0xB5A98F)).triplanar().com(telhado).com(luzes).mover(x, -1.0, z)
    };
    let muralha = caixa(7.0, 4.0, 1.0, 0.06).mover(0.0, 1.0, 0.0).pintar(Mat::Pedra, cor::hex(0xA99D84)).triplanar();
    juntar([torre(-3.6, 0.0, 1.3, 7.0), torre(3.6, 0.0, 1.3, 7.0), torre(0.8, -3.6, 1.9, 11.5), muralha])
}
fn nuvem_de_algodao() -> Malha {
    juntar([(-0.95, 0.9, 0.55), (-0.3, 1.15, 0.80), (0.5, 1.05, 0.70), (1.1, 0.85, 0.45), (0.1, 0.75, 0.65)].map(|(x, y, r)| esfera(r, 10).mover(x, y, 0.0))).tremer(0.12, 2.0, 5).pintar(Mat::Feltro, cor::hex(0xF7F1E4)).triplanar()
}

// ---------- quanto custa ----------

/// Uma tabela pronta para o guia. Rode com `--release`: sem ele a parte do processador sai uma vez e meia maior.
fn medir() {
    let mut mt = motor(Reserva::default(), W, H, ESCALA);
    println!("| caso | mil tri | placa | sombra | ponto | luz | transparente | montar | desenhar |\n|---|---|---|---|---|---|---|---|---|");
    let mut r = Reserva::default();
    let mut praca = de_cima(&mut r, 9.0);
    praca.cena.corpos.retain(|c| c.ossos.is_none());
    (praca.cena.ossos, praca.cena.lampadas, praca.cena.marcas, praca.cena.particulas) = Default::default();
    let simples = boneco(&Medidas::default());
    // Personagem de jogo tem cabelo, dobra e botão: aqui um relevo miúdo faz as vezes deles.
    let rico = simples.clone().refinar(0.035).tremer(0.015, 9.0, 1);
    let gentes = [simples, rico].map(|m| (m.triangulos() as f32 / 1000.0, Gente { malha: r.guardar(&m), ..Gente::nova(&mut r) }));
    let pedras: Vec<Id> = (0..6).map(|s| pronta(&mut r, pedra(vec3(0.5, 0.35, 0.4), s))).collect();
    mt.malhas(r);
    mt.terreno(&praca.terreno);
    mt.plantar(praca.tipos, &praca.plantas);
    // Tudo cabe na tela: `lugar` espalha pelo que a câmera vê.
    let lugar = |k: usize| {
        let p = Vec2::from_angle(k as f32 * 2.399_963) * (k as f32 * 0.618_034).fract().sqrt() * vec2(15.0, 8.0);
        vec3(p.x, 0.0, p.y)
    };
    let base = praca.cena;
    cronometrar(&mut mt, "praça vazia: chão, 60 árvores e mato", &base, |_, _| {});
    for (mil, gente) in &gentes {
        for n in [50, 150, 300, 600] {
            cronometrar(&mut mt, &format!("{n} bonecos de {mil:.0} mil triângulos"), &base, |c, q| (0..n).for_each(|k| gente.por(c, em(lugar(k), k as f32 * 50.0, 1.0), &andando(k as f32 * 0.37 + q as f32 / 60.0), Vec3::ONE)));
        }
    }
    for n in [500, 2000] {
        let mut b = base.clone();
        b.corpos.extend((0..n).map(|k| Corpo::novo(pedras[k % 6], em(lugar(k), k as f32 * 50.0, 1.0))));
        cronometrar(&mut mt, &format!("{n} pedras paradas"), &b, |_, _| {});
    }
    for n in [50, 200] {
        let mut b = Cena { clima: CAMPO.em(22.0), ..base.clone() };
        b.lampadas = (0..n).map(|k| luz(lugar(k) + Vec3::Y, 2.0, 5.0)).collect();
        cronometrar(&mut mt, &format!("{n} lâmpadas de 5 u, de noite"), &b, |_, _| {});
    }
    for n in [1000, 5000] {
        let mut b = base.clone();
        b.particulas = (0..n).map(|k| Particula::nova(Tipo::Algodao, lugar(k) + Vec3::Y, 0.25, Vec4::new(0.8, 0.8, 0.8, 0.5))).collect();
        cronometrar(&mut mt, &format!("{n} tufos de fumaça de 0,5 u"), &b, |_, _| {});
    }
    let mut c = estudio(1.7);
    gentes[1].1.por(&mut c, em(Vec3::ZERO, 80.0, 1.0), &andando(0.2), Vec3::ONE);
    let mut foto = vec![];
    let uma = parede(|| foto = mt.figura(&c, CELULA));
    let mut t = Tela::nova(&mt.gpu, mt.texturas(), mt.formato());
    t.guardar_figura(&mt.gpu, "boneco", CELULA, CELULA, &foto);
    let alvo = mt.gpu.alvo("jogo plano", W, H, mt.formato());
    let plano = parede(|| {
        t.comecar(W, H, 1.0, 1.0 / 60.0, Rato::default());
        for p in (0..2000).map(|k| lugar(k) * 60.0) {
            t.figura(Ret::em_volta(vec2(960.0 + p.x, 540.0 + p.z), 100.0, 100.0), "boneco", [1.0; 4], 0.0);
        }
        let mut e = mt.gpu.dev.create_command_encoder(&Default::default());
        t.pintar(&mt.gpu, &mut e, &alvo.v);
        mt.gpu.fila.submit([e.finish()]);
        mt.gpu.escoar();
    });

    for (nome, h, fazer) in MUNDOS {
        let c = entrar(&mut mt, *fazer, *h);
        cronometrar(&mut mt, nome, &c, |_, _| {});
    }
    // O teto dos fachos: quem mexer na conta deles confere aqui.
    let mut c = entrar(&mut mt, farol, -8.0);
    let barco = c.corpos.last().unwrap().malha;
    for k in 3..12 {
        let p = vec2(-14.0, 0.0) + Vec2::from_angle(k as f32 * 0.7) * (12.0 + 1.5 * k as f32);
        c.corpos.push(Corpo::novo(barco, navegar(&c, p, k as f32 * 50.0)));
    }
    cronometrar(&mut mt, "farol com 12 barcos", &c, |_, _| {});
    let mut c = entrar(&mut mt, masmorra, 0.0);
    let tocha = c.corpos.iter().find(|b| !b.sombra).unwrap().malha;
    for k in 0..32 {
        let (lado, z) = ([-1.0, 1.0][k % 2], 6.0 - (k / 2) as f32 * 1.6);
        c.corpos.push(Corpo { aceso: 1.0, sombra: false, ..Corpo::novo(tocha, em(vec3(lado * 4.7, 2.2, z), -90.0 * lado, 1.0)) });
        c.lampadas.push(luz(vec3(lado * 4.45, 2.55, z), 4.2, 8.0));
    }
    c.fachos.push(Facho::novo(vec3(0.35, 0.55, 0.75), vec3(0.0, -0.03, -1.0), 12.0, vec3(1.0, 0.9, 0.7) * 14.0));
    cronometrar(&mut mt, "masmorra com 40 tochas e uma lanterna", &c, |_, _| {});
    let campo = entrar(&mut mt, aberto, 9.0);
    cronometrar(&mut mt, "aberto, com o centro andando a 14 u/s", &campo, |c, q| {
        let z = -0.23 * q as f32;
        (c.camera.olho.z, c.camera.alvo.z, c.centro.y) = (c.camera.olho.z + z, c.camera.alvo.z + z, c.centro.y + z);
    });
    println!("\nJogo plano, 2000 figuras de 100 pontos: {plano:.1} ms do pedido até a placa acabar.\nFotografar uma figura de {CELULA} pontos: {uma:.0} ms.");
}
/// O mesmo para 40 voltas no relógio de parede.
fn parede(mut volta: impl FnMut()) -> f32 {
    let uma = |_| {
        let t = Instant::now();
        volta();
        t.elapsed().as_secs_f32() * 1000.0
    };
    quarto((0..40).map(uma).collect())
}
/// Outros programas usam o mesmo PC: vale o tempo do quarto mais rápido.
fn quarto(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 4]
}
/// Imprime os ms de 120 quadros, depois de 70 para a sombra do que está parado assentar.
fn cronometrar(mt: &mut Motor, nome: &str, base: &Cena, mexer: impl Fn(&mut Cena, u32)) {
    let alvo = mt.gpu.alvo("medir", W, H, mt.formato());
    mt.cortar();
    let (mut tempos, mut passo): ([Vec<f32>; 9], f32) = Default::default();
    for q in 0..190 {
        let t = Instant::now();
        let mut c = Cena { t: base.t + q as f32 * base.dt, ..base.clone() };
        mexer(&mut c, q);
        let montar = t.elapsed().as_secs_f32() * 1000.0;
        mt.desenhar(&c, &alvo.v, |_, _, _| {});
        let desenhar = t.elapsed().as_secs_f32() * 1000.0 - montar;
        // Sem fila de quadros: cada medida é de um quadro só.
        mt.gpu.escoar();
        if q >= 70 {
            let de = |nome: &str| mt.relogio.ms.iter().find(|m| m.0 == nome).map_or(0.0, |m| m.1);
            passo = passo.max(de("sombra parada"));
            for (v, ms) in tempos.iter_mut().zip([mt.relogio.total(), de("sombra"), de("ponto"), de("luz"), de("transparente"), montar, desenhar, de("facho"), de("ar")]) {
                v.push(ms);
            }
        }
    }
    let ms = |x: f32| format!("{x:.1}").replace('.', ",");
    let v = tempos.map(|v| ms(quarto(v)));
    println!("| {nome} | {} | {} |", (mt.contagem.triangulos + mt.contagem.triangulos_sombra) / 1000, v[..7].join(" | "));
    if !base.fachos.is_empty() {
        println!("| ↳ na placa, sombra do facho {} e luz no ar {} ms | | | | | | | | |", v[7], v[8]);
    }
    if passo > 0.0 {
        println!("| ↳ quadro em que o mapa de sombra anda: mais {} ms | | | | | | | | |", ms(passo));
    }
}
