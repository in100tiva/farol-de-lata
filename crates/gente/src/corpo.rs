//! Tronco, mangas, calça, saia, botas e mãos. Cada volume é um caroço de massa à parte, com bola na junta:
//! quando o osso gira, a peça roda dentro da vizinha e nada estica.
use crate::aparencia::{Cima, Tecido};
use crate::bancada::*;
use crate::boneco::{Boneco, par};
use forja::esqueleto::{Osso, PAI};
use forja::prelude::*;

/// Tronco da barra da camisa à base do pescoço.
pub fn tronco(b: &Boneco) -> Malha {
    let l = b.l;
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.0045 * b.k, 6.0 / b.k, b.grao(10, 1.0));
    c.elipsoide(vec3(0.0, b.tronco_y(0.34), b.barriga.z * 0.14 * b.a.barriga), b.barriga).osso(Osso::Barriga as u8);
    c.elipsoide(vec3(0.0, b.tronco_y(0.08), 0.0), b.bacia).fundir(0.35 * l).osso(Osso::Quadril as u8);
    c.elipsoide(vec3(0.0, b.tronco_y(0.66), 0.0), b.peito).fundir(0.45 * l).osso(Osso::Peito as u8);
    // Ombro caído: sobra um palmo de pescoço à vista.
    let ombro = vec3(0.76 * l, b.em(Osso::BracoE).y - 0.06 * l, 0.0);
    c.toco(ombro * vec3(-1.0, 1.0, 1.0), ombro, 0.31 * l, 0.31 * l).fundir(0.32 * l);
    c.toco(vec3(0.0, b.tronco_y(0.76), 0.0), vec3(0.0, b.tronco_y(0.89), 0.0), 0.52 * l, 0.42 * l).fundir(0.22 * l);
    c.caixa(vec3(0.0, b.tronco_y(-0.05) - l, 0.0), vec3(3.0, 1.0, 3.0) * l, 0.05 * l).fundir(0.07 * l).cavar();
    // Debaixo de outra camada ele quase não aparece.
    lapidar(&c, 0.09 * l, if b.a.cima == Cima::Nada { 900 } else { 550 })
}

/// Pescoço de pele, do peito até dentro da cabeça.
pub fn pescoco(b: &Boneco) -> Malha {
    let (a, z) = (vec3(0.0, b.tronco_y(0.82), 0.0), b.rosto(0.0, 0.26, -0.06));
    tubo(&[a, a.lerp(z, 0.5), z], |t| b.l * (0.40 - 0.08 * t), 10, Ponta::Aberta).pintar(Mat::Pele, b.a.pele * 0.94).osso(Osso::Peito as u8)
}

/// Braço de um lado, do ombro ao punho.
pub fn manga(b: &Boneco, lado: f32) -> Malha {
    let (l, [(o_braco, ombro), (o_ante, cotovelo), (_, punho)]) = (b.l, b.braco(lado));
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.006 * b.k, 10.0 / b.k, b.grao(11, lado));
    c.toco(ombro, cotovelo, 0.345 * l, 0.305 * l).osso(o_braco);
    c.toco(cotovelo, punho.lerp(cotovelo, 0.08), 0.32 * l, 0.26 * l).fundir(0.10 * l).osso(o_ante);
    // Pano sobrando acima do punho.
    c.elipsoide(punho.lerp(cotovelo, 0.30), Vec3::splat(0.335 * l)).fundir(0.11 * l);
    lapidar(&c, 0.075 * l, 280)
}

/// Fundilho e as duas pernas. Debaixo de saia comprida sai mais simples.
pub fn calca(b: &Boneco) -> Malha {
    let l = b.l;
    let mut c = Barro::novo();
    c.elipsoide(vec3(0.0, b.tronco_y(0.03), 0.0), b.bacia * vec3(0.93, 0.80, 0.93)).osso(Osso::Quadril as u8);
    let mut m = lapidar(&c, 0.11 * l, 140);
    for s in [1.0, -1.0] {
        let [(o_coxa, coxa), (o_canela, joelho), (_, pe)] = b.perna(s);
        let mut c = Barro::novo();
        c.articular(&PAI).amassar(0.007 * b.k, 11.0 / b.k, b.grao(12, s));
        c.toco(coxa, joelho, 0.445 * l, 0.385 * l).osso(o_coxa);
        c.toco(joelho, pe.lerp(joelho, 0.25), 0.38 * l, 0.31 * l).fundir(0.10 * l).osso(o_canela);
        m.somar(lapidar(&c, 0.085 * l, if b.a.saia > 0.5 { 90 } else { 230 }));
    }
    m
}

