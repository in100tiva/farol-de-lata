// Pinta a interface: cada peça é um retângulo que o fragmento recorta, tece, costura e ilumina.
struct Peca {
  ret: vec4f,    // centro e meio tamanho, em pixels
  cor: vec4f,
  cor2: vec4f,   // linha da costura, ou segunda cor
  forma: vec4f,  // tipo, raio do canto, a, b
  linha: vec4f,  // costura: recuo, ponto, grossura, fração feita; sombra: caminho até o pano, se ele é opaco
  tec: vec4f,    // material (-1 = liso), pixels por repetição, relevo, bisel
  uv: vec4f,     // pano: quanto da trama aparece, metal (2 = lata impressa), verniz
  par: vec4f,    // giro, o que é (0 pano, 1 letra, 2 figura, 3 sombra, 4 fio de progresso, 5 cordão, 6 tinta), borrão, semente;
                 // na letra, os dois últimos são o brilho de bordado e quanto a tinta falha
  corte: vec4f,  // x0, y0, x1, y1
}
// A tinta usa quatro campos do seu jeito. linha: padrão (0 cheio, 1 retícula, 2 retícula de lado, 3 ondas), passo e as
// duas medidas dele; tec.w: grossura do contorno; uv: o `ret` da chapa em que ela está; par.z: a trama da chapa.
// Na figura, linha.w = 1 pede litografia: linha.xy é quanto a cor foge do traço, linha.z, o passo da retícula, tec.w, a
// grossura do contorno, e cor2, o papel que aparece onde a cor não foi impressa.
struct Geral { tela: vec4f }  // largura, altura, tempo, pixels por unidade

@group(0) @binding(0) var<uniform> g: Geral;
@group(0) @binding(1) var<storage, read> pecas: array<Peca>;
@group(0) @binding(2) var m_cor: texture_2d_array<f32>;
@group(0) @binding(3) var m_rel: texture_2d_array<f32>;
@group(0) @binding(4) var rep: sampler;
@group(0) @binding(5) var t_letra: texture_2d<f32>;
@group(0) @binding(6) var t_fig: texture_2d<f32>;
@group(0) @binding(7) var lim: sampler;

const PI = 3.14159265;

struct V {
  @builtin(position) pos: vec4f,
  @location(0) p: vec2f,
  @location(1) uv: vec2f,
  @location(2) @interpolate(flat) i: u32,
}

