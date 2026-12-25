//! Cabelo, barba, bigode e tranças: mechas grossas por cima de uma touca, com o fio correndo para a ponta.
use crate::aparencia::{Barba, Cabelo, Chapeu};
use crate::bancada::*;
use crate::boneco::Boneco;
use forja::esqueleto::{Osso, prender};
use forja::prelude::*;

/// Centro do crânio e altura dele, em cabeças: a mesma elipse de `rosto::cabeca`.
const MEIO: f32 = 0.57;
const ALTO: f32 = 0.44;

/// Tudo que é pelo. `rosto` e `corpo` servem para as mechas encostarem sem atravessar.
pub fn pelos(b: &Boneco, rosto: &Pano, corpo: &Pano) -> Malha {
    let m = cabelo(b, corpo);
    match b.a.barba {
        Barba::Nenhuma => m,
        Barba::Bigode => m.com(bigode(b, rosto)),
        Barba::Curta => m.com(bigode(b, rosto)).com(barba(b, rosto, corpo, 0.16)),
        Barba::Longa => m.com(bigode(b, rosto)).com(barba(b, rosto, corpo, 0.95)),
    }
}

/// Cada mecha puxa um pouco para o claro ou para o escuro.
fn tom(b: &Boneco, d: &mut Dado) -> Vec3 {
    cor::variar(b.a.pelo, d, 0.13)
}
/// Altura em que o cabelo nasce no lado `az` da cabeça (graus, 0 = testa).
fn linha(az: f32) -> f32 {
    mistura(0.83, 0.15, degrau(45.0, 140.0, az.abs()))
}
fn direcao(az: f32, y: f32) -> Vec3 {
    let c = ((y - MEIO) / ALTO).clamp(-1.0, 1.0);
    rumo(az) * (1.0 - c * c).sqrt() + Vec3::Y * c
}
/// Ponto do couro cabeludo na direção `d`, `fora` cabeças para fora.
fn couro(b: &Boneco, d: Vec3, fora: f32) -> Vec3 {
    b.rosto(0.0, MEIO, -0.02) + d * (vec3(b.largo, ALTO, 0.47) + fora) * b.h
}
/// Mecha que desce de (az0, y0) a (az1, y1). Abaixo do meio da cabeça ela cai reta.
fn caida(b: &Boneco, [az0, y0, az1, y1]: [f32; 4], cor: Vec3) -> Malha {
    let volta = |y: f32| if y > MEIO { ((y - MEIO) / ALTO).min(1.0).acos() } else { PI * 0.5 + (MEIO - y) / ALTO };
    let ponto = |i: usize| {
        let u = i as f32 / 6.0;
        let (f, az) = (mistura(volta(y0), volta(y1), u), mistura(az0, az1, degrau(0.0, 1.0, u)));
        let (s, c) = f.min(PI * 0.5).sin_cos();
        couro(b, rumo(az) * s + Vec3::Y * c, 0.040 + 0.045 * (PI * u).sin()) - Vec3::Y * (f - PI * 0.5).max(0.0) * ALTO * b.h
    };
    let centro = b.rosto(0.0, 0.5, -0.02);
    mecha(&(0..7).map(ponto).collect::<Vec<_>>(), |p| p - centro, 0.30 * b.h, 0.125 * b.h, 6, 6).cor(cor)
}

