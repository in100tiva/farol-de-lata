// Prova o molde e o quadro de uma vez: uma linha "ok" ou "FALHA" por prova. Sai com código 1 se houver falha.
//
//   node provas/provas.mjs                 tudo, em uns 4 minutos (monta o quadro antes)
//   node provas/provas.mjs mesa celular    só estes grupos: molde, mesa, uso, casos, celular
//
// Nada aqui sabe de que jogo se trata: as medidas saem da página. O que prova nenhuma vê é feiura: para isso, olhar.mjs.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { AQUI, CASA, faltaNoTema, le, leJson, leTextos } from '../casa.mjs';
import { decimal, fiscal } from '../conferir.mjs';
import { DADOS } from '../contrato.mjs';
import { secoes } from '../secoes.mjs';
import { contratoEscrito, cruza, valida } from '../validar.mjs';
import { medidas } from './medidas.mjs';
import { abre, desliga, dorme, QUADRO } from './navegador.mjs';

const comeco = Date.now(); let n = 0, falhas = 0;
/** Uma prova, uma linha. `maus` é o que está errado, já com o lugar: lista vazia, ou nada, quer dizer que passou. */
function prova(nome, maus, nota = '') {
  const l = [...new Set([maus].flat().filter(Boolean))]; n++; console.log(`${l.length ? 'FALHA ' : 'ok    '} ${nome}${nota ? ` (${nota})` : ''}`);
  if (l.length) { falhas++; l.slice(0, 10).forEach((m) => console.log(`         ${m}`)); if (l.length > 10) console.log(`         e mais ${l.length - 10}`); }
}
const ANTES = `(${medidas})();`, abrir = (o = {}) => abre({ ...o, antes: ANTES + (o.antes ?? '') });
const paineis = (p) => p.la(() => [...document.querySelectorAll('.pano')].map((e) => e.id));
const aberta = (p) => p.la(() => { const f = document.querySelector('#folha'); return f.hidden ? '' : f.dataset.de; });
/** Falha de rede de imagem de fora é outra prova; aqui, só o que é erro da página. */
const consoleLimpo = (p, onde) => prova(`${onde}: console sem erro`, p.erros().filter((e) => !/Failed to load resource[\s\S]*https?:/.test(e)));

const luz = ([r, g, b]) => [r, g, b].map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
/** Contraste medido no que está na tela: apaga só as letras, fotografa, e compara cada linha com o pior fundo atrás dela. */
async function contraste(p, onde) {
  const l = await p.la((o) => MEDE.tintas(o), onde); await p.la(() => MEDE.apaga(true)); const { w, h, k, d } = await p.pixels(); await p.la(() => MEDE.apaga(false));
  return l.flatMap((a) => {
    const [x0, y0, x1, y1] = [Math.max(0, Math.ceil(a.x0)), Math.max(0, Math.ceil(a.y0)), Math.min(w, Math.floor(a.x1)), Math.min(h, Math.floor(a.y1))]; if (x1 - x0 < 2 || y1 - y0 < 2) return [];
    const fundo = [], passo = Math.max(1, Math.floor(Math.sqrt(((x1 - x0) * (y1 - y0)) / 3000))); for (let y = y0; y < y1; y += passo) for (let x = x0; x < x1; x += passo) { const o = (y * w + x) * k; fundo.push([d[o], d[o + 1], d[o + 2]]); }
    fundo.sort((q, r) => luz(q) - luz(r)); const [r, g, b, alfa] = a.cor, clara = luz([r, g, b]) > luz(fundo[fundo.length >> 1]), pior = fundo[Math.floor((fundo.length - 1) * (clara ? 0.95 : 0.05))], tinta = [r, g, b].map((v, i) => v * alfa + pior[i] * (1 - alfa)), [q, s] = [luz(tinta), luz(pior)].sort((u, v) => v - u), razao = (q + 0.05) / (s + 0.05);
    return razao < 4.5 ? `${a.t} tem contraste ${decimal(razao.toFixed(1))}` : [];
  });
}

// ---------------------------------------------------------------- o molde: contrato, fiscal, seções, temas e servidor

