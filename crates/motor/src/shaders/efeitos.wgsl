// O que é transparente: água, marcas no chão e partículas. Tudo depois dos sólidos.

// ---------- água ----------
// Com correnteza é riacho de maquete: resina escura e lisa que espelha a cena, com veios que descem.
// Parada é mar ou lago: ondas, espuma na praia e o céu no espelho.
@group(2) @binding(0) var antes: texture_2d<f32>;      // a imagem do quadro anterior
@group(2) @binding(3) var prof: texture_depth_2d;      // o que há atrás da água

struct Agua {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  // Direção da correnteza, u já andados, u de lado a partir do eixo. Na água parada: 0, 0, quanto do mar
  // aberto chega aqui e a altura da onda.
  @location(1) corre: vec4f,
}
// Soma das ondas: para onde o mar se inclina, em x e z, e a altura. Onda curta demais para `malha`, a distância
// entre dois pontos, some: senão vira chuvisco. A mesma conta está em `agua.rs`.
fn ondas(p: vec2f, malha: f32) -> vec3f {
  var s = vec3f(0.0);
  for (var i = 0; i < 5; i++) {
    let o = q.ondas[i];
    let f = dot(o.xy, p) + o.z;
    let e = exp(sin(f) - 1.0);
    s += o.w * (1.0 - smoothstep(0.7, 2.0, length(o.xy) * malha)) * vec3f(o.xy * e * cos(f), e - 0.4658);
  }
  return s;
}
@vertex fn vs_agua(@location(0) p: vec3f, @location(1) corre: vec4f) -> Agua {
  if (any(corre.xy != vec2f(0.0))) { return Agua(q.vp * vec4f(p, 1.0), p, corre); }
  // O lençol do mar anda com o olho; o de um lago fica onde está.
  var s = p + vec3f(q.olho.x, 0.0, q.olho.z) * corre.w;
  // No raso a onda perde a força.
  let forca = select(mix(0.12, 1.0, saturate((s.y - altura(s.xz)) / (q.agua_funda.w * 1.6 + 0.3))), 1.0, q.anda.w > 0.0);
  let h = ondas(s.xz, distance(s.xz, q.olho.xz) * 0.046 + 0.15).z * forca;
  s.y += h;
  return Agua(q.vp * vec4f(s, 1.0), s, vec4f(0.0, 0.0, forca, h));
}
// Desenho esticado que desce o riacho, mais depressa no meio. Duas fases se revezam: assim a
// diferença de velocidade não estica o desenho sem fim.
fn veio(sw: vec2f, esc: vec2f) -> vec4f {
  let anda = 4.4 * exp(-sw.y * sw.y * 0.35) + 0.5;
  let a = fract(q.olho.w * 0.22);
  let b = fract(q.olho.w * 0.22 + 0.5);
  let na = textureSampleLevel(tex_ruido, smp_rep, vec2f(sw.x - anda * a, sw.y) * esc, 0.0);
  let nb = textureSampleLevel(tex_ruido, smp_rep, vec2f(sw.x - anda * b, sw.y) * esc + 0.41, 0.0);
  return mix(na, nb, abs(a * 2.0 - 1.0));
}
fn inclina(sw: vec2f, esc: vec2f, h: f32) -> vec2f {
  let e = 0.06;
  return vec2f(veio(sw + vec2f(e, 0.0), esc).r - h, veio(sw + vec2f(0.0, e), esc).r - h) / e;
}
fn longe_em(uv: vec2f) -> f32 {
  let d = textureLoad(prof, vec2i(uv * q.tela.xy), 0);
  return q.lente.z * q.lente.w / (q.lente.w - d * (q.lente.w - q.lente.z));
}
// Anda na direção do reflexo até passar por trás de algo que está na tela. `a` = quanto vale.
fn espelho(p: vec3f, r: vec3f, ruido: f32) -> vec4f {
  var t = 0.14 * (1.0 + ruido * 0.35);
  var de = 0.0;
  for (var k = 0; k < 16; k++) {
    let c = q.vp * vec4f(p + r * t, 1.0);
    let uv = c.xy / c.w * vec2f(0.5, -0.5) + 0.5;
    if (c.w <= 0.0 || any(uv <= vec2f(0.0)) || any(uv >= vec2f(1.0))) { break; }
    let atras = c.w - longe_em(uv);
    //facho vazio = vazio && atras < -0.5 * q.lente.w;
    if (atras > 0.0 && atras < 0.30 + t * 0.35) {
      var ate = t;
      for (var j = 0; j < 4; j++) {
        let m = (de + ate) * 0.5;
        let c2 = q.vp * vec4f(p + r * m, 1.0);
        if (c2.w > longe_em(c2.xy / c2.w * vec2f(0.5, -0.5) + 0.5)) { ate = m; } else { de = m; }
      }
      var firme = 1.0;
      //facho let c3 = q.vp * vec4f(p + r * ate, 1.0);
      //facho firme = 1.0 - smoothstep(0.1, 0.5, c3.w - longe_em(c3.xy / c3.w * vec2f(0.5, -0.5) + 0.5));   // passou por trás, sem bater
      let e = q.vp_ant * vec4f(p + r * ate, 1.0);
      let u = e.xy / e.w * vec2f(0.5, -0.5) + 0.5;
      let beira = min(min(u.x, u.y), min(1.0 - u.x, 1.0 - u.y));
      return vec4f(textureSampleLevel(antes, smp_lim, u, 0.0).rgb, smoothstep(0.0, 0.08, beira) * step(1.0, q.vento.w) * (1.0 - smoothstep(4.0, 13.0, ate)) * firme);
    }
    de = t;
    t *= 1.36;
  }
  return vec4f(0.0);
}
//facho // Coisa acesa no meio do escuro mostra cada falha do reflexo. Aqui ele é a média de três olhares num cone de `abre`: é o que
//facho // faz a ruga menor que um ponto da tela. Se o primeiro só vê fundo vazio, os outros não achariam nada.
//facho var<private> vazio: bool;
//facho fn espelho_solto(p: vec3f, vista: vec3f, n: vec3f, abre: f32, ruido: f32) -> vec4f {
//facho   var s = vec4f(0.0);
//facho   vazio = true;
//facho   for (var k = 0; k < 3; k++) {
//facho     let a = 2.4 * f32(k) + TAU * ruido;
//facho     let r = reflect(-vista, normalize(n + vec3f(cos(a), 0.0, sin(a)) * abre * sqrt((f32(k) + 0.5) / 3.0)));
//facho     let e = espelho(p, normalize(vec3f(r.x, max(r.y, 0.02), r.z)), fract(ruido + 0.33 * f32(k)));
//facho     if (vazio) { break; }
//facho     s += vec4f(e.rgb, 1.0) * e.a;
//facho   }
//facho   return vec4f(s.rgb / max(s.a, 1e-4), s.a / 3.0);
//facho }
// O reflexo que chega de `r`. `n` é a onda, e `abre`, quanto a ruga que ela não mostra o espalha.
fn reflexo(p: vec3f, r: vec3f, vista: vec3f, n: vec3f, abre: f32, ruido: f32) -> vec4f {
  //facho if (cruza_facho(p, r)) { return espelho_solto(p, vista, n, abre, ruido); }
  return espelho(p, r, ruido);
}
// Inclinação do ruído em volta de um ponto da textura.
fn rugas(uv: vec2f, mip: f32) -> vec2f {
  let e = exp2(mip) / 512.0;
  let h = textureSampleLevel(tex_ruido, smp_rep, uv, mip).r;
  return vec2f(textureSampleLevel(tex_ruido, smp_rep, uv + vec2f(e, 0.0), mip).r - h, textureSampleLevel(tex_ruido, smp_rep, uv + vec2f(0.0, e), mip).r - h) / e;
}
// Água acesa só com claro e escuro parece terra. O que a faz água são os fios de luz entre as rugas: compridos no rumo da
// crista, eles andam, se juntam e se partem.
fn trama(l: vec2f, corre: vec2f, m: f32, largo: f32) -> f32 {
  let a = textureSampleLevel(tex_ruido, smp_rep, l * vec2f(0.085, 0.032) - corre, m).r;
  let b = textureSampleLevel(tex_ruido, smp_rep, l * vec2f(0.078, 0.036) + corre * 0.7 + 0.37, m).r;
  return 1.0 - smoothstep(0.0, largo, abs(a - b));
}
fn fios(p: vec2f, ponto: f32, mip: f32, luz: vec3f) -> f32 {
  if (dot(luz, vec3f(1.0)) < 0.01) { return 0.0; }
  let r = normalize(q.ondas[0].xy + vec2f(1e-5, 0.0));
  let l = vec2f(dot(p, r), dot(p, vec2f(-r.y, r.x)));
  let t = q.olho.w * vec2f(0.020, -0.005);
  // A trama miúda some onde ficaria menor que um ponto da tela.
  let perto = 1.0 - smoothstep(0.05, 0.12, ponto);
  return max(trama(l, t, max(mip + 0.5, 2.5), 0.034 + 0.25 * ponto), 0.45 * perto * trama(l.yx * vec2f(1.0, -1.0) * vec2f(1.0, 2.3), t.yx * 1.6, max(mip + 1.0, 2.5), 0.045 + 0.5 * ponto));
}
fn mar(v: Agua) -> vec4f {
  let vista = normalize(q.olho.xyz - v.p);
  let d = distance(q.olho.xyz, v.p);
  let t = q.olho.w;
  let alto = q.agua_funda.w;
  let grosso = longe_em(v.pos.xy * q.tela.zw) - 1.0 / v.pos.w;
  let fina = grosso * vista.y;
  // Quanto do mar cabe num ponto da tela: o que for menor que isso já não é onda, é aspereza.
  let ponto = d * q.lente.y * 2.0 * q.tela.w / max(vista.y, 0.06);
  let o = ondas(v.p.xz, ponto * 0.4) * v.corre.z;
  let mip = log2(max(ponto * 0.07 * 512.0, 1.0));
  let rug = rugas(v.p.xz * 0.070 + t * vec2f(0.011, 0.007), mip) + rugas(v.p.zx * 0.19 + t * vec2f(-0.017, 0.013), mip + 1.4) * 1.3;
  let miuda = vec3f(rug.x, 0.0, rug.y) * 0.030 * (0.6 + 0.5 * saturate(alto));
  let n = normalize(vec3f(-o.x, 1.0, -o.y) - miuda);
  let sol = sombra_sol(v.p, vec3f(0.0, 1.0, 0.0), v.pos.xy) * folhagem(v.p);
  let claro = q.sol_cor.rgb * sol * 0.28 + q.ceu.rgb;
  let turvo = 1.0 - exp(-grosso * 1.1);
  var corpo = mix(q.agua_rasa.rgb, q.agua_funda.rgb, 1.0 - exp(-max(fina, 0.0) * 0.55)) * claro;
  // A crista é fina: contra o sol, a luz passa por dentro dela.
  corpo += q.agua_rasa.rgb * q.sol_cor.rgb * sol * saturate(v.corre.w / (alto + 0.05) + 0.15) * pow(saturate(dot(-vista, q.sol_dir.xyz) * 0.5 + 0.5), 4.0) * 0.5;
  // Quanto espelha, onde o sol e a lua brilham e o clarão do facho saem da onda grande com só um pouco da miúda: com ela toda o mar
  // fica malhado de branco, o rastro da lua vira chuvisco e a água acesa parece terra.
  let lisa = normalize(vec3f(-o.x, 1.0, -o.y) - miuda * 0.35);
  //facho let fa = fachos_na_agua(v.p, n, lisa, vista, mix(0.16, 0.42, saturate(ponto * 1.5)), v.pos.xy);
  //facho corpo = apagar(corpo, cor_com(lum(fa.espalha) + luz_das_lampadas(v.p, n))) + (q.agua_rasa.rgb * 0.05 + 0.0045) * fa.espalha + 0.034 * fios(v.p.xz, ponto, mip, fa.espalha) * fa.espalha;
  var r = reflect(-vista, n);
  r = normalize(vec3f(r.x, max(r.y, 0.02), r.z));
  let nv = saturate(dot(lisa, vista));
  let fres = (0.02 + 0.98 * pow(1.0 - nv, 5.0)) * smoothstep(0.0, 0.10, fina) * mix(1.0, 0.72, saturate(ponto));
  var fora = cor_ceu(r, 0.0);
  // Quem olha do alto está longe de tudo: o corte anda com a distância do que a câmera olha.
  if (d < max(70.0, q.tremor.z * 2.0)) {
    let e = reflexo(v.p, r, vista, vec3f(-o.x, 1.0, -o.y) - miuda * 0.5, 0.12, grao(v.pos.xy));
    fora = mix(fora, e.rgb, e.a);
  }
  var c = mix(corpo * turvo, fora, fres);
  c += q.sol_cor.rgb * sol * brilho_ggx(lisa, vista, q.sol_dir.xyz, mix(0.18, 0.42, saturate(ponto * 1.5)), vec3f(0.04));
  var s: Sup;
  s.p = v.p; s.n = n; s.cor = vec3f(0.02); s.rug = 0.24; s.ao = 1.0;
  c += luzes_perto(s, vista, vec3f(0.05)) * 1.6;
  //facho c += fa.reflete;
  // Espuma: fios que vêm morrer na praia, renda onde a água encosta em algo e a crista que quebra em mar alto.
  let bolha = textureSampleLevel(tex_ruido, smp_rep, v.p.xz * 0.45 + o.xy * 0.2 + t * vec2f(0.012, -0.009), max(mip + 2.0, 0.0)).r;
  let larga = textureSampleLevel(tex_ruido, smp_rep, v.p.zx * 0.06 - t * 0.006, max(mip - 1.0, 0.0)).r;
  let raso = fina + (larga - 0.5) * 0.9;
  let fio = smoothstep(0.55, 0.97, fract(raso * 1.25 + t * 0.14)) * (1.0 - smoothstep(0.25, 1.25, raso)) * step(0.0, raso);
  let encosta = 1.0 - smoothstep(0.03, 0.15, fina + (bolha - 0.5) * 0.12);
  let quebra = smoothstep(0.5, 1.3, alto) * smoothstep(0.26, 0.55, v.corre.w / (alto + 0.01) + (larga - 0.5) * 0.35);
  let neb = quanto_neblina(v.p, d);
  let espuma = saturate(max(encosta, max(fio, quebra))) * smoothstep(0.38, 0.62, bolha + 0.25 * max(encosta, quebra)) * 0.85 * (1.0 - neb) * smoothstep(0.0, 0.02, fina);
  c = mix(c, vec3f(0.62, 0.66, 0.66) * (q.sol_cor.rgb * sol * 0.30 + q.ceu.rgb * 0.9), espuma);
  //facho c += vec3f(0.62, 0.66, 0.66) * fa.espalha * (0.30 * espuma + 0.10 * smoothstep(0.55, 0.75, bolha) * smoothstep(0.55, 0.9, larga + v.corre.w * 0.8));
  let a = 1.0 - (1.0 - turvo) * (1.0 - fres) * (1.0 - espuma);
  c = mix(c, cor_neblina(-vista) * a, neb) + q.halo.rgb * da_tela(v.pos.xy).g * q.halo.w * a;
  return vec4f(c, a);
}
@fragment fn fs_agua(v: Agua) -> @location(0) vec4f {
  if (all(v.corre.xy == vec2f(0.0))) { return mar(v); }
  let vista = normalize(q.olho.xyz - v.p);
  let d = distance(q.olho.xyz, v.p);
  // Quanta água há entre a superfície e o que aparece atrás, no olhar e a prumo.
  let grosso = longe_em(v.pos.xy * q.tela.zw) - 1.0 / v.pos.w;
  let fina = grosso * vista.y;
  let sw = v.corre.zw;
  let longo = veio(sw, vec2f(0.040, 0.17));
  let curto = veio(sw + 7.0, vec2f(0.15, 0.40));
  // De longe a onda miúda é menor que um pixel: some antes de virar chuvisco.
  let miudo = saturate(1.35 - d * 0.022);
  let m = inclina(sw, vec2f(0.040, 0.17), longo.r) * 0.20 + inclina(sw + 7.0, vec2f(0.15, 0.40), curto.r) * 0.085 * miudo;
  let n = normalize(vec3f(-v.corre.x, 0.0, -v.corre.y) * m.x + vec3f(v.corre.y, 0.0, -v.corre.x) * m.y + vec3f(0.0, 1.0, 0.0));
  let sol = sombra_sol(v.p, vec3f(0.0, 1.0, 0.0), v.pos.xy);
  let luz = sol * folhagem(v.p);
  // A luz das folhas fica só no brilho: dentro da água ela viraria disco de vitória-régia.
  let claro = q.sol_cor.rgb * sol * 0.28 + q.ceu.rgb;
  let turvo = 1.0 - exp(-grosso * 1.5);
  var corpo = mix(q.agua_rasa.rgb, q.agua_funda.rgb, smoothstep(0.0, 0.42, fina)) * claro;
  //facho let fa = fachos_na_agua(v.p, n, n, vista, 0.14, v.pos.xy);
  //facho corpo = apagar(corpo, cor_com(lum(fa.espalha) + luz_das_lampadas(v.p, n))) + (q.agua_rasa.rgb * 0.3 + 0.03) * fa.espalha;
  // Reflexo: a própria cena, e onde ela não alcança, a copa das árvores com a neblina nas frestas.
  var r = reflect(-vista, n);
  r = normalize(vec3f(r.x, max(r.y, 0.03), r.z));
  // Lida já borrada: copa nítida no reflexo parece lasca boiando.
  let copa = textureSampleLevel(tex_ruido, smp_rep, (v.p.xz + r.xz / max(r.y, 0.2) * 12.0) * 0.024, 3.5).g;
  let fres = (0.030 + 0.97 * pow(1.0 - saturate(dot(n, vista)), 4.5)) * smoothstep(0.0, 0.05, fina);
  // Vista de cima, a água mostra o fundo: o desenho da copa só aparece no olhar rasante.
  let fora = cor_neblina(r) * mix(0.30, mix(0.13, 0.46, smoothstep(0.15, 0.60, copa)), smoothstep(0.35, 0.75, 1.0 - vista.y));
  let e = reflexo(v.p, r, vista, n, 0.04, grao(v.pos.xy));
  var c = mix(corpo * turvo, mix(fora, e.rgb, e.a), fres);
  c += q.sol_cor.rgb * luz * brilho_ggx(n, vista, q.sol_dir.xyz, 0.14, vec3f(0.04));
  // Fogo e lampião brilhando na água.
  var s: Sup;
  s.p = v.p; s.n = n; s.cor = vec3f(0.02); s.rug = 0.24; s.ao = 1.0;
  c += luzes_perto(s, vista, vec3f(0.05)) * 1.6;
  //facho c += fa.reflete;
  // Espuma: rendada onde a água encosta em alguma coisa, e um fio ou outro acompanhando a corrente.
  let renda = veio(sw * 4.0 + 3.0, vec2f(0.6, 0.9)).r * 0.72 + curto.r * 0.28;
  let fio = smoothstep(0.70, 1.0, 1.0 - abs(longo.r - 0.58) * 7.0) * smoothstep(0.38, 0.62, curto.r);
  let encosta = smoothstep(0.015, 0.05, fina) * (1.0 - smoothstep(0.05, 0.19, fina));
  let neb = quanto_neblina(v.p, d);
  let espuma = 0.55 * (1.0 - neb) * saturate(smoothstep(0.50, 0.70, renda) * encosta + fio * mix(0.35, 0.75, miudo)) * smoothstep(0.0, 0.03, fina);
  c = mix(c, vec3f(0.50, 0.53, 0.46) * (q.sol_cor.rgb * luz * 0.7 + q.ceu.rgb * 0.8), espuma);
  //facho c += vec3f(0.50, 0.53, 0.46) * fa.espalha * 0.7 * espuma;
  let a = 1.0 - (1.0 - turvo) * (1.0 - fres) * (1.0 - espuma);
  c = mix(c, cor_neblina(-vista) * a, neb) + q.halo.rgb * da_tela(v.pos.xy).g * q.halo.w * a;
  return vec4f(c, a);
}
// ---------- marcas no chão ----------