fn cabelo(b: &Boneco, corpo: &Pano) -> Malha {
    use Cabelo::*;
    let (h, mut d) = (b.h, b.dado(5));
    // Debaixo de chapéu só cabe cabelo baixo; de capuz e de lenço só saem a franja e as tranças; do elmo, nada.
    let corte = match (b.a.chapeu, b.a.cabelo) {
        (Chapeu::Elmo, _) => return Malha::nova(),
        (Chapeu::Capuz | Chapeu::Lenco, c) => {
            let franja = juntar([[8.0, 0.99, 40.0, 0.60], [-8.0, 0.99, -40.0, 0.60], [16.0, 0.99, 62.0, 0.30], [-16.0, 0.99, -62.0, 0.30]].map(|l| caida(b, l, tom(b, &mut d)))).osso(Osso::Cabeca as u8);
            return if c == Trancas { franja.com(trancas(b, corpo)) } else { franja };
        }
        (Chapeu::Aba, Crespo | Coque) => Curto,
        (_, c) => c,
    };
    // [de que lado e de que altura sai, em que lado e em que altura acaba]: as dos dois lados e as sozinhas.
    let (dois, uma): (&[[f32; 4]], &[[f32; 4]]) = match corte {
        Careca => (&[[108.0, 0.56, 110.0, 0.24], [130.0, 0.58, 130.0, 0.16], [155.0, 0.58, 155.0, 0.13]], &[[180.0, 0.58, 180.0, 0.12]]),
        Curto => (&[[34.0, 1.0, 72.0, 0.58], [70.0, 1.0, 92.0, 0.42], [105.0, 1.0, 118.0, 0.27], [148.0, 1.0, 150.0, 0.17]], &[[180.0, 1.0, 180.0, 0.14], [30.0, 0.99, 46.0, 0.72], [28.0, 0.99, 18.0, 0.79], [22.0, 0.99, -14.0, 0.77], [24.0, 0.99, -46.0, 0.70]]),
        Chanel => (&[[10.0, 1.0, 11.0, 0.70], [28.0, 1.0, 32.0, 0.69], [50.0, 1.0, 58.0, 0.14], [75.0, 1.0, 83.0, 0.10], [100.0, 1.0, 108.0, 0.09], [130.0, 1.0, 134.0, 0.08], [156.0, 1.0, 158.0, 0.08]], &[[180.0, 1.0, 180.0, 0.08]]),
        Trancas => (&[[3.0, 1.0, 42.0, 0.71], [8.0, 1.0, 68.0, 0.53], [24.0, 1.0, 92.0, 0.38], [60.0, 1.0, 118.0, 0.28], [115.0, 1.0, 146.0, 0.22]], &[[180.0, 1.0, 180.0, 0.18]]),
        Crespo | Coque | Rabo => (&[], &[]),
    };
    let espelho = |[a, y, z, w]: [f32; 4]| [-a, y, -z, w];
    let mut m = juntar(dois.iter().flat_map(|l| [*l, espelho(*l)]).chain(uma.iter().copied()).map(|l| caida(b, l, tom(b, &mut d))));
    if corte != Careca {
        // Touca: cobre o couro entre as mechas e mergulha na pele na linha do cabelo.
        let desce = |az: f32, u: f32| couro(b, direcao(az, 1.01).lerp(direcao(az, linha(az)), u).normalize(), 0.035 - 0.06 * degrau(0.75, 1.0, u));
        m.somar(superficie(6, 16, |u, v| desce(360.0 * v - 180.0, u)).pintar(Mat::Barba, b.a.pelo * 0.85));
    }
    let m = m.osso(Osso::Cabeca as u8);
    match corte {
        Crespo => m.com(crespo(b)),
        Rabo | Coque => m.com(preso(b, corte == Coque)),
        Trancas => m.com(trancas(b, corpo)),
        // Topete: umas pontas que não assentam e balançam.
        Curto if b.a.chapeu == Chapeu::Nada => m.com(juntar([(-0.10, 0.20), (0.03, 0.27), (0.15, 0.17)].map(|(x, y)| {
            let p = |t: f32| couro(b, direcao(150.0, 0.99), 0.0) + vec3(x * (0.3 + t), y * t, -0.16 * t * t) * h;
            mecha(&[p(0.0), p(0.5), p(1.0)], |_| Vec3::NEG_Z, 0.13 * h, 0.09 * h, 5, 4).cor(tom(b, &mut d)).osso(Osso::Topo1 as u8)
        }))),
        _ => m,
    }
}

/// Cabelo crespo solto: bolotas numa espiral de Fibonacci, só onde nasce cabelo.
fn crespo(b: &Boneco) -> Malha {
    let (h, mut d, mut c) = (b.h, b.dado(6), Barro::novo());
    for i in 0..40 {
        let (y, az) = (1.0 - 1.5 * (i as f32 + 0.5) / 40.0, (i as f32 * 137.5).rem_euclid(360.0) - 180.0);
        if MEIO + ALTO * y > linha(az) + 0.03 {
            c.esfera(couro(b, rumo(az) * (1.0 - y * y).sqrt() + Vec3::Y * y, 0.075 + d.mm(0.025)), d.entre(0.155, 0.21) * h).fundir(0.04 * h);
        }
    }
    lapidar(c.amassar(0.018 * h, 9.0 / h, b.grao(6, 1.0)), 0.05 * h, 1300).pintar(Mat::Barba, b.a.pelo).osso(Osso::Cabeca as u8)
}

