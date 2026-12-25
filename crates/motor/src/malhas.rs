//! Reserva de malhas: tudo que o jogo desenha mora em um buffer de vértices e um de índices só,
//! cada malha com versões mais simples para quando está longe.
use bytemuck::{Pod, Zeroable};
use forja::prelude::*;
use rayon::prelude::*;

/// 36 bytes por vértice. A cor vai em raiz quadrada para gastar os 8 bits onde o olho vê.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct VertGpu {
    pub p: [f32; 3],
    pub n: [i16; 2],
    pub uv: [f32; 2],
    pub cor: [u8; 4],
    pub a: [u8; 4],
    pub o: [u8; 4],
}

impl VertGpu {
    pub const ATR: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm16x2, 2 => Float32x2, 3 => Unorm8x4, 4 => Uint8x4, 5 => Uint8x4];

    pub fn de(v: &Vert) -> Self {
        let n = v.n / (v.n.x.abs() + v.n.y.abs() + v.n.z.abs()).max(1e-9);
        let s = |x: f32| if x >= 0.0 { 1.0 } else { -1.0 };
        let (x, y) = if n.z >= 0.0 { (n.x, n.y) } else { ((1.0 - n.y.abs()) * s(n.x), (1.0 - n.x.abs()) * s(n.y)) };
        let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        VertGpu {
            p: v.p.to_array(),
            n: [(x * 32767.0) as i16, (y * 32767.0) as i16],
            uv: v.uv.to_array(),
            cor: [b(v.cor.x.max(0.0).sqrt()), b(v.cor.y.max(0.0).sqrt()), b(v.cor.z.max(0.0).sqrt()), b(v.ao)],
            a: [v.mat as u8 | (v.tri as u8) << 7, b(v.peso), b(v.vento), b(v.brilho)],
            o: [v.ossos[0], v.ossos[1], 0, 0],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Id(pub u32);

#[derive(Clone, Copy, Default, Debug)]
pub struct Faixa {
    pub base: i32,
    pub ini: u32,
    pub n: u32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Info {
    pub lods: [Faixa; 4],
    pub centro: Vec3,
    pub raio: f32,
    /// Meio tamanho da caixa em volta da malha, a partir do centro.
    pub meia: Vec3,
    /// Pedaço dos dois buffers que é desta malha: primeiro vértice, quantos, primeiro índice, quantos.
    pub tudo: [u32; 4],
}

/// Malha empacotada com as versões simples. Fazer isto é a parte pesada e pode rodar em outro fio.
pub struct Pronta {
    v: Vec<VertGpu>,
    i: Vec<u32>,
    /// `lods` contados a partir do começo de `v` e `i`.
    info: Info,
}

impl Pronta {
    pub fn de(m: &Malha) -> Pronta {
        let mut p = Pronta { v: vec![], i: vec![], info: Info::default() };
        let (a, b) = m.limites();
        p.info.centro = (a + b) * 0.5;
        p.info.meia = (b - a) * 0.5;
        p.info.raio = m.v.iter().map(|v| v.p.distance(p.info.centro)).fold(0.0, f32::max);
        p.info.lods[0] = p.por(m);
        let mut ant = m.clone();
        for k in 1..4 {
            // Peça pequena não ganha nada com simplificação.
            let nova = (ant.triangulos() > 60)
                .then(|| {
                    // O erro do simplificador é uma média; o maior desvio passa um pouco dela.
                    let n = desbastar(engrossar(ant.clone(), ERROS[k]).simplificar_parelho(ERROS[k] * 0.7), ERROS[k]);
                    // Emperrou por ter emenda e pedacinho demais: de longe, junta o que cabe num pixel.
                    if n.triangulos() * 10 > ant.triangulos() * 6 { agrupar(&n, ERROS[k]) } else { n }
                })
                .filter(|n| n.triangulos() * 10 < ant.triangulos() * 9);
            p.info.lods[k] = match nova {
                Some(n) => {
                    ant = n;
                    p.por(&ant)
                }
                None => p.info.lods[k - 1],
            };
        }
        p
    }
    fn por(&mut self, m: &Malha) -> Faixa {
        let f = Faixa { base: self.v.len() as i32, ini: self.i.len() as u32, n: m.i.len() as u32 };
        self.v.extend(m.v.iter().map(VertGpu::de));
        self.i.extend_from_slice(&m.i);
        f
    }

    /// Bytes para guardar em disco: contagens, versões, esfera, caixa, vértices e índices.
    pub fn gravar(&self, s: &mut Vec<u8>) {
        let mut c = [0u32; 21];
        c[..2].copy_from_slice(&[self.v.len() as u32, self.i.len() as u32]);
        for (k, l) in self.info.lods.iter().enumerate() {
            c[2 + k * 3..5 + k * 3].copy_from_slice(&[l.base as u32, l.ini, l.n]);
        }
        let e = self.info.centro.extend(self.info.raio).to_array();
        c[14..18].copy_from_slice(&e.map(f32::to_bits));
        c[18..].copy_from_slice(&self.info.meia.to_array().map(f32::to_bits));
        s.extend_from_slice(bytemuck::cast_slice(&c));
        s.extend_from_slice(bytemuck::cast_slice(&self.v));
        s.extend_from_slice(bytemuck::cast_slice(&self.i));
    }
    /// Lê uma malha e avança `d`. `None` = arquivo cortado.
    pub fn ler(d: &mut &[u8]) -> Option<Pronta> {
        let mut pega = |n: usize| {
            let (a, b) = d.split_at_checked(n)?;
            *d = b;
            Some(a)
        };
        let c: Vec<u32> = bytemuck::pod_collect_to_vec(pega(84)?);
        let v = bytemuck::pod_collect_to_vec(pega(c[0] as usize * size_of::<VertGpu>())?);
        let i = bytemuck::pod_collect_to_vec(pega(c[1] as usize * 4)?);
        let lods = std::array::from_fn(|k| Faixa { base: c[2 + k * 3] as i32, ini: c[3 + k * 3], n: c[4 + k * 3] });
        let [x, y, z, raio, mx, my, mz] = std::array::from_fn(|k| f32::from_bits(c[14 + k]));
        Some(Pronta { v, i, info: Info { lods, centro: vec3(x, y, z), raio, meia: vec3(mx, my, mz), tudo: [0; 4] } })
    }
}

/// Pedaços soltos da malha: vértices ligados por triângulo ou no mesmo ponto do espaço.
struct Ilhas {
    /// De cada vértice, a ilha e o primeiro vértice que mora no mesmo ponto.
    de: Vec<u32>,
    ponto: Vec<u32>,
    caixa: std::collections::BTreeMap<u32, (Vec3, Vec3)>,
}
impl Ilhas {
    fn achar(m: &Malha) -> Ilhas {
        let mut pai: Vec<u32> = (0..m.v.len() as u32).collect();
        fn raiz(pai: &mut [u32], mut a: u32) -> u32 {
            while pai[a as usize] != a {
                pai[a as usize] = pai[pai[a as usize] as usize];
                a = pai[a as usize];
            }
            a
        }
        let mut visto = std::collections::HashMap::new();
        let ponto: Vec<u32> = m.v.iter().enumerate().map(|(k, v)| *visto.entry((v.p * 2000.0).round().as_ivec3()).or_insert(k as u32)).collect();
        let ligas = (0..m.v.len() as u32).zip(ponto.iter().copied()).chain(m.i.as_chunks::<3>().0.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2])]));
        for w in ligas {
            let (a, b) = (raiz(&mut pai, w.0), raiz(&mut pai, w.1));
            pai[a as usize] = b;
        }
        let de: Vec<u32> = (0..m.v.len() as u32).map(|k| raiz(&mut pai, k)).collect();
        let mut caixa = std::collections::BTreeMap::new();
        for (v, i) in m.v.iter().zip(&de) {
            let c = caixa.entry(*i).or_insert((v.p, v.p));
            *c = (c.0.min(v.p), c.1.max(v.p));
        }
        Ilhas { de, ponto, caixa }
    }
}

