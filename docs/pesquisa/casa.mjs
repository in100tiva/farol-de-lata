// Onde mora cada coisa. O que é deste jogo (dados/, textos.mjs, fotos.json, fotos/, desenhos.svg) fica ao lado
// do molde. Enquanto não existe nada disso, vale a pasta exemplo, que tem os mesmos arquivos de um jogo inventado.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export const AQUI = path.dirname(fileURLToPath(import.meta.url));
const temJogo = ['dados', 'textos.mjs'].some((n) => fs.existsSync(path.join(AQUI, n)));
export const CASA = temJogo ? AQUI : path.join(AQUI, 'exemplo');
export const DESENHO = temJogo ? path.join(AQUI, '..', 'desenho.md') : path.join(CASA, 'desenho.md');
/** "exemplo/fotos.json" ou "fotos.json": como falar do arquivo para quem vai consertar. */
export const nomeDe = (arquivo) => path.relative(AQUI, arquivo).replaceAll('\\', '/');

export const existe = (...p) => fs.existsSync(path.join(...p));
export const le = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/^\uFEFF/, '').replace(/\r/g, '');
/** Lê um JSON; se ele não abre, devolve o motivo com linha e coluna em `erro`. */
export function leJson(arquivo) {
  try { return { valor: JSON.parse(le(arquivo)) }; } catch (e) { return { erro: e.code === 'ENOENT' ? 'o arquivo não existe' : `o JSON não abre: ${e.message}` }; }
}
const tokens = (nome) => [...le(AQUI, 'temas', nome, 'tema.css').replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/(?<![\w-])(--[\w-]+)\s*:/g)].map((m) => m[1]);
/** Os tokens que o arte-final define e este tema não: cor que falta vira texto invisível, sem erro nenhum. */
export const faltaNoTema = (nome) => { const ha = tokens(nome); return tokens('arte-final').filter((t) => !ha.includes(t)); };
/** Um tema: a pasta, o texto do tema.css e um leitor de token. Se falta token, para e diz qual. */
export function leTema(nome) {
  const pasta = path.join(AQUI, 'temas', String(nome)), para = (m) => { console.error(`Parei: ${m}`); process.exit(1); };
  if (!existe(pasta, 'tema.css')) para(`não há temas/${nome}/tema.css. Os temas que existem: ${fs.readdirSync(path.join(AQUI, 'temas')).join(', ')}. O do quadro é escolhido em textos.mjs (quadro.tema).`);
  const falta = faltaNoTema(nome); if (falta.length) para(`temas/${nome}/tema.css não define ${falta.join(', ')}. Todo tema define os mesmos nomes de temas/arte-final/tema.css.`);
  const css = le(pasta, 'tema.css');
  return { pasta, css, token: (t, padrao) => new RegExp(`(?<![\\w-])${t}:\\s*([^;]+);`).exec(css)?.[1].trim() ?? padrao ?? para(`temas/${nome}/tema.css não tem ${t}.`) };
}
/** textos.mjs vira um objeto comum, com as seções como chaves. */
export async function leTextos(arquivo = path.join(CASA, 'textos.mjs')) {
  if (!fs.existsSync(arquivo)) return { erro: 'o arquivo não existe' };
  try { return { valor: { ...await import(pathToFileURL(arquivo).href) } }; } catch (e) { return { erro: `o módulo não abre: ${e.message}` }; }
}
