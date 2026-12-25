//! Mato miúdo: plantas de poucos triângulos, semeadas aos milhares. O motor mostra os dois lados de cada
//! triângulo e balança o vértice conforme `vento` (0 no chão, 1 na ponta).
use forja::prelude::*;

const PE: Vec3 = cor::hex(0x29331A);

/// Sombra no pé, balanço que cresce até a altura `alt` e normal puxada para cima: o tufo pega a mesma luz
/// do chão e se mistura com ele.
fn viva(m: Malha, alt: f32) -> Malha {
    m.cada(|v| {
        let t = (v.p.y / alt).clamp(0.0, 1.0);
        (v.ao, v.vento, v.n) = (mistura(0.42, 1.0, degrau(0.0, 0.5, t)), t, v.n.lerp(Vec3::Y, 0.5).normalize_or(Vec3::Y));
    })
}

/// Lâmina em arco de 3 triângulos: sobe `alt`, anda `vai` para +X e a ponta despenca.
fn lamina(alt: f32, vai: f32, larg: f32, ponta: Vec3) -> Malha {
    let cai = (vai / alt).min(1.4);
    let (meio, fim) = (vec3(vai * 0.47, alt * (0.72 + 0.13 * cai), 0.0), vec3(vai, alt * (1.0 - 0.13 * cai), 0.0));
    let v = [(Vec3::ZERO, 0.38, 0.0), (Vec3::ZERO, -0.38, 0.0), (meio, 0.5, 0.55), (meio, -0.5, 0.55), (fim, 0.0, 1.0f32)].map(|(p, l, t)| Vert {
        p: p + Vec3::Z * l * larg,
        // Da textura só entra a nervura: as veias de lado virariam hachura numa lâmina estreita.
        uv: vec2(0.3 + t * 0.2, 0.5 + l * larg),
        cor: PE.lerp(ponta, t.powf(1.25)),
        mat: Mat::Folha,
        ..Default::default()
    });
    Malha { v: v.to_vec(), i: vec![1, 0, 2, 1, 2, 3, 3, 2, 4] }.normais(180.0)
}

/// Tufo de `n` lâminas: as do meio em pé, as da beira deitadas. `alt` e `vai` vão do meio para a beira.
fn tufo(n: usize, alt: (f32, f32), vai: (f32, f32), larg: f32, ponta: Vec3, semente: u64) -> Malha {
    let mut d = Dado::novo(semente);
    let m = juntar((0..n).map(|k| {
        let t = (k as f32 + 0.5) / n as f32;
        let c = cor::variar(ponta, &mut d, 0.12) * d.entre(0.75, 1.15);
        lamina(mistura(alt.0, alt.1, t) * d.entre(0.80, 1.10), mistura(vai.0, vai.1, t) * d.entre(0.75, 1.2), larg * d.entre(0.8, 1.15), c).mover(0.02 + 0.06 * t, 0.0, 0.0).girar_y(137.508 * k as f32 + d.mm(22.0))
    }));
    viva(m, alt.0)
}

pub fn grama() -> Malha {
    tufo(13, (0.52, 0.30), (0.06, 0.44), 0.050, cor::hex(0x6F7636), 401)
}

pub fn relva() -> Malha {
    tufo(12, (0.34, 0.22), (0.08, 0.34), 0.052, cor::hex(0x5D6E33), 402)
}

/// Três margaridas de pétala solta, em alturas diferentes.
pub fn flor() -> Malha {
    let mut d = Dado::novo(408);
    let ponto = |p: Vec3, c: Vec3| Vert { p, n: Vec3::Y, uv: vec2(0.5, 0.45), cor: c, mat: Mat::Cera, ..Default::default() };
    let m = juntar([(0.0, 0.42), (130.0, 0.33), (250.0, 0.37)].map(|(giro, alt): (f32, f32)| {
        let (r, c) = (d.entre(0.10, 0.125), d.vec3(0.05));
        let topo = vec3(0.13, alt, 0.0);
        let talo = Malha { v: vec![ponto(vec3(0.03, 0.0, -0.012), PE), ponto(vec3(0.03, 0.0, 0.012), PE), ponto(topo, cor::hex(0x5A6B34))], i: vec![0, 1, 2] };
        let petalas = juntar((0..8).map(|k| {
            let v = |a: f32, q: f32| ponto(vec3(a.cos() * q, 0.12 * q, a.sin() * q) * r, cor::hex(0xD8D2BE) * mistura(0.62, 1.05, q));
            let a = TAU * k as f32 / 8.0;
            Malha { v: vec![v(a, 0.10), v(a + 0.30, 1.0), v(a - 0.30, 1.0)], i: vec![0, 1, 2] }
        }));
        let miolo = esfera(r * 0.30, 1).escalar(1.0, 0.6, 1.0).pintar(Mat::Cogumelo, cor::hex(0xB98A26));
        talo.com(petalas.com(miolo).girar(Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + vec3(0.35, 0.0, 0.0) + c).normalize())).mover_v(topo)).girar_y(giro)
    }));
    viva(m, 0.42)
}

/// Folha caída: rente ao chão, pontas levantando.
pub fn folha_seca() -> Malha {
    crate::arvore::folhinha(0.52, 0.30, 0.35, -0.12, cor::hex(0x6E4A2A)).mover(-0.26, 0.02, 0.0).cada(|v| v.ao = 0.75)
}