/// Barbante, haste e alfinete mais finos que um pixel somem aos pedaços. De longe eles engordam até a
/// espessura que ainda se desenha inteira.
fn engrossar(mut m: Malha, cel: f32) -> Malha {
    let q = Ilhas::achar(&m);
    // Espessura de cada ilha: num cilindro, duas vezes volume sobre área dá o raio.
    let mut corpo: std::collections::HashMap<u32, (f32, f32)> = Default::default();
    let mut lado = vec![Vec3::ZERO; m.v.len()];
    for t in m.i.as_chunks::<3>().0 {
        let i = q.de[t[0] as usize];
        let (a, b) = q.caixa[&i];
        let p = [t[0], t[1], t[2]].map(|k| m.v[k as usize].p - (a + b) * 0.5);
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        let e = corpo.entry(i).or_default();
        *e = (e.0 + n.length() * 0.5, e.1 + p[0].dot(n) / 6.0);
    }
    for (v, p) in m.v.iter().zip(&q.ponto) {
        lado[*p as usize] += v.n;
    }
    for (k, v) in m.v.iter_mut().enumerate() {
        let i = q.de[k];
        let ((area, volume), (a, b)) = (corpo.get(&i).copied().unwrap_or_default(), q.caixa[&i]);
        let falta = cel * 0.5 - 2.0 * volume.abs() / area.max(1e-9);
        if falta > 0.0 && (b - a).max_element() > cel * 4.0 && !matches!(v.mat, Mat::Folha | Mat::Musgo) {
            // Quem divide o ponto vai junto, senão a quina abre.
            v.p += lado[q.ponto[k] as usize].normalize_or_zero() * falta;
        }
    }
    m
}

