//! O jeito do corpo: uma pose descrita pela intenção (tronco, onde estão as mãos e os pés, a cara)
//! e a conta que a transforma em ossos.
//!
//! Mãos e pés são resolvidos por último, a partir de pontos de apoio. Por isso o contato com o cabo, a
//! barriga, a cabeça ou o chão se mantém também no meio do caminho entre duas poses-chave.
use crate::Ator;
use crate::ritmo::Ritmo;
use forja::esqueleto::{Medidas, Membro, N, Osso, Pose, Repouso, de_quatro, palma};
use glam::{Affine3A, EulerRot, Mat3, Quat, Vec2, Vec3, vec2, vec3};

/// Ponto onde a palma encosta, medido do centro de um osso.
#[derive(Clone, Copy)]
struct Ancora {
    osso: Osso,
    /// `x` positivo é para fora, nos dois lados do corpo. No osso `Item` vale o eixo da ferramenta.
    p: Vec3,
    /// Para onde o cotovelo aponta, nos eixos do peito (`x` para fora).
    cotovelo: Vec3,
}

/// Mão presa a um ponto, ou a caminho de outro.
#[derive(Clone, Copy)]
pub struct Mao {
    de: Ancora,
    para: Ancora,
    k: f32,
}

/// Palma a (x, y, z) do centro do osso. `Raiz` é o próprio chão do modelo.
pub const fn em(osso: Osso, x: f32, y: f32, z: f32) -> Mao {
    let a = Ancora { osso, p: vec3(x, y, z), cotovelo: vec3(0.7, -0.5, -0.5) };
    Mao { de: a, para: a, k: 0.0 }
}
/// Mão esquerda no cabo da ferramenta, a `y` u da pegada da direita.
pub const fn no_cabo(y: f32) -> Mao {
    em(Osso::Item, 0.0, y, 0.0)
}

impl Mao {
    pub const fn cotovelo(mut self, x: f32, y: f32, z: f32) -> Mao {
        self.de.cotovelo = vec3(x, y, z);
        self.para.cotovelo = vec3(x, y, z);
        self
    }
    /// Desloca o ponto de apoio, para somar um vaivém por cima das poses-chave.
    pub fn mais(mut self, x: f32, y: f32, z: f32) -> Mao {
        self.de.p += vec3(x, y, z);
        self.para.p += vec3(x, y, z);
        self
    }
    /// Quanto a mão está presa a um osso, de 0 a 1.
    fn preso_a(&self, o: Osso) -> f32 {
        f32::from(self.de.osso == o) * (1.0 - self.k) + f32::from(self.para.osso == o) * self.k
    }
}

#[derive(Clone, Copy)]
pub struct Pe {
    /// Deslocamento da sola a partir do repouso: x para fora, y para cima, z para a frente.
    pub p: Vec3,
    /// Inclinação em graus: positivo fica na ponta, negativo no calcanhar.
    pub ponta: f32,
    /// Quanto a ponta vira para fora, em graus. O joelho acompanha.
    pub abre: f32,
}

pub const fn pe(x: f32, y: f32, z: f32) -> Pe {
    Pe { p: vec3(x, y, z), ponta: 0.0, abre: 14.0 }
}

impl Pe {
    pub const fn ponta(mut self, graus: f32) -> Pe {
        self.ponta = graus;
        self
    }
    pub const fn abre(mut self, graus: f32) -> Pe {
        self.abre = graus;
        self
    }
    /// Centro do tornozelo que nasce em `r`, para onde o pé vira e o giro da sola. `s` = +1 no lado esquerdo.
    pub fn no_chao(&self, r: Vec3, s: f32, porte: &Porte) -> (Vec3, Quat, Quat) {
        let vira = Quat::from_rotation_y((self.abre * s).to_radians());
        let sola = vira * Quat::from_rotation_x(self.ponta.to_radians());
        let pivo = vec3(0.0, 0.0, if self.ponta > 0.0 { PONTA } else { CALCANHAR }) * porte.pe;
        let chao = vec3(r.x, 0.0, r.z) + self.p * vec3(s, 1.0, 1.0) * porte.perna;
        (chao + vira * pivo + sola * (vec3(0.0, r.y, 0.0) - pivo), vira, sola)
    }
}

/// Boca: largura e abertura. O osso em escala 1 é a boca escancarada.
pub const FECHADA: Vec2 = vec2(1.0, 0.05);
pub const SOLTA: Mao = em(Osso::Peito, 0.25, -0.29, 0.03);

