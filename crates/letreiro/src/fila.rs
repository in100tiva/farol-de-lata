//! A linha do meio do traço, onde as lampadinhas ficam em fila.
use crate::letras::Pedaco;
use forja::prelude::*;

type Risco = Vec<Vec2>;
/// Lado da célula, em partes da maiúscula, e quantos pontos para cada lado dizem se a linha vira: é a meia grossura do tronco.
const CELULA: f32 = 0.0155;
const J: usize = 7;

/// Lugares das lampadinhas de um pedaço, a `folga` ou mais da beira: uma em cada ponta, em cada quina e em cada encontro
/// de traços, e as outras divididas por igual entre elas. `alt` é a altura da maiúscula.
pub fn fila(p: &Pedaco, alt: f32, folga: f32) -> Vec<Vec2> {
    let (passo, grade) = (0.075 + alt * 0.08, Grade::nova(p, alt * CELULA));
    let mut riscos: Vec<Vec<Vec3>> = riscos(p, &grade).iter().map(|l| l.iter().map(|q| q.extend(0.0)).collect()).collect();
    riscos.sort_by(|a, b| comprimento(b).total_cmp(&comprimento(a)));
    let mut postas: Vec<Vec2> = vec![];
    for l in riscos {
        // Linha em que só cabe uma, como a do pingo do "i", leva ela no meio.
        let cabem = comprimento(&l) / passo;
        let lugares = if cabem < 0.66 { vec![reamostrar(&l, 3)[1]] } else { reamostrar(&l, cabem.round() as usize + 1) };
        for q in lugares {
            // Onde o traço é fino demais, chega para o lado, até o lugar mais perto em que cabe.
            let (q, longe) = (q.truncate(), |a: &Vec2| a.distance(q.truncate()));
            let q = if p.fundura(q) >= folga { Some(q) } else { grade.fundos(folga).min_by(|a, b| longe(a).total_cmp(&longe(b))).filter(|o| longe(o) < passo * 0.12) };
            postas.extend(q.filter(|q| postas.iter().all(|o| o.distance(*q) > passo * 0.66)));
        }
    }
    postas
}

/// As linhas do meio, partidas em cada encontro e em cada quina, com os encontros já no lugar certo.
fn riscos(p: &Pedaco, grade: &Grade) -> Vec<Risco> {
    let riscos: Vec<Risco> = grade.descascar().iter().flat_map(|l| cortar_nas_quinas(l)).collect();
    let mut nos: Vec<Vec2> = vec![];
    for no in riscos.iter().flat_map(|l| [l[0], l[l.len() - 1]]) {
        if nos.iter().all(|o| o.distance(no) > p.fundura(no) * 0.4) {
            nos.push(no);
        }
    }
    nos.into_iter().fold(riscos, |riscos, no| endireitar(riscos, p, no))
}