/// Copa e moita são centenas de folhinhas soltas, que não encolhem por aresta. De longe some metade
/// delas e as que ficam crescem: o volume e a cor continuam os mesmos.
fn desbastar(m: Malha, erro: f32) -> Malha {
    let Ilhas { de: ilha, mut caixa, .. } = Ilhas::achar(&m);
    // Só folhagem: botão, vela e número de régua também são ilhas pequenas, e esses não podem sumir.
    caixa.retain(|k, c| matches!(m.v[*k as usize].mat, Mat::Folha | Mat::Musgo) && c.0.distance(c.1) < if erro < 0.02 { 0.22 } else { 1.5 });
    if caixa.len() < 40 {
        return m;
    }
    // Alterna pela ordem de nascimento, que nos modelos percorre a copa: o desbaste sai parelho.
    let some: std::collections::HashSet<u32> = caixa.keys().skip(1).step_by(2).copied().collect();
    let mut m = m;
    for (v, i) in m.v.iter_mut().zip(&ilha) {
        if let Some((a, b)) = caixa.get(i) {
            let meio = (*a + *b) * 0.5;
            v.p = meio + (v.p - meio) * 1.38;
        }
    }
    let i = std::mem::take(&mut m.i);
    m.i = i.as_chunks::<3>().0.iter().filter(|t| !some.contains(&ilha[t[0] as usize])).flatten().copied().collect();
    enxugar(m)
}

/// Junta num ponto só os vértices que caem na mesma célula de lado `cel`. Quem muda de material, de osso
/// ou de lado da quina continua separado, mas divide a posição: nada se abre.
fn agrupar(m: &Malha, cel: f32) -> Malha {
    use std::collections::{HashMap, HashSet};
    let mut celulas: HashMap<glam::IVec3, u32> = HashMap::new();
    let mut meio: Vec<(Vec3, f32)> = vec![];
    let qual: Vec<u32> = m
        .v
        .iter()
        .map(|v| {
            let c = *celulas.entry((v.p / cel).floor().as_ivec3()).or_insert(meio.len() as u32);
            if c as usize == meio.len() {
                meio.push((Vec3::ZERO, 0.0));
            }
            meio[c as usize].0 += v.p;
            meio[c as usize].1 += 1.0;
            c
        })
        .collect();
    let mut r = Malha::nova();
    let mut chaves = HashMap::new();
    let mut soma: Vec<(Vec3, Vec3, f32, f32)> = vec![];
    let novo: Vec<u32> = m
        .v
        .iter()
        .zip(&qual)
        .map(|(v, &c)| {
            let a = v.n.abs();
            let eixo = if a.x > a.y && a.x > a.z { 0 } else { 1 + usize::from(a.z > a.y) };
            // Na emenda da textura o mesmo lugar tem duas coordenadas: juntas, esticariam a casca num raio.
            let uv = (v.uv * 2.0).round().as_ivec2();
            // Tinta e sombra muito diferentes também não se misturam: faixa pintada continua com beira.
            let tinta = (v.cor.max(Vec3::ZERO).powf(0.5).extend(v.ao) * 4.0).round().as_ivec4();
            let k = *chaves.entry((c, v.mat as u8, eixo, v.n[eixo] < 0.0, v.ossos, uv, tinta)).or_insert(r.v.len());
            if k == r.v.len() {
                let (p, n) = meio[c as usize];
                r.v.push(Vert { p: p / n, ..*v });
                soma.push(Default::default());
            }
            let s = &mut soma[k];
            *s = (s.0 + v.n, s.1 + v.cor, s.2 + v.ao, s.3 + 1.0);
            k as u32
        })
        .collect();
    for (v, (n, cor, ao, q)) in r.v.iter_mut().zip(soma) {
        (v.n, v.cor, v.ao) = (n.normalize_or(v.n), cor / q, ao / q);
    }
    let mut feitos = HashSet::new();
    for t in m.i.as_chunks::<3>().0 {
        let c = [t[0], t[1], t[2]].map(|k| qual[k as usize]);
        // O mesmo triângulo pode sobrar várias vezes: a menor célula na frente o identifica.
        let k = (0..3).min_by_key(|k| c[*k]).unwrap_or(0);
        if c[0] != c[1] && c[1] != c[2] && c[2] != c[0] && feitos.insert([c[k], c[(k + 1) % 3], c[(k + 2) % 3]]) {
            r.i.extend(t.iter().map(|k| novo[*k as usize]));
        }
    }
    enxugar(r)
}

