//! O que não sai do lugar: o mar, o rochedo com o farol, o facho, as pedras, a parede de lanternas e a chave de corda
//! que é o relógio da noite. E a manhã que chega.
use crate::acervo::{Acervo, Luz, Parte, Peca};
use forja::cor;
use forja::ruido::mistura;
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};
use motor::cena::Tipo;
use motor::{Cena, Clima, Corpo, Facho, Lampada, Particula, agua, clima};
use simula::mar::{ALTA, ALTURA, CAIS, LUZ};
use simula::mundo::{AVISO, LADO_DA_ONDA, PEDRA_ACESA, REFLEXO};
use simula::{Evento, Mundo, graus, rumo, volta};
use std::f32::consts::TAU;

/// A luz do farol quando ilumina alguma coisa. O laranja puro da lâmpada mataria o azul dos barcos.
pub const QUENTE: Vec3 = vec3(1.0, 0.70, 0.40);
/// A mesma luz depois de bater na chapa sem tinta.
const POLIDA: Vec3 = vec3(0.86, 0.88, 0.84);
/// As três luas. No temporal o mar cresce; no nevoeiro ele deita, e o mundo fecha onde o facho acaba: pela beira, e não com um
/// véu na frente de tudo.
const LUAS: [Clima; 3] = [
    clima::LACA,
    Clima { onda: 1.35, nuvens: 1.0, ceu: vec3(0.080, 0.100, 0.140), ..clima::LACA },
    Clima { onda: 0.22, neblina: vec3(0.030, 0.039, 0.053), neblina_dist: 0.003, neblina_de: 14.0, neblina_ate: 24.0, ..clima::LACA },
];
/// O dia que chega: chumbo no mar e um fio de pêssego nas cristas, com o sol ainda baixo por trás do farol.
const MANHA: Clima = Clima {
    sol: vec3(-0.16, 0.40, -0.90),
    sol_cor: vec3(1.60, 0.98, 0.60),
    ceu: vec3(0.17, 0.20, 0.25),
    chao: vec3(0.05, 0.05, 0.06),
    neblina: vec3(0.11, 0.10, 0.11),
    zenite: vec3(0.07, 0.09, 0.12),
    agua_funda: vec3(0.016, 0.019, 0.023),
    noite: 0.4,
    cor_no_escuro: 1.0,
    ..clima::LACA
};
/// O relâmpago, frio, no mar inteiro: é nele que se veem as pedras que acabaram de mudar de lugar. A luz vem da frente, para elas se
/// lerem pelo lado que a câmera vê, e o mar fica escuro em volta.
const CLARAO: Clima = Clima {
    sol: vec3(0.42, 0.62, 0.66),
    sol_cor: vec3(7.0, 8.2, 10.0),
    ceu: vec3(0.46, 0.56, 0.74),
    chao: vec3(0.10, 0.12, 0.16),
    neblina: vec3(0.08, 0.10, 0.14),
    zenite: vec3(0.09, 0.11, 0.15),
    noite: 0.5,
    cor_no_escuro: 0.7,
    ..clima::LACA
};
/// Quanto ele dura, em segundos: o de estalo e o suave, para quem não pode com luz que pisca.
const ESTALO: f32 = 0.5;
const SUAVE: f32 = 1.4;
/// Segundos finais da noite em que o céu já clareia, e os que a lanterna leva para subir pela corda.
const CLAREIA: f32 = 12.0;
const SOBE: f32 = 1.4;
/// Quantas vagas fazem o arco da onda grande, e a largura de cada uma no modelo.
const VAGAS: usize = 9;
const LARGA: f32 = 3.4;
/// Raio dos cinco modelos de pedra. As duas últimas são altas, e só elas fazem sombra.
const PEDRAS: [(&str, f32); 5] = [("pedra1", 0.80), ("pedra2", 1.02), ("pedra3", 1.25), ("pedra4", 1.47), ("pedra5", 1.70)];

