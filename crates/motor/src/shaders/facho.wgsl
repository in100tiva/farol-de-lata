// Fachos: luz em cone, com sombra. Só entra na conta quando a cena tem facho ou `Clima::cor_no_escuro` abaixo de 1:
// aí a luz, a água e as partículas são desenhadas por uma segunda versão, feita da parte comum, deste arquivo e do
// arquivo delas com as linhas que começam por `//facho` valendo. Na primeira versão essas linhas são só comentário.
struct Facho {
  p: vec3f,       // o vértice do cone, atrás da lente: as distâncias contam dele, menos a que gasta a luz
  alcance: f32,
  d: vec3f,       // para onde aponta
  fora: f32,      // cosseno do ângulo em que a luz acaba
  cor: vec3f, ar: f32,
  cheia: f32,     // cosseno do ângulo até onde ela é inteira
  mapa: f32,      // em que mapa está a sombra; -1 = não faz
  perto: f32,     // o que está mais perto que isto não faz sombra
  recuo: f32,     // do vértice à lente: antes dela não há luz
  cima: vec3f,    // o lado de cima dele
  achata: f32,    // por quanto se multiplica a altura para a lâmina virar um cone redondo; 1 = já é
  vp: mat4x4f,
}
struct Fachos {
  n: u32,
  escuro: f32,    // `Clima::cor_no_escuro`
  costume: f32,   // quanto o olho se acostumou com o facho mais forte, 0..1
  agua: f32,      // altura em que a água para o olhar; sem água, lá embaixo
  lista: array<Facho, 8>,
}
@group(3) @binding(0) var<uniform> fachos: Fachos;
@group(3) @binding(1) var tex_facho: texture_depth_2d_array;
const MAPA = 1024.0;

fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
// Quanto da cor fica com esta quantidade de luz. Sobe sem degrau: a beira do facho não ganha emenda.
fn cor_com(luz: f32) -> f32 { return mix(fachos.escuro, 1.0, 1.0 - exp(-6.0 * luz)); }
fn apagar(c: vec3f, fica: f32) -> vec3f { return mix(vec3f(lum(c)), c, fica); }

// A mesma seta com a lâmina virada cone redondo: os ângulos se medem nela.
fn no_cone(i: u32, v: vec3f) -> vec3f { return v + fachos.lista[i].cima * (dot(v, fachos.lista[i].cima) * (fachos.lista[i].achata - 1.0)); }
// Força da luz num ponto, sem contar quem tapa. `para` vai do ponto ao vértice e mede `d`. A neblina come um pouco.
fn forca_facho(i: u32, para: vec3f, d: f32) -> f32 {
  let anda = d - fachos.lista[i].recuo;   // da lente, e não do vértice, que pode estar longe atrás dela
  let x = anda / (fachos.lista[i].alcance - fachos.lista[i].recuo);
  let some = saturate(1.0 - x * x * x * x);
  let eixo = -dot(para, fachos.lista[i].d);
  if (some <= 0.0 || eixo <= fachos.lista[i].recuo) { return 0.0; }
  return smoothstep(fachos.lista[i].fora, fachos.lista[i].cheia, eixo / length(no_cone(i, para))) * some * some / (1.0 + 4.0 * x * x) * exp(-q.neblina.w * anda);
}

// ---------- sombra ----------

