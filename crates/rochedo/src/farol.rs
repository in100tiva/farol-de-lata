//! O farol, 9 u até a lâmpada: quatro anéis de lata encaixados, cada um torto para um lado, a galeria de latão, a lente
//! que gira e o telhado. A tinta falta onde uma mão pega o brinquedo pelo meio.
use crate::lata::*;
use forja::prelude::*;

const BASE: f32 = 0.2;
const PASSO: f32 = 1.91;
const ALTO: f32 = 2.04;
/// Raio embaixo e em cima, para onde tomba e quantos graus. Somados, os tombos devolvem a lâmpada ao meio.
const ANEIS: [(f32, f32, f32, f32); 4] = [(1.60, 1.45, 75.0, 1.7), (1.38, 1.24, 250.0, 2.7), (1.17, 1.05, 20.0, 2.3), (0.98, 0.88, 176.0, 1.7)];
/// Rumo da porta: a escada, o cais e o começo do varal contam dela.
pub const PORTA: f32 = 41.0;
const JANELA: Vec3 = cor::hex(0xF0B73C);
const PELE: Vec3 = cor::hex(0xE9B790);
const VIDRO: Vec3 = cor::hex(0xDDE8DD);
/// O cristal da lente vai em louça: vidro deixa passar a luz da lâmpada de dentro, e à noite ela sai sem cor.
const CRISTAL: Mat = Mat::Louca;

fn raio(k: usize, y: f32) -> f32 {
    mistura(ANEIS[k].0, ANEIS[k].1, y / ALTO)
}
/// Lugar de um anel no mundo.
fn lugar(k: usize) -> Mat4 {
    let tomba = |k: usize| (rumo(ANEIS[k].2) * ANEIS[k].3.to_radians() + Vec3::Y).normalize();
    let pe = (0..k).fold(Vec3::Y * BASE, |p, k| p + tomba(k) * PASSO);
    Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, tomba(k)), pe)
}
/// O ponto da parede no rumo `g`, na altura `y` do mundo.
pub fn parede(g: f32, y: f32) -> Vec3 {
    let k = (((y - BASE) / PASSO) as usize).min(3);
    let y = y - BASE - k as f32 * PASSO;
    lugar(k).transform_point3(rumo(g) * raio(k, y) + Vec3::Y * y)
}
/// Peça miúda, feita olhando para +Z, presa na parede do anel no rumo `g`.
fn presa(m: Malha, k: usize, g: f32, y: f32) -> Malha {
    m.girar_x(-((ANEIS[k].0 - ANEIS[k].1) / ALTO).atan().to_degrees()).mover(0.0, y, raio(k, y)).girar_y(g)
}

/// Janela impressa de 0,46 × 0,66 u, com quem mora nela.
fn janela(moldura: Vec3, dentro: Vec<Tinta>) -> Vec<Tinta> {
    let fundo = [(em(0.0, -0.05, &arco(0.58, 0.77)), moldura), (em(0.025, -0.02, &arco(0.46, 0.66)), JANELA)];
    let grade = [(em(0.0, 0.42, &quadro(0.46, 0.03)), moldura), (em(0.0, 0.52, &quadro(0.03, 0.24)), moldura), (em(0.0, -0.05, &quadro(0.70, 0.09)), moldura)];
    fundo.into_iter().chain(dentro).chain(grade).collect()
}
fn senhora() -> Vec<Tinta> {
    let busto = vec![vec2(-0.15, 0.0), vec2(0.15, 0.0), vec2(0.13, 0.12), vec2(0.05, 0.19), vec2(-0.05, 0.19), vec2(-0.13, 0.12)];
    let aceno = vec![vec2(0.09, 0.08), vec2(0.17, 0.26), vec2(0.13, 0.29), vec2(0.04, 0.14)];
    vec![
        (em(0.0, 0.28, &bola(0.085, 0.085)), PRETO),
        (em(-0.01, 0.38, &bola(0.045, 0.04)), PRETO),
        (busto, cor::PANO_VERMELHO),
        (aceno, cor::PANO_VERMELHO),
        (em(0.155, 0.30, &bola(0.035, 0.035)), PELE),
        (em(0.012, 0.255, &bola(0.062, 0.075)), PELE),
    ]
}
fn gato() -> Vec<Tinta> {
    let corpo = igual(&[(0.10, 0.0), (0.115, 0.08), (0.075, 0.17), (0.06, 0.21), (0.08, 0.26), (0.075, 0.36), (0.035, 0.32)]);
    let olho = |x: f32| (em(x, 0.27, &bola(0.014, 0.018)), cor::CREME);
    vec![(corpo, PRETO), olho(-0.028), olho(0.036)]
}
fn porta() -> Vec<Tinta> {
    vec![
        (em(0.0, -0.03, &arco(0.72, 0.93)), PRETO),
        (em(0.02, -0.02, &arco(0.62, 0.86)), cor::CREME),
        (arco(0.50, 0.77), cor::PANO_AZUL),
        (em(0.0, 0.53, &bola(0.13, 0.13)), PRETO),
        (em(0.015, 0.52, &bola(0.095, 0.095)), JANELA),
        (em(-0.13, 0.16, &quadro(0.20, 0.04)), PRETO),
        (em(-0.13, 0.36, &quadro(0.20, 0.04)), PRETO),
    ]
}

