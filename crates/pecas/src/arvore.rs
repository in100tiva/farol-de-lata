//! Árvore de copa cheia: 6,8 u de altura, copa de 5,5 u. O tronco abre em raízes e some na folhagem.
//! História: musgo do lado da sombra, orelhas-de-pau no tronco e uma família de cogumelos no pé.
use forja::prelude::*;
use glam::Mat3;

/// Miolo escuro: só para a copa não ficar transparente.
const SOMBRA: Vec3 = cor::hex(0x1B240F);
const VERDES: [Vec3; 3] = [cor::hex(0x4A5F2B), cor::hex(0x3C5426), cor::hex(0x62702F)];

/// Folha de 6 triângulos deitada no XZ, cabo na origem e ponta em +X: beiras levantadas, ponta caída.
pub(crate) fn folhinha(comp: f32, larg: f32, dobra: f32, queda: f32, c: Vec3) -> Malha {
    let v = [(0.0, 0.0, 0.0), (0.28, 0.9, 1.0), (0.70, 0.78, 1.0), (1.0, 0.0, 0.0), (0.70, 0.78, -1.0), (0.28, 0.9, -1.0), (0.48, 0.0, 0.0)].map(|(x, k, lado): (f32, f32, f32)| {
        let z = lado * k * larg * 0.5;
        Vert { p: vec3(x * comp, z.abs() * dobra - queda * x * x * comp, z), uv: vec2(x, 0.5 - lado * 0.19), cor: c * (0.72 + 0.45 * x), mat: Mat::Folha, ..Default::default() }
    });
    Malha { v: v.to_vec(), i: (0..6).flat_map(|k| [6, k, (k + 1) % 6]).collect() }.normais(180.0)
}

/// Cobre a copa em três camadas: as folhas de dentro são escuras e de um lado só; as de fora pegam o sol.
fn folhagem(copa: &Malha, n: f32, semente: u64) -> Malha {
    let (baixo, alto) = copa.limites();
    juntar([(0.20, 0.34, 0.45), (0.34, 0.14, 0.74), (0.46, 0.05, 1.0)].into_iter().enumerate().map(|(k, (parte, fundo, luz))| {
        espalhar(copa, (n * parte) as usize, semente + k as u64, |_, _| true, |p, nn, d| {
            let fora = (nn + Vec3::Y * 0.30 + d.vec3(0.35)).normalize();
            let para = vec3(p.x, 0.0, p.z).normalize_or_zero() * 0.6 - Vec3::Y * 0.4 + d.vec3(1.0);
            let t = (para - fora * para.dot(fora)).normalize_or(fora.any_orthonormal_vector());
            let claro = mistura(0.55, 1.15, degrau(baixo.y, alto.y, p.y));
            let l = d.entre(0.36, 0.58);
            let f = folhinha(l, l * 0.62, 0.35, 0.18, cor::variar(*d.escolhe(&VERDES), d, 0.14) * luz * claro);
            // A folha assenta de costas para o miolo. As normais puxam para fora: a copa lê como um volume só.
            let f = f.girar_z(d.entre(4.0, 34.0)).girar(Quat::from_mat3(&Mat3::from_cols(t, fora, t.cross(fora)))).mover_v(p - nn * fundo).cada(|v| {
                let n = (v.n * 0.6 + fora * 0.6).normalize_or(v.n);
                v.n = if n.dot(v.n) > 0.2 { n } else { v.n };
            });
            if k == 0 { f } else { f.dois_lados() }
        })
    }))
}

