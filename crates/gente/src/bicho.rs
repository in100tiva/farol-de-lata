//! Bicho de quatro patas no mesmo esqueleto da gente: tronco deitado, braços como patas da frente, `Queixo` na
//! queixada e `Solto` no rabo. Os gestos são os mesmos; quem percebe que é bicho é a pose de repouso.
use crate::bancada::*;
use crate::boneco::par;
use crate::rosto::{olhos, palpebras};
use forja::esqueleto::{Medidas, Osso, PAI, Repouso, prender};
use forja::prelude::*;

/// A grossura sai das medidas: `ombro` alarga, `tronco` alonga, `pe` engrossa a pata, `olho` aumenta a cabeça.
#[derive(Clone, Copy, Debug)]
pub struct Bicho {
    pub medidas: Medidas,
    /// Pelo do lombo, pelo da barriga e do focinho, e a íris.
    pub pelo: Vec3,
    pub ventre: Vec3,
    pub iris: Vec3,
    pub semente: u64,
}

pub const LOBO: Bicho = Bicho {
    medidas: Medidas { de_quatro: true, perna: 0.44, tronco: 0.56, cabeca: 0.26, ombro: 0.09, quadril: 0.08, braco: 0.36, pe: 0.09, topo: vec3(0.0, -0.02, -0.20), solto: vec3(0.0, 0.03, -0.06), olho: vec3(0.05, 0.19, 0.22) },
    pelo: cor::hex(0x6B6E76),
    ventre: cor::hex(0xD6CDBC),
    iris: cor::hex(0xE3A92E),
    semente: 1,
};

/// Os ossos e as réguas em relação ao lobo: corpo (lado, altura, comprimento), cabeça e pata.
struct Regua {
    r: Repouso,
    e: Vec3,
    c: f32,
    k: f32,
}

impl Regua {
    fn em(&self, o: Osso, x: f32, y: f32, z: f32) -> Vec3 {
        self.r[o as usize] + vec3(x, y, z) * self.e
    }
    fn testa(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.r[Osso::Cabeca as usize] + vec3(x, y, z) * self.c
    }
}

impl Bicho {
    /// Bicho inteiro, preso ao esqueleto e com a sombra assada.
    pub fn malha(&self) -> Malha {
        let m = &self.medidas;
        let g = Regua { r: m.repouso(), e: vec3(m.ombro / 0.09, 0.5 * (m.ombro / 0.09 + m.tronco / 0.56), m.tronco / 0.56), c: m.olho.z / 0.22, k: m.pe / 0.09 };
        let couro = juntar([self.tronco(&g), self.pata(&g, 1.0, false), self.pata(&g, -1.0, false), self.pata(&g, 1.0, true), self.pata(&g, -1.0, true), self.cabeca(&g), self.queixada(&g)]);
        // Lombo escuro, flanco médio e barriga clara, como quase todo bicho.
        let couro = couro.cada(|v| {
            if v.mat == Mat::Feltro {
                v.cor *= self.ventre.lerp(self.pelo, degrau(-0.75, -0.05, v.n.y)).lerp(self.pelo * 0.62, degrau(0.45, 0.95, v.n.y));
            }
        });
        let olho = 0.0215 * g.c;
        assar(juntar([couro, self.pelagem(&g), olhos(&g.r, olho, self.iris, self.iris * 0.8), palpebras(&g.r, olho, 28.0, (Mat::Feltro, self.pelo * 0.4))]))
    }

    fn barro(&self, g: &Regua, parte: u32) -> Barro {
        let mut b = Barro::novo();
        b.articular(&PAI).amassar(0.005 * g.e.y, 11.0 / g.e.y, self.semente as u32 * 97 + parte);
        b
    }

    fn tronco(&self, g: &Regua) -> Malha {
        let e = g.e;
        let mut b = self.barro(g, 1);
        b.elipsoide(g.em(Osso::Quadril, 0.0, -0.015, 0.015), vec3(0.098, 0.115, 0.155) * e).osso(Osso::Quadril as u8);
        b.elipsoide(g.em(Osso::Barriga, 0.0, -0.010, 0.025), vec3(0.092, 0.104, 0.17) * e).fundir(0.07 * e.y).osso(Osso::Barriga as u8);
        b.elipsoide(g.em(Osso::Peito, 0.0, -0.030, 0.035), vec3(0.108, 0.152, 0.18) * e).fundir(0.08 * e.y).osso(Osso::Peito as u8);
        b.toco(g.em(Osso::Peito, 0.0, 0.010, 0.09), g.em(Osso::Cabeca, 0.0, 0.03, 0.015), 0.112 * e.y, 0.088 * e.y).fundir(0.07 * e.y);
        lapidar(&b, 0.024 * e.y, 900).mat(Mat::Feltro)
    }