/// Um anel: a chapa e a tinta impressa nela.
fn anel(k: usize) -> [Malha; 2] {
    let mut d = Dado::novo(40 + k as u64);
    let r = |y: f32| raio(k, y);
    let (c, fio) = if k.is_multiple_of(2) { (cor::PANO_VERMELHO, cor::CREME) } else { (cor::CREME, cor::PANO_AZUL) };
    let p = |y: f32, c: Vec3| trecho(r(y), y, c);
    let mut perfil = vec![trecho(ANEIS[k].0 - 0.12, 0.0, c), p(0.0, c), p(0.21, fio), p(0.28, c), p(ALTO - 0.36, fio), p(ALTO - 0.29, c)];
    perfil.extend(dobrada(r(ALTO - 0.06), ALTO - 0.06, 0.075, c));
    perfil.push(trecho(ANEIS[k].1 - 0.16, ALTO - 0.05, c));
    let mut chapa = torneada(&perfil, 40).refinar(0.35);

    // A chapa enrolada fecha numa emenda dobrada, com rebites impressos dos dois lados.
    let costura = [118.0, -74.0, 142.0, -120.0][k];
    let dobra = lata(caixa(0.12, ALTO - 0.16, 0.06, 0.011), c).com(lata(caixa(0.025, ALTO - 0.16, 0.066, 0.008), NUA).mover(0.06, 0.0, 0.0));
    chapa.somar(presa(dobra, k, costura, ALTO * 0.5 - 0.06));
    let rebite = |x: f32, y: f32| [(em(x, y, &bola(0.036, 0.036)), PRETO), (em(x + 0.014, y + 0.012, &bola(0.020, 0.020)), NUA)];
    let mut tinta = juntar((0..12).map(|j| impresso(&rebite([-0.14, 0.14][j % 2], 0.36 + 0.25 * (j / 2) as f32), costura, r)));

    // As janelas da frente ficam entre as lanternas do varal cheio.
    let estampas: &[(f32, f32, Vec<Tinta>)] = &[
        vec![(PORTA, 0.78, porta())],
        vec![(-1.0, 0.62, janela(cor::PANO_AZUL, senhora())), (160.0, 0.80, janela(cor::PANO_AZUL, vec![]))],
        vec![(8.0, 0.60, janela(PRETO, gato())), (-160.0, 0.62, janela(PRETO, vec![]))],
        vec![(-24.0, 0.66, janela(cor::PANO_AZUL, vec![])), (120.0, 0.62, janela(cor::PANO_AZUL, gato()))],
    ][k];
    let mut por = |g: f32, y: f32, t: &[Tinta]| {
        tinta.somar(impresso(&t.iter().map(|(p, c)| (em(0.0, y, p), *c)).collect::<Vec<_>>(), g, r));
    };
    estampas.iter().for_each(|(g, y, e)| por(*g, *y, e));
    if k == 0 {
        chapa.somar(presa(latao(esfera(0.045, 4)), k, PORTA + 6.5, 1.10));
    } else {
        // As linguetas que passam pela borda do anel de baixo e se dobram por fora.
        for j in 0..6 {
            chapa.somar(presa(lata(caixa(0.21, 0.14, 0.035, 0.010).girar_x(-14.0), NUA), k, 60.0 * j as f32 + 17.0 * k as f32 + d.mm(5.0), 0.20));
        }
    }
    // A mão que levanta o brinquedo gastou o terceiro anel: quatro dedos em leque de um lado, o polegar do outro.
    if k == 2 {
        for (g, y, l, tomba) in [(54.0, 0.40, 0.50, -9.0), (52.0, 0.66, 0.68, -3.0), (51.0, 0.93, 0.76, 3.0), (55.0, 1.20, 0.60, 10.0)] {
            por(g, y, &lasca(l, 0.17, tomba, c, &mut d));
        }
        por(-40.0, 0.80, &lasca(0.24, 0.48, 14.0, c, &mut d));
    }
    // Lascas de tombo, longe das janelas.
    for (g, y) in [[(6.0, 1.36), (80.0, 0.62), (-78.0, 1.05)], [(37.0, 0.98), (-37.0, 1.28), (102.0, 0.60)], [(-78.0, 1.25), (102.0, 1.20), (-118.0, 0.55)], [(28.0, 1.22), (64.0, 0.58), (-72.0, 0.88)]][k] {
        por(g, y, &lasca(d.entre(0.12, 0.28), d.entre(0.03, 0.07), d.mm(50.0), c, &mut d));
    }
    // Um ou outro amassado de tombo, na chapa e na tinta juntas.
    let mut mossa = || {
        let (g, y) = (d.mm(150.0), d.entre(0.5, 1.4));
        (rumo(g) * r(y) + Vec3::Y * y, d.entre(0.03, 0.06))
    };
    let mossas = [mossa(), mossa(), mossa()];
    [chapa, tinta].map(|m| m.deformar(|p| p - mossas.iter().map(|(c, f)| vec3(c.x, 0.0, c.z).normalize() * *f * (-p.distance_squared(*c) * 9.0).exp()).sum::<Vec3>()).transformar(lugar(k)))
}

