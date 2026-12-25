//! Do que acontece no mar para o que se ouve: lugar no estéreo, distância, música e ambiente.
use glam::{Vec2, Vec3, vec3};
use motor::Camera;
use painel::Opcoes;
use simula::mundo::MANIVELA;
use simula::{Evento, Mundo, Tipo, volta};
use som::efeitos::{afinado, tom_do_barco};
use som::{Ambiente, Efeito, Musica, Som};

/// Quanto o que acontece no mar passa por cima da chuva e da música. Sem isto o sino e a batida somem debaixo delas.
const SOBRE: f32 = 1.8;

pub struct Sons {
    som: Option<Som>,
    olho: Vec3,
    alvo: Vec3,
    /// Meia largura do que se vê a 1 u da câmera.
    meia: f32,
    /// Geral, música e efeitos.
    volumes: [f32; 3],
    musica: Option<Musica>,
    /// Muda a cada som para dois iguais nunca saírem com o mesmo tom.
    vez: u32,
    /// Quem apagou a lâmpada foi a mariposa, e ela ainda está em cima.
    coberta: bool,
    /// Manivela que faltava no quadro passado: se diminuiu, alguém está rodando.
    faltava: f32,
}

impl Sons {
    pub fn abrir(ligado: bool) -> Sons {
        Sons::com(if ligado { Som::abrir() } else { None })
    }
    /// Com um som já aberto: o do filme não sai em aparelho nenhum.
    pub fn com(som: Option<Som>) -> Sons {
        Sons { som, olho: Vec3::ZERO, alvo: Vec3::ZERO, meia: 0.5, volumes: [1.0; 3], musica: None, vez: 0, coberta: false, faltava: 0.0 }
    }
    pub fn volumes(&mut self, o: &Opcoes) {
        self.volumes = o.volumes;
        self.calar(false);
    }
    /// Janela minimizada não faz barulho.
    pub fn calar(&mut self, sim: bool) {
        if let Some(s) = &self.som {
            let [geral, musica, efeitos] = self.volumes;
            s.volumes(if sim { 0.0 } else { geral }, musica, efeitos, efeitos);
        }
    }
    pub fn ouvido(&mut self, c: &Camera) {
        (self.olho, self.alvo, self.meia) = (c.olho, c.alvo, (c.fov.to_radians() * 0.5).tan() * 1.78);
    }
    pub fn musica(&mut self, m: Option<Musica>) {
        if m != self.musica
            && let Some(s) = &self.som
        {
            self.musica = m;
            s.musica(m);
        }
    }

    /// Volume e lado de um ponto do mundo, para quem olha pela câmera. Ela não chega perto de nada: o que baixa o som é
    /// a distância até o meio da tela, e na beira do mar ainda se ouve metade.
    fn lugar(&self, p: Vec3) -> (f32, f32) {
        let frente = (self.alvo - self.olho).normalize_or(Vec3::NEG_Z);
        let dir = frente.cross(Vec3::Y).normalize_or(Vec3::X);
        let meia_tela = (self.olho.distance(self.alvo) * 0.40).max(6.0);
        let d = p.distance(self.alvo) / meia_tela;
        (1.0 / (1.0 + d * d), ((p - self.alvo).dot(dir) / meia_tela).clamp(-0.95, 0.95))
    }
    /// Som sem lugar: botão, sino da manhã, prêmio.
    pub fn solto(&self, e: Efeito, v: f32) {
        if let Some(s) = &self.som {
            s.tocar(e, v, 0.0, 1.0);
        }
    }
    /// Som num ponto do mundo.
    pub fn em(&mut self, e: Efeito, v: f32, p: Vec3) {
        self.vez = self.vez.wrapping_add(1);
        // Som com nota segue a música; fora do tom dela soaria errado.
        self.no_tom(e, v, p, if afinado(e) { 1.0 } else { 0.93 + 0.14 * (self.vez as f32 * 0.618_034).fract() });
    }
    fn no_tom(&self, e: Efeito, v: f32, p: Vec3, tom: f32) {
        let (perto, lado) = self.lugar(p);
        if perto * v > 0.015
            && let Some(s) = &self.som
        {
            s.tocar(e, v * perto * SOBRE, lado, tom);
        }
    }

