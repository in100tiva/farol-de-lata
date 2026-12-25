//! Os mesmos gestos no corpo de quatro patas, e a conta que os põe nos ossos.
//!
//! É o mesmo enum de propósito: o jogo manda `Andar`, `Golpear` ou `Morrer` sem saber quem é o personagem, e a
//! duração, o passo e a batida continuam valendo. Quem decide é o repouso: tronco deitado cai aqui. Gesto que
//! não faz sentido num bicho (serrar, dançar) vira [`parado`], e a ferramenta some.
use crate::Gesto;
use crate::corpo::{Bola, Jeito, LADO, Pe, Porte, base as de_pe, encher, filme, giro, pe};
use crate::marcha::{Passada, vai};
use crate::ritmo::Ritmo::{Arranca, Estala, Freia, Macio, Reto};
use crate::ritmo::{Instante, lombada, onda, treme};
use forja::esqueleto::{Membro, Osso, Pose, Repouso};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// Volume do bicho padrão, para saber o que encosta no chão quando ele se deita.
const TRONCO: [Bola; 3] = [(Osso::Quadril, vec3(0.0, -0.01, 0.0), 0.115), (Osso::Barriga, vec3(0.0, -0.015, 0.0), 0.12), (Osso::Peito, vec3(0.0, -0.03, 0.02), 0.135)];

impl Jeito {
    /// Como em pé, mas os braços são patas da frente (`pata`) e o rabo nasce na bacia. A medida é a de um
    /// bicho de 0,44 u de perna e 0,56 u de tronco.
    pub fn montar_de_quatro(&self, rep: &Repouso) -> Pose {
        use Osso::*;
        let porte = Porte::de(rep);
        let r = |o: Osso| rep[o as usize];
        let mut p = Pose::nova();
        p.t[Quadril as usize] = self.quadril * porte.perna;
        for (o, g) in [(Quadril, self.quadril_g), (Barriga, self.barriga), (Peito, self.peito), (Topo2, self.topo), (Topo3, self.topo)] {
            p.girar(o, g.x, g.y, g.z);
        }
        encher(&mut p, rep, vec3(1.0 + 0.09 * self.ar, 1.0 + 0.11 * self.ar, 1.0), Vec3::ZERO);
        p.t[Cabeca as usize] = self.pescoco * porte.tronco;
        p.orientar(rep, Cabeca, giro(self.cabeca));
        self.rosto(&mut p, &porte);
        if self.deitado > 0.0 {
            p.t[Quadril as usize].y -= self.deitado * porte.mais_baixo(&p, rep, &TRONCO);
        }
        // O pai do `Solto` é o peito: o rabo volta para a bacia, onde nasce.
        let (w, corpo) = (p.mundo(rep), giro(self.quadril_g));
        let bacia = w[Quadril as usize];
        p.t[Solto as usize] = w[Peito as usize].inverse().transform_point3(bacia.transform_point3(r(Solto) - r(Quadril))) - (r(Solto) - r(Peito));
        p.orientar(rep, Solto, corpo * giro(self.rabo));
        // Tombado de lado, as patas vão com o corpo em vez de ficar no chão.
        let tomba = self.quadril_g.z.to_radians().sin().powi(2);
        // Deitado de barriga, a coxa corre rente ao corpo em vez de subir acima das costas.
        let rente = self.deitado * (1.0 - tomba);
        let patas = [(Membro::PernaE, CoxaE, PeE, &self.pe[0], 1.0), (Membro::PernaD, CoxaD, PeD, &self.pe[1], 1.0), (Membro::BracoE, BracoE, MaoE, &self.pata[0], -1.0), (Membro::BracoD, BracoD, MaoD, &self.pata[1], -1.0)];
        for (l, (membro, junta, osso, f, joelho)) in patas.into_iter().enumerate() {
            let s = LADO[l % 2];
            let (tornozelo, vira, sola) = f.no_chao(r(osso), s, &porte);
            let alvo = tornozelo.lerp(bacia.transform_point3(tornozelo - r(Quadril)), tomba);
            // A omoplata corre sobre as costelas: o ombro vai um terço do caminho junto com a pata.
            if joelho < 0.0 {
                let anda = alvo.z - w[junta as usize].translation.z - (r(osso).z - r(junta).z);
                p.t[junta as usize].z += (0.33 * anda).clamp(-0.09, 0.09) * porte.tronco * (1.0 - tomba);
            }
            // Joelho para a frente, cotovelo para trás.
            p.alcancar(rep, membro, alvo, corpo * vira * vec3(0.15 * s, 0.3 - 0.8 * rente, joelho)).orientar(rep, osso, sola.slerp(corpo * sola, tomba));
        }
        p.s[Item as usize] = Vec3::splat(0.001);
        p.girar(Raiz, 0.0, self.gira, 0.0);
        p.t[0] = self.raiz * porte.perna;
        p
    }
}

