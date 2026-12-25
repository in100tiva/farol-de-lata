// Tratamento da imagem: sombra de canto, raios de sol, suavização no tempo, foco de miniatura,
// brilho estourado e revelação final.
@group(2) @binding(0) var t0: texture_2d<f32>;
@group(2) @binding(1) var t1: texture_2d<f32>;
@group(2) @binding(2) var t2: texture_2d<f32>;
@group(2) @binding(3) var prof: texture_depth_2d;

struct Tela { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs_tela(@builtin(vertex_index) i: u32) -> Tela {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Tela(vec4f(p * 2.0 - 1.0, 1.0, 1.0), vec2f(p.x, 1.0 - p.y));
}

// Devolve um quadrado do mapa de sombra ao que era sem as coisas que se mexem. Aqui `tex_sombra` é o
// mapa de quem está parado.
@vertex fn vs_volta(@builtin(vertex_index) i: u32, @location(0) onde: vec4f) -> @builtin(position) vec4f {
  let c = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
  return vec4f(clamp(onde.xy + c * onde.zw, vec2f(-1.0), vec2f(1.0)), 0.5, 1.0);
}
@fragment fn fs_volta(@builtin(position) pos: vec4f) -> @builtin(frag_depth) f32 { return textureLoad(tex_sombra, vec2i(pos.xy), 0); }
// O mapa de quem está parado escorrega quando o centro anda. O que entra pela beira nasce sem ninguém.
@fragment fn fs_anda(@builtin(position) pos: vec4f) -> @builtin(frag_depth) f32 {
  let p = vec2i(pos.xy) + vec2i(vec2f(q.anda.x, -q.anda.y));
  let lado = vec2i(textureDimensions(tex_sombra));
  let d = textureLoad(tex_sombra, clamp(p, vec2i(0), lado - 1), 0);
  return select(d + q.anda.z, 1.0, d >= 1.0 || any(p < vec2i(0)) || any(p >= lado));
}

fn linear(d: f32) -> f32 {
  return q.lente.z * q.lente.w / (q.lente.w - d * (q.lente.w - q.lente.z));
}
// Do olho ao que aparece neste ponto da tela, 1 u para a frente.
fn rumo(uv: vec2f) -> vec3f { return q.eixos[0].xyz * (uv.x * 2.0 - 1.0) + q.eixos[1].xyz * (1.0 - uv.y * 2.0) + q.eixos[2].xyz; }
// Ponto do mundo que aparece num pixel.
fn no_mundo(px: vec2f, d: f32) -> vec3f { return q.olho.xyz + rumo(uv_firme(px)) * linear(d); }

// ---------- luz: uma conta por ponto da tela ----------
// Atrás de tudo há neblina, céu ou mar: o ponto guarda apenas quanto andou.
@fragment fn fs_fundo(v: Tela) -> Ponto {
  var s: Sup;
  s.n = vec3f(0.0, 1.0, 0.0);
  let dir = normalize(rumo(uv_firme(v.pos.xy)));
  var longe = 400.0 + 4e4 * q.zenite.w;
  let cai = q.centro.w - q.olho.y;
  if (q.grade.w > 0.0 && cai * dir.y > 0.0) { longe = min(longe, cai / dir.y); }
  return guardar(s, 0.0, v.pos.xy, q.vp_ant * vec4f(q.olho.xyz + dir * longe, 1.0));
}
@fragment fn fs_luz(v: Tela) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy);
  let d = textureLoad(prof, px, 0);
  var s: Sup;
  s.p = no_mundo(v.pos.xy, d);
  if (d >= 1.0) { return fim(cor_ceu(normalize(s.p - q.olho.xyz), 1.0), v.pos.xy); }
  let cor = textureLoad(t0, px, 0);
  let sup = textureLoad(t1, px, 0);
  let mat = textureLoad(t2, px, 0);
  let tela = da_tela(v.pos.xy);
  s.cor = cor.rgb * 1.25;
  s.n = oct(sup.xy * 2.0 - 1.0);
  s.rug = sup.z;
  s.ao = mat.r * tela.r;
  s.penugem = mat.g;
  s.trans = mat.b;
  s.metal = mat.a;
  let nevoa = nevoa_em(s.p);
  var c = iluminar(s, v.pos.xy, nevoa);
  //facho c = com_fachos(c, s, face_em(px, s.p), v.pos.xy, nevoa, 1.0 - sup.a);
  c += s.cor * (cor.a * cor.a * 8.0);
  return fim(com_neblina(c, s.p, nevoa, tela.g), v.pos.xy);
}

