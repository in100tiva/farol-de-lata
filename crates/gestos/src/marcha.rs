//! Quem anda, sobe, pula e nada. Os pés mandam: no apoio, o pé recua na mesma velocidade em que o corpo
//! avança, então não escorrega no chão. O pé esquerdo pousa no quadro 1 e o direito, meia volta depois.
use crate::Gesto;
use crate::corpo::{Jeito, Pe, base, em, filme, pe};
use crate::ritmo::Ritmo::{Arranca, Freia, Macio, Reto};
use crate::ritmo::{Instante, lombada, onda, sobe};
use crate::vida::parado;
use forja::esqueleto::Osso::{Peito, Quadril, Raiz};
use glam::{Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

/// Chão andado em uma volta (dois passos), em u. A passada é a maior que a perna do boneco padrão alcança:
/// numa corrida de 1,9 u/s a volta ainda dura cinco quadros, e dá para ver o passo.
pub const ANDAR: f32 = 0.80;
pub const CORRER: f32 = 1.20;
pub const CARREGAR: f32 = 0.64;
pub const FURTIVO: f32 = 0.80;
pub const NADAR: f32 = 0.90;

pub struct Passada {
    pub passo: f32,
    /// Parte da volta que cada pé passa no chão.
    pub apoio: f32,
    /// Onde o calcanhar pousa, à frente do quadril.
    pub frente: f32,
    /// Quanto o pé sobe no ar.
    pub alto: f32,
    /// Graus da ponta erguida ao pousar e do calcanhar erguido ao sair.
    pub pousa: f32,
    pub sai: f32,
    /// Quanto o pé se demora no meio do voo: 0 = passa direto, 1 = para.
    pub demora: f32,
}

impl Passada {
    /// O pé no ponto `u` da passada; 0 é quando o calcanhar pousa.
    pub fn pe(&self, u: f32) -> Pe {
        let u = u.rem_euclid(1.0);
        let fim = self.frente - self.passo * self.apoio;
        if u < self.apoio {
            let k = u / self.apoio;
            pe(0.0, 0.0, self.frente - self.passo * u).ponta(-self.pousa * (1.0 - k / 0.2).max(0.0) + self.sai * sobe(k, 0.6, 1.0))
        } else {
            let k = (u - self.apoio) / (1.0 - self.apoio);
            let k = k + self.demora * (TAU * k).sin() / TAU;
            let anda = sobe(k, 0.0, 1.0);
            pe(0.0, self.alto * (PI * k.powf(0.8)).sin(), fim + (self.frente - fim) * anda).ponta(self.sai - (self.sai + self.pousa) * anda)
        }
    }
    /// A passada deste corpo, com `n` curtas no lugar de uma comprida. No chão, a perna alcança sempre o
    /// mesmo tanto: a curta (criança) faz o resto no ar, aos pulinhos, e a comprida fica mais plantada.
    pub fn no_corpo(mut self, n: f32, c: &Instante) -> Passada {
        let largo = 1.0 / (n * c.perna);
        // Quem corre continua voando, por mais comprida que seja a perna.
        let teto = if n == 1.0 && self.apoio < 0.45 { 0.42 } else { 0.62 };
        let apoio = (self.apoio / largo).min(teto);
        self.frente *= largo * apoio / self.apoio;
        self.passo *= largo;
        self.apoio = apoio;
        self.alto *= (1.0 - 0.4 * c.a.cansaco) / n.sqrt();
        self
    }
    fn pes(&self, u: f32) -> [Pe; 2] {
        [self.pe(u), self.pe(u + 0.5)]
    }
    /// Quanto o corpo sobe enquanto nenhum pé está no chão.
    pub fn pulo(&self, u: f32) -> Vec3 {
        let voo = (0.5 - self.apoio).max(1e-3);
        Vec3::Y * 0.25 * voo * lombada(u.rem_euclid(0.5), 0.5 - voo, 0.5)
    }
}

/// Velho dá o dobro de passos, com metade do tamanho.
fn miudo(c: &Instante) -> f32 {
    if c.a.velho > 0.5 { 2.0 } else { 1.0 }
}
/// Quanto o corpo bamboleia: tudo na perna curta, quase nada na comprida, em que o quadril passaria dos pés.
fn pato(c: &Instante) -> f32 {
    (1.0 / (c.perna * c.perna)).min(1.0)
}
/// Cosseno de uma volta.
pub fn vai(u: f32) -> f32 {
    (TAU * u).cos()
}

/// Bamboleio de pato: a barriga chega primeiro, o corpo inteiro tomba sobre o pé de apoio e os braços
/// abrem para equilibrar.
pub fn andar(c: &Instante) -> Jeito {
    let (n, k) = (miudo(c), pato(c));
    let u = (c.q - 1.0) / c.fim * n;
    // +1 quando o corpo está sobre o pé esquerdo, com o esquerdo à frente e no alto da passada.
    let (lado, frente, alto) = (k * vai(u - 0.25), vai(u), vai(2.0 * (u - 0.29)));
    // Braço solto, em pêndulo no ombro e longe da barriga.
    let braco = -vai(u - 0.06) * (1.0 - 0.5 * c.a.cansaco);
    let mao = |b: f32| {
        let (sen, cos) = (6.0 + 42.0 * b).to_radians().sin_cos();
        em(Peito, 0.355, 0.096 - 0.36 * cos, 0.36 * sen).cotovelo(0.3, -0.2, -1.0)
    };
    let p = Passada { passo: ANDAR, apoio: 0.48, frente: 0.165, alto: 0.10, pousa: 28.0, sai: 54.0, demora: 0.0 }.no_corpo(n, c);
    let mut j = Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.055 * lado, k * (-0.030 + 0.026 * alto), 0.02 * k),
        quadril_g: vec3(-9.0 * k, -14.0 * frente, -14.0 * lado),
        barriga: vec3(-9.0 * k, 4.0 * frente, -3.0 * lado),
        peito: vec3(8.0, 20.0 * frente, 1.0 * lado),
        cabeca: vec3(2.0 - 5.0 * alto * k, 6.0 * frente, -9.0 * lado),
        mao: [mao(braco), mao(-braco)],
        pe: p.pes(u),
        topo: vec3(-6.0 + 9.0 * vai(2.0 * (u - 0.42)), 0.0, 14.0 * vai(u - 0.42)),
        queixo: 4.0 * vai(2.0 * u),
        ..base()
    };
    if c.a.velho > 0.5 {
        // Mão nas cadeiras, e a outra mal balança.
        let (l, balanco) = if c.canhoto() { (1, 0.4 * braco) } else { (0, -0.4 * braco) };
        j.mao[l] = em(Quadril, 0.07, 0.09, -0.16).cotovelo(1.0, 0.2, -0.6);
        j.mao[1 - l] = mao(balanco);
    }
    j
}

