// O mapa de dois eixos: mede cada nome na letra do tema e assenta capas e nomes perto dos seus pontos, sem cobrir
// ninguém. Tudo é resolvido na montagem: a página só recebe as posições prontas.
import fs from 'node:fs';
import zlib from 'node:zlib';

/** Largura de um texto, em pixels, lida das tabelas da própria fonte (woff2 ou ttf). */
export function medidor(arquivo, tamanho) {
  const b = fs.readFileSync(arquivo), t = {};
  if (b.toString('latin1', 0, 4) === 'wOF2') { // cabeçalho, lista de tabelas em números de tamanho variável, e um brotli só
    const NOMES = 'cmap head hhea hmtx maxp name OS/2 post cvt_ fpgm glyf loca prep CFF_ VORG EBDT EBLC gasp hdmx kern LTSH PCLT VDMX vhea vmtx BASE GDEF GPOS GSUB'.split(' ');
    let p = 48; const varia = () => { let v = 0, x; do { x = b[p++]; v = v * 128 + (x & 127); } while (x & 128); return v; }, lista = [];
    for (let i = 0; i < b.readUInt16BE(12); i++) {
      const f = b[p++], n = f & 63, nome = n === 63 ? b.toString('latin1', p, (p += 4)) : NOMES[n] ?? `#${n}`, cheio = varia(), muda = /^(glyf|loca)$/.test(nome) ? f >> 6 !== 3 : f >> 6 !== 0;
      lista.push([nome, muda ? varia() : cheio, nome === 'hmtx' && muda]);
    }
    const d = zlib.brotliDecompressSync(b.subarray(p, p + b.readUInt32BE(20))); let onde = 0;
    for (const [nome, n, muda] of lista) { t[nome] = d.subarray(onde + (muda ? 1 : 0), onde + n); onde += n; } // o hmtx encurtado começa por um byte de aviso
    t.passo = lista.some(([nome, , muda]) => nome === 'hmtx' && muda) ? 2 : 4;
  } else {
    for (let i = 0; i < b.readUInt16BE(4); i++) { const p = 12 + i * 16; t[b.toString('latin1', p, p + 4)] = b.subarray(b.readUInt32BE(p + 8), b.readUInt32BE(p + 8) + b.readUInt32BE(p + 12)); }
    t.passo = 4;
  }
  const { cmap: c, hmtx } = t, em = t.head.readUInt16BE(18), medidos = t.hhea.readUInt16BE(34);
  let s = -1; for (let i = 0; i < c.readUInt16BE(2); i++) { const o = c.readUInt32BE(8 + i * 8); if (c.readUInt16BE(o) === 4) s = o; }
  const n = c.readUInt16BE(s + 6) / 2, le = (o) => c.readUInt16BE(s + o);
  const glifo = (u) => { for (let i = 0; i < n; i++) if (u <= le(14 + i * 2)) {
    const de = le(16 + n * 2 + i * 2), delta = le(16 + n * 4 + i * 2), o = 16 + n * 6 + i * 2, salto = le(o); if (u < de) return 0;
    return salto ? (le(o + salto + (u - de) * 2) + delta) & 65535 : (u + delta) & 65535; } return 0; };
  return (texto) => ([...texto].reduce((w, x) => w + hmtx.readUInt16BE(Math.min(glifo(x.codePointAt(0)), medidos - 1) * t.passo), 0) * tamanho) / em;
}

/** Assenta capas e nomes: cada um perto do seu ponto, sem cobrir ninguém e sem encostar nos eixos (`ex`, `ey`).
 *  Cada nome tem uma lista de lugares possíveis, já com o custo do que não muda (tamanho do fio, alfinete dos
 *  outros). A busca escolhe a combinação. A semente é fixa: o mesmo dado dá o mesmo desenho. Devolve os itens com o
 *  lugar de cada um e a lista do que não coube. */
