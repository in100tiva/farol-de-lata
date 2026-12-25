// Modelos: tudo que é malha, de parede a personagem. Aceita ossos, janela acesa, obra em andamento e realce.
struct Ent {
  @location(0) p: vec3f,
  @location(1) n: vec2f,
  @location(2) uv: vec2f,
  @location(3) cor: vec4f,          // rgb em raiz quadrada, a = luz ambiente assada
  @location(4) a: vec4u,            // material | triplanar<<7, peso, vento, brilho
  @location(5) o: vec4u,            // osso 0, osso 1
  @location(6) m0: vec4f, @location(7) m1: vec4f, @location(8) m2: vec4f,
  @location(9) b0: vec4f, @location(10) b1: vec4f, @location(11) b2: vec4f,
  @location(12) tinta: vec4f,       // a = opacidade
  @location(13) k: vec4f,           // aceso, altura já erguida da obra em u, realce, troca de forma inteira ou, negativo, cor viva
  @location(14) osso: vec2u,        // base, quantidade (0 = sem ossos)
}
struct Sai {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) uv: vec2f,
  @location(3) cor: vec4f,
  @location(4) @interpolate(flat) mat: vec4f,   // material, triplanar, opacidade, sorteio desta cópia
  @location(5) po: vec3f,
  @location(6) no: vec3f,
  @location(7) antes: vec4f,
  @location(8) k: vec4f,
  @location(9) brilho: f32,
}

fn afim(m0: vec4f, m1: vec4f, m2: vec4f, p: vec3f) -> vec3f {
  let h = vec4f(p, 1.0);
  return vec3f(dot(m0, h), dot(m1, h), dot(m2, h));
}
fn pele(e: Ent, base: u32, p: vec3f) -> vec3f {
  let w = f32(e.a.y) / 255.0;
  let a = ossos[base + e.o.x];
  let b = ossos[base + e.o.y];
  return mix(afim(a[0], a[1], a[2], p), afim(b[0], b[1], b[2], p), w);
}

@vertex fn vs(e: Ent, @builtin(instance_index) copia: u32) -> Sai {
  var s: Sai;
  let n = oct(e.n);
  var p = e.p;
  var pa = e.p;
  var nn = n;
  if (e.osso.y > 0u) {
    p = pele(e, e.osso.x, e.p);
    pa = pele(e, e.osso.x + e.osso.y, e.p);
    nn = pele(e, e.osso.x, e.p + n) - p;
  }
  // Bandeirinha, varal e capim preso ao modelo balançam.
  let bal = f32(e.a.z) / 255.0;
  s.p = afim(e.m0, e.m1, e.m2, p);
  var ant = afim(e.b0, e.b1, e.b2, pa);
  if (bal > 0.0) {
    let f = dot(s.p, vec3f(1.1, 0.7, 1.3));
    let t = q.olho.w;
    let onda = vec3f(q.vento.x, 0.15, q.vento.y) * bal * q.vento.z * 0.12;
    s.p += onda * (sin(t * 2.1 + f) + 0.5 * sin(t * 4.7 + f * 1.7));
    let u = t - q.chao.w;
    ant += onda * (sin(u * 2.1 + f) + 0.5 * sin(u * 4.7 + f * 1.7));
  }
  s.n = normalize(vec3f(dot(e.m0.xyz, nn), dot(e.m1.xyz, nn), dot(e.m2.xyz, nn)));
  s.uv = e.uv;
  s.cor = vec4f(e.cor.rgb * e.cor.rgb * e.tinta.rgb, e.cor.a);
  s.mat = vec4f(f32(e.a.x & 127u), f32(e.a.x >> 7u), e.tinta.a, fract(f32(copia) * 0.7548777));
  s.po = e.p;
  s.no = n;
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.antes = q.vp_ant * vec4f(ant, 1.0);
  s.k = e.k;
  s.brilho = f32(e.a.w) / 255.0;
  return s;
}

// Sombra: só a posição. A obra em andamento achata o que ainda não foi erguido.
@vertex fn vs_sombra(e: Ent) -> @builtin(position) vec4f {
  var p = e.p;
  if (e.osso.y > 0u) { p = pele(e, e.osso.x, e.p); }
  p.y = min(p.y, e.k.y);
  return q.luz_vp * vec4f(afim(e.m0, e.m1, e.m2, p), 1.0);
}

struct Tres { cor: vec4f, rel: vec4f, dh: vec2f, w: f32 }
// Uma das três projeções de quem não tem UV: de lado, de cima ou de frente.
fn projeta(ac: ptr<function, Tres>, w: f32, uv: vec2f, ux: vec2f, uy: vec2f, kx: f32, desvio: vec2f, c: i32) {
  if (w < 0.06) { return; }
  let r = textureSampleGrad(tex_rel, smp_rep, uv * kx + desvio, c, ux * kx, uy * kx);
  let i = r.xy * 2.0 - 1.0;
  (*ac).cor += textureSampleGrad(tex_cor, smp_rep, uv * kx + desvio, c, ux * kx, uy * kx) * w;
  (*ac).rel += r * w;
  (*ac).dh -= vec2f(dot(i, ux), dot(i, uy)) * w;
  (*ac).w += w;
}