/// Plantado nas quatro patas, cabeça baixa à frente dos ombros.
const fn base() -> Jeito {
    Jeito { quadril: vec3(0.0, -0.012, 0.0), barriga: Vec3::ZERO, peito: Vec3::ZERO, cabeca: vec3(4.0, 0.0, 0.0), pe: [pe(0.0, 0.0, 0.0).abre(6.0); 2], pata: [pe(0.0, 0.0, 0.0).abre(4.0); 2], ..de_pe() }
}

/// A passada do gesto neste corpo: a pata fica no chão o tanto que a perna alcança, e o resto é voo. Perna
/// muito curta dá duas passadas por volta.
fn passada(c: &Instante, alto: f32, sai: f32) -> (Passada, f32) {
    let n = if c.perna < 0.7 { 2.0 } else { 1.0 };
    let passo = c.passo / (n * c.perna);
    let apoio = (0.46 / passo).min(0.62);
    let p = Passada { passo, apoio, frente: 0.46 * passo * apoio, alto: alto / n, pousa: 4.0, sai, demora: 0.0 };
    (p, (c.q - 1.0) / c.fim * n)
}

/// Uma pata de cada vez: traseira esquerda, dianteira esquerda, traseira direita, dianteira direita. A cabeça
/// balança a cada pata da frente que pousa.
pub fn andar(c: &Instante) -> Jeito {
    let (p, u) = passada(c, 0.10, 34.0);
    let (lado, frente, alto) = (vai(u - 0.30), vai(u), vai(2.0 * (u - 0.30)));
    let pata = |atraso: f32| Pe { abre: 5.0, ..p.pe(u - atraso) };
    Jeito {
        quadril: vec3(0.012 * lado, -0.040 + 0.010 * alto, 0.0),
        quadril_g: vec3(1.5 * vai(2.0 * u), 5.0 * frente, 4.0 * lado),
        barriga: vec3(0.0, -4.0 * frente, 0.0),
        peito: vec3(-1.5 * vai(2.0 * u), -6.0 * vai(u - 0.25), -3.0 * lado),
        cabeca: vec3(9.0 + 4.0 * vai(2.0 * (u - 0.40)), 3.0 * frente, 0.0),
        pescoco: vec3(0.0, -0.05 + 0.014 * vai(2.0 * (u - 0.40)), 0.03),
        pe: [pata(0.0), pata(0.5)],
        pata: [pata(0.25), pata(0.75)],
        rabo: vec3(4.0 * alto, 14.0 * vai(u - 0.40), 0.0),
        topo: vec3(4.0 * vai(2.0 * (u - 0.45)), 0.0, 0.0),
        ..base()
    }
}

/// Trote: as patas pousam em diagonal, com um salto no meio. Serve para correr.
pub fn trotar(c: &Instante) -> Jeito {
    let (p, u) = passada(c, 0.14, 44.0);
    let (frente, voa) = (vai(u), vai(2.0 * (u - 0.43)));
    let pata = |atraso: f32| Pe { abre: 3.0, ..p.pe(u - atraso) };
    Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.0, -0.045 + 0.020 * voa, 0.0),
        quadril_g: vec3(3.0 + 3.0 * voa, 4.0 * frente, 0.0),
        barriga: vec3(-2.0 * voa, -3.0 * frente, 0.0),
        peito: vec3(-3.0 * voa, -4.0 * frente, 0.0),
        cabeca: vec3(6.0 - 5.0 * voa, 0.0, 0.0),
        pescoco: vec3(0.0, -0.03 + 0.02 * voa, 0.05),
        pe: [pata(0.0), pata(0.5)],
        pata: [pata(0.5), pata(0.0)],
        rabo: vec3(26.0 + 10.0 * vai(2.0 * (u - 0.1)), 6.0 * frente, 0.0),
        topo: vec3(-16.0 + 8.0 * voa, 0.0, 0.0),
        queixo: 9.0 + 4.0 * voa,
        ..base()
    }
}

