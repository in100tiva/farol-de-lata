//! Quem se mexe no mar: os barcos de corda e a mariposa.
//!
//! A simulação diz onde cada um está e se a luz bate nele; aqui isso vira cor que acende e apaga, chave que gira, casco
//! que balança e asa que abre.
use crate::acervo::{Acervo, Peca};
use crate::cenario::{no_mar, por};
use forja::ruido::mistura;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3, vec2, vec3};
use motor::cena::Tipo as Forma;
use motor::{Cena, Corpo, Lampada, Particula, agua};
use simula::mar::CAIS;
use simula::{Barco, Evento, Mundo, Tipo, graus, rumo, volta};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// Segundos para ganhar a cor, dentro do facho, e para perdê-la, fora dele.
const GANHA: f32 = 0.1;
const PERDE: f32 = 1.5;
/// Segundos para a asa abrir ou fechar, e para quem saiu do jogo sumir da tela.
const ABRE: f32 = 0.6;
const SAI: f32 = 2.4;
/// Segundos para quem chega sair do escuro: primeiro as luzes de bordo, depois o casco.
const SURGE: f32 = 2.0;
/// Segundos do voo até se agarrar na lâmpada.
const AGARRA: f32 = 0.35;
/// Na foto da noite: comprimento de cada risco, meia grossura dele e segundos para todos aparecerem.
const RISCO: f32 = 0.7;
const TRACO: f32 = 0.08;
const REVELA: f32 = 2.0;
/// As luzes de bordo: a verde à direita de quem navega, a vermelha à esquerda.
const VERDE: Vec3 = vec3(0.10, 1.0, 0.30);
const VERMELHA: Vec3 = vec3(1.0, 0.10, 0.06);

/// O que aconteceu com quem já não está na simulação.
#[derive(Clone, Copy, PartialEq)]
enum Saida {
    Cais,
    Fundo,
    Longe,
    /// A mariposa em cima da lâmpada, até alguém dar manivela.
    Lampada,
}

/// O que a tela lembra de cada um.
struct Vivo {
    b: Barco,
    cor: f32,
    chave: f32,
    asa: f32,
    /// Quanto a mariposa já se agarrou na lâmpada, de 0 a 1.
    agarrada: f32,
    /// Segundos desde que apareceu.
    veio: f32,
    saiu: Option<(Saida, f32)>,
    /// Onde acabou o último risco dele na foto da noite.
    marco: Vec2,
}

#[derive(Default)]
pub struct Atores {
    /// Pelo número na simulação e sempre na mesma ordem: a mesma noite dá a mesma foto.
    vivos: BTreeMap<u32, Vivo>,
    /// Por onde os barcos andaram, na ordem em que andaram, e há quantos segundos é manhã.
    riscos: Vec<(Vec2, Vec2)>,
    manha: f32,
}

/// O modelo de cada um. O pesqueiro tem três pinturas.
pub fn modelo(b: &Barco) -> &'static str {
    match b.tipo {
        Tipo::Pesqueiro => ["pesqueiro1", "pesqueiro2", "pesqueiro3"][b.id as usize % 3],
        Tipo::Cargueiro => "cargueiro",
        Tipo::Espelho => "espelho",
        Tipo::Lancha => "lancha",
        Tipo::Mariposa => "mariposa",
    }
}

/// De que barco fala o acontecimento.
fn quem(e: &Evento) -> Option<u32> {
    use Evento::*;
    match *e {
        Chegou(id) | DeuCorda(id) | SemCorda(id) | Acordou(id) | Pousou(id) | Sino(id) | Raspou(id) | Sumiu(id) => Some(id),
        Mostrou { id, .. } | Cobriu { id, .. } | Bateu { id, .. } | Salvou { id, .. } => Some(id),
        Anoiteceu | OndaArma(_) | OndaBate(_) | Acendeu | Raio | Amanheceu(_) => None,
    }
}

