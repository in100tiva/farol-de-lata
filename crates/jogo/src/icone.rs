//! Ícone do programa: um modelo do jogo em cima de um botão redondo. Sai do próprio jogo, com
//! `--icone crates/jogo/icone.ico`; o `build.rs` põe no executável. Grava também o `.png` ao lado, para se
//! ver como ficou.
use glam::{Vec2, Vec3, Vec4, vec2, vec3};
use std::path::Path;

/// Tamanhos que o Windows pede, da janela à lista de programas.
const TAMANHOS: [usize; 7] = [256, 128, 64, 48, 32, 24, 16];
/// Cor do botão atrás do modelo.
const FUNDO: Vec3 = vec3(0.17, 0.37, 0.54);

/// `retrato`: quadrado de `l` pontos, com a cor já multiplicada pela opacidade.
pub fn gravar(arq: &str, retrato: &[u8], l: usize) -> std::io::Result<()> {
    let ponto = |k: usize| -> Vec4 {
        let quem = Vec4::from_slice(&[0, 1, 2, 3].map(|c| retrato[k * 4 + c] as f32 / 255.0));
        quem + botao(vec2((k % l) as f32 + 0.5, (k / l) as f32 + 0.5) / l as f32, l as f32) * (1.0 - quem.w)
    };
    let cheio: Vec<Vec4> = (0..l * l).map(ponto).collect();
    // A cor do ponto no tamanho pedido, sem a opacidade multiplicada.
    let pronto = |x: usize, y: usize, t: usize| {
        let c = media(&cheio, l, x, y, t);
        let cor = (c.truncate() / c.w.max(1e-4)).min(Vec3::ONE) * 255.0;
        [cor.x as u8, cor.y as u8, cor.z as u8, (c.w * 255.0) as u8]
    };
    let png: Vec<u8> = (0..256 * 256).flat_map(|k| pronto(k % 256, k / 256, 256)).collect();
    motor::salvar_png(&Path::new(arq).with_extension("png"), 256, 256, &png)?;

    let mut lista = vec![0, 0, 1, 0, TAMANHOS.len() as u8, 0];
    let mut corpo: Vec<u8> = vec![];
    for t in TAMANHOS {
        let ini = corpo.len();
        // Cabeçalho de mapa de bits; a altura vai em dobro por causa da máscara, que fica vazia.
        for v in [40, t as u32, 2 * t as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            corpo.extend(v.to_le_bytes());
        }
        for (y, x) in (0..t).rev().flat_map(|y| (0..t).map(move |x| (y, x))) {
            let [r, g, b, a] = pronto(x, y, t);
            corpo.extend([b, g, r, a]);
        }
        corpo.extend(vec![0; t * t.div_ceil(32) * 4]);
        // No índice, 256 se escreve 0.
        lista.extend([t as u8, t as u8, 0, 0, 1, 0, 32, 0]);
        lista.extend(((corpo.len() - ini) as u32).to_le_bytes());
        lista.extend(((6 + 16 * TAMANHOS.len() + ini) as u32).to_le_bytes());
    }
    lista.extend(corpo);
    std::fs::write(arq, lista)
}

/// Média de 8 por 8 amostras dentro do ponto reduzido.
fn media(px: &[Vec4], l: usize, x: usize, y: usize, t: usize) -> Vec4 {
    let em = |a: usize, k: usize| ((a as f32 + (k as f32 + 0.5) / 8.0) * l as f32 / t as f32) as usize;
    (0..64).map(|k| px[em(y, k / 8) * l + em(x, k % 8)]).sum::<Vec4>() / 64.0
}

/// Disco com aro claro, mais iluminado em cima.
fn botao(p: Vec2, l: f32) -> Vec4 {
    let r = p.distance(Vec2::splat(0.5));
    let cobre = |x: f32| (x * l + 0.5).clamp(0.0, 1.0);
    let cor = FUNDO * (1.25 - 0.7 * p.y);
    cor.lerp(vec3(0.93, 0.85, 0.68), cobre(r - 0.435)).extend(1.0) * cobre(0.475 - r)
}
