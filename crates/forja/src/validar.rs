//! Inspeção automática das peças: acha os defeitos que o olho só vê depois de pronto.
use crate::malha::Malha;
use crate::oclusao::Arvore;
use glam::Vec3;
use std::cell::Cell;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Relatorio {
    pub triangulos: usize,
    pub vertices: usize,
    pub min: Vec3,
    pub max: Vec3,
    /// Grupos de pedaços que não encostam no resto: (centro, distância até o vizinho, triângulos).
    pub soltos: Vec<(Vec3, f32, usize)>,
    pub nao_finitos: usize,
    /// Faces cujo lado de fora discorda das normais.
    pub viradas: usize,
}

impl Relatorio {
    pub fn problemas(&self) -> Vec<String> {
        let mut p = vec![];
        if self.triangulos == 0 {
            p.push("malha vazia".into());
        }
        if self.nao_finitos > 0 {
            p.push(format!("{} vértices com número inválido", self.nao_finitos));
        }
        if self.viradas * 200 > self.triangulos {
            p.push(format!("{} faces viradas do avesso", self.viradas));
        }
        for (c, d, t) in self.soltos.iter().take(8) {
            p.push(format!("pedaço solto em ({:.2}, {:.2}, {:.2}), a {:.3} u do vizinho, {t} triângulos", c.x, c.y, c.z, d));
        }
        p
    }
}

/// União de conjuntos. Com `Cell`, quem pergunta a raiz encurta o caminho sem precisar do conjunto só para si.
struct Grupos(Vec<Cell<u32>>);
impl Grupos {
    fn novo(n: usize) -> Self {
        Grupos((0..n as u32).map(Cell::new).collect())
    }
    fn raiz(&self, mut k: u32) -> u32 {
        let pai = |k: u32| self.0[k as usize].get();
        while pai(k) != k {
            self.0[k as usize].set(pai(pai(k)));
            k = pai(k);
        }
        k
    }
    fn unir(&self, a: u32, b: u32) {
        self.0[self.raiz(b) as usize].set(self.raiz(a));
    }
}