async function molde() {
  const EX = path.join(AQUI, 'exemplo'), novo = () => Object.fromEntries(Object.keys(DADOS).map((q) => [q, leJson(path.join(EX, 'dados', `${q}.json`)).valor])), certo = novo();
  const erros = (D) => { const l = Object.entries(D).flatMap(([q, d]) => valida(q, d).map((e) => `${q}: ${e}`)); return l.length ? l : cruza(D); };
  prova('CONTRATO.md diz o mesmo que contrato.mjs', !fs.existsSync(path.join(AQUI, 'CONTRATO.md')) || le(AQUI, 'CONTRATO.md') !== contratoEscrito() ? 'rode "node validar.mjs contrato"' : ''); prova('o exemplo cumpre o contrato', erros(certo));
  const inventado = Object.keys(DADOS).some((q) => leJson(path.join(CASA, 'dados', `${q}.json`)).valor?.exemplo), avisa = le(AQUI, 'index.html').includes('class="de-mentira"'); prova('número inventado põe o aviso de exemplo na página', inventado !== avisa && (avisa ? 'a página avisa, e nenhum dado é inventado' : 'há dado inventado, e a página não avisa'));

  const comum = certo.mercado.mecanicas.flatMap((m) => m.exemplos).find((e) => certo.analogos.jogos.some((j) => j.nome === e.jogo)).jogo;
  const ESTRAGOS = [ // o erro que tem de aparecer, e o estrago que o causa
    [/mercado: generos\[0\].*levamos: falta/, (D) => { delete D.mercado.generos[0].levamos; }],
    [/analogos: jogos\[0\].*"licoes" não existe no contrato; talvez seja "licao"\.$/, (D) => { D.analogos.jogos[0].licoes = 'x'; }],
    [/mercado: veredito: tem 91 palavras, e o teto é 90/, (D) => { D.mercado.veredito = 'a '.repeat(91); }],
    [/concorrentes: jogos\[0\].*sobreposicao: precisa de um número/, (D) => { D.concorrentes.jogos[0].sobreposicao = '8'; }],
    [/arte: principios\[0\].*data: falta/, (D) => { delete D.arte.principios[0].fontes[0].data; }],
    [/mercado: generos\[0\].*data 2099-01, depois de lido_em/, (D) => { D.mercado.generos[0].fontes[0].data = '2099-01'; }],
    [/arte: .*é endereço inventado/, (D) => { delete D.arte.exemplo; }],
    [/arte: paletas\[0\].*luz: precisa ser uma cor/, (D) => { D.arte.paletas[0].luz = 'amarelo'; }],
    [/mercado: generos\[0\].*taxas tem 1, e há 2 em reguas/, (D) => { D.mercado.generos[0].taxas.pop(); }],
    [/mercado: generos\[0\].*o cartão soma|mercado: generos\[0\].*tem \d+ palavras/, (D) => { for (const k of ['leitura', 'levamos', 'evitamos']) D.mercado.generos[0][k] = 'a '.repeat(40); }],
    [/concorrentes: mapa\.pontos cita "Ninguém"/, (D) => { D.concorrentes.mapa.pontos[0].nome = 'Ninguém'; }],
    [/mecanicas: licoes\[0\].*tem emoji/, (D) => { D.mecanicas.licoes[0].regra_para_nos = `Fale ${String.fromCodePoint(0x1f389)}`; }],
    [new RegExp(`${comum} tem \\d+ avaliações em .* e \\d+ em .*Leia a loja de novo`), (D) => { D.analogos.jogos.find((j) => j.nome === comum).avaliacoes *= 3; }],
    [/O site .*se chama|o site .*se chama/, (D) => { D.arte.principios[0].fontes[0].quem = 'Outro Nome'; D.arte.principios[0].fontes[0].url = D.mercado.generos[0].fontes[0].url; }],
  ];
  prova('cada estrago nos dados é dito, com o lugar', ESTRAGOS.flatMap(([espera, estraga]) => { const D = novo(); estraga(D); const l = erros(D); return l.some((e) => espera.test(e)) ? [] : `esperava ${espera}, e veio: ${l[0] ?? 'nada'}`; }), `${ESTRAGOS.length} estragos`);

  const desenho = le(EX, 'desenho.md'), g = certo.mercado.generos[0], lugar = [`mercado/generos/${g.nome}`], disse = (faz) => { const F = fiscal(certo, desenho); faz(F); return F.erros.join(' '); };
  prova('número e assinatura sem lastro param a montagem', [
    [/999 não está em/, (F) => F.confere('Vendeu 999 mil', lugar, 'x')], [/não diz de onde ele veio/, (F) => F.confere('Vendeu 999 mil', undefined, 'x')],
    [/não é fonte de/, (F) => F.assina('Ninguém, jan/2020', lugar, 'x')], [/não há "Nada" em mercado\/generos/, (F) => F.confere('1 vez', ['mercado/generos/Nada'], 'x')],
    [/^$/, (F) => { F.confere(`${decimal(g.taxas[0])}%`, lugar, 'x'); F.assina(`Leitura nossa de ${g.nome}`, lugar, 'x'); }],
  ].flatMap(([espera, faz]) => { const m = disse(faz); return espera.test(m) ? [] : `esperava ${espera}, e veio: ${m || 'nada'}`; }));
  const so = fiscal({ mercado: certo.mercado }, null); so.confere('12 vezes', ['desenho'], 'a'); so.confere('13 vezes', [...lugar, 'desenho'], 'b'); so.confere('14 vezes', ['analogos/jogos/Y'], 'c'); so.assina('Z, jan/2020', ['analogos/jogos/Z'], 'd');
  prova('arquivo que falta dá um erro só, por mais linhas que o citem', so.erros.map((e) => e.split(' ')[0]).join() !== 'docs/desenho.md,dados/analogos.json' && (so.erros.join(' ') || 'não disse nada'));

  const { valor: T } = await leTextos(path.join(EX, 'textos.mjs')), receitas = leJson(path.join(EX, 'fotos.json')).valor, monta = (D, t = T) => secoes({ D, T: t, receitas, desenho, fotoDe: () => '', desenhado: () => '', largura: (s) => s.length * 9 });
  const abas = (q) => q.abas.map(([, , a]) => a), todas = abas(monta(novo())), SOMEM = { mercado: ['mercado', 'mecanicas', 'vender'], mecanicas: [], analogos: ['parecidos'], concorrentes: ['vizinhos'], arte: ['arte'] };
  prova('sem um dos arquivos de dados, só as seções dele somem', Object.entries(SOMEM).flatMap(([q, somem]) => { const D = novo(); delete D[q]; const r = monta(D), devia = todas.filter((a) => !somem.includes(a)); return abas(r).join() !== devia.join() ? `sem ${q}.json ficaram ${abas(r)}, e deviam ficar ${devia}` : /undefined|NaN/.test(r.paineis.join('')) ? `sem ${q}.json a página mostra valor vazio` : []; }));
  prova('sem uma seção em textos.mjs, só ela some', Object.keys(T).filter((k) => k !== 'quadro').flatMap((k) => { const { [k]: _, ...t } = T, r = monta(novo(), t), cheio = monta(novo()).paineis.length; return r.paineis.length < cheio && !/undefined|NaN/.test(r.paineis.join('')) ? [] : `sem ${k}: ${r.paineis.length} de ${cheio} painéis`; }));

  const temas = fs.readdirSync(path.join(AQUI, 'temas')); prova('os temas estão completos', temas.flatMap((t) => [...faltaNoTema(t).map((k) => `temas/${t}/tema.css não define ${k}`), !fs.existsSync(path.join(AQUI, 'temas', t, 'tecido.jpg')) && `rode "node tecido.mjs ${t}"`]), temas.join(', '));
  prova('toda letra tem licença', fs.readdirSync(path.join(AQUI, 'fontes')).filter((f) => !fs.existsSync(path.join(AQUI, 'fontes', f, 'LICENCA.txt'))).map((f) => `fontes/${f} não tem LICENCA.txt`));

  const s = await serve(), fora = path.join(os.tmpdir(), `fora-${process.pid}.css`), pede = (caminho, method = 'GET') => new Promise((r) => { http.request({ host: '127.0.0.1', port: new URL(s.url).port, path: caminho, method }, (q) => { q.resume().on('end', () => r(`${q.statusCode} ${q.headers['content-type'] ?? ''}`)); }).on('error', (e) => r(e.code)).end(); }); fs.writeFileSync(fora, 'x');
  const pedidos = [['/', /^200 text\/html/], ['/quadro.css', /^200 text\/css/], [`/temas/${temas[0]}/tecido.jpg`, /^200 image\/jpeg/], ['/montar.mjs', /^404/], [`/${encodeURIComponent(path.relative(AQUI, fora))}`, /^404/], ['/%E0%A4%A', /^400/]];
  prova('servir.mjs entrega o quadro e nega o resto', [...await Promise.all(pedidos.map(async ([c, espera]) => { const r = await pede(c); return !espera.test(r) && `${c} respondeu ${r}`; })), !(await pede('/', 'POST')).startsWith('404') && 'aceitou POST']); fs.unlinkSync(fora); s.para();
}
/** servir.mjs em uma porta livre. */
async function serve() { const s = spawn(process.execPath, [path.join(AQUI, 'servir.mjs'), '0'], { stdio: ['ignore', 'pipe', 'inherit'] }), para = () => s.kill(); process.once('exit', para); return { para, url: await new Promise((r) => { s.stdout.once('data', (d) => r(/http\S+/.exec(d)[0])); }) }; }