// Sombra de borda dura, para o que é miúdo: gota, poeira, ar.
fn passa_facho(i: u32, p: vec3f) -> f32 {
  let m = fachos.lista[i].mapa;
  if (m < 0.0) { return 1.0; }
  let c = fachos.lista[i].vp * vec4f(p, 1.0);
  return textureSampleCompareLevel(tex_facho, smp_cmp, c.xy / c.w * vec2f(0.5, -0.5) + 0.5, i32(m), min(c.z / c.w, 1.0));
}
// Encurta o passo `d` no mapa para que o plano `g` da face não suba nem desça mais que `lim`.
fn no_plano(d: vec2f, g: vec2f, lim: f32) -> vec2f {
  let k = dot(g, d);
  return d - g * ((k - clamp(k, -lim, lim)) / max(dot(g, g), 1e-12));
}
// Nítida onde a coisa encosta, mole longe dela. `n` é a face de verdade, sem o relevo da textura; `folga`, o mínimo que
// o ponto se afasta dela antes de procurar quem o tapa.
fn sombra_facho(i: u32, onde: vec3f, n: vec3f, folga: f32, px: vec2f) -> f32 {
  let m = fachos.lista[i].mapa;
  if (m < 0.0) { return 1.0; }
  let camada = i32(m);
  // Meio lado do mapa a 1 u do vértice, na largura e na altura: a tangente do ângulo em que a luz acaba.
  let co = fachos.lista[i].fora;
  let tg = sqrt(1.0 - co * co) / co / vec2f(1.0, fachos.lista[i].achata);
  let alcance = fachos.lista[i].alcance;
  let perto = fachos.lista[i].perto;
  let lamp = fachos.lista[i].p;
  // Um ponto do mapa, em u, a esta distância.
  let ponto = 2.0 * max(tg.x, tg.y) / MAPA * dot(onde - lamp, fachos.lista[i].d);
  // Um ponto pela leitura, um e meio pela peça simplificada que desenhou o mapa e um pixel da tela pela que aparece, que
  // é outra. Sem isso a peça mancha a si mesma onde as duas versões se cruzam.
  let p = onde + n * max(2.5 * ponto + distance(onde, q.olho.xyz) * q.lente.y * 2.0 * q.tela.w, folga);
  let c = fachos.lista[i].vp * vec4f(p, 1.0);
  if (c.w <= perto) { return 1.0; }
  let uv = c.xy / c.w * vec2f(0.5, -0.5) + 0.5;
  // No mapa a profundidade é z = A - B / w, e numa face plana 1 / w muda por igual para cada lado: `g` é quanto.
  // Cada ponto procurado se compara com a face ali, e não aqui; sem isto o chão faria sombra nele mesmo.
  let b = 1.0 / (1.0 / perto - 1.0 / alcance);
  let g = (fachos.lista[i].vp * vec4f(n, 0.0)).xy * vec2f(-2.0, 2.0) * tg * tg * b / min(dot(n, p - lamp), -0.02 * c.w);
  let z = c.z / c.w - 0.5 * ponto * b / (c.w * c.w);
  // Estendido além de 15 cm na direção da luz, o plano passaria pela frente de quem tapa, e a luz vazaria num risco.
  let lim = 0.15 * b / (c.w * c.w);
  // Meio tamanho da lâmpada: um centésimo do alcance.
  let lampada = 0.01 * alcance / (2.0 * tg);
  let busca = clamp(lampada * 3.0 / c.w, vec2f(2.0 / MAPA), vec2f(0.05));
  let a = grao(px) * TAU;
  var o = vec2f(cos(a), sin(a));
  let volta = vec2f(-0.7373689, 0.6754903);
  var tapa = vec2f(0.0);
  for (var k = 0; k < 8; k++) {
    let i = clamp(floor((uv + no_plano(o * sqrt(f32(k) / 8.0) * busca, g, lim)) * MAPA), vec2f(0.0), vec2f(MAPA - 1.0));
    let t = textureLoad(tex_facho, vec2i(i), camada, 0);
    tapa += select(vec2f(0.0), vec2f(t, 1.0), t < min(z + dot(g, (i + 0.5) / MAPA - uv), 1.0));
    o = gira(o, volta);
  }
  // Ninguém tapa, ou todos tapam: não há borda para alisar.
  if (tapa.y < 0.5) { return 1.0; }
  if (tapa.y > 7.5) { return 0.0; }
  let raio = clamp(lampada * (z - tapa.x / tapa.y) / b, vec2f(1.0 / MAPA), busca);
  var luz = 0.0;
  for (var k = 0; k < 12; k++) {
    let d = no_plano(o * sqrt((f32(k) + 0.5) / 12.0) * raio, g, lim);
    luz += textureSampleCompareLevel(tex_facho, smp_cmp, uv + d, camada, min(z + dot(g, d), 1.0));
    o = gira(o, volta);
  }
  return luz / 12.0;
}