@vertex fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> V {
  let a = pecas[i];
  let c = vec2f(f32(v & 1u), f32(v >> 1u)) * 2.0 - 1.0;
  let qual = u32(a.par.y);
  var folga = 0.0;
  if (qual == 0u || qual == 6u) { folga = 2.0; }
  if (qual == 3u) { folga = a.par.z * 1.5 + 1.0; }
  // O rabicho do balão sai do retângulo.
  if (a.forma.x == 5.0) { folga += abs(a.forma.w); }
  let b = a.ret.zw + folga;
  var p = c * b;
  let s = sin(a.par.x);
  let k = cos(a.par.x);
  var q = a.ret.xy + vec2f(p.x * k - p.y * s, p.x * s + p.y * k);
  // Sem giro, o retângulo já sai cortado: o que o recorte esconde não chega ao fragmento.
  if (a.par.x == 0.0) {
    let fica = min(max(q, a.corte.xy), a.corte.zw);
    p += fica - q;
    q = fica;
  }
  var o: V;
  o.pos = vec4f(q / g.tela.xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
  o.p = p;
  o.uv = mix(a.uv.xy, a.uv.zw, p / b * 0.5 + 0.5);
  o.i = i;
  return o;
}

fn caixa(p: vec2f, b: vec2f, r: f32) -> f32 {
  let q = abs(p) - b + r;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// Distância andada no contorno até o ponto dele mais perto de p, e o comprimento da volta toda.
fn volta(p: vec2f, b: vec2f, r: f32) -> vec2f {
  let a = max(b - r, vec2f(0.0));
  let arco = PI * 0.5 * r;
  let total = 4.0 * (a.x + a.y + arco);
  let lados = vec4f(2.0 * a.x + arco, 2.0 * a.y + arco, 2.0 * a.x + arco, 2.0 * a.y + arco);
  let q = abs(p) - a;
  if (q.x > 0.0 && q.y > 0.0) {
    // Canto: 0 = cima-direita, 1 = baixo-direita, 2 = baixo-esquerda, 3 = cima-esquerda.
    let canto = select(select(3, 2, p.y > 0.0), select(0, 1, p.y > 0.0), p.x > 0.0);
    let ang = atan2(q.y, q.x);
    let f = select(PI * 0.5 - ang, ang, canto == 1 || canto == 3) * r;
    if (canto == 0) { return vec2f(2.0 * a.x + f, total); }
    if (canto == 1) { return vec2f(lados.x + 2.0 * a.y + f, total); }
    if (canto == 2) { return vec2f(lados.x + lados.y + 2.0 * a.x + f, total); }
    return vec2f(lados.x + lados.y + lados.z + 2.0 * a.y + f, total);
  }
  if (b.y - abs(p.y) < b.x - abs(p.x)) {
    if (p.y < 0.0) { return vec2f(p.x + a.x, total); }
    return vec2f(lados.x + lados.y + a.x - p.x, total);
  }
  if (p.x > 0.0) { return vec2f(lados.x + p.y + a.y, total); }
  return vec2f(lados.x + lados.y + lados.z + a.y - p.y, total);
}

fn triangulo(p: vec2f, a: vec2f, b: vec2f, c: vec2f) -> f32 {
  let e0 = b - a; let e1 = c - b; let e2 = a - c;
  let v0 = p - a; let v1 = p - b; let v2 = p - c;
  let q0 = v0 - e0 * saturate(dot(v0, e0) / dot(e0, e0));
  let q1 = v1 - e1 * saturate(dot(v1, e1) / dot(e1, e1));
  let q2 = v2 - e2 * saturate(dot(v2, e2) / dot(e2, e2));
  let s = sign(e0.x * e2.y - e0.y * e2.x);
  let d = min(min(vec2f(dot(q0, q0), s * (v0.x * e0.y - v0.y * e0.x)), vec2f(dot(q1, q1), s * (v1.x * e1.y - v1.y * e1.x))), vec2f(dot(q2, q2), s * (v2.x * e2.y - v2.y * e2.x)));
  return -sqrt(d.x) * sign(d.y);
}

// Distância até a borda da peça: negativa dentro.
fn borda(a: Peca, p: vec2f) -> f32 {
  let b = a.ret.zw;
  let r = a.forma.y;
  let x = a.forma.z;
  let y = a.forma.w;
  switch u32(a.forma.x) {
    case 1u: { return (length(p / b) - 1.0) * min(b.x, b.y); }
    case 2u: { return max(length(p) - b.x, x - length(p)); }
    // Picote de tesoura: dente de altura x a cada y pixels, contado lado por lado para a quina cair no vão.
    case 3u: {
      let n = max(round(2.0 * b / y), vec2f(2.0));
      let q = abs(p) - b + x * abs(fract((p.yx / b.yx * 0.5 + 0.5) * n.yx) - 0.5) * 2.0;
      return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0);
    }
    // Etiqueta: dois cantos cortados à esquerda e um furo; com x negativo, à direita.
    case 4u: {
      let q = p.x * sign(x);
      let corta = (abs(p.y) - q - b.x - b.y + abs(x)) * 0.70710678;
      let furo = y - length(vec2f(q + b.x - abs(x) * 0.95, p.y));
      return max(max(caixa(p, b, r), corta), select(furo, -1e4, y <= 0.0));
    }
    // Balão: x = para onde pende o rabicho, y = comprimento (negativo = para cima). O triângulo nasce
    // no meio do balão e sai pela borda já com 13 pontos de cada lado, para não deixar vinco na emenda.
    case 5u: {
      let px = g.tela.w;
      let alto = b.y + abs(y);
      let c = clamp(x * 0.6, -b.x + r + 14.0 * px, b.x - r - 14.0 * px);
      let meio = 13.0 * px * alto / max(abs(y), 1.0);
      let t = triangulo(p, vec2f(c - meio, 0.0), vec2f(c + meio, 0.0), vec2f(x, sign(y) * alto));
      return min(caixa(p, b, r), t);
    }
    // Fita com rabo de andorinha de x pixels nas duas pontas.
    case 6u: { return max(caixa(p, b, r), (b.y * (1.0 - (b.x - abs(p.x)) / x) - abs(p.y)) / sqrt(1.0 + b.y * b.y / (x * x))); }
    // Papel rasgado à mão.
    case 7u: {
      // Ondas em número inteiro por volta, para o rasgo emendar onde o contorno fecha.
      let v = volta(p, b, r);
      let q = 2.0 * PI * v.x / v.y;
      let n = round(v.y * vec3f(0.11, 0.29, 0.71) / (2.0 * PI * g.tela.w));
      let s = a.par.w * 97.0;
      return caixa(p, b, r) + x * (0.5 + 0.22 * sin(q * n.x + s) + 0.17 * sin(q * n.y + 1.7 + s) + 0.11 * sin(q * n.z + 4.1 + s));
    }
    // Dois panos que se encontram no meio da altura.
    case 8u: { return max(caixa(p, b, r), fresta(a, p.x) - abs(p.y)); }
    // Agulha deitada: o furo fica à esquerda e a ponta à direita.
    case 9u: {
      let fina = abs(p.y) - b.y * (1.0 - pow(saturate(p.x / b.x * 0.5 + 0.5), 2.4));
      let furo = (1.0 - length((p + vec2f(b.x - 3.4 * b.y, 0.0)) / (b.y * vec2f(1.9, 0.42)))) * b.y * 0.42;
      return max(max(caixa(p, b, b.y), fina), furo);
    }
    // Triângulo de pé: x = largura do bico.
    case 10u: {
      let he = b.y - r;
      let r1 = max(x * 0.5 - r, 0.0);
      let r2 = b.x - r;
      let q = vec2f(abs(p.x), p.y);
      let k1 = vec2f(r2, he);
      let k2 = vec2f(r2 - r1, 2.0 * he);
      let ca = vec2f(q.x - min(q.x, select(r2, r1, q.y < 0.0)), abs(q.y) - he);
      let cb = q - k1 + k2 * saturate(dot(k1 - q, k2) / dot(k2, k2));
      let s = select(1.0, -1.0, (cb.x < 0.0) && (ca.y < 0.0));
      return s * sqrt(min(dot(ca, ca), dot(cb, cb))) - r;
    }
    // Meia elipse assentada, com os dois cantos de baixo arredondados.
    case 11u: {
      let q = vec2f(p.x, p.y - b.y + r);
      let e = vec2f(b.x - r, 2.0 * (b.y - r));
      let k0 = length(q / e);
      let curva = select(k0 * (k0 - 1.0) / max(length(q / (e * e)), 1e-6), -min(e.x, e.y), k0 < 1e-3);
      let d = vec2f(curva, q.y);
      return min(max(d.x, d.y), 0.0) + length(max(d, vec2f(0.0))) - r;
    }
    case 12u: { return max(length(p) - b.x, length(p - vec2f(x, y + b.x * 1.6)) - b.x * 1.6); }
    // Meia: x = largura do pé, y = quanto ele desce. O calcanhar fica em cima e o bico embaixo; o peito do
    // pé junta macio.
    case 13u: {
      let cano = caixa(p + vec2f(x * 0.25, y * 0.5), vec2f(b.x - x * 0.25, b.y - y * 0.5), r);
      let pe = caixa(p - vec2f(b.x - x * 0.5, 0.0), vec2f(x * 0.5, b.y), min(x * select(0.30, 0.46, p.y > 0.0), b.y));
      let k = 16.0 * g.tela.w * saturate((p.y + b.y) / (2.0 * b.y - y)) + 1e-3;
      let h = max(k - abs(cano - pe), 0.0) / k;
      return min(cano, pe) - h * h * k * 0.25;
    }
    // Gota: dois círculos, o de cima com raio x e o de baixo da largura da peça, juntos por duas retas.
    case 14u: {
      let q = vec2f(abs(p.x), p.y + b.y - x);
      let h = 2.0 * b.y - x - b.x;
      let s = (x - b.x) / h;
      let c = sqrt(max(1.0 - s * s, 0.0));
      let k = dot(q, vec2f(-s, c));
      if (k < 0.0) { return length(q) - x; }
      if (k > c * h) { return length(q - vec2f(0.0, h)) - b.x; }
      return dot(q, vec2f(c, s)) - x;
    }
    default: { return caixa(p, b, r); }
  }
}

// Onde a retícula de 45 graus põe tinta para cobrir `tom` (0 a 1) do papel. De meio tom para cima é o vão que encolhe.
fn reticula(q: vec2f, tom: f32, passo: f32) -> f32 {
  let p = max(passo, 3.5);
  let g = vec2f(q.x + q.y, q.x - q.y) * PI * 1.41421356 / p;
  return smoothstep(-0.5, 0.5, (mix(-0.12, 1.12, tom) - 0.5 - 0.25 * (cos(g.x) + cos(g.y))) * p / 1.57);
}

// O que enche a tinta: quanto é da primeira cor (o resto é da segunda) e quanto há de tinta. p é na forma; q, na chapa.
fn padrao(a: Peca, p: vec2f, q: vec2f) -> vec2f {
  let tipo = u32(a.linha.x);
  let f = saturate(p / a.ret.zw * 0.5 + 0.5);
  if (tipo == 1u) { return vec2f(reticula(q, mix(a.linha.z, a.linha.w, f.y), a.linha.y), 1.0); }
  if (tipo == 2u) { return vec2f(reticula(q, mix(a.linha.z, a.linha.w, f.x), a.linha.y), 1.0); }
  if (tipo == 3u) {
    // Escamas em fileiras: a da frente tapa a de trás. Começa pela mais de frente que ainda pode chegar aqui.
    let r = a.linha.y * 0.5;
    let y = p.y + a.ret.w;
    var j = floor(2.0 * y / r);
    for (var n = 0; n < 4 && j >= 0.0; n++) {
      let x = fract(p.x / a.linha.y + select(0.0, 0.5, fract(j * 0.5) > 0.25)) - 0.5;
      let d = r - length(vec2f(x * a.linha.y, y - r - j * r * 0.5));
      if (d > 0.0) {
        // O pente: um sulco na beira e outros por dentro, na mesma distância. Na onda miúda, menos sulcos: juntos viram cinza.
        let passo = max(r * 0.23, a.linha.z * 2.6);
        let sulco = saturate(a.linha.z * 0.5 + 0.5 - abs(d - passo * min(round(d / passo), 3.0)));
        return vec2f(1.0 - sulco, saturate(d + 0.5));
      }
      j -= 1.0;
    }
    return vec2f(0.0);
  }
  return vec2f(1.0);
}

const PRETO = vec3f(0.118, 0.106, 0.090);

// A foto como litografia: a chapa de cor, `foto`, tem tinta cheia em dois tons e o clarão na cor do papel; a preta tem a
// retícula da sombra de `traco`, nunca menor que `lado`, e o contorno, que cobre `anel`. `papel.a` é quanto da chapa de cor
// não foi impresso.
fn litografa(foto: vec4f, traco: vec4f, anel: f32, lado: f32, papel: vec4f, q: vec2f, passo: f32) -> vec4f {
  let c = foto.rgb / max(foto.a, 1e-3);
  let alto = max(max(c.r, c.g), c.b);
  let baixo = min(min(c.r, c.g), c.b);
  let vivo = saturate((alto - baixo) / max(alto, 1e-3) * 1.7);
  // A mesma cor, com todo o viço e sem a luz da foto. O azul de lata é mais fundo que o puro.
  let viva = (c - baixo) / max(alto - baixo, 1e-3);
  let azul = saturate(viva.b - viva.r);
  let pura = mix(vec3f(1.0), mix(viva, vec3f(0.173, 0.373, 0.541), azul), vivo * mix(0.80, 0.95, azul)) * mix(1.0, 0.90, vivo);
  let cheia = mix(mix(vec3f(0.949, 0.890, 0.749) * smoothstep(0.10, 0.45, alto), pura, smoothstep(0.25, 0.50, vivo)), papel.rgb, papel.a);
  let t = traco.rgb / max(traco.a, 1e-3);
  let escuro = max(1.0 - smoothstep(0.16, 0.62, max(max(t.r, t.g), t.b)), lado);
  let preta = max(anel, reticula(q, escuro, passo) * 0.85 * traco.a);
  return vec4f(cheia, 1.0) * foto.a * (1.0 - preta) + vec4f(PRETO, 1.0) * preta;
}
// Um ponto da figura, sem sair `h` para perto da beira da célula dela.
fn na_figura(a: Peca, uv: vec2f, dux: vec2f, duy: vec2f, h: f32) -> vec4f {
  let uma = 256.0 / f32(textureDimensions(t_fig).x);
  return textureSampleGrad(t_fig, lim, clamp(uv, a.uv.xy + h, a.uv.zw - h) * uma, dux * uma, duy * uma);
}

// Quanto cada pano se afasta do meio: nada até forma.z, e daí até a direita abre forma.w.
fn fresta(a: Peca, x: f32) -> f32 {
  let f = saturate((x - a.forma.z) / max(a.ret.z - a.forma.z, 1.0));
  return a.forma.w * f * f * (1.6 - 0.6 * f);
}

fn abre(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); }
fn fecha(c: vec3f) -> vec3f { return pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.2)); }

