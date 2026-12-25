//! O pelo da mariposa: fileiras de pontas, uma por cima da raiz da outra, e a escama solta. Na textura `Pluma` a ponta fica
//! no lado de U = 0, então U cai da raiz para a ponta.
use forja::prelude::*;

/// De onde sai uma ponta, para onde corre e o que é para fora da pele ali.
pub struct Raiz {
    pub p: Vec3,
    pub dir: Vec3,
    pub fora: Vec3,
}

/// Como é uma fileira: quantas pontas, o comprimento delas, a largura da fileira toda e quanto a ponta se afasta da pele.
#[derive(Clone, Copy)]
pub struct Fio {
    pub n: usize,
    pub comp: f32,
    pub larg: f32,
    pub ergue: f32,
}

/// Fileira contínua de pontas, como a barra desfiada de um pano. `raiz` e `cor` recebem o lugar na fileira, de 0 a 1.
/// Só tem o lado de fora; onde o avesso aparece, `dois_lados`.
pub fn fileira(f: Fio, d: &mut Dado, raiz: impl Fn(f32) -> Raiz, cor: impl Fn(f32) -> Vec3) -> Malha {
    let mut m = Malha::nova();
    let (n, vira) = (2 * f.n, vec2(d.f(), d.f()));
    let gordo = f.larg / f.n as f32 * 0.22;
    for k in 0..=n {
        // Ponta no ímpar, vão no par. O vão da volta fechada cai no mesmo lugar nas duas pontas da fileira. Vão raso: fundo,
        // a pelúcia vira espinho.
        let ponta = k % 2 == 1;
        let s = (k as f32 + if ponta { d.mm(0.45) } else { 0.0 }) / n as f32;
        let comp = f.comp * if ponta { d.entre(0.78, 1.22) } else { 0.68 };
        // Torta, mas sem passar do vão vizinho: ali a face viraria do avesso.
        let torto = if ponta { d.mm(0.6) * f.larg / (n as f32 * comp) } else { 0.0 };
        let (r, c) = (raiz(s), cor(s) * if ponta { d.entre(0.82, 1.14) } else { 0.72 });
        let dir = r.dir.normalize();
        let dir = (dir + r.fora.cross(dir) * torto).normalize();
        for t in [0.0, 0.45, 1.0f32] {
            let alto = f.ergue * t * t + if ponta { gordo * (1.0 - t) } else { 0.0 };
            m.v.push(Vert { p: r.p + dir * comp * t + r.fora * alto, n: r.fora, uv: vec2(-t * comp, s * f.larg) + vira, cor: c * mistura(0.55, 1.10, t), mat: Mat::Pluma, ..Default::default() });
        }
    }
    for k in 0..n as u32 {
        for a in [k * 3, k * 3 + 1] {
            m.i.extend([a, a + 3, a + 4, a, a + 4, a + 1]);
        }
    }
    // Quem chama não precisa saber para que lado a fileira anda.
    let [a, b, c] = [0, 1, 2].map(|k| m.v[m.i[k] as usize]);
    if (b.p - a.p).cross(c.p - a.p).dot(a.n) < 0.0 {
        m.i.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
    }
    m.normais(180.0)
}

/// Escama solta, vista dos dois lados. `cima` é para onde olha a face de fora.
pub fn pena(raiz: Vec3, dir: Vec3, cima: Vec3, comp: f32, larg: f32) -> Malha {
    let dir = dir.normalize_or(Vec3::Z);
    let lado = dir.cross(cima).normalize_or(dir.any_orthonormal_vector());
    let fora = lado.cross(dir);
    let mut m = Malha::nova();
    for (x, t) in [(-0.7, 0.0), (0.7, 0.0), (-1.0, 0.45), (1.0, 0.45), (0.0, 1.0f32)] {
        m.v.push(Vert { p: raiz + dir * comp * t + lado * x * larg * 0.5 - fora * comp * 0.12 * t * t, n: fora, uv: vec2(-t * comp, x * larg * 0.5), mat: Mat::Pluma, ..Default::default() });
    }
    m.i = vec![0, 1, 3, 0, 3, 2, 2, 3, 4];
    m.dois_lados()
}

/// Escama assentada numa peça deitada: aponta para `rumo`, em (x, z).
pub fn penteada(m: Malha, rumo: Vec2) -> Malha {
    m.cada(|v| {
        let q = vec2(v.p.x.abs(), v.p.z);
        v.uv = vec2(-q.dot(rumo), q.perp_dot(rumo)) + if v.p.x < 0.0 { vec2(0.37, 0.61) } else { Vec2::ZERO };
    })
}
