//! O jogo inteiro, sem saber se está numa janela ou numa foto: recebe entrada, anda e pinta um quadro.
//!
//! O caminho de um quadro: entrada → simulação → eventos (aviso, som, faísca) → câmera → cena → interface.
use crate::acervo::{Acervo, Progresso};
use crate::atores::Atores;
use crate::camera::{Olhar, Orbita, VISTA};
use crate::cenario::Cenario;
use crate::efeitos::Efeitos;
use crate::entrada::{Entrada, Mao};
use crate::sons::Sons;
use crate::{figuras, guarda, sistema, titulo};
use glam::{Vec2, vec2, vec3};
use motor::{Cena, Gpu, Motor, Reserva, Terreno};
use painel::{Opcoes, Painel, Pedido, Resumo, Vista};
use simula::{Evento, Mundo, Partida, Robo, rumo};
use som::{Efeito, Musica};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread::JoinHandle;
use tela::{Rato, Tela};
use winit::keyboard::KeyCode;

pub enum Fase {
    /// Os modelos estão sendo lidos do disco ou esculpidos em outro fio.
    Esperando(Arc<Progresso>, Receiver<(Acervo, Reserva)>),
    /// Os modelos chegaram e faltam as figuras da interface, a partir desta.
    Retratando(usize),
    Titulo,
    Partida,
}

pub struct Jogo {
    pub mt: Motor,
    pub tela: Tela,
    pub painel: Painel,
    pub sons: Sons,
    pub op: Opcoes,
    pub fase: Fase,
    pub acervo: Option<Acervo>,
    /// O que se grava: a partida como estava na última manhã.
    pub partida: Partida,
    /// A noite em andamento.
    pub m: Mundo,
    pub cenario: Cenario,
    pub atores: Atores,
    pub efeitos: Efeitos,
    pub orb: Orbita,
    pub mao: Mao,
    pub e: Entrada,
    /// O mouse está dentro da janela.
    pub dentro: bool,
    /// Segundos desde que abriu: é o relógio dos enfeites, que não para na pausa.
    pub t: f32,
    /// O que aconteceu no quadro de agora, para o robô contar.
    pub houve: Vec<Evento>,
    /// O jogador mandou fechar.
    pub sair: bool,
    /// Modo foto: mundo parado e sem interface; o clique guarda a imagem.
    pub foto: bool,
    pub resumo: Option<Resumo>,
    confirma: bool,
    anda_menu: Vec2,
    /// Grava em disco? O robô joga sem encostar na partida do jogador.
    grava: bool,
    /// O que está sendo gravado em outro fio.
    pub discos: Vec<(&'static str, JoinHandle<Result<(), String>>)>,
    /// O jogador já mandou fechar uma vez e a partida não gravou.
    insistiu: bool,
}

/// O que se lê enquanto os modelos são feitos, só na primeira vez.
const ESPERA: [&str; 4] = ["Misturando as tintas", "Dobrando a lata dos barcos", "Polindo a lente", "Pendurando o letreiro"];

/// Começa um quadro liso, da cor da tela de espera.
pub fn fundo(gpu: &Gpu, alvo: &wgpu::TextureView) -> wgpu::CommandEncoder {
    let mut enc = gpu.dev.create_command_encoder(&Default::default());
    let [r, g, b, a] = painel::estilo::NOITE.map(f64::from);
    let liso = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }), store: wgpu::StoreOp::Store };
    enc.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: alvo, depth_slice: None, resolve_target: None, ops: liso })], ..Default::default() });
    enc
}

fn escala(o: &Opcoes) -> f32 {
    [0.58, 0.72, 1.0][o.qualidade.min(2) as usize]
}

pub fn texturas() -> Vec<forja::material::Textura> {
    motor::texturas::com_cache(guarda::pasta(), u64::from_str_radix(env!("CHAVE_TEXTURAS"), 16).unwrap_or(0), 512)
}

/// A parte demorada de abrir: as texturas e os desenhistas. Não encosta na janela, e por isso pode correr em outro fio.
pub fn montar(gpu: Gpu, formato: wgpu::TextureFormat, w: u32, h: u32, op: &Opcoes) -> (Motor, Tela) {
    let mt = Motor::novo(gpu, Reserva::default(), &texturas(), formato, w, h, escala(op));
    let tela = Tela::nova(&mt.gpu, mt.texturas(), formato);
    (mt, tela)
}

