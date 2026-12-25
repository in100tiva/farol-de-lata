// O que se vê no lugar de uma foto que não existe: o esboço a lápis de uma foto nossa, com o enquadramento dela, e o
// cartaz de um jogo sem imagem. Os dois saem do nome: o mesmo nome dá sempre o mesmo desenho, e nenhum repete o outro.
// As cores são do tema: --esboco-traco, --esboco-tom, --cartaz-1 a --cartaz-4.

function sorteio(nome) { // mulberry32, com a semente tirada das letras
  let s = [...nome].reduce((h, c) => Math.imul(h ^ c.codePointAt(0), 16777619), 2166136261);
  return (a = 1, b = 0) => { s = (s + 0x6d2b79f5) | 0; let t = Math.imul(s ^ (s >>> 15), 1 | s); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return b + (a - b) * (((t ^ (t >>> 14)) >>> 0) / 4294967296); };
}
const n1 = (v) => +v.toFixed(1);

/** Lápis na mão: cada reta treme um pouco, passa do canto e é riscada duas vezes. */
function lapis(r) {
  const solta = (v, k) => v + r(k, -k);
  const reta = ([a, b], [c, d], k = 1) => { const l = Math.hypot(c - a, d - b) || 1, p = Math.min(5, l * 0.05), ux = (c - a) / l, uy = (d - b) / l;
    return `M${n1(solta(a - ux * p, k))} ${n1(solta(b - uy * p, k))}Q${n1(solta((a + c) / 2, k * 1.6))} ${n1(solta((b + d) / 2, k * 1.6))} ${n1(solta(c + ux * p, k))} ${n1(solta(d + uy * p, k))}`; };
  const linha = (pts, fecha) => (fecha ? [...pts, pts[0]] : pts).slice(1).map((p, i) => reta(pts[i], p) + reta(pts[i], p, 1.6)).join('');
  /** Curva macia pelos pontos (Catmull-Rom). */
  const curva = (pts, fecha) => { const n = pts.length, em = (i) => (fecha ? pts[(i + n) % n] : pts[Math.max(0, Math.min(n - 1, i))]), vez = (k) => { const q = Array.from({ length: n + (fecha ? 3 : 0) }, (_, i) => em(i).map((v) => solta(v, k))), g = (i) => q[Math.max(0, Math.min(q.length - 1, i))];
    return `M${n1(q[0][0])} ${n1(q[0][1])}${Array.from({ length: q.length - 1 }, (_, i) => { const [a, b, c, d] = [g(i - 1), g(i), g(i + 1), g(i + 2)]; return `C${n1(b[0] + (c[0] - a[0]) / 6)} ${n1(b[1] + (c[1] - a[1]) / 6)} ${n1(c[0] - (d[0] - b[0]) / 6)} ${n1(c[1] - (d[1] - b[1]) / 6)} ${n1(c[0])} ${n1(c[1])}`; }).join('')}`; }; return vez(0.7) + vez(1.3); };
  const oval = (x, y, a, b, giro = 0, n = 9) => curva(Array.from({ length: n }, (_, i) => { const t = (i / n) * Math.PI * 2, u = a * Math.cos(t), v = b * Math.sin(t); return [x + u * Math.cos(giro) - v * Math.sin(giro), y + u * Math.sin(giro) + v * Math.cos(giro)]; }), true);
  /** Sombra riscada: retas paralelas só dentro do polígono. */
  const risco = (pts, vao = 5, inclina = -0.7) => { let s = ''; const ys = pts.map(([x, y]) => y - x * inclina);
    for (let c = Math.min(...ys) + vao / 2; c < Math.max(...ys); c += vao * r(1.25, 0.8)) {
      const x = []; pts.forEach(([a, b], i) => { const [p, q] = pts[(i + 1) % pts.length], f = b - a * inclina - c, g = q - p * inclina - c; if (f * g < 0) x.push(a + ((p - a) * f) / (f - g)); }); x.sort((a, b) => a - b);
      for (let i = 0; i + 1 < x.length; i += 2) s += reta([x[i], c + x[i] * inclina], [x[i + 1], c + x[i + 1] * inclina], 0.8); }
    return s; };
  return { linha, curva, oval, risco };
}