// Um ponto de linha deitado: x ao longo, y atravessado. Devolve cobertura e brilho.
fn ponto(p: vec2f, meio: f32, grosso: f32) -> vec2f {
  let y = p.y + p.x * 0.07;
  let d = length(vec2f(max(abs(p.x) - meio + grosso, 0.0), y)) - grosso;
  // Luz de cima e as voltas da linha torcida, que só aparecem em linha grossa o bastante.
  let torce = sin((p.x + y * 1.3) / grosso * 2.4) * smoothstep(1.2, 2.4, grosso);
  return vec2f(saturate(0.5 - d), 0.88 + 0.24 * clamp(-y / grosso, -1.0, 1.0) + 0.09 * torce);
}

// Contorno de um polígono: distância com sinal, distância andada até o pé e o comprimento da volta.
fn em_volta_de(p: vec2f, lados: array<vec2f, 6>) -> vec3f {
  var v = lados;
  var perto = 1e12;
  var onde = 0.0;
  var andado = 0.0;
  var s = 1.0;
  for (var i = 0u; i < 6u; i++) {
    let a = v[i];
    let e = v[(i + 1u) % 6u] - a;
    let w = p - a;
    let l = length(e);
    let k = saturate(dot(w, e) / (l * l));
    let q = w - e * k;
    if (dot(q, q) < perto) { perto = dot(q, q); onde = andado + k * l; }
    // Os parênteses impedem que o compilador leia "<" e ">" como tipo.
    let c = vec3<bool>((w.y >= 0.0), (w.y < e.y), (e.x * w.y > e.y * w.x));
    if (all(c) || !any(c)) { s = -s; }
    andado += l;
  }
  return vec3f(s * sqrt(perto), onde, andado);
}