export function assenta(itens, W, H, ex, ey, presos, vezes) {
  const erros = []; let semente = 9; const acaso = (n) => Math.floor((semente = (semente * 48271) % 2147483647) / 2147483647 * n);
  const caixa = (x, y, w, h) => [x - w / 2, y - h / 2, x + w / 2, y + h / 2], bate = (a, b, f) => a[0] - f < b[2] && a[2] + f > b[0] && a[1] - f < b[3] && a[3] + f > b[1];
  // o fio passa por cima da caixa? (Liang e Barsky). Quase sempre ele está longe dela, e a primeira linha basta
  const corta = (a, b, c, d, r) => { if (Math.max(a, c) < r[0] || Math.min(a, c) > r[2] || Math.max(b, d) < r[1] || Math.min(b, d) > r[3]) return false;
    let de = 0, ate = 1; for (const [p, q] of [[a - c, a - r[0]], [c - a, r[2] - a], [b - d, b - r[1]], [d - b, r[3] - b]]) { if (!p) { if (q < 0) return false; } else if (p < 0) de = Math.max(de, q / p); else ate = Math.min(ate, q / p); } return de < ate; };
  const lado = (a, b, p, q, x, y) => (p - a) * (y - b) - (q - b) * (x - a);
  const cruza = (n, a, m, b) => lado(n.ax, n.ay, a.x, a.y, m.ax, m.ay) * lado(n.ax, n.ay, a.x, a.y, b.x, b.y) < 0 && lado(m.ax, m.ay, b.x, b.y, n.ax, n.ay) * lado(m.ax, m.ay, b.x, b.y, a.x, a.y) < 0;
  const PROIBIDO = 20000; // cobrir nome ou alfinete: a conferência do fim não deixa passar. Encostar é só feio
  const alcance = (n) => (n.capa ? 90 : 64), todos = itens.map((_, i) => i);
  const aoAlcance = itens.map((n, i) => todos.filter((j) => { const m = itens[j], a = alcance(n) + alcance(m); return j !== i && Math.abs(n.ax - m.ax) < (n.w + m.w) / 2 + a && Math.abs(n.ay - m.ay) < (n.h + m.h) / 2 + a; }));
  const lugares = itens.map((n) => {
    const l = [], passo = n.capa ? 9 : 6, ALCANCE = alcance(n);
    for (let cy = n.ay - n.h / 2 - ALCANCE; cy <= n.ay + n.h / 2 + ALCANCE; cy += passo) for (let cx = n.ax - n.w / 2 - ALCANCE; cx <= n.ax + n.w / 2 + ALCANCE; cx += passo) {
      const r = caixa(cx, cy, n.w, n.h);
      if (r[0] < 2 || r[1] < 2 || r[2] > W - 2 || r[3] > H - 2 || presos.some((p) => bate(r, p, 4))) continue;
      // ninguém atravessa eixo, e ninguém troca de canto
      if ((cx - ex) * (n.ax - ex) < 0 || (cy - ey) * (n.ay - ey) < 0 || (r[0] < ex + 5 && r[2] > ex - 5) || (r[1] < ey + 5 && r[3] > ey - 5)) continue;
      const x = Math.max(r[0], Math.min(r[2], n.ax)), y = Math.max(r[1], Math.min(r[3], n.ay)), f = Math.hypot(x - n.ax, y - n.ay);
      if (n.capa ? n.ax > r[0] + 4 && n.ax < r[2] - 4 && n.ay > r[1] + 4 && n.ay < r[3] - 4 : f < 9) continue; // o alfinete fica na beira da capa, e nunca em cima de um nome
      let c = f * 2 + (f / 14) ** 3 + Math.hypot(cx - n.ax, cy - n.ay) * 0.1; // fio comprido custa cada vez mais
      for (const p of presos) if (corta(n.ax, n.ay, x, y, p)) c += 500;
      for (const m of itens) if (m !== n) { const alfinete = caixa(m.ax, m.ay, 15, 15); if (bate(r, caixa(m.ax, m.ay, 8, 8), 0)) c += PROIBIDO; else if (bate(r, alfinete, 1)) c += 1400; else if (corta(n.ax, n.ay, x, y, alfinete)) c += 2000; } // fio em cima do alfinete de outro: ninguém sabe de quem é o nome
      l.push({ r, x, y, c });
    }
    if (!l.length) erros.push(`concorrentes.mapa: não sobrou lugar para o nome de "${n.nome}". Dê a ele um nome curto em textos.mjs (vizinhos.curtos) ou afaste o ponto dele da beira e do eixo.`);
    return l.sort((a, b) => a.c - b.c);
  });
  if (erros.length) return [[], erros];
  const par = (n, a, m, b) => (!bate(a.r, b.r, 5) ? 0 : bate(a.r, b.r, 0) ? PROIBIDO : 3000) + (corta(n.ax, n.ay, a.x, a.y, b.r) ? 500 : 0) + (corta(m.ax, m.ay, b.x, b.y, a.r) ? 500 : 0) + (cruza(n, a, m, b) ? 400 : 0);
  const custo = (i, a, e, teto) => { let c = a.c; for (const j of aoAlcance[i]) { if (c >= teto) break; c += par(itens[i], a, itens[j], e[j]); } return c; };
  const desce = (e, quais) => { // cada um vai para o melhor lugar que tem, até ninguém querer se mexer
    for (let mudou = true, k = 0; mudou && k < 8; k++) { mudou = false; for (const i of quais) { let melhor = custo(i, e[i], e, Infinity); for (const a of lugares[i]) { if (a.c >= melhor) break; const c = custo(i, a, e, melhor); if (c < melhor) { melhor = c; e[i] = a; mudou = true; } } } }
    return itens.reduce((s, n, i) => s + e[i].c + aoAlcance[i].reduce((t, j) => (j > i ? t + par(n, e[i], itens[j], e[j]) : t), 0), 0);
  };
  const vizinhanca = itens.map((c) => todos.toSorted((a, b) => Math.hypot(itens[a].ax - c.ax, itens[a].ay - c.ay) - Math.hypot(itens[b].ax - c.ax, itens[b].ay - c.ay)).slice(0, 9));
  const algum = (f) => itens.some((n, i) => itens.some((_, j) => j !== i && f(n, fica[i], fica[j], itens[j])));
  const coberto = () => algum((n, a, b, m) => bate(a.r, b.r, 0) || bate(a.r, caixa(m.ax, m.ay, 8, 8), 0)), riscado = () => algum((n, a, b) => corta(n.ax, n.ay, a.x, a.y, b.r));
  let fica = null, menorCusto = Infinity;
  // a busca às vezes para num beco, e tenta de novo saindo de outro lugar. Nome coberto não passa; fio em cima de nome é só feio, e quatro saídas bastam
  for (let vez = 0; vez < vezes && (!fica || coberto() || (vez < 4 && riscado())); vez++) {
    let aqui = lugares.map((l) => l[vez && acaso(Math.min(200, l.length))]), custoAqui = desce(aqui, todos);
    // empurra três vizinhos para longe e deixa a redondeza assentar de novo; no começo aceita piorar um pouco
    for (let k = 0, VEZES = 1200; k < VEZES; k++) {
      const e = [...aqui], perto = vizinhanca[acaso(itens.length)];
      for (let q = 0; q < 3; q++) { const i = perto[acaso(perto.length)]; e[i] = lugares[i][acaso(Math.min(500, lugares[i].length))]; }
      const c = desce(e, perto); if (c < custoAqui + 200 * (1 - k / VEZES)) { aqui = e; custoAqui = c; } if (c < menorCusto) { menorCusto = c; fica = e; }
    }
  }
  const conserto = 'Separe os pontos em concorrentes.mapa, dê nome curto em textos.mjs (vizinhos.curtos) ou tire capas (vizinhos.capas).';
  itens.forEach((n, i) => itens.forEach((m, j) => {
    if (j > i && bate(fica[i].r, fica[j].r, 0)) erros.push(`no mapa, "${n.nome}" cobre "${m.nome}". ${conserto}`);
    if (j !== i && bate(fica[i].r, caixa(m.ax, m.ay, 8, 8), 0)) erros.push(`no mapa, "${n.nome}" cobre o alfinete de "${m.nome}". ${conserto}`);
  }));
  return [itens.map((n, i) => ({ ...n, l: Math.round(fica[i].r[0]), t: Math.round(fica[i].r[1]) })), erros];
}