fn galeria() -> Malha {
    // Onde a mão corre o latão fica polido; onde o pé pisa, escuro.
    let pisado = LATAO * 0.42;
    let l = |r: f32, y: f32| trecho(r, y, LATAO);
    let mut piso = vec![l(0.80, 7.76), l(0.96, 7.80), l(1.20, 7.90)];
    piso.extend(dobrada(1.27, 7.98, 0.075, LATAO));
    piso.extend([trecho(1.18, 8.05, pisado), trecho(0.60, 8.05, pisado)]);
    let furo = bola(0.06, 0.06).iter().map(|p| *p + vec2(0.95, 7.74)).collect();
    let mao = chapa(&[vec2(0.84, 7.34), vec2(0.93, 7.36), vec2(1.20, 7.80), vec2(1.20, 7.92), vec2(0.84, 7.92)], &[furo], 0.05, 0.010).repetir_em_volta(8);
    let poste = cilindro(0.026, 0.30, 0.008, 6).com(esfera(0.045, 3).mover(0.0, 0.31, 0.0)).mover(0.0, 8.05, 1.23).repetir_em_volta(12);
    let corrimao = rosca(1.23, 0.036, 36, 6).mover(0.0, 8.34, 0.0).com(rosca(1.23, 0.02, 36, 5).mover(0.0, 8.20, 0.0));
    // Emendas das chapas do piso.
    let emenda = caixa(0.022, 0.010, 0.40, 0.003).mover(0.0, 8.052, 1.02).repetir_em_volta(12).girar_y(15.0);
    torneada(&piso, 36).com(latao(juntar([mao, poste, corrimao, emenda])))
}

/// O sarilho que gira a lente, na altura das mãos do faroleiro.
fn sarilho() -> Malha {
    let mancal = |x: f32| caixa(0.035, 0.20, 0.10, 0.008).mover(x, 8.14, 0.90);
    let braco = |x: f32| capsula(vec3(x, 8.17, 0.92), vec3(x, 8.24, 0.92), 0.014, 5);
    let eixo = capsula(vec3(-0.17, 8.17, 0.92), vec3(0.17, 8.17, 0.92), 0.018, 6);
    let punho = capsula(vec3(-0.09, 8.24, 0.92), vec3(0.09, 8.24, 0.92), 0.018, 6);
    juntar([latao(juntar([mancal(-0.13), mancal(0.13), braco(-0.09), braco(0.09), eixo])), lata(punho, cor::PANO_VERMELHO), dentada(0.11, 10, 0.03).girar_z(90.0).mover(0.19, 8.17, 0.92)])
}