/// Cabelo puxado para trás até um elástico: dali cai o rabo ou sobe o coque.
fn preso(b: &Boneco, coque: bool) -> Malha {
    let (h, mut d) = (b.h, b.dado(5));
    let no = direcao(180.0, if coque { 0.95 } else { 0.78 });
    let (p, centro) = (couro(b, no, 0.05), b.rosto(0.0, 0.5, -0.02));
    let mut m = juntar([0.0, 26.0, -26.0, 54.0, -54.0, 82.0, -82.0, 112.0, -112.0, 145.0, -145.0, 180.0].map(|az| {
        let de = direcao(az, linha(az) + 0.02);
        let pts = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(|i| i / 6.0).map(|u| couro(b, de.lerp(no, u).normalize(), 0.030 + 0.035 * (PI * u).sin()));
        mecha(&pts, |p| p - centro, 0.30 * h, 0.115 * h, 6, 6).cor(tom(b, &mut d))
    }));
    m.somar(rosca(0.085 * h, 0.045 * h, 10, 6).apontar_y(no).mover_v(p).pintar(Mat::Feltro, b.a.contra));
    let m = m.osso(Osso::Cabeca as u8);
    if coque {
        // Bola enrolada: o relevo gira junto com a altura.
        let bola = superficie(20, 10, |u, v| {
            let (a, t) = (u * TAU, (1.0 - v) * PI);
            let r = 1.0 + 0.085 * (3.0 * a + 7.0 * t).sin() * t.sin();
            vec3(a.sin() * t.sin() * 0.235 * r, t.cos() * 0.195 * r, a.cos() * t.sin() * 0.235 * r) * h
        });
        return m.com(bola.apontar_y(no).mover_v(p + no * 0.13 * h).pintar(Mat::Barba, b.a.pelo).osso(Osso::Topo1 as u8));
    }
    let rabo = juntar([-1.0, 1.0, 0.0].map(|x: f32| {
        let pts = [(0.0, 0.0, 0.0), (0.06, 0.02, -0.20), (0.09, -0.30, -0.33), (0.08, -0.72, -0.27), (0.02, -1.02 - 0.08 * x.abs(), -0.20)].map(|(a, y, z)| p + vec3(x * a, y, z + 0.03 * x.abs()) * h);
        mecha(&pts, |q| vec3(x * 0.4, 0.0, q.z - p.z - 0.1 * h), 0.24 * h, 0.17 * h, 6, 9).cor(tom(b, &mut d))
    }));
    m.com(prender(rabo, &b.r, &[Osso::Topo1, Osso::Topo2, Osso::Topo3], 0.12 * h))
}

/// Duas tranças de três pernas por cima dos ombros, com fita na ponta.
fn trancas(b: &Boneco, corpo: &Pano) -> Malha {
    let (h, l, pescoco, mut d) = (b.h, b.l, b.em(Osso::Cabeca).y, b.dado(7));
    let mut m = Malha::nova();
    for s in [1.0, -1.0] {
        let cai = 1.05 * h * d.entre(0.94, 1.06);
        let pts = [b.rosto(s * (b.largo - 0.02), 0.34, -0.06), b.rosto(s * (b.largo + 0.02), 0.10, 0.06), vec3(s * 0.62 * l, pescoco - 0.20 * h, 0.45 * l), vec3(s * 0.60 * l, pescoco - cai * 0.6, 0.6 * l), vec3(s * 0.55 * l, pescoco - cai, 0.6 * l)];
        let c = curva(&corpo.afastar(&pts, 0.10 * h), 40);
        // Ponto da linha do meio, para o lado e para fora.
        let quadro = |t: f32| {
            let (p, eixo) = (na_linha(&c, t), (na_linha(&c, t + 0.04) - na_linha(&c, t - 0.04)).normalize_or(Vec3::NEG_Y));
            let fora = vec3(p.x, 0.0, p.z);
            let fora = (fora - eixo * fora.dot(eixo)).normalize_or(Vec3::Z);
            (p, eixo.cross(fora), fora)
        };
        let gordo = |t: f32| (0.82 + 0.30 * (PI * (0.15 + 0.7 * t)).sin()) * h;
        for perna in [0.0, 1.0, 2.0] {
            let ponto = |i: usize| {
                let t = i as f32 / 15.0;
                let (f, (p, lado, fora)) = (TAU * (2.4 * t + perna / 3.0), quadro(t));
                p + (lado * f.sin() * 0.066 + fora * (2.0 * f).sin() * 0.040) * gordo(t)
            };
            m.somar(tubo(&(0..16).map(ponto).collect::<Vec<_>>(), |t| 0.064 * gordo(t), 4, Ponta::Aberta).pintar(Mat::Barba, tom(b, &mut d)));
        }
        // Fita amarrada e a sobra de fios embaixo dela.
        let (p, lado, fora) = quadro(1.0);
        for x in [-0.5, 0.0, 0.5] {
            let fim = p + (Vec3::NEG_Y * 0.24 + lado * x * 0.14) * h;
            m.somar(mecha(&[p, p.lerp(fim, 0.5) + lado * x * 0.03 * h, fim], |_| fora, 0.11 * h, 0.085 * h, 5, 4).cor(tom(b, &mut d)));
        }
        m.somar(elipsoide(0.095 * h, 0.055 * h, 0.08 * h, 2).mover_v(p).pintar(Mat::Feltro, b.a.contra));
    }
    // Em cima a trança é da cabeça; para baixo acompanha o `Queixo`, que balança.
    m.cada(|v| {
        let t = degrau(pescoco, pescoco - 0.4 * h, v.p.y);
        (v.ossos, v.peso) = if t > 0.5 { ([Osso::Queixo as u8, Osso::Cabeca as u8], 1.0 - t) } else { ([Osso::Cabeca as u8, Osso::Queixo as u8], t) };
    })
}

