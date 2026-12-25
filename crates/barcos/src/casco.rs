//! O casco de lata que os barcos dividem: duas metades estampadas, soldadas na proa e na popa, com a borda dobrada por
//! cima da emenda.
use crate::estampa::{carimbar, cinta};
use crate::pintura::{NUA, creme, tinta};
use forja::prelude::*;

/// Medidas em u. Linha d'água em y = 0, proa em +Z.
pub struct Casco {
    /// Meio comprimento e meia largura, no convés.
    pub meio: f32,
    pub boca: f32,
    /// Altura da borda no meio do barco, e quanto ela sobe na proa e na popa.
    pub borda: f32,
    pub sobe: [f32; 2],
    /// Expoente dessa subida: com 2 ela começa no meio do barco, com 6 fica só nas pontas.
    pub curva: f32,
    /// Quanto o fundo desce da água, e que parte da largura e do comprimento ele tem.
    pub fundo: f32,
    pub pe: [f32; 2],
    /// Onde ele é mais largo.
    pub bojo: f32,
    /// Os dois expoentes da planta na proa e na popa: quanto o costado segue reto e quão rombuda é a ponta.
    pub proa: [f32; 2],
    pub popa: [f32; 2],
    /// Meia grossura da borda dobrada.
    pub dobra: f32,
}

impl Casco {
    /// Meia largura do convés em `z`.
    pub fn largura(&self, z: f32) -> f32 {
        let (longe, [p, e]) = if z > self.bojo { (self.meio - self.bojo, self.proa) } else { (self.meio + self.bojo, self.popa) };
        self.boca * (1.0 - ((z - self.bojo).abs() / longe).min(1.0).powf(p)).powf(e)
    }
    /// Altura da borda em `z`.
    pub fn altura(&self, z: f32) -> f32 {
        let s = z / self.meio;
        self.borda + self.sobe[usize::from(s < 0.0)] * s.abs().powf(self.curva)
    }
    /// Costado de +X: `u` vai da proa à popa e `h` do fundo à borda, os dois de 0 a 1.
    pub fn costado(&self, u: f32, h: f32) -> Vec3 {
        let (z, c) = (self.meio * (PI * u).cos(), 1.0 - (1.0 - h).powf(2.2));
        vec3(self.largura(z) * mistura(self.pe[0], 1.0, c), mistura(-self.fundo, self.altura(z), h), z * mistura(self.pe[1], 1.0, c))
    }

    /// A metade de +X, pintada em faixas de baixo para cima até a altura de cada uma, com a borda creme e o fio de metal.
    pub fn metade(&self, faixas: &[(f32, Vec3)], nu: usize) -> Malha {
        let faixa = |k: usize| {
            let (de, (ate, cor)) = (if k == 0 { 0.0 } else { faixas[k - 1].0 }, faixas[k]);
            superficie(nu, ((ate - de) * 11.0).ceil() as usize, |u, v| self.costado(u, mistura(de, ate, v))).pintar(Mat::Lata, cor)
        };
        let fundo = superficie(nu, 1, |u, v| self.costado(u, 0.0) * vec3(v, 1.0, 1.0)).pintar(Mat::Lata, faixas[0].1);
        let dobra = |de, ate, nv| self.dobrada(de, ate, nu + 8, nv);
        juntar((0..faixas.len()).map(faixa).chain([fundo, creme(dobra(-100.0, 30.0, 3)), dobra(30.0, 60.0, 1).pintar(Mat::Lata, NUA), creme(dobra(60.0, 215.0, 4))]))
    }
    /// Um arco da borda dobrada de +X, em graus: 0 é o lado de fora, 90 o alto.
    fn dobrada(&self, de: f32, ate: f32, nu: usize, nv: usize) -> Malha {
        superficie(nu, nv, |u, v| {
            let (e, meio) = (1e-3, u.clamp(2e-3, 1.0 - 2e-3));
            let t = self.costado(meio + e, 1.0) - self.costado(meio - e, 1.0);
            // Na ponta as duas metades se encontram: a dobra olha reto para a frente ou para trás.
            let fora = if u <= 0.0 { Vec3::Z } else if u >= 1.0 { Vec3::NEG_Z } else { vec3(-t.z, 0.0, t.x).normalize_or(Vec3::X) };
            let a = mistura(de, ate, v).to_radians();
            self.costado(u, 1.0) + (fora * a.cos() + Vec3::Y * a.sin()) * self.dobra
        })
    }
    /// O convés, `baixo` u abaixo da borda e um pouco abaulado.
    pub fn conves(&self, baixo: f32, nu: usize, nv: usize) -> Malha {
        superficie(nu, nv, |u, v| {
            let (z, x) = (-self.meio * (PI * u).cos(), v * 2.0 - 1.0);
            vec3(self.largura(z) * x, self.altura(z) - baixo + 0.03 * (1.0 - x * x), z)
        })
    }
    /// A emenda das duas metades na proa (`u` = 0) ou na popa (`u` = 1), do fundo à borda.
    pub fn emenda(&self, u: f32) -> Vec<Vec3> {
        (0..=8).map(|k| self.costado(u, 0.06 + 0.88 * k as f32 / 8.0) * vec3(0.0, 1.0, 1.0)).collect()
    }
    /// A vareta de metal que tapa cada uma.
    pub fn quilhas(&self) -> Malha {
        juntar([0.0, 1.0].map(|u| tubo(&self.emenda(u), |_| self.dobra * 0.48, 6, Ponta::Redonda))).pintar(Mat::Lata, NUA)
    }

    /// A marca da luz de bordo na borda, `meia` u para cada lado de `z`: vermelha a bombordo (+X), verde a boreste.
    pub fn luz_de_bordo(&self, m: Malha, s: f32, z: f32, meia: f32) -> Malha {
        let luz = if s > 0.0 { cor::hex(0xD8402E) } else { cor::hex(0x2F8F57) };
        // Só na dobra: o costado sobe por dentro dela até a borda.
        let na_dobra = |v: &Vert| vec2(v.p.x.abs() - self.largura(v.p.z), v.p.y - self.altura(v.p.z)).length() > self.dobra * 0.88 && v.p.y > self.altura(v.p.z) - self.dobra * 1.01;
        let onde = |v: &Vert| if na_dobra(v) { v.p.z } else { 99.0 };
        cinta(m, onde, z - meia, z + meia, |v| if v.cor != NUA { v.cor = luz })
    }
    /// Rebites impressos na faixa creme, `baixo` u abaixo da borda, um a cada `passo`.
    pub fn rebites(&self, m: Malha, baixo: f32, passo: f32) -> Malha {
        let onde = |v: &Vert| vec2((v.p.z + 99.0 * passo).rem_euclid(passo) - passo * 0.5, v.p.y - self.altura(v.p.z) + baixo);
        carimbar(m, 0.030, |v| onde(v).length() - 0.0135, tinta(cor::hex(0xA3957A)))
    }
}