/// Corrida: tronco à frente das pernas, cotovelo dobrado, e cada braço vai com a perna do outro lado.
pub fn correr(c: &Instante) -> Jeito {
    let (n, k) = (miudo(c), pato(c));
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente, voa) = (k * vai(u - 0.2), vai(u), vai(2.0 * (u - 0.43)));
    let braco = -vai(u - 0.04);
    // O punho vai de perto do queixo até ao lado da bacia.
    let mao = |b: f32| em(Peito, 0.225 - 0.060 * b, -0.075 + 0.135 * b, 0.13 + 0.16 * b).cotovelo(0.35, -0.5, -1.0);
    let p = Passada { passo: CORRER, apoio: 0.28, frente: 0.14, alto: 0.14, pousa: 4.0, sai: 64.0, demora: 0.0 }.no_corpo(n, c);
    Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.014 * lado, k * (-0.034 + 0.018 * voa), 0.0),
        quadril_g: vec3(13.0, -14.0 * frente, -5.0 * lado),
        barriga: vec3(3.0, 4.0 * frente, 0.0),
        peito: vec3(3.0, 26.0 * frente, 2.0 * lado),
        cabeca: vec3(5.0 - 4.0 * voa, 3.0 * frente, 3.0 * lado),
        pescoco: vec3(0.0, 0.0, 0.02),
        mao: [mao(braco), mao(-braco)],
        pe: p.pes(u),
        topo: vec3(-16.0 - 8.0 * vai(2.0 * (u - 0.1)), 0.0, 7.0 * lado),
        queixo: 14.0,
        boca: vec2(0.7, 0.22 + 0.10 * voa),
        testa: vec2(0.0, 8.0),
        ..base()
    }
}