/// Molde de saia, túnica, bata ou aba de casaco: um sino de pano com dobras.
pub struct Saia {
    /// Alturas em u.
    pub topo: f32,
    pub barra: f32,
    /// Quanto abre por u que desce, e o quanto fica longe do corpo.
    pub roda: f32,
    pub folga: f32,
    /// Meia abertura da frente, em graus.
    pub abre: f32,
}

/// Corta e costura a saia. `debrum` é a cor da faixa da barra.
pub fn saia(b: &Boneco, s: &Saia, (mat, cor): Tecido, debrum: Vec3) -> Malha {
    let &Saia { topo, barra, roda, folga, abre } = s;
    let (desce, n) = (topo - barra, (5.0 + 2.5 * b.l / 0.12).round());
    let giro = b.dado(14).f() * TAU;
    let f = |u: f32, v: f32| {
        // Seis fileiras de pano e, depois de uma emenda fina, a faixa da barra.
        let v = v * 8.0;
        let v = (v.min(6.0) + 0.06 * (v - 6.0).clamp(0.0, 1.0)) * 0.15 + 0.091 * (v - 7.0).max(0.0);
        // Da esquerda para a direita de quem veste, com a emenda (ou a abertura) na frente.
        let az = -(abre + (360.0 - 2.0 * abre) * u);
        let a = az.to_radians() * n + giro;
        let dobra = 1.0 + 0.11 * v.powf(1.2) * (a.sin() + 0.45 * (1.7 * a.cos()).sin());
        let r = vec2(b.bacia.x * 1.02, b.bacia.z * 1.08) * mistura(0.94, 1.0, degrau(0.0, 0.3, v)) + folga + roda * desce * v.powf(0.85);
        let d = rumo(az);
        vec3(d.x * r.x * dobra, topo - desce * v, d.z * r.y * dobra)
    };
    pender(36, 8, if abre > 0.0 { 5 } else { 2 }, 0.05 * b.l, f).normais(80.0).mat(mat).cada(|v| {
        (v.ossos, v.peso) = ossos_da_saia(b, v.p);
        v.cor = if v.p.y < topo - 0.905 * desce { debrum } else { cor };
    })
}

/// Saia não tem osso próprio: os lados vão com a coxa e a canela, e o meio, com a média das duas pernas. Andando
/// uma anula a outra e o meio fica; sentado, ele vai junto e não sobra um bico pendurado entre os joelhos. Use em
/// todo pano que cai da cintura: dobrando igual, um nunca atravessa o outro.
pub fn ossos_da_saia(b: &Boneco, p: Vec3) -> ([u8; 2], f32) {
    let (perna, joelho, de_lado) = (b.m.perna, b.em(Osso::CanelaE).y, degrau(0.0, 0.8, p.x.abs() / b.m.quadril));
    let lado = if p.x > 0.0 { 1.0 } else { -1.0 };
    let ([(coxa, _), (canela, _), _], [(outra_coxa, _), (outra_canela, _), _]) = (b.perna(lado), b.perna(-lado));
    if p.y > 0.80 * perna {
        ([Osso::Quadril as u8, coxa], degrau(1.06 * perna, 0.76 * perna, p.y) * de_lado)
    } else if p.y > joelho {
        ([coxa, outra_coxa], 0.5 * (1.0 - de_lado))
    } else if de_lado < 0.9 {
        ([canela, outra_canela], 0.5 * (1.0 - de_lado))
    } else {
        ([coxa, canela], mistura(0.35, 0.80, degrau(joelho, joelho - 0.4 * perna, p.y)))
    }
}

