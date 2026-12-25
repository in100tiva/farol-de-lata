//! O que toda peça daqui tem: lata torneada com a borda dobrada, tinta impressa fora do lugar e a chave de corda.
use forja::prelude::*;

/// Lata sem tinta, o fio claro de toda quina; e o latão. Os dois vão em `Mat::Lata`, como nos barcos: metal puro, neste mar
/// preto, só reflete preto.
pub const NUA: Vec3 = cor::hex(0xCBD3D6);
pub const LATAO: Vec3 = cor::hex(0xE3AE48);
/// Preto de gráfica, a mesma tinta dos barcos; e a espuma pintada.
pub const PRETO: Vec3 = cor::hex(0x2A3442);
pub const ESPUMA: Vec3 = cor::hex(0xD5DAD6);
/// Vidro com fogo atrás: da borda funda ao claro da chama.
pub const BRASA: Vec3 = cor::hex(0xC25A12);
pub const AMBAR: Vec3 = cor::hex(0xFFC26A);
pub const CHAMA: Vec3 = cor::hex(0xFFE7BE);

/// Direção no plano do mar: 0 = +Z, 90 = +X.
pub fn rumo(graus: f32) -> Vec3 {
    let a = graus.to_radians();
    vec3(a.sin(), 0.0, a.cos())
}
pub fn lata(m: Malha, c: Vec3) -> Malha {
    m.pintar(Mat::Lata, c)
}
pub fn latao(m: Malha) -> Malha {
    lata(m, LATAO)
}

/// Raio, altura e a tinta do trecho de torno que começa ali.
pub type Trecho = (f32, f32, Mat, Vec3);
pub fn trecho(r: f32, y: f32, c: Vec3) -> Trecho {
    (r, y, Mat::Lata, c)
}

/// Peça de torno pintada em faixas, com o perfil de baixo para cima.
pub fn torneada(perfil: &[Trecho], lados: usize) -> Malha {
    let p: Vec<Vec2> = perfil.iter().map(|q| vec2(q.0, q.1)).collect();
    // `torno` põe dois anéis de vértices por trecho, na ordem do perfil.
    let mut k = 0;
    torno(&p, lados, 50.0).cada(|v| {
        (v.mat, v.cor) = (perfil[k / (2 * lados + 2)].2, perfil[k / (2 * lados + 2)].3);
        k += 1;
    })
}

/// Borda dobrada: um rolo de raio `g` em volta de (r, y), com o fio de metal nu virado para a câmera do jogo.
pub fn dobrada(r: f32, y: f32, g: f32, c: Vec3) -> [Trecho; 7] {
    [(-90.0, c), (-45.0, c), (0.0, c), (30.0, NUA), (62.0, c), (105.0, c), (150.0, c)].map(|(a, c): (f32, Vec3)| {
        let d = Vec2::from_angle(a.to_radians()) * g;
        trecho(r + d.x, y + d.y, c)
    })
}

/// Uma tinta da impressão: o desenho em XY, em u, e a cor.
pub type Tinta = (Vec<Vec2>, Vec3);

/// Tintas impressas uma por cima da outra numa chapa plana que olha para +Z. As seguidas da mesma cor são uma passada só.
pub fn plana(tintas: &[Tinta]) -> Malha {
    let mut passada = 0.0;
    juntar(tintas.iter().enumerate().map(|(j, (desenho, c))| {
        if j > 0 && tintas[j - 1].1 != *c {
            passada += 1.0;
        }
        let (pontos, tri) = triangular(desenho, &[]);
        // Rente à chapa ela sumiria: vista de longe, a parede simplificada anda até 2 cm.
        let z = 0.010 + 0.005 * passada;
        let v = pontos.iter().map(|p| Vert { p: p.extend(z), n: Vec3::Z, uv: *p, mat: Mat::Lata, cor: *c, ..Default::default() }).collect();
        Malha { v, i: tri.iter().flatten().map(|k| *k as u32).collect() }
    }))
}
/// As mesmas tintas numa parede de torno, em volta do rumo `graus`: x corre no arco e y na altura; `raio(y)` é a parede.
pub fn impresso(tintas: &[Tinta], graus: f32, raio: impl Fn(f32) -> f32) -> Malha {
    // Com esta aresta a corda afunda no máximo 3 mm na curva, e as passadas de tinta ficam a 5 mm uma da outra.
    plana(tintas).refinar((0.024 * raio(0.0)).sqrt().max(0.12)).cada(|v| {
        let (x, y) = (v.p.x, v.p.y);
        let (r, desce) = (raio(y), (raio(y) - raio(y + 0.01)) / 0.01);
        let fora = rumo(graus + (x / r).to_degrees());
        (v.p, v.n) = (fora * (r + v.p.z) + Vec3::Y * y, (fora + Vec3::Y * desce).normalize());
    })
}
/// O passo final de uma peça com impressão: assa a sombra na chapa, e a tinta copia a do lugar onde está. Assada junto, ela
/// faria sombra em volta de si mesma e pareceria papel colado.
pub fn estampar(chapa: Malha, tinta: Malha, aresta: f32, raio: f32) -> Malha {
    let chapa = chapa.refinar(aresta).assar_ao(raio, 0.95, true);
    let arv = Arvore::nova(&chapa);
    let tinta = tinta.cada(|v| {
        if let Some((_, t, _)) = arv.mais_perto(v.p, 0.2, |_| true) {
            v.ao = chapa.i[t as usize * 3..][..3].iter().map(|k| chapa.v[*k as usize].ao).sum::<f32>() / 3.0;
        }
    });
    chapa.com(tinta)
}

