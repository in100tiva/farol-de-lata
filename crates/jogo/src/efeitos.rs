//! Efeitos de teatro: algodão, cisco, faísca, onda no mar, e a chuva que ninguém pediu.
use crate::acervo::Acervo;
use crate::atores::modelo;
use crate::cenario::no_mar;
use forja::cor;
use forja::ruido::{Dado, mistura};
use glam::{Vec2, Vec3, Vec4, vec3, vec4};
use motor::cena::Tipo as Forma;
use motor::{Cena, Marca, Particula};
use simula::mundo::{AVISO, LADO_DA_ONDA};
use simula::{Evento, Mundo, Tipo, rumo};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// O algodão só muda 12 vezes por segundo: é o que dá cara de coisa filmada quadro a quadro.
const QPS: f32 = 12.0;

#[derive(Clone, Copy)]
struct Grao {
    p: Vec3,
    v: Vec3,
    cor: Vec3,
    tam: f32,
    /// Quanto o tamanho cresce até o fim da vida.
    cresce: f32,
    forma: Forma,
    luz: f32,
    t: f32,
    dura: f32,
    /// Quanto cai (negativo sobe) e quanto o ar segura.
    peso: f32,
    ar: f32,
    giro: f32,
    gira: f32,
    semente: f32,
    /// O que aparece na tela.
    visto: (Vec3, f32, f32),
}
struct Onda {
    p: Vec2,
    raio: f32,
    t: f32,
    dura: f32,
    cor: Vec4,
}

pub struct Efeitos {
    graos: Vec<Grao>,
    ondas: Vec<Onda>,
    /// Quanto falta para cada fonte soltar o próximo grão: tipo e número dela.
    fontes: HashMap<(char, u32), f32>,
    dado: Dado,
    tique: f32,
    /// De que lado vem a onda grande, em graus.
    lado: f32,
}

const ESPUMA: Vec3 = vec3(0.50, 0.55, 0.60);
const FUMACA: Vec3 = vec3(0.16, 0.16, 0.18);
const PO: Vec3 = vec3(0.30, 0.27, 0.23);
/// Anel de luz na água, quando a corda pega, e o do sino, frio.
const ANEL: Vec4 = vec4(1.0, 0.66, 0.30, 0.9);
const ALARME: Vec4 = vec4(0.85, 0.92, 1.0, 0.9);

impl Efeitos {
    pub fn novo() -> Efeitos {
        Efeitos { graos: vec![], ondas: vec![], fontes: HashMap::new(), dado: Dado::novo(42), tique: 0.0, lado: 0.0 }
    }