/// Uma pose pela intenção. Giros em graus (X, depois Y, depois Z); medidas do boneco padrão, que a
/// conta ajusta a qualquer corpo. Pares são [esquerda, direita].
#[derive(Clone, Copy)]
pub struct Jeito {
    /// O corpo todo, já resolvido: pulo e volta em torno de si.
    pub raiz: Vec3,
    pub gira: f32,
    /// Cambalhota: gira o corpo todo para a frente, sempre com a parte mais baixa no chão.
    pub rola: f32,
    /// Quadril: deslocamento e giro. O tronco vai junto; os pés ficam.
    pub quadril: Vec3,
    pub quadril_g: Vec3,
    /// Quanto o tronco está largado no chão, de 0 a 1. Aí a altura vem do que encosta nele, e não do quadril:
    /// uma escala não serve para pernas compridas e barriga magra ao mesmo tempo.
    pub deitado: f32,
    pub barriga: Vec3,
    pub peito: Vec3,
    /// Para onde a cabeça olha, no espaço do modelo: não herda a inclinação do tronco.
    pub cabeca: Vec3,
    /// Estica ou encolhe o pescoço.
    pub pescoco: Vec3,
    pub ombros: f32,
    pub mao: [Mao; 2],
    pub pe: [Pe; 2],
    /// Patas da frente do bicho; as de trás são `pe`.
    pub pata: [Pe; 2],
    /// Direção do cabo da ferramenta (+Y do osso `Item`). Zero = acompanha a mão.
    pub cabo: Vec3,
    /// Eixo X da ferramenta. Com o padrão, o fio corta no plano do corpo.
    pub cabo_x: Vec3,
    /// Quanto a mão sobe pelo cabo, em u.
    pub pegada: f32,
    /// A ferramenta vai na mão esquerda, e é a direita que vai atrás dela (arco).
    pub canhota: bool,
    /// Para onde olha o escudo da mão esquerda (+Z do osso `MaoE`). O tamanho é a firmeza: 0 = mão solta.
    pub escudo: Vec3,
    /// Tamanho do que está na mão. Em 0, some.
    pub item: f32,
    /// Carga abraçada: o osso `Item` fica a esta distância do meio das duas palmas, de pé.
    pub carga: Option<Vec3>,
    /// Pendurado: a ponta da corrente do topo fica na origem e o resto desce.
    pub preso: bool,
    /// Giro de cada um dos dois ossos de cima da corrente do topo.
    pub topo: Vec3,
    /// Giro da peça solta do rosto; no bicho, quanto a queixada abre.
    pub queixo: f32,
    /// Giro do rabo, no bicho.
    pub rabo: Vec3,
    pub boca: Vec2,
    /// 0 = olho aberto, 1 = fechado.
    pub olho: [f32; 2],
    /// Sobrancelhas: altura, em u, e braveza, em graus.
    pub testa: Vec2,
    /// Ar na barriga, 0 a 1.
    pub ar: f32,
}

/// De pé, à toa: barriga para a frente, joelho mole, ponta do pé para fora.
pub const fn base() -> Jeito {
    Jeito {
        raiz: Vec3::ZERO,
        gira: 0.0,
        rola: 0.0,
        quadril: vec3(0.0, -0.008, 0.0),
        quadril_g: Vec3::ZERO,
        deitado: 0.0,
        barriga: vec3(-5.0, 0.0, 0.0),
        peito: vec3(4.0, 0.0, 0.0),
        cabeca: Vec3::ZERO,
        pescoco: Vec3::ZERO,
        ombros: 0.0,
        mao: [SOLTA; 2],
        pe: [pe(0.012, 0.0, 0.0); 2],
        pata: [pe(0.0, 0.0, 0.0); 2],
        cabo: Vec3::ZERO,
        cabo_x: Vec3::X,
        pegada: 0.0,
        canhota: false,
        escudo: Vec3::ZERO,
        item: 1.0,
        carga: None,
        preso: false,
        topo: Vec3::ZERO,
        queixo: 0.0,
        rabo: Vec3::ZERO,
        boca: FECHADA,
        olho: [0.0; 2],
        testa: Vec2::ZERO,
        ar: 0.0,
    }
}