/// Em pé, respirando, rabo de um lado para o outro. Volta comprida dá tempo de olhar em volta e, uma vez a
/// cada duas, de cheirar o chão.
pub fn parado(c: &Instante) -> Jeito {
    let k = c.q / c.fim;
    // Vezes inteiras por volta, para a emenda não aparecer.
    let vezes = |quadros: f32| (TAU * k * (c.fim / quadros).round().max(1.0)).sin();
    let olha = |g: f32| Jeito { quadril: vec3(0.006, -0.012, 0.0), peito: vec3(-2.0, 0.10 * g, 0.0), cabeca: vec3(-4.0, g, 0.12 * g), pescoco: vec3(0.0, 0.03, 0.0), topo: vec3(-6.0, 0.0, 0.0), ..base() };
    let cheira = Jeito { quadril: vec3(0.0, -0.030, 0.02), quadril_g: vec3(5.0, 0.0, 0.0), barriga: vec3(4.0, 0.0, 0.0), peito: vec3(20.0, 0.0, 0.0), cabeca: vec3(46.0, 8.0, 0.0), pescoco: vec3(0.0, -0.16, 0.05), topo: vec3(10.0, 0.0, 0.0), ..base() };
    let mut j = if c.fim < 40.0 {
        base()
    } else {
        let meio = if c.variante(2) == 1 { cheira } else { olha(-40.0) };
        filme(k, &[(0.0, Reto, base()), (0.12, Reto, base()), (0.17, Estala, olha(38.0)), (0.36, Reto, olha(38.0)), (0.46, Macio, meio), (0.70, Reto, meio), (0.80, Macio, base()), (1.0, Reto, base())])
    };
    j.cabeca.x += 2.5 * lombada(k, 0.44, 0.72) * vezes(4.0);
    j.ar = 0.5 + 0.5 * vezes(32.0);
    j.rabo = vec3(4.0, 13.0 * vezes(16.0), 0.0);
    j
}

/// Mordida: senta o peso nas patas de trás, salta com a boca aberta e fecha os dentes na batida; sacode a cabeça
/// antes de largar.
pub fn atacar(c: &Instante) -> Jeito {
    let espreita = Jeito { quadril: vec3(0.0, -0.045, -0.02), peito: vec3(6.0, 0.0, 0.0), cabeca: vec3(6.0, 0.0, 0.0), pescoco: vec3(0.0, -0.08, 0.03), rabo: vec3(22.0, 0.0, 0.0), topo: vec3(-18.0, 0.0, 0.0), testa: vec2(0.0, 18.0), queixo: 8.0, ..base() };
    let arma = Jeito { quadril: vec3(0.0, -0.080, -0.095), quadril_g: vec3(-4.0, 0.0, 0.0), peito: vec3(14.0, 0.0, 0.0), cabeca: vec3(0.0, 0.0, 0.0), pescoco: vec3(0.0, -0.10, -0.05), rabo: vec3(34.0, 0.0, 0.0), queixo: 14.0, ar: 0.7, ..espreita };
    let salta = Jeito { quadril: vec3(0.0, -0.010, 0.04), quadril_g: vec3(-12.0, 0.0, 0.0), peito: vec3(-4.0, 0.0, 0.0), cabeca: vec3(-12.0, 0.0, -8.0), pescoco: vec3(0.0, 0.0, 0.06), pata: [pe(0.0, 0.12, 0.13).ponta(30.0), pe(0.0, 0.10, 0.10).ponta(30.0)], pe: [espreita.pe[0].ponta(30.0), espreita.pe[1].ponta(30.0)], queixo: 40.0, boca: vec2(1.0, 1.0), ..arma };
    let morde = Jeito { quadril: vec3(0.0, -0.045, 0.110), quadril_g: vec3(4.0, 0.0, 0.0), peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(16.0, 0.0, -12.0), pescoco: vec3(0.0, -0.03, 0.13), pata: [pe(0.0, 0.0, 0.15), pe(0.0, 0.0, 0.12)], pe: [espreita.pe[0].ponta(34.0), espreita.pe[1].ponta(24.0)], queixo: 0.0, boca: base().boca, ar: 0.0, ..salta };
    let puxa = Jeito { quadril: vec3(0.0, -0.060, 0.030), cabeca: vec3(2.0, 0.0, 6.0), pescoco: vec3(0.0, -0.05, 0.03), pata: [pe(0.0, 0.0, 0.15), pe(0.0, 0.0, 0.0)], ..morde };
    let mut j = filme(c.q, &[(0.0, Reto, espreita), (2.5, Freia, arma), (3.2, Reto, arma), (4.2, Reto, salta), (5.0, Arranca, morde), (6.0, Reto, morde), (8.0, Macio, puxa), (c.fim, Macio, espreita)]);
    let sacode = lombada(c.q, 5.0, 8.5) * onda(c.q - 5.0, 2.0 + 0.4);
    j.cabeca += vec3(0.0, 14.0, 20.0) * sacode;
    j.pata[1].p.y += 0.04 * lombada(c.q, 6.0, 8.0);
    j.pata[0].p.y += 0.04 * lombada(c.q, 8.0, c.fim);
    j
}