/// Joga fora os vértices que ninguém usa.
fn enxugar(mut m: Malha) -> Malha {
    let mut novo = vec![u32::MAX; m.v.len()];
    let velhos = std::mem::take(&mut m.v);
    for k in &mut m.i {
        if novo[*k as usize] == u32::MAX {
            novo[*k as usize] = m.v.len() as u32;
            m.v.push(velhos[*k as usize]);
        }
        *k = novo[*k as usize];
    }
    m
}

/// Quanto cada versão pode se afastar da forma original, em u. A 34 u da câmera, em 1080p, 0,022 u é
/// um pixel e pouco.
pub const ERROS: [f32; 4] = [0.0, 0.010, 0.022, 0.070];

/// Versão mais simples cujo erro fica abaixo de `px` pixels na tela.
pub fn lod(px_por_u: f32, escala: f32, px: f32) -> usize {
    (1..4).rev().find(|&k| ERROS[k] * escala * px_por_u < px).unwrap_or(0)
}

#[derive(Default)]
pub struct Reserva {
    /// Vértices e índices que já têm lugar marcado nos buffers.
    pub nv: u32,
    pub ni: u32,
    pub info: Vec<Info>,
    /// Pedaços de malhas largadas, prontos para outra ocupar.
    livres: Vec<[u32; 4]>,
    /// O que ainda não viajou para a placa e onde vai ficar: vértices, índices. Depois de enviado sai da memória.
    pub(crate) novas: Vec<(u32, Vec<VertGpu>, u32, Vec<u32>)>,
}

