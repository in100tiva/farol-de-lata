//! O jogo sem janela, para conferir sem atrapalhar quem está no computador: foto de qualquer momento, ícone,
//! janela escondida que mede, e um jogador de mentira com mouse de verdade em cima da tela pronta.
use crate::acervo::Acervo;
use crate::atores::Atores;
use crate::camera::{Olhar, VISTA};
use crate::entrada::Botao;
use crate::filme::Filme;
use crate::janela::{self, Passeio};
use crate::jogo::{Fase, Jogo, montar};
use crate::sons::Sons;
use crate::{figuras, guarda, icone, sistema};
use glam::{Vec2, vec2};
use motor::gpu::Alvo;
use motor::{Cena, Gpu, Id, Motor, salvar_png};
use painel::Opcoes;
use simula::{Barco, Jeito, Mundo, Partida, Robo, Tipo, graus, rumo};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode;

/// Lê `--nome valor`.
struct Args<'a>(&'a [String]);
impl Args<'_> {
    fn tem(&self, n: &str) -> bool {
        self.0.iter().any(|a| a == n)
    }
    fn texto(&self, n: &str) -> Option<&str> {
        self.0.iter().position(|a| a == n).and_then(|k| self.0.get(k + 1)).filter(|v| !v.starts_with("--")).map(String::as_str)
    }
    fn num(&self, n: &str, padrao: f32) -> f32 {
        self.texto(n).and_then(|t| t.parse().ok()).unwrap_or(padrao)
    }
}

const DT: f32 = 1.0 / 60.0;
/// O maior passo que a janela dá: com ele o robô joga uma noite inteira em menos de um minuto.
const DEPRESSA: f32 = 0.05;
const FORMATO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// O que ajusta os modos. Fora desta lista é erro de digitação, que em silêncio custaria uma tarde.
const OPCOES: &str = "--acha --cenas --dist --escala --filme --giro --grava --medir --modelo --noite --qualidade --quadros --segundos --semente --so --t --tam --tomba --x --z";

/// `None` se a linha de comando não pede nada: é gente querendo jogar. Pedido errado não abre janela.
pub fn rodar(args: &[String]) -> Option<Result<(), String>> {
    let a = Args(args);
    type Modo = fn(&Args) -> Result<(), String>;
    let modos: [(&str, Modo); 4] = [("--foto", foto), ("--robo", robo), ("--icone", tirar_icone), ("--janela", |a| {
        motor::esperar_a_vez();
        janela::rodar(Some(Passeio::novo(a.num("--janela", 20.0))))
    })];
    let estranha = args.iter().find(|x| x.starts_with("--") && !OPCOES.split(' ').chain(modos.map(|m| m.0)).any(|o| o == *x));
    let erro = match (estranha, modos.iter().find(|m| a.tem(m.0))) {
        _ if args.is_empty() => return None,
        (None, Some(m)) => return Some(m.1(&a)),
        (Some(x), _) => format!("não conheço {x}"),
        (None, None) => "falta o modo".into(),
    };
    Some(Err(format!("{erro}. Modos: --foto <png>, --robo <pasta>, --janela <segundos>, --icone <ico>. Opções: {OPCOES}")))
}

/// Situações que valem foto, para `--acha` e para o robô.
type Acontece = fn(&Mundo) -> bool;
const SITUACOES: &[(&str, Acontece)] = &[
    ("corda", |m| m.barcos.iter().any(|b| b.corda > 0.0 && b.tipo != Tipo::Mariposa && b.p.length() < 20.0)),
    ("sino", |m| m.barcos.iter().any(|b| b.sino)),
    ("cais", |m| m.salvos > 0),
    ("cheio", |m| m.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa).count() > 2),
    ("mariposa", |m| m.barcos.iter().any(|b| b.tipo == Tipo::Mariposa && b.corda > 0.0)),
    ("manivela", |m| m.manivela > 0.0),
    ("espelho", |m| !m.reflexos().is_empty()),
    ("onda", |m| m.onda.is_some_and(|o| o.1 < 1.7)),
    ("manha", |m| m.fim.is_some()),
];
fn situacao(m: &Mundo, nome: &str) -> bool {
    SITUACOES.iter().any(|s| s.0 == nome && s.1(m))
}
/// O robô joga desde a primeira noite até a `--noite`, comprando o que dá, e nela até `--t` segundos e, com `--acha`,
/// até a situação aparecer. Devolve o mundo e o que a tela lembra dele.
fn adiantar(a: &Args) -> Result<(Mundo, Atores), String> {
    let (noite, t, acha, semente) = (a.num("--noite", 1.0).max(1.0) as usize - 1, a.num("--t", 12.0), a.texto("--acha"), a.num("--semente", 7.0) as u64);
    if acha.is_some_and(|n| SITUACOES.iter().all(|s| s.0 != n)) {
        return Err(format!("--acha sabe procurar {:?}", SITUACOES.iter().map(|s| s.0).collect::<Vec<_>>()));
    }
    let mut p = Partida::nova(semente);
    for vez in 0..60 {
        // Na noite pedida, uma vez com atenção e outra rodando a luz à toa: tem coisa que só acontece a quem não olha.
        let jeito = if p.noite < noite || vez % 2 == 0 { Jeito::Atento } else { Jeito::Girando };
        let (mut m, mut r, mut vistos) = (Mundo::novo(p.clone()), Robo::novo(jeito, semente), Atores::default());
        loop {
            if p.noite >= noite && m.t >= t && acha.is_none_or(|n| situacao(&m, n)) {
                println!("noite {}, {:.1} s, {} lanternas, {} no mar, luz a {:.0} graus", p.noite + 1, m.t, m.partida.lanternas, m.barcos.len(), m.giro);
                m.barcos.iter().for_each(|b| println!("  {:?} em --x {:.1} --z {:.1}, proa a {:.0} graus", b.tipo, b.p.x, b.p.y, b.giro));
                return Ok((m, vistos));
            }
            if m.fim.is_some() {
                break;
            }
            r.passo(&mut m, DT);
            m.passar(DT);
            for e in std::mem::take(&mut m.eventos) {
                vistos.evento(&e);
            }
            vistos.passar(DT, &m);
        }
        p = if p.noite < noite { m.amanhecer() } else { Partida { derrotas: p.derrotas + 1, ..p } };
        if let Some(q) = p.bancada().into_iter().find(|q| p.lanternas >= p.custo(*q)) {
            p.comprar(q);
        }
    }
    Err(format!("não achei {} depois de {t} s na noite {}", acha.unwrap_or("nada"), noite + 1))
}

