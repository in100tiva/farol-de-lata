// Faz a textura da mesa de um tema: temas/<nome>/tecido.jpg, sem emenda nas bordas. Os parâmetros moram no tema.css:
//
//   --mesa: oklch(L C H)            a cor média; o texto é conferido contra ela
//   --tecido: feltro                feltro, papel, cortica, madeira, ardosia, metal ou lona
//   --tecido-forca: 1               quanto o relevo aparece (0,5 discreto, 1,5 bruto)
//   --tecido-grao: 1                tamanho do grão (2 é o dobro)
//   --tecido-semente: 7             outro número, outro pedaço do mesmo material
//   --tecido-outra: oklch(L C H)    o que aparece por baixo: metal nu na lasca, casca na cortiça (pode faltar)
//
//   node tecido.mjs [tema]          sem nome, faz o tema que textos.mjs usa. Precisa do ffmpeg.
//
// Tudo é desenhado com as coordenadas dando a volta no azulejo, por isso ele se repete sem costura.
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { leTema, leTextos } from './casa.mjs';

const nome = process.argv[2] ?? (await leTextos()).valor?.quadro.tema, { pasta, token } = leTema(nome);
const oklch = (t) => /^oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)/.exec(t)?.slice(1).map(Number);
const COR = oklch(token('--mesa')); if (!COR) { console.error(`Parei: em temas/${nome}/tema.css, --mesa precisa ser oklch(L C H), só com números. Exemplo: oklch(.3 .045 134)`); process.exit(1); }
const OUTRA = oklch(token('--tecido-outra', '')), FORCA = +token('--tecido-forca', 1), GRAO = +token('--tecido-grao', 1), N = 1024, TETO = 400 * 1024;
const lado = COR[0] < 0.6 ? 1 : -1; // para que lado vai a letra: clara em mesa escura, escura em mesa clara

let semente = +token('--tecido-semente', 7);
const sorte = () => { // mulberry32: a mesma semente dá sempre a mesma mesa
  semente = (semente + 0x6d2b79f5) | 0;
  let t = Math.imul(semente ^ (semente >>> 15), 1 | semente);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const entre = (a, b) => a + sorte() * (b - a), volta = (v) => ((v % N) + N) % N;

const luz = new Float32Array(N * N), outra = new Float32Array(N * N); // claro e escuro; quanto aparece a outra cor
const cada = (f, campo = luz) => { for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) campo[y * N + x] += f(x, y); };
const pinga = (x, y, v, campo = luz) => {
  const x0 = Math.floor(x), y0 = Math.floor(y), fx = x - x0, fy = y - y0;
  for (const [i, j, p] of [[0, 0, (1 - fx) * (1 - fy)], [1, 0, fx * (1 - fy)], [0, 1, (1 - fx) * fy], [1, 1, fx * fy]]) campo[volta(y0 + j) * N + volta(x0 + i)] += v * p;
};
/** Ruído macio que dá a volta no azulejo, com nx por ny células. */
const ruido = (nx, ny = nx) => {
  const g = Float32Array.from({ length: nx * ny }, () => sorte() * 2 - 1), s = (t) => t * t * (3 - 2 * t), em = (i, j) => g[(j % ny) * nx + (i % nx)];
  return (x, y) => { const u = (volta(x) / N) * nx, v = (volta(y) / N) * ny, i = u | 0, j = v | 0, a = s(u - i), b = s(v - j); return (em(i, j) * (1 - a) + em(i + 1, j) * a) * (1 - b) + (em(i, j + 1) * (1 - a) + em(i + 1, j + 1) * a) * b; };
};
const manchas = (l) => l.forEach(([nx, forca, ny]) => { const r = ruido(nx, ny); cada((x, y) => forca * r(x, y)); });
/** Um risco que some nas duas pontas. `curva` entorta; `campo` diz se ele clareia ou mostra a outra cor. */
const risco = (comprimento, forca, { curva = 0, angulo = sorte() * Math.PI * 2, x = sorte() * N, y = sorte() * N, campo = luz } = {}) => {
  let a = angulo, k = (sorte() - 0.5) * curva;
  for (let p = 0; p < comprimento; p += 0.7) { pinga(x, y, forca * 0.7 * Math.sin((Math.PI * p) / comprimento), campo); x += Math.cos(a) * 0.7; y += Math.sin(a) * 0.7; a += k; k += (sorte() - 0.5) * curva * 0.025; }
};
const vezes = (n, f) => { for (let i = 0; i < n; i++) f(i); };

