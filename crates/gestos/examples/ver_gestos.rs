//! Fotografa gestos como tira de cinema: na frente vistos de frente, atrás vistos de lado.
//!
//! ```text
//! cargo run -p gestos --example ver_gestos -- andar             8 poses ao longo da volta
//! cargo run -p gestos --example ver_gestos -- golpear birra     vários de uma vez
//! cargo run -p gestos --example ver_gestos -- todos             uma tira por gesto
//! cargo run -p gestos --example ver_gestos -- morrer --adulto   em outro corpo
//! cargo run -p gestos --example ver_gestos -- tabela            a tabela do guia, tirada do código
//! ```
//! Corpos: o padrão, `--brinquedo` (2,5 cabeças), `--crianca`, `--adulto` (7 cabeças) e `--bicho`.
//! Opções: `--poses 12`, `--volta 2` (qual volta, para ver as variações), `--de 0.5 --ate 1` (segundos da
//! volta), `--fase`, `--cansaco`, `--velho`, `--peso`, `--molas` (soma o balanço das peças soltas).
use forja::esqueleto::{Medidas, Osso, Pose, Repouso, boneco, palma};
use forja::prelude::*;
use gestos::{Ator, Ferramenta, Gesto, Molas, TODOS};
use glam::Affine3A;

const METAL: Vec3 = cor::hex(0x9AA0A6);
const MADEIRA: Vec3 = cor::hex(0x8A6238);
const PANO: Vec3 = cor::hex(0xB9A98A);

const BICHO: Medidas = Medidas { de_quatro: true, perna: 0.44, tronco: 0.56, cabeca: 0.26, ombro: 0.09, quadril: 0.08, braco: 0.36, pe: 0.09, topo: vec3(0.0, 0.12, -0.10), solto: vec3(0.0, 0.05, -0.09), olho: vec3(0.05, 0.19, 0.20) };

/// Ferramenta de faz de conta, de 1 u: cabo em +Y e a peça de serviço em +Z.
fn faz_de_conta(f: Ferramenta) -> Option<Malha> {
    let pau = |de: f32, ate: f32, g: f32| capsula(vec3(0.0, de, 0.0), vec3(0.0, ate, 0.0), g, 8).pintar(Mat::Madeira, MADEIRA);
    let lata = |m: Malha, onde: Vec3| m.mover_v(onde).pintar(Mat::Metal, METAL);
    Some(match f {
        Ferramenta::Nenhuma => return None,
        Ferramenta::Machado => pau(-0.31, 0.60, 0.034).com(lata(caixa(0.05, 0.22, 0.24, 0.01), vec3(0.0, 0.52, 0.16))),
        Ferramenta::Serrote => pau(-0.13, 0.13, 0.04).com(lata(caixa(0.02, 0.69, 0.22, 0.005), vec3(0.0, 0.405, 0.03))),
        Ferramenta::Regador => pau(-0.13, 0.10, 0.034)
            .com(lata(cilindro(0.15, 0.38, 0.01, 16), vec3(0.0, -0.26, 0.245)))
            .com(lata(capsula(vec3(0.0, -0.20, 0.36), vec3(0.0, 0.10, 0.60), 0.03, 8).com(esfera(0.07, 4).mover(0.0, 0.13, 0.62)), Vec3::ZERO)),
        Ferramenta::Enxada => pau(-0.31, 0.63, 0.034).com(lata(caixa(0.24, 0.03, 0.26, 0.01).girar_x(20.0), vec3(0.0, 0.56, 0.16))),
        Ferramenta::Concha => pau(-0.31, 0.47, 0.034).com(lata(esfera(0.155, 6), vec3(0.0, 0.55, 0.08))),
        Ferramenta::Martelo => pau(-0.31, 0.57, 0.034).com(lata(caixa(0.13, 0.13, 0.43, 0.01), vec3(0.0, 0.50, 0.01))),
        Ferramenta::Agulha => lata(capsula(vec3(0.0, -0.26, 0.0), vec3(0.0, 0.79, 0.0), 0.016, 8), Vec3::ZERO),
        Ferramenta::Luneta => lata(cilindro(0.10, 0.80, 0.01, 14), vec3(0.0, -0.335, 0.0)),
        Ferramenta::Espada => pau(-0.09, 0.07, 0.026).com(lata(caixa(0.030, 0.03, 0.17, 0.01), vec3(0.0, 0.08, 0.0))).com(lata(caixa(0.018, 0.56, 0.06, 0.004), vec3(0.0, 0.37, 0.008))),
        // A corda fica 0,13 u atrás da pegada; o arco se curva para ela.
        Ferramenta::Arco => tubo(&curva(&[vec3(0.0, -0.40, -0.13), vec3(0.0, -0.24, -0.01), Vec3::ZERO, vec3(0.0, 0.24, -0.01), vec3(0.0, 0.40, -0.13)], 4), |t| 0.024 - 0.028 * (t - 0.5).abs(), 8, Ponta::Redonda)
            .pintar(Mat::Madeira, MADEIRA)
            .com(capsula(vec3(0.0, -0.40, -0.13), vec3(0.0, 0.40, -0.13), 0.005, 6).pintar(Mat::Corda, PANO)),
        Ferramenta::Cajado => pau(-0.44, 0.50, 0.024).com(esfera(0.075, 5).mover(0.0, 0.56, 0.0).pintar(Mat::Cera, cor::hex(0x5BC0C8))),
    })
}