// Posição vista pela câmera: x para a direita, y para cima, z para a frente.
fn vista(uv: vec2f, z: f32) -> vec3f {
  return vec3f((uv.x * 2.0 - 1.0) * q.lente.x * z, (1.0 - uv.y * 2.0) * q.lente.y * z, z);
}
fn prof_em(p: vec2i) -> f32 {
  return linear(textureLoad(prof, clamp(p, vec2i(0), vec2i(q.tela.xy) - 1), 0));
}

// ---------- sombra de canto (GTAO) e raios de sol, em meia resolução ----------
const RAIO = 1.5;
// Até onde o horizonte sobe para um dos lados.
fn horizonte(px: vec2i, p: vec3f, v: vec3f, d: vec2f, raio: f32, desvio: f32) -> f32 {
  var h = -1.0;
  for (var k = 0; k < 4; k++) {
    let f = (f32(k) + desvio) * 0.25;
    let q2 = px + vec2i(round(d * max(f * f * raio, 1.0 + f32(k))));
    let a = vista((vec2f(q2) + 0.5) * q.tela.zw, prof_em(q2)) - p;
    let c = length(a);
    h = max(h, mix(-1.0, dot(a, v) / max(c, 1e-4), saturate(1.0 - c * c / (RAIO * RAIO))));
  }
  return h;
}
fn canto(px: vec2i, uv: vec2f, z: f32, ruido: f32) -> f32 {
  let p = vista(uv, z);
  // Normal pela menor diferença de cada lado: não vaza nas bordas dos objetos.
  let e = q.tela.zw;
  let l = vista(uv - vec2f(e.x, 0.0), prof_em(px - vec2i(1, 0)));
  let r = vista(uv + vec2f(e.x, 0.0), prof_em(px + vec2i(1, 0)));
  let t = vista(uv - vec2f(0.0, e.y), prof_em(px - vec2i(0, 1)));
  let b = vista(uv + vec2f(0.0, e.y), prof_em(px + vec2i(0, 1)));
  let dx = select(r - p, p - l, abs(l.z - z) < abs(r.z - z));
  let dy = select(b - p, p - t, abs(t.z - z) < abs(b.z - z));
  var n = normalize(cross(dx, dy));
  if (dot(n, p) > 0.0) { n = -n; }
  let v = -normalize(p);
  let raio = clamp(RAIO / (z * q.lente.y) * q.tela.y * 0.5, 4.0, 110.0);
  var vis = 0.0;
  for (var s = 0; s < 2; s++) {
    let phi = (f32(s) + ruido) * PI * 0.5;
    let d2 = vec2f(cos(phi), -sin(phi));
    let dv = vec3f(cos(phi), sin(phi), 0.0);
    let orto = dv - v * dot(dv, v);
    let eixo = normalize(cross(dv, v));
    let np = n - eixo * dot(n, eixo);
    let comp = max(length(np), 1e-4);
    let cosn = clamp(dot(np, v) / comp, 0.0, 1.0);
    let gama = sign(dot(orto, np)) * acos(cosn);
    let desvio = fract(ruido * 7.31 + f32(s) * 0.5);
    let h1 = gama + max(-acos(clamp(horizonte(px, p, v, -d2, raio, desvio), -1.0, 1.0)) - gama, -PI * 0.5);
    let h2 = gama + min(acos(clamp(horizonte(px, p, v, d2, raio, desvio), -1.0, 1.0)) - gama, PI * 0.5);
    let sg = sin(gama);
    vis += comp * 0.25 * ((-cos(2.0 * h1 - gama) + cosn + 2.0 * h1 * sg) + (-cos(2.0 * h2 - gama) + cosn + 2.0 * h2 * sg));
  }
  return saturate(vis * 0.5);
}