/// Pânico: braços para o alto se debatendo, boca aberta, corpo jogado para a frente das pernas.
pub fn fugir(c: &Instante) -> Jeito {
    let (n, k) = (miudo(c), pato(c));
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente, voa) = (k * vai(u - 0.2), vai(u), vai(2.0 * (u - 0.43)));
    let mao = |b: f32| em(Peito, 0.29 + 0.06 * b, 0.43 + 0.05 * b, 0.02 + 0.15 * b).cotovelo(1.0, -0.2, 0.1);
    let braco = -vai(u - 0.05);
    let p = Passada { passo: CORRER, apoio: 0.28, frente: 0.14, alto: 0.13, pousa: 8.0, sai: 60.0, demora: 0.0 }.no_corpo(n, c);
    Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.016 * lado, k * (-0.036 + 0.016 * voa), 0.0),
        quadril_g: vec3(15.0, -15.0 * frente, -5.0 * lado),
        barriga: vec3(4.0, 4.0 * frente, 0.0),
        peito: vec3(4.0, 20.0 * frente, 3.0 * lado),
        cabeca: vec3(-6.0 - 5.0 * voa, 10.0 * frente, 6.0 * lado),
        pescoco: vec3(0.0, 0.0, 0.03),
        ombros: 0.03,
        mao: [mao(braco), mao(-braco)],
        pe: p.pes(u),
        topo: vec3(-20.0 - 8.0 * vai(2.0 * (u - 0.1)), 0.0, 8.0 * lado),
        queixo: 18.0,
        boca: vec2(1.0, 0.95 + 0.15 * voa),
        testa: vec2(0.02, -12.0),
        ..base()
    }
}

/// Carga abraçada no peito (de 0,5 u, pelo meio): corpo jogado para trás, passo curto e a cara de lado,
/// para ver o caminho.
pub fn carregar(c: &Instante) -> Jeito {
    let (n, k) = (miudo(c), pato(c));
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente, alto) = (k * vai(u - 0.31), vai(u), vai(2.0 * (u - 0.34)));
    let abraco = em(Peito, 0.23, -0.14 + 0.010 * alto, 0.31).cotovelo(1.0, -0.5, 0.0);
    let p = Passada { passo: CARREGAR, apoio: 0.53, frente: 0.165, alto: 0.065, pousa: 16.0, sai: 42.0, demora: 0.0 }.no_corpo(n, c);
    let j = Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.042 * lado, k * (-0.052 + 0.016 * alto), 0.06 * k),
        quadril_g: vec3(-17.0, -7.0 * frente, -9.0 * lado),
        barriga: vec3(-8.0, 0.0, 1.0 * lado),
        peito: vec3(-5.0, 6.0 * frente, 2.0 * lado),
        cabeca: vec3(6.0 - 3.0 * alto, 20.0, 20.0 - 4.0 * lado),
        pescoco: vec3(-0.03, 0.0, 0.0),
        ombros: 0.012,
        mao: [abraco; 2],
        pe: p.pes(u),
        carga: Some(vec3(0.0, 0.03, 0.09)),
        topo: vec3(-6.0 + 4.0 * vai(2.0 * (u - 0.44)), 0.0, 7.0 * vai(u - 0.45)),
        boca: vec2(0.7, 0.12),
        testa: vec2(0.0, 10.0),
        ..base()
    };
    if c.canhoto() { j.espelho() } else { j }
}

/// Quanto a escada desce debaixo dele em uma volta, em u.
pub const DEGRAUS: f32 = 0.449;