// ---------- superfície ----------

// Quanta luz de lâmpada chega a um ponto.
fn luz_das_lampadas(p: vec3f, n: vec3f) -> f32 {
  let c = vec2i(floor(p.xz / q.grade.z) - q.grade.xy);
  if (any(c < vec2i(0)) || any(c >= vec2i(48))) { return 0.0; }
  let cel = grade_luz[u32(c.y * 48 + c.x)];
  var soma = 0.0;
  for (var i = 0u; i < 8u; i++) {
    let id = (cel[i >> 2u] >> ((i & 3u) * 8u)) & 255u;
    if (id == 255u) { break; }
    let d = luzes[id].p - p;
    let d2 = dot(d, d);
    let k = saturate(1.0 - d2 / (luzes[id].raio * luzes[id].raio));
    soma += lum(luzes[id].cor) * k * k / (0.35 + d2) * saturate((dot(n, d) / sqrt(d2 + 1e-4) + 0.25) / 1.25);
  }
  return soma;
}
// Soma os fachos à luz `c` de um ponto da tela e tira a cor do que ficou no escuro. `face` é a normal sem o relevo;
// `viva`, quanto o corpo guarda a cor dele.
fn com_fachos(c: vec3f, s: Sup, face: vec3f, px: vec2f, nevoa: f32, viva: f32) -> vec3f {
  let v = normalize(q.olho.xyz - s.p);
  let f0 = mix(vec3f(0.04), s.cor, s.metal);
  let espelho = 1.0 - 0.88 * smoothstep(0.50, 0.85, s.rug);
  let abre = 0.12 + 0.25 * s.penugem + 0.12 * s.trans;
  // Quase opaco, como barro e feltro, conta como opaco. O 0,05 deles chega aqui como 0,051.
  let fina = s.trans * smoothstep(0.055, 0.10, s.trans);
  // Relevo de chão menor que um ponto da tela, aceso de raspão, piscaria: ali vale o chão liso.
  let ponto = distance(s.p, q.olho.xyz) * q.lente.y * 2.0 * q.tela.w / max(dot(face, v), 0.05);
  let liso = select(smoothstep(0.012, 0.06, ponto) * smoothstep(0.90, 0.97, face.y), 0.0, fina > 0.0);
  var espalha = vec3f(0.0);
  var reflete = vec3f(0.0);
  for (var i = 0u; i < fachos.n; i++) {
    let para = fachos.lista[i].p - s.p;
    let d = length(para);
    let forca = forca_facho(i, para, d);
    if (forca <= 0.0 || nevoa > 0.98) { continue; }
    let l = para / d;
    let nf = dot(face, l);
    let n = normalize(mix(s.n, face, liso * (1.0 - smoothstep(0.1, 0.4, nf))));
    let nl = dot(n, l);
    let dif = saturate((nl + abre) / (1.0 + abre));
    let e = fachos.lista[i].cor * forca;
    // Folha, vela e orelha tapam a si mesmas. De costas ou de raspão para a lâmpada, vale também a luz que chega 5 cm para
    // lá da face: coisa mais grossa que isso continua escura.
    var la = 0.0;
    if (fina > 0.0 && nf < 0.3) { la = sombra_facho(i, s.p, -face, 0.05, px) * (1.0 - smoothstep(0.1, 0.3, nf)); }
    var ca = la;
    if (dif > 0.0 && la < 1.0) { ca = max(la, sombra_facho(i, s.p, face, 0.0, px)); }
    espalha += e * (ca * dif + la * fina * saturate(-nl));
    reflete += e * ca * brilho_ggx(n, v, l, max(s.rug, 0.2), f0);
  }
  let r = c + (espalha * s.cor * (1.0 - s.metal) + reflete * espelho) * mix(s.ao, 1.0, 0.5);
  if (fachos.escuro >= 1.0) { return r; }
  return apagar(r, max(cor_com(lum(espalha) + luz_das_lampadas(s.p, s.n)), viva));
}