/// O pedaço em células de lado `c`, com a distância de cada uma até a beira.
struct Grade {
    canto: Vec2,
    c: f32,
    w: usize,
    fundo: Vec<f32>,
}
impl Grade {
    fn nova(p: &Pedaco, c: f32) -> Grade {
        let (a, b) = p.limites();
        let [w, h] = [(b.x - a.x) / c, (b.y - a.y) / c].map(|n| n as usize + 5);
        let mut g = Grade { canto: a - c * 2.0, c, w, fundo: vec![] };
        g.fundo = (0..w * h).map(|k| p.fundura(g.lugar(k))).collect();
        g
    }
    fn lugar(&self, k: usize) -> Vec2 {
        self.canto + vec2((k % self.w) as f32, (k / self.w) as f32) * self.c
    }
    fn fundos(&self, folga: f32) -> impl Iterator<Item = Vec2> {
        (0..self.fundo.len()).filter(move |k| self.fundo[*k] >= folga).map(|k| self.lugar(k))
    }
    /// As oito vizinhas em roda.
    fn roda(&self, k: usize) -> [usize; 8] {
        let w = self.w;
        [k + 1, k + w + 1, k + w, k + w - 1, k - 1, k - w - 1, k - w, k - w + 1]
    }
    /// Tira as células da beira para dentro, uma por uma, sem quebrar o pedaço em dois nem abrir furo. Sobra o caminho mais
    /// fundo, que é o meio, e ele sai em linhas que vão de um encontro a outro.
    fn descascar(&self) -> Vec<Risco> {
        let (f, w) = (&self.fundo, self.w);
        let mut resta: Vec<bool> = f.iter().map(|f| *f > 0.0).collect();
        // Quantas vezes, dando a volta, se sai do vazio e se entra na lata: 1 na ponta da linha, 2 no meio dela.
        let ramos = |resta: &[bool], k: usize| {
            let v = self.roda(k).map(|k| resta[k]);
            (0..8).step_by(2).filter(|&j| !v[j] && (v[j + 1] || v[(j + 2) % 8])).count()
        };
        let mut ordem: Vec<usize> = (0..f.len()).filter(|k| resta[*k]).collect();
        ordem.sort_by(|a, b| f[*a].total_cmp(&f[*b]));
        loop {
            let antes = ordem.len();
            ordem.retain(|&k| {
                // A ponta só fica onde há beira dos dois lados: a que corre para o canto da letra ainda desce uma rampa.
                let rampa = vec2(f[k + 1] - f[k - 1], f[k + w] - f[k - w]).length() / (2.0 * self.c);
                let ponta = rampa < 0.6 && self.roda(k).iter().filter(|k| resta[**k]).count() == 1;
                resta[k] = ponta || ramos(&resta, k) != 1;
                resta[k]
            });
            if ordem.len() == antes {
                break;
            }
        }

        // Anda de nó em nó. Depois sobram só os anéis, como o do "o", que começam em qualquer lugar.
        let no: Vec<bool> = (0..f.len()).map(|k| resta[k] && ramos(&resta, k) != 2).collect();
        let mut livre: Vec<bool> = (0..f.len()).map(|k| resta[k] && !no[k]).collect();
        let mut riscos = vec![];
        for (inicio, anel) in ordem.iter().filter(|k| no[**k]).flat_map(|k| [(*k, false); 8]).chain(ordem.iter().map(|k| (*k, true))) {
            if anel && !livre[inicio] {
                continue;
            }
            livre[inicio] = false;
            let mut l = vec![inicio];
            loop {
                let v = self.roda(l[l.len() - 1]);
                if let Some(k) = v.into_iter().find(|&k| !anel && (l.len() > 3 && k == inicio || l.len() > 1 && no[k] && k != inicio)) {
                    l.push(k);
                    break;
                }
                let Some(k) = v.into_iter().find(|k| livre[*k]) else { break };
                livre[k] = false;
                l.push(k);
            }
            let mut l: Risco = l.into_iter().map(|k| self.lugar(k)).collect();
            if anel && l.len() > 3 {
                // O anel começa onde passa mais perto do meio, que é no lado comprido, longe das quinas.
                let meio = l.iter().sum::<Vec2>() / l.len() as f32;
                let i = (0..l.len()).min_by(|a, b| l[*a].distance(meio).total_cmp(&l[*b].distance(meio))).unwrap_or(0);
                l.rotate_left(i);
                l.push(l[0]);
            }
            // Nó sozinho é pingo ou ponto final.
            if l.len() > 1 || ramos(&resta, inicio) == 0 {
                l.push(l[l.len() - 1]);
                for _ in 0..4 {
                    l = (0..l.len()).map(|k| if k == 0 || k + 1 == l.len() { l[k] } else { (l[k - 1] + l[k] * 2.0 + l[k + 1]) * 0.25 }).collect();
                }
                riscos.push(l);
            }
        }
        riscos
    }
}

/// Onde a linha vira de repente ela se divide, e a quina, como a do "L", passa a ser um nó. A que volta para
/// perto de onde saiu, sem quina nenhuma, se divide no meio, para não ter as duas pontas no mesmo nó.
fn cortar_nas_quinas(l: &[Vec2]) -> Vec<Risco> {
    let vira = |k: usize| (l[k] - l[k - J]).angle_to(l[k + J] - l[k]).abs();
    let mut cortes = vec![0];
    for k in J..l.len().saturating_sub(J) {
        let pico = (k.saturating_sub(J).max(J)..=(k + J).min(l.len() - J - 1)).all(|j| vira(j) <= vira(k));
        if vira(k) > 0.8 && pico && k > cortes[cortes.len() - 1] + J {
            cortes.push(k);
        }
    }
    if cortes.len() == 1 && l.len() > 3 * J && l[0].distance(l[l.len() - 1]) < l[0].distance(l[l.len() / 2]) * 0.4 {
        cortes.push(l.len() / 2);
    }
    cortes.push(l.len() - 1);
    cortes.windows(2).map(|c| l[c[0]..=c[1]].to_vec()).collect()
}