/// Bota de bico redondo, com sola de borda aparente e cadarço. `cano` é a altura, em u.
pub fn bota(b: &Boneco, lado: f32, (mat, cor): Tecido, cano: f32) -> Malha {
    let (k, [_, (canela, _), (osso, pe)]) = (b.pe, b.perna(lado));
    let v = |x: f32, y: f32, z: f32| vec3(x, y, z) * k;
    let mut c = Barro::novo();
    c.articular(&PAI).amassar(0.004 * k, 9.0 / k, b.grao(13, lado));
    c.toco(v(0.0, 0.060, -0.032), v(0.0, 0.058, 0.060), 0.052 * k, 0.050 * k).cor(cor).osso(osso);
    c.elipsoide(v(0.0, 0.052, 0.104), v(0.063, 0.046, 0.066)).fundir(0.04 * k);
    c.toco(v(0.0, 0.065, -0.024), vec3(0.0, cano - 0.03 * k, -0.006 * k), 0.054 * k, (0.35 * b.l).max(0.05 * k)).fundir(0.03 * k).osso(canela);
    let sola = move |p: Vec3| {
        let t = ((p.z / k + 0.045) / 0.15).clamp(0.0, 1.0);
        let d = vec2(p.x / k, p.z / k + 0.045 - 0.15 * t).length() - mistura(0.056, 0.068, t);
        let q = vec2(d, (p.y / k - 0.014).abs() - 0.014) + 0.006;
        (q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - 0.006) * k
    };
    c.livre(Vec3::ZERO, 0.21 * k, sola).cor(cor * 0.45).osso(osso);
    let mut m = lapidar(&c, 0.012 * k, 460).mat(mat);
    if mat == Mat::Couro {
        // Três voltas de cadarço, com as pontas dentro do couro.
        let couro = Pano::novo(&m);
        let em = |x: f32, z: f32, alto: f32| couro.tocar(v(x, 0.4, z), Vec3::NEG_Y).map_or(v(x, 0.1, z), |t| t.0 + Vec3::Y * alto * k);
        let volta = |(z, t): (f32, f32)| [em(-0.024, z - t, -0.0075), em(-0.013, z - 0.5 * t, 0.004), em(0.013, z + 0.5 * t, 0.004), em(0.024, z + t, -0.0075)];
        let cadarco = juntar([(0.030, 0.006), (0.054, -0.005), (0.078, 0.004)].map(|z| tubo(&volta(z), |_| 0.0075 * k, 3, Ponta::Aberta)));
        m.somar(cadarco.pintar(Mat::Corda, cor::hex(0xE8DCC0)).osso(osso));
    }
    // Sola chata, com o bico um pouco erguido.
    m.deformar(|p| p.with_y(p.y.max(0.0) + (p.z / k - 0.060).max(0.0).powi(2) * 0.9 * k)).girar_y(lado * 8.0).mover(pe.x, 0.0, 0.0)
}

/// Mão de três dedos e polegar, meio fechada em volta de um cabo em pé no osso `Item`. `g` é a gordura dos
/// dedos e `garra` põe unha comprida, em u.
pub fn mao(b: &Boneco, lado: f32, g: f32, garra: f32) -> Malha {
    let (osso, k, g) = (par(lado, Osso::MaoE, Osso::MaoD), b.mao, g * b.mao);
    let cabo = b.em(Osso::Item) * vec3(-lado, 1.0, 1.0);
    // Medidas a partir do cabo: x para fora do corpo, y para cima, z para a frente.
    let v = |x: f32, y: f32, z: f32| cabo + vec3(x * lado, y, z) * k;
    let mut c = Barro::novo();
    c.toco(b.em(osso), v(0.012, 0.006, -0.022), 0.040 * g, 0.046 * g).osso(osso as u8);
    c.elipsoide(v(0.034, -0.004, -0.006), vec3(0.034 * g, 0.054 * k, 0.040 * g)).fundir(0.02 * k);
    let mut unhas = Malha::nova();
    for (y, r, solta) in [(0.030, 0.0200, 0.0), (-0.006, 0.0215, 0.004), (-0.041, 0.0190, 0.010)] {
        let ponta = v(-0.040, y - 0.004, 0.036 + solta);
        rolico(&mut c, &[(v(0.040, y, 0.018), r * 1.05 * g), (v(0.026, y - 0.004, 0.050 + solta), r * 1.06 * g), (v(-0.012, y - 0.006, 0.058 + solta), r * g), (ponta, r * 0.92 * g)], 0.006 * k);
        if garra > 0.0 {
            let d = vec3(-0.45 * lado, -0.25, -0.75);
            unhas.somar(tubo(&[ponta, ponta + d * garra * 0.55, ponta + d * garra + Vec3::Y * 0.2 * garra], |t| r * 0.8 * g * (1.0 - 0.95 * t), 6, Ponta::Aberta));
        }
    }
    rolico(&mut c, &[(v(-0.022, 0.030, -0.006), 0.024 * g), (v(-0.040, 0.034, 0.030), 0.0215 * g), (v(-0.022, 0.044, 0.062), 0.020 * g), (v(-0.004, 0.044, 0.070), 0.0185 * g)], 0.012 * k);
    lapidar(&c, 0.0085 * k, 440).com(unhas.pintar(Mat::Louca, UNHA).osso(osso as u8))
}
pub const UNHA: Vec3 = cor::hex(0x3A3028);
