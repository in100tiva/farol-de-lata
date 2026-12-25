//! A malha e tudo que transforma uma malha pronta. Todo método consome e devolve a malha,
//! então as peças são montadas em cadeia: `caixa(..).tremer(..).girar_y(12.0).mover(..)`.
use crate::material::Mat;
use crate::ruido::ruido_vec;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub p: Vec3,
    pub n: Vec3,
    /// Em unidades do mundo (1.0 = 1 u). O material decide de quanto em quanto a textura repete.
    /// Em materiais com veio (madeira, casca, barba, jeans) o veio corre ao longo de U.
    pub uv: Vec2,
    /// Cor linear que multiplica a textura do material.
    pub cor: Vec3,
    /// Luz ambiente que chega: 1 = aberto, 0 = fresta. Preenchido por `assar_ao`.
    pub ao: f32,
    pub mat: Mat,
    /// Projeta a textura pelos três eixos em vez de usar `uv` (formas esculpidas).
    pub tri: bool,
    /// Dois ossos que movem o vértice e o peso do segundo (0..1).
    pub ossos: [u8; 2],
    pub peso: f32,
    /// 0 = parado, 1 = balança todo com o vento.
    pub vento: f32,
    /// Luz própria: janela acesa, brasa, cogumelo que brilha.
    pub brilho: f32,
}

