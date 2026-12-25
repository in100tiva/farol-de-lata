// Confere os arquivos deste jogo contra o contrato (contrato.mjs) e diz o que consertar, com o lugar exato.
//
//   node validar.mjs                       tudo: dados/*.json, fotos.json e textos.mjs, e um contra o outro
//   node validar.mjs dados/mercado.json    só um arquivo (vale também o nome: mercado, arte, textos...)
//   node validar.mjs contrato              escreve de novo o CONTRATO.md a partir de contrato.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { AQUI, CASA, existe, leJson, leTextos, nomeDe } from './casa.mjs';
import { CARTAO, DADOS, FONTE, FOTOS, licao, TETO_DO_CARTAO, TEXTOS } from './contrato.mjs';

export const palavras = (s) => String(s ?? '').trim().split(/\s+/).filter(Boolean).length;
export const semAcento = (s) => String(s ?? '').normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const DIA = /^(\d{4})(-(0[1-9]|1[0-2])(-(0[1-9]|[12]\d|3[01]))?)?$/;
const EMOJI = /\p{Extended_Pictographic}/u;
const curto = (v) => { const s = JSON.stringify(v) ?? 'nada'; return s.length > 60 ? `${s.slice(0, 57)}...` : s; };

// ---------------------------------------------------------------- a forma: tipo, limite, chave que falta ou sobra

