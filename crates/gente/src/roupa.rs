//! Roupa: tudo que se veste por cima do tronco, das mangas e da calça.
use crate::aparencia::{Chapeu, Cima, Tecido};
use crate::bancada::*;
use crate::boneco::Boneco;
use crate::corpo::{Saia, ossos_da_saia, saia};
use forja::esqueleto::Osso;
use forja::prelude::*;

/// O boneco com o pano de base no corpo, pronto para receber o resto.
pub struct Prova<'a> {
    pub b: &'a Boneco,
    pub corpo: Pano,
    /// Pano das mangas e altura do cano da bota.
    pub manga: Tecido,
    pub bota: Tecido,
    pub cano: f32,
}

impl Prova<'_> {
    pub fn vestir(&self) -> Malha {
        let (b, a) = (self.b, &self.b.a);
        let trico = |q: f32, larg: f32| self.cinta(|_| b.tronco_y(q), larg * b.l, 0.21 * b.l).pintar(a.camisa.0, a.camisa.1 * 0.93).trocar_uv();
        self.punhos().com(match a.cima {
            Cima::Nada if a.camisa.0 == Mat::Trico && a.saia == 0.0 => trico(0.90, 0.26).com(trico(-0.01, 0.30)),
            Cima::Nada => trico(0.90, 0.26).com(self.cinto()),
            Cima::Colete => trico(0.90, 0.26).com(self.colete()).com(self.cinto()),
            Cima::Avental => trico(0.90, 0.26).com(self.avental()),
            Cima::Casaco => self.casaco(),
            Cima::Capa => self.capa().com(self.cinto()),
            Cima::Armadura => self.armadura(),
        })
    }

    /// Cinta fechada em volta do corpo, na altura `alt(ângulo)`: barra de suéter, cinto, gola.
    pub fn cinta(&self, alt: impl Fn(f32) -> f32, larg: f32, esp: f32) -> Malha {
        let (p, n): (Vec<Vec3>, Vec<Vec3>) = self.corpo.volta(26, alt).into_iter().unzip();
        let fora = |t: f32, p: Vec3| na_linha(&n, t) * vec3(1.0, 0.5, 1.0) + vec3(p.x, 0.0, p.z).normalize_or(Vec3::Z) * 0.6;
        self.corpo.vestir(fita(&p, fora, |_| (larg, esp), 5, 20))
    }

    /// Punhos das mangas, dobra da calça e beira das botas.
    fn punhos(&self) -> Malha {
        let (b, l) = (self.b, self.b.l);
        juntar([1.0, -1.0].map(|s| {
            let [_, (o_ante, cotovelo), (_, mao)] = b.braco(s);
            let sobe = (cotovelo - mao).normalize();
            let manga = punho(mao - sobe * 0.02 * l, sobe, 0.275 * l, 0.23 * l, 0.07 * l).pintar(self.manga.0, self.manga.1 * 0.9).osso(o_ante);
            let (canela, joelho) = b.perna(s)[1];
            let perna = |y: f32, r: f32, (mat, c): Tecido| punho(vec3(joelho.x, y, 0.0), Vec3::Y, r * l, 0.20 * l, 0.07 * l).pintar(mat, c).osso(canela);
            let beira = perna(self.cano, 0.33, (self.bota.0, self.bota.1 * 1.3));
            let dobra = if b.a.saia == 0.0 && b.a.cima != Cima::Armadura { perna(self.cano + 0.17 * l, 0.34, (b.a.calca.0, b.a.calca.1 * 1.15)) } else { Malha::nova() };
            manga.com(beira).com(dobra)
        }))
    }

    /// Cinto de couro com fivela, logo acima do quadril.
    pub fn cinto(&self) -> Malha {
        let (l, y) = (self.b.l, self.b.tronco_y(0.09));
        let m = self.cinta(|_| y, 0.27 * l, 0.17 * l).pintar(Mat::Couro, COURO);
        let Some((p, n)) = self.corpo.em_volta(0.0, y) else { return m };
        m.com(self.corpo.vestir(pousar(fivela(0.46 * l, 0.38 * l, LATAO), (p + n * 0.09 * l, n))))
    }
    fn botoes(&self, onde: &[(f32, f32)], folga: f32, c: Vec3) -> Malha {
        let (b, r) = (self.b, 0.075 * self.b.l);
        let botao = torno(&[vec2(0.8, -0.4), vec2(1.0, 0.0), vec2(0.88, 0.34), vec2(0.55, 0.22), vec2(0.0, 0.18)].map(|p| p * r), 9, 40.0).girar_x(90.0);
        self.corpo.vestir(juntar(onde.iter().filter_map(|&(g, q)| self.corpo.em_volta(g, b.tronco_y(q))).map(|(p, n)| pousar(botao.clone(), (p + n * folga, n))))).pintar(Mat::Madeira, c)
    }

    /// Colete aberto na frente, com debrum e três botões na camisa.
    fn colete(&self) -> Malha {
        let (b, corpo, l, (mat, c)) = (self.b, &self.corpo, self.b.l, self.b.a.cima_pano);
        let onde = |s: f32, v: f32| (s * (25.0 - 9.0 * v), b.tronco_y(mistura(-0.01, 0.88, v)));
        let mut m = manto(corpo, 14, 6, 0.13 * l, |u, v| (mistura(onde(1.0, v).0, 360.0 - onde(1.0, v).0, u), onde(1.0, v).1)).pintar(mat, c).triplanar();
        for s in [1.0, -1.0] {
            let beira: Vec<Vec3> = (0..=12).map(|i| onde(s, i as f32 / 12.0)).filter_map(|(g, y)| corpo.em_volta(g, y)).map(|(p, n)| p + n * 0.05 * l).collect();
            m.somar(corpo.vestir(fita(&beira, |_, p| p * vec3(1.0, 0.0, 1.0), |_| (0.15 * l, 0.14 * l), 4, 10)).pintar(mat, b.a.contra));
        }
        m.com(self.botoes(&[(0.0, 0.32), (0.0, 0.50), (0.0, 0.68)], 0.01 * l, cor::hex(0x6B4226)))
    }

    /// Avental com peitilho, alças, bolso e laço nas costas. Quem está de calça ganha uma saia só de molde.
    fn avental(&self) -> Malha {
        let (b, corpo, l, (mat, c)) = (self.b, &self.corpo, self.b.l, self.b.a.cima_pano);
        let (topo, quanto) = (b.tronco_y(0.13), b.a.saia.max(0.72));
        let molde = Pano::novo(&saia_do_corpo(b, quanto));
        // Nas mesmas colunas e fileiras da saia: dobrando igual, ela nunca fura o avental.
        let fila = |k: f32| mistura(b.tronco_y(0.16), b.m.perna * (1.0 - quanto), 0.15 * k);
        let painel = manto(&molde, 10, 5, 0.10 * l, |u, v| (100.0 * u - 49.9, fila(5.0 - 4.99 * v))).cor(c);
        let bolso = manto(&molde, 4, 3, 0.16 * l, |u, v| (mistura(9.0, 36.0, u), fila(3.4 - 1.5 * v))).cor(c * 0.75);
        let mut m = painel.com(bolso).cada(|v| (v.ossos, v.peso) = ossos_da_saia(b, v.p));
        m.somar(manto(corpo, 7, 4, 0.09 * l, |u, v| ((2.0 * u - 1.0) * mistura(46.0, 31.0, v), b.tronco_y(mistura(0.11, 0.70, v)))).cor(c));
        for s in [1.0, -1.0] {
            let alca: Vec<Vec3> = [(30.0, 0.68), (40.0, 0.84), (75.0, 0.92), (140.0, 0.90), (165.0, 0.70), (172.0, 0.40), (176.0, 0.13)].iter().filter_map(|&(g, q)| corpo.em_volta(s * g, b.tronco_y(q))).map(|(p, n)| p + n * 0.03 * l).collect();
            m.somar(corpo.vestir(fita(&curva(&alca, 40), |_, p| vec3(p.x, 0.7 * l * degrau(b.tronco_y(0.8), b.tronco_y(0.95), p.y), p.z), |_| (0.20 * l, 0.10 * l), 4, 14)).cor(c));
        }
        m.somar(self.cinta(|_| topo, 0.22 * l, 0.15 * l).cor(c * 0.88));
        if let Some((p, n)) = corpo.em_volta(180.0, topo) {
            let pontas = [(1.0, 0.55, 0.16), (-1.0, 0.55, 0.16), (1.0, 0.30, -0.75), (-1.0, 0.24, -0.62)].map(|(s, x, y): (f32, f32, f32)| {
                let fim = vec3(s * x, y, 0.06) * l;
                mecha(&[Vec3::ZERO, fim * 0.55 + vec3(0.0, 0.06, 0.05) * l, fim], |_| Vec3::Z, 0.26 * l, 0.10 * l, 6, 5)
            });
            m.somar(corpo.vestir(pousar(juntar(pontas).com(esfera(0.09 * l, 2)), (p + n * 0.10 * l, n))).cor(c * 0.88));
        }
        m.mat(mat).triplanar()
    }

    /// Casaco comprido, usado aberto: no meio aparece a camisa.
    fn casaco(&self) -> Malha {
        let (b, corpo, l, (mat, c)) = (self.b, &self.corpo, self.b.l, self.b.a.cima_pano);
        let abre = |v: f32| 22.0 - 9.0 * (PI * v).sin();
        let mut m = manto(corpo, 16, 6, 0.09 * l, |u, v| (mistura(abre(v), 360.0 - abre(v), u), b.tronco_y(mistura(0.10, 0.90, v)))).cor(c);
        m.somar(saia(b, &Saia { topo: b.tronco_y(0.16), barra: b.m.perna * 0.52, roda: 0.10, folga: 0.10 * l, abre: 20.0 }, (mat, c), c));
        for s in [1.0, -1.0] {
            let lapela = |u: f32, v: f32| (s * mistura(abre(0.5 + 0.5 * v), 18.0 + 34.0 * v, if s > 0.0 { u } else { 1.0 - u }), b.tronco_y(mistura(0.48, 0.90, v)));
            m.somar(manto(corpo, 3, 5, 0.16 * l, lapela).cor(c * 0.78));
        }
        m.somar(self.cinta(|_| b.tronco_y(0.91), 0.30 * l, 0.28 * l).cor(c * 0.78));
        m.mat(mat).triplanar().com(self.botoes(&[(22.0, 0.16), (20.0, 0.29), (20.0, 0.42)], 0.10 * l, LATAO))
    }

    /// Capa dos ombros à canela, com broche. Balança inteira no osso `Solto`. Com capuz, a gola para no lado do
    /// pescoço: a murça dele tapa o resto.
    fn capa(&self) -> Malha {
        let (b, l, (mat, c)) = (self.b, self.b.l, self.b.a.cima_pano);
        let (gola, ombro, barra) = (b.tronco_y(0.99), b.em(Osso::BracoE).y + 0.36 * l, b.m.perna * 0.24);
        let (giro, capuz) = (b.dado(15).f() * TAU, b.a.chapeu == Chapeu::Capuz);
        let f = |u: f32, v: f32| {
            let (cobre, cai) = (degrau(0.0, 0.22, v), ((v - 0.16) / 0.84).max(0.0));
            let az = 180.0 + mistura(if capuz { 90.0 } else { 142.0 }, 82.0, degrau(0.0, 0.34, v)) * (1.0 - 2.0 * u);
            let r = (mistura(0.50, 1.24, cobre) + 0.42 * cai) * l * (1.0 + 0.075 * cai.sqrt() * (az.to_radians() * 9.0 + giro).sin());
            let (p, y) = (rumo(az) * vec3(r, 0.0, r * 0.88), mistura(gola, ombro, cobre) - (ombro - barra) * cai);
            // Por cima da saia, por mais rodada que ela seja.
            let corpo = self.corpo.em_volta(az, y).map_or(0.0, |t| vec2(t.0.x, t.0.z).length());
            p * ((corpo + 0.09 * l) / p.length()).max(1.0) + Vec3::Y * y
        };
        let pano = pender(30, 9, 7, 0.07 * l, f).normais(80.0).pintar(mat, c).triplanar().cada(|v| {
            let t = degrau(b.tronco_y(0.80), b.tronco_y(0.30), v.p.y);
            (v.ossos, v.peso) = if t > 0.5 { ([Osso::Solto as u8, Osso::Peito as u8], 1.0 - t) } else { ([Osso::Peito as u8, Osso::Solto as u8], t) };
        });
        if capuz {
            return pano;
        }
        let cordao: Vec<Vec3> = [-70.0f32, -35.0, 0.0, 35.0, 70.0].iter().filter_map(|g| self.corpo.em_volta(*g, b.tronco_y(0.87 + 0.001 * g.abs()))).map(|(p, n)| p + n * 0.04 * l).collect();
        let broche = elipsoide(0.17 * l, 0.17 * l, 0.08 * l, 4).mover_v(cordao[2]);
        pano.com(self.corpo.vestir(tubo(&curva(&cordao, 9), |_| 0.035 * l, 5, Ponta::Aberta).com(broche)).pintar(Mat::Metal, LATAO))
    }
}

/// A saia da ficha, com `quanto` de comprimento (1 = chão).
pub fn saia_do_corpo(b: &Boneco, quanto: f32) -> Malha {
    saia(b, &Saia { topo: b.tronco_y(0.16), barra: (b.m.perna * (1.0 - quanto)).max(0.012), roda: 0.25, folga: 0.02 * b.l, abre: 0.0 }, b.a.calca, b.a.contra)
}

/// Rolo na ponta de um tubo de pano: `p` é o começo, `eixo` aponta para o lado do corpo.
pub fn punho(p: Vec3, eixo: Vec3, r: f32, alto: f32, gordo: f32) -> Malha {
    let perfil = [vec2(r * 0.88, 0.0), vec2(r + gordo, alto * 0.14), vec2(r + gordo * 0.9, alto * 0.82), vec2(r * 0.92, alto)];
    torno(&perfil, 10, 100.0).girar(Quat::from_rotation_arc(Vec3::Y, eixo)).mover_v(p)
}