// ---------------------------------------------------------------- a mesa: medidas, seção por seção, em duas janelas

const LEGIVEL = 15; // pixels da menor letra na tela, em 1366 por 768
async function mesa() {
  for (const [w, h] of [[1366, 768], [1920, 1080]]) {
    const p = await abrir({ w, h, calma: true }), aqui = `${w} por ${h}`, m = { fora: [], cortado: [], coberto: [], miudo: [], alvos: [], desenho: [], contraste: [] }, ids = await paineis(p); let menor = Infinity, medidos = 0;
    for (const id of ids) {
      await p.vai(id); const q = await p.la((i) => MEDE.painel(i), id), r = await p.la((i) => MEDE.desenho(i), id); for (const k of ['fora', 'cortado', 'coberto', 'miudo']) m[k].push(...q[k]);
      if (w === 1366 && q.menor < LEGIVEL) m.miudo.push(`${id} tem ${q.altura} px de altura, e a letra chega à tela com ${decimal(q.menor.toFixed(1))} px: corte texto ou itens até uns 700 px`); menor = Math.min(menor, q.menor);
      m.desenho.push(...r.maus); medidos += r.n; m.alvos.push(...await p.la((i) => MEDE.alvos(i), id)); if (w === 1366) m.contraste.push(...await contraste(p, `#${id}`));
    }
    prova(`${aqui}: cada painel cabe inteiro entre as barras`, m.fora, `${ids.length} painéis`); prova(`${aqui}: nenhum texto cortado`, m.cortado); prova(`${aqui}: nenhum texto coberto`, m.coberto);
    prova(`${aqui}: letra que se lê`, m.miudo, `a menor chega com ${decimal(menor.toFixed(1))} px`); prova(`${aqui}: o que se desenha tem o tamanho do número`, m.desenho, `${medidos} medidos`); prova(`${aqui}: a peça inteira abre o cartão`, m.alvos);
    prova(`${aqui}: painéis, coisas soltas e a linha não se atropelam`, await p.la(() => MEDE.mesaToda())); await p.vai('tudo'); prova(`${aqui}: de longe, os títulos também não`, await p.la(() => MEDE.mesaToda()));
    if (w === 1366) {
      prova('contraste de 4,5 ou mais em todos os painéis', m.contraste); prova('contraste de 4,5 ou mais nas barras', await contraste(p, '.canto, #abas'));
      await p.la(() => Promise.race([Promise.all([...document.images].filter((i) => !i.complete).map((i) => new Promise((r) => { i.onload = i.onerror = r; }))), new Promise((r) => { setTimeout(r, 15000); })]).then(() => 1));
      const f = await p.la(() => ({ mortas: MEDE.mortas, vivas: [...document.querySelectorAll('.de-fora img')].length, nossas: [...document.querySelectorAll('.nossa img')].filter((i) => !i.naturalWidth).map((i) => i.getAttribute('src')), letras: [...document.fonts].filter((l) => l.status === 'error').map((l) => l.family) }));
      prova('as imagens abrem', f.mortas.length && !f.vivas ? 'nenhuma imagem de fora abriu: esta máquina está sem internet?' : [...f.mortas.map((u) => `não abre: ${u}`), ...f.nossas.map((u) => `não abre: ${u}`)], `${f.vivas} de fora`); prova('as letras do tema abrem', f.letras);
    }
    consoleLimpo(p, aqui); await p.fecha();
  }
}

// ---------------------------------------------------------------- o uso: teclado, mouse, cartões, busca, marcadas, fontes

