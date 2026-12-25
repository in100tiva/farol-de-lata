//! As pedras: onde ficam, para onde vão no raio e o que há na frente de um barco.
use crate::rumo;
use forja::ruido::Dado;
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Até onde vai o mar em noite limpa.
pub const MAR: f32 = 30.0;
/// Barco que chega aqui encostou no cais.
pub const CAIS: f32 = 3.2;
/// As pedras começam a esta distância do farol e param a esta distância da beira do mar.
const ANEL: (f32, f32) = (8.0, 7.0);
/// Água livre entre duas pedras: cabe um cargueiro com folga.
const CANAL: f32 = 3.4;

/// Deste raio para cima a pedra é alta e faz sombra no facho.
pub const ALTA: f32 = 1.3;
/// Altura da pedra alta, em u, e de onde sai a luz que varre o mar: a que altura e a que distância do meio do farol. A tela
/// desenha com estes mesmos números: a sombra que se vê é a que vale.
pub const ALTURA: f32 = 2.4;
pub const LUZ: (f32, f32) = (6.0, 2.2);

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Pedra {
    pub p: Vec2,
    pub raio: f32,
    /// Segundos em que os barcos ainda sabem que ela está ali.
    pub acesa: f32,
    /// É o casco de um barco que se perdeu em outra noite.
    pub casco: bool,
    /// Leva uma boia acesa a noite toda.
    pub boia: bool,
    /// A luz já a mostrou neste lugar.
    pub vista: bool,
}
impl Pedra {
    /// Até que distância do farol a sombra dela cobre meio casco (0,5 u). `None` = baixa: a luz passa por cima.
    pub fn sombra(&self) -> Option<f32> {
        (self.raio >= ALTA).then(|| LUZ.1 + (self.p.length() - LUZ.1) * (LUZ.0 - 0.5) / (LUZ.0 - ALTURA))
    }
}

/// Um lugar novo, com canal em volta. Sem lugar, `None`.
pub fn lugar(d: &mut Dado, pedras: &[Pedra], raio: f32, mar: f32) -> Option<Vec2> {
    (0..80).map(|_| rumo(d.f() * 360.0) * d.entre(ANEL.0, mar - ANEL.1)).find(|p| pedras.iter().all(|o| o.p.distance(*p) > o.raio + raio + CANAL))
}

pub fn sortear(d: &mut Dado, quantas: usize, cascos: &[Vec2], mar: f32) -> Vec<Pedra> {
    let mut v: Vec<Pedra> = cascos.iter().map(|p| Pedra { p: *p, raio: 0.8, acesa: 0.0, casco: true, boia: false, vista: false }).collect();
    for _ in 0..quantas {
        let raio = d.entre(0.8, 1.7);
        if let Some(p) = lugar(d, &v, raio, mar) {
            v.push(Pedra { p, raio, acesa: 0.0, casco: false, boia: false, vista: false });
        }
    }
    v
}

/// A primeira pedra que um corpo de raio `r` acha indo de `p` na direção `dir`, e a que distância encosta.
pub fn a_frente(pedras: &[Pedra], p: Vec2, dir: Vec2, r: f32, ate: f32) -> Option<(usize, f32)> {
    let toca = |o: &Pedra| {
        let (d, soma) = (o.p - p, o.raio + r);
        let (longo, lado) = (d.dot(dir), d.perp_dot(dir).abs());
        (longo > 0.0 && lado < soma).then(|| (longo - (soma * soma - lado * lado).sqrt()).max(0.0)).filter(|s| *s < ate)
    };
    pedras.iter().enumerate().filter_map(|(k, o)| toca(o).map(|s| (k, s))).min_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cabe_um_cargueiro_entre_quaisquer_pedras() {
        for s in 0..300 {
            let v = sortear(&mut Dado::novo(s), 10, &[Vec2::new(12.0, 0.0)], MAR);
            assert!(v.len() >= 9, "só couberam {}", v.len());
            for (i, a) in v.iter().enumerate() {
                assert!(a.p.length() - a.raio > CAIS + 2.2, "pedra colada no cais");
                assert!(v[..i].iter().all(|b| a.p.distance(b.p) - a.raio - b.raio >= CANAL - 0.01));
            }
        }
    }

    #[test]
    fn acha_a_pedra_da_frente() {
        let o = |x: f32, z: f32| Pedra { p: Vec2::new(x, z), raio: 1.0, acesa: 0.0, casco: false, boia: false, vista: false };
        let v = [o(0.0, 9.0), o(0.0, 5.0), o(3.0, 2.0)];
        assert_eq!(a_frente(&v, Vec2::ZERO, Vec2::Y, 0.5, 20.0).map(|x| (x.0, (x.1 * 10.0).round())), Some((1, 35.0)));
        assert_eq!(a_frente(&v, Vec2::ZERO, Vec2::Y, 0.5, 3.0), None);
        assert_eq!(a_frente(&v, Vec2::ZERO, -Vec2::Y, 0.5, 20.0), None);
    }
}
