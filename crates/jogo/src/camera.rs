//! A câmera: parada no alto, de lente fechada, com o alcance do facho inteiro na tela. Escorrega um pouco para o lado
//! em que a luz está, e todo movimento chega macio.
use glam::{Vec2, Vec3, vec2, vec3};
use motor::Camera;
use simula::rumo;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Olhar {
    /// Lugar do mar no meio da tela.
    pub alvo: Vec2,
    pub dist: f32,
    pub giro: f32,
    /// Graus de inclinação; 90 seria a pino.
    pub inclina: f32,
}
/// A vista do jogo. O alvo fica à frente do farol porque a lente mostra mais fundo do que frente.
pub const VISTA: Olhar = Olhar { alvo: vec2(0.0, 5.4), dist: 88.0, giro: 0.0, inclina: 50.0 };
/// Até onde ela escorrega para o lado do facho, em u: perto de 4% da tela.
const ESCORREGA: f32 = 2.2;
/// Abertura da lente em graus, na vertical, e o formato de tela mais estreito em que ela basta.
const LENTE: f32 = 28.0;
const ESTREITA: f32 = 1.6;

pub struct Orbita {
    pub agora: Olhar,
    pub quer: Olhar,
    /// Largura sobre altura da tela.
    pub aspecto: f32,
    tremor: f32,
}

impl Orbita {
    pub fn nova(o: Olhar) -> Orbita {
        Orbita { agora: o, quer: o, aspecto: 16.0 / 9.0, tremor: 0.0 }
    }
    /// Corte: a câmera já aparece lá.
    pub fn pular(&mut self, o: Olhar) {
        (self.agora, self.quer) = (o, o);
    }
    /// Escorrega para o lado em que a luz aponta.
    pub fn seguir(&mut self, giro: f32) {
        self.quer.alvo = VISTA.alvo + rumo(giro) * ESCORREGA;
    }
    /// Pancada: a tela treme e para.
    pub fn bater(&mut self, forca: f32) {
        self.tremor = self.tremor.max(forca);
    }
    pub fn passar(&mut self, dt: f32) {
        // Devagar: o facho corre o mar todo em um segundo, e a tela não pode correr junto.
        let k = 1.0 - (-dt * 1.8).exp();
        let (a, q) = (&mut self.agora, &self.quer);
        a.alvo += (q.alvo - a.alvo) * k;
        a.dist *= (q.dist / a.dist).powf(k);
        a.giro += (q.giro - a.giro) * k;
        a.inclina += (q.inclina - a.inclina) * k;
        self.tremor *= (-dt * 7.0).exp();
    }
    pub fn camera(&self, t: f32) -> Camera {
        let (a, treme) = (&self.agora, vec3((t * 71.0).sin(), (t * 53.0).cos(), (t * 61.0).sin()) * self.tremor * 0.5);
        // Janela estreita abre a lente: o mar cabe inteiro em qualquer formato.
        let lente = 2.0 * ((LENTE.to_radians() * 0.5).tan() * (ESTREITA / self.aspecto).max(1.0)).atan();
        Camera { desfoque: 0.0, ..Camera::em_volta(Vec3::new(a.alvo.x, 0.0, a.alvo.y) + treme, a.dist, a.giro, a.inclina, lente.to_degrees()) }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Barco nenhum pode nascer fora da tela: o facho chega a 30 u, e tudo isso tem que aparecer.
    #[test]
    fn o_alcance_do_facho_cabe_em_qualquer_tela() {
        for aspecto in [1.25, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
            let mut o = Orbita { aspecto, ..Orbita::nova(VISTA) };
            for g in (0..360).step_by(10).map(|g| g as f32) {
                o.seguir(g);
                (0..600).for_each(|_| o.passar(0.016));
                let p = rumo(g) * simula::mar::MAR;
                let (uv, _) = o.camera(0.0).na_tela(vec3(p.x, 0.0, p.y), aspecto).unwrap();
                assert!((uv - 0.5).abs().max_element() < 0.5, "a {g}° em tela {aspecto:.2}: {uv}");
            }
        }
    }
}
