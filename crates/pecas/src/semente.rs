//! A semente que cai do céu: 0,62 u, gorda e acesa, com um capuz de casca e duas asas que giram na queda.
//! História: a casca rachou em gomos e a luz de dentro vaza; uma asa está mordida.
use forja::prelude::*;

pub fn semente() -> Modelo {
    // Corpo em gota com oito gomos; o fundo de cada sulco é o mais claro, porque a luz vem de dentro.
    let gota = [(0.0, 0.0), (0.07, 0.015), (0.150, 0.085), (0.185, 0.180), (0.170, 0.275), (0.115, 0.355), (0.05, 0.40)].map(|(r, y)| vec2(r, y));
    let corpo = torno(&arredondar(&gota, 0.06, 3, false), 32, 60.0)
        .deformar(|p| {
            let gomo = (p.x.atan2(p.z) * 4.0 + p.y * 3.0).cos().abs();
            vec3(p.x, p.y, p.z) * vec3(0.86 + 0.16 * gomo.powf(0.6), 1.0, 0.86 + 0.16 * gomo.powf(0.6))
        })
        .normais(60.0)
        .pintar(Mat::Cera, cor::hex(0xF0A83C))
        .cada(|v| {
            let fundo = 1.0 - (v.p.x.atan2(v.p.z) * 4.0 + v.p.y * 3.0).cos().abs();
            v.cor = v.cor.lerp(cor::hex(0xFFE9A0), fundo.powi(3)) * mistura(1.0, 0.75, degrau(0.15, 0.38, v.p.y));
            v.brilho = 0.45 + 0.55 * fundo;
        });
    // Capuz de casca em escamas e o cabinho torto.
    let capuz = juntar((0..3).flat_map(|j| (0..9).map(move |k| (j, k))).map(|(j, k)| {
        let (r, y) = ([0.150, 0.110, 0.062][j], [0.317, 0.362, 0.400][j]);
        elipsoide(0.052, 0.018, 0.042, 2).girar_z(-52.0 + 14.0 * j as f32).mover(r, y, 0.0).girar_y(40.0 * k as f32 + 20.0 * j as f32)
    }))
    .pintar(Mat::Casca, cor::hex(0x6E4A2C))
    .tingir(|v| Vec3::splat(0.8 + 0.5 * v.n.y.max(0.0)));
    let cabo = tubo(&curva(&[vec3(0.0, 0.37, 0.0), vec3(0.01, 0.46, 0.005), vec3(0.0, 0.54, 0.0)], 5), |t| 0.030 - 0.010 * t, 7, Ponta::Redonda).pintar(Mat::Casca, cor::hex(0x5A3E26));
    // Asas de bordo: nervura grossa na frente, lâmina fina atrás. São feitas em volta do cabo para girar.
    let asa = |mordida: f32| {
        let lamina = superficie(3, 8, |u, v| {
            let larg = 0.155 * (PI * v.powf(0.75) * 0.96 + 0.10).sin().max(0.05) * (1.0 - mordida * degrau(0.12, 0.0, (v - 0.66).abs()) * u);
            vec3(0.02 + 0.40 * v, 0.03 + 0.10 * (v * 1.9).sin() - u * 0.035, 0.012 - u * larg)
        });
        let nervura = tubo(&curva(&[vec3(0.0, 0.02, 0.0), vec3(0.18, 0.105, 0.012), vec3(0.40, 0.125, 0.0)], 7), |t| 0.017 * (1.0 - 0.6 * t), 6, Ponta::Redonda);
        lamina.dois_lados().com(nervura).pintar(Mat::Folha, cor::hex(0xD9B35C)).cada(|v| (v.uv, v.brilho) = (vec2(0.2 + v.p.x, 0.5 + v.p.z * 0.8), 0.20)).tingir(|v| Vec3::splat(mistura(1.0, 0.7, degrau(0.1, 0.4, v.p.x))))
    };
    Modelo::novo("semente", juntar([corpo, capuz, cabo]))
        .parte("asas", asa(0.0).com(asa(0.6).girar_y(172.0)), vec3(0.0, 0.50, 0.0), Vec3::Y)
        .luz(vec3(0.0, 0.25, 0.0), cor::hex(0xFFB84A), 3.2, 2.2, 0.3)
        .ocupa(0.0, 0.0, 0.12)
        .acabar(0.2, 0.25)
}
