// As imagens que os dados citam, lado a lado, cada uma com o que devia mostrar. Endereço que responde não prova nada: a
// foto pode ser de outra coisa, ou um cartaz com prêmios e notas por cima da cena.
//
//   node provas/imagens.mjs            todos os arquivos de dados
//   node provas/imagens.mjs arte       só estes
//
// As folhas vão para rascunho/imagens/. Fundo vermelho é imagem que não carregou.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { AQUI, CASA, leJson } from '../casa.mjs';
import { abre, desliga } from './navegador.mjs';

const PASTA = path.join(AQUI, 'rascunho', 'imagens'), COLUNAS = 4, POR_FOLHA = 20, L = 396;
const pedidos = process.argv.slice(2), nomes = pedidos.length ? pedidos : fs.readdirSync(path.join(CASA, 'dados')).map((f) => path.parse(f).name);
const limpo = (t) => String(t ?? '').replace(/[&<>]/g, (c) => `&#${c.charCodeAt(0)};`);

/** Todo endereço em `imagem`, `imagens` ou `capa`, com o lugar no arquivo e o que o texto promete. */
function citadas(v, onde = '') {
  if (!v || typeof v !== 'object') return [];
  if (Array.isArray(v)) return v.flatMap((x, i) => citadas(x, `${onde}[${i}]`));
  const nome = v.titulo ?? v.nome ?? v.jogo, diz = v.licao ?? v.como_funciona ?? v.o_que_e ?? v.visual ?? v.faz;
  return Object.entries(v).flatMap(([k, x]) => {
    const aqui = onde ? `${onde}.${k}` : k;
    if (!['imagem', 'imagens', 'capa'].includes(k)) return citadas(x, aqui);
    return [x].flat().filter(Boolean).map((url, i) => ({ url, onde: Array.isArray(x) ? `${aqui}[${i}]` : aqui, nome, diz: k === 'capa' ? 'a capa da loja' : v.como_funciona ?? diz }));
  });
}

fs.mkdirSync(PASTA, { recursive: true });
for (const nome of nomes) {
  const { valor, erro } = leJson(path.join(CASA, 'dados', `${nome}.json`)), l = erro ? [] : citadas(valor);
  if (erro) { console.error(`Parei: dados/${nome}.json: ${erro}`); process.exitCode = 1; break; }
  for (let k = 0; k * POR_FOLHA < l.length; k++) {
    const parte = l.slice(k * POR_FOLHA, (k + 1) * POR_FOLHA), pagina = path.join(PASTA, `${nome}-${k + 1}.html`), foto = pagina.replace('.html', '.jpg');
    fs.writeFileSync(pagina, `<!doctype html><meta charset="utf-8"><meta name="referrer" content="no-referrer"><style>*{margin:0;box-sizing:border-box}body{padding:4px;background:#161616;color:#eee;font:13px/1.25 "Segoe UI",sans-serif;display:grid;grid-template-columns:repeat(${COLUNAS},${L}px);gap:4px}img{display:block;width:${L}px;height:222px;object-fit:contain;background:#000}img.ruim{background:#a22}p{height:50px;overflow:hidden;padding:2px 4px}b{color:#fc8}</style>${parte.map((c) => `<figure><img src="${limpo(c.url)}" onerror="this.className='ruim'"><p><b>${limpo(c.onde)}</b> ${limpo(c.nome)}: ${limpo(c.diz)}</p></figure>`).join('')}`);
    const p = await abre({ url: pathToFileURL(pagina).href, w: COLUNAS * (L + 4) + 4, h: Math.ceil(parte.length / COLUNAS) * 276 + 8 });
    const ruins = await p.js(`[...document.images].map((i, k) => (i.naturalWidth ? -1 : k)).filter((k) => k >= 0)`);
    await p.foto(foto); await p.fecha(); fs.rmSync(pagina);
    console.log(`rascunho/imagens/${nome}-${k + 1}.jpg: ${parte.length} imagens${ruins.length ? `. Não carregou: ${ruins.map((i) => parte[i].onde).join(', ')}` : ''}`);
  }
}
await desliga();