@fragment fn fs(v: Sai) -> Ponto {
  // Obra: some acima da linha irregular que sobe.
  if (v.po.y > v.k.y - 0.3) {
    let borda = textureSampleLevel(tex_ruido, smp_rep, v.po.xz * 0.35 + v.po.y * 0.05, 0.0).r;
    if (v.po.y > v.k.y + (borda - 0.5) * 0.5) { discard; }
  }
  let c = i32(v.mat.x + 0.5);
  let f = fichas[c];
  // Transparência por pontos: o TAA junta os quadros e vira meio-tom. Vidro, gelo e cera furam em pontos diferentes de uma
  // cópia para a outra, e a de trás aparece. O resto fura junto: dez árvores que saem da frente tapam tanto quanto uma.
  let fura = select(0.0, v.mat.w, f.trans > 0.3 && f.penugem == 0.0);
  if (v.mat.z < 0.99 && fract(grao_ritmado(v.pos.xy) + fura) > v.mat.z) { discard; }
  let kx = 1.0 / f.ladrilho;
  let px_p = dpdx(v.p);
  let py_p = dpdy(v.p);
  var t: vec4f;
  var r: vec4f;
  var dh = vec2f(0.0);
  let ux = dpdx(v.uv);
  let uy = dpdy(v.uv);
  let ox = dpdx(v.po);
  let oy = dpdy(v.po);
  if (v.mat.y < 0.5) {
    t = textureSampleGrad(tex_cor, smp_rep, v.uv * kx, c, ux * kx, uy * kx);
    r = textureSampleGrad(tex_rel, smp_rep, v.uv * kx, c, ux * kx, uy * kx);
    let i = (r.xy * 2.0 - 1.0) / max(sqrt(saturate(1.0 - dot(r.xy * 2.0 - 1.0, r.xy * 2.0 - 1.0))), 0.25);
    dh = -vec2f(dot(i, ux), dot(i, uy));
  } else {
    // Dois ladrilhos misturados viram junta fantasma. Nas peças em fila a troca de projeção é seca, e o peso desigual
    // escolhe uma também na face a 45 graus, onde duas empatam.
    var w = pow(abs(normalize(v.no)) * mix(vec3f(1.0), vec3f(0.92, 1.09, 1.0), f.modulo), vec3f(mix(5.0, 120.0, f.modulo)));
    w /= w.x + w.y + w.z;
    var ac: Tres;
    // Nas duas paredes U é a altura, sem desvio: as fileiras casam na quina.
    projeta(&ac, w.x, v.po.yz, ox.yz, oy.yz, kx, vec2f(0.0), c);
    projeta(&ac, w.y, v.po.xz, ox.xz, oy.xz, kx, vec2f(0.37), c);
    projeta(&ac, w.z, v.po.yx, ox.yx, oy.yx, kx, vec2f(0.0, 0.74), c);
    t = ac.cor / ac.w;
    r = ac.rel / ac.w;
    dh = ac.dh;
  }
  var s: Sup;
  s.p = v.p;
  s.n = entortar(normalize(v.n), px_p, py_p, dh);
  let base = t.rgb * 2.0;
  s.cor = mix(base, base * v.cor.rgb, t.a);
  s.rug = clamp(r.b, 0.08, 1.0);
  // No material de chão o A é altura, e escurece com o mesmo piso do terreno.
  s.ao = v.cor.a * mix(r.a, mix(0.55, 1.0, r.a), f.chao);
  s.penugem = f.penugem;
  s.trans = f.trans;
  s.metal = f.metal;
  // Janela, brasa, cogumelo de luz.
  var acende = v.brilho * v.k.x * 3.2;
  // Realce do que está sob a mão: a própria cor mais clara e um fio de luz no contorno.
  if (v.k.z > 0.0) {
    let beira = pow(1.0 - saturate(dot(normalize(v.n), normalize(q.olho.xyz - v.p))), 4.0);
    s.cor = mix(s.cor, vec3f(1.0, 0.78, 0.42), beira * 0.4 * v.k.z);
    acende += (0.8 + beira * 0.6) * v.k.z;
  }
  var o = guardar(s, acende, v.pos.xy, v.antes);
  // Fora da tela: quem lê entende que não há quadro anterior.
  if (v.k.w > 0.5) { o.vel = vec2f(9.0); }
  // Pontilhado: quem junta os quadros precisa saber que ali há duas imagens misturadas. Só vale para o que está parado:
  // ali o movimento é refeito pela câmera.
  else if (v.mat.z < 0.99) {
    let fixo = q.vp_ant * vec4f(v.p, 1.0);
    if (distance(fixo.xy / fixo.w, v.antes.xy / v.antes.w) < 2e-4) { o.vel = vec2f(0.0, 9.0); }
  }
  // Quem guarda a cor no escuro. Ali só cabem quatro valores: o pontilhado faz os do meio.
  if (v.k.w < 0.0) { o.sup.a = 1.0 + v.k.w + (grao_ritmado(v.pos.xy) - 0.5) / 3.0; }
  return o;
}
