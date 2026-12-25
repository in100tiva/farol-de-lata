//! Níveis menores das texturas e a textura de ruído que o motor usa para vento, nuvem e folhagem.
use forja::material::{MATERIAIS, Textura, gerar};
use forja::ruido::{Dado, degrau, embaralha, fbm2};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::io::Write;
use std::path::Path;

/// Grava ao lado, espera o disco e só então troca o nome: queda de luz no meio não deixa arquivo pela metade nem estraga o
/// que já existia.
pub fn gravar(arq: &Path, dados: &[u8]) -> std::io::Result<()> {
    let meio = arq.with_added_extension("tmp");
    let mut f = std::fs::File::create(&meio)?;
    f.write_all(dados)?;
    // Sem isto o nome novo pode chegar ao disco antes do conteúdo.
    f.sync_all()?;
    drop(f);
    std::fs::rename(meio, arq)
}

/// Texturas de todos os materiais com `lado` pontos. Guarda o resultado em `pasta`; `chave` muda
/// quando as receitas mudam.
pub fn com_cache(pasta: &Path, chave: u64, lado: usize) -> Vec<Textura> {
    let arq = pasta.join(format!("tex{lado}-{chave:016x}.bin"));
    let t = lado * lado * 4;
    if let Some(d) = std::fs::read(&arq).ok().filter(|d| d.len() == t * 2 * MATERIAIS.len()) {
        return d.chunks_exact(t * 2).map(|c| Textura { cor: c[..t].to_vec(), rel: c[t..].to_vec() }).collect();
    }
    let v: Vec<Textura> = MATERIAIS.iter().map(|m| gerar(*m, lado)).collect();
    // Falha ao guardar só custa refazer na próxima vez. As receitas velhas não servem mais.
    let _ = std::fs::create_dir_all(pasta);
    for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with("tex") {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let _ = gravar(&arq, &v.iter().flat_map(|t| [&t.cor[..], &t.rel[..]]).collect::<Vec<_>>().concat());
    v
}

/// Todas as reduções pela metade, da maior à de 1 ponto. `rel` marca textura de relevo: onde as
/// normais discordam, a aspereza sobe, senão o brilho pisca de longe.
pub fn niveis(base: &[u8], lado: usize, rel: bool) -> Vec<Vec<u8>> {
    let mut s = vec![base.to_vec()];
    let mut l = lado;
    while l > 1 {
        let a = s.last().unwrap();
        let m = l / 2;
        let novo: Vec<[u8; 4]> = (0..m * m)
            .into_par_iter()
            .map(|k| {
                let (x, y) = (k % m * 2, k / m * 2);
                let p = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)].map(|(x, y)| &a[(y * l + x) * 4..(y * l + x) * 4 + 4]);
                let soma = |c: usize| p.iter().map(|q| q[c] as f32).sum::<f32>() / 4.0;
                let mut r = [soma(0), soma(1), soma(2), soma(3)];
                if rel {
                    let (nx, ny) = (r[0] / 127.5 - 1.0, r[1] / 127.5 - 1.0);
                    let varia = p.iter().map(|q| (q[0] as f32 / 127.5 - 1.0 - nx).powi(2) + (q[1] as f32 / 127.5 - 1.0 - ny).powi(2)).sum::<f32>() / 4.0;
                    let rug = r[2] / 255.0;
                    r[2] = (rug.powi(4) + varia * 0.5).powf(0.25).min(1.0) * 255.0;
                } else {
                    // A tinta é média pesada pela luz: a massa escura não pode tirar do tijolo claro a cor da peça.
                    let luz = |q: &[u8]| q[..3].iter().map(|v| (*v as f32).powi(2)).sum::<f32>() + 1.0;
                    r[3] = p.iter().map(|q| q[3] as f32 * luz(q)).sum::<f32>() / p.iter().map(|q| luz(q)).sum::<f32>();
                }
                r.map(|v| (v + 0.5) as u8)
            })
            .collect();
        s.push(novo.into_flattened());
        l = m;
    }
    s
}

/// R = nuvem larga, G = luz entre folhas (discos que se sobrepõem), B = rajadas, A = grão fino.
pub fn ruido() -> (u32, Vec<u8>) {
    const N: usize = 512;
    let mut d = Dado::novo(77);
    // A luz que passa por uma copa cai em discos: cada fresta projeta uma imagem do sol.
    let mut luz = vec![0f32; N * N];
    for _ in 0..620 {
        let c = Vec2::new(d.f(), d.f());
        // Frestas aparecem em grupos, onde a copa rareia.
        if fbm2(c, 4, 2, 5) < d.mm(0.28) {
            continue;
        }
        let r = d.entre(0.010, 0.034) * N as f32;
        let f = d.entre(0.25, 1.0);
        let (cx, cy) = (c.x * N as f32, c.y * N as f32);
        let (rx, ry) = (r * d.entre(0.8, 1.25), r);
        let alc = (r * 1.9) as i32 + 2;
        for y in -alc..=alc {
            for x in -alc..=alc {
                let k = (Vec2::new(x as f32 / rx, y as f32 / ry)).length();
                // Borda macia: o sol tem tamanho, e cada mancha é a imagem dele fora de foco.
                let v = f * degrau(1.5, 0.35, k);
                if v > 0.0 {
                    let (px, py) = ((cx as i32 + x).rem_euclid(N as i32) as usize, (cy as i32 + y).rem_euclid(N as i32) as usize);
                    let l = &mut luz[py * N + px];
                    *l = 1.0 - (1.0 - *l) * (1.0 - v);
                }
            }
        }
    }
    let dados: Vec<[u8; 4]> = (0..N * N)
        .into_par_iter()
        .map(|k| {
            let uv = Vec2::new((k % N) as f32 + 0.5, (k / N) as f32 + 0.5) / N as f32;
            let nuvem = 0.5 + 0.72 * fbm2(uv, 4, 5, 1);
            let rajada = degrau(-0.25, 0.55, fbm2(uv, 3, 3, 9));
            let grao = (embaralha(k as u32 ^ 0x5bd1) >> 24) as f32 / 255.0;
            let c = Vec3::new(nuvem, luz[k], rajada).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
            [c.x as u8, c.y as u8, c.z as u8, (grao * 255.0) as u8]
        })
        .collect();
    (N as u32, dados.into_flattened())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn niveis_chegam_a_um_ponto_e_guardam_a_media() {
        let base: Vec<u8> = (0..64 * 64).flat_map(|k| [(k % 256) as u8, 100, 50, 255]).collect();
        let n = niveis(&base, 64, false);
        assert_eq!((n.len(), n.last().unwrap().len()), (7, 4));
        assert!((n[6][1] as i32 - 100).abs() <= 3 && (n[6][2] as i32 - 50).abs() <= 3);
    }

    #[test]
    fn folhagem_tem_luz_e_sombra() {
        let (n, d) = ruido();
        let claros = d.as_chunks::<4>().0.iter().filter(|p| p[1] > 150).count() as f32 / (n * n) as f32;
        assert!((0.15..0.7).contains(&claros), "fração de luz {claros}");
    }
}
