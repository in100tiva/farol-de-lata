// Monta o quadro: lê dados/*.json, textos.mjs, fotos.json e docs/desenho.md, confere tudo e escreve index.html.
//
//   node montar.mjs
//
// Enquanto não existe dados/ nem textos.mjs, monta o jogo inventado da pasta exemplo. Se há erro, nada é escrito e a
// lista diz onde e como consertar. No fim, ele conta o que ainda falta.
//
// Tudo vai dentro da página (dados e quadro.js) porque, aberta com dois cliques, ela não pode buscar arquivo nenhum
// por script. Folha de estilo, letra e foto são arquivos ao lado: não mude index.html de pasta sozinho.
import fs from 'node:fs';
import path from 'node:path';
import { AQUI, CASA, DESENHO, existe, le, leTema, nomeDe } from './casa.mjs';
import { medidor } from './mapa.mjs';
import { esc, ic, secoes } from './secoes.mjs';
import { leTudo, semAcento } from './validar.mjs';

const para = (l) => { console.error(`${l.map((e) => `FALHA  ${e}`).join('\n')}\nParei: ${l.length} para consertar. index.html ficou como estava.`); process.exit(1); };
const { lido, erros, falta } = await leTudo();
if (erros.length) para(erros);
if (!lido.textos) para([`${falta.find((f) => /textos/.test(f))} não existe. Copie exemplo/textos.mjs${existe(CASA, 'fotos.json') ? '' : ' e exemplo/fotos.json'} para cá e troque o conteúdo.`]);
const { textos: T, fotos: receitas = [], ...D } = lido, { jogo, tema } = T.quadro, inventados = Object.keys(D).filter((n) => D[n].exemplo);
if (!Object.keys(D).length) para([`não há nenhum arquivo em dados/. Escreva pelo menos um dos cinco: ${falta.join(', ')}. O formato está em CONTRATO.md.`]);

// ---------------------------------------------------------------- tema: cores, letra e desenhos