pub fn arvore(nome: &'static str, semente: u64) -> Modelo {
    let mut d = Dado::novo(semente);
    let eixo = curva(&[vec3(0.0, -0.3, 0.0), vec3(d.mm(0.16), 1.2, d.mm(0.16)), vec3(d.mm(0.40), 2.6, d.mm(0.40)), vec3(d.mm(0.5), 3.9, d.mm(0.5))], 9);
    let raio = |k: usize| mistura(0.46, 0.20, (k as f32 / 8.0).powf(0.8));
    let mut b = Barro::novo();
    for k in 0..8 {
        b.toco(eixo[k], eixo[k + 1], raio(k), raio(k + 1)).fundir(0.08);
    }
    for k in 0..6 {
        let a = TAU * (k as f32 + d.mm(0.28)) / 6.0;
        let (dir, comp) = (vec3(a.cos(), 0.0, a.sin()), d.entre(0.80, 1.25));
        let joelho = dir * comp * 0.55 + Vec3::Y * d.entre(0.06, 0.16);
        b.toco(vec3(0.0, d.entre(0.40, 0.62), 0.0) + dir * 0.16, joelho, 0.20, 0.13).fundir(0.16);
        b.toco(joelho, dir * comp + dir.cross(Vec3::Y) * d.mm(0.35) - Vec3::Y * 0.12, 0.13, 0.05).fundir(0.08);
    }
    // Bolas da copa: uma no meio, sete em volta (cada uma no fim de um galho) e uma no alto.
    let topo = eixo[8];
    let mut bolas = vec![(topo + Vec3::Y * 0.8, 1.45), (topo + vec3(d.mm(0.4), 1.95, d.mm(0.4)), 0.95)];
    for k in 0..7 {
        let (a, longe) = (TAU * (k as f32 + d.mm(0.22)) / 7.0, d.entre(1.15, 1.60));
        let c = topo + vec3(a.cos() * longe, d.entre(-0.45, 0.85), a.sin() * longe);
        b.toco(eixo[5 + k % 3], c, 0.14, 0.05).fundir(0.12);
        bolas.push((c, d.entre(0.80, 1.15)));
    }
    let copa = |encolhe: f32| {
        let mut b = Barro::novo();
        for &(c, r) in &bolas {
            b.esfera(c, r - encolhe).fundir(0.22);
        }
        b
    };
    b.amassar(0.045, 2.2, semente as u32).amassar(0.02, 6.0, semente as u32 + 1);
    let tronco = b.esculpir(0.075).manter(|p| p.y > -0.3).simplificar(2_400, 0.03).normais(50.0).pintar(Mat::Casca, cor::variar(cor::CASCA, &mut d, 0.10)).triplanar();
    let tronco = tronco.tingir(|v| Vec3::splat(mistura(0.62, 1.0, degrau(0.0, 1.0, v.p.y)) * (1.0 + 0.35 * fbm3(v.p * 1.6, 3, 5))));
    let musgo = musgo_em(&tronco, 9, 0.15, semente + 5, |p, n| p.y < 0.7 && n.x < 0.4);
    let miolo = copa(0.45).esculpir(0.26).simplificar(600, 0.1).pintar(Mat::Musgo, SOMBRA);
    let folhas = folhagem(&copa(0.0).esculpir(0.24), 880.0, semente + 1).vento(|p| degrau(topo.y - 1.5, topo.y + 2.0, p.y) * 0.5);

    let casca = Arvore::nova(&tronco);
    let orelhas = juntar([(1.02, 62.0, 0.24), (1.30, 38.0, 0.18), (1.52, 70.0, 0.13)].map(|(y, giro, r): (f32, f32, f32)| {
        let dir = Quat::from_rotation_y(giro.to_radians()) * Vec3::Z;
        let alcance = casca.acertar(vec3(eixo[2].x, y, eixo[2].z) + dir * 2.0, -dir, 3.0).map_or(1.7, |t| t.t);
        elipsoide(r, r * 0.30, r * 0.85, 4).pintar(Mat::Cogumelo, cor::hex(0xA9713C)).tingir(|v| Vec3::splat(if v.n.y > 0.2 { 1.0 } else { 1.5 })).mover_v(vec3(eixo[2].x, y, eixo[2].z) + dir * (2.0 - alcance + r * 0.25))
    }));
    let pe = juntar([(0.95, 0.42, 0.34), (1.12, 0.55, 0.24), (0.86, 0.66, 0.19)].map(|(x, z, h)| cogumelo(h, h * 0.45, 0.6, cor::hex(0x9A5B36), false, semente + 9).simplificar(260, 0.01).mover(x, -0.02, z)));
    Modelo::novo(nome, juntar([tronco, musgo, miolo, folhas, orelhas, pe])).ocupa(0.0, 0.0, 0.6).acabar(1.2, 1.3)
}