const MATERIA = {
  // o pelo assentado para um lado e para o outro, e as fibras por cima
  feltro() {
    manchas([[3, 0.004], [8, 0.008], [21, 0.012], [64, 0.01]]);
    vezes(130000 / GRAO, () => risco(entre(10, 40) * GRAO, (sorte() < 0.52 ? -1 : 1) * entre(0.01, 0.029), { curva: 0.16 }));
    vezes(5200 / GRAO, () => risco(entre(24, 70) * GRAO, entre(0.024, 0.058), { curva: 0.12 }));
    return 160;
  },
  papel() {
    manchas([[2, 0.005], [5, 0.004], [Math.round(90 / GRAO), 0.006], [Math.round(300 / GRAO), 0.012], [Math.round(512 / GRAO), 0.014]]);
    vezes(5000 / GRAO, () => risco(entre(12, 46) * GRAO, (sorte() < 0.6 ? -1 : 1) * entre(0.006, 0.02), { curva: 0.1 }));
    vezes(150, () => risco(entre(3, 9) * GRAO, -entre(0.05, 0.12), { curva: 0.3 })); // cisco de polpa
    return 0;
  },
  // grãos encostados, cada um de um tom, com a fresta escura entre eles
  cortica() {
    const C = Math.round(76 / GRAO), L = N / C, grao = Array.from({ length: C * C }, () => { const casca = sorte() < 0.08 ? entre(0.4, 1) : 0; return { x: sorte(), y: sorte(), v: entre(-0.02, 0.05) * -lado - casca * 0.06, casca, fresta: entre(0.1, 0.9) }; }), torto = [ruido(150), ruido(150)];
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
      const u = (x + torto[0](x, y) * L * 0.5) / L, v = (y + torto[1](x, y) * L * 0.5) / L, i = Math.floor(u), j = Math.floor(v); let a = 9, b = 9, dono;
      for (let q = -1; q < 2; q++) for (let p = -1; p < 2; p++) { const g = grao[((j + q + C) % C) * C + ((i + p + C) % C)], d = Math.hypot(i + p + g.x - u, j + q + g.y - v); if (d < a) { b = a; a = d; dono = g; } else if (d < b) b = d; }
      luz[y * N + x] += dono.v - Math.max(0, 0.12 - (b - a)) * dono.fresta; outra[y * N + x] += dono.casca;
    }
    manchas([[4, 0.01], [180, 0.02], [400, 0.022]]); vezes(2600 / GRAO, () => risco(entre(2, 7), -entre(0.03, 0.09), { curva: 0.3 })); return -30;
  },
  // veio comprido na horizontal: anéis tortos, fibra fina e poro
  madeira() {
    const K = Math.round(11 / GRAO), dobra = ruido(2, 5), treme = ruido(5, 40), forte = ruido(3, 9);
    cada((x, y) => { const f = (y / N) * K + dobra(x, y) * 1.3 + treme(x, y) * 0.12, anel = f - Math.floor(f); return (anel < 0.82 ? anel * 0.05 : (1 - anel) * 0.23) * (0.7 + forte(x, y) * 0.5) - 0.022; });
    manchas([[3, 0.012, 14], [9, 0.016, 380], [22, 0.014, 512]]);
    vezes(15000 / GRAO, () => risco(entre(8, 46) * GRAO, -entre(0.018, 0.05), { angulo: entre(-0.03, 0.03) }));
    return 60;
  },
  // pedra lisa com giz mal apagado: passadas largas de pano, poeira e arranhão
  ardosia() {
    manchas([[3, 0.012], [12, 0.008], [Math.round(420 / GRAO), 0.014]]); cada(() => -0.018);
    vezes(30, () => { const angulo = entre(-0.6, 0.6), x = sorte() * N, y = sorte() * N, curva = entre(-0.008, 0.008), largo = entre(40, 95) * GRAO, cheio = entre(0.4, 1); vezes(largo * 1.5, () => { const d = entre(-0.5, 0.5) * largo; risco(entre(200, 460), entre(0.004, 0.028) * cheio, { angulo, curva, x: x - Math.sin(angulo) * d + entre(-30, 30), y: y + Math.cos(angulo) * d }); }); });
    vezes(5200, () => pinga(sorte() * N, sorte() * N, entre(0.03, 0.14)));
    vezes(60, () => risco(entre(60, 330), (sorte() < 0.6 ? -1 : 1) * entre(0.02, 0.05), { curva: 0.004 }));
    return 0;
  },
  // chapa: pintada, com lasca e arranhão mostrando a outra cor; sem outra cor, só escovada
  metal() {
    if (!OUTRA) { manchas([[3, 0.012, 260], [6, 0.02, 1024], [2, 0.012]]); vezes(900, () => risco(entre(80, 500), (sorte() < 0.5 ? -1 : 1) * entre(0.006, 0.02), { angulo: entre(-0.02, 0.02) })); return 0; }
    manchas([[2, 0.012], [6, 0.009], [Math.round(170 / GRAO), 0.007], [512, 0.006]]);
    const borda = ruido(150), miudo = ruido(420);
    vezes(26, () => { const cx = sorte() * N, cy = sorte() * N, muitas = 1 + Math.floor(sorte() * 4); vezes(muitas, () => { const x0 = cx + entre(-34, 34) * GRAO, y0 = cy + entre(-34, 34) * GRAO, r = 2.6 * GRAO * sorte() ** 2 + 0.8, a = entre(0.5, 1.5);
      for (let y = Math.floor(y0 - r * 2); y < y0 + r * 2; y++) for (let x = Math.floor(x0 - r * 2); x < x0 + r * 2; x++) { const d = Math.hypot((x - x0) * a, y - y0) / r + borda(x, y) * 0.42 + miudo(x, y) * 0.2, i = volta(y) * N + volta(x); if (d < 0.8) outra[i] = 1; else if (d < 1.12) luz[i] -= 0.05; } }); }); // a tinta faz sombra na beira da lasca
    vezes(70, () => risco(entre(20, 300) * GRAO, entre(0.15, 0.7), { curva: 0.003, campo: outra }));
    vezes(260, () => risco(entre(20, 160), (sorte() < 0.6 ? 1 : -1) * entre(0.008, 0.02), { curva: 0.004 }));
    vezes(5000, () => pinga(sorte() * N, sorte() * N, entre(0.008, 0.05))); return 0;
  },
  // trama: um fio por cima, um por baixo, com fio mais grosso aqui e ali
  lona() {
    const P = Math.max(4, 2 ** Math.round(Math.log2(8 * GRAO))), n = N / P, tom = [0, 1].map(() => Float32Array.from({ length: n }, () => entre(-0.014, 0.014) + (sorte() < 0.06 ? 0.018 : 0))), falha = [ruido(24, 512), ruido(512, 24)];
    cada((x, y) => { const i = (x / P) | 0, j = (y / P) | 0, u = (x % P) / P - 0.5 + 0.5 / P, v = (y % P) / P - 0.5 + 0.5 / P, deitado = (i + j) & 1, cruzado = deitado ? v : u, longo = deitado ? u : v;
      return Math.cos(cruzado * Math.PI) * 0.05 - 0.034 - longo * longo * 0.07 + tom[deitado][deitado ? j : i] + falha[deitado](x, y) * 0.009; });
    manchas([[3, 0.008], [9, 0.006]]); return 0;
  },
};
const material = token('--tecido'), desenha = MATERIA[material];
if (!desenha) { console.error(`Parei: em temas/${nome}/tema.css, --tecido é "${material}". Vale: ${Object.keys(MATERIA).join(', ')}.`); process.exit(1); }
const giro = desenha(); // quanto o matiz anda entre o claro e o escuro