/// Luz de um modelo já no mundo, com o tremor de fogo de cada uma.
fn lampada(l: &Luz, m: &Affine3A, forca: f32, t: f32) -> Lampada {
    let p = m.transform_point3(l.p);
    let f = p.x * 3.1 + p.z * 1.7;
    let treme = 1.0 - l.tremula * (0.16 + 0.12 * (t * 9.0 + f).sin() + 0.09 * (t * 23.0 + f * 2.0).sin());
    Lampada { p, cor: l.cor * forca * treme, raio: l.raio * (0.94 + 0.06 * treme) }
}
/// Põe um modelo inteiro na cena: corpo, partes e luzes. `giro` diz quanto cada parte virou no eixo dela.
pub fn por(cena: &mut Cena, p: &Peca, m: Affine3A, aceso: f32, giro: impl Fn(usize, &Parte) -> f32) {
    cena.corpos.push(Corpo { aceso, ..Corpo::novo(p.id, m) });
    for (k, x) in p.partes.iter().enumerate() {
        cena.corpos.push(Corpo { aceso, ..Corpo::novo(x.id, m * Affine3A::from_rotation_translation(Quat::from_axis_angle(x.eixo, giro(k, x)), x.pivo)) });
    }
    cena.lampadas.extend(p.luzes.iter().map(|l| lampada(l, &m, aceso, cena.t)));
}
/// Deitado na água, virado para `giro` graus.
pub fn no_mar(p: Vec2, y: f32, giro: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(giro.to_radians()), vec3(p.x, y, p.y))
}

#[derive(Default)]
pub struct Cenario {
    /// Quanto já é dia, de 0 a 1.
    manha: f32,
    /// Lanternas que ainda sobem do cais: de onde saíram e há quantos segundos.
    sobem: Vec<(Vec3, f32)>,
    /// Segundos desde o último raio.
    raio: Option<f32>,
}

impl Cenario {
    pub fn evento(&mut self, e: &Evento, p: Vec2) {
        if let Evento::Salvou { lanternas, .. } = e {
            self.sobem.extend((0..*lanternas).map(|k| (vec3(p.x, 1.2, p.y), -0.25 * k as f32)));
        }
        if *e == Evento::Raio {
            self.raio = Some(0.0);
        }
    }
    pub fn passar(&mut self, dt: f32, m: &Mundo) {
        let quer = if m.fim.is_some() { 1.0 } else { 0.35 * (1.0 - (m.noite.dura - m.t) / CLAREIA).clamp(0.0, 1.0) };
        self.manha += (quer - self.manha) * (1.0 - (-dt * 0.9).exp());
        self.sobem.iter_mut().for_each(|s| s.1 += dt);
        self.sobem.retain(|s| s.1 < SOBE);
        self.raio = self.raio.map(|t| t + dt).filter(|t| *t < SUAVE);
    }
    /// O estalo já nasce no máximo e some depressa; o suave sobe e desce sem piscar.
    pub fn clima(&self, lua: usize, suave: bool) -> Clima {
        let c = LUAS[lua].misturar(&MANHA, self.manha);
        let Some(t) = self.raio else { return c };
        let forca = if suave { 0.3 * (t / SUAVE * TAU * 0.5).sin() } else { (1.0 - t / ESTALO).max(0.0).powi(2) };
        // O mar e a névoa ficam como estavam: clarão não muda onda de tamanho.
        let clarao = Clima { onda: c.onda, neblina_dist: c.neblina_dist, neblina_de: c.neblina_de, neblina_ate: c.neblina_ate, ..CLARAO };
        // Manda no lado da luz quem ilumina mais: acabado o clarão, é a lua de novo, e o mar não perde as cristas.
        let sol = (c.sol * c.sol_cor.y + CLARAO.sol * CLARAO.sol_cor.y * forca).normalize_or(c.sol);
        Clima { sol, ..c.misturar(&clarao, forca) }
    }
    /// Força da lâmpada: apaga de dia e enquanto falta manivela.
    fn lampada(&self, m: &Mundo) -> f32 {
        if m.acesa() { 1.0 - self.manha } else { 0.0 }
    }

