//! O que a foto não mostra: a emenda das voltas, o contato, o chão e a mola, do brinquedo ao adulto e nos bichos.
use crate::corpo::{Porte, TRONCO};
use crate::*;
use forja::esqueleto::{Medidas, Osso, Osso::*, palma};
use glam::{Affine3A, Quat, Vec3, vec3};

const ANDANTES: [Gesto; 5] = [Gesto::Andar, Gesto::Correr, Gesto::Fugir, Gesto::Carregar, Gesto::Furtivo];
/// Nestes, sempre há um pé no chão.
#[rustfmt::skip]
const EM_PE: [Gesto; 34] = {
    use Gesto::*;
    [
        Parado, Andar, Carregar, Descarregar, Furtivo, Cortar, Serrar, Regar, Cavucar, Mexer, Costurar, Construir, Vigiar, Atirar, Bocejar,
        DormirEmPe, Espreguicar, Fingir, Espiar, Conversar, Admirar, Birra, Tremer, Esconder, Acenar, Rezar, Tchau,
        Golpear, Estocar, Bloquear, Disparar, Conjurar, Ferido, Interagir,
    ]
};
/// Nestes a origem não é o chão.
const NO_AR: [Gesto; 7] = [Gesto::Pendurado, Gesto::Nadar, Gesto::Boiar, Gesto::Pilotar, Gesto::Voar, Gesto::Escalar, Gesto::Puxar];

fn padrao() -> Repouso {
    Medidas::default().repouso()
}
/// Do brinquedo de 2,5 cabeças ao adulto de 7, e quem foge da conta: criança, largo, comprido e monstro.
fn gente() -> Vec<Repouso> {
    let m = Medidas::de_cabecas;
    let largo = Medidas { ombro: 0.208, quadril: 0.10, ..m(3.0, 1.0) };
    let comprido = Medidas { perna: 0.40, ombro: 0.094, quadril: 0.05, braco: 0.43, ..m(3.0, 1.0) };
    let monstro = Medidas { ombro: 0.30, quadril: 0.12, braco: 0.56, ..m(5.0, 1.3) };
    [m(3.125, 1.0), m(2.5, 1.0), m(5.0, 1.0), m(7.0, 1.0), m(4.0, 0.7), largo, comprido, monstro].map(|m| m.repouso()).to_vec()
}
/// Lobo, gato e cavalo.
fn bichos() -> Vec<Repouso> {
    let lobo = Medidas { de_quatro: true, perna: 0.44, tronco: 0.56, cabeca: 0.26, ombro: 0.09, quadril: 0.08, braco: 0.36, pe: 0.09, topo: vec3(0.0, 0.12, -0.10), solto: vec3(0.0, 0.05, -0.09), olho: vec3(0.05, 0.19, 0.20) };
    let gato = Medidas { perna: 0.17, tronco: 0.28, cabeca: 0.14, ombro: 0.05, quadril: 0.05, braco: 0.13, pe: 0.04, solto: vec3(0.0, 0.02, -0.04), olho: vec3(0.03, 0.09, 0.10), ..lobo };
    let cavalo = Medidas { perna: 0.95, tronco: 1.05, cabeca: 0.40, ombro: 0.16, quadril: 0.15, braco: 0.80, pe: 0.12, solto: vec3(0.0, 0.05, -0.16), olho: vec3(0.09, 0.30, 0.30), ..lobo };
    [lobo, gato, cavalo].map(|m| m.repouso()).to_vec()
}
fn todos_os_corpos() -> Vec<Repouso> {
    [gente(), bichos()].concat()
}
fn atores() -> Vec<Ator> {
    let mut v = Vec::new();
    for fase in [0.0, 0.1, 0.37, 0.62, 0.85] {
        for (cansaco, velho, peso) in [(0.0, 0.0, 1.0), (1.0, 0.0, 1.0), (0.3, 1.0, 1.0), (0.0, 0.0, 1.3)] {
            v.push(Ator { fase, cansaco, velho, peso });
        }
    }
    v
}
/// Os instantes que o jogo mostra em `voltas` voltas.
fn quadros(g: Gesto, voltas: usize) -> impl Iterator<Item = f32> {
    let n = (duracao(g) * QPS).ceil() as usize * if repete(g) { voltas } else { 1 };
    (0..n).map(|q| q as f32 / QPS + 1e-4)
}

