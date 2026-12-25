//! Fotografia de modelo para virar ícone da interface.
use glam::{Affine3A, Vec2, Vec3, vec3};
use motor::{Camera, Cena, Clima, Corpo, Motor};

/// Lado da foto, de onde a figura sai encolhida; lado da figura; respiro transparente em volta dela.
const FOTO: usize = 1024;
const LADO: usize = 256;
const MARGEM: usize = 8;
/// Tamanho do modelo na foto, em u: a sombra do sol tem definição para isto, não para um ícone de 1 u.
const GRANDE: f32 = 10.0;
/// Campo da foto em volta da caixa: o que passar um pouco dela sai inteiro.
const FOLGA: f32 = 1.15;

/// Como fotografar um modelo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Olhar {
    /// Graus em volta do modelo (0 = de frente) e altura da câmera.
    pub giro: f32,
    pub inclina: f32,
    /// Abertura da lente em graus. Pequena achata e dá cara de ícone.
    pub fov: f32,
}

/// Fotografa corpos que já estão na reserva do motor. Devolve 256 × 256 RGBA, com a cor já multiplicada
/// pela opacidade, pronto para `Tela::guardar_figura`. `limites` é a caixa do que deve caber na figura.
pub fn figura(mt: &mut Motor, corpos: &[Corpo], ossos: &[Affine3A], limites: (Vec3, Vec3), olhar: Olhar) -> Vec<u8> {
    let (meio, meia) = ((limites.0 + limites.1) * 0.5, (limites.1 - limites.0) * 0.5);
    let aumento = GRANDE * 0.5 / meia.max_element().max(1e-3);
    let (g, i) = (olhar.giro.to_radians(), olhar.inclina.to_radians());
    let frente = vec3(g.sin() * i.cos(), i.sin(), g.cos() * i.cos());
    let direita = Vec3::Y.cross(frente).normalize_or(Vec3::X);
    let cima = frente.cross(direita);
    let abre = (olhar.fov.to_radians() * 0.5).tan();

    // Os cantos da caixa vistos da câmera: a distância é a menor em que todos cabem na foto.
    let cantos: [Vec3; 8] = std::array::from_fn(|k| {
        let lado = |b: usize| if k & b == 0 { -1.0 } else { 1.0 };
        let p = meia * vec3(lado(1), lado(2), lado(4)) * aumento;
        vec3(p.dot(direita), p.dot(cima), p.dot(frente))
    });
    let longe = cantos.iter().map(|p| p.z + p.truncate().abs().max_element() * FOLGA / abre).fold(1.0, f32::max);

    // Luz de janela, de cima e da esquerda de quem olha, com bastante claridade em volta.
    let clima = Clima {
        sol: (cima * 0.74 - direita * 0.52 + frente * 0.62).normalize(),
        sol_cor: vec3(1.9, 1.7, 1.4),
        ceu: Vec3::splat(0.48),
        chao: vec3(0.32, 0.29, 0.25),
        maciez: 2.0,
        contraste: 1.12,
        saturacao: 1.18,
        sombra_forca: 0.0,
        ..Clima::da_hora(11.0)
    };
    let mut cena = Cena::nova(Camera { foco: None, desfoque: 0.0, ..Camera::em_volta(Vec3::ZERO, longe, olhar.giro, olhar.inclina, olhar.fov) }, clima);
    let aproxima = Affine3A::from_scale(Vec3::splat(aumento)) * Affine3A::from_translation(-meio);
    cena.corpos = corpos.iter().map(|c| Corpo { m: aproxima * c.m, ant: aproxima * c.m, ..*c }).collect();
    cena.ossos = ossos.to_vec();
    encolher(&mt.retrato(&cena, FOTO as u32), FOTO)
}

/// Recorta o que há de opaco e encolhe por média para o meio da figura, sem passar da margem.
fn encolher(foto: &[u8], lado: usize) -> Vec<u8> {
    let mut saida = vec![0; LADO * LADO * 4];
    let cheio = (0..lado * lado).filter(|k| foto[k * 4 + 3] > 0).map(|k| Vec2::new((k % lado) as f32, (k / lado) as f32));
    let (a, b) = cheio.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p + 1.0)));
    // Pontos da foto por ponto da figura.
    let passo = (b - a).max_element() / (LADO - 2 * MARGEM) as f32;
    for (k, ponto) in saida.as_chunks_mut::<4>().0.iter_mut().enumerate().filter(|_| passo > 0.0) {
        let p = (a + b) * 0.5 + (Vec2::new((k % LADO) as f32, (k / LADO) as f32) - LADO as f32 * 0.5) * passo;
        let faixa = |ini: f32| ini.floor() as i32..(ini + passo).ceil() as i32;
        let (mut soma, n) = ([0; 4], faixa(p.x).len() * faixa(p.y).len());
        for (x, y) in faixa(p.y).flat_map(|y| faixa(p.x).map(move |x| (x, y))).filter(|(x, y)| (0..lado as i32).contains(x) && (0..lado as i32).contains(y)) {
            (0..4).for_each(|c| soma[c] += foto[(y as usize * lado + x as usize) * 4 + c] as usize);
        }
        *ponto = soma.map(|v| ((v + n / 2) / n) as u8);
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn encolhe_para_o_meio_e_respeita_a_margem() {
        // Um retângulo de 400 × 200 fora do centro.
        let mut foto = vec![0u8; 512 * 512 * 4];
        (0..400 * 200).for_each(|k| foto[((100 + k / 400) * 512 + 50 + k % 400) * 4..][..4].copy_from_slice(&[200, 100, 50, 255]));
        let f = encolher(&foto, 512);
        let ponto = |x: usize, y: usize| -> [u8; 4] { f[(y * LADO + x) * 4..][..4].try_into().unwrap() };
        assert_eq!(ponto(128, 128), [200, 100, 50, 255]);
        assert_eq!([(MARGEM + 1, 128), (MARGEM - 2, 128), (128, 60), (128, 200)].map(|(x, y)| ponto(x, y)[3]), [255, 0, 0, 0]);
        assert!(encolher(&vec![0; 64 * 64 * 4], 64).iter().all(|v| *v == 0), "foto vazia não quebra");
    }
}