fn foto(a: &Args) -> Result<(), String> {
    let t0 = Instant::now();
    let mut r = Jogador::novo(a, false)?;
    r.espera();
    println!("{}, pronto em {:.2?}", r.j.mt.gpu.nome(), t0.elapsed());
    let (m, vistos) = adiantar(a)?;
    r.j.jogar(m.partida.clone());
    r.j.atores = vistos;
    // A luz fica onde o robô deixou, e não debaixo de um mouse que não existe.
    (r.j.m, r.j.dentro) = (m, false);
    let olhar = Olhar { alvo: vec2(a.num("--x", VISTA.alvo.x), a.num("--z", VISTA.alvo.y)), dist: a.num("--dist", VISTA.dist), giro: a.num("--giro", VISTA.giro), inclina: a.num("--tomba", VISTA.inclina) };
    // Um tempo de verdade, para a cor subir e a fumaça aparecer.
    for _ in 0..(a.num("--segundos", 0.5) / DT).max(1.0) as u32 {
        r.j.orb.pular(olhar);
        r.quadro(DT);
    }
    r.j.orb.pular(olhar);
    let (w, h) = (r.alvo.w, r.alvo.h);
    r.j.mt.tamanho(w, h, a.num("--escala", 1.0));
    let cena = r.j.cena(DT, 0.0);
    let px = r.j.mt.foto(&cena, a.num("--quadros", 24.0) as u32);
    let c = r.j.mt.contagem;
    println!("{} corpos, {} luzes, {} partículas; {} mil triângulos + {} mil de sombra, {} desenhos", cena.corpos.len(), cena.lampadas.len(), cena.particulas.len(), c.triangulos / 1000, c.triangulos_sombra / 1000, c.desenhos);
    if let (true, Some(ac)) = (a.tem("--medir"), &r.j.acervo) {
        medir(&mut r.j.mt, &cena, ac);
    }
    let arq = a.texto("--foto").unwrap_or("foto.png");
    let _ = std::fs::create_dir_all(Path::new(arq).parent().unwrap_or(Path::new("")));
    salvar_png(Path::new(arq), w, h, &px).map_err(|e| format!("{arq}: {e}"))?;
    println!("{arq} ({:.1?} no total)", t0.elapsed());
    Ok(())
}

fn tirar_icone(a: &Args) -> Result<(), String> {
    let mut r = Jogador::novo(a, false)?;
    r.espera();
    let (arq, modelo) = (a.texto("--icone").unwrap_or("icone.ico"), a.texto("--modelo").unwrap_or("pesqueiro1"));
    let olhar = painel::Olhar { giro: a.num("--giro", 58.0), inclina: a.num("--tomba", 22.0), fov: 18.0 };
    let px = r.j.acervo.as_ref().and_then(|ac| figuras::retrato(&mut r.j.mt, ac, modelo, olhar)).ok_or(format!("não há modelo {modelo}"))?;
    icone::gravar(arq, &px, tela::CELULA as usize).map_err(|e| format!("{arq}: {e}"))
}