struct Marca {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) cor: vec4f,
  @location(2) @interpolate(flat) k: vec4f,   // tipo, parâmetro, raio, tempo
  @location(3) p: vec3f,
}
// Grade 12x12 que veste o relevo do chão.
@vertex fn vs_marca(@builtin(vertex_index) vi: u32, @location(0) c: vec4f, @location(1) cor: vec4f, @location(2) k: vec4f) -> Marca {
  let cel = vi / 6u;
  let qx = array<vec2u, 6>(vec2u(0, 0), vec2u(0, 1), vec2u(1, 1), vec2u(0, 0), vec2u(1, 1), vec2u(1, 0))[vi % 6u];
  let g = vec2f(vec2u(cel % 12u, cel / 12u) + qx) / 12.0 * 2.0 - 1.0;
  let cs = vec2f(cos(c.w), sin(c.w));
  let l = g * c.z;
  let xz = c.xy + vec2f(l.x * cs.x + l.y * cs.y, l.y * cs.x - l.x * cs.y);
  var s: Marca;
  s.p = vec3f(xz.x, altura(xz) + 0.03, xz.y);
  // Puxa um fio para a câmera: não briga com a grama rasteira.
  s.pos = q.vp * vec4f(s.p + normalize(q.olho.xyz - s.p) * 0.06, 1.0);
  s.uv = g;
  s.cor = cor;
  s.k = vec4f(k.x, k.y, c.z, k.z);
  return s;
}
@fragment fn fs_marca(v: Marca) -> @location(0) vec4f {
  let r = length(v.uv);
  let ang = atan2(v.uv.y, v.uv.x);
  let px = fwidth(r) + 1e-4;
  let esp = 0.055 / v.k.z;
  var a = 0.0;
  if (v.k.x < 0.5) {
    // Anel de escolha: tracejado de linha de costura, girando devagar.
    let traco = smoothstep(0.30, 0.36, abs(fract(ang / TAU * v.k.y + q.olho.w * 0.05) - 0.5) + 0.12);
    a = (1.0 - smoothstep(esp, esp + px * 1.5, abs(r - 0.86))) * traco;
  } else if (v.k.x < 1.5 || v.k.x > 3.5) {
    // Alcance: miolo leve com a borda marcada. O leque é uma fatia dele, com borda também nos dois cortes.
    var beira = 1.0 - r;
    if (v.k.x > 3.5 && v.k.y < PI - 0.001) { beira = min(beira, r * sin(clamp(v.k.y - abs(ang), -PI * 0.5, PI * 0.5))); }
    a = smoothstep(0.015, 0.015 + px, beira) * (0.10 + 0.55 * (1.0 - smoothstep(esp * 1.2, esp * 3.0, beira)) + 0.12 * smoothstep(0.6, 1.0, r));
  } else if (v.k.x < 2.5) {
    // Sombra macia de quem está no ar.
    a = pow(saturate(1.0 - r), 1.6);
  } else {
    // Onda que abre e some.
    let f = v.k.y;
    a = (1.0 - smoothstep(0.0, 0.10, abs(r - f * 0.95))) * (1.0 - f);
  }
  let luz = 0.35 + 0.65 * saturate(dot(q.sol_cor.rgb + q.ceu.rgb, vec3f(0.3)));
  let d = length(q.olho.xyz - v.p);
  let al = a * v.cor.a * (1.0 - quanto_neblina(v.p, d));
  return vec4f(v.cor.rgb * luz * al, al);
}

