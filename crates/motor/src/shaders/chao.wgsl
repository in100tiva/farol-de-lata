// O terreno: grade gerada no próprio shader a partir da textura de altura, com os quatro chãos de
// `Terreno::camadas`, que se misturam pelo relevo de cada um.
struct Sai {
  @builtin(position) pos: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) antes: vec4f,
}


@vertex fn vs(@builtin(vertex_index) k: u32) -> Sai {
  let n = textureDimensions(tex_alt).x;
  let g = vec2i(i32(k % n), i32(k / n));
  let lim = i32(n) - 1;
  let h = textureLoad(tex_alt, g, 0).r;
  let passo = q.mapa.x / f32(lim);
  let hx = textureLoad(tex_alt, vec2i(min(g.x + 1, lim), g.y), 0).r - textureLoad(tex_alt, vec2i(max(g.x - 1, 0), g.y), 0).r;
  let hz = textureLoad(tex_alt, vec2i(g.x, min(g.y + 1, lim)), 0).r - textureLoad(tex_alt, vec2i(g.x, max(g.y - 1, 0)), 0).r;
  var s: Sai;
  s.p = vec3f((f32(g.x) / f32(lim) - 0.5) * q.mapa.x, h, (f32(g.y) / f32(lim) - 0.5) * q.mapa.x);
  s.n = normalize(vec3f(-hx, 2.0 * passo, -hz));
  s.pos = q.vp * vec4f(s.p, 1.0);
  s.antes = q.vp_ant * vec4f(s.p, 1.0);
  return s;
}

struct Soma { cor: vec3f, rel: vec4f, pen: f32, tr: f32, k: f32, liso: f32 }
// Junta um dos quatro chãos, com `t` indo do primeiro tom ao segundo. Quem tem relevo mais alto naquele ponto
// aparece por cima. Função chamada quatro vezes, e não laço com listas: lista com índice variável é lenta na placa.
fn camada(ac: ptr<function, Soma>, um: vec4f, dois: vec4f, w: f32, t: f32, p: vec2f, mip: f32, o1: vec2f, o2: vec2f, manda: f32) {
  if (w < 0.08) { return; }
  let i = i32(um.w);
  let f = fichas[i];
  let l = 1.0 / f.ladrilho;
  let u = p * l;
  let m = mip + log2(l);
  // Peça em fila não aceita a troca de recorte: cortaria a laje e a junta no meio.
  let a = o1 * (1.0 - f.modulo);
  var r = textureSampleLevel(tex_rel, smp_rep, u + a, i, m);
  var c = textureSampleLevel(tex_cor, smp_rep, u + a, i, m);
  if (manda < 0.999 && f.modulo < 0.5) {
    let r2 = textureSampleLevel(tex_rel, smp_rep, u + o2, i, m);
    let c2 = textureSampleLevel(tex_cor, smp_rep, u + o2, i, m);
    let t = smoothstep(-0.12, 0.12, (r2.a - r.a) * 0.8 + 1.0 - 2.0 * manda);
    r = mix(r, r2, t);
    c = mix(c, c2, t);
  }
  let k = exp2(14.0 * ((r.a - dois.w) * 0.5 + w));
  let g = c.rgb * 2.0;
  (*ac).cor += mix(g, g * mix(um.rgb, dois.rgb, t), c.a) * k;
  (*ac).rel += r * k;
  (*ac).pen += f.penugem * k;
  (*ac).tr += f.trans * k;
  // Terra e folha secas nunca brilham; gelo e piso em fila, sim.
  (*ac).liso += select(0.0, 1.0, f.trans > 0.3 || f.modulo > 0.5) * k;
  (*ac).k += k;
}

