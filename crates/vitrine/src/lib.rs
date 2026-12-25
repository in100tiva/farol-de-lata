//! Vitrine: fotografa modelos com o motor do jogo, sem abrir janela, para conferir o trabalho.
//!
//! Cada crate de modelos tem um exemplo que só chama `vitrine::rodar(&CATALOGO)`. O das peças da Forja:
//!
//! ```text
//! cargo run -p vitrine --example pecas                      lista os nomes
//! cargo run -p vitrine --example pecas -- porta             prancha com 4 vistas
//! cargo run -p vitrine --example pecas -- porta --perto 0,1.2,0.1 --dist 4 --giro 20 --inclina 15 --hora 17
//! cargo run -p vitrine --example pecas -- todos             uma prancha pequena por modelo
//! cargo run -p vitrine --example pecas -- porta --prefixo antes_    não grava por cima da foto que já existe
//! ```
//! Também mede: triângulos, tamanho, peças soltas, faces viradas.
use forja::esqueleto::{N, Osso, Pose, Repouso};
use forja::prelude::*;
use glam::{Affine3A, Quat, Vec2, Vec4};
use motor::*;
use rayon::prelude::*;
use std::path::PathBuf;

// ---------- o estúdio deste jogo ----------
// Acerte estas três coisas assim que o mundo do jogo estiver de pé: daí em diante, cada peça é julgada na luz, no
// ângulo e no chão em que o jogador vai vê-la.

/// A luz do jogo numa certa hora. Aqui é sempre noite: das 6h30 às 18h a peça está dentro do facho, que o estúdio faz
/// com um sol baixo e quente; no resto das horas, fora dele.
pub fn luz(hora: f32) -> Clima {
    let fora = clima::LACA;
    if (6.5..18.0).contains(&hora) { Clima { sol: clima::no_ceu(-55.0, 24.0), sol_cor: vec3(7.0, 4.9, 2.8), cor_no_escuro: 1.0, ..fora } } else { fora }
}
/// De onde o jogador olha: inclinação e lente, em graus. É a terceira foto da prancha.
const JOGADOR: [f32; 2] = [50.0, 28.0];

/// Chão de estúdio: o mar do jogo, sem terra nenhuma. A origem de toda peça é a linha d'água.
pub fn estudio() -> Terreno {
    Terreno { agua_y: 0.0, ..Default::default() }.com_mar()
}

// ---------- daqui para baixo, igual em todo jogo ----------