/// Escada de mão: o pé de um lado sobe junto com a mão do outro, dois degraus de cada vez, de joelho aberto
/// e nariz para cima.
pub fn escalar(c: &Instante) -> Jeito {
    let u = c.q / c.fim;
    // Preso ao degrau, o membro desce com ele de 1 a 0; solto, volta por fora.
    let membro = |u: f32| {
        let u = u.rem_euclid(1.0) * 2.0;
        if u < 1.0 { (1.0 - u, 0.0) } else { (sobe(u, 1.0, 2.0), lombada(u, 1.0, 2.0)) }
    };
    let mao = |u: f32| {
        let (y, fora) = membro(u);
        em(Raiz, 0.13, 0.68 + 0.5 * DEGRAUS * y / c.altura, 0.215 - 0.06 * fora).cotovelo(1.0, -0.7, -0.2)
    };
    let pe = |u: f32| {
        let (y, fora) = membro(u);
        pe(0.02, 0.5 * DEGRAUS * y / c.perna, (0.10 - 0.05 * fora) / c.perna).abre(34.0).ponta(10.0 * y)
    };
    // +1 enquanto o corpo se puxa pela mão esquerda.
    let lado = vai(u - 0.25) * pato(c);
    Jeito {
        quadril: vec3(0.035 * lado, 0.012 * vai(2.0 * u), 0.015),
        quadril_g: vec3(4.0, 0.0, -9.0 * lado),
        barriga: vec3(-4.0, 0.0, 4.0 * lado),
        peito: vec3(2.0, -10.0 * lado, 5.0 * lado),
        cabeca: vec3(-20.0, 0.0, -6.0 * lado),
        ombros: 0.025,
        mao: [mao(u), mao(u + 0.5)],
        pe: [pe(u + 0.5), pe(u)],
        topo: vec3(-10.0, 0.0, 12.0 * vai(u - 0.45)),
        boca: vec2(0.7, 0.10),
        testa: vec2(0.0, 8.0),
        ..base()
    }
}

/// Passo de desenho animado de quem não quer ser ouvido: na ponta dos pés, joelho lá em cima, patinhas na
/// frente do peito. De vez em quando espia por cima do ombro.
pub fn furtivo(c: &Instante) -> Jeito {
    // Aqui ninguém pula: perna curta também dobra os passos.
    let n = if c.perna < 0.8 { 2.0 } else { miudo(c) };
    let k = pato(c);
    let u = (c.q - 1.0) / c.fim * n;
    let (lado, frente) = (k * vai(u - 0.31), vai(u));
    // Um joelho de cada vez: +1 com o esquerdo no alto.
    let joelho = lombada((u + 0.02).rem_euclid(1.0), 0.6, 1.0) - lombada((u + 0.52).rem_euclid(1.0), 0.6, 1.0);
    let mao = |b: f32| em(Peito, 0.15, 0.07 + 0.075 * b, 0.27 - 0.02 * b).cotovelo(0.9, -0.6, 0.2);
    let p = Passada { passo: FURTIVO, apoio: 0.52, frente: 0.18, alto: 0.17, pousa: -30.0, sai: 54.0, demora: 0.9 }.no_corpo(n, c);
    let olha = if c.vez(3) { lombada(c.q, 2.0, 10.0).sqrt() } else { 0.0 };
    let mut pes = p.pes(u);
    for p in &mut pes {
        // No alto o pé vem para a frente: coxa deitada, canela pendurada.
        p.p.z += 0.65 * p.p.y;
        p.ponta = p.ponta.max(16.0);
    }
    Jeito {
        raiz: p.pulo(u),
        quadril: vec3(0.034 * lado, k * (-0.030 + 0.035 * joelho.abs()), -0.01),
        quadril_g: vec3(14.0, -8.0 * frente, -12.0 * lado),
        barriga: vec3(10.0, 10.0 * olha, 0.0),
        peito: vec3(12.0, 6.0 * frente + 25.0 * olha, 3.0 * lado),
        cabeca: vec3(4.0 - 4.0 * joelho.abs(), 22.0 * lado * (1.0 - olha) + 105.0 * olha, 5.0 * lado),
        pescoco: vec3(0.0, -0.02, 0.05),
        ombros: 0.035,
        mao: [mao(-joelho), mao(joelho)],
        pe: pes,
        topo: vec3(-10.0 - 6.0 * joelho.abs(), 0.0, 8.0 * vai(u - 0.45)),
        boca: vec2(0.8, 0.05),
        testa: vec2(0.0, 16.0),
        ..base()
    }
}