async function uso() {
  const p = await abrir({ calma: true }), ids = await paineis(p), abas = await p.la(() => [...document.querySelectorAll('#abas a')].map((a) => a.dataset.aba)), PARTES = await p.js('QUADRO.PARTES'), onde = () => p.js('QUADRO.onde');
  const cam = () => p.js('({ ...QUADRO.cam })'), igual = (a, b) => Math.abs(a.x - b.x) < 1 && Math.abs(a.y - b.y) < 1 && Math.abs(a.s - b.s) < 0.002, texto = (s) => p.la((q) => document.querySelector(q)?.textContent.trim() ?? '', s);

  let maus = []; await p.tecla('0'); if (await onde() !== 'tudo') maus.push(`0 levou a ${await onde()}`);
  for (const [i, a] of abas.slice(0, -1).entries()) for (const id of PARTES[a]) { await p.tecla(String(i + 1)); if (await onde() !== id) maus.push(`${i + 1} devia levar a ${id}, e levou a ${await onde()}`); } prova('teclas 1 a 9 e 0 passam por todas as seções', maus, `${ids.length} painéis`);
  maus = []; for (const a of abas) { await p.clica(`#abas a[data-aba="${a}"]`); const id = PARTES[a]?.[0] ?? 'tudo', acesa = await texto('#abas [aria-current]'); if (await onde() !== id || !acesa) maus.push(`a aba ${a} levou a ${await onde()}`); } prova('as abas levam à seção', maus);
  maus = []; for (const [i, id] of ids.slice(0, -1).entries()) { await p.vai(id); if (!await p.la((q) => !!document.querySelector(`#${q} .passa`), id)) { maus.push(`${id} não tem botão de passar`); continue; } await p.clica(`#${id} .passa`); if (await onde() !== ids[i + 1]) maus.push(`o de ${id} levou a ${await onde()}`); } prova('o botão de passar leva ao painel seguinte', maus, `${ids.length - 1} botões`);
  maus = []; await p.vai(ids[0]); for (const [t, id] of [[' ', ids[1]], ['PageDown', ids[2] ?? ids[1]], ['PageUp', ids[1]]]) { await p.tecla(t); if (id && await onde() !== id) maus.push(`${t === ' ' ? 'Espaço' : t} levou a ${await onde()}, e devia ir a ${id}`); } prova('Espaço e Page Down passam ao painel seguinte', maus);
  maus = []; for (const id of new Set([ids[0], ids[ids.length >> 1], ids.at(-1)])) { await p.vai('tudo'); await p.clica(`#${id}`); if (await onde() !== id || await aberta(p)) maus.push(`clicar em ${id} levou a ${await onde()}${await aberta(p) ? ' e abriu um cartão' : ''}`); } prova('na mesa inteira, clicar em um painel só leva a ele', maus);

  maus = []; for (const id of ids) { // a primeira peça de cada painel, com o mouse
    const peca = await p.la((i) => document.querySelector(`#${i} .abre`)?.dataset.peca, id); if (!peca) continue; await p.vai(id); const antes = await cam(); await p.clica(`#${id} .abre`);
    if (await aberta(p) !== peca) maus.push(`${id}: clicar em ${peca} não abriu o cartão`); if (!igual(antes, await cam())) maus.push(`${id}: a mesa andou ao clicar`); await p.tecla('Escape'); if (await aberta(p) || await p.js('document.activeElement.dataset.peca') !== peca) maus.push(`${id}: Esc não fechou, ou o foco não voltou para a peça`);
  } prova('clicar abre o cartão, a mesa não anda, Esc devolve o foco', maus);
  const c = await p.la(() => MEDE.cartoes()); prova('todos os cartões abrem inteiros, com fonte e data', c.maus, `${c.n} cartões`);
  await p.vai(ids[0]); await p.clica(`#${ids[0]} .abre`); prova('contraste de 4,5 ou mais no cartão', await contraste(p, '#folha')); await p.tecla('Escape');

  { // busca: sem acento e em maiúscula, uma palavra do título de alguma peça
    const [id, palavra] = await p.la(() => Object.entries(DADOS.pecas).map(([i, x]) => [i, x.t.split(/[^\p{L}]+/u).sort((a, b) => b.length - a.length)[0]]).filter(([i]) => document.querySelector(`#mundo .abre[data-peca="${i}"]`)).sort((a, b) => /[^a-z]/i.test(b[1]) - /[^a-z]/i.test(a[1]) || b[1].length - a[1].length)[0]), q = palavra.normalize('NFD').replace(/\p{M}/gu, '').toUpperCase();
    const digita = (t) => p.la((v) => { const e = document.querySelector('#q'); e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); }, t);
    await p.tecla('/'); await digita(q); const achados = await p.la(() => [...document.querySelectorAll('#q-achados [data-peca]')].map((b) => b.dataset.peca)), cor = await contraste(p, '#folha'); maus = [!achados.includes(id) && `"${q}" não achou ${id}`];
    await p.clica(`#q-achados [data-peca="${id}"]`); const la = await p.la((i) => [...document.querySelectorAll(`#mundo .peca[data-id="${i}"]`)].find((e) => e.offsetWidth).closest('.pano').id, id); maus.push(await aberta(p) !== id && 'clicar no achado não abriu o cartão', await onde() !== la && `a mesa foi a ${await onde()}, e a peça está em ${la}`);
    await p.clica('.voltar'); maus.push(await p.js(`document.querySelector('#q')?.value`) !== q && 'voltar do cartão perdeu a busca'); await digita('zzqx wkkj'); maus.push(!/Nada com essas palavras/.test(await texto('#q-conta')) && 'busca sem resultado não avisa'); await p.tecla('Escape');
    prova('a busca acha sem acento, leva à peça e volta', maus, q); prova('contraste de 4,5 ou mais na busca', cor);
  }
  { // fontes, teclas e listas
    await p.clica('#b-fontes'); await p.la(() => document.querySelectorAll('#folha details').forEach((d) => { d.open = true; })); const l = await p.la(() => [...document.querySelectorAll('#folha .elos li')].map((i) => [i.querySelector('a').getAttribute('href'), i.querySelector('.quando').textContent.trim()])), unicas = new Set(l.map(([u]) => u)).size, dito = await texto('.resumo b');
    prova('toda fonte tem endereço e data, e o painel conta certo', [...l.filter(([u, d]) => !/^https?:/.test(u) || !d).map(([u]) => `sem endereço ou sem data: ${u}`), dito && +dito !== unicas && `o painel diz ${dito}, e a lista tem ${unicas}`], `${unicas} páginas`); prova('contraste de 4,5 ou mais nas fontes', await contraste(p, '#folha')); await p.tecla('Escape');
    await p.clica('#b-teclas'); prova('contraste de 4,5 ou mais na folha de teclas', await contraste(p, '#folha')); await p.tecla('Escape');
    maus = []; const listas = await p.la(() => [...document.querySelectorAll('[data-lista]')].map((b) => [b.dataset.lista, b.closest('.pano').id])); for (const [id, pano] of listas) { await p.vai(pano); await p.clica(`[data-lista="${id}"]`); const f = await p.la(() => { const e = document.querySelector('#folha'); return [e.dataset.de, e.querySelectorAll('.abre, .passos li').length, e.scrollWidth > e.clientWidth + 1, !!e.querySelector('.abre')]; }); if (f[0] !== `lista-${id}` || !f[1] || f[2]) { maus.push(`a lista ${id} abriu com ${f[1]} linhas${f[2] ? ' e passa da largura' : ''}`); continue; } maus.push(...await contraste(p, '#folha')); if (f[3]) { await p.clica('#folha .abre'); await p.clica('#folha .voltar'); if (await aberta(p) !== `lista-${id}`) maus.push(`lista ${id}: do cartão não se volta a ela`); } await p.tecla('Escape'); } prova('as listas abrem, levam ao cartão e voltam', maus, `${listas.length} listas`);
  }
  { // teclado só
    maus = []; const id = ids.find((i) => i !== ids[0]) ?? ids[0]; await p.vai(ids[0]); await p.tecla(String(abas.findIndex((a) => PARTES[a]?.includes(id)) + 1)); await p.vai(id); await p.la((i) => document.getElementById(i).focus({ preventScroll: true }), id);
    for (let i = 0; i < 7; i++) { await p.tecla('Tab'); await dorme(60); const f = await p.la(() => { const e = document.activeElement, r = (e.closest('.peca') ?? e).getBoundingClientRect(), s = [getComputedStyle(e), getComputedStyle(e, '::after')]; return { t: e.textContent.trim().slice(0, 30), aVista: r.left >= -1 && r.top >= -1 && r.right <= innerWidth + 1 && r.bottom <= innerHeight + 1, anel: s.some((c) => c.outlineStyle !== 'none' && parseFloat(c.outlineWidth) >= 2) }; }); if (!f.aVista) maus.push(`"${f.t}" recebeu o foco fora da tela`); if (!f.anel) maus.push(`"${f.t}" não mostra o foco`); }
    await p.la((i) => document.querySelector(`#${i} .abre`).focus(), id); await p.tecla('Enter'); maus.push(!await aberta(p) && 'Enter não abriu o cartão'); await p.tecla('Escape'); maus.push(await aberta(p) && 'Esc não fechou'); prova('só com o teclado: Tab com foco à vista, Enter abre, Esc fecha', maus);
    const a = await cam(); await p.tecla('ArrowRight'); const b = await cam(); await p.tecla('ArrowLeft'); await p.tecla('+'); const s1 = (await cam()).s; await p.tecla('-'); prova('setas andam, + e - aproximam e afastam', [b.x >= a.x && 'a seta não andou', s1 <= a.s && '+ não aproximou', Math.abs((await cam()).s - a.s) > 0.01 && '- não voltou']);
  }
  { // mouse: arrastar em cima de uma peça, a roda no ponteiro, a etiqueta
    await p.vai(ids[0]); const de = await p.meio(`#${ids[0]} .abre`), a = await cam(); await p.la(() => { window.__q = []; let t0 = performance.now(); const f = (t) => { __q.push(t - t0); t0 = t; if (__q.length < 300) requestAnimationFrame(f); }; requestAnimationFrame(f); }); await p.arrasta(de, [de[0] + 260, de[1] - 90], 40); await dorme(250); const b = await cam(), q = (await p.js('__q')).slice(3).sort((x, y) => x - y);
    prova('arrastar anda pela mesa e não abre cartão', [Math.abs(b.x - a.x - 260) > 12 && `andou ${Math.round(b.x - a.x)} de 260 px`, await aberta(p) && 'abriu um cartão'], `quadro do meio em ${decimal(q[q.length >> 1].toFixed(1))} ms`);
    const ponto = async () => { const k = await cam(); return [(500 - k.x) / k.s, (300 - k.y) / k.s, k.s]; }, u = await ponto(); await p.roda(500, 300, -240); await dorme(250); const v = await ponto(); prova('a roda aproxima no ponteiro', [v[2] <= u[2] && 'não aproximou', Math.hypot(v[0] - u[0], v[1] - u[1]) > 3 && 'o ponto embaixo do mouse saiu do lugar']);
    const id = await p.la(() => [...document.querySelectorAll('#mundo .peca[data-id]')].find((e) => e.offsetWidth && DADOS.pecas[e.dataset.id].h?.some(Boolean))?.dataset.id);
    if (id) { await p.vai(await p.la((i) => document.querySelector(`#mundo .peca[data-id="${i}"]`).closest('.pano').id, id)); await p.passa(...await p.meio(`#mundo .peca[data-id="${id}"]`)); await dorme(600); const d = await p.la((i) => { const e = document.querySelector('#dica'); return e.hidden ? null : [MEDE.dentro(MEDE.caixa(e), { x0: 0, y0: 0, x1: innerWidth, y1: innerHeight }), MEDE.cruza(MEDE.caixa(e), MEDE.caixa(document.querySelector(`#mundo .peca[data-id="${i}"]`)))]; }, id); prova('parar o mouse mostra a etiqueta, dentro da tela e sem tapar a peça', d ? [!d[0] && 'saiu da tela', d[1] && 'tapou a peça', ...await contraste(p, '#dica')] : 'não apareceu'); await p.passa(2, 2); }
    const linha = await p.la(() => [...document.querySelectorAll('#mundo :is(.linha, .fio, .cifra)[data-id]')].find((e) => DADOS.pecas[e.dataset.id].h?.some(Boolean))?.dataset.id);
    if (linha) { const s = `#mundo .peca[data-id="${linha}"]`; await p.vai(await p.la((q) => document.querySelector(q).closest('.pano').id, s)); const [x, y] = await p.la((q) => { const r = document.querySelector(q).getBoundingClientRect(); return [r.left + r.width * 0.2, r.top + r.height / 2]; }, s); await p.passa(x, y); await dorme(600); const d = await p.la((q) => { const e = document.querySelector('#dica'); return e.hidden ? null : { ...MEDE.caixa(e), cobre: MEDE.cruza(MEDE.caixa(e), MEDE.caixa(document.querySelector(q))) }; }, s); prova('a etiqueta de linha de tabela abre onde o mouse está', d ? [d.cobre && 'tapou a linha', (x < d.x0 || x > d.x1) && `o mouse está em ${Math.round(x)}, e ela vai de ${Math.round(d.x0)} a ${Math.round(d.x1)}`] : 'não apareceu'); await p.passa(2, 2); }
    // o foco volta para a primeira peça quando o cartão fecha, e não pode ganhar do mouse, que já está em outra
    const par = await p.la(() => [...document.querySelectorAll('.pano')].map((e) => [e.id, ...new Set([...e.querySelectorAll('.abre')].map((b) => b.dataset.peca))]).find((l) => l.length > 2)?.slice(0, 3));
    if (par) { const [pano, um, outro] = par, marcadas = () => p.la(() => [...new Set([...document.querySelectorAll('.marcada')].map((e) => e.dataset.id))].join()), s = (q) => `#${pano} .abre[data-peca="${q}"]`; await p.vai(pano); await p.clica(s(um)); await p.tecla('Escape'); await p.passa(...await p.meio(s(outro))); await p.tecla('m'); const mouse = await marcadas(); await p.js('localStorage.clear()'); await p.recarrega(); await p.vai(pano); await p.passa(...await p.meio(s(outro))); await p.la((i) => document.getElementById(i).focus({ preventScroll: true }), pano); let foco; for (let k = 0; k < 12 && !foco; k++) { await p.tecla('Tab'); foco = await p.js(`document.activeElement.closest('.peca')?.dataset.id`); } await p.tecla('m'); const teclado = await marcadas(); await p.js('localStorage.clear()'); await p.recarrega(); prova('M marca a peça do último gesto, do mouse ou do teclado', [mouse !== outro && `com o mouse em ${outro}, marcou "${mouse}"`, teclado !== foco && `com o foco em ${foco}, marcou "${teclado}"`]); }
  }
  { // marcadas
    maus = []; await p.vai(ids[0]); await p.clica('#b-marcadas'); maus.push(await p.js(`document.querySelector('#aviso').hidden`) && 'sem nada marcado, não avisou', ...await contraste(p, '#aviso'));
    const marcar = ids.filter((_, i) => i % 3 === 0).slice(0, 6); for (const id of marcar) { await p.vai(id); if (await p.la((i) => { const b = document.querySelector(`#${i} .abre`); b?.focus({ preventScroll: true }); return !!b; }, id)) await p.tecla('m'); }
    const quantas = +await texto('#n-marcadas'), antes = await cam(); maus.push(quantas < Math.min(2, marcar.length) && `M marcou ${quantas}`); await p.clica('#b-marcadas'); await p.pousa();
    const j = await p.la(() => { const l = [...document.querySelectorAll('.junta')].map((e) => { const c = MEDE.caixa(e); return { t: e.dataset.id, ...c, y0: c.y0 - 30 * QUADRO.cam.s }; }); return { n: l.length, fora: l.filter((a) => !MEDE.dentro(a, { x0: 0, y0: 0, x1: innerWidth, y1: innerHeight - QUADRO.folga().b }, 2)).map((a) => `${a.t} ficou fora da tela`), cobre: l.flatMap((a, i) => l.slice(0, i).filter((b) => MEDE.cruza(a, b, 2)).map((b) => `${a.t} em cima de ${b.t}`)) }; });
    maus.push(j.n !== quantas && `mostrou ${j.n} de ${quantas}`, ...j.fora, ...j.cobre, ...await contraste(p, '.junta, #marcadas-topo')); await p.clica('#b-solta'); await p.pousa(); maus.push(!igual(antes, await cam()) && '"Mostrar tudo" não voltou para onde se estava');
    await p.recarrega(); maus.push(+await texto('#n-marcadas') !== quantas && 'recarregar perdeu as marcas'); await p.js('localStorage.clear()'); prova('marcar, juntar as marcadas, voltar, e elas ficam guardadas', maus, `${quantas} marcadas`);
  }
  consoleLimpo(p, 'o uso todo'); await p.fecha();
}

