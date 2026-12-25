//! O que é pequeno em volta do farol: a lanterna salva, o relógio da noite e a boia.
use crate::lata::*;
use forja::prelude::*;

const NOITE: Vec3 = cor::hex(0x274766);
const VERDE: Vec3 = cor::hex(0x4FE39A);

/// Uma lanterna salva, 0,22 u, com a alça na origem e a tampa da cor de um barco.
pub fn lanterna(nome: &'static str, tampa: Vec3) -> Modelo {
    let vidro = |r: f32, y: f32| (r, y, Mat::Vidro, CHAMA);
    let corpo = [
        trecho(0.0, -0.220, LATAO),
        trecho(0.080, -0.220, NUA),
        trecho(0.086, -0.206, LATAO),
        trecho(0.062, -0.190, LATAO),
        vidro(0.060, -0.188),
        vidro(0.076, -0.166),
        vidro(0.082, -0.145),
        vidro(0.078, -0.120),
        vidro(0.066, -0.098),
        trecho(0.060, -0.090, tampa),
        trecho(0.100, -0.092, tampa),
        trecho(0.105, -0.080, NUA),
        trecho(0.096, -0.069, tampa),
        trecho(0.040, -0.040, LATAO),
        trecho(0.020, -0.030, LATAO),
        trecho(0.0, -0.028, LATAO),
    ];
    let vareta = tubo(&[vec3(0.0, -0.205, 0.080), vec3(0.0, -0.165, 0.096), vec3(0.0, -0.120, 0.096), vec3(0.0, -0.086, 0.086)], |_| 0.007, 4, Ponta::Aberta).repetir_em_volta(4);
    let alca = rosca(0.018, 0.006, 10, 4).girar_x(90.0).mover(0.0, -0.014, 0.0);
    // A chama fica no meio do vidro; dela para as beiras ele escurece até a brasa, e a tampa guarda um resto de luz.
    let malha = torneada(&corpo, 12).com(latao(vareta.com(alca))).cada(|v| {
        if v.mat == Mat::Vidro {
            let longe = ((v.p.y + 0.145).abs() / 0.047).min(1.0);
            v.cor = if longe < 0.5 { CHAMA.lerp(AMBAR, longe * 2.0) } else { AMBAR.lerp(BRASA, longe * 2.0 - 1.0) };
            v.brilho = v.cor.y;
        } else if v.cor == tampa {
            v.brilho = 0.10;
        }
    });
    Modelo::novo(nome, malha).luz(vec3(0.0, -0.14, 0.0), cor::LUZ_QUENTE, 2.2, 0.8, 0.3).acabar(1.0, 0.05)
}

/// Fatia de roda entre dois ângulos contados do alto, no sentido dos ponteiros.
fn fatia(de: f32, ate: f32, r: f32) -> Vec<Vec2> {
    let n = ((ate - de) / 12.0).ceil().max(2.0);
    [Vec2::ZERO].into_iter().chain((0..=n as usize).map(|k| Vec2::from_angle((90.0 - mistura(ate, de, k as f32 / n)).to_radians()) * r)).collect()
}
/// O relógio da noite: uma chave de corda de 0,9 u sobre um mostrador deitado para a câmera. A chave gira no sentido dos
/// ponteiros, atravessa o azul da noite e, quando para no pino vermelho, amanhece.
pub fn relogio() -> Modelo {
    const FACE: f32 = 0.045;
    let inclina = |m: Malha| m.girar_x(40.0);
    let mut caixa = vec![trecho(0.20, -0.14, LATAO), trecho(0.34, -0.10, LATAO), trecho(0.43, -0.03, LATAO)];
    caixa.extend(dobrada(0.455, 0.035, 0.045, LATAO));
    caixa.extend([trecho(0.41, FACE, cor::CREME), trecho(0.0, FACE, cor::CREME)]);
    let pino = cilindro(0.034, 0.11, 0.012, 10).com(esfera(0.040, 4).mover(0.0, 0.11, 0.0)).mover(0.0, FACE, -0.40);

    let na_roda = |g: f32, r: f32| Vec2::from_angle((90.0 - g).to_radians()) * r;
    let estrela = |g: f32, r: f32, t: f32| (contorno(8, |a| if (a / TAU * 8.0).round() as i32 % 2 == 0 { t } else { t * 0.36 }).iter().map(|p| *p + na_roda(g, r)).collect(), cor::CREME);
    let lua = |t: f32, desvio: Vec2, c: Vec3| (bola(t, t).iter().map(|p| *p + na_roda(62.0, 0.27) + desvio).collect(), c);
    let mut tintas: Vec<Tinta> = vec![(fatia(0.0, 270.0, 0.385), NOITE), (fatia(268.0, 316.0, 0.385), cor::PANO_VERMELHO), (fatia(314.0, 342.0, 0.385), cor::PANO_MOSTARDA)];
    tintas.extend([lua(0.085, Vec2::ZERO, cor::CREME), lua(0.072, vec2(0.035, 0.022), NOITE)]);
    tintas.extend([(22.0, 0.30, 0.036), (102.0, 0.31, 0.046), (138.0, 0.24, 0.030), (165.0, 0.32, 0.040), (205.0, 0.27, 0.034), (236.0, 0.33, 0.042)].map(|(g, r, t)| estrela(g, r, t)));
    let mostrador = inclina(torneada(&caixa, 32).com(lata(pino, cor::PANO_VERMELHO)));
    let pe = [trecho(0.30, -0.24, LATAO), trecho(0.30, -0.19, NUA), trecho(0.28, -0.17, LATAO), trecho(0.13, -0.13, LATAO), trecho(0.11, 0.02, LATAO)];

    // De onde se joga são uns 15 pixels: grossa, creme e maior que as orelhas da chave, que senão apontariam a hora errada.
    let seta = [vec2(-0.034, -0.08), vec2(0.034, -0.08), vec2(0.034, 0.19), vec2(0.105, 0.19), vec2(0.0, 0.39), vec2(-0.105, 0.19), vec2(-0.034, 0.19)];
    let agulha = lata(chapa(&seta, &[], 0.022, 0.008).girar_x(-90.0).mover(0.0, 0.055, 0.0), cor::CREME);
    let eixo = Quat::from_rotation_x(40f32.to_radians()) * Vec3::Y;
    let malha = estampar(torneada(&pe, 18).com(mostrador), inclina(plana(&tintas).girar_x(-90.0).mover(0.0, FACE - 0.004, 0.0)), 0.3, 0.3);
    Modelo::novo("relogio", malha).parte("ponteiro", inclina(chave(0.13, 0.10, 0.20).com(agulha)).assar_ao(0.2, 0.8, false), eixo * FACE, eixo)
}