/// Meio da palma, onde a mão encosta.
fn mao(p: &Pose, rep: &Repouso, o: Osso) -> Vec3 {
    p.ponto(rep, o, palma(rep, o))
}
/// Ponta e calcanhar da sola.
fn sola(p: &Pose, rep: &Repouso, pe: Osso) -> [Vec3; 2] {
    let w = p.mundo(rep)[pe as usize];
    [0.085, -0.035].map(|z| w.transform_point3(vec3(0.0, -rep[pe as usize].y, z * Porte::de(rep).pe)))
}
/// Altura da sola mais baixa entre os `pes`.
fn pisada(p: &Pose, rep: &Repouso, pes: &[Osso]) -> f32 {
    pes.iter().flat_map(|o| sola(p, rep, *o)).map(|v| v.y).fold(f32::MAX, f32::min)
}
/// Maior distância entre os mesmos pontos das duas poses.
fn diferenca(a: &Pose, b: &Pose, rep: &Repouso) -> f32 {
    let (a, b) = (a.mundo(rep), b.mundo(rep));
    let pontos = [Vec3::ZERO, Vec3::X * 0.2, Vec3::Y * 0.2, Vec3::Z * 0.2];
    a.iter().zip(&b).flat_map(|(a, b)| pontos.map(|v| a.transform_point3(v).distance(b.transform_point3(v)))).fold(0.0, f32::max)
}

#[test]
fn a_tabela_faz_sentido() {
    for (i, g) in TODOS.into_iter().enumerate() {
        assert_eq!(i, g as usize, "TODOS não acompanha o enum");
        assert!(duracao(g) > 0.0);
        assert!(batida(g).is_none_or(|b| b < duracao(g)), "{g:?} bate depois do fim");
        assert_eq!(passo(g) > 0.0, ANDANTES.contains(&g) || matches!(g, Gesto::Nadar | Gesto::Rolar), "{g:?}");
    }
}

#[test]
fn cada_batida_conta_uma_vez() {
    for a in atores() {
        for (g, certas) in [(Gesto::Golpear, 6), (Gesto::Andar, 15), (Gesto::Morrer, 1), (Gesto::Boiar, 0)] {
            // 5 segundos em quadros desiguais, como os de um jogo que engasga.
            let (mut t, mut n) = (0.0, 0);
            for k in 0.. {
                let agora = f32::min(t + if k % 7 == 0 { 0.09 } else { 0.016 }, 5.0);
                n += i32::from(bateu(g, &a, t, agora));
                t = agora;
                if t >= 5.0 {
                    break;
                }
            }
            assert!((n - certas).abs() <= i32::from(passo(g) > 0.0), "{g:?} bateu {n} vezes, e não {certas}, com {a:?}");
        }
    }
}

#[test]
fn voltas_fecham_na_mesma_pose() {
    for rep in [padrao(), gente()[3], bichos()[0]] {
        for a in atores() {
            for g in TODOS.into_iter().filter(|g| repete(*g)) {
                // Em quem anda ou festeja em bando a fase adianta a emenda.
                let emenda = |k: usize| k as f32 * duracao(g) - adianta(&ficha(g), a.fase);
                // Doze voltas passam por todas as variações.
                for k in 1..=12 {
                    let d = diferenca(&pose(g, emenda(k) - 3e-5, &rep, &a), &pose(g, emenda(k) + 3e-5, &rep, &a), &rep);
                    assert!(d < 0.004, "{g:?} volta {k} não fecha: {d} com {a:?}");
                }
            }
        }
    }
}

#[test]
fn passagens_emendam() {
    use Gesto::*;
    let confere = |rep: &Repouso, a: &Ator, sai: Gesto, entra: Gesto| {
        let d = diferenca(&pose(sai, duracao(sai), rep, a), &pose(entra, 0.0, rep, a), rep);
        assert!(d < 1e-3, "{sai:?} não emenda em {entra:?}: {d}");
    };
    for a in atores() {
        for rep in gente() {
            for (sai, entra) in [(Deitar, Dormir), (Acordar, Parado), (Tombo, Levantar), (Levantar, Parado), (Espreguicar, Parado), (Pular, Parado), (Ferido, Parado), (Interagir, Parado)] {
                confere(&rep, &a, sai, entra);
            }
        }
        for rep in bichos() {
            confere(&rep, &a, Deitar, Dormir);
            confere(&rep, &a, Acordar, Parado);
        }
        for rep in todos_os_corpos() {
            let d = diferenca(&pose(Dormir, 0.0, &rep, &a), &pose(Acordar, 0.0, &rep, &a), &rep);
            assert!(d < 1e-3, "Acordar não começa deitado: {d}");
        }
    }
}