    pub fn compor(&self, cena: &mut Cena, m: &Mundo, a: &Acervo) {
        let forca = self.lampada(m);
        if let Some(p) = a.acha("farol") {
            por(cena, p, Affine3A::IDENTITY, forca, |_, _| m.giro.to_radians());
            faroleiro(cena, m, a, p);
        }
        facho(cena, m, forca);
        if let Some(p) = a.acha("rochedo") {
            por(cena, p, Affine3A::IDENTITY, 0.0, |_, _| 0.0);
            self.lanternas(cena, m, a, p);
        }
        if let Some(p) = a.acha("relogio") {
            // Uma volta por noite; quando a chave para no pino vermelho, amanhece.
            let onde = no_mar(rumo(-28.0) * 2.25, 0.95, 0.0) * Affine3A::from_scale(Vec3::splat(1.5));
            let ini = cena.corpos.len();
            por(cena, p, onde, 0.0, |_, _| -TAU * (m.t / m.noite.dura).min(1.0));
            // É por ele que se sabe quanto falta: a cor fica, mesmo longe de toda luz.
            cena.corpos[ini..].iter_mut().for_each(|c| (c.viva, c.tinta) = (0.8, Vec3::splat(1.5)));
        }
        // A onda grande fecha o cerco pelo lado dela: levanta do mar, cresce e se aperta. É nela que se vê para onde não virar o vidro.
        if let (Some((lado, falta)), Some(p)) = (m.onda, a.acha("vaga")) {
            let (raio, veio) = (mistura(2.8, m.noite.alcance, falta / AVISO), ((AVISO - falta) / 0.5).min(1.0));
            let larga = raio * (2.0 * LADO_DA_ONDA).to_radians() / VAGAS as f32 / LARGA * 1.15;
            for k in 0..VAGAS {
                let s = mistura(-1.0, 1.0, k as f32 / (VAGAS - 1) as f32);
                let alto = veio * (1.35 - 0.6 * s * s) * (1.0 + 0.10 * (cena.t * 6.0 + k as f32 * 2.1).sin());
                let g = lado + s * LADO_DA_ONDA;
                let onde = no_mar(rumo(g) * raio, 0.0, g + 180.0) * Affine3A::from_scale(vec3(larga, alto.max(0.01), 1.0));
                cena.corpos.push(Corpo { aceso: 1.0, sombra: false, ..Corpo::novo(p.id, onde) });
            }
        }
        // De manhã e no clarão do raio a pedra aparece inteira, e não só o contorno.
        let claro = (2.0 * (1.0 - cena.clima.noite)).clamp(0.0, 1.0);
        for o in &m.pedras {
            let k = ((o.raio - 0.8) / 0.9 * 4.0).round() as usize;
            let (nome, raio) = if o.casco { ("encalhado", o.raio) } else { PEDRAS[if o.raio < ALTA { k.min(2) } else { k.clamp(3, 4) }] };
            let Some(p) = a.acha(nome) else { continue };
            let acesa = (o.acesa / PEDRA_ACESA).min(1.0);
            // Casco velho avisa, mas nunca brilha mais que barco vivo.
            let (pouca, tinta) = if o.casco { (0.5, 0.75) } else { (0.75, 1.15) };
            // Só faz sombra a pedra que a regra conta, e com a altura da regra: o que se vê escuro é o que está escuro.
            let (e, sombra) = (o.raio / raio, m.noite.sombra && o.sombra().is_some());
            let onde = no_mar(o.p, 0.0, o.p.x * 91.0 + o.p.y * 57.0) * Affine3A::from_scale(vec3(e, 1.0, e));
            cena.corpos.push(Corpo { tinta: Vec3::splat(mistura(pouca, tinta, acesa.max(claro))), sombra, ..Corpo::novo(p.id, onde) });
            if acesa > 0.0 && !o.casco {
                // Curta e por cima: clareia a pedra, e não a água em volta, que ninguém está iluminando.
                let topo = if o.raio < ALTA { 1.0 } else { ALTURA };
                cena.lampadas.push(Lampada { p: vec3(o.p.x, topo + 0.9, o.p.y), cor: QUENTE * 5.0 * acesa, raio: topo + 0.8 });
            }
            if let Some(b) = a.acha("boia").filter(|_| o.boia) {
                // Amarrada do lado do farol, e maior que o modelo: de tão longe, 0,8 u são poucos pixels.
                let p = o.p - o.p.normalize_or_zero() * (o.raio + 1.0);
                let balanca = (cena.t * 1.3 + o.p.x).sin();
                let onde = no_mar(p, agua::onda(cena.clima.onda, cena.t, p).0, 0.0) * Affine3A::from_rotation_z(0.12 * balanca) * Affine3A::from_scale(Vec3::splat(1.8));
                por(cena, b, onde, 1.0, |_, _| -0.4 * balanca);
            }
        }
    }