// ---------------------------------------------------------------- os casos ruins

async function casos() {
  { const p = await abrir({ antes: `new MutationObserver(() => { if (document.documentElement?.classList.contains('na-mesa')) window.__antes ??= [getComputedStyle(document.body).visibility, performance.now()]; }).observe(document, { attributes: true, subtree: true, attributeFilter: ['class'] }); window.__pulo = 0; new PerformanceObserver((l) => { for (const e of l.getEntries()) __pulo += e.value; }).observe({ type: 'layout-shift', buffered: true });` });
    const m = await p.js('({ antes: __antes, pulo: __pulo })'); prova('abre já no lugar, sem piscar nem pular', [m.pulo > 0.001 && `o conteúdo pulou ${decimal(m.pulo.toFixed(3))}`, m.antes[0] !== 'hidden' && m.antes[1] < 3000 && 'os painéis apareceram antes de ir para o lugar'], `arrumado em ${Math.round(m.antes[1])} ms`);
    await p.vai('tudo'); await p.tecla('1'); const voa = await p.js('QUADRO.voando'), t0 = Date.now(); await p.pousa(); prova('a câmera voa e pousa', [!voa && 'não voou', Date.now() - t0 > 8000 && 'demorou demais', await p.js('QUADRO.onde') !== (await paineis(p))[0] && 'pousou em outro lugar']);
    const id = (await paineis(p)).at(-2) ?? (await paineis(p))[0]; await p.vai(id); await p.tamanho(700, 900); await dorme(700); const a = await p.la((i) => [document.documentElement.classList.contains('na-mesa'), document.getElementById(i).getBoundingClientRect().top], id); await p.tamanho(1280, 720); await dorme(700); const b = await p.la(() => [document.documentElement.classList.contains('na-mesa'), QUADRO.onde]);
    prova('estreitar e alargar a janela mantém a seção', [a[0] && 'a 700 px continuou mesa', Math.abs(a[1]) > 200 && `a 700 px a seção ficou a ${Math.round(a[1])} px do topo`, (!b[0] || b[1] !== id) && `de volta, parou em ${b[1]}`], id); consoleLimpo(p, 'abrir e mudar de tamanho'); await p.fecha(); }
  { const id = await (async () => { const p = await abrir(), l = await paineis(p); await p.fecha(); return l.at(-1); })(), p = await abrir({ url: `${QUADRO}#${id}` }); prova('o endereço com # abre na seção', await p.js('QUADRO.onde') !== id && `abriu em ${await p.js('QUADRO.onde')}`, id);
    await p.tecla('Tab'); const foco = await p.la(() => document.activeElement.closest('.pano')?.id ?? document.activeElement.tagName); prova('o primeiro Tab entra na seção do endereço', foco !== id && `foi para ${foco}`); await p.fecha(); }
  // sem internet, com todas as imagens pedidas de uma vez, como quem já passeou pela mesa inteira
  { const p = await abrir({ semInternet: true }); await p.la(() => document.querySelectorAll('.de-fora img').forEach((i) => { i.loading = 'eager'; })); await dorme(3000); const m = await p.la(() => { const f = [...document.querySelectorAll('#mundo .de-fora')], im = f.filter((e) => e.querySelector('img')); return { fora: f.length, quebradas: im.length, tinha: MEDE.mortas.length, ditas: f.filter((e) => getComputedStyle(e, '::after').content.includes('não abriu')).length, sem: f.filter((e) => !e.querySelector('.cartaz__arte')).length, aviso: !document.querySelector('#aviso').hidden, nossas: [...document.querySelectorAll('.nossa img')].filter((i) => !i.naturalWidth).length }; });
    prova('sem internet: cartaz no lugar das imagens de fora, e aviso', [m.quebradas && `${m.quebradas} imagens quebradas à vista`, m.sem && `${m.sem} sem cartaz atrás`, m.tinha > 2 && !m.aviso && 'não avisou', m.tinha && !m.ditas && 'nenhum cartaz diz que a imagem não abriu', m.nossas && `${m.nossas} fotos nossas não abriram`], `${m.fora} lugares`); await p.fecha(); }
  { const p = await abre({ w: 1024, semScript: true }), { root } = await p.manda('DOM.getDocument', { depth: 1 }), caixas = async (s) => { const l = []; for (const nodeId of (await p.manda('DOM.querySelectorAll', { nodeId: root.nodeId, selector: s })).nodeIds) { const { model: { content: c } } = await p.manda('DOM.getBoxModel', { nodeId }); l.push([c[1], c[5]]); } return l; }, t = await caixas('.pano .titulo');
    prova('sem script: vira página que rola, com aviso', [t.some(([a], i) => i && a < t[i - 1][1]) && 'os títulos ficaram uns em cima dos outros', !(await caixas('.sem-script')).length && 'não avisa'], `${t.length} títulos`); await p.fecha(); }
  { const p = await abrir({ calma: true, antes: `Object.defineProperty(window, 'localStorage', { get() { throw new DOMException('negado', 'SecurityError'); } });` }); await p.la(() => { document.querySelector('#mundo .abre').click(); document.querySelector('.marcar').click(); });
    prova('sem lugar para guardar, marcar vale até fechar a página', [await p.js(`document.querySelector('#n-marcadas').textContent`) !== '1' && 'não marcou', ...p.erros()]); await p.tecla('Escape'); await p.tecla('0'); prova('com movimento reduzido, chega sem voar', [await p.js('QUADRO.voando') && 'voou', await p.js('QUADRO.onde') !== 'tudo' && 'não chegou']); await p.fecha(); }
  { const s = await serve(), p = await abrir({ url: s.url }); prova('por servir.mjs é o mesmo quadro', [!(await paineis(p)).length && 'não abriu', ...await p.la(() => [...document.fonts].filter((l) => l.status === 'error').map((l) => `não veio a letra ${l.family}`))]); consoleLimpo(p, 'por servir.mjs'); await p.fecha(); s.para(); }
}