const ponto = (r, x, y) => [x + r(4, -4), y + r(4, -4)];
/** Boneco de treino: pose de quem está em cena, sem dizer quem é. */
function boneco(L, r, x, y, a, costas) { // x, y é o chão; a é a altura
  const c = a * 0.13, i = r(0.12, -0.12) * a, o = y - a * 0.74, q = y - a * 0.44, corpo = [[x + i - a * 0.15, o], [x + i + a * 0.15, o], [x + a * 0.1, q], [x - a * 0.1, q]];
  return { traco: L.oval(x + i * 1.2, y - a + c, c * 0.86, c * 1.1) + L.linha(corpo, true) + L.curva([[x - a * 0.07, q], ponto(r, x - a * 0.11, y - a * 0.2), [x - a * 0.13, y]]) + L.curva([[x + a * 0.07, q], ponto(r, x + a * 0.13, y - a * 0.2), [x + a * 0.12, y]])
      + L.curva([[x + i - a * 0.15, o], ponto(r, x - a * 0.27, y - a * 0.56), ponto(r, x - a * 0.2, y - a * 0.38)]) + L.curva([[x + i + a * 0.15, o], ponto(r, x + a * 0.29, y - a * 0.6), ponto(r, x + a * 0.36, y - a * r(0.9, 0.42))])
      + (costas ? '' : L.curva([[x + i * 1.2 - c * 0.7, y - a + c], [x + i * 1.2, y - a + c * 1.2], [x + i * 1.2 + c * 0.7, y - a + c]])),
    tom: L.risco(corpo, 4), sombra: L.risco([[x - a * 0.16, y], [x + a * 0.14, y], [x + a * 0.75, y + a * 0.13], [x + a * 0.4, y + a * 0.15]], 3.5, 0.1) };
}
/** O chão até o horizonte, com o que há lá atrás. */
function fundo(L, r, h) {
  const m = r(5, 3) | 0, serra = Array.from({ length: m * 2 + 1 }, (_, i) => [(-20 + (360 * i) / (m * 2)), h - (i % 2 ? r(46, 20) : r(14, 4))]), sol = r() < 0.5 ? r(86, 40) : r(280, 234);
  return { traco: L.linha([[-10, h], [330, h]]) + L.curva(serra) + L.oval(sol, r(46, 28), 15, 15), tom: L.risco([...serra, [340, h], [-20, h]], 7) };
}
/** A coisa grande da paisagem, para duas cenas abertas não saírem iguais. (x, y) é o pé dela, a é a altura e l, meia largura. */
const casa = (L, r, x, y, a, l) => ({ tom: L.risco([[x, y - a * 0.62], [x + l, y - a * 0.62], [x + l, y], [x, y]], 4), traco: L.linha([[x - l, y - a * 0.62], [x + l, y - a * 0.62], [x + l, y], [x - l, y]], true) + L.linha([[x - l * 1.25, y - a * 0.6], [x, y - a * 1.1], [x + l * 1.25, y - a * 0.6]]) });
const mata = (L, r, x, y, a, l) => { const p = [-1.5, -0.1, 1.3].map((k, i) => [x + k * l, y - a * [0.62, 0.95, 0.7][i], a * [0.24, 0.32, 0.27][i]]); return { tom: p.map(([c, d, k]) => L.risco([[c, d - k * 0.8], [c + k * 0.8, d - k * 0.3], [c + k * 0.8, d + k * 0.5], [c, d + k]], 4)).join(''), traco: p.map(([c, d, k]) => L.oval(c, d, k * 0.9, k * 1.1) + L.linha([[c, d + k * 0.4], [c + 1, y + 2]])).join('') }; };
const torre = (L, r, x, y, a, l) => { const t = y - a * 1.45, p = l * 0.55; return { tom: L.risco([[x - p, t - 13], [x + p, t - 13], [x + p, t], [x - p, t]], 3.5), traco: L.linha([[x - l * 0.75, y], [x - p * 0.6, t], [x + p * 0.6, t], [x + l * 0.75, y]]) + L.linha([[x - p, t - 13], [x + p, t - 13], [x + p, t], [x - p, t]], true) + [0.12, 0.42, 0.72].map((k) => { const m = (v) => l * 0.75 - (l * 0.75 - p * 0.6) * v, q = k + 0.27; return L.linha([[x - m(k), y + (t - y) * k], [x + m(q), y + (t - y) * q]]) + L.linha([[x + m(k), y + (t - y) * k], [x - m(q), y + (t - y) * q]]); }).join('') }; };
const CENAS = {
  aberto(L, r) {
    const h = r(112, 92), f = fundo(L, r, h), v = r(190, 130), d = r() < 0.5 ? 1 : -1, x = 160 + d * r(108, 78), b = boneco(L, r, 160 - d * r(34, 8), 172, 40), coisa = [casa, mata, torre][(r(3) | 0) % 3](L, r, x, h + r(34, 20), r(74, 54), r(32, 22));
    return { tom: f.tom + coisa.tom + b.tom + b.sombra, traco: f.traco + coisa.traco + L.curva([[v - 4, h], [v - 26, h + 40], [60, 205]]) + L.curva([[v + 4, h], [v + 34, h + 40], [262, 205]]) + b.traco, seta: L.curva([[160 - d * 104, 182], [160 - d * 78, 168], [160 - d * 52, 166]]) + L.linha([[160 - d * 62, 159], [160 - d * 50, 166], [160 - d * 61, 174]]) };
  },
  medio(L, r) {
    const d = r() < 0.5 ? 1 : -1, x = 160 - d * r(52, 34), b = boneco(L, r, x, 176, r(136, 120)), u = 160 + d * 58, w = r(44, 34), a = r(66, 44), p = 17, cx = [[u - w, 170 - a], [u + w * 0.6, 170 - a], [u + w * 0.6, 170], [u - w, 170]], lado = [[u + w * 0.6, 170 - a], [u + w * 0.6 + p, 170 - a - p], [u + w * 0.6 + p, 170 - p], [u + w * 0.6, 170]];
    return { tom: b.tom + b.sombra + L.risco(lado, 4) + L.risco([[-10, 20], [r(64, 40), 20], [r(64, 40), 150], [-10, 150]], 8), traco: L.linha([[-10, 150], [330, 150]]) + L.linha(cx, true) + L.linha([cx[0], [u - w + p, 170 - a - p], lado[1]]) + L.linha([lado[1], lado[2], lado[3]]) + b.traco, seta: L.curva([[x + d * 44, 70], [x + d * 62, 58], [x + d * 80, 66]]) + L.linha([[x + d * 70, 56], [x + d * 81, 66], [x + d * 68, 72]]) };
  },
  detalhe(L, r) {
    const k = 15, canto = (sx, sy) => [[160 + sx * (112 - k), 100 + sy * 66], [160 + sx * 112, 100 + sy * 66], [160 + sx * 112, 100 + sy * (66 - k)]], mira = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([p, q]) => L.linha(canto(p, q))).join(''), g = r(0.35, -0.35), x = 160 + r(14, -14), y = 102;
    const gira = (u, v) => [x + u * Math.cos(g) - v * Math.sin(g), y + u * Math.sin(g) + v * Math.cos(g)];
    if (r() < 0.5) { // coisa chata: folha, placa, tampa
      const a = r(78, 62), b = r(58, 48), c = [[-a, -b], [a, -b], [a, b], [-a, b]].map((p) => gira(...p)), o = c.map(([p, q]) => [p + 9, q + 10]);
      return { tom: L.risco([c[1], o[1], o[2], o[3], c[3], c[2]], 3.5) + L.risco([[-a, -b], [a, -b], [a, -b * 0.62], [-a, -b * 0.62]].map((p) => gira(...p)), 4), traco: L.linha(c, true) + L.linha([o[1], o[2], o[3]]) + [-0.3, 0.02, 0.34, 0.66].map((v, i) => L.linha([gira(-a * 0.78, b * v), gira(a * [0.7, 0.35, 0.62, 0.1][i], b * v)])).join(''), seta: mira };
    }
    const a = r(84, 68), b = r(56, 44), meia = Array.from({ length: 8 }, (_, i) => { const t = -0.5 + (i / 7) * 2.3; return gira(a * Math.cos(t), b * Math.sin(t)); }), dentro = [...meia].reverse().map(([p, q]) => [x + (p - x) * 0.62 + 8, y + (q - y) * 0.62]);
    return { tom: L.risco([...meia, ...dentro], 4.5) + L.risco([[x - a * 0.7, y + b * 1.05], [x + a * 0.9, y + b * 0.98], [x + a * 1.25, y + b * 1.3], [x - a * 0.3, y + b * 1.4]], 4, 0.05), traco: L.oval(x, y, a, b, g, 11) + L.oval(x - 5, y - 4, a * 0.58, b * 0.54, g) + L.curva([[x - a * 0.3, y - b * 0.2], [x, y - b * 0.34], [x + a * 0.28, y - b * 0.12]]) + L.linha([[-10, y + b * 1.02], [x - a * 0.8, y + b * 1.02]]) + L.linha([[x + a * 1.1, y + b * 1.02], [330, y + b * 1.02]]), seta: mira };
  },
  retrato(L, r) {
    const d = r() < 0.5 ? 1 : -1, x = 160 + r(16, -16), y = 84, g = r(0.3, -0.3), cai = r(13, -13), olha = r(17, 4) * d, k = r(1.12, 0.92), gira = ([u, v]) => [x + g * 46 + k * (u * Math.cos(g) - v * Math.sin(g)), y + k * (u * Math.sin(g) + v * Math.cos(g))];
    const rosto = Array.from({ length: 9 }, (_, i) => { const t = (i / 9) * Math.PI * 2; return [33 * Math.cos(t) * (Math.sin(t) > 0 ? 0.88 : 1), 43 * Math.sin(t)]; }), face = rosto.filter(([p]) => p * d < -8).sort((a, b) => a[1] - b[1]), ombro = [[x - 88, 205], [x - 72, 163 - cai], [x - 24, 144 - cai * 0.4], [x + 24, 144 + cai * 0.4], [x + 72, 163 + cai], [x + 88, 205]], lado = d < 0 ? ombro.slice(3) : ombro.slice(0, 3).reverse(), parede = d > 0 ? [[-10, 12], [r(66, 40), 12], [r(54, 30), 205], [-10, 205]] : [[330, 12], [r(280, 254), 12], [r(290, 266), 205], [330, 205]];
    return { tom: L.risco([[-d * 12, -39], ...face, [-d * 12, 37]].map(gira), 4) + L.risco([...lado, [x - d * 30, 205]], 5) + L.risco(parede, 9), traco: L.curva(rosto.map(gira), true) + L.curva([[-32, -4], [olha, 6], [32, -4]].map(gira)) + L.curva([[olha * 0.3, -42], [olha, 0], [olha * 0.5, 42]].map(gira)) + [-13, 13].map((v) => L.linha([gira([v, 38]), [x + v * 1.2, 147]])).join('') + L.curva(ombro) + (r() < 0.5 ? L.curva([[x + d * 80, 205], [x + d * 92, 150], [x + d * 70, 118]]) + L.oval(x + d * 67, 108, 9, 11, d * 0.5) : ''), seta: L.curva([[x - d * 76, y - 34], [x - d * 88, y - 4], [x - d * 76, y + 26]]) + L.linha([[x - d * 87, y + 15], [x - d * 76, y + 27], [x - d * 68, y + 13]]) };
  },
  tela(L, r) {
    const h = r(84, 70), f = fundo(L, r, h), d = r() < 0.5 ? 1 : -1, b = boneco(L, r, 160 - d * r(22, 6), 164, 74, true), caixa = (x, y, w, a) => [[x, y], [x + w, y], [x + w, y + a], [x, y + a]], q = [caixa(34, 34, 74, 17), caixa(230, 32, 56, 34), caixa(d > 0 ? 34 : 204, 130, 82, 36)]; // dentro do que nenhum corte come: quadro de 4:3 a 2,2:1
    const grade = [-150, -84, -30, 30, 84, 150].map((k) => L.linha([[160 + k * 0.3, h], [160 + k * 1.8, 205]])).join('') + [0.16, 0.4, 0.78].map((k) => L.linha([[-10, h + (200 - h) * k], [330, h + (200 - h) * k]])).join('');
    return { tom: f.tom + b.tom + b.sombra, traco: f.traco + grade + b.traco, caixas: q, seta: q.map((c) => L.linha(c, true)).join('') + L.linha([[42, 42.5], [86, 42.5]]) + L.linha([[238, 42], [274, 42]]) + L.linha([[238, 54], [262, 54]]) + L.linha([[q[2][0][0] + 9, 141], [q[2][0][0] + 60, 141]]) + L.linha([[q[2][0][0] + 9, 154], [q[2][0][0] + 42, 154]]) };
  },
};
/** O quadro de roteiro de uma foto que ainda vai ser tirada: lápis para a cena, a cor do nosso jogo para a câmera e a interface. */
export function esboco(plano, nome) {
  const r = sorteio(nome), c = CENAS[plano](lapis(r), r);
  return `<svg class="esboco__arte" viewBox="0 0 320 200" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><path class="tom" d="${c.tom}"/><path class="traco" d="${c.traco}"/>${(c.caixas ?? []).map(([[x, y], [u], [, v]]) => `<rect class="vazio" x="${x}" y="${y}" width="${u - x}" height="${v - y}"/>`).join('')}<path class="seta" d="${c.seta}"/></svg>`;
}