fn raios(uv: vec2f, d: f32, ruido: f32) -> f32 {
  if (q.halo.w <= 0.0) { return 0.0; }
  let dir = rumo(uv) * min(linear(d), 200.0);
  let fim_ = q.olho.xyz + dir;
  // Só a camada onde ficam as árvores interessa.
  let topo = q.centro.z + 13.0;
  let ini = q.olho.xyz + dir * saturate((topo - q.olho.y) / min(dir.y, -0.001));
  let ini2 = select(q.olho.xyz, ini, q.olho.y > topo && dir.y < 0.0);
  let seg = fim_ - ini2;
  let comp = min(length(seg), 46.0);
  // Três paradas bastam: o sorteio muda a cada quadro e a média do tempo completa o resto.
  let passo = normalize(seg) * comp / 3.0;
  var soma = 0.0;
  for (var k = 0; k < 3; k++) {
    let p = ini2 + passo * (f32(k) + ruido);
    let luz = sombra_curta(p);
    let b = p.xz - q.sol_dir.xz / max(q.sol_dir.y, 0.12) * p.y;
    let folha = smoothstep(0.42, 0.72, textureSampleLevel(tex_ruido, smp_rep, b * 0.031, 0.0).g);
    soma += luz * mix(0.25, 1.0, folha) * exp(-max(p.y - q.centro.z, 0.0) * 0.10);
  }
  // Só o que passa da média vira raio, e só olhando de lado: de cima seria um véu no quadro inteiro.
  let deita = 1.0 - smoothstep(0.38, 0.78, -normalize(dir).y);
  return smoothstep(0.28, 0.85, soma / 3.0) * saturate(comp / 26.0) * deita;
}

@fragment fn fs_canto(v: Tela) -> @location(0) vec4f {
  let px = vec2i(v.uv * q.tela.xy);
  let d = textureLoad(prof, px, 0);
  let ruido = grao(v.pos.xy);
  let uv = (vec2f(px) + 0.5) * q.tela.zw;
  var ao = 1.0;
  if (d < 1.0) { ao = canto(px, uv, linear(d), ruido); }
  let novo = vec2f(ao, raios(uv, d, fract(ruido * 3.7)));
  let ant = v.uv - textureLoad(t0, px, 0).rg;
  let velho = textureSampleLevel(tex_tela, smp_lim, ant, 0.0).rg;
  let vale = select(0.0, 1.0, all(ant > vec2f(0.0)) && all(ant < vec2f(1.0)) && q.vento.w > 1.0);
  return vec4f(mix(novo, velho, 0.86 * vale), 0.0, 1.0);
}