/// Quanto custa cada passe da placa, quem pesa na cena e quanto se ganha tirando cada parte.
fn medir(mt: &mut Motor, cena: &Cena, a: &Acervo) {
    let alvo = mt.gpu.alvo("medida", mt.w, mt.h, FORMATO);
    let rodar = |mt: &mut Motor, c: &Cena, nome: &str| {
        let mut passes: Vec<(&str, Vec<f32>)> = vec![];
        for _ in 0..60 {
            mt.desenhar(c, &alvo.v, |_, _, _| {});
            let _ = mt.gpu.dev.poll(wgpu::PollType::wait_indefinitely());
            passes.resize(mt.relogio.ms.len(), ("", vec![]));
            for (p, m) in passes.iter_mut().zip(&mt.relogio.ms) {
                p.0 = m.0;
                p.1.push(m.1);
            }
        }
        // Outros programas usam a mesma placa: o quarto mais rápido das medidas é o que vale.
        passes.iter_mut().for_each(|p| p.1.sort_by(f32::total_cmp));
        let cada: Vec<(&str, f32)> = passes.iter().map(|(n, v)| (*n, v[v.len() / 4])).collect();
        let texto: Vec<String> = cada.iter().map(|(n, v)| format!("{n} {v:.2}")).collect();
        println!("{nome:>10}: {:5.2} ms, {} mil tri | {}", cada.iter().map(|p| p.1).sum::<f32>(), mt.contagem.triangulos / 1000, texto.join(", "));
    };
    rodar(mt, cena, "tudo");
    let mut peso: HashMap<Id, (u32, u32)> = HashMap::new();
    for b in &cena.corpos {
        let (i, esc) = (mt.reserva.de(b.malha), b.m.matrix3.x_axis.length());
        let n = mt.versao(&cena.camera, b.m.transform_point3(i.centro), i.raio * esc, esc, &cena.clima);
        let p = peso.entry(b.malha).or_default();
        *p = (p.0 + 1, p.1 + i.lods[n].n / 3);
    }
    let mut l: Vec<_> = peso.into_iter().collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.1.1));
    l.iter().take(8).for_each(|(id, (copias, tri))| println!("  {tri:>7} tri em {copias} x {}", a.nome(*id)));
    rodar(mt, &Cena { corpos: vec![], ..cena.clone() }, "sem peças");
    rodar(mt, &Cena { lampadas: vec![], ..cena.clone() }, "sem luzes");
    rodar(mt, &Cena { particulas: vec![], ..cena.clone() }, "sem chuva");
}

/// Um jogador de mentira com mouse de verdade: aponta, clica e segura em cima da tela pronta.
struct Jogador {
    j: Jogo,
    alvo: Alvo,
    pasta: PathBuf,
    semente: u64,
    n: u32,
    /// Só grava as fotos com este pedaço no nome.
    so: Option<String>,
    falhas: Vec<String>,
    filme: Option<Filme>,
}