const CONFERE = {
  texto(v, r, diz) {
    if (typeof v !== 'string' || !v.trim()) return diz(`precisa de um texto; veio ${curto(v)}`);
    const n = palavras(v); if (n > r.max) diz(`tem ${n} palavras, e o teto é ${r.max}`);
    if (EMOJI.test(v)) diz('tem emoji; escreva a ideia em palavras');
    if (v.includes('*') && !r.destaque) diz('tem asterisco, que só vale em título de painel');
  },
  numero(v, r, diz) {
    if (v === null && r.nulo) return;
    if (typeof v !== 'number' || Number.isNaN(v)) return diz(`precisa de um número, sem aspas; veio ${curto(v)}`);
    if (v < r.min || v > r.max) diz(`${v} está fora do intervalo de ${r.min} a ${r.max}`);
    if (r.inteiro && !Number.isInteger(v)) diz(`${v} precisa ser inteiro`);
  },
  medida: (v, r, diz) => { if (typeof v !== 'number' && !/^<\d+([.,]\d+)?$/.test(v)) diz(`precisa ser um número ou um teto como "<5"; veio ${curto(v)}`); },
  dia: (v, r, diz) => { if (!DIA.test(v)) diz(`precisa ser uma data AAAA-MM-DD (ou AAAA-MM, ou "AAAA", se é só o que se sabe); veio ${curto(v)}`); },
  endereco(v, r, diz) { let u; try { u = new URL(v); } catch { /* cai no erro de baixo */ } if (!/^https?:$/.test(u?.protocol ?? '')) diz(`precisa ser um endereço que começa por https://; veio ${curto(v)}`); },
  cor: (v, r, diz) => { if (!/^#[0-9a-f]{6}$/i.test(v)) diz(`precisa ser uma cor como "#C8523B"; veio ${curto(v)}`); },
  um: (v, r, diz) => { if (!r.opcoes.includes(v)) diz(`precisa ser ${ou(r.opcoes.map((o) => `"${o}"`))}; veio ${curto(v)}`); },
  sim: (v, r, diz) => { if (typeof v !== 'boolean') diz(`precisa ser true ou false, sem aspas; veio ${curto(v)}`); },
  foco: (v, r, diz) => { if (!/^(\d+(\.\d+)?% \d+(\.\d+)?%( [1-3](\.\d+)?x)?|inteira)$/.test(v)) diz(`precisa ser como "50% 20%", "50% 20% 1.4x" ou "inteira"; veio ${curto(v)}`); },
  caminho: (v, r, diz) => { if (typeof v !== 'string' || !v) diz(`precisa ser um caminho como "mercado/mecanicas/Nome" ou "desenho"; veio ${curto(v)}`); },
  lista(v, r, diz, onde, erros) {
    if (!Array.isArray(v)) return diz(`precisa ser uma lista [ ]; veio ${curto(v)}`);
    if (v.length < r.min) diz(`tem ${v.length} de no mínimo ${r.min}`);
    if (v.length > r.max) diz(`tem ${v.length}, e o máximo é ${r.max}`);
    v.forEach((x, i) => forma(x, r.item, `${onde}[${i}]${apelido(x)}`, erros));
  },
  porNome(v, r, diz, onde, erros) {
    if (!eFicha(v)) return diz(`precisa ser { "nome": ... }; veio ${curto(v)}`);
    for (const [k, x] of Object.entries(v)) forma(x, r.item, `${onde}["${k}"]`, erros);
  },
  variantes(v, r, diz, onde, erros) {
    const campos = r.casos[v?.tipo]; if (!campos) return diz(`precisa de "tipo": ${ou(Object.keys(r.casos))}; veio ${curto(v?.tipo)}`);
    const { tipo, ...resto } = v; CONFERE.ficha(resto, { campos }, diz, onde, erros);
  },
  ficha(v, r, diz, onde, erros) {
    if (!eFicha(v)) return diz(`precisa ser uma ficha { }; veio ${curto(v)}`);
    const nomes = Object.keys(r.campos).map((k) => k.replace('?', ''));
    for (const [chave, regra] of Object.entries(r.campos)) {
      const k = chave.replace('?', ''), falta = v[k] === undefined || (v[k] === null && !regra.nulo);
      if (!falta) forma(v[k], regra, onde ? `${onde}.${k}` : k, erros);
      else if (k === chave) erros.push(`${onde ? `${onde}.` : ''}${k}: falta.${regra.nota ? ` ${regra.nota}` : ''}`);
    }
    for (const k of Object.keys(v)) if (!nomes.includes(k)) diz(`a chave "${k}" não existe no contrato; ${parecida(k, nomes)}`);
  },
};
const eFicha = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const ou = (l) => (l.length > 1 ? `${l.slice(0, -1).join(', ')} ou ${l.at(-1)}` : l[0]);
const NOMES = ['nome', 'jogo', 'titulo', 'tema', 'risco', 'momento', 'passo', 'ideia', 'padrao'];
export const nomesDe = (x) => (eFicha(x) ? NOMES.map((k) => x[k]).filter((v) => typeof v === 'string') : []);
const apelido = (x) => { const n = nomesDe(x)[0]; return n ? ` (${n})` : ''; };
/** Erro de digitação é o caso comum: sugere a chave que contém a outra, ou a que começa mais igual. */
const parecida = (k, nomes) => { const igual = (n) => { let i = 0; while (i < n.length && n[i] === k[i]) i++; return n.includes(k) || k.includes(n) ? 99 : i; }, s = nomes.toSorted((a, b) => igual(b) - igual(a))[0]; return igual(s) > 2 ? `talvez seja "${s}"` : `as que existem são: ${nomes.join(', ')}`; };

function forma(v, regra, onde, erros) {
  CONFERE[regra.tipo](v, regra, (m) => { erros.push(`${onde}: ${m}.${regra.nota && !/não existe no contrato/.test(m) ? ` ${regra.nota}` : ''}`); }, onde, erros);
}

// ---------------------------------------------------------------- o que a forma não vê, dentro de um arquivo

const repetidos = (l) => l.filter((x, i) => l.indexOf(x) !== i);
const JUNTAS = {
  mercado(d, diz) {
    d.generos.forEach((g, i) => { if (g.taxas.length !== d.reguas.length) diz(`generos[${i}] (${g.nome}).taxas tem ${g.taxas.length}, e há ${d.reguas.length} em reguas. Ponha null onde a régua não mediu`); else if (g.taxas.every((t) => t === null)) diz(`generos[${i}] (${g.nome}) não tem taxa em régua nenhuma: tire o gênero ou ache o número`); });
    if (d.mecanicas.filter((m) => m.encaixe >= 9).length > 6) diz('mecanicas: mais de 6 com encaixe 9 ou 10. Se tudo vem primeiro, nada vem: baixe a nota das que podem esperar');
    if (d.generos.filter((g) => g.nosso).length > 3) diz('generos: mais de 3 com "nosso": true. Um jogo não cabe em tantas prateleiras');
    d.precos?.faixas.forEach((f, i) => { if (f.valores.length !== d.precos.series.length) diz(`precos.faixas[${i}].valores tem ${f.valores.length}, e há ${d.precos.series.length} em series`); });
    d.equipes.forEach((e, i) => { if (!(e.copias && e.pessoas && e.meses) && !e.receita_usd) diz(`equipes[${i}] (${e.jogo}) precisa de receita_usd, ou de pessoas, meses e copias juntos. Se a fonte não diz, tire a equipe`); });
    if (!d.mecanicas.some((m) => m.encaixe < 7)) diz('mecanicas: todas têm encaixe 7 ou mais. Falta o que fica de fora: pelo menos uma que paga e não serve a este jogo');
  },
  analogos: (d, diz) => { const ha = d.jogos.map((j) => j.nome); (d.padroes ?? []).forEach((p, i) => p.jogos.filter((n) => !ha.includes(n)).forEach((n) => diz(`padroes[${i}].jogos cita "${n}", que não está em jogos`))); },
  concorrentes(d, diz) {
    const ha = d.jogos.map((j) => j.nome); d.mapa.pontos.filter((p) => !ha.includes(p.nome)).forEach((p) => diz(`mapa.pontos cita "${p.nome}", que não está em jogos`));
    repetidos(d.mapa.pontos.map((p) => `${p.x};${p.y}`)).forEach((p) => diz(`mapa.pontos: dois jogos no mesmo lugar (${p}). Separe-os um pouco, ou diga por que são iguais`));
  },
  arte: (d, diz) => { d.paletas.forEach((p, i) => ['sombra', 'chao'].forEach((k) => { if (/^#0{6}$/.test(p[k])) diz(`paletas[${i}] (${p.momento}).${k} é preto puro. Sombra tem cor: puxe para o azul, o verde ou o marrom da cena`); })); },
};
/** Toda fonte de um objeto, com o caminho até ela. */
export function* fontesEm(v, onde = '') {
  if (Array.isArray(v)) for (const [i, x] of v.entries()) yield* fontesEm(x, `${onde}[${i}]${apelido(x)}`);
  else if (eFicha(v)) { if (v.url && v.quem) yield [v, onde]; for (const [k, x] of Object.entries(v)) if (typeof x === 'object') yield* fontesEm(x, onde ? `${onde}.${k}` : k); }
}
const DE_MENTIRA = /\.(invalid|example|test)$|(^|\.)example\.(com|org|net)$/;
const host = (u) => new URL(u).hostname.replace(/^(www|m)\./, '');

/** Confere um valor já lido. `qual` é mercado, mecanicas, analogos, concorrentes, arte, fotos ou textos. */
export function valida(qual, valor) {
  const erros = []; forma(valor, { ...DADOS, fotos: FOTOS, textos: TEXTOS }[qual], '', erros);
  if (erros.length) return erros; // com a forma errada, o resto só repetiria o erro
  const diz = (m) => erros.push(`${m}.`);
  JUNTAS[qual]?.(valor, diz);
  for (const [k, l] of Object.entries(valor)) if (Array.isArray(l)) repetidos(l.map((x) => nomesDe(x)[0]).filter(Boolean)).forEach((n) => diz(`${k}: "${n}" aparece duas vezes`));
  if (qual === 'fotos') repetidos(valor.map((f) => f.nome)).forEach((n) => diz(`duas receitas com o nome "${n}"`));
  for (const [chave, [linha, ...blocos]] of Object.entries(CARTAO[qual] ?? {})) [valor[chave]].flat().forEach((x, i) => {
    const conta = [linha, ...blocos.flatMap((b) => b.slice(1))].map((k) => [k, palavras([x[k]].flat().join(' '))]).filter(([, n]) => n), soma = conta.reduce((s, [, n]) => s + n, 0);
    if (soma > TETO_DO_CARTAO) diz(`${chave}${Array.isArray(valor[chave]) ? `[${i}]${apelido(x)}` : ''}: o cartão soma ${soma} palavras (${conta.map((c) => c.join(' ')).join(', ')}), e o teto é ${TETO_DO_CARTAO}`);
  });
  if (DADOS[qual]) for (const [f, onde] of fontesEm(valor)) {
    if (f.data > valor.lido_em) diz(`${onde}: a fonte tem data ${f.data}, depois de lido_em (${valor.lido_em})`);
    if (DE_MENTIRA.test(host(f.url)) && !valor.exemplo) diz(`${onde}: ${f.url} é endereço inventado, que só vale na pasta exemplo`);
  }
  return erros;
}

// ---------------------------------------------------------------- um arquivo contra o outro

/** Onde cada jogo é contado. A ordem é a de quem manda: a contagem dos análogos vale no quadro inteiro. */
const contagens = (D) => [
  ...(D.analogos?.jogos ?? []).map((j) => [j.nome, j, 'analogos.jogos']),
  ...(D.concorrentes?.jogos ?? []).map((j) => [j.nome, j, 'concorrentes.jogos']),
  ...(D.mercado?.mecanicas ?? []).flatMap((m) => m.exemplos.map((e) => [e.jogo, e, `mercado.mecanicas (${m.nome}).exemplos`])),
];
export function cruza(D) {
  const erros = [], conta = new Map(), nomeDoSite = new Map(), nomePorId = new Map();
  for (const [nome, j, onde] of contagens(D)) {
    const a = conta.get(nome); if (j.avaliacoes == null) { /* a loja dele não publica a conta: não há o que comparar */ } else if (!a) conta.set(nome, [j.avaliacoes, onde]);
    else if (Math.abs(a[0] - j.avaliacoes) > Math.max(a[0], j.avaliacoes) * 0.03) erros.push(`${nome} tem ${a[0]} avaliações em ${a[1]} e ${j.avaliacoes} em ${onde}. Leia a loja de novo e use um número só.`);
    if (j.appid) { const n = nomePorId.get(j.appid); if (n && n !== nome) erros.push(`o appid ${j.appid} se chama "${n}" em um lugar e "${nome}" em ${onde}. Escolha um nome só.`); nomePorId.set(j.appid, nome); }
  }
  for (const [arquivo, d] of Object.entries(D)) for (const [f, onde] of fontesEm(d)) {
    const h = host(f.url), a = nomeDoSite.get(h); if (!a) nomeDoSite.set(h, [f.quem, `${arquivo}: ${onde}`]);
    else if (a[0] !== f.quem) erros.push(`o site ${h} se chama "${a[0]}" em ${a[1]} e "${f.quem}" em ${arquivo}: ${onde}. Escolha um nome só.`);
  }
  return erros;
}

// ---------------------------------------------------------------- CONTRATO.md

const TIPO = {
  texto: (r) => `texto, até ${r.max} ${r.max > 1 ? 'palavras' : 'palavra'}`, numero: (r) => `${r.inteiro ? 'inteiro' : 'número'} de ${r.min.toLocaleString('pt-BR')} a ${r.max.toLocaleString('pt-BR')}${r.nulo ? ' ou null' : ''}`,
  medida: () => 'número ou "<5"', dia: () => 'data', endereco: () => 'endereço', cor: () => 'cor #RRGGBB', um: (r) => ou(r.opcoes.map((o) => `\`${o}\``)), sim: () => 'true ou false', foco: () => 'foco', caminho: () => 'caminho',
  ficha: () => 'ficha { }', porNome: (r) => `{ nome: ${tipoDe(r.item)} }`, variantes: () => 'bloco',
  lista: (r) => (r.item === FONTE ? `lista de ${r.min} a ${r.max} fontes` : `lista de ${r.min === r.max ? r.min : `${r.min} a ${r.max}`}${eSimples(r.item) ? `: ${tipoDe(r.item)}${r.item.tipo === 'texto' ? ' cada' : ''}` : ''}`),
};
const tipoDe = (r) => TIPO[r.tipo](r), eSimples = (r) => !['ficha', 'variantes'].includes(r.tipo);
/** Uma linha por chave. Peça que se repete é explicada só na primeira vez; `visto` lembra quais, e onde apareceu a primeira lição. */
function linhas(r, onde, visto) {
  if (r.tipo === 'lista') return eSimples(r.item) || r.item === FONTE ? [] : linhas(r.item, `${onde}[]`, visto);
  if (r.tipo === 'variantes') return Object.entries(r.casos).flatMap(([t, campos]) => [`| **tipo: \`${t}\`** | | |`, ...linhas({ tipo: 'ficha', campos }, '', visto)]);
  if (r.tipo !== 'ficha') return [];
  const eLicao = r.campos['quem?'] === licao['quem?'], primeira = visto.get(licao); if (eLicao && !primeira) visto.set(licao, onde);
  return [...Object.entries(r.campos).filter(([k, x]) => !(eLicao && primeira && licao[k] === x)).flatMap(([k, x]) => { const nome = k.replace('?', ''), aqui = `${onde ? `${onde}.` : ''}${nome}`, nota = visto.has(x) ? '' : x.nota || (x.item?.nota ?? ''); visto.set(x, aqui);
    return [`| \`${aqui}\` | ${tipoDe(x)}${k === nome ? '' : ' (pode faltar)'} | ${nota} |`, ...linhas(x, aqui, visto)]; }), ...(eLicao && primeira ? [`| \`${onde}\` | mais \`${Object.keys(licao).map((k) => k.replace('?', '')).join('`, `')}\` | Como em \`${primeira}\`. |`] : [])];
}
const tabela = (r, visto = new Map()) => ['| Chave | Tipo e limite | O que vai ali |', '|---|---|---|', ...linhas(r, '', visto)].join('\n');
/** JSON que cabe na leitura: em uma linha só quando dá, e com um item de cada lista. */
const enxuto = (v, r = '') => { const s = JSON.stringify(v).replaceAll('":', '": ').replaceAll(',"', ', "').replaceAll('},{', '}, {'); if (s.length < 220 || typeof v !== 'object') return s;
  const d = `${r}  `, [a, b] = Array.isArray(v) ? '[]' : '{}'; return `${a}\n${Object.entries(v).map(([k, x]) => `${d}${Array.isArray(v) ? '' : `"${k}": `}${enxuto(x, d)}`).join(',\n')}\n${r}${b}`; };
const amostra = (v) => (Array.isArray(v) ? v.slice(0, typeof v[0] === 'object' ? 1 : 3).map(amostra) : eFicha(v) ? Object.fromEntries(Object.entries(v).filter(([k]) => k !== 'exemplo').map(([k, x]) => [k, amostra(x)])) : v);

const DIZ = {
  mercado: 'Que gêneros e mecânicas dão retorno, quem já conseguiu com equipe pequena, como se lança e o que pesa contra.',
  mecanicas: 'Como fazer o verbo do jogo divertir por horas. Quase tudo daqui alimenta o `docs/desenho.md`; no quadro, aparece quando um texto cita.',
  analogos: 'Os jogos com que este aprende, um por mecânica: o que levamos e o que não repetir.',
  concorrentes: 'Quem disputa o mesmo lugar, o mapa e os nomes.',
  arte: 'Regras visuais que viram número, paletas, escala, matéria, câmera e referências.',
};
/** O teto que soma campos: cada campo pode caber no dele, e o cartão inteiro não. */
const tetos = (n) => Object.entries(CARTAO[n] ?? {}).filter(([, c]) => c.length > 1).map(([l, [linha, ...blocos]]) => `\n- \`${l}\`: ${[linha, ...blocos.flatMap((b) => b.slice(1))].map((k) => `\`${k}\``).join(' + ')}`).join('');
export function contratoEscrito() {
  const ex = (n) => leJson(path.join(AQUI, 'exemplo', 'dados', `${n}.json`)).valor;
  return `<!-- Escrito por "node validar.mjs contrato" a partir de contrato.mjs. Não edite aqui: mude lá e rode de novo. -->
# Contrato dos dados

Cada frente de pesquisa grava **um** arquivo em \`docs/pesquisa/dados/\` e roda \`node validar.mjs dados/<arquivo>.json\` até sair "ok". As chaves são estas, sem inventar nem renomear. **Leia até "O que se repete" e, depois, só a seção do seu arquivo.** O que aparece mais de uma vez na mesma seção é explicado na primeira.

1. **Número tem fonte e data.** O que você não confirmou fica de fora, entra com confiança \`baixa\` ou vai para \`lacunas\`.
2. **Palavra tem teto.** Os textos vão direto para a mesa e para os cartões; o que passa do teto não cabe. Português do Brasil, frase curta, sem enfeite.
3. **Manchete afirma.** "Falar já é jogar" serve. "Análise de comunicação" não.
4. **Imagem é endereço**, conferido (responde 200, tipo de imagem). Nenhum arquivo de outro jogo entra na pasta.
5. **O mesmo jogo tem o mesmo nome e o mesmo total de avaliações** em todos os arquivos.

## O que se repete

- **data**: \`"2026-09-27"\`, \`"2026-09"\` ou \`"2026"\`, entre aspas. Nunca depois de \`lido_em\`.
- **confianca**: \`alta\` é número lido na origem; \`media\`, fonte boa com conta ou interpretação no meio; \`baixa\`, estimativa, contagem nossa ou uma fonte fraca só.
- **fontes**: lista de fichas assim. A assinatura do quadro ("Nome do site, mês/ano") sai de \`quem\` e \`data\`.

${tabela(FONTE)}

${Object.entries(DADOS).map(([n, r]) => `## dados/${n}.json\n\n${DIZ[n]}\n\n${tabela(r)}\n\n**Teto do cartão.** Estes campos saem juntos em um cartão e somam até ${TETO_DO_CARTAO} palavras, mesmo com cada um dentro do limite dele:\n${tetos(n)}\n\nExemplo, com um item de cada lista. O jogo e os números são inventados:\n\n\`\`\`json\n${enxuto(amostra(ex(n)))}\n\`\`\``).join('\n\n')}

## fotos.json

Lista de receitas de foto do nosso jogo, lida por \`fotos.mjs\`. Antes de a foto existir, a receita já desenha o esboço.

${tabela(FOTOS)}

\`\`\`json
${enxuto(leJson(path.join(AQUI, 'exemplo', 'fotos.json')).valor.slice(0, 2))}
\`\`\`

## textos.mjs

O que se escreve à mão, depois da pesquisa. Um \`export const\` por seção; seção que falta some do quadro. Veja \`exemplo/textos.mjs\` inteiro.

- **Caminho** (\`de\`): arquivo, lista e nome, com barra: \`"mercado/mecanicas/Falar já é jogar"\`. Serve qualquer nome do item (\`nome\`, \`titulo\`, \`jogo\`, \`tema\`, \`risco\`). \`"desenho"\` é o \`docs/desenho.md\`.
- **Todo número da linha** (em \`n\`, \`t\`, \`prova\`, \`levamos\`...) precisa estar, igual, em um dos lugares de \`de\`.
- **Cartão**: tudo que ele mostra soma até 90 palavras.

${tabela(TEXTOS)}
`;
}

// ---------------------------------------------------------------- linha de comando

const ARQUIVOS = [...Object.keys(DADOS).map((n) => [n, path.join('dados', `${n}.json`)]), ['fotos', 'fotos.json'], ['textos', 'textos.mjs']];
export async function leTudo() {
  const lido = {}, erros = [], falta = [];
  for (const [qual, arq] of ARQUIVOS) {
    const cheio = path.join(CASA, arq); if (!existe(cheio)) { falta.push(nomeDe(cheio)); continue; }
    const { valor, erro } = qual === 'textos' ? await leTextos() : leJson(cheio), l = erro ? [erro] : valida(qual, valor);
    if (l.length) erros.push(...l.map((e) => `${nomeDe(cheio)}: ${e}`)); else lido[qual] = valor;
  }
  if (!erros.length) erros.push(...cruza(Object.fromEntries(Object.keys(DADOS).filter((n) => lido[n]).map((n) => [n, lido[n]]))));
  return { lido, erros, falta };
}

async function principal([alvo]) {
  if (alvo === 'contrato') { fs.writeFileSync(path.join(AQUI, 'CONTRATO.md'), contratoEscrito()); console.log('CONTRATO.md escrito.'); return; }
  const mostra = (erros, bom) => { for (const e of erros) console.log(`FALHA  ${e}`); console.log(erros.length ? `${erros.length} para consertar. O formato está em CONTRATO.md.` : bom); if (erros.length) process.exitCode = 1; };
  if (!alvo) { const { erros, falta } = await leTudo(); if (falta.length) console.log(`Ainda não existe: ${falta.join(', ')}`); mostra(erros, 'ok     tudo no contrato'); return; }
  const qual = path.basename(alvo).replace(/\.(json|mjs)$/, ''), arq = ARQUIVOS.find(([n]) => n === qual)?.[1];
  if (!arq) { console.error(`Parei: não conheço "${alvo}". Os arquivos são: ${ARQUIVOS.map(([, a]) => a.replaceAll('\\', '/')).join(', ')}`); process.exit(1); }
  const cheio = existe(path.resolve(alvo)) ? path.resolve(alvo) : path.join(AQUI, arq); // nunca o do exemplo: "ok" no lugar de um arquivo que falta engana
  const { valor, erro } = qual === 'textos' ? await leTextos(cheio) : leJson(cheio);
  mostra((erro ? [erro] : valida(qual, valor)).map((e) => `${nomeDe(cheio)}: ${e}`), `ok     ${nomeDe(cheio)}`);
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await principal(process.argv.slice(2));