/// Uma pose-chave: em que quadro, com que ritmo se chega nela e qual é.
pub type Chave = (f32, Ritmo, Jeito);

/// O jeito no quadro `q`. Antes da primeira chave e depois da última, fica parado nela.
pub fn filme(q: f32, chaves: &[Chave]) -> Jeito {
    let k = chaves.partition_point(|c| c.0 <= q).clamp(1, chaves.len() - 1);
    let (a, b) = (&chaves[k - 1], &chaves[k]);
    a.2.entre(&b.2, b.1.em(((q - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)))
}

impl Jeito {
    pub fn entre(&self, o: &Jeito, k: f32) -> Jeito {
        let v = |a: Vec3, b: Vec3| a.lerp(b, k);
        let f = |a: f32, b: f32| a + (b - a) * k;
        let mao = |a: Mao, b: Mao| Mao { de: if a.k < 0.5 { a.de } else { a.para }, para: if b.k < 0.5 { b.de } else { b.para }, k };
        let pe = |a: Pe, b: Pe| Pe { p: v(a.p, b.p), ponta: f(a.ponta, b.ponta), abre: f(a.abre, b.abre) };
        Jeito {
            raiz: v(self.raiz, o.raiz),
            gira: f(self.gira, o.gira),
            rola: f(self.rola, o.rola),
            quadril: v(self.quadril, o.quadril),
            quadril_g: v(self.quadril_g, o.quadril_g),
            deitado: f(self.deitado, o.deitado),
            barriga: v(self.barriga, o.barriga),
            peito: v(self.peito, o.peito),
            cabeca: v(self.cabeca, o.cabeca),
            pescoco: v(self.pescoco, o.pescoco),
            ombros: f(self.ombros, o.ombros),
            mao: [mao(self.mao[0], o.mao[0]), mao(self.mao[1], o.mao[1])],
            pe: [pe(self.pe[0], o.pe[0]), pe(self.pe[1], o.pe[1])],
            pata: [pe(self.pata[0], o.pata[0]), pe(self.pata[1], o.pata[1])],
            cabo: v(self.cabo, o.cabo),
            cabo_x: v(self.cabo_x, o.cabo_x),
            pegada: f(self.pegada, o.pegada),
            canhota: self.canhota,
            escudo: v(self.escudo, o.escudo),
            item: f(self.item, o.item),
            carga: self.carga,
            preso: self.preso,
            topo: v(self.topo, o.topo),
            queixo: f(self.queixo, o.queixo),
            rabo: v(self.rabo, o.rabo),
            boca: self.boca.lerp(o.boca, k),
            olho: [f(self.olho[0], o.olho[0]), f(self.olho[1], o.olho[1])],
            testa: self.testa.lerp(o.testa, k),
            ar: f(self.ar, o.ar),
        }
    }

    /// O mesmo gesto com esquerda e direita trocadas. Não serve para quem tem ferramenta na mão.
    pub fn espelho(mut self) -> Jeito {
        for p in [&mut self.raiz, &mut self.quadril, &mut self.pescoco, &mut self.cabo] {
            p.x = -p.x;
        }
        for g in [&mut self.quadril_g, &mut self.barriga, &mut self.peito, &mut self.cabeca, &mut self.topo, &mut self.rabo] {
            *g *= vec3(1.0, -1.0, -1.0);
        }
        self.gira = -self.gira;
        self.mao.swap(0, 1);
        self.pe.swap(0, 1);
        self.pata.swap(0, 1);
        self.olho.swap(0, 1);
        self
    }

    /// Idade, cansaço e peso entortam a postura de quem está de pé ou sentado; deitado, não.
    pub fn postura(mut self, a: &Ator) -> Jeito {
        let k = self.quadril_g.x.to_radians().cos().max(0.0);
        let (c, v, p) = (a.cansaco * k, a.velho * k, (a.peso - 1.0) * k);
        self.quadril.y -= 0.012 * v + 0.012 * c;
        self.barriga.x += 10.0 * v + 4.0 * c - 10.0 * p;
        self.peito.x += 20.0 * v + 10.0 * c - 6.0 * p;
        self.pescoco += vec3(0.0, -0.02, 0.045) * v + vec3(0.0, -0.015, 0.025) * c;
        self.cabeca.x += 3.0 * v + 12.0 * c;
        self.ombros -= 0.022 * c;
        // De cima, quem conta que ele está nas últimas é o que murcha no alto da cabeça.
        self.topo.x += 16.0 * c;
        for l in 0..2 {
            self.pe[l].p.x += 0.05 * p;
            self.olho[l] = self.olho[l].max(0.45 * a.cansaco);
            // Barriga maior: a mão que descansa nela vai mais para a frente.
            for m in [&mut self.mao[l].de, &mut self.mao[l].para] {
                if m.osso == Osso::Barriga {
                    m.p.z *= 1.0 + 0.9 * (a.peso - 1.0);
                }
            }
        }
        self
    }

    /// Resolve o jeito num corpo de verdade.
    pub fn montar(&self, rep: &Repouso) -> Pose {
        if de_quatro(rep) {
            return self.montar_de_quatro(rep);
        }
        let porte = Porte::de(rep);
        let mut p = self.tronco(rep, &porte);
        if self.deitado > 0.0 {
            // A parte mais baixa do tronco afunda ou quica o mesmo que no boneco padrão.
            let molde = Medidas::default().repouso();
            let um = Porte::de(&molde);
            let certo = um.mais_baixo(&self.tronco(&molde, &um), &molde, &TRONCO) * porte.ombro;
            p.t[Osso::Quadril as usize].y += self.deitado * (certo - porte.mais_baixo(&p, rep, &TRONCO));
        }
        self.rosto(&mut p, &porte);
        self.ceder(&mut p, rep, &porte);
        self.pernas(&mut p, rep, &porte);
        self.bracos(&mut p, rep, &porte);
        // Nunca zero de verdade: quem recebe a matriz pode precisar da inversa.
        p.s[Osso::Item as usize] = Vec3::splat(self.item.max(0.001));
        p.girar(Osso::Raiz, 0.0, self.gira, 0.0);
        p.t[0] = if self.preso { -p.ponto(rep, Osso::Topo3, Vec3::ZERO) } else { self.raiz * porte.perna };
        if self.rola != 0.0 {
            let meio = p.ponto(rep, Osso::Barriga, Vec3::ZERO);
            p.girar(Osso::Raiz, self.rola, 0.0, 0.0);
            p.t[0] += (meio - p.ponto(rep, Osso::Barriga, Vec3::ZERO)) * vec3(1.0, 0.0, 1.0);
            p.t[0].y -= porte.mais_baixo(&p, rep, &CORPO);
        }
        p
    }

    /// Quadril, barriga, peito, cabeça e o que balança nela.
    fn tronco(&self, rep: &Repouso, porte: &Porte) -> Pose {
        let mut p = Pose::nova();
        let desce = if self.quadril.y < 0.0 { porte.desce() } else { porte.perna };
        p.t[Osso::Quadril as usize] = self.quadril * vec3(porte.perna, desce, porte.perna);
        for (o, g) in [(Osso::Quadril, self.quadril_g), (Osso::Barriga, self.barriga), (Osso::Peito, self.peito), (Osso::Topo2, self.topo), (Osso::Topo3, self.topo)] {
            p.girar(o, g.x, g.y, g.z);
        }
        // A barriga enche para a frente e para os lados.
        let cheia = 0.24 * self.ar;
        encher(&mut p, rep, vec3(1.0 + 0.09 * self.ar, 1.0 + 0.05 * self.ar, 1.0 + cheia), Vec3::Z * 0.15 * cheia);
        p.t[Osso::Cabeca as usize] = self.pescoco * porte.tronco;
        p.orientar(rep, Osso::Cabeca, giro(self.cabeca));
        p
    }

    pub fn rosto(&self, p: &mut Pose, porte: &Porte) {
        p.girar(Osso::Queixo, self.queixo, 0.0, 0.0);
        p.escalar(Osso::Boca, self.boca.x, self.boca.y, 1.0);
        p.girar(Osso::PalpebraE, 95.0 * self.olho[0], 0.0, 0.0).girar(Osso::PalpebraD, 95.0 * self.olho[1], 0.0, 0.0);
        p.girar_par(Osso::SobrancelhaE, Osso::SobrancelhaD, 0.0, 0.0, self.testa.y);
        for o in [Osso::SobrancelhaE, Osso::SobrancelhaD] {
            p.mover(o, 0.0, self.testa.x * porte.cabeca, 0.0);
        }
        for o in [Osso::BracoE, Osso::BracoD] {
            p.mover(o, 0.0, self.ombros * porte.tronco, 0.0);
        }
    }

    /// Mão que trabalha num ponto do chão do modelo leva o corpo junto: quem não alcança se abaixa ou se
    /// inclina até quase alcançar. O que falta é a folga com que os gestos foram desenhados no boneco padrão.
    fn ceder(&self, p: &mut Pose, rep: &Repouso, porte: &Porte) {
        for (l, braco) in [(0, Osso::BracoE), (1, Osso::BracoD)] {
            let w = p.mundo(rep);
            let falta = self.alvo(l, &w, porte) - Vec3::from(w[braco as usize].translation);
            let sobra = (1.0 - (alcance(rep) + 0.055) / falta.length().max(1e-3)).max(0.0);
            p.t[Osso::Quadril as usize] += falta * sobra * self.mao[l].preso_a(Osso::Raiz) * (1.0 - self.deitado);
        }
    }

    /// Pés no lugar marcado, girando na ponta ou no calcanhar; joelho para onde o pé aponta.
    fn pernas(&self, p: &mut Pose, rep: &Repouso, porte: &Porte) {
        let bacia = p.g[Osso::Quadril as usize];
        for (l, (membro, osso)) in [(Membro::PernaE, Osso::PeE), (Membro::PernaD, Osso::PeD)].into_iter().enumerate() {
            let (tornozelo, vira, sola) = self.pe[l].no_chao(rep[osso as usize], LADO[l], porte);
            let joelho = bacia * vira * vec3(0.2 * LADO[l], 0.4, 1.0);
            p.alcancar(rep, membro, tornozelo, joelho).orientar(rep, osso, sola);
        }
    }

    /// Onde a palma do lado `l` deve encostar, com os ossos em `w`.
    fn alvo(&self, l: usize, w: &[Affine3A; N], porte: &Porte) -> Vec3 {
        let onde = |a: &Ancora| {
            let eixo = if a.osso == Osso::Item { Vec3::ONE } else { vec3(LADO[l], 1.0, 1.0) };
            w[a.osso as usize].transform_point3(a.p * eixo * porte.no_osso(a.osso))
        };
        onde(&self.mao[l].de).lerp(onde(&self.mao[l].para), self.mao[l].k)
    }

    /// Palmas nos pontos de apoio. A mão da ferramenta vem antes: a outra pode segurar o cabo que está nela.
    fn bracos(&self, p: &mut Pose, rep: &Repouso, porte: &Porte) {
        let item = Osso::Item as usize;
        let dona = usize::from(!self.canhota);
        let mut ferramenta = None;
        for l in [dona, 1 - dona] {
            let (membro, braco, mao) = [(Membro::BracoE, Osso::BracoE, Osso::MaoE), (Membro::BracoD, Osso::BracoD, Osso::MaoD)][l];
            let (w, palma) = (p.mundo(rep), palma(rep, mao));
            let no_peito = |v: Vec3| w[Osso::Peito as usize].transform_vector3(v * vec3(LADO[l], 1.0, 1.0));
            let m = &self.mao[l];
            let mut alvo = self.alvo(l, &w, porte);
            // No caminho entre dois apoios a mão não atravessa o ombro: passa pela frente.
            let raio = 0.16 * porte.ombro.min(porte.braco).min(porte.cabeca);
            let dentro = raio * raio - alvo.distance_squared(w[braco as usize].translation.into());
            alvo += no_peito(vec3(0.45, 0.0, 0.9)) * dentro.max(0.0).sqrt();
            let cotovelo = no_peito(m.de.cotovelo.lerp(m.para.cotovelo, m.k));
            // Primeiro com o punho reto: é o mesmo esqueleto com a mão crescida até o meio da palma.
            let mut reto = *rep;
            reto[mao as usize] += palma;
            p.alcancar(&reto, membro, alvo, cotovelo);
            let q = Quat::from_mat3a(&p.mundo(rep)[mao as usize].matrix3).normalize();
            let firme = self.escudo.length().min(1.0);
            if l == 0 && firme > 0.0 {
                let z = self.escudo.normalize();
                let y = Vec3::Y.reject_from_normalized(z).normalize_or(Vec3::Z);
                let q = q.slerp(Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)), firme);
                p.alcancar(rep, membro, alvo - q * palma, cotovelo).orientar(rep, mao, q);
                continue;
            }
            let (cabo, firme) = if l == dona { (self.cabo, 1.0) } else { (w[item].transform_vector3(Vec3::Y), m.preso_a(Osso::Item)) };
            let Some(y) = cabo.try_normalize().filter(|_| firme > 0.0) else { continue };
            // Depois o punho dobra até o cabo passar ao comprido pela mão fechada, sem tirar a palma do
            // lugar. Com o cabo atravessado não dobra: é onde ele troca de ponta.
            let c = (q * Vec3::Y).dot(y);
            let dobra = Quat::from_rotation_arc(q * Vec3::Y, y * c.signum());
            let q = Quat::IDENTITY.slerp(dobra, firme * (2.0 * c.abs()).min(1.0)) * q;
            p.alcancar(rep, membro, alvo - q * palma, cotovelo).orientar(rep, mao, q);
            if l == dona {
                let x = self.cabo_x.reject_from_normalized(y).normalize_or(y.any_orthonormal_vector());
                let onde = p.ponto(rep, mao, palma) - y * self.pegada;
                let q = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
                por_item(p, rep, onde, q);
                ferramenta = Some((onde, q));
            }
        }
        // O pai do `Item` é a mão direita, que acabou de sair do lugar atrás dele.
        if let (true, Some((onde, q))) = (self.canhota, ferramenta) {
            por_item(p, rep, onde, q);
        }
        if let Some(folga) = self.carga {
            let bacia = p.g[Osso::Quadril as usize];
            let palmas = [Osso::MaoE, Osso::MaoD].map(|o| p.ponto(rep, o, palma(rep, o)));
            por_item(p, rep, (palmas[0] + palmas[1]) * 0.5 + bacia * folga * porte.tronco, bacia);
        }
    }

    /// Quanto cada palma ficou longe do ponto que o gesto pede, em u. A caminho de outro ponto, não conta.
    #[cfg(test)]
    pub fn erro_das_maos(&self, p: &Pose, rep: &Repouso) -> [f32; 2] {
        let (w, porte) = (p.mundo(rep), Porte::de(rep));
        let raiz = w[0];
        [Osso::MaoE, Osso::MaoD].map(|o| {
            let l = usize::from(o == Osso::MaoD);
            if (0.02..0.98).contains(&self.mao[l].k) {
                return 0.0;
            }
            // O ponto no chão do modelo não acompanha o pulo nem a volta do corpo.
            let mut w = w;
            w[0] = Affine3A::IDENTITY;
            let certo = if self.mao[l].preso_a(Osso::Raiz) > 0.0 { raiz.transform_point3(self.alvo(l, &w, &porte)) } else { self.alvo(l, &w, &porte) };
            certo.distance(p.ponto(rep, o, palma(rep, o)))
        })
    }
}