impl Jogador {
    fn novo(a: &Args, grava: bool) -> Result<Jogador, String> {
        let gpu = Gpu::sem_janela()?;
        let (w, h) = a.texto("--tam").and_then(|t| t.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1280, 720));
        let (alvo, op) = (gpu.alvo("tela", w, h, FORMATO), Opcoes { qualidade: a.num("--qualidade", 1.0) as u8, ..Opcoes::default() }.no_limite());
        let mut j = Jogo::novo(montar(gpu, FORMATO, w, h, &op), op, false, grava);
        j.e.px = vec2(w as f32, h as f32) * 0.5;
        Ok(Jogador { j, alvo, pasta: PathBuf::from(a.texto("--robo").unwrap_or(".")), semente: a.num("--semente", 7.0) as u64, n: 0, so: a.texto("--so").map(str::to_string), falhas: vec![], filme: None })
    }

    fn quadro(&mut self, dt: f32) {
        self.j.quadro(dt, &self.alvo.v);
        // Sem janela ninguém segura o ritmo: sem esperar, os quadros se empilham na memória da placa.
        let _ = self.j.mt.gpu.dev.poll(wgpu::PollType::wait_indefinitely());
        let Some(f) = &mut self.filme else { return };
        // Por estas linhas `ferramentas/ouvir.mjs` acha cada acontecimento no som do filme.
        self.j.houve.iter().for_each(|ev| println!("EV {:.2} {ev:?}", f.agora()));
        let n = f.vez(dt);
        if n > 0 {
            let px = self.j.mt.gpu.ler_pixels(&self.alvo);
            if let Err(e) = (0..n).try_for_each(|_| f.quadro(&px)) {
                self.falhas.push(format!("filme: {e}"));
                self.filme = None;
            }
        }
    }
    fn anda(&mut self, segundos: f32) {
        // Espera longa anda a 30 quadros por segundo: o jogo tem que aguentar, e o robô acaba antes.
        let dt = if segundos > 0.45 { DT * 2.0 } else { DT };
        (0..(segundos / dt).round().max(1.0) as u32).for_each(|_| self.quadro(dt));
    }
    /// Começa a filmar, com som, sem que nada toque no computador.
    fn filmar(&mut self, arq: &str) -> Result<(), String> {
        let (som, mesa) = som::Som::para_filme();
        self.filme = Some(Filme::novo(arq, self.alvo.w, self.alvo.h, mesa)?);
        self.j.sons = Sons::com(Some(som));
        self.j.sons.volumes(&self.j.op);
        Ok(())
    }
    /// Deixa modelos e figuras ficarem prontos.
    fn espera(&mut self) {
        while self.j.esperando() {
            self.quadro(DT);
            if self.j.sair {
                eprintln!("um modelo quebrou ao ser esculpido: o motivo está logo acima");
                std::process::exit(1);
            }
            std::thread::sleep(Duration::from_millis(4));
        }
    }
    /// Fotografa a tela como o jogador vê, com a interface.
    fn foto(&mut self, nome: &str) {
        self.n += 1;
        if self.so.as_ref().is_some_and(|s| !nome.contains(s.as_str())) {
            return;
        }
        let px = self.j.mt.gpu.ler_pixels(&self.alvo);
        let arq = self.pasta.join(format!("{:02}_{nome}.png", self.n));
        match salvar_png(&arq, self.alvo.w, self.alvo.h, &px) {
            Ok(()) => println!("{}", arq.display()),
            Err(e) => self.falhas.push(format!("{nome}: {e}")),
        }
    }
    fn confere(&mut self, deu: bool, o_que: &str) {
        println!("{} {o_que}", if deu { "ok   " } else { "FALHA" });
        if !deu {
            self.falhas.push(o_que.into());
        }
    }

    /// Leva o mouse até um pixel sem pular.
    fn leva(&mut self, px: Vec2, segundos: f32) {
        let (de, n) = (self.j.e.px, (segundos / DT).ceil().max(1.0));
        for k in 1..=n as u32 {
            self.j.e.px = de.lerp(px, k as f32 / n);
            self.quadro(DT);
        }
    }
    fn clica(&mut self) {
        for desce in [true, false] {
            self.j.e.esq = Botao { apertou: desce, soltou: !desce, segura: desce };
            self.anda(0.05);
        }
    }
    /// Aperta um botão, régua ou chave da interface pelo que está escrito nele.
    fn aperta(&mut self, rotulo: &str) {
        match painel::onde(&mut self.j.tela, rotulo) {
            Some(p) => {
                self.leva(p * self.j.tela.k, 0.15);
                self.clica();
                // A tela que abriu leva um instante para ouvir.
                self.anda(0.4);
            }
            None => self.confere(false, &format!("há um botão \"{rotulo}\" na tela")),
        }
    }
    fn tecla(&mut self, k: KeyCode, segundos: f32) {
        self.j.tecla(k);
        self.anda(segundos);
    }

    /// Segura o mouse em cima de `onde`, que anda, até `ate` valer. `false` = o tempo acabou antes.
    fn ilumina(&mut self, limite: f32, onde: impl Fn(&Mundo) -> Option<Vec2>, ate: impl Fn(&Mundo) -> bool) -> bool {
        for _ in 0..(limite / DT) as u32 {
            if ate(&self.j.m) {
                return true;
            }
            if let Some(p) = onde(&self.j.m) {
                self.j.aponta(p);
            }
            self.quadro(DT);
        }
        ate(&self.j.m)
    }
    /// A noite até o fim, com a cabeça do robô e a mão de gente. Fotografa a primeira vez de cada situação.
    fn joga(&mut self, mut fotos: Vec<&str>) {
        let (mut r, mut vem) = (Robo::novo(Jeito::Atento, self.semente), None);
        while self.j.m.fim.is_none() {
            // No filme e antes da foto o passo é o do jogo: no da pressa, chuva e faísca saem tracejadas e o som se desencontra.
            let dt = if vem.is_some() || self.filme.is_some() { DT } else { DEPRESSA };
            self.j.robo(&mut r, dt);
            self.quadro(dt);
            if vem.is_none() {
                // Um pouco depois de começar, a coisa já se vê.
                vem = fotos.iter().position(|n| situacao(&self.j.m, n)).map(|k| (fotos.remove(k), self.j.m.t + 0.8));
            }
            if let Some((nome, _)) = vem.filter(|v| self.j.m.t >= v.1) {
                vem = None;
                self.foto(nome);
            }
        }
        let m = &self.j.m;
        println!("      noite {}: {} salvos, {} perdidos, {} lanternas", m.partida.noite + 1, m.salvos, m.perdidos, m.partida.lanternas);
    }
    /// Partida nova, sempre a mesma: uma foto pode ser comparada com a de ontem.
    fn comeca(&mut self) {
        self.j.jogar(Partida::nova(self.semente));
        self.anda(1.2);
    }
}

fn barco(m: &Mundo, id: u32) -> Option<Barco> {
    m.barcos.iter().find(|b| b.id == id).copied()
}
fn mariposa(m: &Mundo) -> Option<Barco> {
    m.barcos.iter().find(|b| b.tipo == Tipo::Mariposa).copied()
}

/// Cada cena roda sozinha: `--cenas noites,pausa`. Uma nova é uma função e uma linha aqui.
type Encena = fn(&mut Jogador);
const CENAS: &[(&str, Encena)] = &[("titulo", Jogador::titulo), ("noites", Jogador::noites), ("pedra", Jogador::pedra), ("mariposa", Jogador::mariposa), ("perdeu", Jogador::perdeu), ("pausa", Jogador::pausa), ("disco", Jogador::disco)];