    /// Uma pata inteira, com três unhas. A da frente desce da omoplata; a de trás tem coxa larga e jarrete.
    fn pata(&self, g: &Regua, s: f32, atras: bool) -> Malha {
        use Osso::*;
        let (e, k) = (g.e, g.k);
        let ([alto, meio, pe], gordo, centro, desce, raio) = if atras {
            ([par(s, CoxaE, CoxaD), par(s, CanelaE, CanelaD), par(s, PeE, PeD)], vec3(0.056, 0.122, 0.098), g.em(par(s, CoxaE, CoxaD), -s * 0.008, -0.055, 0.020), vec3(0.0, -0.10, 0.03), 0.044)
        } else {
            ([par(s, BracoE, BracoD), par(s, AntebracoE, AntebracoD), par(s, MaoE, MaoD)], vec3(0.052, 0.098, 0.078), g.em(par(s, BracoE, BracoD), -s * 0.012, -0.015, -0.015), vec3(0.0, -0.05, -0.01), 0.040)
        };
        let (joelho, p) = (g.r[meio as usize], g.r[pe as usize]);
        let chao = vec3(p.x, 0.0, p.z);
        let mut b = self.barro(g, 2 + u32::from(atras));
        b.elipsoide(centro, gordo * e).osso(alto as u8);
        b.toco(g.r[alto as usize] + desce * e, joelho, 0.057 * e.y, raio * e.y).fundir(0.035 * e.y);
        b.toco(joelho, p, raio * e.y, 0.027 * k).fundir(0.03 * e.y).osso(meio as u8);
        b.toco(p, chao + vec3(0.0, 0.034, 0.014) * k, 0.027 * k, 0.029 * k).fundir(0.02 * k).osso(pe as u8);
        b.elipsoide(chao + vec3(0.0, 0.026, 0.040) * k, vec3(0.038, 0.029, 0.050) * k).fundir(0.02 * k);
        b.caixa(chao - Vec3::Y * 0.2 * k, Vec3::splat(0.2 * k), 0.002).fundir(0.008 * k).cavar();
        let unhas = juntar([-0.022, 0.0, 0.022].map(|x: f32| {
            let u = chao + vec3(x, 0.018, 0.078 - 12.0 * x * x) * k;
            tubo(&[u, u + vec3(0.0, 0.002, 0.014) * k, u + vec3(0.0, -0.014, 0.024) * k], |t| 0.0075 * k * (1.0 - 0.95 * t), 5, Ponta::Aberta)
        }));
        lapidar(&b, 0.017 * e.y, 330).mat(Mat::Feltro).com(unhas.pintar(Mat::Louca, cor::hex(0x2A2522)).osso(pe as u8))
    }

    /// Crânio com focinho, orelhas em pé, bochecha clara e as presas de cima.
    fn cabeca(&self, g: &Regua) -> Malha {
        let c = g.c;
        let mut b = self.barro(g, 4);
        b.toco(g.testa(0.0, 0.0, 0.0), g.testa(0.0, 0.15, 0.075), 0.088 * c, 0.076 * c).osso(Osso::Cabeca as u8);
        b.elipsoide(g.testa(0.0, 0.180, 0.110), vec3(0.086, 0.078, 0.098) * c).fundir(0.05 * c);
        b.toco(g.testa(0.0, 0.158, 0.18), g.testa(0.0, 0.148, 0.335), 0.054 * c, 0.031 * c).fundir(0.045 * c);
        for s in [1.0, -1.0] {
            b.elipsoide(g.testa(s * 0.054, 0.140, 0.100), vec3(0.042, 0.052, 0.062) * c).fundir(0.03 * c).cor(Vec3::splat(1.25));
            b.toco(g.testa(s * 0.030, 0.222, 0.185), g.testa(s * 0.066, 0.214, 0.150), 0.017 * c, 0.017 * c).fundir(0.025 * c).cor(Vec3::ONE);
            b.esfera(g.r[par(s, Osso::PalpebraE, Osso::PalpebraD) as usize] + vec3(s * 0.006, 0.0, 0.010) * c, 0.030 * c).fundir(0.012 * c).cavar();
            // Orelha: gota chata com a concha escavada na frente.
            let (q, onde) = (Quat::from_rotation_z(-s * 0.24) * Quat::from_rotation_y(s * 0.35), g.testa(s * 0.056, 0.262, 0.070));
            let gota = move |p: Vec3| {
                let p = q.inverse() * p / c;
                let larg = 0.036 * ((0.070 - p.y) / 0.115).clamp(0.02, 1.0);
                (vec3(p.x / larg, (p.y - 0.006) / 0.068, p.z / 0.016).length() - 1.0) * 0.014 * c
            };
            b.livre(onde, 0.09 * c, gota).fundir(0.02 * c);
            b.elipsoide(onde + q * vec3(0.0, 0.0, 0.020) * c, vec3(0.020, 0.044, 0.014) * c).girar(q).fundir(0.008 * c).cavar();
        }
        // Céu da boca escuro, para quando a queixada abre.
        let m = lapidar_tinto(&b, 0.0135 * c, 1500, |p| (p.y < g.testa(0.0, 0.126, 0.0).y && p.z > g.testa(0.0, 0.0, 0.20).z).then_some(cor::hex(0x3A1512)));
        let nariz = elipsoide(0.021 * c, 0.016 * c, 0.017 * c, 3).mover_v(g.testa(0.0, 0.158, 0.362)).pintar(Mat::Louca, cor::hex(0x17130F));
        m.mat(Mat::Feltro).com(nariz).com(self.dentes(g, 0.125, -0.030)).osso(Osso::Cabeca as u8)
    }

