//! O faroleiro: boneco de corda de 0,37 u, casaco de lata em sino, boné e bigode impresso. Já nasce dobrado na cintura, com
//! as mãos no punho do sarilho do farol, que fica em (0, 0,18, 0,10) para quem pisa no ponto `manivela`.
use crate::lata::*;
use forja::prelude::*;

/// Altura dele em pé; dobrado, fica com 0,37 u. Tudo aqui é medido em alturas dele.
const ALTO: f32 = 0.395;
const CINTURA: f32 = 0.34;
const DOBRA: f32 = 20.0;
/// Mostarda mais escura que a tinta dos barcos, para a chave e os botões de latão se verem em cima dela.
const CASACO: Vec3 = cor::hex(0xB97A16);
const PELE: Vec3 = cor::hex(0xEFC49C);

/// O que está da cintura para cima, já dobrado.
fn dobrado() -> Mat4 {
    Mat4::from_translation(Vec3::Y * CINTURA) * Mat4::from_rotation_x(DOBRA.to_radians()) * Mat4::from_translation(Vec3::Y * -CINTURA)
}

/// Tintas impressas na frente de uma bola de raio `r`.
fn na_bola(tintas: &[Tinta], r: f32) -> Malha {
    plana(tintas).refinar(0.05).cada(|v| {
        v.n = v.p.truncate().extend((r * r - v.p.truncate().length_squared()).max(0.0).sqrt()).normalize();
        v.p = v.n * (r + v.p.z * 0.6);
    })
}

fn cabeca() -> Malha {
    const R: f32 = 0.135;
    let bigode = igual(&[(0.004, -0.014), (0.040, -0.024), (0.080, -0.018), (0.104, 0.004), (0.114, 0.038), (0.094, 0.012), (0.062, 0.006), (0.030, 0.014), (0.004, 0.004)]);
    let cabelo = igual(&[(0.050, -0.062), (0.095, -0.040), (0.122, 0.010), (0.122, 0.050)]);
    let par = |x: f32, y: f32, r: f32, c: Vec3| [x, -x].map(|x| (em(x, y, &bola(r, r)), c));
    let mut rosto: Vec<Tinta> = par(0.080, -0.014, 0.028, cor::hex(0xDB6B55)).to_vec();
    rosto.extend(par(0.043, 0.026, 0.017, PRETO));
    rosto.extend([(em(0.003, -0.066, &bola(0.022, 0.008)), cor::hex(0xB5402F)), (em(0.004, -0.036, &bigode), PRETO)]);
    let nariz = lata(esfera(0.026, 4), cor::hex(0xDB6B55)).mover(0.0, -0.004, R);

    let azul = |r: f32, y: f32| trecho(r, y, cor::PANO_AZUL);
    let bone = [azul(0.0, 0.050), azul(0.137, 0.050), trecho(0.140, 0.056, cor::CREME), azul(0.139, 0.082), azul(0.170, 0.108), trecho(0.176, 0.122, NUA), azul(0.166, 0.136), azul(0.090, 0.156), azul(0.0, 0.162)];
    let aba: Vec<Vec2> = (0..=10).map(|k| Vec2::from_angle(PI * k as f32 / 10.0) * vec2(0.128, 0.105)).collect();
    let aba = lata(chapa(&aba, &[], 0.018, 0.006), PRETO).girar_x(76.0).mover(0.0, 0.052, 0.088);
    let emblema = latao(esfera(0.022, 3)).mover(0.0, 0.082, 0.146);
    let rolo = latao(esfera(0.016, 3)).mover(0.0, 0.166, 0.0);
    juntar([lata(esfera(R, 8), PELE), na_bola(&rosto, R), na_bola(&[(cabelo, PRETO)], R).girar_y(180.0), nariz, torneada(&bone, 18), aba, emblema, rolo])
}