/// A casa da lente: mureta, montantes, a beira do vidro grosso e o telhado de lata em gomos.
fn casa() -> Malha {
    let l = |r: f32, y: f32| trecho(r, y, cor::PANO_VERMELHO);
    let v = |r: f32, y: f32| (r, y, Mat::Vidro, VIDRO);
    let mut mureta = vec![l(0.86, 8.03)];
    mureta.extend(dobrada(0.84, 8.33, 0.05, cor::PANO_VERMELHO));
    mureta.push(l(0.66, 8.34));
    let vidro = |y: f32| torneada(&[v(0.74, y), v(0.81, y), v(0.81, y + 0.08), v(0.74, y + 0.08), v(0.74, y)], 32);
    let montante = latao(cilindro(0.030, 1.62, 0.008, 6)).com(caixa(0.09, 1.60, 0.05, 0.010).mover(0.0, 0.8, -0.045).pintar(Mat::Vidro, VIDRO)).mover(0.0, 8.33, 0.83).repetir_em_volta(8).girar_y(22.5);

    let gomo = [(0.93, 10.03), (0.90, 10.16), (0.80, 10.36), (0.60, 10.54), (0.36, 10.66), (0.19, 10.74)];
    let mut telhado = vec![l(0.70, 9.93), l(0.96, 9.93)];
    telhado.extend(dobrada(0.97, 10.0, 0.075, cor::PANO_VERMELHO));
    telhado.extend(gomo.map(|(r, y)| l(r, y)).into_iter().chain([l(0.0, 10.76)]));
    let costela = lata(tubo(&curva(&gomo.map(|(r, y)| vec3(0.0, y, r)), 9), |_| 0.024, 5, Ponta::Redonda), NUA).repetir_em_volta(8);
    let bola = latao(juntar([
        cilindro(0.15, 0.13, 0.02, 14).mover(0.0, 10.70, 0.0),
        cone(0.21, 0.10, 14).mover(0.0, 10.83, 0.0),
        esfera(0.12, 5).mover(0.0, 11.00, 0.0),
        capsula(vec3(0.0, 11.0, 0.0), vec3(0.0, 11.62, 0.0), 0.024, 6),
    ]));
    juntar([torneada(&mureta, 32), vidro(8.35), vidro(9.85), montante, torneada(&telhado, 32), costela, bola, catavento().mover(0.0, 11.40, 0.0)])
}
/// Um peixe de lata.
fn catavento() -> Malha {
    let meio = [(0.40, 0.0), (0.27, 0.10), (0.06, 0.14), (-0.14, 0.07), (-0.24, 0.035), (-0.40, 0.15), (-0.35, 0.0)];
    let corpo: Vec<Vec2> = meio.iter().map(|p| vec2(p.0, p.1)).chain(meio[1..6].iter().rev().map(|p| vec2(p.0, -p.1))).collect();
    let olho = |z: f32| esfera(0.028, 3).mover(0.25, 0.03, z).pintar(Mat::Louca, PRETO);
    juntar([lata(chapa(&corpo, &[], 0.045, 0.012), cor::PANO_AZUL), olho(0.02), olho(-0.02)]).girar_y(-28.0)
}

/// Abacaxi de cristal: `n` losangos por volta, em `f` fileiras desencontradas, cada um uma pirâmide de quatro facetas.
fn abacaxi(n: usize, f: usize) -> Malha {
    let mut d = Dado::novo(77);
    let pele = |c: f32, j: f32, sai: f32| {
        let h = mistura(-0.62, 0.62, j / f as f32);
        rumo(c * 360.0 / n as f32) * (0.52 * (1.0 - (h / 0.80).powi(2)).sqrt() + sai) + Vec3::Y * h
    };
    let mut m = Malha::nova();
    for (j, c) in (0..=f).flat_map(|j| (0..n).map(move |c| (j as f32, c as f32 + 0.5 * (j % 2) as f32))) {
        let volta = [pele(c, (j - 1.0).max(0.0), 0.0), pele(c + 0.5, j, 0.0), pele(c, (j + 1.0).min(f as f32), 0.0), pele(c - 0.5, j, 0.0)];
        for e in 0..4 {
            let t = [pele(c, j, 0.075), volta[e], volta[(e + 1) % 4]];
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            if n == Vec3::ZERO {
                continue;
            }
            // As facetas de cima mostram a chama; as de baixo, o vidro fundo.
            let claro = if e == 1 || e == 2 { d.entre(0.45, 1.0) } else { d.entre(0.0, 0.45) };
            let base = m.v.len() as u32;
            m.v.extend(t.map(|p| Vert { p, n, uv: vec2(p.x + p.z, p.y), mat: CRISTAL, cor: BRASA.lerp(AMBAR, claro), ..Default::default() }));
            m.i.extend([base, base + 1, base + 2]);
        }
    }
    m
}

