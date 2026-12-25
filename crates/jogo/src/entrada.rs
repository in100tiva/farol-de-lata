//! O que mouse e teclado fizeram, e o que isso quer dizer no mar: apontar a luz e dar manivela.
use glam::{Vec2, Vec3, Vec3Swizzles};
use motor::Camera;
use simula::Mundo;

#[derive(Clone, Copy, Default, Debug)]
pub struct Botao {
    pub apertou: bool,
    pub segura: bool,
    pub soltou: bool,
}

/// Um quadro de mouse. Posições em pixels.
#[derive(Clone, Copy, Default, Debug)]
pub struct Entrada {
    pub px: Vec2,
    pub tela: Vec2,
    pub esq: Botao,
    pub dir: Botao,
    pub roda: f32,
}

/// Onde o raio fura um plano na altura `y`.
fn no_plano(o: Vec3, d: Vec3, y: f32) -> Vec3 {
    // Raio quase deitado não vai parar no infinito.
    o + d * ((y - o.y) / d.y.min(-0.04)).clamp(0.0, 200.0)
}

/// A mão do jogador no mundo.
#[derive(Default)]
pub struct Mao {
    px: Vec2,
    /// Segundos em que ela ainda conta como mexendo.
    mexeu: f32,
}

impl Mao {
    /// A luz aponta para o lugar do mar debaixo do mouse. Com a lâmpada apagada, mexer o mouse ou segurar um botão
    /// roda a manivela.
    pub fn passar(&mut self, e: &Entrada, cam: &Camera, m: &mut Mundo, dt: f32) {
        let (o, d) = cam.raio(e.px / e.tela, e.tela.x / e.tela.y);
        m.mirar(no_plano(o, d, 0.0).xz());
        // Mouse comum avisa 125 vezes por segundo; em tela mais rápida sobra quadro sem aviso, com a mão ainda andando.
        self.mexeu = if e.px != std::mem::replace(&mut self.px, e.px) { 0.1 } else { self.mexeu - dt };
        if e.esq.segura || e.dir.segura || self.mexeu > 0.0 {
            m.rodar_manivela(dt);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::camera::{Orbita, VISTA};
    use glam::vec2;
    use simula::Partida;

    #[test]
    fn a_luz_vai_para_o_lugar_debaixo_do_mouse() {
        let (cam, mut m, mut mao) = (Orbita::nova(VISTA).camera(0.0), Mundo::novo(Partida::default()), Mao::default());
        for p in [vec2(0.0, 20.0), vec2(20.0, 0.0), vec2(0.0, -20.0), vec2(-14.0, 14.0)] {
            let tela = vec2(1600.0, 900.0);
            let px = cam.na_tela(Vec3::new(p.x, 0.0, p.y), tela.x / tela.y).unwrap().0 * tela;
            mao.passar(&Entrada { px, tela, ..Default::default() }, &cam, &mut m, 0.016);
            assert!(simula::volta(m.quer - simula::graus(p)).abs() < 0.1, "apontou {} para {p}", m.quer);
        }
    }

    /// Mão parada não acende a lâmpada. Mexendo sem parar são os 4 s da regra, em qualquer tela.
    #[test]
    fn a_manivela_leva_o_mesmo_tempo_em_qualquer_tela() {
        let cam = Orbita::nova(VISTA).camera(0.0);
        let roda = |tela: f32, mouse: f32| {
            let (mut m, mut mao, mut e) = (Mundo::novo(Partida::default()), Mao::default(), Entrada { tela: vec2(1600.0, 900.0), ..Default::default() });
            m.manivela = simula::mundo::MANIVELA;
            for k in 0..(20.0 * tela) as u32 {
                // O mouse só diz onde está de vez em quando.
                e.px.x = (k as f32 / tela * mouse).floor() * 3.0;
                mao.passar(&e, &cam, &mut m, 1.0 / tela);
                if m.acesa() {
                    return k as f32 / tela;
                }
            }
            f32::MAX
        };
        for tela in [30.0, 60.0, 144.0, 240.0, 360.0] {
            let t = roda(tela, 125.0);
            assert!((t - simula::mundo::MANIVELA).abs() < 0.1, "a {tela} quadros por segundo levou {t} s");
        }
        assert_eq!(roda(60.0, 0.0), f32::MAX, "a mão parada acendeu a lâmpada");
    }
}