// ---------- partículas ----------

struct Part {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) cor: vec4f,
  @location(2) @interpolate(flat) k: vec4f,   // tipo, semente, luz própria (abaixo de zero: é matéria), livre
  @location(3) p: vec3f,
}
@vertex fn vs_part(@builtin(vertex_index) vi: u32, @location(0) c: vec4f, @location(1) cor: vec4f, @location(2) k: vec4f, @location(3) eixo: vec4f) -> Part {
  let g = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[vi];
  let frente = normalize(q.olho.xyz - c.xyz);
  let lado = normalize(cross(vec3f(0.0, 1.0, 0.0), frente));
  let cima = cross(frente, lado);
  let cs = vec2f(cos(eixo.x), sin(eixo.x));
  var e = g * vec2f(1.0, eixo.y);
  //facho // Gota e grão mais finos que um ponto da tela engordam até ele e ficam mais ralos na mesma conta: saem inteiros.
  //facho let ponto = distance(q.olho.xyz, c.xyz) * q.lente.y * 2.0 * q.tela.w * select(1.7, 3.6, k.x < 1.5);
  //facho let largo = max(1.0, ponto / c.w);
  //facho let longo = max(eixo.y, ponto / c.w);
  //facho e = g * vec2f(largo, longo);
  let r = vec2f(e.x * cs.x - e.y * cs.y, e.x * cs.y + e.y * cs.x);
  var s: Part;
  s.p = c.xyz + (lado * r.x + cima * r.y) * c.w;
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.uv = g;
  s.cor = cor;
  //facho s.cor.a *= eixo.y / (largo * longo);
  //facho // A gota junto do olho está fora de foco. Tiro, laser e rastro, que são luz ou são largos, não.
  //facho if (eixo.y > 4.0 && c.w < 0.05 && k.z < 0.0) { s.cor.a *= min(1.0, 2.0 * ponto / c.w); }
  s.k = k;
  return s;
}
@fragment fn fs_part(v: Part) -> @location(0) vec4f {
  let r = length(v.uv);
  var a = 0.0;
  var n = vec3f(0.0, 1.0, 0.0);
  if (v.k.x < 0.5) {
    // Tufo de algodão: fumaça e poeira.
    let t = textureSampleLevel(tex_ruido, smp_rep, v.uv * 0.09 + v.k.y, 0.0).r;
    let f = textureSampleLevel(tex_ruido, smp_rep, v.uv * 0.27 + v.k.y * 3.1, 0.0).r;
    // O último fator zera antes da beira do quadrado, que senão corta o tufo reto.
    a = smoothstep(0.0, 0.55, 1.0 - r - (1.0 - t) * 0.42 - (f - 0.5) * 0.35) * smoothstep(1.0, 0.72, r);
    let z = sqrt(saturate(1.0 - r * r));
    let d = normalize(q.olho.xyz - v.p);
    n = normalize(d * z + vec3f(0.0, 1.0, 0.0) * v.uv.y * 0.8 + vec3f(f - 0.5, 0.3, t - 0.5));
  } else if (v.k.x < 1.5) {
    // Ponto de luz: vaga-lume, faísca.
    let m = saturate(1.0 - r);
    a = pow(m, 3.0) * 0.55 + smoothstep(0.80, 0.93, m) * 1.6;
  } else {
    // Cisco no ar.
    a = smoothstep(1.0, 0.2, r);
  }
  let d = length(q.olho.xyz - v.p);
  let neb = quanto_neblina(v.p, d);
  a *= v.cor.a;
  if (v.k.x < 0.5) {
    // O tufo se desfaz perto do chão e de qualquer peça: sem isto elas o cortam em linha reta.
    let atras = longe_em(v.pos.xy * q.tela.zw) - 1.0 / v.pos.w;
    a *= smoothstep(0.0, 0.35, v.p.y - altura(v.p.xz) + 0.05) * smoothstep(0.0, 0.28, atras);
  }
  if (v.k.z >= 0.0) {
    // Luz própria soma em vez de cobrir.
    return vec4f(v.cor.rgb * a * v.k.z * (1.0 - neb), 0.0);
  }
  var s: Sup;
  s.p = v.p; s.n = n; s.cor = v.cor.rgb; s.rug = 1.0; s.ao = 1.0; s.penugem = 0.0; s.trans = 0.4; s.metal = 0.0;
  let sol = sombra_curta(v.p) * folhagem(v.p);
  var c = v.cor.rgb * (q.sol_cor.rgb * sol * saturate(dot(n, q.sol_dir.xyz) * 0.5 + 0.5) + luz_ambiente(n));
  //facho let sem = c;
  // Fumaça só esquenta de leve perto do fogo: com a luz inteira ela virava chiclete.
  c += luzes_perto(s, n, vec3f(0.0)) * select(1.0, 0.35, v.k.x < 0.5);
  // E guarda a cor do algodão: céu azul mais brasa vermelha dariam fumaça roxa.
  if (v.k.x < 0.5) { c = mix(c, v.cor.rgb * dot(c, vec3f(1.0)) / dot(v.cor.rgb, vec3f(1.0)), 0.65); }
  //facho c = no_facho(c, sem, v.cor.rgb, v.p, &a);
  c = mix(c, cor_neblina(normalize(v.p - q.olho.xyz)), neb);
  return vec4f(c * a, a);
}
//facho // A suavização no tempo apagaria gota e poeira, que andam. Dentro do facho elas escapam dela, pelo que se escreve no
//facho // alvo do movimento: a gota diz que vem de fora da tela, e só o quadro de agora conta; o grão, que é miúdo e
//facho // piscaria, diz que muda de forma, como a chama.
//facho @fragment fn fs_sem_media(v: Part) -> @location(0) vec4f {
//facho   let po = v.k.x < 1.5;
//facho   if (v.k.x < 0.5 || v.k.z >= 0.0 || length(v.uv) > select(0.7, 1.0, po) || lum(na_gota(v.p)) < 0.05) { discard; }
//facho   return vec4f(select(3.0, 8.0, po), 0.0, 0.0, 0.0);
//facho }