impl Malha {
    /// `folga` é a maior distância aceita entre um pedaço e o resto (0.03 é um bom padrão).
    /// Pedaço que toca o chão (y <= 0.03) não conta como solto.
    pub fn inspecionar(&self, folga: f32) -> Relatorio {
        let (min, max) = self.limites();
        let mut r = Relatorio { triangulos: self.triangulos(), vertices: self.v.len(), min, max, ..Default::default() };
        r.nao_finitos = self.v.iter().filter(|v| !(v.p.is_finite() && v.n.is_finite() && v.uv.is_finite() && v.cor.is_finite() && v.ao.is_finite())).count();
        if self.vazia() || r.nao_finitos > 0 {
            return r;
        }
        for t in self.i.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|k| self.v[t[k] as usize]);
            let n = (b.p - a.p).cross(c.p - a.p);
            if n.length() > 1e-7 && n.normalize().dot((a.n + b.n + c.n).normalize_or_zero()) < -0.05 {
                r.viradas += 1;
            }
        }
        // Pedaços = triângulos que dividem vértice (pela posição).
        let g = Grupos::novo(self.v.len());
        let mut pos: HashMap<[i32; 3], u32> = HashMap::new();
        for (k, v) in self.v.iter().enumerate() {
            let q = *pos.entry((v.p * 1e3).round().as_ivec3().to_array()).or_insert(k as u32);
            g.unir(q, k as u32);
        }
        for t in self.i.as_chunks::<3>().0 {
            g.unir(t[0], t[1]);
            g.unir(t[0], t[2]);
        }
        let dono: Vec<u32> = self.i.as_chunks::<3>().0.iter().map(|t| g.raiz(t[0])).collect();
        if dono.iter().all(|d| *d == dono[0]) {
            return r;
        }
        // Dois pedaços estão presos se um atravessa o outro ou se passam a menos de `folga`. Pergunta de novo até não sobrar
        // ninguém de fora do grupo: miudezas vizinhas se acham primeiro uma na outra, e só depois o corpo da peça.
        let arv = Arvore::nova(self);
        for (f, t) in self.i.as_chunks::<3>().0.iter().enumerate() {
            for e in 0..3 {
                let (a, b) = (self.v[t[e] as usize].p, self.v[t[(e + 1) % 3] as usize].p);
                let l = a.distance(b);
                while l > 1e-5
                    && let Some(q) = arv.acertar_se(a, (b - a) / l, l, |k| g.raiz(dono[k as usize]) != g.raiz(dono[f]))
                {
                    g.unir(dono[f], dono[q.tri as usize]);
                }
                while let Some((_, k, _)) = arv.mais_perto(a, folga, |k| g.raiz(dono[k as usize]) != g.raiz(dono[f])) {
                    g.unir(dono[f], dono[k as usize]);
                }
            }
        }
        let mut juntos: HashMap<u32, Vec<usize>> = HashMap::new();
        for (f, d) in dono.iter().enumerate() {
            juntos.entry(g.raiz(*d)).or_default().push(f);
        }
        // O corpo da peça é o que pisa no chão; se nada pisa, é o maior pedaço.
        let no_chao = |fs: &[usize]| fs.iter().any(|&f| self.v[self.i[f * 3] as usize].p.y <= 0.03);
        let maior = if juntos.values().any(|l| no_chao(l)) { None } else { juntos.iter().max_by_key(|(_, l)| l.len()).map(|l| *l.0) };
        for (id, fs) in &juntos {
            let p = |f: usize| self.v[self.i[f * 3] as usize].p;
            if Some(*id) == maior || no_chao(fs) {
                continue;
            }
            let centro = fs.iter().map(|&f| p(f)).sum::<Vec3>() / fs.len() as f32;
            let raizes: Vec<u32> = dono.iter().map(|d| g.raiz(*d)).collect();
            let passo = (fs.len() / 60).max(1);
            let d = fs.iter().step_by(passo).filter_map(|&f| arv.mais_perto(p(f), 3.0, |k| raizes[k as usize] != *id)).map(|q| q.0).fold(3.0, f32::min);
            r.soltos.push((centro, d, fs.len()));
        }
        r.soltos.sort_by(|a, b| b.1.total_cmp(&a.1));
        r
    }
}

#[cfg(test)]
mod testes {
    use crate::prelude::*;

    #[test]
    fn acha_peca_flutuando_e_aceita_a_encostada() {
        let mesa = caixa(1.0, 0.1, 1.0, 0.01).mover(0.0, 1.0, 0.0).com(caixa(0.1, 1.0, 0.1, 0.01).mover(0.0, 0.5, 0.0));
        assert!(mesa.inspecionar(0.03).problemas().is_empty(), "{:?}", mesa.inspecionar(0.03));
        // Duas bolas encostadas uma na outra, mas as duas no ar: um único grupo solto.
        let r = mesa.com(esfera(0.1, 4).mover(0.0, 1.6, 0.0)).com(esfera(0.1, 4).mover(0.15, 1.6, 0.0)).inspecionar(0.03);
        assert_eq!(r.soltos.len(), 1, "{:?}", r.soltos);
        assert!((r.soltos[0].1 - 0.45).abs() < 0.05, "{:?}", r.soltos);
        // Três contas em fila rente ao tampo, mais perto uma da outra que dele: estão presas.
        let contas = juntar([0.0, 0.11, 0.22].map(|x| esfera(0.05, 4).mover(x, 1.075, 0.0)));
        let r = caixa(1.0, 0.1, 1.0, 0.01).mover(0.0, 0.95, 0.0).com(caixa(0.1, 1.0, 0.1, 0.01).mover(0.0, 0.5, 0.0)).com(contas).inspecionar(0.03);
        assert!(r.problemas().is_empty(), "{:?}", r.soltos);
        let r = esfera(0.5, 6).virar().cada(|v| v.n = -v.n).inspecionar(0.03);
        assert!(!r.problemas().is_empty());
    }
}