fn corpo() -> Malha {
    let casaco = |r: f32, y: f32| trecho(r, y, CASACO);
    let mut saia = vec![trecho(0.0, 0.01, PRETO), trecho(0.21, 0.01, PRETO)];
    saia.extend(dobrada(0.235, 0.040, 0.030, CASACO));
    saia.extend([trecho(0.220, 0.075, cor::PANO_AZUL), casaco(0.206, 0.125), casaco(0.182, 0.22), casaco(0.160, 0.345), casaco(0.0, 0.365)]);
    let peito = [trecho(0.0, 0.315, PRETO), trecho(0.166, 0.320, PRETO), trecho(0.172, 0.330, PRETO), casaco(0.166, 0.375), casaco(0.186, 0.47), casaco(0.182, 0.56), casaco(0.135, 0.625), trecho(0.085, 0.650, NUA), trecho(0.080, 0.690, NUA), trecho(0.0, 0.70, NUA)];
    // A costura da frente e os bolsos, impressos fora do lugar.
    let vinco = CASACO * 0.30;
    let bolso = [(quadro(0.120, 0.105), vinco), (em(0.006, 0.007, &quadro(0.104, 0.088)), CASACO), (em(0.006, 0.035, &quadro(0.104, 0.016)), vinco)];
    let bolsos = juntar([-46.0, 46.0].map(|g| impresso(&bolso, g, |y| 0.182 - 0.20 * y).mover(0.0, 0.225, 0.0)));
    let frente = |y: f32, h: f32, r: f32| impresso(&[(quadro(0.014, h), vinco)], 0.0, |_| r).mover(0.0, y, 0.0);
    let botao = |y: f32, z: f32| latao(esfera(0.020, 3)).mover(0.0, y, z);
    let fivela = latao(caixa(0.075, 0.060, 0.02, 0.006)).mover(0.0, 0.353, 0.172);
    // Dobrado, ele ainda olha para a lente.
    let olha = cabeca().girar_x(-14.0).mover(0.0, 0.800, 0.0);
    let cima = juntar([torneada(&peito, 20), botao(0.44, 0.182), botao(0.52, 0.186), fivela, frente(0.51, 0.13, 0.180), olha]);
    // Os dois pinos da cintura, onde a lata dobra.
    let pino = latao(cilindro(0.030, 0.36, 0.008, 10)).girar_z(90.0).mover(0.18, CINTURA, 0.0);
    juntar([torneada(&saia, 20), bolsos, pino, cima.transformar(dobrado())])
}

/// Braço de lata, do ombro na origem até a mão em `mao`, com o cotovelo para fora.
fn braco(mao: Vec3) -> Malha {
    let fora = -mao.x.signum();
    let cotovelo = mao * 0.5 + vec3(0.050 * fora, -0.055, -0.010);
    let manga = tubo(&curva(&[Vec3::ZERO, cotovelo, mao * 0.84], 7), |t| mistura(0.052, 0.046, t), 10, Ponta::Redonda);
    let d = (mao - cotovelo).normalize();
    let punho = tubo(&[mao * 0.84 - d * 0.02, mao * 0.84 + d * 0.02], |_| 0.056, 10, Ponta::Plana);
    let polegar = capsula(mao + vec3(-0.030 * fora, 0.014, -0.020), mao + vec3(-0.062 * fora, 0.004, 0.016), 0.021, 6);
    juntar([lata(manga, CASACO), lata(punho, NUA), lata(esfera(0.056, 5).mover_v(mao).com(polegar), cor::CREME)])
}

pub fn faroleiro() -> Modelo {
    let em_u = |m: Malha| m.escalar_t(ALTO);
    let punho = vec3(0.0, 0.18, 0.10) / ALTO;
    let m = Modelo::novo("faroleiro", em_u(corpo()));
    let m = [("braco_esquerdo", 1.0), ("braco_direito", -1.0)].into_iter().fold(m, |m, (nome, lado)| {
        let ombro = dobrado().transform_point3(vec3(0.190 * lado, 0.555, 0.0));
        m.parte(nome, em_u(braco(punho + Vec3::X * 0.095 * lado - ombro)), ombro * ALTO, Vec3::X)
    });
    let costas = dobrado().transform_vector3(Vec3::NEG_Z);
    let na_chave = chave(0.135, 0.105, 0.10).girar_x(-90.0 + DOBRA);
    m.parte("chave", em_u(na_chave), dobrado().transform_point3(vec3(0.0, 0.50, -0.170)) * ALTO, costas).ocupa(0.0, 0.0, 0.10).acabar(0.2, 0.08)
}
