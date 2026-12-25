// Fotografa o quadro para o olho: cada seção em duas janelas, a mesa inteira, cartão, etiqueta, busca, fontes, lista,
// teclas, marcadas, a coluna do celular e a mesa sem internet. Prova automática não vê feiura: abra as fotos.
//
//   node provas/olhar.mjs                    tudo
//   node provas/olhar.mjs vizinhos jogo-2    só estas seções, para rever um conserto ("tudo" é a mesa inteira)
//
// As fotos vão para rascunho/olhar/, com a largura da janela no nome.
import path from 'node:path';
import { AQUI } from '../casa.mjs';
import { abre, desliga, dorme } from './navegador.mjs';

const so = process.argv.slice(2), PASTA = path.join(AQUI, 'rascunho', 'olhar'), queixas = new Set(); let n = 0;
const tira = async (p, nome) => { await p.foto(path.join(PASTA, `${nome}.jpg`)); console.log(`${nome}.jpg`); n++; };
const imagens = (p) => p.js(`Promise.race([Promise.all([...document.images].filter((i) => !i.complete).map((i) => new Promise((r) => { i.onload = i.onerror = r; }))), new Promise((r) => setTimeout(r, 12000))]).then(() => 1)`);
const paineis = (p) => p.js(`[...document.querySelectorAll('.pano')].map((e) => e.id)`);
const acaba = async (p) => { p.erros().forEach((e) => queixas.add(e)); await p.js('localStorage.clear()'); await p.fecha(); };
/** O cartão mais cheio de cada tipo: o da pesquisa e o do nosso jogo. */
const cheio = (p, nosso) => p.js(`Object.entries(DADOS.pecas).filter(([id, x]) => !!x.nosso === ${nosso} && document.querySelector('#mundo .abre[data-peca="' + id + '"]')).sort((a, b) => JSON.stringify(b[1]).length - JSON.stringify(a[1]).length)[0]?.[0]`);
/** Marca a primeira peça de cada painel. */
const marca = (p) => p.js(`(() => { for (const e of document.querySelectorAll('.pano')) { e.querySelector('.peca .abre')?.click(); document.querySelector('#folha .marcar')?.click(); document.querySelector('#folha .fechar')?.click(); } })()`);

for (const [w, h] of [[1920, 1080], [1366, 768]]) {
  const p = await abre({ w, h, calma: true }), ids = ['tudo', ...await paineis(p)]; await imagens(p);
  for (const id of ids.filter((x) => !so.length || so.includes(x))) { await p.vai(id); await tira(p, `${w}-${id}`); }
  if (!so.length) {
    for (const nosso of [false, true]) { const id = await cheio(p, nosso); if (!id) continue; await p.vai(await p.js(`document.querySelector('#mundo .abre[data-peca="${id}"]').closest('.pano').id`)); await p.clica(`#mundo .abre[data-peca="${id}"]`); await imagens(p); await tira(p, `${w}-cartao${nosso ? '-nosso' : ''}`); await p.tecla('Escape'); }
    await p.tecla('/'); await p.js(`(() => { const q = document.querySelector('#q'); q.value = 'de'; q.dispatchEvent(new Event('input', { bubbles: true })); })()`); await tira(p, `${w}-busca`); await p.tecla('Escape');
    await p.clica('#b-fontes'); await p.js(`document.querySelector('#folha details').open = true`); await tira(p, `${w}-fontes-abertas`); await p.tecla('Escape');
    await p.clica('#b-teclas'); await tira(p, `${w}-teclas`); await p.tecla('Escape');
    const lista = await p.js(`(() => { const b = document.querySelector('[data-lista]'); if (b) QUADRO.pula(b.closest('.pano').id, true); return !!b; })()`); if (lista) { await dorme(200); await p.clica('[data-lista]'); await tira(p, `${w}-lista`); await p.tecla('Escape'); }
    const dica = await p.js(`(() => { const e = [...document.querySelectorAll('#mundo .peca[data-id]')].find((e) => e.offsetWidth && DADOS.pecas[e.dataset.id].h?.some(Boolean)); if (e) QUADRO.pula(e.closest('.pano').id, true); return e?.dataset.id; })()`); if (dica) { await dorme(200); await p.passa(...await p.meio(`#mundo .peca[data-id="${dica}"]`)); await dorme(700); await tira(p, `${w}-etiqueta`); await p.passa(2, 2); }
    await marca(p); await p.clica('#b-marcadas'); await p.pousa(); await tira(p, `${w}-marcadas`);
  }
  await acaba(p);
}

{ // o celular: cada seção inteira em uma foto, e três telas do tamanho de verdade
  const p = await abre({ w: 390, h: 844, movel: true, calma: true }), ids = await paineis(p); await imagens(p);
  if (!so.length) await tira(p, '390-tela');
  for (const id of ids.filter((x) => !so.length || so.includes(x))) { await p.tamanho(390, Math.min(6000, await p.js(`Math.ceil(document.getElementById('${id}').offsetHeight)`) + 110)); await dorme(150); await p.js(`document.getElementById('${id}').scrollIntoView({ behavior: 'instant' })`); await dorme(250); await tira(p, `390-${id}`); }
  if (!so.length) { await p.tamanho(390, 844); const id = await cheio(p, false); await p.toca(`#mundo .abre[data-peca="${id}"]`); await tira(p, '390-cartao'); await p.js('history.back()'); await dorme(300); await marca(p); await dorme(300); await p.toca('#b-marcadas'); await tira(p, '390-marcadas'); }
  await acaba(p);
}
if (!so.length) { const p = await abre({ semInternet: true }); await dorme(1500); await p.vai(await p.js(`[...document.querySelectorAll('.pano')].sort((a, b) => b.querySelectorAll('.de-fora').length - a.querySelectorAll('.de-fora').length)[0].id`)); await tira(p, '1366-sem-internet'); await p.fecha(); }
await desliga();
console.log(`${n} fotos em ${path.join('rascunho', 'olhar')}${queixas.size ? `. No console da página:\n${[...queixas].map((q) => `- ${q}`).join('\n')}` : ', console limpo'}`);