fn robo(a: &Args) -> Result<(), String> {
    let (t0, grava) = (Instant::now(), a.tem("--grava"));
    let pedidas: Vec<&str> = a.texto("--cenas").map_or(vec![], |c| c.split(',').collect());
    if let Some(n) = pedidas.iter().find(|n| CENAS.iter().all(|c| c.0 != **n)) {
        return Err(format!("não há cena {n}. Há {:?}", CENAS.iter().map(|c| c.0).collect::<Vec<_>>()));
    }
    let mut r = Jogador::novo(a, grava)?;
    std::fs::create_dir_all(&r.pasta).map_err(|e| e.to_string())?;
    r.anda(0.1);
    r.foto("carregando");
    r.espera();
    println!("abriu em {:.2?}", t0.elapsed());
    if let Some(arq) = a.texto("--filme") {
        r.filmar(arq)?;
    }
    for (nome, cena) in CENAS.iter().filter(|c| pedidas.is_empty() || pedidas.contains(&c.0)) {
        println!("--- {nome}");
        // Esta mexe na partida que está na pasta `dados`: só com licença.
        if *nome == "disco" && !grava {
            println!("só com --grava");
            continue;
        }
        cena(&mut r);
    }
    if let Some(Err(e)) = r.filme.take().map(Filme::fechar) {
        r.falhas.push(e);
    }
    // Quanto custa um quadro inteiro, esperando a placa terminar cada um.
    if a.tem("--medir") {
        r.comeca();
        let mut v: Vec<f32> = (0..240).map(|_| (Instant::now(), r.quadro(DT)).0.elapsed().as_secs_f32() * 1000.0).collect();
        v.sort_by(f32::total_cmp);
        println!("quadro em {}x{}: meio {:.1} ms, 95% até {:.1} ms, pior {:.1} ms", r.alvo.w, r.alvo.h, v[120], v[228], v[239]);
    }
    println!("robô terminou em {:.1?}", t0.elapsed());
    if r.falhas.is_empty() { Ok(()) } else { Err(format!("{} falhas: {}", r.falhas.len(), r.falhas.join("; "))) }
}

// ---------- as cenas ----------

impl Jogador {
    fn titulo(&mut self) {
        self.anda(3.0);
        self.foto("titulo");
        self.aperta("Opções");
        self.foto("titulo_opcoes");
        self.tecla(KeyCode::Escape, 0.4);
        self.aperta("Novo jogo");
        // Com jogo guardado, ele pergunta antes.
        if painel::onde(&mut self.j.tela, "Começar outro").is_some() {
            // O segundo clique de um clique duplo não pode apagar o jogo de ninguém.
            self.clica();
            self.confere(matches!(self.j.fase, Fase::Titulo), "clique duplo em Novo jogo não passa pela pergunta");
            self.anda(0.4);
            self.aperta("Começar outro");
        }
        self.anda(1.5);
        self.confere(matches!(self.j.fase, Fase::Partida) && self.j.m.fim.is_none(), "o botão Novo jogo começa a noite");
    }

    /// Os cinco primeiros minutos de docs/desenho.md: as batidas do começo à mão, o resto com a cabeça do robô.
    fn noites(&mut self) {
        self.comeca();
        self.ilumina(3.0, |_| Some(vec2(-9.0, 10.0)), |m| m.t > 4.0);
        self.foto("mar_preto");
        let (no_barco, longe) = (|m: &Mundo| barco(m, 0).map(|b| b.p), |m: &Mundo| barco(m, 0).map(|b| -b.p));
        let deu = self.ilumina(4.0, no_barco, |m| barco(m, 0).is_some_and(|b| b.luz > 0.35));
        self.foto("a_luz_mostra_a_cor");
        self.confere(deu && barco(&self.j.m, 0).is_some_and(|b| b.visto && b.corda == 0.0), "a luz que passa mostra a cor e ainda não dá corda");
        let deu = self.ilumina(3.0, no_barco, |m| barco(m, 0).is_some_and(|b| b.corda > 0.0));
        self.ilumina(0.5, no_barco, |_| false);
        self.foto("deu_corda");
        self.confere(deu, "um segundo de luz parada dá corda");
        let giro = barco(&self.j.m, 0).map_or(0.0, |b| b.giro);
        let deu = self.ilumina(10.0, longe, |m| barco(m, 0).is_some_and(|b| b.corda == 0.0));
        self.ilumina(1.0, longe, |_| false);
        self.foto("esqueceu");
        self.confere(deu, "sem luz o barco esquece em oito segundos");
        self.confere(barco(&self.j.m, 0).is_none_or(|b| b.giro != giro), "sem corda ele vai para onde o vento quer");
        self.joga(vec!["cais", "sino", "cheio"]);
        self.confere(self.j.m.fim == Some(true), "a primeira noite se ganha com o mouse");
        self.anda(2.8);
        self.foto("amanhece");
        self.anda(2.0);
        self.foto("bancada");

        let antes = self.j.partida.clone();
        self.confere(antes.noite == 1 && antes.bancada().len() == 3, "a manhã oferece três peças");
        match antes.bancada().into_iter().find(|q| antes.lanternas >= antes.custo(*q)) {
            Some(q) => {
                self.aperta(&format!("{q:?}"));
                let p = &self.j.partida;
                let certo = p.nivel(q) == 1 && p.lanternas == antes.lanternas - antes.custo(q);
                self.foto("levou_a_peca");
                self.confere(certo, "a peça é paga com lanternas da parede");
            }
            None => self.confere(false, "as lanternas da primeira noite pagam uma peça"),
        }
        self.aperta("Próxima noite");
        self.confere(self.j.m.partida.noite == 1 && self.j.m.fim.is_none(), "a segunda noite começa");

        self.ilumina(14.0, |m| mariposa(m).map(|b| rumo(graus(b.p) + 80.0) * 14.0), |m| mariposa(m).is_some_and(|b| b.p.length() < 25.0));
        self.foto("duas_luzes_iguais");
        let nela = |m: &Mundo| mariposa(m).map(|b| b.p);
        self.ilumina(3.0, nela, |m| mariposa(m).is_some_and(|b| b.luz > 0.7));
        self.foto("a_cor_nao_vem");
        let deu = self.ilumina(2.0, nela, |m| mariposa(m).is_some_and(|b| b.corda > 0.0));
        self.ilumina(0.8, nela, |_| false);
        self.foto("sao_asas");
        self.confere(deu, "a luz parada acorda a mariposa");
        self.joga(vec!["cheio", "manivela"]);
        self.anda(2.8);
        self.foto("a_noite_inteira");
        self.anda(2.0);
        self.foto("segunda_manha");
        self.confere(self.j.partida.noite == 2, "a segunda noite se ganha com o mouse");
    }