/// Põe o `Item` num lugar do modelo, não importa onde esteja a mão direita, que é o pai dele.
fn por_item(p: &mut Pose, rep: &Repouso, onde: Vec3, q: Quat) {
    p.t[Osso::Item as usize] = p.mundo(rep)[Osso::MaoD as usize].inverse().transform_point3(onde) - palma(rep, Osso::MaoD);
    p.orientar(rep, Osso::Item, q);
}

/// Do ombro ao meio da palma, com o braço esticado.
fn alcance(rep: &Repouso) -> f32 {
    let r = |o: Osso| rep[o as usize];
    r(Osso::BracoD).distance(r(Osso::AntebracoD)) + r(Osso::AntebracoD).distance(r(Osso::MaoD)) + palma(rep, Osso::MaoD).length()
}

pub const LADO: [f32; 2] = [1.0, -1.0];
/// Onde o pé gira ao ficar na ponta e ao apoiar o calcanhar, a partir do tornozelo.
const PONTA: f32 = 0.085;
const CALCANHAR: f32 = -0.035;

/// Volume do corpo padrão, para saber o que encosta no chão: osso, centro a partir dele e raio.
pub type Bola = (Osso, Vec3, f32);
pub const TRONCO: [Bola; 4] = [(Osso::Quadril, Vec3::ZERO, 0.15), (Osso::Barriga, Vec3::ZERO, 0.17), (Osso::Peito, Vec3::ZERO, 0.15), (Osso::Cabeca, vec3(0.0, 0.16, 0.0), 0.16)];
const CORPO: [Bola; 12] = [
    TRONCO[0],
    TRONCO[1],
    TRONCO[2],
    TRONCO[3],
    (Osso::CanelaE, Vec3::ZERO, 0.06),
    (Osso::CanelaD, Vec3::ZERO, 0.06),
    (Osso::PeE, vec3(0.0, -0.012, 0.0), 0.033),
    (Osso::PeD, vec3(0.0, -0.012, 0.0), 0.033),
    (Osso::PeE, vec3(0.0, -0.012, 0.085), 0.033),
    (Osso::PeD, vec3(0.0, -0.012, 0.085), 0.033),
    (Osso::MaoE, vec3(0.034, -0.049, 0.0), 0.045),
    (Osso::MaoD, vec3(-0.034, -0.049, 0.0), 0.045),
];