    /// `p` é o lugar do mar em que aconteceu.
    pub fn evento(&mut self, e: &Evento, p: Vec2) {
        use Efeito::*;
        let (c, vidro) = (vec3(p.x, 0.5, p.y), Vec3::Y * 9.0);
        match *e {
            Evento::Anoiteceu => self.solto(Anoitece, 0.9),
            // Cada barco apita na sua nota: chamando de longe, e cansado quando a corda acaba.
            Evento::Chegou(id) => self.no_tom(Apito, 0.9, c, tom_do_barco(id)),
            Evento::SemCorda(id) => self.no_tom(Chamado, 1.1, c, tom_do_barco(id)),
            Evento::Mostrou { tipo: Tipo::Mariposa, .. } => self.em(Farfalho, 0.5, c),
            Evento::Mostrou { .. } => self.em(Revela, 1.7, c),
            Evento::DeuCorda(_) => self.em(Corda, 1.2, c),
            Evento::Acordou(_) => self.em(Farfalho, 1.2, c),
            Evento::Pousou(_) => self.em(Farfalho, 1.2, c),
            Evento::Cobriu { .. } => {
                self.coberta = true;
                self.em(Po, 1.0, vidro);
            }
            Evento::Sino(_) => self.em(Sino, 1.1, c),
            Evento::Raspou(_) => self.em(Raspa, 1.2, c),
            Evento::Bateu { bote, .. } => {
                self.em(Batida, 1.2, c);
                if bote {
                    self.em(Bote, 1.0, c);
                }
            }
            Evento::Sumiu(id) => self.no_tom(Despedida, 0.9, c, tom_do_barco(id)),
            Evento::Salvou { .. } => self.em(Chegada, 0.9, c),
            Evento::OndaArma(_) => self.em(OndaPuxa, 1.4, c),
            Evento::OndaBate(_) => self.em(OndaBate, 1.2, vidro),
            Evento::Acendeu => {
                self.coberta = false;
                self.em(Acende, 1.0, vidro);
            }
            Evento::Raio => self.solto(Raio, 1.3),
            Evento::Amanheceu(ganhou) => self.solto(if ganhou { Amanhece } else { Derrota }, 0.9),
        }
    }

    /// O que se ouve sem parar: chuva em chapa, mar, vento, a lanterna girando, as asas e, no escuro, a manivela.
    pub fn ambiente(&mut self, m: &Mundo, noite: f32, parado: bool) {
        let (parado, rodando) = (parado || m.fim.is_some(), m.manivela < self.faltava && m.manivela > 0.0);
        self.faltava = m.manivela;
        self.coberta &= m.manivela > 0.0;
        let Some(s) = &self.som else { return };
        s.ambiente(Ambiente { chuva: [0.35, 0.45, 0.12][m.noite.lua] * noite, mar: [0.35, 0.50, 0.20][m.noite.lua], vento: 0.12 + m.noite.vento * 0.008, ..Default::default() });
        s.abafar(if parado {
            0.0
        } else if self.coberta {
            1.0
        } else if m.noite.alcance < 25.0 {
            0.5
        } else {
            0.0
        });
        let gira = if parado { 0.0 } else { (volta(m.quer - m.giro).abs() / 40.0).min(1.0) };
        if m.manivela > 0.0 {
            s.manter(0, Efeito::Manivela, if rodando { 1.0 } else { 0.0 }, 0.0, 0.75 + 0.6 * (1.0 - m.manivela / MANIVELA));
        } else {
            s.manter(0, Efeito::Gira, 0.35 * gira, 0.0, 0.8 + 0.5 * gira);
        }
        // A mariposa acordada que está mais perto; e, em cima da lâmpada, as asas no ouvido.
        let voa = m.barcos.iter().filter(|b| b.tipo == Tipo::Mariposa && b.corda > 0.0).map(|b| self.lugar(vec3(b.p.x, 3.0, b.p.y)));
        let (perto, lado) = if self.coberta { (1.1, 0.0) } else { voa.fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a }) };
        s.manter(1, Efeito::Asas, if parado { 0.0 } else { 0.8 * perto }, lado, 1.0);
    }
    pub fn musica_da_noite(&mut self, m: &Mundo) {
        let perigo = m.manivela > 0.0 || m.barcos.iter().any(|b| b.tipo == Tipo::Mariposa && b.corda > 0.0);
        // Cada quarto da frota que já apareceu traz um músico.
        let vistos = m.salvos + m.perdidos + m.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa).count() as u32;
        self.musica(Some(match m.fim {
            Some(true) => Musica::Manha,
            Some(false) => Musica::Titulo,
            None if perigo => Musica::Perigo,
            None => Musica::noite((vistos.saturating_sub(1) * 4 / m.noite.barcos.max(1)) as usize),
        }));
    }
}