    /// Um barco com corda a caminho do farol e uma pedra no meio. Na primeira noite ele só raspa. Na segunda, no escuro ele bate; com luz nela,
    /// desvia.
    fn pedra(&mut self) {
        let id = 90;
        for (noite, acende) in [(0, false), (1, false), (1, true)] {
            self.j.jogar(Partida { noite, ..Partida::nova(self.semente) });
            // O barco da cena toma o lugar do primeiro da noite.
            self.ilumina(3.0, |_| None, |m| !m.barcos.is_empty());
            let m = &mut self.j.m;
            let Some(o) = m.pedras.iter().filter(|o| o.p.length() < 20.0).max_by(|a, b| a.raio.total_cmp(&b.raio)).copied() else { return };
            let p = o.p + o.p.normalize_or(Vec2::Y) * 7.0;
            m.barcos = vec![Barco { id, tipo: Tipo::Pesqueiro, p, giro: graus(-p), corda: 30.0, luz: 0.0, visto: true, demora: 0.0, sino: false, calma: 0.0, raspou: 0.0 }];
            let onde = move |_: &Mundo| Some(if acende { o.p } else { -o.p });
            let sino = self.ilumina(8.0, onde, |m| m.barcos.iter().any(|b| b.sino));
            if !acende {
                self.ilumina(0.8, onde, |_| false);
                self.foto("sino");
                self.confere(sino, "o sino toca antes da pedra");
            }
            let encostou = move |m: &Mundo| barco(m, id).is_none_or(|b| b.casco(o.p).distance(o.p) < o.raio + b.tipo.raio() * 0.8 + 0.05);
            let passou = move |m: &Mundo| barco(m, id).is_none_or(|b| b.p.length() < o.p.length() - o.raio);
            if !acende {
                self.ilumina(9.0, onde, encostou);
                self.ilumina(0.25, onde, |_| false);
                self.foto(if noite == 0 { "raspou" } else { "bateu" });
            }
            self.ilumina(9.0, onde, passou);
            let (perdidos, vivo) = (self.j.m.perdidos, barco(&self.j.m, id).is_some());
            match (noite, acende) {
                (0, _) => self.confere(vivo && perdidos == 0, "a primeira batida do jogo só raspa"),
                (_, false) => self.confere(!vivo && perdidos == 1, "no escuro o barco bate"),
                (_, true) => {
                    self.foto("desviou");
                    self.confere(vivo && perdidos == 0, "com luz na pedra ele desvia");
                }
            }
        }
    }

    /// Ela acorda com a luz parada, voa para a lâmpada, tapa e leva três lanternas. A manivela acende de novo.
    fn mariposa(&mut self) {
        self.j.jogar(Partida { noite: 1, lanternas: 7, ..Partida::nova(self.semente) });
        self.anda(1.0);
        let p = rumo(70.0) * 17.0;
        self.j.m.barcos.push(Barco { id: 90, tipo: Tipo::Mariposa, p, giro: 200.0, corda: 0.0, luz: 0.0, visto: false, demora: 0.0, sino: false, calma: 0.0, raspou: 0.0 });
        let nela = |m: &Mundo| barco(m, 90).map(|b| b.p);
        self.ilumina(3.0, nela, |m| barco(m, 90).is_some_and(|b| b.corda > 0.0));
        // Luz fora dela por quatro segundos, e ela desiste.
        let deu = self.ilumina(6.0, |m| nela(m).map(|p| -p), |m| barco(m, 90).is_some_and(|b| b.corda == 0.0));
        self.confere(deu, "sem luz por perto a mariposa pousa de novo");
        self.ilumina(12.0, nela, |m| barco(m, 90).is_some_and(|b| b.p.length() < 9.0 && b.corda > 0.0));
        self.foto("mariposa_vem");
        self.ilumina(6.0, nela, |m| m.manivela > 0.0);
        self.anda(0.6);
        self.foto("lampada_tapada");
        self.confere(self.j.m.cobertas == 1 && self.j.m.partida.lanternas == 4 && !self.j.m.acesa(), "ela tapa a luz e leva três lanternas");
        let falta = self.j.m.manivela;
        self.anda(1.0);
        self.confere(self.j.m.manivela == falta, "mouse parado não dá manivela");
        for k in 0..300 {
            self.j.e.px.x += if k / 12 % 2 == 0 { 9.0 } else { -9.0 };
            self.quadro(DT);
            if k == 150 {
                self.foto("manivela");
            }
        }
        self.confere(self.j.m.acesa(), "mexer o mouse por quatro segundos acende a lâmpada");
        self.foto("acendeu");
    }