impl Default for Vert {
    fn default() -> Self {
        Vert {
            p: Vec3::ZERO,
            n: Vec3::Y,
            uv: Vec2::ZERO,
            cor: Vec3::ONE,
            ao: 1.0,
            mat: Mat::Barro,
            tri: false,
            ossos: [0, 0],
            peso: 0.0,
            vento: 0.0,
            brilho: 0.0,
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Malha {
    pub v: Vec<Vert>,
    pub i: Vec<u32>,
}

/// Junta várias malhas em uma.
pub fn juntar(partes: impl IntoIterator<Item = Malha>) -> Malha {
    let mut m = Malha::default();
    for p in partes {
        m.somar(p);
    }
    m
}

impl Malha {
    pub fn nova() -> Self {
        Self::default()
    }
    pub fn triangulos(&self) -> usize {
        self.i.len() / 3
    }
    pub fn vazia(&self) -> bool {
        self.i.is_empty()
    }

    // ---------- juntar ----------

    pub fn somar(&mut self, o: Malha) -> &mut Self {
        let b = self.v.len() as u32;
        self.v.extend(o.v);
        self.i.extend(o.i.into_iter().map(|i| i + b));
        self
    }
    pub fn com(mut self, o: Malha) -> Self {
        self.somar(o);
        self
    }
    /// Cópias giradas em volta do eixo Y.
    pub fn repetir_em_volta(self, n: usize) -> Self {
        juntar((0..n).map(|k| self.clone().girar_y(360.0 * k as f32 / n as f32)))
    }

    // ---------- mover, girar, escalar ----------

    pub fn transformar(mut self, m: Mat4) -> Self {
        let l = Mat3::from_mat4(m);
        let nm = l.inverse().transpose();
        for v in &mut self.v {
            v.p = m.transform_point3(v.p);
            v.n = (nm * v.n).normalize_or(Vec3::Y);
        }
        if l.determinant() < 0.0 {
            self.i.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
        }
        self
    }
    pub fn mover(mut self, x: f32, y: f32, z: f32) -> Self {
        let d = Vec3::new(x, y, z);
        self.v.iter_mut().for_each(|v| v.p += d);
        self
    }
    pub fn mover_v(self, d: Vec3) -> Self {
        self.mover(d.x, d.y, d.z)
    }
    pub fn girar(self, q: Quat) -> Self {
        self.transformar(Mat4::from_quat(q))
    }
    pub fn girar_x(self, graus: f32) -> Self {
        self.girar(Quat::from_rotation_x(graus.to_radians()))
    }
    pub fn girar_y(self, graus: f32) -> Self {
        self.girar(Quat::from_rotation_y(graus.to_radians()))
    }
    pub fn girar_z(self, graus: f32) -> Self {
        self.girar(Quat::from_rotation_z(graus.to_radians()))
    }
    /// Gira para que o eixo Y da peça passe a apontar para `dir`.
    pub fn apontar_y(self, dir: Vec3) -> Self {
        self.girar(Quat::from_rotation_arc(Vec3::Y, dir.normalize_or(Vec3::Y)))
    }
    /// Escala a forma; as UV acompanham pela média, para a textura não esticar.
    pub fn escalar(self, x: f32, y: f32, z: f32) -> Self {
        let k = (x.abs() * y.abs() * z.abs()).cbrt();
        let mut m = self.transformar(Mat4::from_scale(Vec3::new(x, y, z)));
        m.v.iter_mut().for_each(|v| v.uv *= k);
        m
    }
    pub fn escalar_t(self, k: f32) -> Self {
        self.escalar(k, k, k)
    }
    /// Copia espelhada em X (mantém o lado certo dos triângulos).
    pub fn espelhada_x(self) -> Self {
        self.transformar(Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)))
    }

    // ---------- aparência ----------

    pub fn cor(mut self, c: Vec3) -> Self {
        self.v.iter_mut().for_each(|v| v.cor = c);
        self
    }
    pub fn mat(mut self, m: Mat) -> Self {
        self.v.iter_mut().for_each(|v| v.mat = m);
        self
    }
    /// Material e cor de uma vez.
    pub fn pintar(self, m: Mat, c: Vec3) -> Self {
        self.mat(m).cor(c)
    }
    /// Multiplica a cor por uma função do vértice (sujeira embaixo, desgaste em cima…).
    pub fn tingir(mut self, f: impl Fn(&Vert) -> Vec3) -> Self {
        for v in &mut self.v {
            v.cor *= f(v);
        }
        self
    }
    /// Muda qualquer campo de cada vértice.
    pub fn cada(mut self, f: impl FnMut(&mut Vert)) -> Self {
        self.v.iter_mut().for_each(f);
        self
    }
    pub fn triplanar(self) -> Self {
        self.cada(|v| v.tri = true)
    }
    pub fn brilhar(self, k: f32) -> Self {
        self.cada(|v| v.brilho = k)
    }
    pub fn escala_uv(self, u: f32, v: f32) -> Self {
        self.cada(|x| x.uv *= Vec2::new(u, v))
    }
    pub fn deslocar_uv(self, u: f32, v: f32) -> Self {
        self.cada(|x| x.uv += Vec2::new(u, v))
    }
    /// Troca U por V: gira o veio da madeira em 90 graus.
    pub fn trocar_uv(self) -> Self {
        self.cada(|x| x.uv = Vec2::new(x.uv.y, x.uv.x))
    }
    pub fn osso(self, o: u8) -> Self {
        self.cada(|v| {
            v.ossos = [o, o];
            v.peso = 0.0;
        })
    }
    pub fn vento(self, f: impl Fn(Vec3) -> f32) -> Self {
        self.cada(|v| v.vento = f(v.p).clamp(0.0, 1.0))
    }

    // ---------- deformar ----------

    /// Deforma o espaço com `f`; as normais acompanham por diferença finita.
    pub fn deformar(mut self, f: impl Fn(Vec3) -> Vec3) -> Self {
        const E: f32 = 2e-3;
        for v in &mut self.v {
            let (t, b) = v.n.any_orthonormal_pair();
            let p = f(v.p);
            let n = (f(v.p + t * E) - f(v.p - t * E)).cross(f(v.p + b * E) - f(v.p - b * E));
            v.p = p;
            v.n = n.normalize_or(v.n);
        }
        self
    }
    /// Tremida de coisa feita à mão. `amp` em u, `freq` em ondas por u.
    pub fn tremer(self, amp: f32, freq: f32, semente: u32) -> Self {
        self.deformar(|p| p + ruido_vec(p * freq, semente) * amp)
    }
    /// Dobra a peça inteira ao longo de `eixo`, curvando para o lado `para`, num total de `graus`.
    pub fn dobrar(self, eixo: Vec3, para: Vec3, graus: f32) -> Self {
        let (u, v) = (eixo.normalize(), para.normalize());
        let w = u.cross(v);
        let (a, b) = self.faixa(u);
        let ang = graus.to_radians();
        if ang.abs() < 1e-4 || b - a < 1e-5 {
            return self;
        }
        let k = ang / (b - a);
        self.deformar(|p| {
            let (s, h, o) = (p.dot(u) - a, p.dot(v), p.dot(w));
            let (sn, cs) = (k * s).sin_cos();
            let r = 1.0 / k - h;
            u * (a + sn * r) + v * (1.0 / k - cs * r) + w * o
        })
    }
    /// Torce em volta de `eixo` (passando pela origem), de 0 no começo até `graus` no fim.
    pub fn torcer(self, eixo: Vec3, graus: f32) -> Self {
        let u = eixo.normalize();
        let (a, b) = self.faixa(u);
        let g = graus.to_radians() / (b - a).max(1e-5);
        self.deformar(|p| Quat::from_axis_angle(u, (p.dot(u) - a) * g) * p)
    }
    /// Afina ou engorda ao longo de `eixo`: `f` recebe 0..1 e devolve o fator de largura.
    pub fn afinar(self, eixo: Vec3, f: impl Fn(f32) -> f32) -> Self {
        let u = eixo.normalize();
        let (a, b) = self.faixa(u);
        self.deformar(|p| {
            let s = p.dot(u);
            u * s + (p - u * s) * f(((s - a) / (b - a).max(1e-5)).clamp(0.0, 1.0))
        })
    }
    /// Menor e maior coordenada ao longo de um eixo.
    pub fn faixa(&self, eixo: Vec3) -> (f32, f32) {
        self.v.iter().fold((f32::MAX, f32::MIN), |(a, b), v| {
            let s = v.p.dot(eixo);
            (a.min(s), b.max(s))
        })
    }
    pub fn limites(&self) -> (Vec3, Vec3) {
        self.v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.p), b.max(v.p)))
    }
    /// Apoia a peça no chão (y mínimo = 0).
    pub fn assentar(self) -> Self {
        let y = self.limites().0.y;
        self.mover(0.0, -y, 0.0)
    }

    // ---------- topologia ----------

    /// Recalcula normais pela área dos triângulos. Arestas mais fechadas que `graus` ficam vivas.
    pub fn normais(mut self, graus: f32) -> Self {
        let lim = graus.to_radians().cos();
        let face: Vec<Vec3> = self
            .i
            .as_chunks::<3>().0.iter()
            .map(|t| {
                let [a, b, c] = [0, 1, 2].map(|k| self.v[t[k] as usize].p);
                (b - a).cross(c - a)
            })
            .collect();
        let chave = |p: Vec3| ((p * 2e4).round().as_ivec3()).to_array();
        let mut por_pos: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for (f, t) in self.i.as_chunks::<3>().0.iter().enumerate() {
            for &k in t {
                por_pos.entry(chave(self.v[k as usize].p)).or_default().push(f);
            }
        }
        let mut v = Vec::with_capacity(self.i.len());
        let mut novo: HashMap<(u32, [i32; 3]), u32> = HashMap::new();
        for (f, t) in self.i.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let nf = face[f].normalize_or(Vec3::Y);
            for k in t.iter_mut() {
                let velho = self.v[*k as usize];
                let n: Vec3 = por_pos[&chave(velho.p)].iter().filter(|&&g| face[g].normalize_or(Vec3::Y).dot(nf) >= lim).map(|&g| face[g]).sum();
                let n = n.normalize_or(nf);
                *k = *novo.entry((*k, (n * 200.0).round().as_ivec3().to_array())).or_insert_with(|| {
                    v.push(Vert { n, ..velho });
                    v.len() as u32 - 1
                });
            }
        }
        self.v = v;
        self
    }

    /// Divide arestas maiores que `max` (em u), sem abrir frestas. Necessário antes de assar a
    /// oclusão ou de dobrar uma peça feita de poucos triângulos.
    pub fn refinar(mut self, max: f32) -> Self {
        // Um vértice perdido no infinito encheria a memória de triângulos.
        assert!(self.v.iter().all(|v| v.p.abs().max_element() < 500.0), "refinar: vértice longe demais");
        for _ in 0..10 {
            let mut meio: HashMap<(u32, u32), u32> = HashMap::new();
            let mut saida = Vec::with_capacity(self.i.len() * 2);
            let mut mudou = false;
            for t in self.i.as_chunks::<3>().0 {
                let t = [t[0], t[1], t[2]];
                let mut m = [None; 3];
                for e in 0..3 {
                    let (a, b) = (t[e], t[(e + 1) % 3]);
                    if self.v[a as usize].p.distance(self.v[b as usize].p) > max {
                        mudou = true;
                        let idx = *meio.entry((a.min(b), a.max(b))).or_insert_with(|| {
                            let (x, y) = (self.v[a as usize], self.v[b as usize]);
                            self.v.push(entre(&x, &y, 0.5));
                            self.v.len() as u32 - 1
                        });
                        m[e] = Some(idx);
                    }
                }
                match m {
                    [None, None, None] => saida.extend(t),
                    [Some(a), Some(b), Some(c)] => saida.extend([t[0], a, c, a, t[1], b, c, b, t[2], a, b, c]),
                    _ => {
                        let n = m.iter().flatten().count();
                        // Gira para o caso cair sempre na mesma forma.
                        let r = (0..3).find(|&r| m[r].is_some() && (n == 1 || m[(r + 1) % 3].is_some())).unwrap();
                        let (a, b, c) = (t[r], t[(r + 1) % 3], t[(r + 2) % 3]);
                        let ab = m[r].unwrap();
                        if n == 1 {
                            saida.extend([a, ab, c, ab, b, c]);
                        } else {
                            let bc = m[(r + 1) % 3].unwrap();
                            saida.extend([ab, b, bc, a, ab, bc, a, bc, c]);
                        }
                    }
                }
            }
            self.i = saida;
            if !mudou {
                break;
            }
        }
        self
    }

    /// Fecha a malha com o lado de dentro também visível (folha, pano, casca de lata).
    pub fn dois_lados(self) -> Self {
        let mut dentro = self.clone();
        dentro.v.iter_mut().for_each(|v| v.n = -v.n);
        dentro.i.as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
        self.com(dentro)
    }

    /// Remove triângulos cujo centro não passa no filtro.
    pub fn manter(mut self, f: impl Fn(Vec3) -> bool) -> Self {
        let v = &self.v;
        let i: Vec<u32> = self.i.as_chunks::<3>().0.iter().filter(|t| f((v[t[0] as usize].p + v[t[1] as usize].p + v[t[2] as usize].p) / 3.0)).flatten().copied().collect();
        self.i = i;
        self.compactar()
    }

    /// Descarta vértices que nenhum triângulo usa.
    pub fn compactar(mut self) -> Self {
        let mut mapa = vec![u32::MAX; self.v.len()];
        let mut v = Vec::with_capacity(self.v.len());
        for k in &mut self.i {
            let m = &mut mapa[*k as usize];
            if *m == u32::MAX {
                *m = v.len() as u32;
                v.push(self.v[*k as usize]);
            }
            *k = *m;
        }
        self.v = v;
        self
    }
}

/// Vértice no meio do caminho entre `a` e `b`.
pub fn entre(a: &Vert, b: &Vert, t: f32) -> Vert {
    let m = |x: f32, y: f32| x + (y - x) * t;
    Vert {
        p: a.p.lerp(b.p, t),
        n: a.n.lerp(b.n, t).normalize_or(a.n),
        uv: a.uv.lerp(b.uv, t),
        cor: a.cor.lerp(b.cor, t),
        ao: m(a.ao, b.ao),
        peso: m(a.peso, b.peso),
        vento: m(a.vento, b.vento),
        brilho: m(a.brilho, b.brilho),
        ..*a
    }
}