/// Boia de sino, 0,8 u, tombada como quem já apanhou de onda: a gaiola inclina e o sino continua a prumo.
pub fn boia() -> Modelo {
    let tomba = Quat::from_rotation_z(11f32.to_radians()) * Quat::from_rotation_x(8f32.to_radians());
    let perfil = curva(&[vec3(0.10, -0.32, 0.0), vec3(0.26, -0.22, 0.0), vec3(0.325, -0.04, 0.0), vec3(0.320, 0.06, 0.0), vec3(0.25, 0.15, 0.0), vec3(0.13, 0.185, 0.0)], 8);
    // Oito gomos soldados, um de cada cor.
    let gomo = |k: usize| {
        let faixa = superficie(3, 7, |u, v| {
            let p = perfil[(v * 7.0).round() as usize];
            rumo(45.0 * (k as f32 + u)) * p.x + Vec3::Y * p.y
        });
        lata(faixa.normais(40.0), if k.is_multiple_of(2) { cor::PANO_VERMELHO } else { cor::CREME })
    };
    let cinta = lata(rosca(0.328, 0.022, 28, 6), NUA).mover(0.0, 0.01, 0.0);
    let perna = tubo(&[vec3(0.0, 0.16, 0.16), vec3(0.0, 0.40, 0.125), vec3(0.0, 0.62, 0.055)], |_| 0.014, 6, Ponta::Redonda).repetir_em_volta(4);
    let prato = [trecho(0.13, 0.165, LATAO), trecho(0.15, 0.185, NUA), trecho(0.13, 0.205, LATAO), trecho(0.0, 0.205, LATAO)];
    let topo = [
        trecho(0.0, 0.595, LATAO),
        trecho(0.085, 0.600, LATAO),
        trecho(0.090, 0.618, NUA),
        trecho(0.080, 0.632, LATAO),
        (0.052, 0.634, Mat::Vidro, VERDE * 0.55),
        (0.066, 0.660, Mat::Vidro, VERDE),
        (0.064, 0.700, Mat::Vidro, VERDE * 0.55),
        (0.048, 0.725, Mat::Vidro, VERDE * 0.55),
        trecho(0.070, 0.728, LATAO),
        trecho(0.066, 0.745, LATAO),
        trecho(0.020, 0.775, LATAO),
        trecho(0.0, 0.800, LATAO),
    ];
    let malha = juntar((0..8).map(gomo).chain([cinta, latao(perna), torneada(&prato, 16), torneada(&topo, 14)]));
    let sino = [trecho(0.0, -0.140, PRETO), trecho(0.078, -0.150, NUA), trecho(0.088, -0.146, LATAO), trecho(0.078, -0.120, LATAO), trecho(0.054, -0.070, LATAO), trecho(0.046, -0.030, LATAO), trecho(0.022, -0.008, LATAO), trecho(0.0, 0.0, LATAO)];
    let badalo = latao(esfera(0.024, 3).mover(0.0, -0.165, 0.0));
    Modelo::novo("boia", malha.cada(|v| v.brilho = if v.mat == Mat::Vidro { 1.0 } else { 0.0 }).girar(tomba))
        .parte("sino", torneada(&sino, 16).com(badalo), tomba * vec3(0.0, 0.59, 0.0), Vec3::Z)
        .luz(tomba * vec3(0.0, 0.68, 0.0), VERDE, 2.5, 0.8, 0.0)
        .ocupa(0.0, 0.0, 0.35)
        .acabar(0.3, 0.2)
}