// Ponto da curva de Bézier A, B, C mais perto de p: a posição dele e o parâmetro (0..1).
fn na_curva(p: vec2f, A: vec2f, B: vec2f, C: vec2f) -> vec3f {
  let a = B - A;
  let b = A - 2.0 * B + C;
  let d = A - p;
  let kk = 1.0 / dot(b, b);
  let kx = kk * dot(a, b);
  let ky = kk * (2.0 * dot(a, a) + dot(d, b)) / 3.0;
  let kz = kk * dot(d, a);
  let q0 = ky - kx * kx;
  let q = kx * (2.0 * kx * kx - 3.0 * ky) + kz;
  let h = q * q + 4.0 * q0 * q0 * q0;
  var t = vec2f(0.0);
  if (h >= 0.0) {
    let x = (vec2f(sqrt(h), -sqrt(h)) - q) * 0.5;
    let u = sign(x) * pow(abs(x), vec2f(1.0 / 3.0));
    t = vec2f(saturate(u.x + u.y - kx));
  } else {
    let z = sqrt(-q0);
    let v = acos(q / (q0 * z * 2.0)) / 3.0;
    t = saturate(vec2f(2.0 * cos(v), -sin(v) * 1.7320508 - cos(v)) * z - kx);
  }
  let p0 = A + (2.0 * a + b * t.x) * t.x;
  let p1 = A + (2.0 * a + b * t.y) * t.y;
  if (dot(p - p0, p - p0) <= dot(p - p1, p - p1)) { return vec3f(p0, t.x); }
  return vec3f(p1, t.y);
}

