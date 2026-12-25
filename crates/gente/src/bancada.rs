//! Bancada: ferramentas de quem faz bonecos. Tudo trabalha na pose de repouso, e o que é costurado em cima de
//! um pano herda os ossos dele, para dobrar junto.
use forja::esqueleto::{N, Osso};
use forja::prelude::*;

pub const LATAO: Vec3 = cor::hex(0xB88F42);
pub const COURO: Vec3 = cor::hex(0x5B3823);

/// Peça pronta em que se costura outra: diz onde um raio bate, a normal dali e os ossos do lugar.
pub struct Pano {
    m: Malha,
    arv: Arvore,
}

impl Pano {
    pub fn novo(m: &Malha) -> Self {
        Pano { m: m.clone(), arv: Arvore::nova(m) }
    }
    fn cantos(&self, tri: u32) -> [Vert; 3] {
        [0, 1, 2].map(|k| self.m.v[self.m.i[tri as usize * 3 + k] as usize])
    }
    /// Ponto e normal onde a linha que sai de `o` na direção `d` toca o pano.
    pub fn tocar(&self, o: Vec3, d: Vec3) -> Option<(Vec3, Vec3)> {
        let d = d.normalize_or(Vec3::NEG_Z);
        let q = self.arv.acertar(o, d, 4.0)?;
        let [a, b, c] = self.cantos(q.tri);
        Some((o + d * q.t, (a.n * (1.0 - q.u - q.v) + b.n * q.u + c.n * q.v).normalize_or(-d)))
    }
    /// O pano visto do eixo Y do corpo: ângulo em graus (0 = frente, 90 = esquerda) e altura.
    pub fn em_volta(&self, graus: f32, y: f32) -> Option<(Vec3, Vec3)> {
        self.tocar(rumo(graus) * 1.5 + Vec3::Y * y, -rumo(graus))
    }
    /// Volta fechada na altura `alt(ângulo)`, com a emenda nas costas.
    pub fn volta(&self, n: usize, alt: impl Fn(f32) -> f32) -> Vec<(Vec3, Vec3)> {
        (0..=n).map(|k| 180.0 + 360.0 * (k % n) as f32 / n as f32).filter_map(|a| self.em_volta(a, alt(a))).collect()
    }
    /// Empurra um caminho para fora do pano até sobrar `folga` u.
    pub fn afastar(&self, caminho: &[Vec3], folga: f32) -> Vec<Vec3> {
        let fora = |p: &Vec3| {
            let d = vec3(p.x, 0.0, p.z).normalize_or(Vec3::Z);
            let pano = self.tocar(d * 1.5 + Vec3::Y * p.y, -d).map_or(0.0, |t| t.0.dot(d));
            d * p.dot(d).max(pano + folga) + Vec3::Y * p.y
        };
        caminho.iter().map(fora).collect()
    }
    /// Dá a cada vértice da peça os dois ossos que mais pesam no ponto do pano mais perto dele.
    pub fn vestir(&self, peca: Malha) -> Malha {
        peca.cada(|v| {
            let Some((_, tri, q)) = self.arv.mais_perto(v.p, 2.0, |_| true) else { return };
            let [a, b, c] = self.cantos(tri);
            // Cada canto vale a área do triângulo que o ponto faz com os outros dois.
            let area = |a: &Vert, b: &Vert| (a.p - q).cross(b.p - q).length() + 1e-12;
            let mut soma = [0.0; N];
            for (v, w) in [(a, area(&b, &c)), (b, area(&c, &a)), (c, area(&a, &b))] {
                soma[v.ossos[0] as usize] += w * (1.0 - v.peso);
                soma[v.ossos[1] as usize] += w * v.peso;
            }
            let maior = |fora: usize| (0..N).filter(|o| *o != fora).max_by(|a, b| soma[*a].total_cmp(&soma[*b])).unwrap_or(0);
            let (a, b) = (maior(N), maior(maior(N)));
            (v.ossos, v.peso) = ([a as u8, b as u8], soma[b] / (soma[a] + soma[b]));
        })
    }
}

/// Direção no chão: 0 graus = frente do boneco (+Z), 90 = esquerda dele (+X).
pub fn rumo(graus: f32) -> Vec3 {
    Quat::from_rotation_y(graus.to_radians()) * Vec3::Z
}

/// Assa a sombra de contato, uma parte do corpo de cada vez. Se o braço e a barba em repouso escurecessem o
/// tronco, a mancha viajaria com o pano quando eles saíssem dali: no encontro de partes que se mexem, quem
/// escurece é o AO de tela do motor.
pub fn assar(m: Malha) -> Malha {
    use Osso::*;
    let parte = |v: &Vert| match v.ossos[usize::from(v.peso > 0.5)] {
        o if [Topo1, Topo2, Topo3, Queixo, Solto].iter().any(|s| *s as u8 == o) => 1,
        o if (BracoE as u8..=MaoD as u8).contains(&o) => 2,
        _ => 0,
    };
    juntar((0..3).map(|k| {
        let i = m.i.as_chunks::<3>().0.iter().filter(|t| parte(&m.v[t[0] as usize]) == k).flatten().copied().collect();
        Malha { i, ..m.clone() }.compactar().assar_ao(0.35, 0.85, k == 0)
    }))
}

/// Esculpe e enxuga: `alvo` é o máximo de triângulos.
pub fn lapidar(b: &Barro, celula: f32, alvo: usize) -> Malha {
    lapidar_tinto(b, celula, alvo, |_| None)
}
/// Igual, trocando antes a cor de onde `tinta` mandar: o enxugamento respeita a divisa, e ela sai limpa.
pub fn lapidar_tinto(b: &Barro, celula: f32, alvo: usize, tinta: impl Fn(Vec3) -> Option<Vec3>) -> Malha {
    b.esculpir(celula).cada(|v| v.cor = tinta(v.p).unwrap_or(v.cor)).simplificar(alvo, celula * 0.42)
}