impl Atores {
    /// Lugar do mar em que isto aconteceu. O que não é de barco nenhum acontece no farol.
    pub fn onde(&self, m: &Mundo, e: &Evento) -> Vec2 {
        if let Evento::OndaArma(lado) = e {
            return rumo(*lado) * m.noite.alcance;
        }
        let Some(id) = quem(e) else { return Vec2::ZERO };
        m.barcos.iter().find(|b| b.id == id).or(self.vivos.get(&id).map(|v| &v.b)).map_or(Vec2::ZERO, |b| b.p)
    }
    pub fn evento(&mut self, e: &Evento) {
        let como = match e {
            Evento::Salvou { .. } => Saida::Cais,
            Evento::Bateu { .. } => Saida::Fundo,
            Evento::Sumiu(_) => Saida::Longe,
            Evento::Cobriu { .. } => Saida::Lampada,
            _ => return,
        };
        if let Some(v) = quem(e).and_then(|id| self.vivos.get_mut(&id)) {
            v.saiu = Some((como, 0.0));
        }
    }

    pub fn passar(&mut self, dt: f32, m: &Mundo) {
        for b in &m.barcos {
            // Quem já está no meio do mar quando a cena abre não acabou de chegar.
            let veio = if b.p.length() > m.noite.alcance - 1.0 { 0.0 } else { SURGE };
            self.vivos.entry(b.id).or_insert(Vivo { b: *b, cor: 0.0, chave: 0.0, asa: 0.0, agarrada: 0.0, veio, saiu: None, marco: b.p }).b = *b;
        }
        // A mariposa que o vento leva embora some aos poucos, como os barcos. Não é perda, e por isso ninguém avisa.
        for v in self.vivos.values_mut().filter(|v| v.saiu.is_none() && v.b.tipo == Tipo::Mariposa) {
            v.saiu = (!m.barcos.iter().any(|b| b.id == v.b.id)).then_some((Saida::Longe, 0.0));
        }
        self.manha = if m.fim.is_some() { self.manha + dt } else { 0.0 };
        for v in self.vivos.values_mut() {
            let (b, vive) = (&v.b, v.saiu.is_none());
            v.veio += dt;
            if vive && b.tipo != Tipo::Mariposa && b.p.distance(v.marco) > RISCO {
                self.riscos.push((v.marco, b.p));
                v.marco = b.p;
            }
            v.cor = if vive && b.luz > 0.0 { v.cor + dt / GANHA } else { v.cor - dt / PERDE }.clamp(0.0, 1.0);
            // A luz dá corda para um lado; andando, a chave volta pelo outro e vai parando.
            let ritmo = match b.tipo {
                Tipo::Cargueiro => 0.4,
                Tipo::Lancha => 1.8,
                _ => 1.0,
            };
            v.chave += ritmo * dt * if !vive { 0.0 } else if b.corda > 0.0 { 1.0 + 7.0 * b.corda / m.noite.corda } else { -6.0 * (b.luz / m.pavio()).min(1.0) };
            let tapa = v.saiu.is_some_and(|s| s.0 == Saida::Lampada);
            v.agarrada = if tapa { (v.agarrada + dt / AGARRA).min(1.0) } else { 0.0 };
            let aberta = b.tipo == Tipo::Mariposa && b.corda > 0.0 || tapa;
            v.asa = if aberta { v.asa + dt / ABRE } else { v.asa - dt / ABRE }.clamp(0.0, 1.0);
            if let Some((como, t)) = &mut v.saiu
                && (*como != Saida::Lampada || m.acesa())
            {
                *t += dt;
            }
        }
        self.vivos.retain(|id, v| v.saiu.map_or_else(|| m.barcos.iter().any(|b| b.id == *id), |s| s.1 < SAI));
    }

    pub fn compor(&self, cena: &mut Cena, a: &Acervo) {
        for (id, v) in &self.vivos {
            let Some(p) = a.acha(modelo(&v.b)) else { continue };
            // Defasa o balanço de cada um.
            let t = cena.t + *id as f32 * 1.7;
            if v.b.tipo == Tipo::Mariposa { mariposa(cena, p, v, t) } else { barco(cena, p, v, t) }
        }
        self.longa_exposicao(cena);
    }