    /// Queixada com língua e presas, no osso `Queixo`: girar em X abre.
    fn queixada(&self, g: &Regua) -> Malha {
        let c = g.c;
        let mut b = Barro::novo();
        b.toco(g.testa(0.0, 0.112, 0.165), g.testa(0.0, 0.104, 0.312), 0.034 * c, 0.021 * c).cor(self.ventre * 1.4);
        let lingua = elipsoide(0.018 * c, 0.007 * c, 0.062 * c, 3).mover_v(g.testa(0.0, 0.130, 0.262)).pintar(Mat::Pele, cor::hex(0xB8564C));
        lapidar(&b, 0.012 * c, 190).mat(Mat::Feltro).com(lingua).com(self.dentes(g, 0.120, 0.026)).osso(Osso::Queixo as u8)
    }
    /// Duas presas e dois molares, crescendo `alto` a partir da altura `y`.
    fn dentes(&self, g: &Regua, y: f32, alto: f32) -> Malha {
        let um = |(x, z, k): (f32, f32, f32)| tubo(&[g.testa(x, y, z), g.testa(x * 0.96, y + alto * k, z + 0.004)], |t| 0.0065 * g.c * (1.0 - 0.9 * t), 5, Ponta::Aberta);
        juntar([(0.021, 0.317, 1.0), (-0.021, 0.317, 1.0), (0.027, 0.280, 0.55), (-0.027, 0.280, 0.55)].map(um)).pintar(Mat::Louca, cor::hex(0xEDE4CC))
    }

