//! Fotografa cada tela da interface por cima de uma cena, sem abrir janela.
//!
//! ```text
//! cargo run -p painel --example ver_painel              todas as telas
//! cargo run -p painel --example ver_painel -- pausa manha    só as que têm isto no nome; --prefixo antes_ não grava por cima
//! ```
//!
//! Ao lado de cada foto saem as peças de um quadro, o tempo dele no processador (montar + enviar) e na placa, e a letra de
//! menor contraste com o fundo dela.
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
use motor::{Camera, Cena, Clima, Motor, Reserva, clima, salvar_png};
use painel::{Olhar, Opcoes, Painel, Pedido, Resumo, Vista, figura};
use simula::{Evento, Mundo, Partida, Tipo};
use std::time::Instant;
use tela::{CELULA, Rato, Tela};

const DT: f32 = 1.0 / 60.0;
const FULL: (u32, u32, f32) = (1920, 1080, 1.0);
const HD: (u32, u32, f32) = (1280, 720, 1.0);
const HD_GG: (u32, u32, f32) = (1280, 720, 1.4);
/// A janela com menos espaço de todas: tela antiga com a interface no maior tamanho.
const ESTREITO: (u32, u32, f32) = (1024, 768, 1.4);

/// O que a mão faz com o botão deste rótulo, ou com o teclado.
#[derive(Clone, Copy)]
enum Mao {
    Sobre(&'static str),
    Clica(&'static str),
    Segura(&'static str),
    Seta(f32, f32),
    Enter,
}
use Mao::*;
/// Em que segundo cada gesto começa.
type Roteiro<'a> = &'a [(f32, Mao)];

struct Prova {
    mt: Motor,
    t: Tela,
    fundos: Vec<((u32, u32), Vec<u8>)>,
    so: Vec<String>,
}

impl Prova {
    /// Roda `segundos` de quadros e fotografa o último em cima do fundo.
    fn tirar(&mut self, nome: &str, (w, h, tam): (u32, u32, f32), segundos: f32, mao: Roteiro, mut quadro: impl FnMut(&mut Tela) -> Vec<Pedido>) {
        if !self.so.is_empty() && !self.so.iter().any(|s| nome.contains(s.as_str())) {
            return;
        }
        let (n, mut p, mut pedidos, mut gasto, mut pior) = ((segundos / DT) as u32, Vec2::splat(-100.0), vec![], 0.0, 0.0f64);
        for i in 0..n {
            let mut r = Rato::default();
            if let Some((desde, gesto)) = mao.iter().rev().find(|m| m.0 <= i as f32 * DT) {
                let k = ((i as f32 * DT - desde) / DT).round() as u32;
                if let Sobre(s) | Clica(s) | Segura(s) = gesto {
                    p = painel::onde(&mut self.t, s).unwrap_or(p);
                }
                match gesto {
                    Sobre(_) => {}
                    Clica(_) => (r.apertou, r.segura, r.soltou) = (k == 6, (6..9).contains(&k), k == 9),
                    Segura(_) => (r.apertou, r.segura) = (k == 6, k >= 6),
                    Seta(x, y) => r.anda = if k == 0 { vec2(*x, *y) } else { Vec2::ZERO },
                    Enter => r.confirma = k == 0,
                }
            }
            r.p = p * self.t.k;
            self.t.comecar(w, h, tam, DT, r);
            let antes = Instant::now();
            pedidos.extend(quadro(&mut self.t).into_iter().filter(|p| !matches!(p, Pedido::Som(_))));
            let us = antes.elapsed().as_secs_f64() * 1e6;
            // Quem abre desenha as letras pela primeira vez: é o pior quadro, e não entra na média.
            (gasto, pior) = (gasto + if i * 2 >= n { us } else { 0.0 }, pior.max(us));
        }
        let a = self.mt.gpu.alvo("prova", w, h, wgpu::TextureFormat::Rgba8Unorm);
        let fundo = self.fundos.iter().find(|f| f.0 == (w, h)).expect("fundo deste tamanho");
        self.mt.gpu.escrever(&a, &fundo.1);
        let mut e = self.mt.gpu.dev.create_command_encoder(&Default::default());
        // Abre antes o bloco de memória em que o wgpu leva os dados à placa: ele custa milissegundos que não são da interface.
        let aquece = self.mt.gpu.buffer("aquece", 1 << 20, wgpu::BufferUsages::COPY_DST);
        self.mt.gpu.fila.write_buffer(&aquece, 0, &vec![0; 1 << 20]);
        let antes = Instant::now();
        self.t.pintar(&self.mt.gpu, &mut e, &a.v);
        let envio = antes.elapsed().as_secs_f64() * 1e6;
        self.mt.gpu.fila.submit([e.finish()]);
        let arq = vitrine::arquivo(&format!("painel_{nome}"));
        let foto = self.mt.gpu.ler_pixels(&a);
        salvar_png(&arq, w, h, &foto).expect("grava a foto");
        let (pecas, placa) = (self.t.pintado().count(), self.placa(&a.v));
        println!("{}  {pecas} peças, {:.0} + {envio:.0} us (o pior quadro, {pior:.0}), placa {placa:.2} ms  {}  {pedidos:?}", arq.display(), gasto / (n - n / 2).max(1) as f64, self.contraste(&foto, w as usize));
    }

    /// Milissegundos que a placa leva neste quadro, pelo relógio dela: o melhor de 32, porque outros programas também a usam.
    /// Zero na placa que não tem relógio.
    fn placa(&mut self, alvo: &wgpu::TextureView) -> f32 {
        const N: u32 = 32;
        let (g, tam) = (&self.mt.gpu, N as u64 * 16);
        if !g.dev.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return 0.0;
        }
        let horas = g.dev.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: N * 2 });
        let [junta, le] = [wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, wgpu::BufferUsages::MAP_READ].map(|uso| g.buffer("horas", tam, uso));
        for k in 0..N {
            let mut e = g.dev.create_command_encoder(&Default::default());
            // Um passe vazio só para anotar a hora.
            let hora = |e: &mut wgpu::CommandEncoder, k| {
                let timestamp_writes = Some(wgpu::ComputePassTimestampWrites { query_set: &horas, beginning_of_pass_write_index: Some(k), end_of_pass_write_index: None });
                e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes });
            };
            hora(&mut e, k * 2);
            self.t.pintar(g, &mut e, alvo);
            hora(&mut e, k * 2 + 1);
            if k == N - 1 {
                e.resolve_query_set(&horas, 0..N * 2, &junta, 0);
                e.copy_buffer_to_buffer(&junta, 0, &le, 0, tam);
            }
            g.fila.submit([e.finish()]);
        }
        le.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        g.dev.poll(wgpu::PollType::wait_indefinitely()).ok();
        let d = le.slice(..).get_mapped_range().expect("as horas da placa");
        let t: Vec<u64> = d.as_chunks::<8>().0.iter().map(|b| u64::from_le_bytes(*b)).collect();
        t.as_chunks::<2>().0.iter().map(|p| p[1].saturating_sub(p[0])).min().unwrap_or(0) as f32 * g.fila.get_timestamp_period() / 1e6
    }

    /// A letra que menos se separa do que está em volta dela na foto pronta. A segunda chapa do título, que é enfeite, não conta.
    fn contraste(&self, foto: &[u8], w: usize) -> String {
        let h = foto.len() / 4 / w;
        let pior = self.t.pintado().filter(|p| p.2 && p.1[3] > 0.95 && p.1 != painel::estilo::VERMELHA).map(|(r, cor, _)| {
            // A beira do glifo, um pixel para fora: ali o que há é fundo.
            let [x0, y0, x1, y1] = [r.x, r.y, r.dir(), r.baixo()].map(|v| (v * self.t.k) as isize);
            let ponto = |x: isize, y: isize| {
                let i = (y.clamp(0, h as isize - 1) as usize * w + x.clamp(0, w as isize - 1) as usize) * 4;
                [0, 1, 2].map(|c| foto[i + c] as f32 / 255.0)
            };
            let beira: Vec<[f32; 3]> = (x0..x1).flat_map(|x| [ponto(x, y0 - 2), ponto(x, y1 + 2)]).collect();
            let media = [0, 1, 2].map(|c| beira.iter().map(|p| p[c]).sum::<f32>() / beira.len().max(1) as f32);
            (painel::estilo::contraste(cor, [media[0], media[1], media[2], 1.0]), r)
        });
        pior.min_by(|a, b| a.0.total_cmp(&b.0)).map_or(String::new(), |(c, r)| format!("contraste {c:.1} em ({:.0}, {:.0})", r.x * self.t.k, r.y * self.t.k))
    }
}