    /// A parede de lanternas, que é o placar, e o clarão que ela deixa no mar em volta.
    fn lanternas(&self, cena: &mut Cena, m: &Mundo, a: &Acervo, rochedo: &Peca) {
        // Uma tampa para cada pintura de pesqueiro.
        let Some(pecas) = ["lanterna", "lanterna2", "lanterna3"].map(|n| a.acha(n)).into_iter().collect::<Option<Vec<_>>>() else { return };
        let varal: Vec<Vec3> = rochedo.pontos.iter().filter(|q| q.0.starts_with("lanterna")).map(|q| q.1).collect();
        let penduradas = (m.partida.lanternas as usize).saturating_sub(self.sobem.len());
        let antes = cena.lampadas.len();
        let mut acende = |onde: Vec3, k: usize, clarao: f32| {
            let balanca = Quat::from_rotation_z(0.10 * (cena.t * 1.4 + k as f32 * 1.9).sin());
            por(cena, pecas[k % 3], Affine3A::from_scale_rotation_translation(Vec3::splat(1.9), balanca, onde), 1.0, |_, _| 0.0);
            cena.particulas.push(Particula { luz: Some(1.1), ..Particula::nova(Tipo::Ponto, onde - Vec3::Y * 0.25, clarao, cor::LUZ_QUENTE.extend(1.0)) });
        };
        varal.iter().take(penduradas).enumerate().for_each(|(k, q)| acende(*q, k, 0.16));
        for (k, (de, t)) in self.sobem.iter().enumerate() {
            let (para, f) = (varal.get(penduradas + k).or(varal.last()).copied().unwrap_or(*de), (t / SOBE).clamp(0.0, 1.0));
            let (f, barriga) = (f * f * (3.0 - 2.0 * f), (f * TAU * 0.5).sin());
            // Prêmio tem de ser visto: ela dá a volta por fora da torre, com um clarão em volta.
            let (a, b) = (graus(vec2(de.x, de.z)), graus(vec2(para.x, para.z)));
            let p = rumo(a + volta(b - a) * f) * (mistura(CAIS, 2.0, f) + barriga);
            acende(vec3(p.x, mistura(de.y, para.y, f) + barriga * 1.6, p.y), penduradas + k, mistura(1.4, 0.3, f));
        }
        // Cada canto do mar aceita oito luzes, e mais que isso risca a torre: três lanternas vizinhas iluminam como uma.
        let soltas = cena.lampadas.split_off(antes);
        cena.lampadas.extend(soltas.chunks(3).map(|c| Lampada { p: c.iter().map(|l| l.p).sum::<Vec3>() / c.len() as f32, cor: c.iter().map(|l| l.cor).sum(), raio: c[0].raio }));
        // Clareia o lado do mar em que há lanterna pendurada.
        for g in [45.0, 135.0, 225.0, 315.0] {
            let quantas = varal.iter().take(penduradas).filter(|q| volta(graus(vec2(q.x, q.z)) - g).abs() <= 45.0).count() as f32;
            let p = rumo(g) * 4.2;
            if quantas > 0.0 {
                cena.lampadas.push(Lampada { p: vec3(p.x, 1.6, p.y), cor: QUENTE * 0.36 * quantas, raio: m.partida.claro() + 0.5 });
            }
        }
    }
}

/// O faroleiro no sarilho da varanda. Os braços só andam com a manivela; a chave das costas nunca para.
fn faroleiro(cena: &mut Cena, m: &Mundo, a: &Acervo, farol: &Peca) {
    let (Some(p), Some((_, onde, olha))) = (a.acha("faroleiro"), farol.pontos.iter().find(|q| q.0 == "manivela")) else { return };
    let braco = if m.manivela > 0.0 { 0.5 * (m.manivela * 9.0).sin() } else { 0.0 };
    // Maior que o modelo, como a lanterna e a boia, e com o casaco sempre em cor: é gente, e daqui são poucos pixels.
    let onde = Affine3A::from_rotation_translation(Quat::from_rotation_y(olha.to_radians()), *onde) * Affine3A::from_scale(Vec3::splat(1.7));
    let (t, ini) = (cena.t, cena.corpos.len());
    por(cena, p, onde, 0.0, |_, x| if x.nome == "chave" { t * 0.8 } else { braco });
    cena.corpos[ini..].iter_mut().for_each(|c| (c.viva, c.tinta) = (1.0, Vec3::splat(1.8)));
}