// ---------- água e partículas ----------

struct NaAgua { espalha: vec3f, reflete: vec3f }
// O clarão, que mostra a onda (`lisa`) e a espuma, e o rastro, que a crista quebra (`n`) e só se vê contra a luz.
fn fachos_na_agua(p: vec3f, n: vec3f, lisa: vec3f, v: vec3f, rug: f32, px: vec2f) -> NaAgua {
  var r: NaAgua;
  for (var i = 0u; i < fachos.n; i++) {
    let para = fachos.lista[i].p - p;
    let d = length(para);
    let forca = forca_facho(i, para, d);
    if (forca <= 0.0) { continue; }
    let l = para / d;
    let e = fachos.lista[i].cor * forca * sombra_facho(i, p, vec3f(0.0, 1.0, 0.0), 0.0, px);
    let bate = saturate(dot(lisa, l) * 1.7);
    r.espalha += e * (0.15 + 0.85 * bate * bate);   // a ruga miúda leva um pouco de luz para trás da onda
    r.reflete += e * brilho_ggx(n, v, l, rug, vec3f(0.04));
  }
  return r;
}
// Se o reflexo que sai de `p` para `r` passa pela luz de algum facho antes dos 13 u que a água espelha. A folga é a do cone
// em que `espelho_solto` olha.
fn cruza_facho(p: vec3f, r: vec3f) -> bool {
  for (var i = 0u; i < fachos.n; i++) {
    let d = fachos.lista[i].d;
    let w = p - fachos.lista[i].p;
    // Os dois pontos mais próximos entre o raio e o eixo.
    let b = dot(r, d);
    let s = clamp((b * dot(w, d) - dot(w, r)) / max(1.0 - b * b, 1e-4), 0.0, 13.0);
    let e = clamp(dot(w + r * s, d), 0.0, fachos.lista[i].alcance);
    let co = fachos.lista[i].fora;
    if (distance(w + r * s, d * e) < e * sqrt(1.0 - co * co) / co / min(fachos.lista[i].achata, 1.0) + 1.0 + 0.25 * s) { return true; }
  }
  return false;
}
// O que os fachos põem numa gota, num grão de poeira ou na fumaça: mais ainda contra a luz.
fn na_gota(p: vec3f) -> vec3f {
  let v = normalize(p - q.olho.xyz);
  var e = vec3f(0.0);
  for (var i = 0u; i < fachos.n; i++) {
    let para = fachos.lista[i].p - p;
    let d = length(para);
    let forca = forca_facho(i, para, d);
    if (forca > 0.0) { e += fachos.lista[i].cor * forca * passa_facho(i, p) * (0.3 + 1.1 * pow(saturate(dot(v, para) / d), 6.0)); }
  }
  return e;
}
// Dentro do facho elas brilham e fora dele quase somem. `sem` é a luz delas antes das lâmpadas.
fn no_facho(c: vec3f, sem: vec3f, cor: vec3f, p: vec3f, a: ptr<function, f32>) -> vec3f {
  let e = na_gota(p);
  let k = 1.0 / max(lum(cor), 0.01);
  let x = lum(c) * k + lum(e);
  *a *= 1.0 - 0.92 * fachos.costume * exp(-2.0 * x * x);
  return apagar(c + cor * e, cor_com(max(lum(c - sem), 0.0) * k + lum(e)));
}