/// Quadros em que os pés saem do chão e voltam a ele em [`pular`].
pub const DECOLA: f32 = 3.0;
pub const POUSA: f32 = 10.0;

/// Pulo no lugar: agacha com os braços para trás, sai pela ponta dos pés, encolhe os joelhos no alto, procura
/// o chão com os pés e amortece. O voo é uma parábola certa, de 0,40 u no boneco padrão.
pub fn pular(c: &Instante) -> Jeito {
    let agacha = Jeito {
        quadril: vec3(0.0, -0.095, -0.045),
        quadril_g: vec3(26.0, 0.0, 0.0),
        barriga: vec3(14.0, 0.0, 0.0),
        peito: vec3(8.0, 0.0, 0.0),
        cabeca: vec3(-4.0, 0.0, 0.0),
        mao: [em(Peito, 0.28, -0.17, -0.17).cotovelo(0.6, 0.2, -1.0); 2],
        pe: [pe(0.025, 0.0, 0.0).abre(18.0); 2],
        topo: vec3(8.0, 0.0, 0.0),
        testa: vec2(0.0, 12.0),
        ..base()
    };
    let impulso = Jeito {
        quadril: vec3(0.0, 0.020, 0.03),
        quadril_g: vec3(-2.0, 0.0, 0.0),
        barriga: vec3(-4.0, 0.0, 0.0),
        peito: vec3(-4.0, 0.0, 0.0),
        cabeca: vec3(-16.0, 0.0, 0.0),
        ombros: 0.04,
        mao: [em(Peito, 0.25, 0.42, 0.17).cotovelo(1.0, -0.2, 0.0); 2],
        pe: [pe(0.02, 0.0, 0.0).ponta(48.0); 2],
        topo: vec3(-18.0, 0.0, 0.0),
        boca: vec2(0.9, 0.55),
        testa: vec2(0.02, 0.0),
        ..base()
    };
    let sai = Jeito { pe: [pe(0.02, 0.0, -0.07).ponta(66.0), pe(0.02, 0.04, -0.03).ponta(54.0)], ..impulso };
    let auge = Jeito {
        quadril: vec3(0.0, 0.0, 0.02),
        quadril_g: vec3(10.0, 0.0, 0.0),
        barriga: vec3(8.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(6.0, 0.0, 0.0),
        mao: [em(Peito, 0.37, 0.22, 0.12).cotovelo(1.0, -0.6, 0.0); 2],
        pe: [pe(0.035, 0.15, 0.10).ponta(12.0), pe(0.035, 0.10, -0.05).ponta(48.0)],
        topo: vec3(0.0, 0.0, 0.0),
        ..sai
    };
    let desce = Jeito {
        quadril_g: vec3(4.0, 0.0, 0.0),
        barriga: vec3(4.0, 0.0, 0.0),
        cabeca: vec3(20.0, 0.0, 0.0),
        mao: [em(Peito, 0.38, 0.30, 0.04).cotovelo(1.0, -0.4, 0.0); 2],
        pe: [pe(0.04, 0.02, 0.05).ponta(10.0), pe(0.04, 0.03, 0.02).ponta(16.0)],
        topo: vec3(-24.0, 0.0, 0.0),
        boca: vec2(0.8, 0.3),
        ..auge
    };
    let toca = Jeito { quadril: vec3(0.0, -0.030, 0.0), quadril_g: vec3(10.0, 0.0, 0.0), pe: agacha.pe, ..desce };
    let amortece = Jeito { quadril: vec3(0.0, -0.112, -0.05), quadril_g: vec3(28.0, 0.0, 0.0), cabeca: vec3(10.0, 0.0, 0.0), mao: [em(Peito, 0.32, -0.12, 0.15).cotovelo(1.0, 0.0, -0.4); 2], topo: vec3(24.0, 0.0, 0.0), ..agacha };
    let mut j = filme(c.q, &[(0.0, Reto, base()), (2.0, Freia, agacha), (DECOLA, Arranca, impulso), (4.5, Freia, sai), (6.5, Macio, auge), (9.0, Macio, desce), (POUSA, Reto, toca), (11.5, Freia, amortece), (c.fim, Macio, parado(&c.no_comeco(Gesto::Parado)))]);
    let k = ((c.q - DECOLA) / (POUSA - DECOLA)).clamp(0.0, 1.0);
    // Perna comprida pula mais alto, mas não na mesma conta.
    j.raiz.y = 1.6 * k * (1.0 - k) / c.perna.sqrt();
    j
}

/// Crawl: deitado na linha d'água, uma mão entra à frente enquanto a outra empurra a água para trás. O
/// corpo rola para o lado do braço esticado e as pernas batem o tempo todo.
pub fn nadar(c: &Instante) -> Jeito {
    let u = (c.q - 2.0) / c.fim;
    // +1 quando a mão esquerda entra na água.
    let lado = vai(u);
    // À frente em 0, por baixo do corpo em 1/4, na coxa em 1/2 e por cima da água em 3/4.
    let mao = |u: f32| {
        let (sen, cos) = (TAU * u).sin_cos();
        let (fora, fundo) = if sen > 0.0 { (0.17, 0.27) } else { (0.17 - 0.10 * sen, 0.20) };
        em(Peito, fora, 0.09 + 0.42 * cos, fundo * sen).cotovelo(1.0, 0.1, -0.6)
    };
    let pe = |s: f32| pe(-0.01, 0.235 + 0.055 * s, -0.40).ponta(152.0 - 12.0 * s).abre(4.0);
    let bate = onda(c.q, 4.0);
    Jeito {
        // O quadril fica pouco abaixo da linha d'água, conforme a grossura do corpo.
        raiz: vec3(0.0, -0.28 - 0.055 * c.largo / c.perna + 0.012 * vai(2.0 * u), -0.22),
        quadril_g: vec3(80.0, 0.0, -15.0 * lado),
        barriga: vec3(-3.0, -6.0 * lado, 0.0),
        peito: vec3(-6.0, -12.0 * lado, 0.0),
        cabeca: vec3(26.0, 0.0, -10.0 * lado),
        pescoco: vec3(0.0, 0.01, 0.0),
        ombros: 0.03,
        mao: [mao(u), mao(u + 0.5)],
        pe: [pe(bate), pe(-bate)],
        item: 0.0,
        topo: vec3(-18.0 + 6.0 * bate, 0.0, 6.0 * lado),
        boca: vec2(0.7, 0.35 + 0.25 * lado),
        testa: vec2(0.0, 8.0),
        ..base()
    }
}

/// Boia em pé, só com a cabeça de fora: braços abertos alisando a água e pernas pedalando embaixo.
pub fn boiar(c: &Instante) -> Jeito {
    let rema = onda(c.q, 12.0);
    let pe = |a: f32| pe(0.05, 0.075 + 0.055 * a.cos(), 0.05 + 0.085 * a.sin()).ponta(26.0 - 16.0 * a.sin());
    let a = TAU * c.q / 12.0;
    let mao = em(Peito, 0.37 + 0.055 * rema, 0.085 + 0.02 * onda(c.q + 3.0, 12.0), 0.15 - 0.03 * rema).cotovelo(0.8, -0.8, -0.3);
    Jeito {
        // O pescoço fica logo acima da linha d'água, com qualquer comprimento de corpo.
        raiz: vec3(0.0, (0.02 - 0.28 * c.perna - 0.40 * c.tronco) / c.perna + 0.014 * onda(c.q + 2.0, 12.0), 0.0),
        quadril_g: vec3(6.0, 0.0, 5.0 * onda(c.q, c.fim)),
        barriga: vec3(2.0, 0.0, -2.0 * onda(c.q, c.fim)),
        peito: vec3(2.0, 0.0, -3.0 * onda(c.q, c.fim)),
        cabeca: vec3(-10.0, 16.0 * onda(c.q, c.fim), 4.0 * onda(c.q + 6.0, c.fim)),
        ombros: 0.03,
        mao: [mao; 2],
        pe: [pe(a), pe(a + PI)],
        item: 0.0,
        topo: vec3(-4.0, 0.0, 6.0 * onda(c.q - 2.0, c.fim)),
        boca: vec2(0.6, 0.25 + 0.10 * rema),
        testa: vec2(0.015, -6.0),
        ..base()
    }
}