/// O que fica no osso `Item` quando não é ferramenta: a carga abraçada, a bolsa do estilingue e a colheita.
fn abracado(g: Gesto) -> Option<Malha> {
    let bola = |x: f32, y: f32, z: f32| esfera(1.0, 6).escalar(x, y, z).pintar(Mat::Linho, PANO);
    match g {
        Gesto::Carregar | Gesto::Descarregar => Some(bola(0.25, 0.34, 0.25)),
        Gesto::Colher => Some(bola(0.09, 0.09, 0.09).mover(0.0, 0.08, 0.0).com(capsula(Vec3::ZERO, vec3(0.0, 0.24, 0.0), 0.02, 6).pintar(Mat::Folha, cor::hex(0x5E7F3A)))),
        Gesto::Atirar => Some(bola(0.05, 0.05, 0.05)),
        _ => None,
    }
}

/// O que o gesto precisa ter por perto, preso ao chão do boneco: serve de régua para o contato.
fn cenario(g: Gesto, rep: &Repouso) -> Malha {
    let pau = |m: Malha, onde: Vec3| m.mover_v(onde).pintar(Mat::Madeira, MADEIRA).osso(0);
    let bloco = |x: f32, y: f32, z: f32, onde: Vec3| pau(caixa(x, y, z, 0.02), onde);
    match g {
        Gesto::Cortar => pau(cilindro(0.40, 0.54, 0.02, 20), vec3(0.06, 0.0, 0.87)).com(pau(cilindro(0.17, 0.38, 0.01, 16), vec3(0.06, 0.54, 0.87))),
        Gesto::Serrar => pau(cilindro(0.15, 1.0, 0.01, 16).girar_z(90.0), vec3(0.70, 0.52, 0.70)).com(bloco(0.06, 0.38, 0.30, vec3(0.45, 0.19, 0.70))),
        Gesto::Construir | Gesto::Fingir => bloco(0.50, 0.24, 0.30, vec3(0.0, 0.12, 0.72)).com(bloco(0.03, 0.10, 0.03, vec3(-0.02, 0.26, 0.78))),
        Gesto::Regar => bloco(0.90, 0.30, 0.40, vec3(0.0, 0.15, 0.85)),
        Gesto::Colher => bloco(0.90, 0.45, 0.08, vec3(0.0, 0.225, 0.50)).com(bloco(0.90, 0.25, 0.50, vec3(0.0, 0.125, 0.79))),
        Gesto::Mexer => pau(rosca(0.24, 0.03, 20, 8), vec3(0.02, 0.42, 0.46)),
        Gesto::Sentar | Gesto::Comer => bloco(0.30, 0.35, 0.26, vec3(0.0, 0.175, -0.02)),
        Gesto::Pilotar => {
            // O volante vai onde este corpo põe as mãos: o meio das duas palmas.
            let p = gestos::pose(g, 0.0, rep, &Ator::default());
            let [e, d] = [Osso::MaoE, Osso::MaoD].map(|o| p.ponto(rep, o, palma(rep, o)));
            bloco(0.22, 0.10, 0.34, vec3(0.0, -0.05, 0.0)).com(pau(rosca(e.distance(d) * 0.5, 0.018, 20, 8).girar_x(90.0), (e + d) * 0.5))
        }
        Gesto::Espiar => bloco(0.60, 0.34, 0.08, vec3(0.0, 0.17, 0.24)),
        Gesto::Interagir => bloco(0.30, 0.70, 0.06, vec3(-0.05, 0.35, 0.57)),
        Gesto::Puxar => bloco(0.03, 1.2, 0.03, vec3(0.0, 0.95, 0.19)),
        Gesto::Escalar => juntar((0..7).map(|k| bloco(0.56, 0.036, 0.036, vec3(0.0, 0.2245 * k as f32, 0.22)))),
        Gesto::DormirSentado => bloco(0.40, 0.70, 0.10, vec3(0.0, 0.35, -0.24)),
        Gesto::Nadar | Gesto::Boiar => rosca(0.62, 0.006, 40, 6).pintar(Mat::Louca, cor::hex(0x4FA3C7)).osso(0),
        _ => Malha::nova(),
    }
}