@fragment fn fs(v: V) -> @location(0) vec4f {
  let a = pecas[v.i];
  let dpx = dpdx(v.p);
  let dpy = dpdy(v.p);
  let d = borda(a, v.p);
  let incl = vec2f(dpdx(d), dpdy(d));
  let dux = dpdx(v.uv);
  let duy = dpdy(v.uv);
  if (any(v.pos.xy < a.corte.xy) || any(v.pos.xy >= a.corte.zw)) { discard; }

  switch u32(a.par.y) {
    // Letra. Título grande ganha brilho de linha bordada.
    case 1u: {
      var k = textureSampleGrad(t_letra, lim, v.uv, dux, duy).r * a.cor.a;
      // Tinta de carimbo falha em pontinhos.
      if (a.par.w > 0.0) { k *= reticula(v.pos.xy, 1.0 - a.par.w, 6.0 * g.tela.w); }
      // Em janela pequena a linha não afina mais, senão vira xadrez.
      let bord = 1.0 + a.par.z * sin((v.pos.x + v.pos.y * 1.7) * 1.35 / max(g.tela.w, 1.0));
      return vec4f(a.cor.rgb * bord * k, k);
    }
    case 2u: {
      // O UV vem em células de 256 pontos, porque o mapa cresce. Meio ponto do nível mais grosso para dentro
      // da célula, senão a beira mistura a figura vizinha.
      let h = exp2(max(ceil(log2(max(length(dux), length(duy)) * 256.0)), 0.0)) / 512.0;
      var t = na_figura(a, v.uv, dux, duy, h);
      // cor2.a: quanto a figura vira silhueta de uma cor só.
      var c = mix(t.rgb * a.cor.rgb, a.cor2.rgb * t.a, a.cor2.a);
      if (a.linha.w > 0.0) {
        // O contorno é a silhueta engordada menos ela mesma; o vinco, onde a cor muda de um lado para o outro.
        var gorda = 0.0;
        var vinco = 0.0;
        for (var n = 0; n < 4; n++) {
          let d = vec2f(cos(f32(n) * PI * 0.25), sin(f32(n) * PI * 0.25)) * a.tec.w;
          let um = na_figura(a, v.uv + dux * d.x + duy * d.y, dux, duy, h);
          let outro = na_figura(a, v.uv - dux * d.x - duy * d.y, dux, duy, h);
          gorda = max(gorda, max(um.a, outro.a));
          vinco = max(vinco, length(um.rgb - outro.rgb) * min(um.a, outro.a));
        }
        // Quanto menor a figura, menos preto por dentro, que taparia a cor dela; sem cor nenhuma, ele é o desenho.
        let quanto = max(smoothstep(24.0, 42.0, a.ret.z / a.tec.w), a.cor2.a);
        vinco = smoothstep(0.18, 0.45, vinco * quanto);
        let foto = na_figura(a, v.uv - dux * a.linha.x - duy * a.linha.y, dux, duy, h);
        // A sombra engrossa para a direita, sem chegar ao meio tom, em que a retícula vira tabuleiro de xadrez.
        let lado = 0.5 * quanto * saturate(v.p.x / a.ret.z);
        t = litografa(foto, t, max(saturate(gorda * 2.0) * (1.0 - t.a), vinco * t.a), lado, a.cor2, v.p, a.linha.z);
        c = t.rgb;
      }
      // Foto torta: a beira do corte sai macia, não em degraus.
      return vec4f(c, t.a) * a.cor.a * select(1.0, saturate(0.5 - d), a.par.x != 0.0);
    }
    case 3u: {
      // O pedaço que o próprio pano, opaco, vai tapar nem é pintado: linha.xy leva da sombra até ele.
      if (a.linha.z > 0.0 && borda(a, v.p + a.linha.xy) < -1.0) { discard; }
      let k = 1.0 - smoothstep(-a.par.z, a.par.z, d);
      return vec4f(a.cor.rgb, 1.0) * (k * a.cor.a);
    }
    // Fio de progresso: a linha vai sendo costurada por cima do risco de giz, reta ou em volta de um
    // círculo, que começa no alto e gira para a direita.
    case 4u: {
      let grosso = a.linha.z;
      var l = a.ret.z * 2.0;
      var x = v.p.x + a.ret.z;
      var y = v.p.y;
      if (a.forma.x == 1.0) {
        let raio = a.ret.z - grosso - 1.0;
        l = 2.0 * PI * raio;
        let ang = atan2(v.p.x, -v.p.y);
        x = select(ang, ang + 2.0 * PI, ang < 0.0) * raio;
        y = raio - length(v.p);
      }
      let n = max(round(l / a.linha.y), 2.0);
      let passo = l / n;
      let i = floor(clamp(x / passo, 0.0, n - 0.001));
      let q = vec2f(x - (i + 0.5) * passo, y);
      let feito = saturate(a.linha.w * n - i);
      let giz = ponto(q, passo * 0.28, grosso * 0.40).x * a.cor2.a;
      let meio = passo * 0.41;
      // O ponto cresce de onde a agulha entrou.
      let fio = ponto(vec2f(q.x + meio * (1.0 - feito), q.y), max(meio * feito, grosso), grosso);
      let k = fio.x * step(0.01, feito) * a.cor.a;
      let c = a.cor2.rgb * giz * (1.0 - k) + a.cor.rgb * fio.y * k;
      return vec4f(c, giz * (1.0 - k) + k);
    }
    // Cordão torcido que segue uma curva; com borrão, a sombra dele.
    case 5u: {
      let q = na_curva(v.p, a.uv.xy, a.uv.zw, a.linha.xy);
      let grosso = a.linha.z;
      let r = v.p - q.xy;
      let dr = length(r) - grosso;
      if (a.par.z > 0.0) { return vec4f(a.cor.rgb, 1.0) * (1.0 - smoothstep(-a.par.z, a.par.z, dr)) * a.cor.a; }
      let nc = r / grosso;
      let luz = 0.62 + 0.55 * dot(nc, normalize(vec2f(-0.42, -0.72)));
      let tg = (1.0 - q.z) * (a.uv.zw - a.uv.xy) + q.z * (a.linha.xy - a.uv.zw);
      let lado = dot(nc, vec2f(-tg.y, tg.x) / max(length(tg), 1e-4));
      let ao_longo = q.z * (length(a.uv.zw - a.uv.xy) + length(a.linha.xy - a.uv.zw)) * 0.9;
      let torce = sin(ao_longo / grosso * 1.8 + lado * 1.6) * smoothstep(1.0, 2.2, grosso);
      let k = saturate(0.5 - dr) * a.cor.a;
      return vec4f(a.cor.rgb * (luz + 0.10 * torce) * k, k);
    }
    default: {}
  }

  let impresso = a.par.y == 6.0;
  var dentro = saturate(0.5 - d);
  var cor = a.cor;
  // Tinta não tem textura nem reflexo próprios: usa os da chapa, contados a partir do meio dela.
  let base = select(a.ret, a.uv, impresso);
  let q = select(v.p, v.pos.xy - base.xy, impresso);
  if (impresso) {
    if (a.tec.w > 0.0) { dentro *= saturate(0.5 + d + a.tec.w); }
    let k = padrao(a, v.p, q);
    cor = mix(a.cor2, a.cor, k.x) * vec4f(1.0, 1.0, 1.0, k.y);
  }
  if (dentro <= 0.0 || (impresso && cor.a <= 0.0)) { discard; }
  // Cor chapada, como o véu da tela inteira: não há trama, quina nem costura para calcular.
  if (a.tec.x < 0.0 && (impresso || (a.tec.w <= 0.0 && a.linha.z <= 0.0))) { return vec4f(cor.rgb, 1.0) * cor.a * dentro; }
  var c = abre(cor.rgb);
  let trama = select(a.uv.x, a.par.z, impresso);
  var n = vec2f(0.0);
  if (a.tec.x >= 0.0) {
    var uv = q / a.tec.y + vec2f(a.par.w, a.par.w * 0.37);
    // O pano se afasta inteiro, com a trama junto.
    if (a.forma.x == 8.0) { uv.y -= sign(v.p.y) * fresta(a, v.p.x) / a.tec.y; }
    if (a.forma.x == 2.0) {
      // Argola é uma tira dobrada em roda: o veio acompanha a volta, um número inteiro de vezes.
      let voltas = max(round(PI * (a.ret.z + a.forma.z) / a.tec.y), 1.0);
      uv = vec2f((atan2(v.p.y, v.p.x) / (2.0 * PI) + 0.5) * voltas, length(v.p) / a.tec.y + a.par.w);
    }
    let m = i32(a.tec.x);
    // O pano está sempre de frente: o nível da textura é o mesmo na peça toda, sem precisar de derivada.
    let nivel = log2(f32(textureDimensions(m_cor).x) / a.tec.y);
    var t = textureSampleLevel(m_cor, rep, uv, m, nivel);
    if (trama < 1.0) {
      // Trama calma: primeiro saem as manchas largas, que num pano grande se repetem como xadrez; depois o
      // que sobrou se mistura com a cor média do material, que é o último nível da textura.
      let media = textureSampleLevel(m_cor, rep, uv, m, 12.0);
      let manchas = textureSampleLevel(m_cor, rep, uv, m, f32(textureNumLevels(m_cor)) - 4.0);
      let limpa = t.rgb * mix(vec3f(1.0), media.rgb / max(manchas.rgb, vec3f(0.01)), saturate(3.0 - 3.0 * trama));
      t = mix(media, vec4f(limpa, t.a), trama);
    }
    let r = textureSampleLevel(m_rel, rep, uv, m, nivel);
    c = t.rgb * 2.0 * mix(vec3f(1.0), c, t.a) * mix(1.0, r.a, 0.5 * trama);
    n = (r.xy * 2.0 - 1.0) * a.tec.z;
    if (a.forma.x == 2.0) {
      let e = normalize(v.p);
      n = vec2f(-e.y, e.x) * n.x + e * n.y;
    }
  }
  // Quina arredondada e tecido no relevo pegam a mesma luz, de cima à esquerda.
  if (a.tec.w > 0.0 && !impresso) {
    let k = smoothstep(-a.tec.w, 0.0, d);
    n += incl / max(length(incl), 1e-4) * k * k * 0.85;
  }
  // Lata impressa é tinta com um lustro por cima; metal nu é só reflexo.
  let lata = impresso || a.uv.y == 2.0;
  if (lata && min(base.z, base.w) > 160.0 * g.tela.w) {
    // Toda chapa grande tem o mesmo amassado no canto de cima, à direita: a luz entorta e a tinta não.
    let m = ((q - vec2f(base.z, -base.w)) / g.tela.w + vec2f(66.0, -60.0)) / vec2f(36.0, 29.0);
    let r = length(m) * (1.0 + 0.13 * sin(3.0 * atan2(m.y, m.x) + 1.0));
    n -= m * r * 0.40 * (1.0 - smoothstep(0.80, 1.0, r));
  }
  let nn = normalize(vec3f(n, 1.0));
  let luz = max(dot(nn, normalize(vec3f(-0.42, -0.72, 0.95))) / 0.754, 0.12);
  let verniz = select(a.uv.z, 0.5, lata);
  let fosca = c * (0.22 + 0.78 * luz);
  if (a.uv.y > 0.0 || impresso) {
    // Metal polido mostra o que está em volta: a janela em cima, a linha escura do horizonte e o rebatido
    // da mesa embaixo.
    let menor = min(base.z, base.w);
    let e = (q.y + q.x * 0.25 * menor / base.z) / menor * 0.72 + n.y * 1.1 + n.x * 0.35;
    let brilha = mix(mix(0.72, 1.50, smoothstep(-1.15, -0.50, e)), 0.40, smoothstep(-0.42, 0.02, e)) + 0.55 * smoothstep(0.10, 0.85, e);
    let clarao = saturate(brilha - 1.12) * 1.3;
    // Na tinta o reflexo é um décimo disso, para o preto continuar preto e a letra se ler.
    c = select(mix(c * brilha, vec3f(1.0), clarao), fosca * mix(1.0, brilha, 0.13) + 0.012 * clarao, lata);
  } else {
    c = fosca;
  }
  // Verniz: um brilho só, onde a quina olha para a luz.
  if (verniz > 0.0) { c += vec3f(0.55) * verniz * pow(max(dot(nn, vec3f(-0.177, -0.304, 0.936)), 0.0), 90.0); }
  let px = g.tela.w;
  // A sombra da quina; tinta não tem quina.
  c *= mix(1.0, 0.62, smoothstep(-1.6 * px, 0.0, d) * step(0.0, a.tec.x) * f32(!impresso));
  var s = fecha(c);
  let pano = cor.a;

  if (a.linha.z > 0.0 && a.cor2.a > 0.0 && !impresso) {
    // A linha anda paralela à borda de verdade, `rec` para dentro.
    let rec = a.linha.x;
    // Daqui para lá nem a linha nem o afundado do pano aparecem.
    let longe = 4.0 * a.linha.z + 1.0;
    var ds = 0.0;
    var u = vec2f(0.0);
    if (a.forma.x == 1.0 || a.forma.x == 2.0) {
      let raio = min(a.ret.z, a.ret.w) - rec;
      ds = length(v.p) - raio;
      u = vec2f((atan2(v.p.y, v.p.x) + PI) * raio, 2.0 * PI * raio);
    } else if (a.forma.x == 4.0) {
      let b = a.ret.zw - rec;
      let x = max(abs(a.forma.z) - rec * 0.586, 1.0);
      // Corte que chega ao meio da altura acaba em bico.
      let nariz = vec2f(x - b.y - b.x, 0.0) + max(b.y - x, 0.01);
      let q = em_volta_de(v.p * vec2f(sign(a.forma.z), 1.0), array<vec2f, 6>(vec2f(x - b.x, -b.y), vec2f(b.x, -b.y), b, vec2f(x - b.x, b.y), nariz, nariz * vec2f(1.0, -1.0)));
      ds = q.x;
      u = q.yz;
    } else if (a.forma.x == 6.0) {
      // Fita leva duas costuras, uma em cada beira, que param antes do corte das pontas.
      ds = abs(v.p.y) - a.ret.w + rec;
      u = vec2f(v.p.x + a.ret.z, 2.0 * a.ret.z);
      if (abs(v.p.x) > a.ret.z - a.forma.z * (1.0 - abs(v.p.y) / a.ret.w) - rec * 1.4) { ds = 1e4; }
    } else if (a.forma.x == 10.0) {
      // A costura do triângulo encolhe com ele: a base sobe `rec` e os lados entram `rec`.
      let bico = max(a.forma.z * 0.5 - rec, 1.0);
      let b = a.ret.zw - rec * vec2f(1.35, 1.0);
      let alto = -b.y + rec * select(0.0, 0.9, a.forma.z < rec * 2.0);
      let q = em_volta_de(v.p, array<vec2f, 6>(vec2f(-bico, alto), vec2f(bico, alto), mix(vec2f(bico, alto), b, 0.5), b, vec2f(-b.x, b.y), mix(vec2f(-b.x, b.y), vec2f(-bico, alto), 0.5)));
      ds = q.x;
      u = q.yz;
    } else if (a.forma.x == 11.0) {
      // Só a curva leva costura; anda-se pelo ângulo, corrigido pela elipse.
      let e = vec2f(a.ret.z, 2.0 * a.ret.w) - rec;
      let q = vec2f(v.p.x, v.p.y - a.ret.w);
      let k0 = length(q / e);
      ds = k0 * (k0 - 1.0) / max(length(q / (e * e)), 1e-6);
      let volta_e = PI * (1.5 * (e.x + e.y) - sqrt(e.x * e.y));
      u = vec2f((atan2(q.y / e.y, q.x / e.x) + PI) / (2.0 * PI) * volta_e, volta_e);
      if (q.y > -rec) { ds = 1e4; }
    } else if (a.forma.x == 12.0) {
      // A costura segue o alto do morro.
      let raio = a.ret.z * 1.6 - rec;
      let q = v.p - vec2f(a.forma.z, a.forma.w + a.ret.z * 1.6);
      ds = length(q) - raio;
      u = vec2f((atan2(q.y, q.x) + PI) * raio, 2.0 * PI * raio);
    } else if (a.forma.x == 13.0) {
      // Contorno torto demais para medir: anda-se deitado ou em pé, conforme o lado.
      ds = d + rec;
      let fora = abs(dpx * incl.x + dpy * incl.y);
      u = vec2f(select(v.p.y, v.p.x, fora.y > fora.x), 4.0 * (a.ret.z + a.ret.w));
    } else {
      let b = a.ret.zw - rec;
      let r = max(a.forma.y - rec * 0.6, 5.0 * px);
      ds = caixa(v.p, b, r);
      if (abs(ds) < longe) { u = volta(v.p, b, r); }
    }
    if (abs(ds) >= longe) { return vec4f(s, 1.0) * pano * dentro; }
    // Ponto de comprimento zero é fio corrido: ao longo dele não há começo nem fim.
    let corrido = a.linha.y <= 0.0;
    let nper = max(round(u.y / (max(a.linha.y, 1.0) * 1.5)), 3.0);
    let per = u.y / nper;
    let q = vec2f(select((fract(u.x / per) - 0.5) * per, 0.0, corrido), ds);
    // O pano afunda onde a linha aperta.
    s *= 1.0 - 0.22 * exp(-ds * ds / (a.linha.z * a.linha.z * 3.0));
    let f = ponto(q, select(a.linha.y * 0.5, a.linha.z, corrido), a.linha.z);
    // A linha cobre o pano com a opacidade dela, mesmo quando não há pano.
    let fio = f.x * a.cor2.a;
    return vec4f(s * pano * (1.0 - fio) + a.cor2.rgb * f.y * fio, pano * (1.0 - fio) + fio) * dentro;
  }
  return vec4f(s, 1.0) * pano * dentro;
}
