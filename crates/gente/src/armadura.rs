//! Armadura de placas por cima da cota de anéis. Cada placa é rígida e mora num osso só: elas deslizam umas
//! sobre as outras e nenhuma entorta quando o corpo dobra.
use crate::aparencia::Tecido;
use crate::bancada::*;
use crate::boneco::Boneco;
use crate::corpo::{Saia, ossos_da_saia, saia};
use crate::roupa::{Prova, punho};
use forja::esqueleto::{Osso, PAI};
use forja::prelude::*;

pub const ACO: Vec3 = cor::hex(0xAEB5BC);
/// Tricô cinza-escuro lê como cota de anéis.
pub const COTA: Tecido = (Mat::Trico, cor::hex(0x53585F));

/// Concha de metal com a beira virada: ombreira, cotoveleira, joelheira. O polo aponta para `eixo`.
fn concha(p: Vec3, eixo: Vec3, r: f32, funda: f32) -> Malha {
    let mut perfil = vec![vec2(0.86, -0.02), vec2(1.06, -0.05), vec2(1.07, 0.03), vec2(0.99, 0.10)];
    perfil.extend([72.0f32, 50.0, 26.0, 0.0].map(|g| vec2(g.to_radians().sin(), g.to_radians().cos() * funda)));
    torno(&perfil, 12, 60.0).escalar_t(r).apontar_y(eixo).mover_v(p).pintar(Mat::Metal, ACO)
}

/// A couraça sozinha: é o corpo em que o resto se apoia.
pub fn couraca(b: &Boneco) -> Malha {
    let l = b.l;
    let mut c = Barro::novo();
    c.articular(&PAI);
    c.elipsoide(vec3(0.0, b.tronco_y(0.62), 0.03 * l), b.peito + vec3(0.13, 0.06, 0.15) * l).cor(ACO).osso(Osso::Peito as u8);
    c.elipsoide(vec3(0.0, b.tronco_y(0.32), 0.02 * l), b.barriga * vec3(1.0, 0.75, 1.0) + 0.10 * l).fundir(0.10 * l).osso(Osso::Barriga as u8);
    // Quilha no meio do peito.
    c.toco(vec3(0.0, b.tronco_y(0.80), b.peito.z), vec3(0.0, b.tronco_y(0.34), b.peito.z + 0.14 * l), 0.04 * l, 0.07 * l).fundir(0.24 * l).osso(Osso::Peito as u8);
    c.esfera(vec3(0.0, b.tronco_y(1.02), 0.0), 0.66 * l).fundir(0.03 * l).cavar();
    for s in [1.0, -1.0] {
        c.elipsoide(b.braco(s)[0].1 + Vec3::X * s * 0.10 * l, vec3(0.36, 0.52, 0.56) * l).fundir(0.03 * l).cavar();
    }
    c.caixa(vec3(0.0, b.tronco_y(0.17) - l, 0.0), vec3(3.0, 1.0, 3.0) * l, 0.02 * l).fundir(0.03 * l).cavar();
    lapidar(&c, 0.085 * l, 750).mat(Mat::Metal)
}

impl Prova<'_> {
    /// Tudo que vai por cima da couraça: saiote de cota, tabardo com emblema, cinto e as placas dos membros.
    pub fn armadura(&self) -> Malha {
        let (b, l, (pano, cor)) = (self.b, self.b.l, self.b.a.cima_pano);
        let (joelho, topo) = (b.em(Osso::CanelaE).y, b.tronco_y(0.11));
        let mut m = saia(b, &Saia { topo, barra: mistura(joelho, topo, 0.30), roda: 0.22, folga: 0.05 * l, abre: 0.0 }, COTA, COTA.1);
        // Tabardo: no peito assenta na couraça; do cinto para baixo cai solto, na frente e atrás.
        m.somar(manto(&self.corpo, 6, 6, 0.06 * l, |u, v| ((2.0 * u - 1.0) * mistura(27.0, 33.0, v), mistura(topo, b.tronco_y(0.80), v))).pintar(pano, cor).triplanar());
        for lado in [0.0, 180.0] {
            let cai = |u: f32, v: f32| {
                let onda = 1.0 + 0.05 * v * (u * 9.0 + lado).sin();
                rumo(lado + (1.0 - 2.0 * u) * 34.0) * vec3(b.bacia.x * 1.1, 0.0, b.bacia.z + 0.26 * l + 0.30 * l * v) * onda + Vec3::Y * mistura(topo, joelho - 0.10 * b.m.perna, v)
            };
            m.somar(pender(8, 6, 6, 0.05 * l, cai).normais(80.0).pintar(pano, cor).triplanar().cada(|v| (v.ossos, v.peso) = ossos_da_saia(b, v.p)));
        }
        let losango = |u: f32, v: f32| ((u - v) * 21.0, b.tronco_y(0.55) + (u + v - 1.0) * 0.34 * l);
        m.somar(manto(&Pano::novo(&m), 5, 5, 0.035 * l, losango).pintar(Mat::Feltro, b.a.contra).osso(Osso::Peito as u8));
        m.somar(self.cinto());
        m.somar(self.cinta(|g| b.tronco_y(0.88) - 0.13 * l * g.to_radians().cos().max(0.0), 0.10 * l, 0.12 * l).pintar(Mat::Metal, LATAO));
        for s in [1.0, -1.0] {
            let ([(o_braco, ombro), (o_ante, cotovelo), (_, mao)], [_, (o_canela, joelho), (_, pe)]) = (b.braco(s), b.perna(s));
            let desce = (cotovelo - ombro).normalize();
            // Ombreira de três lâminas: a de cima cobre a beira da de baixo.
            let laminas = [(0.52, 0.44, 0.7), (0.30, 0.51, 0.8), (0.02, 0.62, 0.85)].map(|(t, r, f)| concha(ombro + desce * t * l, vec3(s * 0.62, 0.78 - 0.5 * t, 0.0), r * l, f));
            m.somar(juntar(laminas).osso(o_braco));
            let braco = punho(mao, -desce, 0.31 * l, 0.72 * mao.distance(cotovelo), 0.05 * l).com(punho(mao + desce * 0.10 * l, -desce, 0.30 * l, 0.50 * l, 0.13 * l));
            m.somar(braco.pintar(Mat::Metal, ACO).com(concha(cotovelo, vec3(s * 0.6, 0.0, -0.8), 0.37 * l, 0.8)).osso(o_ante));
            let greva = punho(vec3(joelho.x, pe.y + 0.35 * l, 0.0), Vec3::Y, 0.37 * l, 0.78 * (joelho.y - pe.y), 0.06 * l).pintar(Mat::Metal, ACO);
            m.somar(greva.com(concha(joelho + Vec3::Z * 0.10 * l, vec3(0.0, 0.18, 1.0), 0.40 * l, 0.85)).osso(o_canela));
        }
        m
    }
}