impl Reserva {
    /// Guarda uma malha e suas versões simplificadas.
    pub fn guardar(&mut self, m: &Malha) -> Id {
        self.juntar(Pronta::de(m))
    }
    pub fn guardar_varias(&mut self, ms: &[Malha]) -> Vec<Id> {
        let prontas: Vec<Pronta> = ms.par_iter().map(Pronta::de).collect();
        prontas.into_iter().map(|p| self.juntar(p)).collect()
    }
    /// Dá lugar a uma malha pronta, de preferência o de uma que saiu.
    pub fn juntar(&mut self, p: Pronta) -> Id {
        let (nv, ni) = (p.v.len() as u32, p.i.len() as u32);
        let cabe = (0..self.livres.len()).filter(|&k| self.livres[k][1] >= nv && self.livres[k][3] >= ni).min_by_key(|&k| self.livres[k][1]);
        // O lugar é passado inteiro para a malha nova, mesmo sobrando: ao sair, ela devolve tudo o que ganhou.
        let tudo @ [v0, _, i0, _] = match cabe.map(|k| self.livres.swap_remove(k)) {
            Some(lugar) => lugar,
            None => {
                let lugar = [self.nv, nv, self.ni, ni];
                (self.nv, self.ni) = (self.nv + nv, self.ni + ni);
                lugar
            }
        };
        self.novas.push((v0, p.v, i0, p.i));
        let lods = p.info.lods.map(|f| Faixa { base: f.base + v0 as i32, ini: f.ini + i0, n: f.n });
        self.info.push(Info { lods, tudo, ..p.info });
        Id(self.info.len() as u32 - 1)
    }
    /// Devolve o espaço de uma malha que não será mais desenhada.
    pub fn largar(&mut self, id: Id) {
        self.livres.push(self.info[id.0 as usize].tudo);
    }
    pub fn de(&self, id: Id) -> &Info {
        &self.info[id.0 as usize]
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn empacota_normais_sem_virar() {
        for k in 0..200 {
            let a = k as f32 * 0.77;
            let n = Vec3::new(a.sin() * (a * 0.3).cos(), (a * 0.3).sin(), a.cos() * (a * 0.3).cos()).normalize();
            let g = VertGpu::de(&Vert { n, ..Default::default() });
            // Mesma conta do shader.
            let (x, y) = (g.n[0] as f32 / 32767.0, g.n[1] as f32 / 32767.0);
            let mut v = Vec3::new(x, y, 1.0 - x.abs() - y.abs());
            let t = (-v.z).clamp(0.0, 1.0);
            v.x += if v.x >= 0.0 { -t } else { t };
            v.y += if v.y >= 0.0 { -t } else { t };
            assert!(v.normalize().dot(n) > 0.9995, "{n} virou {v}");
        }
    }

    #[test]
    fn versoes_simples_tem_menos_triangulos() {
        let mut r = Reserva::default();
        let id = r.guardar(&esfera(1.0, 24));
        let l = r.de(id).lods;
        assert!(l[0].n > l[1].n && l[1].n > l[2].n && l[2].n >= l[3].n, "{l:?}");
        assert_eq!((lod(1.0, 1.0, 0.7), lod(400.0, 1.0, 0.7)), (3, 0));
    }

    #[test]
    fn lugar_vago_nao_encolhe_a_cada_troca() {
        let mut r = Reserva::default();
        let grande = esfera(1.0, 24);
        let a = r.guardar(&grande);
        let total = (r.nv, r.ni);
        r.largar(a);
        let b = r.guardar(&esfera(1.0, 6));
        r.largar(b);
        r.guardar(&grande);
        assert_eq!((r.nv, r.ni), total);
    }

    #[test]
    fn pedacinhos_soltos_se_juntam_de_longe() {
        // Muitas bolinhas encostadas: por aresta quase nada encolhe.
        let m = juntar((0..200).map(|k| esfera(0.03, 6).mover((k % 20) as f32 * 0.05, 0.0, (k / 20) as f32 * 0.05)));
        let g = agrupar(&m, 0.09);
        assert!(g.triangulos() * 5 < m.triangulos() && g.triangulos() > 50, "{} de {}", g.triangulos(), m.triangulos());
        let ((a, b), (c, d)) = (m.limites(), g.limites());
        assert!((a - c).abs().max_element() < 0.09 && (b - d).abs().max_element() < 0.09);
        assert!(g.v.iter().all(|v| (v.n.length() - 1.0).abs() < 1e-3) && g.i.iter().all(|k| (*k as usize) < g.v.len()));
    }

    #[test]
    fn haste_fina_engorda_e_nao_some() {
        // Um alfinete de 1 cm de raio e 1 u de altura, visto de onde a célula tem 7 cm.
        let haste = tubo(&[Vec3::ZERO, Vec3::Y * 0.5, Vec3::Y], |_| 0.01, 8, Ponta::Redonda);
        let g = agrupar(&engrossar(haste.clone(), 0.07), 0.07);
        let (a, b) = g.limites();
        assert!(g.triangulos() > 8 && b.y - a.y > 0.9 && (b.x - a.x).min(b.z - a.z) > 0.03, "{} tri, {a} a {b}", g.triangulos());
        // Coisa grossa não muda.
        let bola = esfera(0.3, 12);
        assert_eq!(engrossar(bola.clone(), 0.07).limites(), bola.limites());
    }

    #[test]
    fn disco_devolve_a_mesma_malha() {
        let p = Pronta::de(&esfera(1.0, 24));
        let mut d = vec![];
        p.gravar(&mut d);
        let volta = Pronta::ler(&mut &d[..]).unwrap();
        assert_eq!((bytemuck::cast_slice::<_, u8>(&p.v), &p.i), (bytemuck::cast_slice(&volta.v), &volta.i));
        assert_eq!(format!("{:?}", p.info), format!("{:?}", volta.info));
        assert!(Pronta::ler(&mut &d[..d.len() - 1]).is_none());
    }

    #[test]
    fn malha_nova_ocupa_o_lugar_da_que_saiu() {
        let mut r = Reserva::default();
        let (a, b) = (r.guardar(&esfera(1.0, 12)), r.guardar(&esfera(1.0, 12)));
        let cheio = (r.nv, r.ni);
        r.largar(a);
        let c = r.guardar(&esfera(0.5, 12));
        assert_eq!((r.nv, r.ni), cheio);
        let (fb, fc) = (r.de(b).lods[0], r.de(c).lods[0]);
        assert!(fc.ini < fb.ini);
        // Cada índice de cada versão cai dentro do pedaço da própria malha.
        for id in [b, c] {
            let [v0, nv, i0, ni] = r.de(id).tudo;
            for f in r.de(id).lods {
                assert!(f.ini >= i0 && f.ini + f.n <= i0 + ni);
                let indices = &r.novas[id.0 as usize].3;
                assert!(indices[(f.ini - i0) as usize..][..f.n as usize].iter().all(|k| (v0..v0 + nv).contains(&(k + f.base as u32))));
            }
        }
    }
}