@fragment fn fs(v: Sai) -> Ponto {
  let uv = v.p.xz / q.mapa.x + 0.5;
  let m = textureSampleLevel(tex_masc, smp_lim, uv, 0.0);
  let grande = textureSampleLevel(tex_ruido, smp_rep, v.p.xz * 0.021, 0.0);
  let media = textureSampleLevel(tex_ruido, smp_rep, v.p.zx * 0.11 + 0.31, 0.0).r;
  // Beira da água: a última camada aparece no barranco e dentro do leito, até onde a onda chega.
  let agua = q.centro.w + q.grade.w * q.agua_funda.w * 0.3;
  let molhado = saturate((agua + 0.42 - v.p.y) * 3.0 + (media - 0.5) * 0.8);
  let w = mix(vec4f(m.rgb, 0.0), vec4f(0.0, 0.0, 0.0, 1.0), smoothstep(0.25, 0.75, molhado));
  // No barranco da água a textura vista de cima esticaria: ali ela também anda com a altura. Longe da água não:
  // em morro alto a conta torceria o desenho em anéis.
  let nv = normalize(v.n);
  let ladeira = length(nv.xz);
  let margem = v.p.y - q.centro.w - 0.4;
  let pq = v.p.xz - nv.xz / max(ladeira, 1e-3) * margem * smoothstep(0.2, 0.6, ladeira) * (1.0 - smoothstep(4.0, 6.0, abs(margem)));
  let px = max(length(dpdx(pq)), 1e-6);
  let py = max(length(dpdy(pq)), 1e-6);
  // Visto bem de raspão o ponto da tela cobre uma tira comprida do chão: sem borrar mais, a onda da areia cintila.
  let mip = log2(f32(textureDimensions(tex_cor).x)) + 0.5 * log2(px * py) - 0.25 + 0.5 * max(abs(log2(px / py)) - 1.7, 0.0);
  // Dois recortes da mesma textura, trocados por uma nuvem, escondem a repetição.
  let idx = grande.r * 6.0 + media;
  let ia = floor(idx);
  let mist = smoothstep(0.38, 0.62, fract(idx));
  let oa = sin(vec2f(3.1, 7.3) * ia) * 0.5;
  let ob = sin(vec2f(3.1, 7.3) * (ia + 1.0)) * 0.5;
  // `o1` manda aqui; `o2` só é lido na faixa de troca, e ganha onde o relevo dele é mais alto.
  let o1 = select(oa, ob, mist > 0.5);
  let o2 = select(ob, oa, mist > 0.5);
  let manda = max(mist, 1.0 - mist);
  // Cada chão varia de tom em manchas largas para não ficar chapado; o segundo, que costuma ser a relva, mais.
  var ac: Soma;
  camada(&ac, q.camadas[0], q.camadas[1], w.x, grande.r, pq, mip, o1, o2, manda);
  camada(&ac, q.camadas[2], q.camadas[3], w.y, saturate(0.5 + (grande.r - 0.5) * 1.6 + (media - 0.5) * 0.6), pq, mip, o1, o2, manda);
  camada(&ac, q.camadas[4], q.camadas[5], w.z, grande.r, pq, mip, o1, o2, manda);
  camada(&ac, q.camadas[6], q.camadas[7], w.w, grande.r, pq, mip, o1, o2, manda);
  // Máscara toda zerada dá chão preto, e não um número inválido que se espalharia pela imagem.
  let soma = max(ac.k, 1e-3);
  let c = ac.cor / soma;
  let r = ac.rel / soma;
  var s: Sup;
  let i = (r.xy * 2.0 - 1.0) / max(sqrt(saturate(1.0 - dot(r.xy * 2.0 - 1.0, r.xy * 2.0 - 1.0))), 0.3);
  s.p = v.p;
  s.n = normalize(nv + vec3f(i.x, 0.0, i.y));
  // Só o barranco brilha de molhado.
  let seco = smoothstep(agua + 0.04, agua + 0.28, v.p.y + (media - 0.5) * 0.1);
  // O contato escurece um pouco até a luz direta: miniatura apoiada na mesa.
  s.cor = c * mix(0.5, 1.0, seco) * (0.85 + 0.3 * media) * mix(0.72, 1.0, m.a);
  s.rug = clamp(r.b * mix(0.45, 1.0, seco), mix(0.1, 0.62, seco * (1.0 - ac.liso / soma)), 1.0);
  s.ao = m.a * mix(0.55, 1.0, r.a);
  s.penugem = ac.pen / soma;
  s.trans = ac.tr / soma;
  s.metal = 0.0;
  // Debaixo do mar quem aparece é a superfície: o ponto anda como ela.
  let cai = q.olho.y - q.centro.w;
  if (q.grade.w > 0.0 && cai > 0.0 && v.p.y < q.centro.w) {
    return guardar(s, 0.0, v.pos.xy, q.vp_ant * vec4f(mix(q.olho.xyz, v.p, cai / (q.olho.y - v.p.y)), 1.0));
  }
  return guardar(s, 0.0, v.pos.xy, v.antes);
}