fn partida_nova() -> Partida {
    Partida::nova(std::time::UNIX_EPOCH.elapsed().map_or(7, |d| d.as_secs()))
}

impl Jogo {
    pub fn novo((mt, tela): (Motor, Tela), op: Opcoes, com_som: bool, grava: bool) -> Jogo {
        let (prog, (tx, rx)) = (Arc::new(Progresso::default()), channel());
        let p = prog.clone();
        std::thread::spawn(move || {
            let mut reserva = Reserva::default();
            let a = Acervo::abrir(&guarda::pasta().join("acervo"), &mut reserva, &p);
            let _ = tx.send((a, reserva));
        });
        let mut sons = Sons::abrir(com_som);
        sons.volumes(&op);
        Jogo {
            mt,
            tela,
            painel: Painel::default(),
            sons,
            op,
            fase: Fase::Esperando(prog, rx),
            acervo: None,
            partida: Partida::default(),
            m: Mundo::novo(Partida::default()),
            cenario: Cenario::default(),
            atores: Atores::default(),
            efeitos: Efeitos::novo(),
            orb: Orbita::nova(VISTA),
            mao: Mao::default(),
            e: Entrada::default(),
            dentro: true,
            t: 0.0,
            houve: vec![],
            sair: false,
            foto: false,
            resumo: if grava { guarda::resumo() } else { None },
            confirma: false,
            anda_menu: Vec2::ZERO,
            grava,
            discos: vec![],
            insistiu: false,
        }
    }

    pub fn redimensionar(&mut self, w: u32, h: u32) {
        self.mt.tamanho(w, h, escala(&self.op));
    }

    pub fn tecla(&mut self, k: KeyCode) {
        use KeyCode::*;
        let jogando = matches!(self.fase, Fase::Partida) && !self.painel.parado();
        match k {
            ArrowUp => self.anda_menu.y = -1.0,
            ArrowDown => self.anda_menu.y = 1.0,
            ArrowLeft => self.anda_menu.x = -1.0,
            ArrowRight => self.anda_menu.x = 1.0,
            Enter | NumpadEnter => self.confirma = true,
            F11 => self.opcoes(Opcoes { tela_cheia: !self.op.tela_cheia, ..self.op.clone() }),
            Escape if self.foto => self.foto = false,
            // Fecha o que estiver aberto; sem nada aberto, pausa.
            Escape if self.painel.voltar() => {}
            Escape | Space if matches!(self.fase, Fase::Partida) && !self.foto => self.painel.pausa(),
            KeyF if jogando => self.foto = !self.foto,
            _ => {}
        }
    }

    fn opcoes(&mut self, o: Opcoes) {
        self.op = o;
        self.sons.volumes(&self.op);
        self.redimensionar(self.mt.w, self.mt.h);
        if self.grava {
            guarda::gravar_opcoes(&self.op);
        }
    }

    // ---------- partidas ----------

    fn trocar(&mut self, p: Partida) {
        (self.partida, self.m) = (p.clone(), Mundo::novo(p));
        (self.cenario, self.atores, self.efeitos, self.mao, self.foto) = (Cenario::default(), Atores::default(), Efeitos::novo(), Mao::default(), false);
        self.painel.limpar();
        self.mt.cortar();
    }
    /// Começa a noite de `p`, com a câmera chegando de um pouco mais longe.
    pub fn jogar(&mut self, p: Partida) {
        self.trocar(p);
        self.fase = Fase::Partida;
        self.orb.pular(Olhar { dist: VISTA.dist * 1.25, ..VISTA });
        self.orb.quer = VISTA;
    }
    pub fn ir_ao_titulo(&mut self) {
        // A que ficou no disco pode não ser a que se jogava, e é ela que "Continuar" abre.
        if self.grava && let Some(Ok((p, _))) = guarda::abrir_partida() {
            self.resumo = Some(Resumo::de(&p));
        }
        self.trocar(partida_nova());
        self.fase = Fase::Titulo;
        self.orb.pular(titulo::OLHAR);
    }