// ---------------------------------------------------------------- o celular, com o dedo

async function celular() {
  for (const w of [390, 700]) {
    const p = await abrir({ w, h: 844, movel: true, calma: true }), ids = await paineis(p), m = { cortado: [], coberto: [], miudo: [], contraste: [] };
    prova(`${w} px: o mapa abre com o nosso jogo à vista`, await p.la(() => { const r = document.querySelector('.nosso-ponto')?.getBoundingClientRect(); return r && (r.left < 0 || r.right > innerWidth) ? `ele vai de ${Math.round(r.left)} a ${Math.round(r.right)} px` : ''; }));
    for (const id of ids) {
      await p.tamanho(w, Math.min(6000, await p.la((i) => document.getElementById(i).offsetHeight, id) + 110)); await p.la((i) => document.getElementById(i).scrollIntoView({ behavior: 'instant' }), id); await dorme(200);
      const q = await p.la((i) => MEDE.painel(i), id); m.cortado.push(...q.fora, ...q.cortado); m.coberto.push(...q.coberto); m.miudo.push(...q.miudo); if (w === 390) m.contraste.push(...await contraste(p, `#${id}`));
    }
    await p.tamanho(w, 844); prova(`${w} px: nada passa da largura nem sai cortado`, [await p.js('document.documentElement.scrollWidth - innerWidth') > 0 && 'a página anda de lado', ...m.cortado]); prova(`${w} px: nenhum texto coberto`, m.coberto); prova(`${w} px: letra de 18 px ou mais`, m.miudo);
    prova(`${w} px: todo alvo cabe no dedo (44 px)`, await p.la(() => MEDE.dedos())); prova(`${w} px: fileira que anda mostra a beira do próximo`, await p.la(() => MEDE.semBeira())); if (w === 390) { prova(`${w} px: contraste de 4,5 ou mais`, [...m.contraste, ...await contraste(p, '#abas, .ferramentas')]); await dedo(p, ids); } consoleLimpo(p, `${w} px`); await p.fecha();
  }
}
async function dedo(p, ids) {
  const y = () => p.js('Math.round(scrollY)'), PARTES = await p.js('QUADRO.PARTES'); let maus = [];
  for (const [a, [id]] of Object.entries(PARTES)) { await p.toca(`#abas a[data-aba="${a}"]`); const t = await p.la((i) => document.getElementById(i).getBoundingClientRect().top, id); if (Math.abs(t) > 90 && id !== ids.at(-1)) maus.push(`a aba ${a} parou a ${Math.round(t)} px de ${id}`); } prova('dedo: as abas levam à seção', maus);
  maus = [await p.la(() => { scrollTo({ top: 0, behavior: 'instant' }); return ''; })]; const alvos = await p.la(() => [...document.querySelectorAll('.pano')].map((e) => e.querySelector('.abre')?.dataset.peca).filter(Boolean).filter((_, i) => i % 4 === 0).slice(0, 4));
  for (const id of alvos) { await p.toca(`#mundo .abre[data-peca="${id}"]`); const antes = await y(), f = await p.la(() => { const r = document.querySelector('#folha').getBoundingClientRect(); return r.left <= 0 && r.top <= 0 && r.right >= innerWidth && r.bottom >= innerHeight; }); if (await aberta(p) !== id || !f) maus.push(`${id}: o cartão não abriu cobrindo a tela`); await p.toca('#folha .marcar'); await p.js('history.back()'); await dorme(400); if (await aberta(p) || Math.abs(await y() - antes) > 3) maus.push(`${id}: o gesto de voltar não fechou o cartão no mesmo lugar`); } prova('dedo: o cartão cobre a tela, e voltar fecha no mesmo lugar', maus, `${alvos.length} cartões`);
  await p.toca('#b-marcadas'); await dorme(300); const f = await p.la(() => { const vis = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; }, l = [...document.querySelectorAll('#mundo .marcada')].filter(vis); return { ids: [...new Set(l.map((e) => e.dataset.id))], lado: document.documentElement.scrollWidth - innerWidth, outros: MEDE.linhas('#mundo').filter((a) => !a.e.closest('.marcada')).map((a) => a.t).filter((t, i, q) => q.indexOf(t) === i) }; }), titulos = await p.la(() => [...document.querySelectorAll('.pano .titulo')].map((t) => t.textContent.trim()));
  const cor = await contraste(p, '#mundo .marcada, #marcadas-topo'); await p.toca('#b-solta'); prova('dedo: as marcadas ficam sozinhas, cada uma na sua seção', [f.ids.length !== alvos.length && `aparecem ${f.ids.length} de ${alvos.length}`, f.lado > 0 && 'a página anda de lado', ...f.outros.filter((t) => !titulos.some((q) => q.includes(t))).map((t) => `sobrou à vista: "${t}"`), await p.js(`document.documentElement.classList.contains('so-marcadas')`) && '"Mostrar tudo" não saiu', ...cor]); await p.js('localStorage.clear()');
  const fila = await p.la(() => { const e = MEDE.filas().find((x) => !x.matches('.mapa-janela')); if (!e) return null; window.__f = e; e.scrollIntoView({ block: 'center', behavior: 'instant' }); const r = e.getBoundingClientRect(); return [r.top + r.height / 2, e.scrollLeft]; });
  if (fila) { await dorme(200); const antes = await y(); await p.dedo('touchStart', [300, fila[0]]); for (let i = 1; i <= 14; i++) { await p.dedo('touchMove', [300 - i * 15, fila[0]]); await dorme(16); } await p.dedo('touchEnd'); await dorme(600); prova('dedo: a fileira anda, a página não, e nada abre', [await p.js('__f.scrollLeft') < fila[1] + 60 && 'a fileira não andou', Math.abs(await y() - antes) > 3 && 'a página andou', await aberta(p) && 'abriu um cartão']); }
  const alfinete = await p.la(() => { const c = document.querySelector('.mapa__alfinetes circle'); if (!c) return null; const j = document.querySelector('.mapa-janela'); j.scrollIntoView({ block: 'center', behavior: 'instant' }); const r = c.getBoundingClientRect(), q = j.getBoundingClientRect(); j.scrollLeft += r.left - q.left - q.width / 2; const s = c.getBoundingClientRect(); return [s.left + s.width / 2, s.top + s.height / 2, document.querySelector('.mapa .ponto').dataset.id]; });
  if (alfinete) { await dorme(200); await p.dedo('touchStart', alfinete.slice(0, 2)); await p.dedo('touchEnd'); await dorme(400); prova('dedo: no mapa, tocar o alfinete abre o vizinho', !await aberta(p) && 'não abriu'); await p.js('history.back()'); await dorme(300); }
}

// ---------------------------------------------------------------- partida

const GRUPOS = { molde, mesa, uso, casos, celular }, pedidos = process.argv.slice(2), estranho = pedidos.find((g) => !Object.hasOwn(GRUPOS, g)); if (estranho) { console.error(`Parei: não há o grupo "${estranho}". Os que existem: ${Object.keys(GRUPOS).join(', ')}.`); process.exit(1); }
const m = spawnSync(process.execPath, [path.join(AQUI, 'montar.mjs')], { encoding: 'utf8' }); prova('montar.mjs monta o quadro', m.status ? m.stderr.trim() : ''); if (m.status) process.exit(1);
for (const [nome, faz] of Object.entries(GRUPOS)) if (!pedidos.length || pedidos.includes(nome)) { console.log(`\n${nome}`); try { await faz(); } catch (e) { prova(`${nome}: a prova parou no meio`, e.stack.split('\n').slice(0, 4).join('\n         ')); } }
await desliga();
console.log(`\n${n} provas, ${falhas} ${falhas === 1 ? 'falha' : 'falhas'}, ${Math.round((Date.now() - comeco) / 1000)} s`); process.exitCode = falhas ? 1 : 0;