    /// De manhã, a noite inteira numa foto só: o que as luzes de bordo riscaram no mar, na ordem em que riscaram.
    fn longa_exposicao(&self, cena: &mut Cena) {
        let vistos = (self.riscos.len() as f32 * (self.manha / REVELA).min(1.0)) as usize;
        for (de, ate) in &self.riscos[..vistos] {
            let (meio, bordo) = ((*ate - *de) * 0.5, (*ate - *de).perp().normalize_or_zero() * 0.6);
            for (lado, cor) in [(bordo, VERDE), (-bordo, VERMELHA)] {
                // Cada risco invade metade do vizinho: a soma dos dois não deixa emenda.
                let [de, ate] = [*de - meio + lado, *ate + meio + lado].map(|p| vec3(p.x, 0.3, p.y));
                cena.particulas.push(Particula { luz: Some(1.1), ..Particula::risco(Forma::Cisco, de, ate, TRACO, cor.extend(1.0), cena.camera.olho) });
            }
        }
    }
}

/// Luz de bordo: um ponto que se vê de longe e, enquanto ela está perto da água, o risco que deixa na laca.
fn luzinha(cena: &mut Cena, p: Vec3, tam: f32, cor: Vec3, forca: f32) {
    let ponto = |p, tam, estica, forca: f32| Particula { luz: Some(2.6 * forca), estica, ..Particula::nova(Forma::Ponto, p, tam, cor.extend(forca)) };
    cena.particulas.push(ponto(p, tam, 1.0, forca));
    cena.particulas.push(ponto(p * vec3(1.0, -1.0, 1.0), tam * 0.7, 4.0, forca * 0.35 * (1.0 - p.y / 4.0).max(0.0)));
}
/// Quanto de quem chegou já se vê: as luzes de bordo e o casco.
fn surge(v: &Vivo) -> (f32, f32) {
    ((v.veio / 0.8).min(1.0), ((v.veio - 0.5) / (SURGE - 0.5)).clamp(0.0, 1.0))
}

fn barco(cena: &mut Cena, p: &Peca, v: &Vivo, t: f32) {
    let (saida, mut f) = v.saiu.map_or((Saida::Longe, 0.0), |(s, t)| (s, t / SAI));
    let (mut onde, mut giro) = (v.b.p, v.b.giro);
    if saida == Saida::Cais {
        // Encosta de lado no rochedo, para a lanterna subir; só depois a noite o apaga.
        let k = (f / 0.6).min(1.0);
        let (k, fora) = (k * k * (3.0 - 2.0 * k), onde.normalize_or(Vec2::Y));
        let lado = [90.0, -90.0].map(|g| volta(graus(fora) + g - giro)).into_iter().min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
        (onde, giro) = (fora * mistura(onde.length(), CAIS + v.b.tipo.raio(), k), giro + lado * k);
        f = ((f - 0.7) / 0.3).max(0.0);
    }
    let (sobe, normal) = agua::onda(cena.clima.onda, cena.t, onde);
    // Brinquedo que balança como navio: 5 segundos por vez.
    let (mut lado, mut y) = ((t * TAU / 5.0).sin() * 0.09, sobe);
    if saida == Saida::Fundo {
        (lado, y) = (lado + 1.2 * f, y - 1.9 * f * f);
    }
    let m = Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, normal), vec3(onde.x, y, onde.y)) * no_mar(Vec2::ZERO, 0.0, giro) * Affine3A::from_quat(Quat::from_rotation_z(lado) * Quat::from_rotation_x((t * TAU / 4.3).sin() * 0.05));
    let (luzes, casco) = surge(v);
    let (ini, opacidade) = (cena.corpos.len(), if saida == Saida::Fundo { 1.0 } else { casco * (1.0 - f) });
    por(cena, p, m, 0.0, |_, x| if x.nome == "chave" { v.chave } else { 0.25 * (t * 2.1).sin() });
    for c in &mut cena.corpos[ini..] {
        (c.viva, c.opacidade) = (v.cor, opacidade);
    }
    // Quem vai bater pisca: o sino também se vê.
    let forca = luzes * (1.0 - f) * if v.b.sino && v.saiu.is_none() { 0.35 + 0.65 * (t * 14.0).sin().max(0.0) } else { 1.0 };
    for (nome, tam, cor) in [("luz_verde", 0.38, VERDE), ("luz_vermelha", 0.38, VERMELHA), ("luz_branca", 0.32, vec3(0.85, 0.92, 1.0))] {
        luzinha(cena, m.transform_point3(p.ponto(nome).unwrap_or(Vec3::Y)), tam, cor, forca);
    }
}