#[test]
fn nenhuma_conta_estraga_a_pose() {
    let mut sorteio = Sorteio(7);
    let fora = [Ator { fase: -3.7, cansaco: 9.0, velho: -1.0, peso: 0.0 }, Ator { fase: 1.0, cansaco: 1.0, velho: 1.0, peso: 5.0 }];
    for rep in todos_os_corpos() {
        for a in atores().into_iter().chain(fora) {
            for g in TODOS {
                for t in [-1.0, 0.0, 1000.0, sorteio.entre(0.0, 1000.0), sorteio.entre(0.0, 20.0), sorteio.entre(0.0, duracao(g))] {
                    let p = pose(g, t, &rep, &a);
                    assert!(p.mundo(&rep).iter().all(|m| m.is_finite()), "{g:?} em {t} com {a:?}");
                    assert!(p.g.iter().all(|q| (q.length() - 1.0).abs() < 1e-3), "{g:?} em {t}: giro torto");
                }
            }
        }
    }
}

#[test]
fn boca_fechada_em_quem_esta_quieto() {
    // No repouso do esqueleto ela fica aberta.
    for g in [Gesto::Parado, Gesto::Andar, Gesto::Espiar, Gesto::Admirar, Gesto::Esconder, Gesto::Birra] {
        let y = pose(g, 0.0, &padrao(), &Ator::default()).s[Boca as usize].y;
        assert!(y < 0.3, "{g:?} de boca aberta: {y}");
    }
}

/// Maior escorregão da sola de `pe` enquanto ela está no chão, com o corpo a `onde(t)` u do começo.
fn escorrega(rep: &Repouso, a: &Ator, g: Gesto, pe: Osso, fim: f32, onde: impl Fn(f32) -> f32) -> f32 {
    // Onde cada ponto da sola tocou o chão, enquanto não sair dele.
    let (mut toque, mut maior) = ([None; 2], 0f32);
    for k in 0..(fim * 240.0) as usize {
        let t = k as f32 / 240.0;
        let pontos = sola(&pose(g, t, rep, a), rep, pe).map(|v| v + Vec3::Z * onde(t));
        for (toque, v) in toque.iter_mut().zip(pontos) {
            if v.y > 0.004 {
                *toque = None;
            } else {
                maior = maior.max((v - *toque.get_or_insert(v)).length());
            }
        }
    }
    maior
}

#[test]
fn pe_plantado_nao_escorrega() {
    for a in atores() {
        for (n, rep) in gente().iter().enumerate() {
            for (g, pe) in ANDANTES.into_iter().flat_map(|g| [(g, PeE), (g, PeD)]) {
                let e = escorrega(rep, &a, g, pe, 2.0, |t| passo(g) / duracao(g) * t);
                assert!(e < 0.03, "{g:?} escorrega {e} no corpo {n} com {a:?}");
            }
            for pe in [PeE, PeD] {
                let e = escorrega(rep, &a, Gesto::Rolar, pe, duracao(Gesto::Rolar), rolado);
                assert!(e < 0.05 * Porte::de(rep).perna.max(1.0), "Rolar escorrega {e} no corpo {n} com {a:?}");
            }
        }
        for (n, rep) in bichos().iter().enumerate() {
            for (g, pata) in [Gesto::Andar, Gesto::Correr].into_iter().flat_map(|g| [PeE, PeD, MaoE, MaoD].map(|o| (g, o))) {
                let e = escorrega(rep, &a, g, pata, 2.0, |t| passo(g) / duracao(g) * t);
                assert!(e < 0.03, "{g:?} escorrega {e} com {pata:?} do bicho {n} com {a:?}");
            }
        }
    }
}