/// A pancada levanta a frente do corpo, com uma pata no ar e o rabo entre as pernas; depois encolhe e se refaz.
pub fn ferido(c: &Instante) -> Jeito {
    let bate = Jeito { quadril: vec3(0.0, -0.050, -0.060), quadril_g: vec3(-9.0, 6.0, -5.0), barriga: vec3(4.0, 6.0, 0.0), peito: vec3(-8.0, 10.0, 0.0), cabeca: vec3(-26.0, 24.0, 14.0), pescoco: vec3(0.0, 0.03, -0.05), pata: [pe(0.02, 0.0, 0.0), pe(0.03, 0.11, 0.05).ponta(34.0)], rabo: vec3(-40.0, 0.0, 0.0), topo: vec3(22.0, 0.0, 0.0), queixo: 30.0, boca: vec2(1.0, 1.0), olho: [1.0; 2], testa: vec2(0.02, -14.0), ..base() };
    let encolhe = Jeito { quadril: vec3(0.0, -0.095, -0.045), quadril_g: vec3(2.0, 0.0, 0.0), barriga: Vec3::ZERO, peito: vec3(8.0, 0.0, 0.0), cabeca: vec3(20.0, 10.0, 6.0), pescoco: vec3(0.0, -0.14, -0.02), pata: [pe(0.02, 0.0, 0.0), pe(0.03, 0.03, 0.01).ponta(20.0)], topo: vec3(-20.0, 0.0, 0.0), queixo: 6.0, olho: [0.6; 2], ..bate };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (1.0, Freia, bate), (2.0, Reto, bate), (4.5, Macio, encolhe), (5.0, Reto, encolhe), (c.fim, Macio, base())]);
    j.cabeca.z += 3.0 * treme(c.q) * lombada(c.q, 1.0, 5.0);
    if c.canhoto() { j.espelho() } else { j }
}