    #[allow(clippy::too_many_arguments)]
    fn grao(&mut self, p: Vec3, forca: f32, sobe: f32, cor: Vec3, forma: Forma, tam: f32, dura: f32) -> &mut Grao {
        let d = &mut self.dado;
        let a = rumo(d.f() * 360.0) * d.entre(0.3, 1.0) * forca;
        let v = vec3(a.x, d.entre(0.3, 1.0) * sobe, a.y);
        let g = Grao { p, v, cor, tam, cresce: 0.0, forma, luz: 0.0, t: 0.0, dura, peso: 0.0, ar: 1.2, giro: d.f() * TAU, gira: d.entre(-1.0, 1.0), semente: d.f(), visto: (p, tam, 0.0) };
        // Teto para nada sair do controle.
        if self.graos.len() > 900 {
            self.graos.remove(0);
        }
        self.graos.push(g);
        self.graos.last_mut().unwrap()
    }
    /// Tufos de algodão que estufam e murcham: espuma, pó e fumaça.
    pub fn algodao(&mut self, p: Vec3, n: u32, forca: f32, tam: f32, cor: Vec3) {
        for _ in 0..n {
            let (t, d) = (self.dado.entre(0.7, 1.2) * tam, self.dado.entre(0.5, 0.9));
            let g = self.grao(p, forca, forca * 0.8, cor, Forma::Algodao, t, d);
            (g.cresce, g.ar, g.peso) = (0.8, 4.0, -0.4);
        }
    }
    /// Pedacinhos que voam e caem: lasca de tinta, respingo.
    pub fn ciscos(&mut self, p: Vec3, n: u32, forca: f32, cores: &[Vec3], tam: f32) {
        for _ in 0..n {
            let (c, t, d) = (*self.dado.escolhe(cores), self.dado.entre(0.6, 1.3) * tam, self.dado.entre(0.6, 1.2));
            let g = self.grao(p, forca, forca * 1.6, c, Forma::Cisco, t, d);
            (g.peso, g.ar, g.gira) = (9.0, 0.8, g.gira * 14.0);
        }
    }
    /// Pontos de luz que sobem e somem.
    pub fn faiscas(&mut self, p: Vec3, n: u32, forca: f32, cor: Vec3, luz: f32) {
        for _ in 0..n {
            // Grandes: a câmera está a 88 u, e 0,1 u dá dois pixels.
            let (t, d) = (self.dado.entre(0.14, 0.30), self.dado.entre(0.6, 1.6));
            let g = self.grao(p, forca, forca * 1.5, cor, Forma::Ponto, t, d);
            (g.luz, g.peso, g.ar) = (luz, -0.8, 1.6);
        }
    }
    pub fn onda(&mut self, p: Vec2, raio: f32, dura: f32, cor: Vec4) {
        self.ondas.push(Onda { p, raio, t: 0.0, dura, cor });
    }

    /// `p` é o lugar do mar em que aconteceu.
    pub fn evento(&mut self, e: &Evento, p: Vec2) {
        let c = vec3(p.x, 0.6, p.y);
        let vidro = Vec3::Y * 9.0;
        match *e {
            Evento::Mostrou { tipo: Tipo::Mariposa, .. } => self.algodao(c, 4, 1.0, 0.3, PO),
            Evento::Mostrou { .. } => self.faiscas(c + Vec3::Y, 6, 1.6, cor::CREME, 1.6),
            Evento::DeuCorda(_) => {
                self.faiscas(c, 14, 2.4, cor::LUZ_QUENTE, 2.4);
                self.onda(p, 3.4, 0.8, ANEL);
            }
            Evento::SemCorda(_) => self.algodao(c + Vec3::Y, 5, 1.0, 0.28, FUMACA),
            Evento::Acordou(_) => self.algodao(c, 16, 3.0, 0.45, PO),
            Evento::Pousou(_) => self.algodao(c, 8, 1.6, 0.35, PO),
            Evento::Cobriu { .. } => self.algodao(vidro, 24, 4.0, 0.7, PO),
            // Lata na pedra solta faísca: no escuro, a lasca de tinta sozinha ninguém vê.
            Evento::Raspou(_) => {
                self.ciscos(c, 26, 3.0, &[cor::PANO_VERMELHO, cor::CREME], 0.10);
                self.faiscas(c, 24, 2.6, cor::LUZ_QUENTE, 2.6);
            }
            Evento::Bateu { .. } => {
                self.ciscos(c, 40, 4.0, &[cor::PANO_VERMELHO, cor::CREME, cor::LATA], 0.13);
                self.faiscas(c, 40, 3.6, cor::LUZ_QUENTE, 2.6);
                self.algodao(c, 16, 3.2, 0.5, ESPUMA);
                self.onda(p, 4.5, 1.1, ALARME);
            }
            Evento::Salvou { .. } => {
                self.faiscas(c + Vec3::Y, 26, 3.0, cor::LUZ_QUENTE, 2.6);
                self.onda(p, 3.6, 0.9, ANEL);
            }
            Evento::OndaArma(lado) => self.lado = lado,
            // A pancada sobe a torre pelo lado em que a onda veio e escorre. Só chega ao vidro se ele estava virado para ela.
            Evento::OndaBate(apagou) => {
                let topo = if apagou { 9.0 } else { 4.5 };
                for _ in 0..190 {
                    // Muito embaixo e pouco em cima, aberto em volta do lado da pancada: respingo tem ponta, não é uma coluna.
                    let (k, d) = (self.dado.f(), rumo(self.lado + self.dado.entre(-65.0, 65.0)));
                    let (y, r) = (k * k * topo, mistura(2.4, 1.5, k));
                    let (fora, sobe, tam) = (self.dado.entre(0.6, 3.0), self.dado.entre(1.5, 6.5), self.dado.entre(0.10, 0.36) * mistura(1.0, 0.6, k));
                    let g = self.grao(vec3(d.x * r, y + 0.4, d.y * r), 0.4, 0.0, ESPUMA * 2.2, Forma::Algodao, tam, 1.4);
                    g.v += vec3(d.x * fora, sobe, d.y * fora);
                    (g.cresce, g.peso, g.ar) = (0.3, 9.0, 0.5);
                }
            }
            Evento::Acendeu => self.faiscas(vidro, 30, 3.4, cor::LUZ_QUENTE, 2.6),
            // Aparecem em outro lugar: as luzes do barco, o anel do sino e o arco da onda em `passar`, o clarão e a manhã em `cenario`. Diga um
            // por um, nunca `_`: assim o compilador cobra a imagem de cada acontecimento novo, como cobra o som em `sons.rs`.
            Evento::Anoiteceu | Evento::Chegou(_) | Evento::Sino(_) | Evento::Sumiu(_) | Evento::Raio | Evento::Amanheceu(_) => {}
        }
    }