/// Uma noite que acabou assim, com esta partida de manhã, e o que o painel ouviu dela: os perdidos caem no meio dos outros.
fn noite(partida: Partida, salvos: u32, perdidos: u32) -> (Mundo, Partida, Vec<Evento>) {
    let mut m = Mundo::novo(partida);
    (m.salvos, m.perdidos, m.fim) = (salvos, perdidos, Some(perdidos <= m.folga()));
    m.partida.lanternas += salvos;
    let (depois, total) = (m.amanhecer(), salvos + perdidos);
    let perdeu = |id: u32| id * perdidos / total != (id + 1) * perdidos / total;
    // Os que não são pesqueiros, na proporção da noite, espalhados pela fila.
    let n = m.noite;
    let outros = [(Tipo::Cargueiro, n.cargueiros), (Tipo::Espelho, n.espelhos), (Tipo::Lancha, n.lanchas)].into_iter().flat_map(|(t, k)| (0..k).map(move |_| t));
    let mut ouviu: Vec<_> = outros.enumerate().map(|(k, tipo)| Evento::Mostrou { id: (k as u32 * 5 + 2) % total, tipo }).collect();
    ouviu.extend((0..total).map(|id| if perdeu(id) { Evento::Sumiu(id) } else { Evento::Salvou { id, lanternas: 1 } }));
    (m, depois, ouviu)
}