/// Quem não tem os pés no chão aparece no ar.
fn altura(g: Gesto) -> f32 {
    match g {
        Gesto::Pendurado => 1.65,
        Gesto::Boiar => 0.85,
        Gesto::Nadar => 0.40,
        Gesto::Pilotar => 0.35,
        Gesto::Voar => 0.25,
        _ => 0.0,
    }
}

fn poses(g: Gesto, op: &impl Fn(&str, f32) -> f32, molas: bool, rep: &Repouso) -> Vec<Pose> {
    let a = Ator { fase: op("--fase", 0.0), cansaco: op("--cansaco", 0.0), velho: op("--velho", 0.0), peso: op("--peso", 1.0) };
    let (n, dur) = (op("--poses", 8.0) as usize, gestos::duracao(g));
    let (de, ate) = (op("--de", 0.0), op("--ate", dur));
    // Quem repete não mostra a última pose, igual à primeira.
    let passos = if gestos::repete(g) && ate == dur { n } else { n - 1 }.max(1) as f32;
    (0..n)
        .map(|k| {
            let t = op("--volta", 0.0) * dur + de + (ate - de) * k as f32 / passos;
            if !molas {
                return gestos::pose(g, t, rep, &a);
            }
            let (mut m, mut p) = (Molas::default(), Pose::nova());
            // Quem repete chega à volta pedida com as molas já embaladas.
            let antes = if gestos::repete(g) { 2.0 * dur } else { 0.0 };
            for i in 0..90 {
                let agora = (t + antes - (89 - i) as f32 / 60.0).max(0.0);
                p = gestos::pose(g, (agora * 12.0).floor() / 12.0, rep, &a);
                gestos::seguir(&mut p, rep, &mut m, 1.0 / 60.0, Affine3A::from_translation(vec3(0.0, 0.0, gestos::passo(g) / dur * agora)));
            }
            p
        })
        .collect()
}

fn tabela() {
    for g in TODOS {
        let batida = gestos::batida(g).map_or("-".into(), |b| format!("{b:.2}"));
        println!("{:<14} {:.2} s | batida {batida} | passo {:.2} | {:?} | {}", format!("{g:?}"), gestos::duracao(g), gestos::passo(g), gestos::ferramenta(g), if gestos::repete(g) { "repete" } else { "uma vez" });
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tem = |n: &str| args.iter().any(|a| a == n);
    let op = |n: &str, d: f32| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).and_then(|v| v.parse().ok()).unwrap_or(d);
    let nome = |g: &Gesto| format!("{g:?}").to_lowercase();
    let pedidos: Vec<Gesto> = TODOS.into_iter().filter(|g| tem(&nome(g)) || tem("todos")).collect();
    if tem("tabela") {
        return tabela();
    }
    if pedidos.is_empty() {
        println!("gestos: {}", TODOS.iter().map(nome).collect::<Vec<_>>().join(", "));
    }
    let corpos = [("--brinquedo", Medidas::de_cabecas(2.5, 1.0)), ("--crianca", Medidas::de_cabecas(4.0, 0.75)), ("--adulto", Medidas::de_cabecas(7.0, 1.0)), ("--bicho", BICHO)];
    let (sufixo, medidas) = corpos.into_iter().find(|(n, _)| tem(n)).map_or((String::new(), Medidas::default()), |(n, m)| (n.replace("--", "_"), m));
    let rep = medidas.repouso();
    for g in pedidos {
        let mut poses = poses(g, &op, tem("--molas"), &rep);
        let mut corpo = boneco(&medidas);
        if !medidas.de_quatro {
            // O cenário anda preso à `Raiz`: desconta o que o gesto já fez com ela.
            corpo.somar(cenario(g, &rep).transformar(poses[0].mundo(&rep)[0].inverse().into()));
        }
        for p in &mut poses {
            p.mover(Osso::Raiz, 0.0, altura(g), 0.0);
        }
        if g == Gesto::Bloquear && !medidas.de_quatro {
            let onde = rep[Osso::MaoE as usize] + palma(&rep, Osso::MaoE);
            corpo.somar(cilindro(0.19, 0.03, 0.01, 20).girar_x(90.0).mover(0.0, 0.0, 0.06).mover_v(onde).pintar(Mat::Metal, METAL).osso(Osso::MaoE as u8));
        }
        let item = faz_de_conta(gestos::ferramenta(g)).or(abracado(g));
        vitrine::tira(&format!("{}{sufixo}", nome(&g)), &corpo, &rep, &poses, item.as_ref(), 9.5);
    }
}