    /// Já é hora de a fonte `quem` soltar um grão, a cada `cada` segundos?
    fn hora(&mut self, quem: (char, u32), cada: f32, dt: f32) -> bool {
        let f = self.fontes.entry(quem).or_insert(0.0);
        *f -= dt;
        let ja = *f <= 0.0;
        if ja {
            *f += cada;
        }
        ja
    }
    pub fn passar(&mut self, dt: f32, m: &Mundo, a: Option<&Acervo>) {
        if dt == 0.0 {
            return;
        }
        for b in m.barcos.iter().filter(|b| b.tipo != Tipo::Mariposa) {
            // O ponto do modelo, já no mar: a popa do cargueiro fica longe do meio.
            let ponto = |nome: &str| a.and_then(|a| a.acha(modelo(b))?.ponto(nome)).map(|q| no_mar(b.p, 0.0, b.giro).transform_point3(q));
            let gordo = b.tipo.raio() / 0.6;
            // Esteira e fumaça só de quem está com corda: é por elas que se vê quem ainda lembra da luz.
            if let Some(p) = ponto("esteira").filter(|_| b.corda > 0.0 && self.hora(('e', b.id), 0.14, dt)) {
                // Duas beiras que se abrem: é o desenho que se lê a 88 u, onde 0,1 u são dois pixels.
                let lado = rumo(b.giro).perp() * 0.30;
                for s in [-1.0, 1.0] {
                    let g = self.grao(p, 0.05, 0.0, ESPUMA, Forma::Algodao, 0.20 * gordo, 1.9);
                    (g.v, g.cresce, g.ar, g.peso) = (vec3(lado.x, 0.0, lado.y) * s, 0.5, 0.5, 0.0);
                }
            }
            if let Some(p) = ponto("fumaca").filter(|_| b.corda > 0.0 && self.hora(('f', b.id), 0.30, dt)) {
                let g = self.grao(p, 0.10, 0.75, FUMACA * 1.6, Forma::Algodao, 0.24 * gordo, 1.6);
                (g.cresce, g.ar, g.peso) = (1.0, 0.8, -0.1);
            }
            if b.sino && self.hora(('s', b.id), 0.5, dt) {
                self.onda(b.p, 2.6, 0.7, ALARME);
                // E na pedra, que no escuro ninguém vê: é para lá que a luz tem de ir.
                if let Some(o) = m.ameaca(b) {
                    self.onda(o.p, o.raio + 1.3, 0.7, ALARME);
                }
            }
        }
        // O algodão que voa da crista da onda grande. O corpo dela está em `cenario`.
        if let Some((lado, falta)) = m.onda.filter(|_| self.hora(('o', 0), 1.0 / QPS, dt)) {
            let raio = mistura(2.8, m.noite.alcance, falta / AVISO);
            // Miúda e da cor da espuma: grande ou mais clara que ela, dentro do facho parece pipoca.
            for k in 0..34 {
                let s = mistura(-1.0, 1.0, k as f32 / 33.0);
                let (d, alto) = (rumo(lado + s * LADO_DA_ONDA), 1.35 - 0.6 * s * s);
                let (p, tam) = (d * (raio + self.dado.entre(-0.3, 0.5)), self.dado.entre(0.10, 0.30) * alto);
                let g = self.grao(vec3(p.x, 1.6 * alto, p.y), 0.7, 1.6 * alto, ESPUMA, Forma::Algodao, tam, 0.6);
                g.v -= vec3(d.x, 0.0, d.y) * 5.0;
                (g.cresce, g.peso) = (0.5, 5.0);
            }
        }
        let antes = (self.tique * QPS).floor();
        self.tique += dt;
        let bate = (self.tique * QPS).floor() > antes;
        for g in &mut self.graos {
            g.t += dt;
            g.v *= (-g.ar * dt).exp();
            g.v.y -= g.peso * dt;
            g.p += g.v * dt;
            g.giro += g.gira * dt;
            if bate || g.forma != Forma::Algodao {
                let f = (g.t / g.dura).min(1.0);
                // Nasce estufando e morre murchando: algodão não fica transparente.
                let vida = (f * 9.0).min(1.0) * (1.0 - f * f * f);
                g.visto = (g.p, g.tam * (1.0 + g.cresce * f) * vida.max(0.0), g.giro);
            }
        }
        self.graos.retain(|g| g.t < g.dura);
        self.ondas.iter_mut().for_each(|o| o.t += dt);
        self.ondas.retain(|o| o.t < o.dura);
    }