fn main() {
    let camera = Camera::em_volta(Vec3::Y, 30.0, 20.0, 40.0, 29.0);

    // Fundo: o farol e os barcos no mar da noite. E os ícones, fotografados dos mesmos modelos.
    const USA: [&str; 8] = ["farol", "rochedo", "pesqueiro1", "pesqueiro2", "pesqueiro3", "cargueiro", "espelho", "lancha"];
    let modelos: Vec<_> = barcos::CATALOGO.iter().chain(rochedo::CATALOGO).filter(|c| USA.contains(&c.0)).map(|c| (c.0, c.1())).collect();
    let mut reserva = Reserva::default();
    let ids: Vec<Vec<_>> = modelos.iter().map(|m| vitrine::malhas(&m.1).iter().map(|m| reserva.guardar(m)).collect()).collect();
    let mut mt = vitrine::motor(reserva, 64, 64, 1.0);
    let acha = |nome: &str| modelos.iter().position(|m| m.0 == nome).expect("o modelo está no catálogo");
    let mut cena = Cena::nova(camera, clima::LACA);
    for (nome, p) in [("farol", Vec3::ZERO), ("rochedo", Vec3::ZERO), ("pesqueiro1", vec3(6.0, 0.0, 3.0)), ("pesqueiro2", vec3(-6.0, 0.0, 4.0))] {
        vitrine::por(&mut cena, &modelos[acha(nome)].1, &ids[acha(nome)], Affine3A::from_translation(p), true, 0.0);
    }
    let fundos = [FULL, HD, ESTREITO].map(|(w, h, _)| {
        mt.tamanho(w, h, 1.0);
        mt.terreno(&vitrine::estudio());
        ((w, h), mt.foto(&cena, 1))
    });
    let mut t = Tela::nova(&mt.gpu, mt.texturas(), wgpu::TextureFormat::Rgba8Unorm);
    let icones = [("ico_barco1", "pesqueiro1"), ("ico_barco2", "pesqueiro2"), ("ico_barco3", "pesqueiro3"), ("ico_cargueiro", "cargueiro"), ("ico_espelho", "espelho"), ("ico_lancha", "lancha")];
    for (nome, modelo) in icones {
        let k = acha(modelo);
        let mut so = Cena::nova(camera, Clima::estudio());
        vitrine::por(&mut so, &modelos[k].1, &ids[k], Affine3A::IDENTITY, false, 0.0);
        // De onde o jogo olha para eles, em `figuras.rs`.
        let px = figura(&mut mt, &so.corpos, &[], modelos[k].1.montada(0.0).limites(), Olhar { giro: 58.0, inclina: 22.0, fov: 18.0 });
        t.guardar_figura(&mt.gpu, nome, CELULA, CELULA, &px);
    }
    let mut p = Prova { mt, t, fundos: fundos.into(), so: std::env::args().skip(1).take_while(|a| !a.starts_with("--")).collect() };
    println!("placa: {}", p.mt.gpu.nome());

    let op = Opcoes::default();
    for (nome, tam, f, s) in [("carregando", FULL, 0.46, "Dobrando a lata dos barcos"), ("carregando_fim", HD, 1.0, "Pendurando o letreiro"), ("carregando_estreito", ESTREITO, 0.8, "Polindo a lente")] {
        p.tirar(nome, tam, 4.0, &[], |t| {
            painel::carregando(t, f, s);
            vec![]
        });
    }
    let (cedo, tarde) = (Some(Resumo { noite: 3, lanternas: 14 }), Some(Resumo { noite: 24, lanternas: 9999 }));
    const PERGUNTA: Roteiro = &[(0.5, Clica("Novo jogo"))];
    let titulos: [(&str, _, _, Roteiro); 7] = [
        ("titulo", FULL, cedo, &[(0.3, Sobre("Continuar"))]),
        ("titulo_parado", HD, tarde, &[]),
        ("titulo_primeira_vez", HD, None, &[]),
        ("titulo_novo", FULL, tarde, PERGUNTA),
        ("titulo_novo_gg", HD_GG, tarde, PERGUNTA),
        ("titulo_novo_estreito", ESTREITO, tarde, &[(0.5, Clica("Novo jogo")), (1.2, Sobre("Começar outro"))]),
        ("titulo_teclado", HD, cedo, &[(0.4, Seta(0.0, 1.0)), (0.6, Seta(0.0, 1.0)), (0.8, Seta(1.0, 0.0))]),
    ];
    for (nome, tam, g, mao) in titulos {
        let mut q = Painel::default();
        p.tirar(nome, tam, 1.6, mao, |t| q.titulo(t, g, &op));
    }
    let opcoes: [(&str, _, Roteiro); 5] = [
        ("opcoes", FULL, &[(0.3, Clica("Opções")), (0.8, Sobre("Relâmpago suave"))]),
        ("opcoes_pronto", HD, &[(0.3, Clica("Opções")), (0.8, Sobre("Pronto"))]),
        ("opcoes_gg", HD_GG, &[(0.3, Clica("Opções")), (0.8, Segura("Música"))]),
        ("opcoes_estreito", ESTREITO, &[(0.3, Clica("Opções")), (0.8, Sobre("Linda"))]),
        ("opcoes_teclado", HD, &[(0.3, Clica("Opções")), (0.9, Seta(0.0, -1.0)), (1.0, Seta(0.0, -1.0)), (1.1, Seta(0.0, -1.0)), (1.2, Seta(0.0, -1.0)), (1.3, Seta(0.0, -1.0)), (1.4, Seta(0.0, -1.0))]),
    ];
    for (nome, tam, mao) in opcoes {
        let (mut q, mut op) = (Painel::default(), Opcoes { volumes: [0.8, 0.0, 1.0], tela_cheia: true, tamanho: tam.2, ..Opcoes::default() });
        p.tirar(nome, tam, 1.8, mao, |t| {
            let v = q.titulo(t, None, &op);
            // A régua anda de verdade, mas o tamanho da foto é o que se pediu.
            v.iter().for_each(|p| if let Pedido::Opcoes(o) = p { op = Opcoes { tamanho: tam.2, ..o.clone() } });
            v
        });
    }

    let comeco = (Mundo::novo(Partida::nova(3)), Partida::nova(3), vec![]);
    let (mut escura, mut avancada) = (comeco.clone(), (Mundo::novo(Partida { noite: 23, ..Partida::nova(3) }), Partida::nova(3), vec![]));
    escura.0.manivela = 1.4;
    avancada.0.perdidos = 1;
    let ganhou = noite(Partida::nova(3), 4, 0);
    let pobre = noite(Partida { noite: 10, lanternas: 1, pecas: [2, 2, 1, 2, 1, 1], ..Partida::nova(3) }, 9, 15);
    let perdeu = noite(Partida { noite: 7, lanternas: 20, pecas: [2, 1, 0, 3, 1, 0], ..Partida::nova(4) }, 20, 8);
    // A noite mais cheia, com o maior número.
    let cheia = noite(Partida { noite: 23, lanternas: 9961, pecas: [2, 1, 0, 2, 1, 2], ..Partida::nova(6) }, 29, 13);
    let cheia_ganha = noite(Partida { noite: 22, lanternas: 3, pecas: [2, 1, 0, 2, 1, 2], ..Partida::nova(9) }, 34, 4);
    let cedo_demais = noite(Partida::nova(3), 2, 2);
    let completo = noite(Partida { noite: 20, lanternas: 160, pecas: [3; 6], ..Partida::nova(5) }, 30, 2);
    let venceu = noite(Partida { noite: 23, lanternas: 120, ..Partida::nova(5) }, 40, 2);
    // O jogo reaberto de manhã: a noite que passou não está mais na memória. E o mesmo, já com a peça do dia.
    let reaberta = |partida: Partida| {
        let mut m = Mundo::novo(partida.clone());
        m.fim = Some(true);
        (m, partida, vec![])
    };
    let voltou = reaberta(ganhou.1.clone());
    let voltou_levada = reaberta(Partida { comprou: true, pecas: [1, 0, 2, 0, 1, 0], noite: 5, lanternas: 9, ..Partida::nova(3) });

    fn nada(_: &mut Painel) {}
    fn avisos(q: &mut Painel) {
        for (s, tom) in [("O jogo não foi salvo: Acesso negado. Mova o partida.json para outra pasta.", 2), ("A última gravação não abriu. Esta é a anterior. Tente de novo pelo título.", 2), ("Mande sair de novo para fechar sem guardar.", 0)] {
            q.avisar(s, tom);
        }
    }
    let peca = |v: &(Mundo, Partida, Vec<Evento>), k: usize| -> &'static str {
        ["Lente", "Rolamento", "Pavio", "Vidro", "Boia", "Bote"][v.1.bancada()[k] as usize]
    };
    let (rica, segunda) = (noite(Partida { noite: 4, lanternas: 9, pecas: [1, 0, 1, 0, 0, 2], ..Partida::nova(3) }, 16, 2), 1);
    let [levada, apontada, apertada, cara] = [peca(&rica, segunda), peca(&perdeu, 2), peca(&rica, 0), peca(&pobre, 1)];
    type Caso<'a> = (&'a str, (u32, u32, f32), &'a (Mundo, Partida, Vec<Evento>), f32, Roteiro<'a>, fn(&mut Painel));
    let casos: &[Caso] = &[
        ("noite", HD, &comeco, 1.0, &[], nada),
        ("manivela", FULL, &escura, 1.0, &[], nada),
        ("manivela_estreito", ESTREITO, &escura, 1.0, &[], avisos),
        ("avisos", FULL, &comeco, 1.0, &[], avisos),
        ("pausa", FULL, &comeco, 1.0, &[], |q| q.pausa()),
        ("pausa_estreito", ESTREITO, &avancada, 1.0, &[(0.5, Segura("Ir para o título"))], |q| q.pausa()),
        ("pausa_teclado", HD, &comeco, 1.2, &[(0.5, Seta(0.0, 1.0)), (0.6, Seta(0.0, 1.0)), (0.7, Seta(0.0, 1.0)), (0.8, Seta(0.0, 1.0))], |q| q.pausa()),
        ("manha", FULL, &rica, 4.6, &[], nada),
        ("manha_ganhou", FULL, &ganhou, 4.6, &[(3.6, Sobre(peca(&ganhou, 0)))], nada),
        ("manha_perdeu", FULL, &perdeu, 4.6, &[(3.6, Sobre(apontada))], nada),
        ("manha_cheia", FULL, &cheia, 4.6, &[], nada),
        ("manha_cheia_gg", HD_GG, &cheia, 4.6, &[(3.6, Sobre("Repetir a noite"))], nada),
        ("manha_cheia_estreito", ESTREITO, &cheia, 4.6, &[], nada),
        ("manha_cheia_ganha", HD, &cheia_ganha, 4.6, &[], nada),
        ("manha_sem_dinheiro", FULL, &pobre, 4.6, &[], nada),
        ("manha_sem_dinheiro_gg", HD_GG, &pobre, 4.6, &[(3.6, Sobre(cara))], nada),
        ("manha_aperta", HD, &rica, 4.6, &[(3.8, Segura(apertada))], nada),
        ("manha_teclado", HD, &rica, 4.6, &[(3.6, Seta(0.0, -1.0)), (3.7, Seta(0.0, -1.0))], nada),
        ("manha_reaberta", FULL, &voltou, 4.0, &[], nada),
        ("manha_reaberta_levada", HD_GG, &voltou_levada, 4.0, &[], nada),
        ("manha_primeira_perdida", HD, &cedo_demais, 4.0, &[], nada),
        ("manha_completa", HD_GG, &completo, 4.0, &[], nada),
        ("fim", FULL, &venceu, 4.0, &[], |q| q.frota = 588),
        ("fim_gg", HD_GG, &venceu, 4.0, &[(3.6, Sobre("Ir para o título"))], nada),
        ("fim_estreito", ESTREITO, &venceu, 4.0, &[], |q| q.frota = 588),
        ("foto", HD, &comeco, 0.5, &[], nada),
    ];
    for (nome, tam, (m, partida, ouviu), segundos, mao, mexe) in casos {
        let (mut q, mut k, op) = (Painel::default(), 0, Opcoes { tamanho: tam.2, ..Opcoes::default() });
        p.tirar(nome, *tam, *segundos, mao, |t| {
            // No terceiro quadro: as molas começam paradas no alvo, e só assim se vê o que abre.
            k += 1;
            if k == 3 {
                mexe(&mut q);
                ouviu.iter().for_each(|e| q.evento(e));
            }
            q.jogo(t, &Vista { m, partida, foto: *nome == "foto" }, &op)
        });
    }
    // Com a mão trabalhando a seta da manivela some.
    let (mut q, mut m) = (Painel::default(), escura.0.clone());
    p.tirar("manivela_girando", HD, 1.0, &[], |t| {
        m.rodar_manivela(DT);
        q.jogo(t, &Vista { m: &m, partida: &escura.1, foto: false }, &op)
    });
    // Levar uma peça muda a partida, como o jogo faz: a escolhida vai para o meio e as lanternas descem.
    let (clique, teclado): (Roteiro, Roteiro) = (&[(3.6, Clica(levada))], &[(3.6, Seta(0.0, -1.0)), (3.7, Seta(0.0, -1.0)), (3.8, Enter)]);
    for (nome, tam, depois, mao) in [("manha_levou", FULL, 1.0, clique), ("manha_levando", FULL, 0.27, clique), ("manha_levou_gg", HD_GG, 1.0, teclado)] {
        let (mut q, (m, mut partida, ouviu), op) = (Painel::default(), rica.clone(), Opcoes { tamanho: tam.2, ..Opcoes::default() });
        ouviu.iter().for_each(|e| q.evento(e));
        p.tirar(nome, tam, 3.6 + depois, mao, |t| {
            let v = q.jogo(t, &Vista { m: &m, partida: &partida, foto: false }, &op);
            v.iter().for_each(|p| if let Pedido::Comprar(q) = p { partida.comprar(*q); });
            v
        });
    }
}
