//! Banco de tronco partido ao meio: 1,8 u de largura, assento a 0,34 u do chão.
//! História: uma perna quebrou e foi amarrada de volta, e alguém deixou a manta dobrada na ponta.
use forja::prelude::*;

pub fn banco() -> Modelo {
    // Meia tora deitada em X: casca por baixo, corte claro e gasto por cima.
    let perfil: Vec<Vec2> = (0..=12).map(|k| PI + PI * k as f32 / 12.0).map(|a| vec2(a.cos() * 0.30, a.sin() * 0.22)).collect();
    let assento = chapa(&arredondar(&perfil, 0.05, 3, true), &[], 1.76, 0.05).refinar(0.24).girar_y(90.0);
    let meio = assento.limites();
    let assento = assento.mover(-(meio.0.x + meio.1.x) * 0.5, 0.36, 0.0).tremer(0.028, 1.7, 21).normais(50.0).pintar(Mat::Casca, cor::CASCA * 1.1).cada(|v| {
        if v.n.x.abs() > 0.8 {
            (v.mat, v.cor, v.uv) = (Mat::Corte, cor::MADEIRA_CLARA, vec2(v.p.z, v.p.y - 0.36) / 0.62 + vec2(0.5, 0.5));
        } else if v.n.y > 0.5 {
            // O meio, onde se senta, é mais claro e liso.
            (v.mat, v.cor) = (Mat::Madeira, cor::MADEIRA_CLARA * (0.80 + 0.28 * degrau(0.8, 0.1, v.p.x.abs())));
            v.uv = vec2(v.p.x, v.p.z) * 0.9;
        }
    });
    let mut d = Dado::novo(33);
    let perna = |x: f32, z: f32, d: &mut Dado| tora(vec3(x + d.mm(0.03), -0.05, z * 1.25), vec3(x * 0.94, 0.27, z * 0.8), d.entre(0.066, 0.080), 40 + (x * 10.0 + z * 30.0).abs() as u64);
    let pernas = juntar([(-0.62, 0.17), (-0.60, -0.17), (0.60, 0.17), (0.63, -0.17)].map(|(x, z)| perna(x, z, &mut d)));
    // A emenda da perna quebrada: tala de graveto e corda.
    let tala = galho(&[vec3(0.665, 0.02, 0.225), vec3(0.655, 0.25, 0.205)], 0.024, 0.020, 0, 51);
    let corda = amarracao(0.088, 3, 0.019, cor::LINHO, 52).girar_x(-14.0).mover(0.595, 0.135, 0.185);
    // Manta de listras costuradas, dobrada em dois, caindo pela borda da frente.
    let cai = curva(&[vec3(0.0, 0.392, -0.23), vec3(0.0, 0.400, 0.10), vec3(0.0, 0.396, 0.29), vec3(0.0, 0.345, 0.345), vec3(0.0, 0.19, 0.350)], 9);
    let manta = juntar((0..14).map(|k| {
        let (dobra, x) = ((k / 7) as f32, (k % 7) as f32 * 0.062 - 0.186);
        let c = if k % 2 == 0 { cor::hex(0x8A3A2C) } else { cor::hex(0xC9A86A) };
        superficie(1, 8, |u, v| cai[(v * (8.0 - 2.0 * dobra)).round() as usize] + vec3(x + (u - 0.5) * 0.064 + 0.012 * (v * 6.0 + dobra * 2.0).sin(), 0.026 * dobra + 0.006 * (x * 30.0 + v * 7.0).sin(), 0.022 * dobra)).pintar(Mat::Trico, c)
    }))
    .normais(60.0)
    .dois_lados()
    .girar_y(-6.0)
    .mover(-0.52, 0.0, 0.0);
    let musgo = musgo_em(&pernas, 5, 0.09, 53, |p, _| p.y < 0.12);
    let trevo = juntar((0..7).map(|_| crate::arvore::folhinha(0.17, 0.12, 0.3, 0.2, cor::hex(0x55692F)).girar_z(d.entre(25.0, 60.0)).girar_y(d.f() * 360.0).mover(-0.66 + d.mm(0.06), 0.0, 0.26 + d.mm(0.05)).dois_lados()));
    Modelo::novo("banco", juntar([assento, pernas, tala, corda, manta, musgo, trevo])).ocupa(-0.5, 0.0, 0.35).ocupa(0.0, 0.0, 0.35).ocupa(0.5, 0.0, 0.35).acabar(0.3, 0.6)
}