    fn perdeu(&mut self) {
        self.j.jogar(Partida { noite: 1, lanternas: 5, ..Partida::nova(self.semente) });
        self.anda(0.5);
        (self.j.m.t, self.j.m.salvos, self.j.m.perdidos) = (self.j.m.noite.dura - 0.3, 5, 3);
        self.j.m.barcos.clear();
        self.anda(5.0);
        self.foto("perdeu");
        self.confere(self.j.m.fim == Some(false) && self.j.partida.noite == 1, "perder barcos demais repete a noite");
        // Sem mouse e sem seta: o Enter aperta o botão principal.
        self.tecla(KeyCode::Enter, 0.6);
        self.confere(self.j.m.fim.is_none() && self.j.m.partida.derrotas == 1, "Enter repete a noite, com um barco de folga a mais");
    }

    fn pausa(&mut self) {
        self.comeca();
        self.tecla(KeyCode::Space, 0.5);
        self.foto("pausa");
        let t = self.j.m.t;
        for rotulo in ["Opções", "Música", "Linda", "Tela cheia"] {
            self.aperta(rotulo);
        }
        self.foto("opcoes");
        let op = &self.j.op;
        self.confere((op.volumes[1] - 0.5).abs() < 0.06 && op.qualidade == 2 && op.tela_cheia, "régua, escolha e chave mudam as opções");
        if let Some(p) = painel::onde(&mut self.j.tela, "Música") {
            self.leva(p * self.j.tela.k, 0.15);
            self.j.dentro = false;
            self.quadro(DT);
            self.confere(self.j.tela.livre, "fora da janela o mouse não está em cima de nada");
            self.j.e.esq = Botao { apertou: true, segura: true, soltou: false };
            self.quadro(DT);
            self.j.e.px.x = self.alvo.w as f32 + 40.0;
            self.quadro(DT);
            self.j.e.esq = Botao { soltou: true, ..Default::default() };
            self.quadro(DT);
            self.confere(self.j.op.volumes[1] == 1.0, "a régua segue a mão que saiu da janela com o botão apertado");
            self.j.dentro = true;
        }
        self.aperta("Pronto");
        self.confere(self.j.m.t == t, "a pausa para o tempo");
        // O teclado faz o mesmo que o mouse: o primeiro botão da lista volta ao jogo.
        self.tecla(KeyCode::ArrowDown, 0.2);
        self.tecla(KeyCode::Enter, 0.4);
        self.confere(!self.j.painel.parado(), "setas e Enter voltam ao jogo");
        self.tecla(KeyCode::Space, 0.3);
        let parou = self.j.painel.parado();
        self.tecla(KeyCode::Space, 0.3);
        self.confere(parou && !self.j.painel.parado(), "Espaço pausa e Espaço volta");
        self.j.largar();
        self.confere(self.j.painel.parado(), "ir para outra janela pausa");
        self.tecla(KeyCode::Escape, 0.3);
        self.j.op = Opcoes { qualidade: 1, ..Opcoes::default() };
        self.j.redimensionar(self.alvo.w, self.alvo.h);
        self.tecla(KeyCode::KeyF, 0.5);
        self.foto("modo_foto");
        let t = self.j.m.t;
        self.anda(0.3);
        self.confere(self.j.foto && self.j.m.t == t, "no modo foto o mundo para");
        self.tecla(KeyCode::Escape, 0.2);
        self.confere(!self.j.foto, "Esc sai do modo foto");
    }