    /// Grava a última manhã, em outro fio. Noite pela metade não se grava: quem volta recomeça ela.
    fn gravar(&mut self, amanheceu: bool) {
        // Uma por vez: duas ao mesmo tempo escreveriam no mesmo arquivo.
        self.conferir_discos(true);
        if matches!(self.fase, Fase::Partida) && self.grava {
            self.discos.push(("O jogo", guarda::gravar_partida(&self.partida, amanheceu)));
            self.resumo = Some(Resumo::de(&self.partida));
        }
    }
    /// Avisa do que não gravou. `todas` espera as que ainda estão no meio. `false` = alguma falhou.
    fn conferir_discos(&mut self, todas: bool) -> bool {
        let mut certo = true;
        for (o_que, fio) in self.discos.extract_if(.., |d| todas || d.1.is_finished()) {
            match fio.join().unwrap_or_else(|_| Err("parou no meio".into())) {
                // Gravou depois de ter falhado: o próximo "sair" volta a avisar antes de fechar.
                Ok(()) => self.insistiu &= o_que != "O jogo",
                Err(e) => {
                    certo = false;
                    self.painel.avisar(&format!("{o_que} não foi salvo: {e}."), 2);
                }
            }
        }
        certo
    }
    /// Grava e espera o disco. `false` = não deu, e o aviso já está na tela.
    pub fn guardar(&mut self) -> bool {
        self.gravar(false);
        let certo = self.conferir_discos(true);
        if !certo {
            // Com um painel por cima ninguém leria o aviso.
            self.foto = false;
            self.painel.recolher();
        }
        certo
    }
    /// O jogador foi para outra janela: pausa e grava, porque pode ser o sistema desligando.
    pub fn largar(&mut self) {
        if matches!(self.fase, Fase::Partida) && !self.foto && self.m.fim.is_none() && !self.painel.parado() {
            self.painel.pausa();
        }
        self.gravar(false);
    }
    /// Se a partida não gravar, avisa e fica; quem mandar fechar de novo sai mesmo assim.
    pub fn fechar(&mut self) {
        self.sair = self.guardar() || std::mem::replace(&mut self.insistiu, true);
        if !self.sair {
            self.painel.avisar("Mande sair de novo para fechar sem guardar.", 0);
        }
    }

    fn pedir(&mut self, p: Pedido) {
        match p {
            Pedido::Opcoes(o) => self.opcoes(o),
            Pedido::Continuar => match guarda::abrir_partida() {
                Some(Ok((p, de_ontem))) => {
                    // Fechou o jogo antes de escolher a peça da manhã: volta para a bancada, não para o mar. Derrota contada é da noite que
                    // acabou de se perder.
                    let (manha, ganhou) = (!p.bancada().is_empty() || p.venceu(), p.derrotas == 0);
                    self.jogar(p);
                    if manha {
                        self.m.fim = Some(ganhou);
                        self.m.eventos.clear();
                    }
                    if de_ontem {
                        self.painel.avisar("A última gravação não abriu. Esta é a anterior. Tente de novo pelo título.", 2);
                    }
                }
                // Abria quando o título apareceu, e agora não. A caixa diz por quê, e o botão fica, para tentar de novo.
                Some(Err(e)) => guarda::nao_abriu(&e),
                // Tiraram o arquivo da pasta com o jogo aberto.
                None => self.resumo = None,
            },
            Pedido::Novo => {
                if self.grava {
                    // O título não mostrava partida porque ela não se deixava ler, e agora ela abre: mostra, em vez de tirar do caminho sem
                    // perguntar.
                    if self.resumo.is_none() && let Some(Ok((p, _))) = guarda::abrir_partida() {
                        self.resumo = Some(Resumo::de(&p));
                        return;
                    }
                    guarda::aposentar_partida();
                }
                self.jogar(partida_nova());
            }
            Pedido::Comprar(peca) => {
                if self.partida.comprar(peca) {
                    self.gravar(false);
                }
            }
            Pedido::Noite => self.jogar(self.partida.clone()),
            Pedido::IrAoTitulo => {
                if self.guardar() {
                    self.ir_ao_titulo();
                }
            }
            Pedido::Sair => self.fechar(),
            Pedido::Som(e) => self.sons.solto(e, 0.8),
        }
    }

    // ---------- o jogador de mentira ----------