/// Metade da largura da concha na altura `y`, contada da lâmpada.
fn concha(y: f32) -> f32 {
    0.64 * (1.0 - y * y).sqrt()
}
/// O sol furado nas costas da concha: com o facho virado para longe, é ele que mostra a lâmpada acesa.
fn sol() -> Malha {
    let raio = |k: usize| {
        let ate = [0.50, 0.40][k % 2];
        [(0.21, -0.052), (0.30, -0.060), (ate, 0.0), (0.30, 0.060), (0.21, 0.052)].map(|(x, y)| Vec2::from_angle(TAU * k as f32 / 8.0).rotate(vec2(x, y))).to_vec()
    };
    let furos: Vec<Tinta> = (0..8).map(raio).chain([bola(0.14, 0.14)]).map(|p| (p, AMBAR)).collect();
    impresso(&furos, 180.0, |y| concha(y) + 0.012).cada(|v| v.mat = CRISTAL)
}

/// A lente, em volta da lâmpada: o abacaxi, o olho de boi na frente e a concha que tapa a luz atrás, azul por fora.
fn lente() -> Malha {
    let (l, v) = (|r: f32, z: f32| trecho(r, z, LATAO), |r: f32, z: f32, c: Vec3| (r, z, CRISTAL, c));
    let mut olho = vec![l(0.45, 0.30), l(0.45, 0.52), l(0.42, 0.57), l(0.38, 0.57)];
    for r in [0.37, 0.29, 0.21] {
        olho.extend([v(r, 0.50, AMBAR), v(r - 0.07, 0.60, BRASA), v(r - 0.075, 0.51, BRASA)]);
    }
    olho.extend([v(0.13, 0.52, CHAMA), v(0.12, 0.58, CHAMA), v(0.07, 0.63, CHAMA), v(0.0, 0.65, CHAMA)]);
    let beira = |a: f32, h: f32| rumo(a) * concha(h) + Vec3::Y * h;
    let costas = latao(superficie(20, 8, |u, v| beira(mistura(108.0, 252.0, u), mistura(-0.60, 0.60, v))).dois_lados()).cada(|v| {
        if v.n.dot(v.p) > 0.0 {
            v.cor = cor::PANO_AZUL;
        }
    });
    let aro = [108.0, 252.0].map(|a| tubo(&(0..=8).map(|k| beira(a, mistura(-0.60, 0.60, k as f32 / 8.0))).collect::<Vec<_>>(), |_| 0.03, 6, Ponta::Redonda));
    let prato = |y: f32, r: f32| cilindro(r, 0.05, 0.012, 24).mover(0.0, y, 0.0);
    let folha = chapa(&[vec2(-0.09, 0.0), vec2(0.09, 0.0), vec2(0.055, 0.14), vec2(0.0, 0.24), vec2(-0.055, 0.14)], &[], 0.025, 0.008).girar_x(28.0).mover(0.0, 0.62, 0.20).repetir_em_volta(8);
    let vidro = abacaxi(10, 8).com(torneada(&olho, 28).girar_x(90.0)).com(sol());
    // Quanto mais clara a faceta, mais acesa. Mais que isto ela perderia o âmbar.
    let vidro = vidro.cada(|v| v.brilho = if v.mat == CRISTAL { v.cor.y.powf(1.3) } else { 0.0 });
    juntar([vidro, costas, latao(juntar([prato(0.59, 0.36), prato(-0.62, 0.42), folha].into_iter().chain(aro))), dentada(0.70, 30, 0.05).mover(0.0, -0.64, 0.0)])
}

pub fn farol() -> Modelo {
    let [chapa, tinta] = (0..4).map(anel).fold([galeria().com(sarilho()).com(casa()), Malha::nova()], |[a, b], [c, t]| [a.com(c), b.com(t)]);
    Modelo::novo("farol", estampar(chapa, tinta, 0.6, 0.8))
        .parte("lanterna", lente().assar_ao(0.4, 0.8, false), Vec3::Y * 9.0, Vec3::Y)
        // Sem ela a galeria e o faroleiro ficariam sem cor: o facho do jogo já nasce do lado de fora.
        .luz(Vec3::Y * 9.0, cor::LUZ_QUENTE, 2.8, 1.7, 0.1)
        .ponto("lampada", Vec3::Y * 9.0, 0.0)
        .ponto("manivela", vec3(0.0, 8.06, 1.02), 180.0)
        .ocupa(0.0, 0.0, 1.6)
}