#[test]
fn quem_esta_de_pe_pisa_no_chao() {
    for a in atores() {
        for (n, rep) in gente().iter().enumerate() {
            for (g, t) in EM_PE.into_iter().flat_map(|g| quadros(g, 4).map(move |t| (g, t))) {
                let y = pisada(&pose(g, t, rep, &a), rep, &[PeE, PeD]);
                assert!((-0.04..0.06).contains(&y), "{g:?} em {t}: pé a {y} no corpo {n} com {a:?}");
            }
        }
        for (n, rep) in bichos().iter().enumerate() {
            for (g, t) in [Gesto::Parado, Gesto::Andar, Gesto::Golpear, Gesto::Ferido, Gesto::Comer].into_iter().flat_map(|g| quadros(g, 4).map(move |t| (g, t))) {
                let y = pisada(&pose(g, t, rep, &a), rep, &[PeE, PeD, MaoE, MaoD]);
                assert!((-0.02..0.02).contains(&y), "{g:?} em {t}: pata a {y} no bicho {n} com {a:?}");
            }
        }
    }
}

/// Altura do ponto mais baixo do tronco, da cabeça e das palmas, com os volumes do boneco de prova.
fn fundo(p: &Pose, rep: &Repouso) -> f32 {
    let porte = Porte::de(rep);
    [MaoE, MaoD].map(|o| mao(p, rep, o).y - 0.045 * porte.braco).into_iter().fold(porte.mais_baixo(p, rep, &TRONCO), f32::min)
}

#[test]
fn quem_esta_no_chao_encosta_nele() {
    let a = Ator::default();
    for (n, rep) in gente().iter().enumerate() {
        let baixo = |p: &Pose| fundo(p, rep).min(pisada(p, rep, &[PeE, PeD]));
        for g in [Gesto::Dormir, Gesto::DormirSentado, Gesto::Rezar, Gesto::Esconder, Gesto::Espiar] {
            for t in quadros(g, 6) {
                let y = baixo(&pose(g, t, rep, &a));
                assert!((-0.05..0.04).contains(&y), "{g:?} em {t}: ponto mais baixo a {y} no corpo {n}");
            }
        }
        for g in [Gesto::Deitar, Gesto::Tombo, Gesto::Despedir, Gesto::Morrer] {
            let y = baixo(&pose(g, 100.0, rep, &a));
            assert!((-0.05..0.04).contains(&y), "fim de {g:?}: ponto mais baixo a {y} no corpo {n}");
        }
    }
}

#[test]
fn ninguem_afunda_no_chao() {
    for a in atores() {
        for (n, rep) in gente().iter().enumerate() {
            for (g, t) in TODOS.into_iter().filter(|g| !NO_AR.contains(g)).flat_map(|g| quadros(g, 3).map(move |t| (g, t))) {
                let y = fundo(&pose(g, t, rep, &a), rep);
                assert!(y > -0.07 * Porte::de(rep).braco.max(1.0), "{g:?} em {t}: afunda {y} no corpo {n} com {a:?}");
            }
        }
    }
}

#[test]
fn duas_maos_no_cabo() {
    // Nas voltas de mania (cuspir na mão, provar o caldo) a esquerda larga o cabo de propósito.
    for (n, rep) in gente().iter().enumerate() {
        let folga = 0.08 * Porte::de(rep).ombro.max(1.0);
        for a in atores() {
            for (g, mania) in [(Gesto::Cortar, 3), (Gesto::Serrar, 0), (Gesto::Regar, 0), (Gesto::Mexer, 4), (Gesto::DormirEmPe, 0)] {
                for t in quadros(g, 4) {
                    let volta = (t / duracao(g)) as u32 + (a.fase * mania as f32) as u32;
                    if mania > 0 && volta % mania == mania - 1 {
                        continue;
                    }
                    let p = pose(g, t, rep, &a);
                    let m = p.mundo(rep)[Item as usize].inverse().transform_point3(mao(&p, rep, MaoE));
                    assert!(m.x.hypot(m.z) < folga && m.y.abs() < 0.30, "{g:?} em {t}: esquerda a {m} da pegada no corpo {n} com {a:?}");
                }
            }
        }
    }
}