// ---------------------------------------------------------------- cartaz

const cheio = (cor, d) => `<path fill="var(--k${cor})" d="${d}"/>`, bola = (cor, x, y, a) => `<circle fill="var(--k${cor})" cx="${n1(x)}" cy="${n1(y)}" r="${n1(a)}"/>`;
const ARTES = [
  (r) => { const x = r() < 0.5 ? 0 : 320, a = r(300, 230); return [0, 1, 2, 3, 4].map((i) => bola((i % 3) + 2, x, 180, a - i * r(50, 40))).join(''); }, // arcos num canto
  (r) => { const y = r(104, 78), x = r(230, 90); let serra = Array(6).fill(0); return bola(3, x, r(70, 50), r(44, 30)) + [2, 4, 2].map((cor, i) => { const k = r(30, 14), f = r(6); serra = serra.map((antes, j) => n1(Math.max(antes + 15, y + i * 26 + k * Math.sin(f + j * 1.9)))); return cheio(cor, `M0 180V${serra[0]}${serra.slice(1).map((v, j) => `C${j * 64 + 32} ${serra[j]} ${j * 64 + 32} ${v} ${(j + 1) * 64} ${v}`).join('')}V180Z`); }).join(''); }, // serras, uma na frente da outra
  (r) => { let s = ''; const l = 60; for (let i = 0; i < 6; i++) for (let j = 0; j < 3; j++) { const x = i * l - 20, y = j * l, q = (r(4) | 0) % 4, c = 2 + ((r(3) | 0) % 3), [a, b] = [[0, 0], [l, 0], [l, l], [0, l]][q], [d, e] = [[l, 0], [l, l], [0, l], [0, 0]][q], [f, g] = [[0, l], [0, 0], [l, 0], [l, l]][q]; s += cheio(c, `M${x + a} ${y + b}L${x + d} ${y + e}A${l} ${l} 0 0 1 ${x + f} ${y + g}Z`); } return s; }, // azulejo de quartos de roda
  (r) => { const x = r(220, 100), y = r(130, 60), n = 14, g = r(0.4); return Array.from({ length: n }, (_, i) => { const a = g + (i / n) * Math.PI * 2, b = a + Math.PI / n; return cheio(i % 2 ? 2 : 3, `M${n1(x)} ${n1(y)}L${n1(x + 400 * Math.cos(a))} ${n1(y + 400 * Math.sin(a))}L${n1(x + 400 * Math.cos(b))} ${n1(y + 400 * Math.sin(b))}Z`); }).join('') + bola(4, x, y, r(46, 30)); }, // raios
  (r) => { const x = r(130, 90), k = r(40, 10); return cheio(2, `M${n1(170 + k)} 0H320V180H${n1(110 + k)}Z`) + bola(3, x, 88, r(66, 52)) + cheio(4, `M${n1(x + 8)} 150L${n1(x + 120)} 150L${n1(x + 64)} ${n1(r(60, 40))}Z`); }, // roda, faixa e triângulo
  (r) => { const w = r(26, 18), g = r() < 0.5 ? 60 : -60; return Array.from({ length: 11 }, (_, i) => cheio([2, 0, 3, 0][i % 4], `M${n1(i * w * 1.7 - 40)} 180l${g} -180h${n1(w)}l${-g} 180z`)).join('').replaceAll('var(--k0)', 'none') + bola(4, r(240, 80), r(100, 70), r(38, 28)); }, // listras e uma roda
];
const ordem = new Map(); // nome -> vez: feitios iguais ficam longe um do outro
/** Cartaz de um jogo sem imagem: o mesmo nome dá sempre o mesmo desenho. `comNome` põe a faixa com o título embaixo. */
export function cartaz(nome, comNome) {
  if (!ordem.has(nome)) ordem.set(nome, ordem.size); const i = ordem.get(nome), n = ARTES.length, gira = (i + Math.floor(i / n)) % 4, arte = ARTES[i % n](sorteio(nome));
  return `<span class="cartaz__arte" aria-hidden="true" style="${[1, 2, 3, 4].map((i) => `--k${i}:var(--cartaz-${((i - 1 + gira) % 4) + 1})`).join(';')}"><svg viewBox="0 0 320 180" preserveAspectRatio="xMidYMid slice">${arte}</svg>${comNome ? `<b>${nome.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</b>` : ''}</span>`;
}