/// No encontro de traços o meio se desvia para a barriga do encontro. Aqui o nó volta para onde eles se cruzam: os dois
/// mais opostos viram um traço só, que passa direto, e cada um chega ao nó em linha reta.
fn endireitar(riscos: Vec<Risco>, p: &Pedaco, no: Vec2) -> Vec<Risco> {
    let raio = p.fundura(no) * 1.15;
    let perto = |q: Vec2| q.distance(no) < raio * 0.35;
    // Os traços que saem do nó, virados para fora dele, e a reta que cada um segue depois do encontro.
    let (saem, mut prontos): (Vec<Risco>, Vec<Risco>) = riscos.into_iter().partition(|l| perto(l[0]) || perto(l[l.len() - 1]));
    let para_fora = |l: Risco| if perto(l[0]) { l } else { l.into_iter().rev().collect() };
    let saem: Vec<Risco> = saem.into_iter().map(para_fora).collect();
    let fora = |l: &Risco| l.iter().position(|q| q.distance(no) > raio);
    let mut retas: Vec<(Vec2, Vec2)> = saem.iter().filter_map(|l| fora(l).map(|i| (l[i], (l[(i + J).min(l.len() - 1)] - l[i]).normalize_or_zero()))).collect();
    let lado = |r: &(Vec2, Vec2)| (r.0 - no).normalize_or_zero();
    let traco = retas.iter().map(|r| p.fundura(r.0)).fold(f32::MAX, f32::min);
    // O que acaba no encontro, como o tronco do "r", ainda segue reto até a ponta dele.
    let acabam: Vec<(Vec2, Vec2)> = retas.iter().filter(|r| retas.iter().all(|o| lado(o).dot(-r.1) < 0.6)).copied().collect();

    let opostos = |x: (usize, usize)| lado(&retas[x.0]).dot(lado(&retas[x.1]));
    let par = (0..retas.len()).flat_map(|a| (0..a).map(move |b| (a, b))).min_by(|x, y| opostos(*x).total_cmp(&opostos(*y)));
    if let Some((a, b)) = par.filter(|x| opostos(*x) < -0.7) {
        // O meio da curva que sai de um, chega no outro e respeita o rumo dos dois.
        let ((p, da), (q, db)) = (retas[a], retas[b]);
        retas[a] = ((p + q) * 0.5 - (da + db) * p.distance(q) / 8.0, (q - p).normalize_or_zero());
        retas.remove(b);
    }
    // O cruzamento é onde a soma dos quadrados da distância até cada reta é a menor.
    let (mut m, mut soma) = ([Vec2::X * 0.05, Vec2::Y * 0.05], no * 0.05);
    for n in retas.iter().map(|r| r.1.perp()).zip(&retas).map(|(n, r)| (n, n.dot(r.0))) {
        m = [m[0] + n.0 * n.0.x, m[1] + n.0 * n.0.y];
        soma += n.0 * n.1;
    }
    let x = vec2(soma.perp_dot(m[1]), m[0].perp_dot(soma)) / m[0].perp_dot(m[1]);
    // Na barriga redonda as retas se cruzam perto da beira, fora do meio: ali o nó anda menos, ou nada.
    let x = [1.0, 0.75, 0.5, 0.25].map(|t| no + (x - no) * t).into_iter().find(|x| p.fundura(*x) > traco * 0.9);
    let Some(x) = x.filter(|_| retas.len() > 1) else {
        prontos.extend(saem);
        return prontos;
    };
    for (q, d) in acabam {
        let anda = (0..40).map(|k| x - d * raio * 0.05 * k as f32).take_while(|o| p.fundura(*o) > p.fundura(q).max(p.fundura(x)) * 0.95);
        prontos.extend(anda.last().map(|o| vec![x, o]));
    }
    prontos.extend(saem.into_iter().map(|l| [x].into_iter().chain(l[fora(&l).unwrap_or(l.len() - 1)..].iter().copied()).collect()));
    prontos
}