#[test]
fn maos_encostam_onde_o_gesto_pede() {
    let a = Ator::default();
    let erro = |g: Gesto, t: f32, rep: &Repouso| {
        let j = jeito(g, t, rep, &a);
        let e = j.erro_das_maos(&j.montar(rep), rep);
        e[0].max(e[1])
    };
    for (n, rep) in gente().iter().enumerate() {
        let porte = Porte::de(rep);
        let longe = |g: Gesto, t: f32, m: Osso, o: Osso| {
            let p = pose(g, t, rep, &a);
            mao(&p, rep, m).distance(p.ponto(rep, o, Vec3::ZERO))
        };
        for m in [MaoE, MaoD] {
            assert!(longe(Gesto::Assustado, 9.0, m, Topo1) < 0.24 * porte.cabeca, "topo, corpo {n}");
            assert!(longe(Gesto::Esconder, 1.0, m, Topo1) < 0.26 * porte.cabeca, "testa, corpo {n}");
            assert!(longe(Gesto::Despedir, 9.0, m, Barriga) < 0.28 * porte.ombro, "barriga, corpo {n}");
        }
        assert!(longe(Gesto::Bocejar, 14.0 / 12.0, MaoD, Boca) < 0.10 * porte.cabeca, "boca, corpo {n}");
        assert!(longe(Gesto::Admirar, 1.5, MaoD, Queixo) < 0.14 * porte.cabeca, "queixo, corpo {n}");
        // Em todos os outros: a palma chega perto do ponto que o gesto pede tanto quanto no boneco padrão.
        for (g, t) in TODOS.into_iter().flat_map(|g| quadros(g, 4).map(move |t| (g, t))) {
            let (e, molde) = (erro(g, t, rep), erro(g, t, &padrao()));
            assert!(e < (molde + 0.09) * porte.ombro.max(1.0), "{g:?} em {t}: mão a {e} do ponto no corpo {n}; no padrão, {molde}");
        }
    }
}

#[test]
fn joelho_dobra_para_a_frente() {
    for (n, rep) in todos_os_corpos().iter().enumerate() {
        for (g, t) in TODOS.into_iter().flat_map(|g| quadros(g, 4).map(move |t| (g, t))) {
            let w = pose(g, t, rep, &Ator::default()).mundo(rep);
            let p = |o: Osso| Vec3::from(w[o as usize].translation);
            // No bicho, o cotovelo da pata da frente dobra para trás.
            let patas = [(CoxaE, CanelaE, PeE, 1.0), (CoxaD, CanelaD, PeD, 1.0), (BracoE, AntebracoE, MaoE, -1.0), (BracoD, AntebracoD, MaoD, -1.0)];
            for (coxa, canela, pe, lado) in patas.into_iter().take(if de_quatro(rep) { 4 } else { 2 }) {
                let frente = w[Quadril as usize].transform_vector3(vec3(0.0, 0.4 * lado, 1.0)) * lado;
                assert!((p(canela) - p(coxa).lerp(p(pe), 0.5)).dot(frente) > -0.03, "{g:?} em {t}: {canela:?} para trás no corpo {n}");
            }
        }
    }
}

#[test]
fn pendurado_pela_ponta_do_topo() {
    for (n, rep) in gente().iter().enumerate() {
        for t in quadros(Gesto::Pendurado, 3) {
            let w = pose(Gesto::Pendurado, t, rep, &Ator::default()).mundo(rep);
            assert!(w[Topo3 as usize].translation.length() < 1e-4);
            assert!(w.iter().skip(1).all(|m| m.translation.y < 1e-4), "corpo {n} em {t}: alguém passou da mão");
        }
    }
}

#[test]
fn senta_onde_deve() {
    for (n, rep) in gente().iter().enumerate() {
        let bacia = 0.135 * Porte::de(rep).ombro;
        for a in atores() {
            // Banco de 0,35 u. No volante, a origem é o assento.
            for (g, banco) in [(Gesto::Sentar, 0.35), (Gesto::Comer, 0.35), (Gesto::Pilotar, 0.0)] {
                for t in quadros(g, 4) {
                    let p = pose(g, t, rep, &a);
                    let assento = p.ponto(rep, Quadril, Vec3::ZERO).y - bacia;
                    assert!((assento - banco).abs() < 0.03, "{g:?}: senta a {assento} no corpo {n}");
                    assert!(banco == 0.0 || pisada(&p, rep, &[PeE, PeD]) > -0.02, "{g:?} em {t}: pé enterrado, corpo {n}");
                }
            }
        }
    }
}

#[test]
fn a_sopa_fica_no_nivel() {
    // Para onde abre a boca da concha, no espaço da peça.
    let boca = vec3(0.0, 0.62, 0.78);
    for rep in gente() {
        for a in atores() {
            // Do quadro 8 ao 16 ele vira a concha na boca.
            for t in quadros(Gesto::Comer, 4).filter(|t| !(8.0..16.0).contains(&(t * QPS % 24.0))) {
                let w = pose(Gesto::Comer, t, &rep, &a).mundo(&rep)[Item as usize];
                let torta = w.transform_vector3(boca).angle_between(Vec3::Y).to_degrees();
                assert!(torta < 6.0, "sopa a {torta} graus em {t}");
            }
        }
    }
}

