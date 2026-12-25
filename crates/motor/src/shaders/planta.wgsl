// Mato: milhares de cópias pequenas que balançam com o vento e abrem caminho para quem passa.
struct Ent {
  @location(0) p: vec3f,
  @location(1) n: vec2f,
  @location(2) uv: vec2f,
  @location(3) cor: vec4f,
  @location(4) a: vec4u,
  @location(6) i0: vec4f,           // posição, escala
  @location(7) i1: vec4f,           // cor do pé, giro
}
struct Sai {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) uv: vec2f,
  @location(3) cor: vec4f,
  @location(4) @interpolate(flat) mat: f32,
  @location(5) antes: vec4f,
  @location(6) brilho: f32,
}

fn no_mundo(e: Ent) -> vec3f {
  let cs = vec2f(cos(e.i1.w), sin(e.i1.w));
  let l = e.p * e.i0.w;
  var p = e.i0.xyz + vec3f(l.x * cs.x + l.z * cs.y, l.y, l.z * cs.x - l.x * cs.y);
  let bal = f32(e.a.z) / 255.0;
  if (bal > 0.0) {
    let t = q.olho.w;
    let fase = dot(e.i0.xz, vec2f(0.9, 1.3));
    // Rajada: uma onda larga que atravessa o mundo, sempre no mesmo rumo. Se seguisse o vento, cada grau que
    // ele vira valeria pelo tempo todo já passado, e o mato tremeria.
    let r = textureSampleLevel(tex_ruido, smp_rep, e.i0.xz * 0.013 - vec2f(0.8, 0.6) * t * 0.035, 0.0).b;
    let f = q.vento.z * bal * (0.05 + 0.22 * r * r);
    let osc = sin(t * 1.9 + fase) * 0.6 + sin(t * 3.7 + fase * 2.3 + e.p.x * 4.0) * 0.3;
    var d = q.vento.xy * f * (1.0 + osc);
    // Quem passa empurra.
    for (var k = 0u; k < u32(q.mapa.w); k++) {
      let g = q.empurra[k];
      let v = e.i0.xz - g.xy;
      let dist = length(v);
      let forca = saturate(1.0 - dist / g.z);
      d += v / (dist + 0.05) * forca * forca * bal * g.w;
    }
    let alt = max(l.y, 0.05);
    p.x += d.x * alt * 2.2;
    p.z += d.y * alt * 2.2;
    p.y -= dot(d, d) * alt * 1.6;
  }
  return p;
}

@vertex fn vs(e: Ent) -> Sai {
  var s: Sai;
  let n = oct(e.n);
  let cs = vec2f(cos(e.i1.w), sin(e.i1.w));
  s.p = no_mundo(e);
  s.n = vec3f(n.x * cs.x + n.z * cs.y, n.y, n.z * cs.x - n.x * cs.y);
  s.uv = e.uv;
  s.cor = vec4f(e.cor.rgb * e.cor.rgb * e.i1.rgb, e.cor.a);
  s.mat = f32(e.a.x & 127u);
  s.brilho = f32(e.a.w) / 255.0;
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.antes = q.vp_ant * vec4f(s.p, 1.0);
  return s;
}
@vertex fn vs_sombra(e: Ent) -> @builtin(position) vec4f {
  return q.luz_vp * vec4f(no_mundo(e), 1.0);
}

@fragment fn fs(v: Sai, @builtin(front_facing) frente: bool) -> Ponto {
  let c = i32(v.mat + 0.5);
  let f = fichas[c];
  let kx = 1.0 / f.ladrilho;
  let t = textureSample(tex_cor, smp_rep, v.uv * kx, c);
  let r = textureSample(tex_rel, smp_rep, v.uv * kx, c);
  var s: Sup;
  s.p = v.p;
  let i = r.xy * 2.0 - 1.0;
  var n = normalize(v.n);
  if (!frente) { n = -n; }
  // A normal puxa para cima: moita iluminada como volume, sem folha preta solta.
  n = normalize(mix(n, vec3f(0.0, 1.0, 0.0), 0.35));
  s.n = entortar(n, dpdx(v.p), dpdy(v.p), -vec2f(dot(i, dpdx(v.uv)), dot(i, dpdy(v.uv))));
  let base = t.rgb * 2.0;
  s.cor = mix(base, base * v.cor.rgb, t.a);
  // Folha fina não espelha: contra o sol a relva acende por dentro, não fica branca.
  s.rug = clamp(r.b, 0.62, 1.0);
  s.ao = v.cor.a * r.a;
  s.penugem = f.penugem;
  s.trans = f.trans;
  s.metal = 0.0;
  return guardar(s, v.brilho * (0.15 + 2.6 * q.ceu.w), v.pos.xy, v.antes);
}