const { pasta: TEMA, css, token } = leTema(tema);
/** O arquivo da letra do texto: é nele que o mapa mede os nomes. */
const familia = /^['"]?([^'",]+)/.exec(token('--letra-texto'))[1], peso = +token('--peso-texto'), caras = [...css.matchAll(/@font-face\s*{([^}]+)}/g)].map(([, c]) => c).filter((c) => c.includes(familia) && !/italic/.test(c));
const cara = caras.toSorted((a, b) => Math.abs(parseInt(/font-weight:\s*(\d+)/.exec(a)?.[1]) - peso) - Math.abs(parseInt(/font-weight:\s*(\d+)/.exec(b)?.[1]) - peso))[0] ?? para([`temas/${tema}/tema.css: nenhum @font-face de "${familia}", que é o nome em --letra-texto.`]);
const largura = medidor(path.resolve(TEMA, /url\(['"]?([^'")]+)/.exec(cara)[1]), parseFloat(token('--t1')));

/** Desenhos do jogo, do tema e do quadro, nesta ordem: o primeiro símbolo com o mesmo id vence. */
const vistos = new Set(), desenhos = [path.join(CASA, 'desenhos.svg'), path.join(TEMA, 'desenhos.svg'), path.join(AQUI, 'icones.svg')].filter((a) => fs.existsSync(a)).map((a) => le(a).replace(/^[\s\S]*?<svg[^>]*>|<\/svg>\s*$/g, '').replace(/<!--[\s\S]*?-->/g, '')
  .replace(/<symbol[^>]*id="([^"]+)"[\s\S]*?<\/symbol>/g, (s, id) => (vistos.has(id) ? '' : (vistos.add(id), s)))).join('').replace(/\n\s*\n/g, '\n');
const simbolo = (id) => new RegExp(`<symbol[^>]*id="${id}"[^>]*viewBox="([^"]+)"[^>]*>([\\s\\S]*?)</symbol>`).exec(desenhos), [, vista, marca] = simbolo('emblema');
/** O que ficou largado em cima da mesa: solto-1, solto-2... O tamanho é o do desenho; quadro.js acha o lugar. */
const soltos = [...vistos].filter((id) => /^solto-/.test(id)).map((id) => [id, ...simbolo(id)[1].split(' ').slice(2)]);

// ---------------------------------------------------------------- as seções

const FOTOS = path.join(CASA, 'fotos'), q = secoes({ D, T, receitas, desenho: fs.existsSync(DESENHO) ? le(DESENHO) : null, largura, desenhado: (id) => simbolo(id)?.[1], fotoDe: (n) => (existe(FOTOS, `${n}.jpg`) ? nomeDe(path.join(FOTOS, `${n}.jpg`)) : '') });
const JS = le(AQUI, 'quadro.js'); if (/<\/script|<!--/i.test(JS)) q.erros.push('quadro.js: tem "</script" ou "<!--", que fecharia a página no meio.');
if (q.erros.length) para(q.erros);

const dados = { jogo, cofre: `quadro:${semAcento(jogo).replace(/[^a-z0-9]+/g, '-')}`, lido: Object.values(D).map((d) => d.lido_em).sort().at(-1).split('-').reverse().join('/'), secoes: Object.fromEntries(q.abas.map(([, nome, a]) => [a, nome])), pecas: q.pecas, fontes: q.fontes };
const cor = encodeURIComponent(token('--icone')), icone = `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vista}">${marca.replaceAll('currentColor', 'COR')}</svg>`).replaceAll('COR', cor)}`;
const botao = (id, nome, i, mais = '') => `<button type="button" id="b-${id}" ${mais}>${ic(i)}<span class="rotulo">${nome}</span></button>`, soIcone = (id, nome, i, mais = '') => `<button type="button" id="b-${id}" class="so-icone so-mesa" aria-label="${nome}" ${mais}>${ic(i)}</button>`;

fs.writeFileSync(path.join(AQUI, 'index.html'), `<!doctype html>
<!-- Escrito por montar.mjs. Não edite aqui: mude dados/, textos.mjs ou o tema e rode "node montar.mjs". -->
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(jogo)}: quadro de pesquisa</title>
<meta name="description" content="${esc(T.veredito?.lede ?? `Quadro de pesquisa e conceito de ${jogo}.`)}">
<meta name="theme-color" content="${token('--navegador')}">
<link rel="icon" href="${icone}">
<script>
  document.documentElement.classList.add('montando', 'com-script');
  window.FALHARAM = []; window.falhou = (img) => FALHARAM.push(img); // até quadro.js chegar
  addEventListener('error', (e) => { if (e.target instanceof HTMLImageElement) falhou(e.target); }, true);
</script>
<link rel="stylesheet" href="quadro.css">
<link rel="stylesheet" href="temas/${tema}/tema.css">
</head>
<body>
<svg class="guardado" width="0" height="0" aria-hidden="true" focusable="false">${desenhos}</svg>

<nav id="abas" class="abas" aria-label="Seções do quadro">
${q.abas.map(([id, nome, a]) => `  <a href="#${id}" data-aba="${a}">${nome}</a>`).join('\n')}
  <a href="#tudo" data-aba="tudo" class="so-mesa">Tudo</a>
</nav>
<div class="canto">
${inventados.length ? '<p class="de-mentira">Exemplo: jogo e números inventados</p>' : ''}
<div class="ferramentas" role="group" aria-label="Ferramentas">
  ${botao('busca', 'Buscar', 'busca', 'aria-expanded="false" aria-controls="folha"')}
  <button type="button" id="b-marcadas" aria-pressed="false">${ic('alfinete')}<span class="rotulo">Marcadas</span> <span class="conta" id="n-marcadas">0</span></button>
  ${botao('fontes', 'Fontes', 'fontes', 'aria-expanded="false" aria-controls="folha"')}
  ${soIcone('teclas', 'Teclas', 'teclas', 'aria-expanded="false" aria-controls="folha"')}
  ${soIcone('menos', 'Afastar', 'menos')}
  ${soIcone('mais', 'Aproximar', 'mais')}
</div>
</div>
<div id="marcadas-topo" class="marcadas-topo" hidden><h2 class="titulo"><span>Marcadas</span></h2><button type="button" class="botao" id="b-solta">Mostrar tudo</button></div>

<main id="mesa" class="mesa">
  <noscript><p class="sem-script">Sem script, o quadro vira esta página que rola. Os cartões, a busca e a lista de fontes não abrem.</p></noscript>
  <div id="mundo" class="mundo">
    <svg id="costura" class="costura so-mesa" aria-hidden="true" focusable="false"></svg>
    ${soltos.map(([id, w, h]) => `<svg class="solto so-mesa" width="${w}" height="${h}" aria-hidden="true"><use href="#${id}"/></svg>`).join('\n    ')}
    ${q.paineis.join('\n    ')}
  </div>
</main>

<aside id="folha" class="folha" role="dialog" aria-modal="false" aria-labelledby="folha-titulo" tabindex="-1" hidden></aside>
<div id="dica" class="dica" role="tooltip" hidden></div>
<div id="aviso" class="aviso" role="status" hidden></div>
${Object.entries(q.listas).map(([id, l]) => `<template id="lista-${id}" data-titulo="${esc(l.titulo)}" data-linha="${esc(l.linha)}">${l.html}</template>`).join('\n')}
<script>window.DADOS = ${JSON.stringify(dados).replace(/</g, '\\u003c')};</script>
<script>
${JS.trim()}
</script>
</body>
</html>
`);

// ---------------------------------------------------------------- o que saiu e o que falta

const nFontes = new Set(q.fontes.flatMap((g) => g.itens.map((i) => i[1]))).size, { usadas, faltam } = q.fotos;
console.log(`ok     index.html: ${jogo}${inventados.length ? ' (exemplo)' : ''}, tema ${tema}, ${q.paineis.length} painéis, ${Object.keys(q.pecas).length} peças, ${nFontes} páginas citadas, ${Math.round(fs.statSync(path.join(AQUI, 'index.html')).size / 1024)} KB`);
const SECOES = ['veredito', 'aposta', 'mercado', 'equipes', 'mecanicas', 'parecidos', 'vizinhos', 'arte', 'jogo', 'vender', 'fontes'], DE = { mercado: 'mercado', equipes: 'mercado', mecanicas: 'mercado', vender: 'mercado', parecidos: 'analogos', vizinhos: 'concorrentes', arte: 'arte' }, temDado = (s) => !DE[s] || D[DE[s]], semTexto = SECOES.filter((s) => !T[s] && temDado(s)), semDado = SECOES.filter((s) => T[s] && !temDado(s));
const pendencias = [
  CASA === AQUI && inventados.length && `pesquisa de verdade no lugar dos números inventados do exemplo: ${inventados.map((n) => `dados/${n}.json`).join(', ')}`,
  semDado.length && `seção escondida por falta de dado: ${semDado.map((s) => `${s} (dados/${DE[s]}.json)`).join(', ')}`,
  semTexto.length && `seção sem texto em textos.mjs: ${semTexto.join(', ')}`,
  faltam.length && `${faltam.length} de ${usadas.length} fotos (o quadro mostra o esboço no lugar): ${faltam.join(', ')}. Com o jogo rodando: node fotos.mjs`,
  !existe(TEMA, 'tecido.jpg') && `a textura da mesa: node tecido.mjs ${tema}`,
  ...q.avisos].filter(Boolean);
console.log(pendencias.length ? `Falta:\n${pendencias.map((p) => `- ${p}`).join('\n')}` : 'Não falta nada.');
if (CASA !== AQUI) console.log('Este é o quadro de exemplo. O seu começa quando houver dados/ ao lado de montar.mjs: veja LEIA-ME.md.');