#[test]
fn colher_passa_por_cima_da_borda() {
    // Canteiro de borda de 0,46 a 0,54 u à frente e 0,45 u de altura; a terra fica a 0,25 u.
    let atravessa = |v: Vec3| v.y < 0.44 && v.z > 0.48 && (v.z < 0.53 || v.y < 0.20);
    for (n, rep) in gente().iter().enumerate() {
        for a in atores() {
            for t in quadros(Gesto::Colher, 1) {
                let p = pose(Gesto::Colher, t, rep, &a);
                for o in [Quadril, Barriga, Peito, Cabeca, AntebracoE, AntebracoD, PeE, PeD, MaoE, MaoD] {
                    let v = if matches!(o, MaoE | MaoD) { mao(&p, rep, o) } else { p.ponto(rep, o, Vec3::ZERO) };
                    assert!(!atravessa(v), "{o:?} dentro da borda em {t}: {v} no corpo {n} com {a:?}");
                }
            }
        }
    }
}

/// O golpe tem de estar valendo no instante em que o jogo desconta a vida.
#[test]
fn a_batida_e_o_contato() {
    let quadro = 1.0 / QPS;
    for (n, rep) in gente().iter().enumerate() {
        for a in atores() {
            let em = |g: Gesto, t: f32| pose(g, t, rep, &a);
            let ponta = |g: Gesto, t: f32| em(g, t).ponto(rep, Item, Vec3::Y * 0.5);
            let bate = |g: Gesto| batida(g).unwrap() + 1e-4;
            // A lâmina passa pela frente do corpo, uma vez para cada lado.
            let corre = [0.0, duracao(Gesto::Golpear)].map(|volta| {
                let (antes, v, depois) = (ponta(Gesto::Golpear, volta + bate(Gesto::Golpear) - quadro), ponta(Gesto::Golpear, volta + bate(Gesto::Golpear)), ponta(Gesto::Golpear, volta + bate(Gesto::Golpear) + quadro));
                assert!(v.z > 0.45, "a lâmina não está à frente no corpo {n}: {v}");
                depois.x - antes.x
            });
            assert!(corre[0] > 0.3 && corre[1] < -0.3, "os dois cortes não alternam no corpo {n}: {corre:?}");
            // A estocada chega ao ponto mais longe, com a lâmina deitada.
            let longe = ponta(Gesto::Estocar, bate(Gesto::Estocar));
            let fio = em(Gesto::Estocar, bate(Gesto::Estocar)).mundo(rep)[Item as usize].transform_vector3(Vec3::Y);
            assert!(fio.z > 0.9, "a estocada aponta para {fio} no corpo {n}");
            assert!(quadros(Gesto::Estocar, 1).all(|t| ponta(Gesto::Estocar, t).z < longe.z + 0.02), "a estocada vai mais longe fora da batida no corpo {n}");
            // O escudo olha para a frente na pancada e continua erguido.
            for t in [bate(Gesto::Bloquear), 100.0] {
                let escudo = em(Gesto::Bloquear, t);
                assert!(escudo.mundo(rep)[MaoE as usize].transform_vector3(Vec3::Z).z > 0.85, "o escudo olha para o lado no corpo {n}");
                let z = mao(&escudo, rep, MaoE).z / Porte::de(rep).braco;
                assert!(z > 0.05, "o escudo está só {z} à frente no corpo {n}");
            }
            // A corda chega ao rosto e o arco aponta para a frente.
            let puxa = em(Gesto::Disparar, bate(Gesto::Disparar) - quadro);
            assert!(puxa.mundo(rep)[Item as usize].transform_vector3(Vec3::Z).z > 0.95, "o arco não aponta para a frente no corpo {n}");
            assert!(mao(&puxa, rep, MaoD).distance(puxa.ponto(rep, Boca, Vec3::ZERO)) < 0.20, "a corda não chega ao rosto no corpo {n}");
            // O feitiço sai para a frente; o botão é apertado no ponto mais longe.
            assert!(ponta(Gesto::Conjurar, bate(Gesto::Conjurar)).z > ponta(Gesto::Conjurar, bate(Gesto::Conjurar) - 2.0 * quadro).z + 0.3, "o cajado não avança no corpo {n}");
            let aperta = |t: f32| mao(&em(Gesto::Interagir, t), rep, MaoD).z;
            assert!(quadros(Gesto::Interagir, 1).all(|t| aperta(t) < aperta(bate(Gesto::Interagir)) + 0.05 * Porte::de(rep).braco), "aperta fora da batida no corpo {n}");
        }
    }
    for (n, rep) in bichos().iter().enumerate() {
        let queixada = |t: f32| pose(Gesto::Golpear, t, rep, &Ator::default()).g[Queixo as usize].to_axis_angle().1.to_degrees();
        let bate = batida(Gesto::Golpear).unwrap();
        assert!(queixada(bate - quadro) > 25.0 && queixada(bate + 1e-4) < 2.0, "o bicho {n} não fecha a boca na batida");
    }
}