pub type Catalogo = [(&'static str, fn() -> Modelo)];

/// Pasta de compilação, a que tem `debug` dentro: as fotos e o cache ficam nela.
pub fn pasta() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.ancestors().find(|p| p.file_name().is_some_and(|n| n == "debug" || n == "release")).and_then(|p| p.parent()).map_or_else(std::env::temp_dir, |p| p.to_path_buf())
}

/// Onde fica a foto `nome`. Com `--prefixo antes_`, a nova não apaga a que já existe.
pub fn arquivo(nome: &str) -> PathBuf {
    pasta().join("fotos").join(format!("{}{nome}.png", std::env::args().skip_while(|a| a != "--prefixo").nth(1).unwrap_or_default()))
}

/// Texturas prontas; refaz quando as receitas da Forja mudam.
pub fn texturas() -> Vec<forja::material::Textura> {
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("forja").join("src");
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for a in ["texturas.rs", "material.rs", "ruido.rs"] {
        for b in std::fs::read(raiz.join(a)).unwrap_or_default() {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    motor::texturas::com_cache(&pasta().join("cache"), h, 512)
}

pub fn motor(reserva: Reserva, w: u32, h: u32, escala: f32) -> Motor {
    let gpu = Gpu::sem_janela().expect("placa de vídeo");
    Motor::novo(gpu, reserva, &texturas(), wgpu::TextureFormat::Rgba8Unorm, w, h, escala)
}

/// Corpos e luzes de um modelo parado na origem.
pub fn por(cena: &mut Cena, modelo: &Modelo, ids: &[Id], onde: Affine3A, noite: bool, giro: f32) {
    let aceso = if noite { 1.0 } else { 0.0 };
    cena.corpos.push(Corpo { aceso, ..Corpo::novo(ids[0], onde) });
    for (p, id) in modelo.partes.iter().zip(&ids[1..]) {
        let m = onde * Affine3A::from_rotation_translation(Quat::from_axis_angle(p.eixo.normalize_or(Vec3::Y), giro.to_radians()), p.pivo);
        cena.corpos.push(Corpo { aceso, ..Corpo::novo(*id, m) });
    }
    if noite {
        cena.lampadas.extend(modelo.luzes.iter().map(|l| Lampada { p: onde.transform_point3(l.p), cor: l.cor * l.forca, raio: l.raio }));
    }
}

/// Malha principal seguida das partes móveis.
pub fn malhas(m: &Modelo) -> Vec<Malha> {
    std::iter::once(m.malha.clone()).chain(m.partes.iter().map(|p| p.malha.clone())).collect()
}

/// Junta imagens RGBA do mesmo tamanho em uma prancha de `col` colunas.
pub fn prancha(fotos: &[Vec<u8>], w: usize, h: usize, col: usize) -> (u32, u32, Vec<u8>) {
    let lin = fotos.len().div_ceil(col);
    let mut s = vec![24u8; w * col * h * lin * 4];
    for (k, f) in fotos.iter().enumerate() {
        for y in 0..h {
            let d = ((k / col * h + y) * w * col + k % col * w) * 4;
            s[d..d + w * 4].copy_from_slice(&f[y * w * 4..(y + 1) * w * 4]);
        }
    }
    ((w * col) as u32, (h * lin) as u32, s)
}

fn numeros(s: &str) -> Vec<f32> {
    s.split(',').filter_map(|v| v.trim().parse().ok()).collect()
}

pub fn rodar(catalogo: &Catalogo) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let op = |n: &str| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).cloned();
    let num = |n: &str, d: f32| op(n).and_then(|v| v.parse().ok()).unwrap_or(d);
    let nomes: Vec<&String> = args.iter().take_while(|a| !a.starts_with("--")).collect();
    if nomes.is_empty() {
        println!("modelos: {}", catalogo.iter().map(|c| c.0).collect::<Vec<_>>().join(", "));
        return;
    }
    let todos = nomes[0] == "todos";
    let escolhidos: Vec<_> = catalogo.iter().filter(|c| todos || nomes.iter().any(|n| *n == c.0)).collect();
    assert!(!escolhidos.is_empty(), "não achei {nomes:?} no catálogo");
    let feitos: Vec<(&str, Modelo, f32)> = escolhidos
        .par_iter()
        .map(|c| {
            let t = std::time::Instant::now();
            (c.0, (c.1)(), t.elapsed().as_secs_f32())
        })
        .collect();
    let mut reserva = Reserva::default();
    let ids: Vec<Vec<Id>> = feitos.iter().map(|(_, m, _)| reserva.guardar_varias(&malhas(m))).collect();
    // Régua: um boneco liso de 1 u, a altura de um personagem.
    let regua = reserva.guardar(&capsula(vec3(0.0, 0.22, 0.0), vec3(0.0, 0.78, 0.0), 0.22, 14).pintar(Mat::Barro, Vec3::splat(0.6)));
    let (w, h) = if todos { (480, 360) } else { (800, 600) };
    let mut mt = motor(reserva, w, h, 1.0);
    for ((nome, m, seg), ids) in feitos.iter().zip(&ids) {
        let cheia = m.montada(0.0);
        let rel = cheia.inspecionar(0.4);
        let (a, b) = cheia.limites();
        let raio = (b - a).length() * 0.5;
        let lods: Vec<u32> = mt.reserva.de(ids[0]).lods.iter().map(|l| l.n / 3).collect();
        println!("{nome}: {} tri (versões {lods:?}), {:.1}x{:.1}x{:.1} u, base y={:.2}, {} luzes, {} partes, {seg:.1} s", m.triangulos(), b.x - a.x, b.y - a.y, b.z - a.z, a.y, m.luzes.len(), m.partes.len());
        for p in rel.problemas() {
            println!("   ! {p}");
        }
        mt.terreno(&estudio());
        let meio = vec3((a.x + b.x) * 0.5, (b.y - a.y) * 0.46 + a.y.max(0.0), (a.z + b.z) * 0.5);
        let mut tira = |giro: f32, inclina: f32, lente: f32, dist: f32, alvo: Vec3, hora: f32| {
            let mut cam = Camera::em_volta(alvo, dist, giro, inclina, lente);
            cam.desfoque = num("--desfoque", 0.35);
            // Peça pequena pede a câmera colada nela: com `perto` em 1 u, a frente da peça e o chão saem cortados.
            cam.perto = (dist * 0.1).clamp(0.05, 1.0);
            let mut c = Cena::nova(cam, luz(hora));
            c.clima.neblina_de = 26.0;
            // Menos mancha de folhagem que no jogo: aqui interessa ver a peça.
            c.clima.folhagem *= 0.35;
            let noite = c.clima.noite > 0.5;
            por(&mut c, m, ids, Affine3A::IDENTITY, noite, num("--girar", 0.0));
            if !args.iter().any(|a| a == "--sem-regua") {
                c.corpos.push(Corpo::novo(regua, Affine3A::from_translation(vec3(b.x + 0.9, 0.0, b.z.min(meio.z + 1.0)))));
            }
            mt.foto(&c, 20)
        };
        // A distância em que a peça inteira cabe na foto, para cada lente.
        let longe = |lente: f32| raio / (lente * 0.5).to_radians().sin() * 0.98 + 0.6;
        let (lente, [alto, dele]) = (num("--fov", 28.0), JOGADOR);
        let d = longe(lente);
        let fotos = if let Some(p) = op("--perto").map(|v| numeros(&v)) {
            vec![tira(num("--giro", 25.0), num("--inclina", 15.0), lente, num("--dist", d * 0.4), vec3(p[0], p[1], p[2]), num("--hora", 9.5))]
        } else if op("--giro").is_some() || op("--hora").is_some() || op("--inclina").is_some() {
            vec![tira(num("--giro", 25.0), num("--inclina", 18.0), lente, num("--dist", d), meio, num("--hora", 9.5))]
        } else if todos {
            vec![tira(28.0, 22.0, lente, d, meio, 9.5), tira(205.0, 24.0, lente, d, meio, 15.5)]
        } else {
            vec![tira(28.0, 14.0, lente, d, meio, 9.5), tira(208.0, 22.0, lente, d, meio, 10.5), tira(-35.0, alto, dele, longe(dele) * 1.15, meio, 16.8), tira(20.0, 20.0, lente, d, meio, 22.5)]
        };
        let (pw, ph, dados) = prancha(&fotos, w as usize, h as usize, if fotos.len() > 1 { 2 } else { 1 });
        let arq = arquivo(nome);
        salvar_png(&arq, pw, ph, &dados).expect("gravar foto");
        println!("   foto: {}", arq.display());
    }
}

/// Tira de cinema: um boneco por pose, lado a lado. Na frente vistos de frente, atrás vistos de lado.
/// Serve para julgar um gesto inteiro numa foto só. `item` vai preso ao osso `Item` (mão direita).
pub fn tira(nome: &str, malha: &Malha, rep: &Repouso, poses: &[Pose], item: Option<&Malha>, hora: f32) {
    let mut reserva = Reserva::default();
    let corpo = reserva.guardar(malha);
    let item = item.map(|m| reserva.guardar(m));
    let n = poses.len().max(1);
    let largo = n as f32 * 1.5;
    // Lente de 16 graus: a perspectiva quase some e as poses das pontas não entortam.
    let (w, h) = ((n as u32 * 200).clamp(800, 1920), 640);
    let mut mt = motor(reserva, w, h, 1.0);
    mt.terreno(&estudio());
    let dist = largo * 0.5 / (8f32.to_radians().tan() * w as f32 / h as f32) + 0.8;
    let mut cam = Camera::em_volta(vec3(0.0, 0.42, -1.2), dist, 0.0, 24.0, 16.0);
    cam.desfoque = 0.0;
    let mut c = Cena::nova(cam, luz(hora));
    c.clima.folhagem = 0.0;
    c.clima.neblina_max = 0.0;
    for (fileira, giro) in [(0.0f32, 0.0f32), (-2.7, 90.0)] {
        for (k, p) in poses.iter().enumerate() {
            let onde = Affine3A::from_rotation_translation(Quat::from_rotation_y(giro.to_radians()), vec3((k as f32 + 0.5) * 1.5 - largo * 0.5, 0.0, fileira));
            let m = p.matrizes(rep);
            let ini = c.ossos.len() as u32;
            c.ossos.extend(m);
            c.ossos.extend(m);
            c.corpos.push(Corpo { ossos: Some((ini, N as u32)), ..Corpo::novo(corpo, onde) });
            if let Some(id) = item {
                c.corpos.push(Corpo::novo(id, onde * p.mundo(rep)[Osso::Item as usize]));
            }
        }
    }
    let arq = arquivo(&format!("tira_{nome}"));
    salvar_png(&arq, w, h, &mt.foto(&c, 12)).expect("gravar foto");
    println!("{nome}: {n} poses, foto {}", arq.display());
}

/// Campo de teste do mato miúdo: 28 × 28 u semeados com a mistura pedida, como no jogo. Cada item é
/// (nome, malha, quantos por u²). Fotografa da câmera do jogo e de perto e mostra o custo na placa.
pub fn gramado(nome: &str, miudos: &[(&str, Malha, f32)], hora: f32) {
    let mut reserva = Reserva::default();
    let ids: Vec<Id> = miudos.iter().map(|m| reserva.guardar(&m.1)).collect();
    let regua = reserva.guardar(&capsula(vec3(0.0, 0.22, 0.0), vec3(0.0, 0.78, 0.0), 0.22, 14).pintar(Mat::Barro, cor::PANO_VERMELHO));
    let (w, h) = (1280, 720);
    let mut mt = motor(reserva, w, h, 1.0);
    mt.terreno(&Terreno::novo(96.0, 2, 1, |_| 0.0, |_| [0.0, 0.92, 0.08, 1.0]));
    let mut d = Dado::novo(5);
    let mut plantas = vec![];
    for (tipo, (_, _, dens)) in miudos.iter().enumerate() {
        for _ in 0..(dens * 28.0 * 28.0) as usize {
            let p = vec3(d.mm(14.0), 0.0, d.mm(14.0));
            // Manchas: a mesma planta nasce junta.
            if fbm2(vec2(p.x, p.z) / 96.0 + 0.5, 20, 2, tipo as u32 * 7 + 3) > -0.12 {
                plantas.push(Planta { tipo: tipo as u16, p, escala: d.entre(0.75, 1.25), cor: cor::variar(Vec3::ONE, &mut d, 0.16), giro: d.f() * TAU });
            }
        }
    }
    let tri: usize = plantas.iter().map(|p| miudos[p.tipo as usize].1.triangulos()).sum();
    mt.plantar(ids.iter().map(|i| (*i, false)).collect(), &plantas);
    for (sufixo, alvo, dist, inclina) in [("longe", vec3(0.0, 0.0, 0.0), 28.0, 40.0), ("perto", vec3(0.0, 0.3, 2.0), 6.5, 18.0)] {
        let mut c = Cena::nova(Camera::em_volta(alvo, dist, 25.0, inclina, 30.0), luz(hora));
        c.corpos.push(Corpo::novo(regua, Affine3A::from_translation(vec3(0.6, 0.0, 1.2))));
        let foto = mt.foto(&c, 24);
        let arq = arquivo(&format!("gramado_{nome}_{sufixo}"));
        salvar_png(&arq, w, h, &foto).expect("gravar foto");
        println!("{nome} {sufixo}: {} plantas, {tri} tri plantados, placa {:?}\n   foto: {}", plantas.len(), mt.relogio.ms, arq.display());
    }
}

/// Cor de linha para marcar um ponto no chão.
pub fn anel(p: Vec2, raio: f32) -> Marca {
    Marca::Anel { p, raio, tracos: 18.0, cor: Vec4::new(1.0, 0.95, 0.85, 1.0) }
}