/// Barba de mechas sobrepostas, da costeleta ao queixo: seis largas atrás e três na frente. `comprida` em cabeças.
fn barba(b: &Boneco, rosto: &Pano, corpo: &Pano, comprida: f32) -> Malha {
    let (h, passos, mut d, mut m) = (b.h, if comprida > 0.5 { 7 } else { 5 }, b.dado(3), Malha::nova());
    // Contorna a boca e sobe até a orelha.
    let queixo = (0.225 - 0.86 * b.boca.y).min(0.13);
    let raiz = |a: f32| queixo + (0.44 - queixo) * (a.abs() / 78.0).min(1.0).powf(1.7);
    for (camada, a) in [(0.0, -78.0), (0.0, -50.0), (0.0, -17.0), (0.0, 17.0), (0.0, 50.0), (0.0, 78.0), (1.0, -33.0), (1.0, 0.0), (1.0, 33.0)] {
        let a: f32 = a + d.mm(3.0);
        let dir = rumo(a);
        let nasce = rosto.em_volta(a, b.rosto(0.0, raiz(a) - camada * 0.02, 0.0).y).map_or(dir * 0.4 * h, |t| t.0);
        let ponta = b.em(Osso::Cabeca).y - (comprida * (1.0 - 0.66 * (a.abs() / 78.0).powf(1.2)) * d.entre(0.92, 1.06) - camada * 0.05) * h;
        let fim = vec3(nasce.x * 0.52 + d.mm(0.03) * h, ponta, nasce.z + 0.05 * h);
        let esp = 0.15 * h * d.entre(0.9, 1.1);
        let pts = [nasce - dir * 0.012 * h, nasce + dir * 0.06 * h - Vec3::Y * (0.09 * h).min(0.22 * (nasce.y - ponta)), nasce.lerp(fim, 0.45) + dir * 0.10 * h, fim];
        m.somar(mecha(&corpo.afastar(&pts, esp * 0.42 + camada * 0.06 * h), |p| vec3(p.x, 0.02, p.z), (0.27 - 0.04 * camada) * h * d.entre(0.92, 1.1), esp, 7, passos).cor(tom(b, &mut d)));
    }
    m.osso(Osso::Queixo as u8)
}

/// Bigode de duas mechas; sozinho ele é maior e cai dos lados da boca.
fn bigode(b: &Boneco, rosto: &Pano) -> Malha {
    let (h, mut d, so) = (b.h, b.dado(4), b.a.barba == Barba::Bigode);
    let (pts, larg) = if so { ([[0.01, 0.295], [0.13, 0.285], [0.26, 0.215], [0.33, 0.09]], 0.135) } else { ([[0.01, 0.290], [0.12, 0.280], [0.23, 0.230], [0.31, 0.15]], 0.115) };
    juntar([1.0, -1.0].map(|l| {
        let p = pts.map(|[x, y]| b.rosto(l * x, y + d.mm(0.012), 0.0)).map(|p| rosto.tocar(p + Vec3::Z, Vec3::NEG_Z).map_or(p, |t| t.0) + Vec3::Z * 0.035 * h);
        mecha(&p, |_| vec3(l * 0.35, 0.25, 1.0), larg * h, 0.10 * h, 7, 9).cor(tom(b, &mut d) * 1.05)
    }))
    .osso(Osso::Cabeca as u8)
}