// ---------- suavização no tempo, com ganho de resolução ----------
fn achata(c: vec3f) -> vec3f { return c / (1.0 + max(c.r, max(c.g, c.b))); }
fn estica(c: vec3f) -> vec3f { return c / max(1.0 - max(c.r, max(c.g, c.b)), 0.004); }
fn ycc(c: vec3f) -> vec3f { return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), dot(c, vec3f(0.5, 0.0, -0.5)), dot(c, vec3f(-0.25, 0.5, -0.25))); }
fn rgb(c: vec3f) -> vec3f { return vec3f(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }

// História com filtro bicúbico em 5 leituras: não perde nitidez a cada quadro.
fn historia(uv: vec2f) -> vec4f {
  let p = uv * q.saida.xy;
  let c = floor(p - 0.5) + 0.5;
  let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2;
  let p0 = (c - 1.0) * q.saida.zw;
  let p3 = (c + 2.0) * q.saida.zw;
  let p12 = (c + w2 / w12) * q.saida.zw;
  var s = textureSampleLevel(t2, smp_lim, p12, 0.0) * w12.x * w12.y;
  var t = w12.x * w12.y;
  s += textureSampleLevel(t2, smp_lim, vec2f(p12.x, p0.y), 0.0) * w12.x * w0.y; t += w12.x * w0.y;
  s += textureSampleLevel(t2, smp_lim, vec2f(p0.x, p12.y), 0.0) * w0.x * w12.y; t += w0.x * w12.y;
  s += textureSampleLevel(t2, smp_lim, vec2f(p3.x, p12.y), 0.0) * w3.x * w12.y; t += w3.x * w12.y;
  s += textureSampleLevel(t2, smp_lim, vec2f(p12.x, p3.y), 0.0) * w12.x * w3.y; t += w12.x * w3.y;
  return vec4f(max(s.rgb / t, vec3f(0.0)), s.a / t);
}

struct Colhe { m1: vec3f, m2: vec3f, mn: vec3f, mx: vec3f, soma: vec3f, foco: f32, peso: f32, perto: f32, longe: f32, qual: vec2i }
fn colhe(ac: ptr<function, Colhe>, onde: vec2i, meio: vec2f) {
  let p = clamp(onde, vec2i(0), vec2i(q.tela.xy) - 1);
  let k = ycc(achata(textureLoad(t0, p, 0).rgb));
  let d = vec2f(p) + 0.5 - meio;
  let w = exp(-2.2 * dot(d, d));
  let z = textureLoad(prof, p, 0);
  (*ac).m1 += k;
  (*ac).m2 += k * k;
  (*ac).mn = min((*ac).mn, k);
  (*ac).mx = max((*ac).mx, k);
  (*ac).soma += k * w;
  (*ac).foco += borra(linear(z)) * w;
  (*ac).peso += w;
  (*ac).longe = max((*ac).longe, z);
  // O movimento vem do vizinho mais perto da câmera: a borda anda junto com o objeto.
  if (z < (*ac).perto) { (*ac).perto = z; (*ac).qual = p; }
}

@fragment fn fs_taa(v: Tela) -> @location(0) vec4f {
  let pi = v.uv * q.tela.xy;
  let c = vec2i(floor(pi));
  let lim = vec2i(q.tela.xy) - 1;
  // O tremor deste quadro, em pixels internos.
  let meu = pi + q.tremor.xy;
  var ac: Colhe;
  ac.mn = vec3f(1e6);
  ac.mx = vec3f(-1e6);
  ac.perto = 1.0;
  ac.qual = clamp(c, vec2i(0), lim);
  colhe(&ac, c, meu);
  colhe(&ac, c + vec2i(1, 0), meu);
  colhe(&ac, c - vec2i(1, 0), meu);
  colhe(&ac, c + vec2i(0, 1), meu);
  colhe(&ac, c - vec2i(0, 1), meu);
  var agora = ac.soma / max(ac.peso, 1e-4);
  var vel = textureLoad(t1, ac.qual, 0).rg;
  // A chama troca de forma antes de os quadros se juntarem: a borda se alisa com o que há em volta.
  let muda = vel.x > 4.0;
  let vidro = !muda && vel.y > 4.0;
  let cruz = ac.m1;
  if (muda || vidro) {
    colhe(&ac, c + vec2i(1, 1), meu);
    colhe(&ac, c + vec2i(-1, 1), meu);
    colhe(&ac, c + vec2i(1, -1), meu);
    colhe(&ac, c + vec2i(-1, -1), meu);
  }
  if (muda) {
    vel = vec2f(0.0);
    agora = (cruz * 2.0 + (ac.m1 - cruz)) / 14.0;
  }
  if (vidro) {
    // Obra vista por dentro: ela não anda, então o movimento é só o da câmera.
    let a = q.vp_ant * vec4f(no_mundo(meu, ac.perto), 1.0);
    vel = v.uv - (a.xy / a.w * vec2f(0.5, -0.5) + 0.5);
    agora = ac.m1 / 9.0;
  }
  let n = select(5.0, 9.0, muda || vidro);
  let media = ac.m1 / n;
  let desvio = sqrt(max(ac.m2 / n - media * media, vec3f(0.0)));
  let ant = v.uv - vel;
  let foco = ac.foco / max(ac.peso, 1e-4);
  if (any(ant < vec2f(0.0)) || any(ant > vec2f(1.0)) || q.vento.w < 1.0) {
    return vec4f(estica(rgb(agora)), foco);
  }
  let hv = historia(ant);
  var h = ycc(achata(hv.rgb));
  // Recorta a história para dentro do que este quadro mostra em volta do ponto.
  let caixa = desvio * select(1.6, 2.2, vidro) + 0.0015;
  let lo = max(ac.mn, media - caixa);
  let hi = min(ac.mx, media + caixa);
  let meio = (lo + hi) * 0.5;
  let raio = (hi - lo) * 0.5 + 1e-5;
  let dif = h - meio;
  let fora = max(abs(dif.x / raio.x), max(abs(dif.y / raio.y), abs(dif.z / raio.z)));
  if (fora > 1.0) { h = meio + dif / fora; }
  let anda = length(vel * q.saida.xy);
  // Amostra longe do ponto vale menos; em movimento a história pesa menos.
  let novo = select(clamp(0.035 + saturate(anda * 0.04) * 0.10, 0.03, 0.2) * clamp(ac.peso * 0.9, 0.35, 1.0), 0.45, muda);
  let s = mix(h, agora, novo);
  // No contorno o ponto salta entre a peça e o fundo a cada quadro, e o desfoque piscaria junto:
  // vale a média, dentro do que se vê em volta.
  return vec4f(estica(rgb(s)), mix(clamp(hv.a, borra(linear(ac.perto)), borra(linear(ac.longe))), foco, novo));
}

// ---------- foco de miniatura ----------
// Desfoque em pixels da saída; negativo = perto da câmera.
fn desfoque(z: f32) -> f32 {
  let x = (z - q.foco.x) / z * q.foco.z;
  return sign(x) * saturate(abs(x) - q.foco.y) * q.foco.w * q.saida.y / 1080.0;
}
// O mesmo, espremido em -1..1 para a média do contorno: a das profundidades daria tudo borrado com um fio de fundo no ponto.
fn borra(z: f32) -> f32 {
  let d = desfoque(z);
  return d / (1.0 + abs(d));
}
fn solta(k: f32) -> f32 { return k / (1.0 - min(abs(k), 0.98)); }
@fragment fn fs_meia(v: Tela) -> @location(0) vec4f {
  let p = vec2i(v.pos.xy) * 2;
  let lim = vec2i(q.saida.xy) - 1;
  var c = vec3f(0.0);
  var w = 0.0;
  var k = 0.0;
  for (var i = 0; i < 4; i++) {
    let a = textureLoad(t0, min(p + vec2i(i & 1, i >> 1u), lim), 0);
    let d = solta(a.a);
    // Ponto muito forte não vira confete.
    let q2 = (0.15 + abs(d)) / (1.0 + max(a.r, max(a.g, a.b)) * 0.4);
    c += a.rgb * q2;
    w += q2;
    k += d * 0.25;
  }
  return vec4f(c / w, k * 0.5);
}
@fragment fn fs_ladrilho(v: Tela) -> @location(0) vec4f {
  let p = vec2i(v.pos.xy) * 8;
  let lim = vec2i(textureDimensions(t0)) - 1;
  var m = 0.0;
  for (var i = 0; i < 16; i++) { m = max(m, abs(textureLoad(t0, min(p + vec2i(i & 3, i >> 2u) * 2 + 1, lim), 0).a)); }
  return vec4f(m);
}
// O maior desfoque em volta de cada ladrilho, resolvido uma vez e não em cada ponto.
@fragment fn fs_vizinho(v: Tela) -> @location(0) vec4f {
  let p = vec2i(v.pos.xy);
  let lim = vec2i(textureDimensions(t0)) - 1;
  var m = 0.0;
  for (var y = -2; y <= 2; y++) {
    for (var x = -2; x <= 2; x++) { m = max(m, textureLoad(t0, clamp(p + vec2i(x, y), vec2i(0), lim), 0).r); }
  }
  return vec4f(m);
}
@fragment fn fs_borrao(v: Tela) -> @location(0) vec4f {
  let tam = vec2f(textureDimensions(t0));
  let meu = textureLoad(t0, vec2i(v.pos.xy), 0);
  let raio = textureLoad(t1, vec2i(v.pos.xy) / 8, 0).r;
  if (raio < 0.4) { return vec4f(meu.rgb, 0.0); }
  let mc = abs(meu.a);
  var cor = meu.rgb;
  var total = 1.0;
  var perto = step(meu.a, -0.3);
  const N = 26;
  let a0 = grao(v.pos.xy) * 0.9;
  for (var i = 1; i <= N; i++) {
    let r = sqrt(f32(i) / f32(N)) * raio;
    let t = f32(i) * 2.39996323 + a0;
    let s = textureSampleLevel(t0, smp_lim, (v.pos.xy + vec2f(cos(t), sin(t)) * r) / tam, 0.0);
    var k = abs(s.a);
    // Quem está atrás só espalha sobre mim até o meu próprio desfoque.
    if (s.a > meu.a + 0.3) { k = min(k, mc * 1.6); }
    let m = smoothstep(r - 1.0, r + 0.6, k);
    cor += mix(cor / total, s.rgb, m);
    total += 1.0;
    perto += m * step(s.a, -0.3);
  }
  // Só o que está na frente do foco cobre o vizinho nítido.
  let a = saturate(perto / total * 2.2);
  return vec4f(cor / total, a);
}

// ---------- brilho estourado ----------
@fragment fn fs_desce(v: Tela) -> @location(0) vec4f {
  let e = 1.0 / vec2f(textureDimensions(t0));
  var c = textureSampleLevel(t0, smp_lim, v.uv, 0.0).rgb * 4.0;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(1.0, 1.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(-1.0, 1.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(1.0, -1.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(-1.0, -1.0), 0.0).rgb;
  return vec4f(c / 8.0, 1.0);
}
@fragment fn fs_sobe(v: Tela) -> @location(0) vec4f {
  let e = 0.75 / vec2f(textureDimensions(t0));
  var c = vec3f(0.0);
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(-2.0, 0.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(2.0, 0.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(0.0, -2.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(0.0, 2.0), 0.0).rgb;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(-1.0, 1.0), 0.0).rgb * 2.0;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(1.0, 1.0), 0.0).rgb * 2.0;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(-1.0, -1.0), 0.0).rgb * 2.0;
  c += textureSampleLevel(t0, smp_lim, v.uv + e * vec2f(1.0, -1.0), 0.0).rgb * 2.0;
  return vec4f(c / 12.0 * 0.55, 1.0);
}

// ---------- revelação ----------
// Curva AgX: luz forte perde cor devagar, como em filme.
fn agx(c: vec3f) -> vec3f {
  let m = mat3x3f(0.842479062253094, 0.0423282422610123, 0.0423756549057051, 0.0784335999999992, 0.878468636469772, 0.0784336, 0.0792237451477643, 0.0791661274605434, 0.879142973793104);
  let v = saturate((log2(max(m * c, vec3f(1e-10))) + 12.47393) / 16.5);
  let x2 = v * v;
  let x4 = x2 * x2;
  return 15.5 * x4 * x2 - 40.14 * x4 * v + 31.96 * x4 - 6.868 * x2 * v + 0.4298 * x2 + 0.1191 * v - 0.00232;
}
@fragment fn fs_final(v: Tela) -> @location(0) vec4f {
  let p = vec2i(v.pos.xy);
  let lim = vec2i(q.saida.xy) - 1;
  let m = textureLoad(t0, p, 0);
  var c = m.rgb;
  // Devolve o fio que a suavização tira.
  let viz = (textureLoad(t0, clamp(p + vec2i(1, 0), vec2i(0), lim), 0).rgb + textureLoad(t0, clamp(p - vec2i(1, 0), vec2i(0), lim), 0).rgb
    + textureLoad(t0, clamp(p + vec2i(0, 1), vec2i(0), lim), 0).rgb + textureLoad(t0, clamp(p - vec2i(0, 1), vec2i(0), lim), 0).rgb) * 0.25;
  c = max(c + clamp((c - viz) * 0.45, -c * 0.35, c * 0.35 + 0.02), vec3f(0.0));
  if (q.foco.w * q.saida.y / 1080.0 > 1.0) {
    let b = textureSampleLevel(t1, smp_lim, v.uv, 0.0);
    c = mix(c, b.rgb, max(b.a, smoothstep(1.0, 2.6, abs(solta(m.a)))));
  }
  c = mix(c, textureSampleLevel(t2, smp_lim, v.uv, 0.0).rgb, q.tom3.w);
  let d = (v.uv - 0.5) * vec2f(1.0, 0.86);
  c *= 1.0 - q.tom1.w * smoothstep(0.12, 0.62, dot(d, d) * 2.0);
  var g = agx(c * q.tom1.x);
  // Sombras e luzes puxam para cores diferentes, depois contraste e saturação.
  let l0 = dot(g, vec3f(0.2126, 0.7152, 0.0722));
  g += (q.tom2.rgb - 0.5) * q.tom2.w * (1.0 - smoothstep(0.0, 0.55, l0)) + (q.tom3.rgb - 0.5) * 0.10 * smoothstep(0.45, 1.0, l0);
  g = pow(max(g, vec3f(0.0)), vec3f(q.tom1.y));
  let l = dot(g, vec3f(0.2126, 0.7152, 0.0722));
  g = max(vec3f(l) + (g - l) * q.tom1.z, vec3f(0.0));
  let inv = mat3x3f(1.19687900512017, -0.0528968517574562, -0.0529716355144438, -0.0980208811401368, 1.15190312990417, -0.0980434501171241, -0.0990297440797205, -0.0989611768448433, 1.15107367264116);
  g = saturate(inv * g);
  // Grão de filme fino; também esconde degraus em céu e neblina.
  let gr = textureLoad(tex_ruido, (p + vec2i(vec2f(173.0, 91.0) * floor(q.olho.w * 12.0))) % vec2i(textureDimensions(tex_ruido)), 0).a - 0.5;
  g += gr * (0.022 * (1.0 - l * 0.6) + 0.004);
  return vec4f(g, 1.0);
}