    /// Guardar, sair e voltar, foto em disco, disco que recusa e arquivo cortado ao meio.
    fn disco(&mut self) {
        // O que já havia na pasta continua lá, com outro nome.
        guarda::aposentar_partida();
        let partida = guarda::pasta().join("partida.json");
        // Uma manhã de verdade, para o jogo gravar sozinho.
        let amanhece = |r: &mut Jogador, noite: usize, lanternas: u32| {
            r.j.jogar(Partida { noite, lanternas, ..Partida::nova(r.semente) });
            r.anda(0.3);
            r.j.m.t = r.j.m.noite.dura - 0.1;
            r.anda(4.8);
        };
        amanhece(self, 0, 9);
        self.aperta("Ir para o título");
        self.anda(0.8);
        self.foto("titulo_com_jogo");
        self.aperta("Continuar");
        self.anda(4.6);
        self.foto("continua_na_bancada");
        self.confere(self.j.partida.noite == 1 && self.j.partida.lanternas == 9 && self.j.m.fim.is_some(), "o jogo guardado volta para a bancada");
        self.aperta("Próxima noite");

        let conta = || std::fs::read_dir(guarda::pasta().join("fotos")).map_or(0, Iterator::count);
        let fotos = conta();
        self.tecla(KeyCode::KeyF, 0.3);
        self.clica();
        self.tecla(KeyCode::KeyF, 0.3);
        self.confere(conta() == fotos + 1, "o clique no modo foto grava a imagem");

        // Uma pasta com o nome do arquivo novo impede o jogo de criar ele.
        let muro = partida.with_extension("json.tmp");
        let _ = std::fs::create_dir(&muro);
        self.tecla(KeyCode::Space, 0.4);
        self.aperta("Sair do jogo");
        self.foto("disco_recusa");
        self.confere(!self.j.sair && !self.j.painel.parado() && self.j.painel.avisa("não foi salvo"), "partida que não grava segura a saída e mostra o aviso");
        self.j.fechar();
        let saiu = std::mem::take(&mut self.j.sair);
        self.confere(saiu, "quem manda sair de novo sai");
        // O disco volta, e ir para outra janela grava. Depois ele falha de novo.
        let _ = std::fs::remove_dir(&muro);
        self.j.largar();
        while !self.j.discos.is_empty() {
            self.anda(DT);
        }
        let _ = std::fs::create_dir(&muro);
        self.j.fechar();
        let saiu = std::mem::take(&mut self.j.sair);
        self.confere(!saiu, "disco que volta e falha de novo segura a saída de novo");
        // Já são dois avisos na fila, o de sair e o da gravação que falha ao amanhecer: a manhã só abre depois deles.
        self.j.m.t = self.j.m.noite.dura - 0.1;
        self.anda(9.5);
        self.aperta("Ir para o título");
        self.anda(0.5);
        self.foto("disco_recusa_no_fim");
        let livre = painel::onde(&mut self.j.tela, "Ir para o título").is_none();
        self.confere(livre && matches!(self.j.fase, Fase::Partida) && self.j.painel.avisa("não foi salvo"), "de manhã a recusa do disco também se lê");
        let _ = std::fs::remove_dir(muro);

        // Mais uma manhã gravada, e o arquivo dela cortado ao meio.
        amanhece(self, 1, 12);
        self.aperta("Ir para o título");
        self.anda(0.8);
        let hoje = std::fs::read(&partida).unwrap_or_default();
        let _ = std::fs::write(&partida, &hoje[..hoje.len() / 2]);
        self.aperta("Continuar");
        self.foto("volta_da_anterior");
        self.confere(self.j.partida.noite == 1 && self.j.partida.lanternas == 9 && self.j.painel.avisa("não abriu"), "arquivo cortado abre a manhã anterior, e o jogo diz que é ela");
        let _ = std::fs::write(&partida, &hoje);

        // Inteira de novo, é ela que volta: sair não grava por cima, porque nela se jogou mais do que na manhã anterior. O aviso se lê antes de
        // a manhã abrir.
        self.anda(10.0);
        self.aperta("Ir para o título");
        self.anda(0.8);
        let ficou = std::fs::read(&partida).is_ok_and(|t| t == hoje);
        self.confere(ficou && self.j.resumo.is_some_and(|r| r.noite == 3), "a manhã mais adiante fica no disco, e é ela que o título mostra");
        // Com o título aberto ela se prende (há uma pasta no lugar dela, e nenhuma cópia): o botão continua lá e serve quando ela se solta.
        let _ = std::fs::remove_file(partida.with_file_name("partida-ontem.json"));
        let _ = std::fs::remove_file(&partida);
        let _ = std::fs::create_dir(&partida);
        let avisos = sistema::AVISOS.load(Relaxed);
        self.aperta("Continuar");
        let avisou = sistema::AVISOS.load(Relaxed) == avisos + 1;
        self.confere(avisou && matches!(self.j.fase, Fase::Titulo), "partida que não se deixa ler diz por que não abre");
        let avisou = guarda::resumo().is_none() && sistema::AVISOS.load(Relaxed) == avisos + 2;
        self.confere(avisou, "e quem abre o jogo com ela assim também fica sabendo");
        // Prendeu logo depois de gravada: o título não acha partida nenhuma, e o botão fica do mesmo jeito.
        self.j.ir_ao_titulo();
        self.anda(0.8);
        let _ = std::fs::remove_dir(&partida);
        let _ = std::fs::write(&partida, &hoje);
        self.aperta("Continuar");
        self.confere(self.j.partida.noite == 2 && self.j.partida.lanternas == 12, "e abre quando se solta");
        // Se o jogo abriu com ela presa, o título só oferece jogo novo. Ela já se soltou: o botão mostra ela, e não tira do caminho.
        self.anda(4.6);
        self.aperta("Ir para o título");
        self.anda(0.8);
        self.j.resumo = None;
        self.anda(0.2);
        self.aperta("Novo jogo");
        let mostra = painel::onde(&mut self.j.tela, "Continuar").is_some() && matches!(self.j.fase, Fase::Titulo);
        self.confere(mostra && guarda::abrir_partida().is_some_and(|r| r.is_ok_and(|(p, _)| p.noite == 2)), "partida que se soltou não sai do caminho sem perguntar");
        guarda::aposentar_partida();
        self.aperta("Continuar");
        let some = painel::onde(&mut self.j.tela, "Continuar").is_none();
        self.confere(some, "sem arquivo nenhum, o botão Continuar sai do título");
    }
}