/// Agarrada na casa da lente do lado de quem olha, deitada no telhado e de costas para a câmera: as asas tapam a luz, e os dois olhos
/// delas encaram quem joga.
fn agarrada(olho: Vec3) -> (Vec3, Quat) {
    let d = vec2(olho.x, olho.z).normalize_or(Vec2::Y);
    let costas = vec3(d.x, 0.7, d.y).normalize();
    let cabeca = (Vec3::Y - costas * costas.y).normalize();
    (vec3(d.x * 1.45, 9.4, d.y * 1.45), Quat::from_mat3(&Mat3::from_cols(costas.cross(cabeca), costas, cabeca)))
}

/// Pousada, com a asa recolhida, só se veem as duas manchas: o corpo é quase preto, senão a silhueta entrega o disfarce. Acordada,
/// ela clareia, abre, sobe e bate as asas.
fn mariposa(cena: &mut Cena, p: &Peca, v: &Vivo, t: f32) {
    let (f, cobre) = v.saiu.map_or((0.0, false), |(s, t)| (t / SAI, s == Saida::Lampada));
    let (d, sobe) = (v.b.p.length(), agua::onda(cena.clima.onda, cena.t, v.b.p).0);
    let alto = sobe + v.asa * mistura(1.0, 7.6, (1.0 - (d - 3.2) / 8.0).clamp(0.0, 1.0));
    let mut m = no_mar(v.b.p, alto, v.b.giro) * Affine3A::from_rotation_z((t * TAU / 5.0).sin() * 0.06);
    let mut bate = mistura(-0.35, 0.06 + 0.34 * (t * 12.0).sin(), v.asa);
    if cobre {
        // Solta, ela vai embora por cima do mar, voando deitada outra vez.
        let ((onde, vira), voo, longe) = (agarrada(cena.camera.olho), Quat::from_rotation_y(v.b.giro.to_radians()), rumo(v.b.giro) * 9.0 * f);
        let (k, solta) = (v.agarrada * v.agarrada * (3.0 - 2.0 * v.agarrada), (f * 4.0).min(1.0));
        let p = Vec3::from(m.translation).lerp(onde, k) + vec3(longe.x, 5.0 * f, longe.y);
        let presa = k * (1.0 - solta);
        m = Affine3A::from_rotation_translation(voo.slerp(vira, presa), p);
        bate = mistura(bate, -0.22 + 0.05 * (t * 5.0).sin(), presa);
        // Sem o farol não sobra luz nenhuma aqui: um resto de céu, só nela, para se ver quem apagou a noite.
        cena.lampadas.push(Lampada { p: m.transform_point3(vec3(0.0, 3.0, 0.8)), cor: vec3(0.62, 0.72, 0.90) * 3.0 * presa, raio: 5.0 });
    }
    let viva = if cobre { 0.8 } else { v.cor };
    let (luzes, casco) = surge(v);
    let tinta = Vec3::splat(mistura(0.25, 1.0, v.asa.max(viva)));
    let poe = |cena: &mut Cena, id, m| cena.corpos.push(Corpo { viva, tinta, opacidade: casco * (1.0 - f), ..Corpo::novo(id, m) });
    poe(cena, p.id, m);
    for x in &p.partes {
        let asa = x.nome.starts_with("asa");
        let gira = Quat::from_axis_angle(x.eixo, if asa { bate } else { 0.12 * (t * 3.0).sin() });
        let onde = m * Affine3A::from_scale_rotation_translation(vec3(if asa { mistura(0.42, 1.0, v.asa) } else { 1.0 }, 1.0, 1.0), gira, x.pivo);
        poe(cena, x.id, onde);
        // As manchas da asa de baixo brilham da mesma cor: de longe, duas luzes de barco.
        let olho = match x.nome.as_str() {
            "asa_baixo_esquerda" => p.ponto("olho_esquerdo"),
            "asa_baixo_direita" => p.ponto("olho_direito"),
            _ => None,
        };
        if let Some(q) = olho {
            luzinha(cena, onde.transform_point3(q - x.pivo), mistura(0.38, 0.48, v.asa), vec3(1.0, 0.90, 0.62), luzes * (1.0 - f));
        }
    }
}