    /// Põe o mouse em cima de um lugar do mar.
    pub fn aponta(&mut self, p: Vec2) {
        let tela = vec2(self.mt.w as f32, self.mt.h as f32);
        if let Some((uv, _)) = self.orb.camera(self.t).na_tela(vec3(p.x, 0.0, p.y), tela.x / tela.y) {
            (self.e.px, self.dentro) = (uv * tela, true);
        }
    }
    /// O robô joga com o mouse: aponta para onde quer a luz e segura o botão quando falta manivela.
    pub fn robo(&mut self, r: &mut Robo, dt: f32) {
        if let Some(g) = r.mira(&self.m, dt) {
            self.aponta(rumo(g) * 16.0);
        }
        self.e.esq.segura = self.m.manivela > 0.0;
    }

    // ---------- quadro ----------

    /// Falta modelo ou figura?
    pub fn esperando(&self) -> bool {
        matches!(self.fase, Fase::Esperando(..) | Fase::Retratando(_))
    }

    /// Anda `dt` segundos e pinta em `alvo`.
    pub fn quadro(&mut self, dt: f32, alvo: &wgpu::TextureView) {
        let (w, h) = (self.mt.w, self.mt.h);
        self.t += dt;
        self.houve.clear();
        self.conferir_discos(false);
        self.orb.aspecto = w as f32 / h as f32;
        let e = &mut self.e;
        e.tela = vec2(w as f32, h as f32);
        // Fora da janela o mouse não está em cima de nada. Com o botão apertado ele continua: é a régua sendo arrastada.
        let p = if self.dentro || e.esq.segura || e.esq.soltou { e.px } else { Vec2::splat(-1e4) };
        let rato = Rato { p, apertou: e.esq.apertou, segura: e.esq.segura, soltou: e.esq.soltou, roda: e.roda, anda: self.anda_menu, confirma: self.confirma };
        self.tela.comecar(w, h, self.op.tamanho, dt, rato);

        let mut pedidos = vec![];
        let cena = match self.fase {
            Fase::Esperando(..) => self.esperar(),
            Fase::Retratando(de) => self.retratar(de),
            Fase::Titulo => {
                pedidos = self.painel.titulo(&mut self.tela, self.resumo, &self.op);
                Some(self.no_titulo(dt))
            }
            Fase::Partida => Some(self.partida(dt, &mut pedidos)),
        };
        let tela = &mut self.tela;
        match &cena {
            Some(c) => self.mt.desenhar(c, alvo, |gpu, enc, v| tela.pintar(gpu, enc, v)),
            None => {
                let gpu = &self.mt.gpu;
                let mut enc = fundo(gpu, alvo);
                tela.pintar(gpu, &mut enc, alvo);
                gpu.fila.submit([enc.finish()]);
            }
        }
        pedidos.into_iter().for_each(|p| self.pedir(p));
        let e = &mut self.e;
        (e.esq.apertou, e.esq.soltou, e.dir.apertou, e.dir.soltou, e.roda) = (false, false, false, false, 0.0);
        (self.confirma, self.anda_menu) = (false, Vec2::ZERO);
    }