/// O facho são dois. O que ilumina é uma lâmina em pé: do cais ao fim do mar, na largura que a regra conta e da altura que dá à
/// pedra a sombra da regra. Ele sai de fora da varanda, senão a grade faria um risco de sombra na água. O que se vê no ar sai da
/// lâmpada, vai até onde a luz vai e é redondo, para não virar cortina; ele quase não ilumina, senão clarearia a sombra. Apagados,
/// continuam na cena: acender não pode parar o jogo.
fn facho(cena: &mut Cena, m: &Mundo, forca: f32) {
    let (dir, longe, meio) = (rumo(m.giro), m.noite.alcance, m.largura() * 0.5);
    let sai = |(y, r): (f32, f32), desce: f32, alcance: f32, luz: f32| Facho::novo(vec3(dir.x * r, y, dir.y * r), vec3(dir.x, -desce, dir.y), alcance, QUENTE * luz * forca);
    cena.fachos.push(Facho { boca: 0.3, abre: meio * 0.92, borda: 2.0, lamina: 42.0, ar: 0.0, ..sai(LUZ, 0.47, longe * 1.5, 15.0) });
    // Virado para a câmera, o ar acende muito mais: ali ele pede menos.
    let ar = mistura(20.0, 8.0, dir.y.max(0.0));
    cena.fachos.push(Facho { boca: 0.45, abre: meio * 0.6, borda: 4.0, ar, sombra: false, ..sai((9.0, 0.45), 9.0 / longe, longe * 1.15, 1.0) });
    cena.particulas.push(Particula { luz: Some(1.8 * forca), ..Particula::nova(Tipo::Ponto, vec3(dir.x * 0.45, 9.0, dir.y * 0.45), 0.9, cor::LUZ_QUENTE.extend(1.0)) });
    // O casco polido rebate a luz até onde a regra conta, e é com ela que se ilumina atrás da pedra. Mais fria, para se saber
    // que não é a da torre.
    for (_, o, d) in m.reflexos() {
        let sai = |r: f32, desce: f32, luz: f32| Facho::novo(vec3(o.x + d.x * r, 1.2, o.y + d.y * r), vec3(d.x, -desce, d.y), REFLEXO.0 * 1.3, POLIDA * luz * forca);
        cena.fachos.push(Facho { boca: 0.4, abre: REFLEXO.1 * 0.9, borda: 2.0, lamina: 32.0, ar: 0.0, sombra: false, ..sai(0.8, 0.15, 10.0) });
        cena.fachos.push(Facho { boca: 0.3, abre: REFLEXO.1 * 0.5, borda: 4.0, ar: 5.0, sombra: false, ..sai(0.4, 0.04, 7.0) });
        cena.particulas.push(Particula { luz: Some(2.2 * forca), ..Particula::nova(Tipo::Ponto, vec3(o.x, 1.3, o.y), 1.5, POLIDA.extend(1.0)) });
    }
}

#[cfg(test)]
mod testes {
    use simula::Tipo;
    use simula::mar::ALTURA;

    /// A proa que bate na regra é a proa que se vê.
    #[test]
    fn casco_tem_o_comprimento_da_regra() {
        for (nome, tipo) in [("pesqueiro1", Tipo::Pesqueiro), ("cargueiro", Tipo::Cargueiro), ("espelho", Tipo::Espelho), ("lancha", Tipo::Lancha)] {
            let (a, b) = barcos::CATALOGO.iter().find(|r| r.0 == nome).unwrap().1().malha.limites();
            assert!((b.z - tipo.meio()).abs() < 0.3 && (-a.z - tipo.meio()).abs() < 0.3, "{nome} vai de {} a {} u, e a regra conta {}", a.z, b.z, tipo.meio());
        }
    }

    /// A sombra da regra conta com a altura da pedra: se o modelo mudar, a conta tem de mudar junto.
    #[test]
    fn pedra_alta_tem_a_altura_da_regra() {
        for nome in ["pedra4", "pedra5"] {
            let faz = rochedo::CATALOGO.iter().find(|r| r.0 == nome).unwrap().1;
            let alto = faz().malha.limites().1.y;
            assert!((alto - ALTURA).abs() < 0.2, "{nome} tem {alto} u, e a regra conta {ALTURA}");
        }
    }
}