/// As patas da frente falham, o corpo balança e tomba de lado na batida; as pernas quicam e param. Metade cai
/// para cada lado.
pub fn morrer(c: &Instante) -> Jeito {
    // Quadros de uma queda de 20: a despedida, de 60, é a mesma em câmera lenta.
    let q = c.q * 20.0 / c.fim;
    let leva = Jeito { quadril: vec3(0.0, -0.050, -0.040), quadril_g: vec3(-7.0, 0.0, 0.0), peito: vec3(-8.0, 0.0, 0.0), cabeca: vec3(-28.0, 14.0, 10.0), rabo: vec3(-20.0, 0.0, 0.0), queixo: 28.0, boca: vec2(1.0, 1.0), olho: [0.8; 2], topo: vec3(20.0, 0.0, 0.0), ..base() };
    let falha = Jeito { quadril: vec3(0.015, -0.100, 0.0), quadril_g: vec3(12.0, 0.0, -9.0), peito: vec3(10.0, 0.0, 0.0), cabeca: vec3(30.0, -8.0, -12.0), pescoco: vec3(0.0, -0.12, 0.0), pata: [pe(0.03, 0.0, 0.05), pe(0.02, 0.0, -0.05).ponta(50.0)], rabo: vec3(-30.0, 0.0, 0.0), queixo: 10.0, topo: vec3(-12.0, 0.0, 0.0), ..leva };
    // Lado esquerdo para cima: as pernas esticam para ele e as de cima caem um pouco.
    let cai = Jeito {
        quadril: vec3(0.0, -0.10, 0.0),
        quadril_g: vec3(0.0, 0.0, 86.0),
        deitado: 1.0,
        peito: Vec3::ZERO,
        cabeca: vec3(4.0, 0.0, 82.0),
        pescoco: vec3(0.02, -0.06, 0.02),
        pe: [pe(-0.02, 0.03, -0.05).ponta(30.0), pe(0.03, 0.02, 0.04).ponta(30.0)],
        pata: [pe(-0.02, 0.05, 0.10).ponta(30.0), pe(0.02, 0.03, -0.02).ponta(40.0)],
        rabo: vec3(-8.0, 0.0, 0.0),
        olho: [1.0; 2],
        queixo: 14.0,
        ..falha
    };
    let quica = Jeito { raiz: vec3(0.0, 0.020, 0.0), quadril_g: vec3(0.0, 0.0, 78.0), cabeca: vec3(-6.0, 0.0, 70.0), pe: [pe(0.05, 0.05, -0.05).ponta(30.0), pe(0.0, 0.04, 0.04).ponta(30.0)], pata: [pe(0.05, 0.06, 0.10).ponta(30.0), pe(0.0, 0.05, -0.02).ponta(40.0)], topo: vec3(10.0, 0.0, 0.0), ..cai };
    let jaz = Jeito { cabeca: vec3(8.0, 0.0, 86.0), pe: [pe(-0.055, 0.05, -0.07).ponta(40.0), pe(0.03, 0.03, 0.03).ponta(36.0)], pata: [pe(-0.055, 0.08, 0.10).ponta(50.0), pe(0.02, 0.05, -0.03).ponta(50.0)], topo: Vec3::ZERO, queixo: 9.0, ..cai };
    let j = filme(q, &[(0.0, Reto, base()), (1.5, Freia, leva), (5.0, Macio, falha), (8.0, Reto, Jeito { quadril: vec3(-0.02, -0.120, 0.0), quadril_g: vec3(12.0, 0.0, 10.0), cabeca: vec3(26.0, 6.0, 14.0), olho: [0.9; 2], ..falha }), (12.0, Arranca, cai), (13.5, Freia, quica), (15.0, Arranca, jaz), (20.0, Reto, jaz)]);
    if c.canhoto() { j.espelho() } else { j }
}

/// Deitado de barriga, enroscado para um lado, queixo em cima das patas.
pub fn dormir(c: &Instante) -> Jeito {
    let ar = 0.5 - 0.5 * (TAU * c.q / c.fim).cos();
    let j = Jeito {
        quadril_g: vec3(-3.0, -10.0, 0.0),
        deitado: 1.0,
        barriga: vec3(2.0, 14.0, 0.0),
        peito: vec3(6.0, 16.0, 0.0),
        cabeca: vec3(16.0 - 3.0 * ar, 40.0, 6.0),
        pescoco: vec3(0.0, -0.17, -0.02),
        // Pata ao lado do quadril: é o que manda o joelho para a frente.
        pe: [pe(0.06, 0.0, 0.0).abre(10.0), pe(0.07, 0.0, 0.03).abre(16.0)],
        pata: [pe(0.0, 0.0, 0.13).abre(10.0), pe(0.0, 0.0, 0.20).abre(-14.0)],
        rabo: vec3(2.0, -52.0, 0.0),
        topo: vec3(6.0, 0.0, 0.0),
        olho: [1.0; 2],
        ar,
        ..base()
    };
    // De vez em quando uma pata corre no sonho.
    let mut j = if c.canhoto() { j.espelho() } else { j };
    if c.vez(2) {
        j.pe[1].p.z += 0.02 * lombada(c.q / c.fim, 0.5, 0.75) * treme(c.q);
    }
    j
}

/// Baixa a frente, depois a traseira, e se ajeita.
pub fn deitar(c: &Instante) -> Jeito {
    let fareja = Jeito { quadril: vec3(0.0, -0.050, 0.0), quadril_g: vec3(8.0, 0.0, 0.0), peito: vec3(18.0, 0.0, 0.0), cabeca: vec3(40.0, 0.0, 0.0), pescoco: vec3(0.0, -0.14, 0.02), ..base() };
    let frente = Jeito { quadril: vec3(0.0, -0.110, -0.02), quadril_g: vec3(24.0, 0.0, 0.0), peito: vec3(4.0, 0.0, 0.0), cabeca: vec3(10.0, 0.0, 0.0), pescoco: vec3(0.0, -0.02, 0.0), pata: [pe(0.0, 0.0, 0.13), pe(0.0, 0.0, 0.16)], olho: [0.5; 2], ..fareja };
    let dorme = dormir(&c.no_comeco(Gesto::Dormir));
    let acorda = Jeito { cabeca: vec3(-6.0, 0.0, 0.0), pescoco: vec3(0.0, 0.0, 0.0), barriga: Vec3::ZERO, quadril_g: Vec3::ZERO, peito: Vec3::ZERO, olho: [0.6; 2], ar: 0.6, ..dorme };
    filme(c.q, &[(0.0, Reto, base()), (2.0, Macio, fareja), (4.0, Macio, frente), (6.0, Arranca, acorda), (9.0, Reto, acorda), (12.5, Macio, dorme), (c.fim, Reto, dorme)])
}

