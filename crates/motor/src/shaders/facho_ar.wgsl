// O que os fachos tiram da tela inteira: a face de cada ponto e a luz que o ar espalha. Entra depois de pos.wgsl.

fn fundura(px: vec2i) -> f32 { return textureLoad(prof, clamp(px, vec2i(0), vec2i(q.tela.xy) - 1), 0); }
// De um ponto da tela ao vizinho, pelo lado em que a face continua reta: não vaza no contorno nem na quina.
fn vizinho(px: vec2i, p: vec3f, d: vec2i) -> vec3f {
  let z = fundura(px);
  let a = fundura(px + d);
  let b = fundura(px - d);
  if (abs(fundura(px + 2 * d) - 2.0 * a + z) < abs(fundura(px - 2 * d) - 2.0 * b + z)) { return no_mundo(vec2f(px + d) + 0.5, a) - p; }
  return p - no_mundo(vec2f(px - d) + 0.5, b);
}
// Normal da face que aparece neste ponto, sem o relevo da textura.
fn face_em(px: vec2i, p: vec3f) -> vec3f {
  let n = normalize(cross(vizinho(px, p, vec2i(0, 1)), vizinho(px, p, vec2i(1, 0))));
  return select(n, -n, dot(n, p - q.olho.xyz) > 0.0);
}

// Luz de um facho espalhada pelo ar ao longo do olhar, até a distância `ate`.
fn no_ar(i: u32, dir: vec3f, ate: f32, ruido: f32) -> vec3f {
  let d = fachos.lista[i].d;
  let alcance = fachos.lista[i].alcance;
  let co = fachos.lista[i].fora;
  let w = q.olho.xyz - fachos.lista[i].p;
  // Olhar que cruza o facho em esquadro: um nada de inclinação evita dividir por zero.
  let reto = dot(dir, d);
  let vd = select(reto, 1e-5, abs(reto) < 1e-5);
  let wd = dot(w, d);
  let vw = dot(dir, w);
  let ww = dot(w, w);
  // O trecho do olhar que cai dentro do alcance e do cone.
  let s2 = vw * vw - ww + alcance * alcance;
  if (s2 <= 0.0) { return vec3f(0.0); }
  var de = max(-vw - sqrt(s2), 0.0);
  var fim_ = min(-vw + sqrt(s2), ate);
  let w1 = no_cone(i, w);
  let dir1 = no_cone(i, dir);
  let vw1 = dot(dir1, w1);
  let a0 = vd * vd - co * co * dot(dir1, dir1);
  let a = select(a0, -1e-4, abs(a0) < 1e-4);
  let b = vd * wd - co * co * vw1;
  let del = b * b - a * (wd * wd - co * co * dot(w1, w1));
  let r = sqrt(max(del, 0.0)) / abs(a);
  let m = -b / a;
  if (a < 0.0) {
    // A reta atravessa o cone de lado. Na metade espelhada dele, atrás da lâmpada, não há luz.
    if (del <= 0.0 || wd + m * vd <= 0.0) { return vec3f(0.0); }
    de = max(de, m - r);
    fim_ = min(fim_, m + r);
  } else if (vd > 0.0) { de = max(de, m + r); } else { fim_ = min(fim_, m - r); }
  // Só da lente para a frente.
  let lente = (fachos.lista[i].recuo - wd) / vd;
  if (vd > 0.0) { de = max(de, lente); } else { fim_ = min(fim_, lente); }
  if (fim_ <= de) { return vec3f(0.0); }
  // As paradas se juntam perto da lâmpada, onde há mais luz: assim cada uma pesa o mesmo e quase não há chuvisco.
  let miolo = 0.0036 * alcance * alcance;
  let lado = sqrt(max(ww - vw * vw, 0.0) + miolo);
  let g0 = atan((de + vw) / lado);
  let g1 = atan((fim_ + vw) / lado);
  var soma = 0.0;
  for (var k = 0; k < 10; k++) {
    let t = lado * tan(mix(g0, g1, (f32(k) + ruido) * 0.1)) - vw;
    let p = q.olho.xyz + dir * t;
    let para = fachos.lista[i].p - p;
    let dist = max(length(para), 1e-4);
    let anda = max(dist - fachos.lista[i].recuo, 0.0);
    let x = anda / (alcance - fachos.lista[i].recuo);
    let some = saturate(1.0 - x * x * x * x);
    // O miolo do facho é mais forte que a beira: sem isto ele parece papel recortado.
    let eixo = -dot(para, d) / max(length(no_cone(i, para)), 1e-4);
    let cone = smoothstep(co, fachos.lista[i].cheia, eixo) * mix(0.45, 1.35, saturate((eixo - co) / max(1.0 - co, 1e-4)));
    // Contra a luz o ar brilha mais.
    let mu = dot(para, dir) / dist;
    let fase = 0.45 + 0.41 / pow(1.25 - mu, 1.5);
    let denso = exp(-max(p.y - q.centro.z, 0.0) / q.neblina2.z - q.neblina.w * (t + anda));
    // No ar a luz cai menos que com o quadrado da distância: visto de lado, o facho é sempre mais denso na lente, sem virar
    // uma bola ali nem morrer no meio do caminho.
    let cai = (dist * dist + miolo) / (dist * (dist + 0.12 * alcance));
    soma += cone * some * some * cai * fase * denso * saturate((ate - t) / (0.015 * alcance)) * passa_facho(i, p);
  }
  return fachos.lista[i].cor * (soma * 0.1 * (g1 - g0) / lado * alcance * alcance * 0.25 * q.neblina.w * fachos.lista[i].ar);
}
// Em meia resolução, com o olhar no meio de cada quatro pontos: assim todos ficam à mesma distância do que vão ler e
// a borda que gira não vira pente. a = profundidade, para a ampliação não vazar por cima de quem está na frente.
@fragment fn fs_ar(v: Tela) -> @location(0) vec4f {
  let px = vec2i(v.pos.xy) * 2;
  let z = linear(textureLoad(prof, px, 0));
  let reto = rumo(uv_firme(vec2f(px) + 1.0));
  let dir = normalize(reto);
  var ate = z * length(reto);
  // A água não escreve profundidade: o olhar para nela.
  let cai = fachos.agua - q.olho.y;
  if (cai * dir.y > 0.0) { ate = min(ate, cai / dir.y); }
  var c = vec3f(0.0);
  for (var i = 0u; i < fachos.n; i++) {
    if (fachos.lista[i].ar > 0.0) { c += no_ar(i, dir, ate, grao_ritmado(v.pos.xy)); }
  }
  return vec4f(c, z);
}
@fragment fn fs_ar_soma(v: Tela) -> @location(0) vec4f {
  let z = linear(textureLoad(prof, vec2i(v.pos.xy), 0));
  let g = max(v.pos.xy * 0.5 - 0.5, vec2f(0.0));
  let lim = vec2i(textureDimensions(t0)) - 1;
  var c = vec3f(0.0);
  var total = 0.0;
  for (var k = 0; k < 4; k++) {
    let d = vec2i(k & 1, k >> 1u);
    let a = textureLoad(t0, min(vec2i(g) + d, lim), 0);
    let l = mix(1.0 - fract(g), fract(g), vec2f(d));
    let w = (l.x * l.y + 0.01) / (0.02 + abs(a.a - z) / z);
    c += a.rgb * w;
    total += w;
  }
  return vec4f(c / total, 0.0);
}