/// Quanto este corpo é maior que o boneco padrão, parte por parte.
pub struct Porte {
    pub perna: f32,
    pub tronco: f32,
    /// Largura e grossura.
    pub ombro: f32,
    pub cabeca: f32,
    pub braco: f32,
    pub pe: f32,
    /// Do chão ao alto da cabeça.
    pub altura: f32,
}

impl Porte {
    pub fn de(r: &Repouso) -> Porte {
        let p = |o: Osso| r[o as usize];
        let (quadril, pescoco) = (p(Osso::Quadril), p(Osso::Cabeca));
        if de_quatro(r) {
            // O bicho padrão tem 0,44 u de perna e 0,56 u de tronco.
            let tronco = (pescoco.z - quadril.z) / 0.56;
            return Porte { perna: quadril.y / 0.44, tronco, ombro: tronco, cabeca: tronco, braco: 1.0, pe: p(Osso::PeE).y / 0.09, altura: 1.0 };
        }
        Porte {
            perna: quadril.y / 0.28,
            tronco: (pescoco.y - quadril.y) / 0.40,
            ombro: p(Osso::BracoE).x / 0.175,
            cabeca: (p(Osso::Topo1).y - pescoco.y) / 0.256,
            braco: alcance(r) / 0.42,
            pe: p(Osso::PeE).y / 0.0448,
            altura: pescoco.y + (p(Osso::Topo1).y - pescoco.y) / 0.80,
        }
    }
    /// Quanto a bacia baixa por u de `quadril.y` negativo. De pé, a altura dela vem da perna; agachada até o
    /// chão (−0,14), da própria grossura.
    pub fn desce(&self) -> f32 {
        (2.0 * self.perna - self.ombro).max(0.5 * self.perna)
    }
    fn no_osso(&self, o: Osso) -> Vec3 {
        match o {
            // Um cepo ou um botão serve para todos de mesma altura, tenham 3 ou 7 cabeças; a distância até ele é
            // a do braço.
            Osso::Raiz => vec3(self.braco, self.altura, self.braco),
            Osso::Quadril | Osso::Barriga | Osso::Peito => vec3(self.ombro, self.tronco, self.ombro),
            Osso::CanelaE | Osso::CanelaD => Vec3::splat(self.ombro),
            Osso::Item => Vec3::ONE,
            Osso::PeE | Osso::PeD => Vec3::splat(self.pe),
            Osso::MaoE | Osso::MaoD => Vec3::splat(self.braco),
            _ => Vec3::splat(self.cabeca),
        }
    }
    /// Altura do ponto mais baixo de um punhado de bolas.
    pub fn mais_baixo(&self, p: &Pose, rep: &Repouso, bolas: &[Bola]) -> f32 {
        let w = p.mundo(rep);
        bolas.iter().map(|(o, c, r)| w[*o as usize].transform_point3(*c * self.no_osso(*o)).y - r * self.no_osso(*o).x).fold(f32::MAX, f32::min)
    }
}

pub fn giro(g: Vec3) -> Quat {
    Quat::from_euler(EulerRot::ZYX, g.z.to_radians(), g.y.to_radians(), g.x.to_radians())
}

/// Enche a barriga sem mexer no peito e no que vem depois dele. O `avanco` deixa as costas no lugar.
pub fn encher(p: &mut Pose, rep: &Repouso, cheia: Vec3, avanco: Vec3) {
    let (barriga, peito) = (Osso::Barriga as usize, Osso::Peito as usize);
    p.t[barriga] += avanco;
    p.s[barriga] = cheia;
    let d = rep[peito] - rep[barriga];
    p.t[peito] = (d - p.g[barriga].inverse() * avanco) / cheia - d;
    p.s[peito] = cheia.recip();
}