    /// Barra de carregar, até os modelos chegarem do outro fio.
    fn esperar(&mut self) -> Option<Cena> {
        let Fase::Esperando(prog, rx) = &self.fase else { return None };
        let f = prog.feitas.load(Relaxed) as f32 / prog.total.load(Relaxed).max(1) as f32;
        painel::carregando(&mut self.tela, f, ESPERA[((f * ESPERA.len() as f32) as usize).min(ESPERA.len() - 1)]);
        match rx.try_recv() {
            Ok((a, reserva)) => {
                self.mt.malhas(reserva);
                // O mar é o mesmo em todas as noites.
                self.mt.terreno(&Terreno { agua_y: 0.0, ..Default::default() }.com_mar());
                self.acervo = Some(a);
                self.fase = Fase::Retratando(0);
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.sair = true,
        }
        None
    }

    fn retratar(&mut self, de: usize) -> Option<Cena> {
        painel::carregando(&mut self.tela, 1.0, ESPERA[ESPERA.len() - 1]);
        match figuras::tirar(&mut self.mt, &mut self.tela, self.acervo.as_ref()?, de) {
            Some(k) => self.fase = Fase::Retratando(k),
            None => self.ir_ao_titulo(),
        }
        None
    }

    fn no_titulo(&mut self, dt: f32) -> Cena {
        titulo::balancar(&mut self.orb, &mut self.m, self.t);
        self.orb.passar(dt);
        let mut c = self.cena(dt, dt);
        if let Some(a) = &self.acervo {
            titulo::letreiro(&mut c, a, self.orb.aspecto);
        }
        self.sons.ouvido(&c.camera);
        self.sons.ambiente(&self.m, c.clima.noite, true);
        self.sons.musica(Some(Musica::Titulo));
        c
    }

    fn partida(&mut self, dt: f32, pedidos: &mut Vec<Pedido>) -> Cena {
        let passo = if self.painel.parado() || self.foto { 0.0 } else { dt };
        if passo > 0.0 {
            // Fora da janela a luz fica onde estava.
            if self.dentro && self.m.fim.is_none() {
                self.mao.passar(&self.e, &self.orb.camera(self.t), &mut self.m, passo);
            }
            self.m.passar(passo);
        }
        self.houve = std::mem::take(&mut self.m.eventos);
        for ev in self.houve.clone() {
            let onde = self.atores.onde(&self.m, &ev);
            self.painel.evento(&ev);
            // A mariposa chega calada: apito é de barco.
            if !matches!(ev, Evento::Chegou(id) if self.m.barcos.iter().any(|b| b.id == id && b.tipo == simula::Tipo::Mariposa)) {
                self.sons.evento(&ev, onde);
            }
            self.efeitos.evento(&ev, onde);
            self.cenario.evento(&ev, onde);
            self.atores.evento(&ev);
            match ev {
                Evento::Raspou(_) => self.orb.bater(0.5),
                Evento::Bateu { .. } | Evento::Cobriu { .. } | Evento::OndaBate(_) => self.orb.bater(1.0),
                Evento::Amanheceu(_) => {
                    self.partida = self.m.amanhecer();
                    if self.partida.venceu() {
                        self.sons.solto(Efeito::Vitoria, 0.9);
                    }
                    self.gravar(true);
                }
                _ => {}
            }
        }
        self.orb.seguir(self.m.giro);
        // Anda também na pausa: parada no meio de um tremor, ela tremeria até alguém voltar.
        self.orb.passar(dt);

        let c = self.cena(dt, passo);
        self.sons.ouvido(&c.camera);
        self.sons.ambiente(&self.m, c.clima.noite, passo == 0.0);
        self.sons.musica_da_noite(&self.m);

        self.painel.frota = self.partida.salvos;
        pedidos.extend(self.painel.jogo(&mut self.tela, &Vista { m: &self.m, partida: &self.partida, foto: self.foto }, &self.op));
        if self.foto && self.e.esq.apertou {
            self.fotografar(&c);
        }
        c
    }

    /// A cena vista pela câmera de agora. `passo` = segundos que o mundo andou neste quadro; zero na pausa.
    pub fn cena(&mut self, dt: f32, passo: f32) -> Cena {
        self.cenario.passar(passo, &self.m);
        self.atores.passar(passo, &self.m);
        self.efeitos.passar(passo, &self.m, self.acervo.as_ref());
        let mut c = Cena::nova(self.orb.camera(self.t), self.cenario.clima(self.m.noite.lua, self.op.relampago_suave));
        (c.t, c.dt) = (self.t, dt);
        if let Some(a) = &self.acervo {
            self.cenario.compor(&mut c, &self.m, a);
            self.atores.compor(&mut c, a);
        }
        self.efeitos.compor(&mut c, self.m.noite.lua);
        c
    }

    /// Guarda a cena em alta qualidade na pasta `fotos`.
    fn fotografar(&mut self, c: &Cena) {
        let pasta = guarda::pasta().join("fotos");
        let _ = std::fs::create_dir_all(&pasta);
        // Cria o arquivo já, para outra foto tirada em seguida não escolher o mesmo nome.
        let livre = (1..10_000).map(|k| pasta.join(format!("{}-{k:03}.png", sistema::PROGRAMA))).find(|p| !p.exists()).ok_or("a pasta de fotos está cheia".to_string());
        let arq = livre.and_then(|p| std::fs::File::create(&p).map(|_| p).map_err(guarda::frase));
        let (w, h) = (self.mt.w, self.mt.h);
        self.mt.tamanho(w, h, 1.0);
        let px = self.mt.foto(c, 24);
        self.redimensionar(w, h);
        // Gravar PNG demora; a tela não espera.
        self.discos.push(("O retrato", std::thread::spawn(move || motor::salvar_png(&arq?, w, h, &px).map_err(guarda::frase))));
        self.sons.solto(Efeito::Passar, 1.0);
    }
}