/// Desenho levado para outro lugar da chapa.
pub fn em(x: f32, y: f32, desenho: &[Vec2]) -> Vec<Vec2> {
    desenho.iter().map(|p| *p + vec2(x, y)).collect()
}
/// Porta ou janela de topo redondo, de pé em y = 0.
pub fn arco(l: f32, h: f32) -> Vec<Vec2> {
    let r = l * 0.5;
    [vec2(-r, 0.0), vec2(r, 0.0)].into_iter().chain((0..=8).map(|k| vec2(0.0, h - r) + Vec2::from_angle(PI * k as f32 / 8.0) * r)).collect()
}
/// Desenho igual dos dois lados: `meio` é o contorno da direita, de baixo para cima.
pub fn igual(meio: &[(f32, f32)]) -> Vec<Vec2> {
    meio.iter().map(|&(x, y)| vec2(x, y)).chain(meio.iter().rev().map(|&(x, y)| vec2(-x, y))).collect()
}
pub fn quadro(l: f32, h: f32) -> Vec<Vec2> {
    [vec2(-l, -h), vec2(l, -h), vec2(l, h), vec2(-l, h)].map(|p| p * 0.5).to_vec()
}
pub fn bola(rx: f32, ry: f32) -> Vec<Vec2> {
    contorno(12, |_| 1.0).iter().map(|p| *p * vec2(rx, ry)).collect()
}
/// Onde a tinta saiu, de `l` por `h` e tombada `tomba` graus: a ferrugem que escorre, a sujeira na beira, a lata nua dentro e
/// os farelos em volta.
pub fn lasca(l: f32, h: f32, tomba: f32, tinta: Vec3, d: &mut Dado) -> Vec<Tinta> {
    let (a, b, x, meia) = (d.f() * TAU, d.f() * TAU, d.mm(l * 0.25), vec2(l, h) * 0.5);
    let escorre = [(-0.026, 0.0), (-0.012, -0.5), (0.004, -1.0), (0.014, -0.6), (0.026, 0.0)].map(|(p, q)| vec2(x + p, q * (meia.y + 0.16))).to_vec();
    let roi: Vec<f32> = (0..26).map(|_| d.mm(0.12)).collect();
    let roida = |sobra: f32| -> Vec<Vec2> { contorno(26, |t| 1.0 + 0.12 * (2.0 * t + a).sin() + 0.07 * (5.0 * t + b).sin() + roi[(t / TAU * 26.0).round() as usize % 26]).iter().map(|p| *p * (meia + sobra)).collect() };
    let mut t = vec![(roida(0.012), tinta * 0.42), (roida(0.0), NUA)];
    for j in 0..4 {
        let (onde, r, f) = (Vec2::from_angle((j as f32 + d.entre(0.0, 0.6)) * TAU / 4.0) * (meia * 1.18 + 0.022), d.entre(0.008, 0.022), d.f() * TAU);
        t.push((em(onde.x, onde.y, &contorno(5, |t| r * (1.0 + 0.4 * (2.0 * t + f).sin()))), NUA));
    }
    let giro = Vec2::from_angle(tomba.to_radians());
    t.iter_mut().flat_map(|t| &mut t.0).for_each(|p| *p = giro.rotate(*p));
    [(escorre, tinta.lerp(cor::FERRUGEM, 0.75))].into_iter().chain(t).collect()
}

/// Roda de `n` dentes deitada em XZ, com `esp` de espessura.
pub fn dentada(r: f32, n: usize, esp: f32) -> Malha {
    let p: Vec<Vec2> = (0..n * 4).map(|k| Vec2::from_angle(TAU * (k as f32 + 0.5) / (n * 4) as f32) * r * [0.86, 1.0, 1.0, 0.86][k % 4]).collect();
    latao(chapa(&p, &[], esp, 0.008).girar_x(-90.0))
}
/// Chave de dar corda, a mesma dos barcos, em pé: o cano sobe da origem e as duas orelhas furadas abrem em X, a `abre` do
/// eixo e de raio `r`. Cada orelha é torcida como pá de hélice: de topo, a chave ainda se lê.
pub fn chave(abre: f32, r: f32, sobe: f32) -> Malha {
    let arco = (0..=14).map(|j| vec2(abre, 0.0) + Vec2::from_angle((-142.0 + 284.0 * j as f32 / 14.0).to_radians()) * r);
    let fora: Vec<Vec2> = [vec2(0.0, -r * 0.42)].into_iter().chain(arco).chain([vec2(0.0, r * 0.42)]).collect();
    let furo: Vec<Vec2> = contorno(12, |_| r * 0.46).iter().map(|p| *p + vec2(abre * 1.06, 0.0)).collect();
    let orelha = chapa(&fora, &[furo], r * 0.36, r * 0.12).girar_x(-38.0).mover(0.0, sobe, 0.0);
    let cano = tubo(&[Vec3::ZERO, Vec3::Y * (sobe + r * 0.5)], |_| r * 0.30, 10, Ponta::Plana);
    latao(orelha.repetir_em_volta(2).com(cano))
}