    /// Mechas: gola em volta do pescoço, crista no lombo, tufos nas juntas e o rabo.
    fn pelagem(&self, g: &Regua) -> Malha {
        let (e, c, mut d) = (g.e, g.c, Dado::novo(self.semente));
        let peito = g.r[Osso::Peito as usize];
        let mut tufo = |nasce: Vec3, dir: Vec3, comp: f32, larg: f32, cor: Vec3, osso: Osso| {
            let (dir, fora) = ((dir + d.vec3(0.10)).normalize(), nasce - vec3(0.0, nasce.y.min(peito.y), nasce.z - 0.05 * e.z));
            let comp = comp * d.entre(0.88, 1.12);
            let pts = [nasce - dir * comp * 0.16, nasce + dir * comp * 0.45 + fora.normalize_or(Vec3::Y) * comp * 0.13, nasce + dir * comp];
            mecha(&pts, |_| fora, larg, larg * 0.42, 5, 5).cor(cor::variar(cor, &mut d, 0.10)).osso(osso as u8)
        };
        let mut m = Malha::nova();
        // Gola: três voltas, a da frente já na cabeça, para o pescoço virar sem rasgar.
        for (raio, y, z, comp, n, osso) in [(0.110, 0.000, 0.015, 0.17, 15, Osso::Peito), (0.096, 0.045, 0.035, 0.15, 13, Osso::Peito), (0.086, 0.090, 0.055, 0.13, 11, Osso::Cabeca)] {
            for k in 0..n {
                let (s, co) = (TAU * (k as f32 + 0.5) / n as f32).sin_cos();
                let cor = self.ventre.lerp(self.pelo, degrau(-0.6, 0.3, co)).lerp(self.pelo * 0.62, degrau(0.6, 1.0, co));
                let dir = vec3(s * 0.35, -0.42 + 0.30 * co, -0.85 + 0.45 * co.min(0.0).abs());
                m.somar(tufo(g.testa(0.0, y, z) + vec3(s * raio * e.x, co * raio * e.y, -co * 0.045 * e.z), dir, comp * e.y, 0.062 * e.y, cor, osso));
            }
        }
        for (o, y, z) in [(Osso::Peito, 0.103, 0.02), (Osso::Peito, 0.100, -0.10), (Osso::Barriga, 0.080, 0.0), (Osso::Barriga, 0.080, -0.11), (Osso::Quadril, 0.086, 0.03)] {
            m.somar(tufo(g.em(o, 0.0, y, z), vec3(0.0, -0.10, -1.0), 0.15 * e.z, 0.075 * e.y, self.pelo * 0.55, o));
        }
        for s in [1.0, -1.0] {
            // Sobrancelha caída para o focinho: é o que faz cara de fera.
            let cenho = [(0.018, 0.203, 0.212), (0.050, 0.229, 0.200), (0.086, 0.232, 0.150)].map(|(x, y, z)| g.testa(s * x, y, z));
            m.somar(mecha(&cenho, |_| vec3(s * 0.4, 0.5, 1.0), 0.030 * c, 0.024 * c, 5, 5).cor(self.pelo * 0.4).osso(par(s, Osso::SobrancelhaE, Osso::SobrancelhaD) as u8));
            m.somar(tufo(g.em(par(s, Osso::AntebracoE, Osso::AntebracoD), 0.0, 0.03, -0.035), vec3(0.0, -0.7, -0.7), 0.09 * e.y, 0.055 * e.y, self.pelo, par(s, Osso::BracoE, Osso::BracoD)));
            m.somar(tufo(g.em(par(s, Osso::CoxaE, Osso::CoxaD), s * 0.01, -0.09, -0.065), vec3(0.0, -0.9, -0.45), 0.13 * e.y, 0.075 * e.y, self.pelo * 0.9, par(s, Osso::CoxaE, Osso::CoxaD)));
            m.somar(tufo(g.testa(s * 0.080, 0.135, 0.085), vec3(s * 0.45, -0.55, -0.70), 0.085 * c, 0.060 * c, self.ventre, Osso::Cabeca));
        }
        // Rabo peludo: caroço e seis mechas em volta, tudo no `Solto`.
        let fila = [(0.02, 0.05), (-0.045, -0.055), (-0.145, -0.125), (-0.255, -0.150)].map(|(y, z)| g.em(Osso::Solto, 0.0, y, z));
        let rabo = curva(&fila, 12);
        m.somar(tubo(&rabo, |t| e.y * (0.030 + 0.034 * (PI * t.powf(0.8)).sin()), 8, Ponta::Redonda).pintar(Mat::Barba, self.pelo * 0.7).osso(Osso::Solto as u8));
        for (t, lado) in [(0.25, vec3(0.8, 0.3, -0.4)), (0.25, vec3(-0.8, 0.3, -0.4)), (0.45, vec3(0.7, -0.4, 0.4)), (0.45, vec3(-0.7, -0.4, 0.4)), (0.55, vec3(0.0, 0.2, -1.0))] {
            m.somar(tufo(na_linha(&rabo, t) + lado * 0.035 * e.y, fila[3] - fila[1], 0.19 * e.y, 0.080 * e.y, self.pelo * 0.8, Osso::Solto));
        }
        m.somar(tufo(na_linha(&rabo, 0.80), fila[3] - fila[2], 0.13 * e.y, 0.080 * e.y, self.ventre, Osso::Solto));
        // Topete que desce da nuca na corrente do topo.
        let topete = |x: f32| mecha(&[g.testa(x * 0.05, 0.240, 0.115), g.testa(x * 0.07, 0.250, 0.03), g.testa(x * 0.08, 0.180, -0.08)], |p| p - g.testa(0.0, 0.10, 0.06), 0.070 * c, 0.034 * c, 5, 6);
        m.com(prender(juntar([-0.5, 0.5, 0.0].map(topete)).cor(self.pelo * 0.55), &g.r, &[Osso::Topo1, Osso::Topo2, Osso::Topo3], 0.05 * c))
    }
}