/// Dedo, chifre ou garra de barro: tocos em fila, com raio próprio em cada ponto. `funde` é a emenda com o que
/// já existe.
pub fn rolico(c: &mut Barro, pts: &[(Vec3, f32)], funde: f32) {
    for (k, w) in pts.windows(2).enumerate() {
        c.toco(w[0].0, w[1].0, w[0].1, w[1].1).fundir(if k == 0 { funde } else { w[0].1 * 0.1 });
    }
}

/// Põe uma peça feita no plano XY (de frente para +Z) em `p`, olhando para `n`.
pub fn pousar(peca: Malha, (p, n): (Vec3, Vec3)) -> Malha {
    peca.girar(olhar(n, Vec3::Y)).mover_v(p)
}

/// Cabeça de rebite de raio `r`, de frente para +Z.
pub fn rebite(r: f32) -> Malha {
    torno(&[vec2(r, -0.2 * r), vec2(0.85 * r, 0.35 * r), vec2(0.0, 0.65 * r)], 7, 90.0).girar_x(90.0).pintar(Mat::Metal, LATAO)
}

/// Ponto a uma fração `t` (0..1) de uma linha de passos iguais.
pub fn na_linha(l: &[Vec3], t: f32) -> Vec3 {
    let s = t.clamp(0.0, 1.0) * (l.len() - 1) as f32;
    let k = (s as usize).min(l.len() - 2);
    l[k].lerp(l[k + 1], s - k as f32)
}

/// Fita grossa ao longo de um caminho; se ele termina onde começou, ela fecha. `fora(t, p)` diz para onde
/// olha o lado chato; `corte(t)` devolve largura e espessura. O veio (U) acompanha o comprimento.
pub fn fita(caminho: &[Vec3], fora: impl Fn(f32, Vec3) -> Vec3, corte: impl Fn(f32) -> (f32, f32), lados: usize, passos: usize) -> Malha {
    let l = reamostrar(caminho, 60);
    let fecha = l[0].distance(l[59]) < 1e-4;
    let em = |t: f32| na_linha(&l, if fecha { t.rem_euclid(1.0) } else { t });
    superficie(passos, lados, |u, v| {
        let (p, eixo) = (em(u), (em(u + 0.03) - em(u - 0.03)).normalize_or(Vec3::Y));
        let n = fora(u, p);
        let n = (n - eixo * n.dot(eixo)).normalize_or(eixo.any_orthonormal_vector());
        let ((larg, esp), (s, c)) = (corte(u), (v * TAU).sin_cos());
        p + eixo.cross(n) * (c * larg * 0.5) + n * (s * esp * 0.5)
    })
}

/// Mecha de cabelo ou de lã: nasce cheia, engorda no meio e termina em ponta redonda.
pub fn mecha(pts: &[Vec3], fora: impl Fn(Vec3) -> Vec3, larg: f32, esp: f32, lados: usize, passos: usize) -> Malha {
    let cheia = |t: f32| (0.70 + 0.30 * degrau(0.0, 0.35, t)) * (1.0 - t.powf(3.2)).max(0.0).powf(0.62) + 0.01;
    fita(&curva(pts, 40), |_, p| fora(p), |t| (larg * cheia(t), esp * cheia(t)), lados, passos).mat(Mat::Barba)
}

/// Pano grosso assentado sobre outro. `onde(u, v)` dá o ângulo em volta do corpo e a altura; a beirada
/// mergulha no pano de baixo, e assim a espessura aparece sem sobrar fresta.
pub fn manto(pano: &Pano, nu: usize, nv: usize, esp: f32, onde: impl Fn(f32, f32) -> (f32, f32)) -> Malha {
    let miolo = |t: f32, n: usize| ((t * (n + 2) as f32 - 1.0) / n as f32).clamp(0.0, 1.0);
    let beira = |t: f32, n: usize| (t.min(1.0 - t) * (n + 2) as f32).clamp(0.0, 1.0);
    let m = superficie(nu + 2, nv + 2, |u, v| {
        let (ang, y) = onde(miolo(u, nu), miolo(v, nv));
        let (p, n) = pano.em_volta(ang, y).unwrap_or((rumo(ang) * 0.1 + Vec3::Y * y, rumo(ang)));
        p + n * esp * (1.4 * beira(u, nu).min(beira(v, nv)) - 0.4)
    });
    pano.vestir(m.normais(75.0))
}

/// Pano que cai solto, com avesso: `f(u, v)` dá o direito, de cima (v = 0) para a barra. O avesso sobe
/// `volta` fileiras, à distância `esp`, que some em cima e, se o pano é aberto, também nos lados.
pub fn pender(nu: usize, nv: usize, volta: usize, esp: f32, f: impl Fn(f32, f32) -> Vec3) -> Malha {
    let aberto = f(0.0, 0.5).distance(f(1.0, 0.5)) > 1e-4;
    let total = nv + 1 + volta;
    superficie(nu, total, |u, w| {
        let s = w * total as f32;
        if s < nv as f32 + 0.5 {
            return f(u, s / nv as f32);
        }
        let v = (nv + nv + 1) as f32 / nv as f32 - s / nv as f32;
        let n = (f(u + 0.01, v) - f(u - 0.01, v)).cross(f(u, v + 0.01) - f(u, v - 0.01)).normalize_or(Vec3::Z);
        let lado = if aberto { (u.min(1.0 - u) * nu as f32).min(1.0) } else { 1.0 };
        f(u, v) - n * esp * lado * (v * nv as f32).min(1.0)
    })
}
