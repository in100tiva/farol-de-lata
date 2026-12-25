// Fotografa o nosso jogo para o quadro e, no fim, monta o quadro de novo.
//
//   node fotos.mjs              tira só as que faltam em fotos/
//   node fotos.mjs capa noite   tira de novo estas
//   node fotos.mjs tudo         tira todas de novo
//
// Cada receita de fotos.json vira uma chamada do jogo, sem janela: --foto <png> --tam LxA e as opções dela. Receita sem
// opções é foto posta à mão em fotos/<nome>.jpg, e com "recorte" só aquele pedaço dela fica: é a lupa de uma foto grande,
// sem mexer na câmera do jogo. Precisa do jogo compilado e do ffmpeg.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { AQUI, CASA, leJson } from './casa.mjs';
import { valida } from './validar.mjs';

const LARGURA_MAX = 1280, TOTAL_MAX = 8; // pixels e MB: acima disso o quadro demora a abrir e não fica mais nítido
const para = (m) => { console.error(`Parei: ${m}`); process.exit(1); };
const roda = (programa, args) => { const r = spawnSync(programa, args, { encoding: 'utf8' }); return r.status === 0 ? '' : `${r.error?.message ?? ''}${r.stdout ?? ''}${r.stderr ?? ''}`.trim() || `saiu com código ${r.status}`; };

const { valor: receitas, erro } = leJson(path.join(CASA, 'fotos.json')), erros = erro ? [erro] : valida('fotos', receitas); if (erros.length) para(`fotos.json: ${erros.join('\n')}`);
const pedidas = process.argv.slice(2), estranha = pedidas.find((n) => n !== 'tudo' && !receitas.some((r) => r.nome === n)); if (estranha) para(`não há receita "${estranha}" em fotos.json. As que existem: ${receitas.map((r) => r.nome).join(', ')}.`);
const DESTINO = path.join(CASA, 'fotos'), saida = (r) => path.join(DESTINO, `${r.nome}.jpg`), quero = receitas.filter((r) => (pedidas.length && !pedidas.includes('tudo') ? pedidas.includes(r.nome) : pedidas.length || !fs.existsSync(saida(r))));

/** O jogo: ferramentas/projeto.mjs, na raiz do projeto, diz onde ele é compilado. Vale o mais novo. */
async function achaJogo() {
  const projeto = path.join(AQUI, '..', '..', 'ferramentas', 'projeto.mjs'); if (!fs.existsSync(projeto)) para('o jogo ainda não existe (não há ferramentas/projeto.mjs na raiz). Até lá, o quadro mostra o esboço de cada foto.');
  const { ALVO, PROGRAMA } = await import(pathToFileURL(projeto).href), quando = (p) => fs.statSync(p).mtime;
  const exe = ['debug', 'release', 'olhar'].map((p) => path.join(ALVO, p, PROGRAMA)).filter((p) => fs.existsSync(p)).sort((a, b) => quando(b) - quando(a))[0] ?? para('o jogo não está compilado: cargo build -p jogo');
  console.log(`Programa: ${exe} (${quando(exe).toLocaleString('pt-BR')})`); return exe;
}

const tirar = quero.filter((r) => r.opcoes), jogo = tirar.length && await achaJogo(), RASCUNHO = fs.mkdtempSync(path.join(os.tmpdir(), 'fotos-do-quadro-'));
process.once('exit', () => fs.rmSync(RASCUNHO, { recursive: true, force: true }));
fs.mkdirSync(DESTINO, { recursive: true });
for (const r of tirar) {
  const png = path.join(RASCUNHO, `${r.nome}.png`), args = ['--foto', png, '--tam', r.tam.join('x'), ...r.opcoes.split(/\s+/).filter(Boolean)];
  const [x, y, l, a] = r.recorte ?? [], corte = r.recorte ? `crop=${l}:${a}:${x}:${y},` : '';
  const mau = roda(jogo, args) || (fs.existsSync(png) ? roda('ffmpeg', ['-v', 'error', '-y', '-i', png, '-vf', `${corte}scale='min(${LARGURA_MAX},iw)':-2:flags=lanczos`, '-q:v', '4', saida(r)]) : 'o jogo saiu sem gravar a foto');
  if (mau) para(`a foto "${r.nome}" falhou (${r.opcoes}):\n${mau}`); console.log(`fotos/${r.nome}.jpg`);
}

const aMao = quero.filter((r) => !r.opcoes && !fs.existsSync(saida(r))).map((r) => r.nome), sobra = fs.readdirSync(DESTINO).filter((f) => !receitas.some((r) => `${r.nome}.jpg` === f)), mb = fs.readdirSync(DESTINO).reduce((s, f) => s + fs.statSync(path.join(DESTINO, f)).size, 0) / 1048576;
if (aMao.length) console.log(`Para pôr à mão em fotos/: ${aMao.join(', ')}`);
if (sobra.length) console.log(`Em fotos/ e em nenhuma receita: ${sobra.join(', ')}. Apague se não servem mais.`);
console.log(`Tiradas agora: ${tirar.length}. A pasta tem ${mb.toFixed(1).replace('.', ',')} MB${mb > TOTAL_MAX ? `. Passou de ${TOTAL_MAX} MB: diminua o --tam das maiores` : ''}`);
await import('./montar.mjs');