const canal = (v) => { const s = v <= 0.0031308 ? 12.92 * v : 1.055 * Math.max(v, 0) ** (1 / 2.4) - 0.055; return Math.max(0, Math.min(255, Math.round(s * 255))); };
const lab = (L, C, H) => [L, C * Math.cos((H * Math.PI) / 180), C * Math.sin((H * Math.PI) / 180)];
/** Do lado da letra o relevo é amansado, para ela ter 4,5:1 até em cima do grão mais forte. */
const amansa = (v) => { const s = v * lado, m = s > 0.02 ? 0.02 + (s - 0.02) * 0.4 : s; return lado * Math.max(-0.075, Math.min(0.05, m)); };
const dados = Buffer.alloc(N * N * 3), base = OUTRA && lab(...OUTRA);
for (let i = 0; i < N * N; i++) {
  const v = amansa(luz[i] * FORCA); let [L, a, b] = lab(COR[0] + v, COR[1] * (1 + v * 2), COR[2] - v * giro);
  if (base) { const k = Math.min(1, outra[i]) * 0.62; L += (base[0] + v - L) * k; a += (base[1] - a) * k; b += (base[2] - b) * k; }
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  dados[i * 3] = canal(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s); dados[i * 3 + 1] = canal(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s); dados[i * 3 + 2] = canal(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s);
}

const saida = path.join(pasta, 'tecido.jpg');
for (let q = 3; ; q++) {
  execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', `${N}x${N}`, '-i', '-', '-q:v', String(q), saida], { input: dados });
  const peso = fs.statSync(saida).size;
  if (peso <= TETO) { console.log(`ok     temas/${nome}/tecido.jpg: ${material}, ${N}×${N}, ${Math.round(peso / 1024)} KB`); break; }
  if (q > 24) throw new Error('não coube em 400 KB: baixe --tecido-forca ou aumente --tecido-grao');
}