    pub fn compor(&self, cena: &mut Cena, lua: usize) {
        cena.particulas.extend(self.graos.iter().map(|g| {
            let (p, tam, giro) = g.visto;
            let some = if g.forma == Forma::Algodao { 1.0 } else { (1.0 - g.t / g.dura).powf(0.6) };
            Particula { p, tam, cor: g.cor.extend(some), tipo: g.forma, semente: g.semente, luz: (g.luz > 0.0).then_some(g.luz * some), giro, estica: 1.0 }
        }));
        cena.marcas.extend(self.ondas.iter().map(|o| Marca::Onda { p: o.p, raio: o.raio, f: o.t / o.dura, cor: o.cor }));

        // Chuva fina no mar todo: quase invisível no escuro, acesa pelo facho. No temporal ela dobra e deita; no nevoeiro é garoa.
        // De manhã ela para, e no clarão do raio some: ali quem tem de aparecer são as pedras.
        let (t, chove) = (cena.t, ((cena.clima.noite - 0.4) / 0.6).max(0.0));
        let (gotas, deita, cai) = [(1400, 0.16f32, 1.9), (2600, 0.45, 2.6), (400, 0.04, 1.2)][lua];
        // Lugar da gota `k` de 0 a 1, sorteado sem memória.
        let sorte = |k: f32, passo: f32| (((k + 1.0) * passo).sin().abs() * 4375.85).fract();
        cena.particulas.extend((0..gotas).map(|k| k as f32).map(|k| {
            let (x, y, z) = ((sorte(k, 12.99) - 0.5) * 76.0, 10.0 * (1.0 - (t * cai + sorte(k, 3.77)).fract()), (sorte(k, 78.23) - 0.5) * 76.0);
            Particula { estica: 34.0, giro: -deita.atan(), ..Particula::nova(Forma::Cisco, vec3(x + y * deita, y, z), 0.020, vec3(0.55, 0.62, 0.72).extend(0.3 * chove)) }
        }));
    }
}