/// Levanta a cabeça, põe as patas da frente em pé e a traseira vem na batida.
pub fn acordar(c: &Instante) -> Jeito {
    let dorme = dormir(&c.no_comeco(Gesto::Dormir));
    let alerta = Jeito { barriga: Vec3::ZERO, quadril_g: Vec3::ZERO, peito: vec3(-6.0, 0.0, 0.0), cabeca: vec3(-14.0, 0.0, 0.0), pescoco: vec3(0.0, 0.04, 0.0), olho: [0.0; 2], topo: vec3(-14.0, 0.0, 0.0), testa: vec2(0.03, -8.0), ..dorme };
    let senta = Jeito { quadril: vec3(0.0, -0.190, -0.04), quadril_g: vec3(-26.0, 0.0, 0.0), deitado: 0.0, peito: vec3(4.0, 0.0, 0.0), pata: base().pata, pe: [pe(0.03, 0.0, 0.10), pe(0.03, 0.0, 0.10)], rabo: vec3(20.0, 0.0, 0.0), ..alerta };
    let ergue = Jeito { cabeca: vec3(6.0, 0.0, 0.0), rabo: vec3(14.0, 0.0, 0.0), quadril: vec3(0.0, -0.045, 0.0), ..base() };
    filme(c.q, &[(0.0, Reto, dorme), (1.0, Arranca, alerta), (3.0, Freia, senta), (5.0, Macio, ergue), (c.fim, Macio, parado(&c.no_comeco(Gesto::Parado)))])
}

/// Cabeça no chão: abocanha na batida, puxa para o lado e mastiga olhando em volta.
pub fn comer(c: &Instante) -> Jeito {
    let baixo = Jeito { quadril: vec3(0.0, -0.040, 0.0), quadril_g: vec3(8.0, 0.0, 0.0), barriga: vec3(5.0, 0.0, 0.0), peito: vec3(20.0, 0.0, 0.0), cabeca: vec3(44.0, 0.0, 0.0), pescoco: vec3(0.0, -0.17, 0.04), pata: [pe(0.03, 0.0, 0.05), pe(0.03, 0.0, -0.03)], ..base() };
    let abre = Jeito { cabeca: vec3(34.0, 0.0, 6.0), pescoco: vec3(0.0, -0.12, 0.03), queixo: 26.0, ..baixo };
    let morde = Jeito { cabeca: vec3(52.0, 0.0, 10.0), pescoco: vec3(0.0, -0.20, 0.05), ..baixo };
    let puxa = Jeito { quadril: vec3(0.0, -0.045, -0.03), cabeca: vec3(26.0, 20.0, 22.0), pescoco: vec3(0.0, -0.10, -0.02), ..baixo };
    let ergue = Jeito { quadril: vec3(0.0, -0.020, 0.0), quadril_g: vec3(2.0, 0.0, 0.0), peito: vec3(4.0, 0.0, 0.0), cabeca: vec3(10.0, 14.0, 0.0), pescoco: vec3(0.0, -0.03, 0.0), ..baixo };
    let mut j = filme(c.q, &[(0.0, Reto, baixo), (6.0, Reto, baixo), (9.0, Macio, abre), (10.0, Arranca, morde), (11.0, Reto, morde), (12.5, Freia, puxa), (14.0, Macio, ergue), (20.0, Reto, ergue), (c.fim, Macio, baixo)]);
    let masca = lombada(c.q, 13.0, 22.0).powf(0.4) + lombada(c.q, 0.0, 7.0).powf(0.4);
    j.queixo += masca * (5.0 + 5.0 * onda(c.q, 3.0));
    j.rabo = vec3(2.0, 10.0 * onda(c.q, 12.0), 0.0);
    j
}