#[test]
fn pula_e_pousa_na_hora() {
    for (n, rep) in gente().iter().enumerate() {
        for t in quadros(Gesto::Pular, 1) {
            let y = pisada(&pose(Gesto::Pular, t, rep, &Ator::default()), rep, &[PeE, PeD]);
            let no_ar = t > DECOLA + 0.05 && t < batida(Gesto::Pular).unwrap() - 0.05;
            assert!(if no_ar { y > 0.05 } else { (-0.02..0.05).contains(&y) }, "pé a {y} em {t} no corpo {n}");
        }
    }
}

#[test]
fn na_agua_a_cabeca_fica_de_fora() {
    for (n, rep) in gente().iter().enumerate() {
        for (g, t) in [Gesto::Nadar, Gesto::Boiar].into_iter().flat_map(|g| quadros(g, 2).map(move |t| (g, t))) {
            let p = pose(g, t, rep, &Ator::default());
            let (olho, barriga) = (p.ponto(rep, PalpebraE, Vec3::ZERO).y, p.ponto(rep, Barriga, Vec3::ZERO).y);
            assert!(olho > 0.0 && barriga < 0.05, "{g:?} em {t}: olho a {olho} e barriga a {barriga} no corpo {n}");
        }
    }
}

#[test]
fn mola_aguenta_tranco_e_sossega() {
    for rep in [padrao(), gente()[3], bichos()[0]] {
        let limpa = pose(Gesto::Parado, 0.0, &rep, &Ator::default());
        let desvio = |p: &Pose, o: Osso| p.g[o as usize].angle_between(limpa.g[o as usize]).to_degrees();
        let mut sorteio = Sorteio(3);
        let (mut molas, mut onde, mut maior) = (Molas::default(), Vec3::ZERO, 0f32);
        for k in 0..20_000 {
            // Correria, empurrão e, de vez em quando, teleporte.
            let salto = if k % 97 == 0 { 40.0 } else { sorteio.entre(0.0, 0.6) };
            onde += vec3(sorteio.entre(-1.0, 1.0), sorteio.entre(-1.0, 1.0), sorteio.entre(-1.0, 1.0)) * salto;
            let m = Affine3A::from_rotation_translation(Quat::from_rotation_y(sorteio.entre(-3.0, 3.0)), onde);
            let mut p = limpa.clone();
            seguir(&mut p, &rep, &mut molas, sorteio.entre(1.0 / 240.0, 0.1), m);
            assert!(p.g.iter().all(|q| q.is_finite()), "passo {k}");
            for o in [Topo1, Topo2, Topo3, Queixo, Solto] {
                maior = maior.max(desvio(&p, o));
                assert!(desvio(&p, o) < 90.0, "{o:?} dobrou {} no passo {k}", desvio(&p, o));
            }
        }
        assert!(maior > 20.0, "o topo mal balança: {maior}");
        for dt in [1.0 / 240.0, 1.0 / 60.0, 0.1] {
            let mut p = limpa.clone();
            for _ in 0..(4.0 / dt) as usize {
                p = limpa.clone();
                seguir(&mut p, &rep, &mut molas, dt, Affine3A::from_translation(onde));
            }
            assert!(desvio(&p, Topo3) < 0.5, "não sossega com dt {dt}: {}", desvio(&p, Topo3));
        }
    }
}

/// Gerador simples, para o teste dar sempre o mesmo resultado.
struct Sorteio(u32);
impl Sorteio {
    fn entre(&mut self, a: f32, b: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        a + (b - a) * (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}
