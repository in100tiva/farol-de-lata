// Desenha as seções do quadro a partir de dados/*.json e textos.mjs: o HTML de cada painel e a lista de peças, que é o
// que abre em cartão. Nada aqui sabe de que jogo se trata. Seção sem texto, ou sem o dado dela, não sai: some com a aba.
import { cartaz, esboco } from './desenhos.mjs';
import { assinatura, decimal, fiscal, mes, milhar, porExtenso } from './conferir.mjs';
import { CARTAO, TETO_DO_CARTAO } from './contrato.mjs';
import { assenta } from './mapa.mjs';
import { fontesEm, nomesDe, palavras, semAcento } from './validar.mjs';

const ESC = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' };
/** Texto para a página. Número e unidade não se separam na quebra de linha. */
export const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ESC[c]).replace(/(\d) (mil|milhão|milhões|cm|mm|m|km\/h|s|min|h|meses|pessoas?|pontos)(?![\wÀ-ú])/g, '$1\u00a0$2').replace(/(R\$|US\$) (?=\d)/g, '$1\u00a0');
/** O trecho entre *asteriscos* sai na cor do nosso jogo. */
const manchete = (s) => esc(s).replace(/\*([^*]+)\*/g, '<em>$1</em>');
const semAsterisco = (s) => s.replaceAll('*', '');
const maiuscula = (s) => s[0].toUpperCase() + s.slice(1);
export const ic = (n) => `<svg class="ic" aria-hidden="true"><use href="#i-${n}"/></svg>`;
const EMBLEMA = '<svg class="emblema" aria-hidden="true"><use href="#emblema"/></svg>';
const leitor = (t) => `<span class="so-leitor">${esc(t)}</span>`;
const pc = (v) => `${+(v * 100).toFixed(2)}%`, fr = (v) => +v.toFixed(3);
const gente = (n) => `${n} ${n > 1 ? 'pessoas' : 'pessoa'}`;
const dia = (d) => d.split('-').reverse().join('/');
const slug = (s) => semAcento(s).replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 40);
/** Captura da Steam e foto da Wikimedia em tamanho de peça; o cartão usa o endereço inteiro. */
const media = (u) => u.replace(/(wikimedia\.org\/wikipedia\/commons)(\/.\/..\/)([^/]+)$/, '$1/thumb$2$3/1280px-$3'); // o arquivo original da Wikimedia chega a 1 MB: na mesa, apareceria pela metade
const menor = (u) => media(u).replace(/(steamstatic.*ss_[0-9a-f]+)(?:\.1920x1080)?\.jpg/, '$1.600x338.jpg').replace(/(wikimedia.*\/)1280px-/, '$1500px-');

/** n peças em fileiras de até `cabem`, sem deixar buraco: as de cima ficam com menos peças, e por isso maiores. */
const reparte = (n, cabem) => { const f = Math.ceil(n / cabem); return Array.from({ length: f }, (_, i) => Math.floor((n + i) / f)); };
/** O que fica ao lado de uma foto grande: até três em uma fileira, até oito em duas. */
const emVolta = (n) => reparte(n, n < 4 ? 3 : Math.ceil(n / 2));
const mdc = (a, b) => (b ? mdc(b, a % b) : a);
/** O style de uma grade em que cada fileira tem a sua conta de peças: o da lista e o de cada peça. */
const grade = (fileiras) => { const n = fileiras.reduce((a, b) => (a * b) / mdc(a, b), 1); return { lista: `--grade:${n};--fileiras:${fileiras.length}`, peca: fileiras.flatMap((t) => Array(t).fill(`--vao:${n / t}`)) }; };

/** Onde procurar o número de um título ou de uma linha que não cita lugar. */
const PERTO = { mercado: ['mercado', 'analogos', 'concorrentes', 'desenho'], mecanicas: ['mercado', 'mecanicas', 'desenho'], parecidos: ['analogos', 'desenho'], vizinhos: ['concorrentes', 'desenho'], arte: ['arte', 'desenho'], jogo: ['desenho', 'mecanicas'] };
const NIVEIS = ['baixa', 'media', 'alta'];

/** `fotoDe(nome)` dá o endereço de uma foto nossa, ou nada se ela ainda não existe; `desenhado(id)`, o viewBox do símbolo
 *  com esse nome, ou nada; `largura(texto)` mede na letra do tema. */
export function secoes({ D, T, receitas, desenho, fotoDe, desenhado, largura }) {
  const F = fiscal(D, desenho), { diz, confere, assina, lugar } = F;
  const pecas = {}, listas = {}, usadas = new Set(), avisos = [], doJogo = new Map(); let aba = '';

  // ---------------------------------------------------------------- miudezas que todas as seções usam

  const solta = (linhas, perto, dono) => { const de = perto.filter((n) => (n === 'desenho' ? desenho !== null || perto === PERTO.jogo : D[n])); linhas.forEach((l) => confere(l, de, dono)); };
  const daFonte = (f) => [f.titulo ? `${f.quem}: ${f.titulo}` : f.quem, f.url, mes(f.data), f.diz];
  const fontes = (l) => (l ?? []).map(daFonte);
  const menosCerta = (l) => NIVEIS[Math.min(...l.map((x) => NIVEIS.indexOf(x?.confianca)).filter((i) => i >= 0))];

  /** Põe a peça na lista e devolve o id dela. O id sai do nome: a marca da pessoa sobrevive a uma montagem nova. */
  function peca(grupo, nome, p) {
    const id = `${grupo}-${slug(nome)}`, b = (p.b ?? []).filter(([, t]) => t), n = palavras([p.l, ...b.map((x) => x[1]), ...(p.passos ?? []).flat()].join(' '));
    if (pecas[id]) diz(`"${p.t}" e "${pecas[id].t}" viram o mesmo cartão (${id}). Dê nomes diferentes.`);
    if (n > TETO_DO_CARTAO) diz(`o cartão "${p.t}" tem ${n} palavras, e o teto é ${TETO_DO_CARTAO}. Corte em ${p.nosso ? 'textos.mjs' : 'textos.mjs ou no dado'}.`);
    if (b.length > 4) diz(`o cartão "${p.t}" tem ${b.length} blocos, e cabem quatro.`);
    pecas[id] = { s: aba, ...p, b, f: [...new Map((p.f ?? []).map((f) => [f[1], f])).values()] };
    return id;
  }
  /** O cartão de uma ficha dos dados, pelo mapa do contrato. */
  const daFicha = (arquivo, lista, x) => { const [linha, ...blocos] = CARTAO[arquivo][lista];
    return { t: x.titulo ?? nomesDe(x)[0], l: x[linha], b: blocos.map(([r, ...ks]) => [r, ks.flatMap((k) => x[k] ?? []).join(' ')]), c: x.confianca, f: fontes(x.fontes) }; };
  /** Uma linha escrita à mão: confere número e assinatura e junta as fontes dos lugares citados. Quem assina vem primeiro. */
  function licao(grupo, x, dono, mais = {}) {
    for (const l of [x.n, x.titulo, x.t, x.licao, x.prova, x.perto, x.levamos, x.evitamos]) if (l) confere(l, x.de, dono);
    assina(x.quem, x.de, dono);
    const onde = (x.de ?? []).filter((c) => c.includes('/')).map((c) => lugar(c, dono)), f = onde.flatMap((v) => [...fontesEm(v)].map(([q]) => q)), quem = x.quem ?? '';
    return peca(grupo, x.titulo, { t: x.titulo, n: x.n, l: x.licao ?? x.t, b: [['Prova', [x.licao && x.t, x.prova].filter(Boolean).join(' ')], ['Quem chegou perto', x.perto], ['Levamos', x.levamos], ['Evitamos', x.evitamos]], q: quem, c: menosCerta(onde), f: fontes(f.toSorted((a, b) => quem.includes(assinatura(b)) - quem.includes(assinatura(a)))), ...mais });
  }

  /** O botão que abre o cartão. `nosso` diz ao leitor de tela o que o emblema, grudado na última palavra, diz ao olho. */
  const abre = (id, texto, { antes = '', nosso = '' } = {}) => `<button type="button" class="abre" data-peca="${id}">${antes ? leitor(antes) : ''}${nosso ? esc(texto).replace(/\S+$/, (fim) => `<span class="junto">${fim}${EMBLEMA}</span> ${leitor(nosso)}`) : esc(texto)}</button>`;
  /** Peça na mesa: imagem, título que afirma e uma ou duas linhas. A área toda é o botão. */
  const ficha = (id, { el = 'li', classe = '', style = '', img = '', nivel = 3, titulo = pecas[id].t, junto = '', resto = '' } = {}) => `<${el} class="peca ${classe}" data-id="${id}"${style ? ` style="${style}"` : ''}>${img}<h${nivel} class="nome">${abre(id, titulo)}${junto}</h${nivel}>${resto}</${el}>`;
  const disse = (q) => (q ? `<p class="disse">${esc(q)}</p>` : '');
  const quemDisse = (x) => disse(assinatura(x.fontes[0]));
  const itens = (l) => `<ul>${l.map((t) => `<li>${esc(t)}</li>`).join('')}</ul>`;

  /** "50% 20%" diz onde está o assunto; "46% 42% 1.4x" ainda aproxima, para tirar faixa preta ou letreiro da beira; "inteira" não corta. */
  const recorte = (foco) => { if (foco === 'inteira') return ' style="object-fit:contain;background:#111"'; const [x, y, z] = foco?.split(' ') ?? []; return x ? ` style="object-position:${x} ${y}${z ? `;scale:${parseFloat(z)};transform-origin:${x} ${y}` : ''}"` : ''; };
  /** Imagem de outro jogo, por link. Atrás dela mora um cartaz com o nome, que fica se ela não vier. */
  const deFora = (nome, url, { classe = '', foco, alt = `Cena de ${nome}`, grande = false, semNome = /capa/.test(classe) } = {}) => { const u = url && (grande ? media(url) : menor(url));
    return `<span class="foto de-fora ${classe}">${cartaz(nome, !semNome)}${url ? `<img src="${esc(u)}"${u === url ? '' : ` data-reserva="${esc(url)}"`} alt="${esc(alt)}" loading="lazy" decoding="async" draggable="false"${recorte(foco)}>` : ''}</span>`; };
  /** O esboço que desenhos.svg traz para esta foto; sem ele, o que sai do nome. */
  const risca = (plano, cena) => { const v = desenhado(`esboco-${cena}`); return v ? `<svg class="esboco__arte" viewBox="${v}" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><use href="#esboco-${cena}"/></svg>` : esboco(plano, cena); };
  /** Por que a foto ainda não existe, em até quatro palavras: cabe até no esboço miúdo. */
  const falta = (r) => r.falta ?? 'Ainda sem foto';
  /** Foto do nosso jogo; enquanto ela não existe, o esboço do que vai mostrar. */
  function nossa(nome, cena = nome) {
    const r = receitas.find((x) => x.nome === nome); if (!r) { diz(`textos.mjs usa a foto "${nome}", e fotos.json não tem essa receita. As que existem: ${receitas.map((x) => x.nome).join(', ')}.`); return ''; }
    usadas.add(nome); const src = fotoDe(nome), [w, h] = r.recorte?.slice(2) ?? r.tam;
    return src ? `<span class="foto nossa"><img src="${esc(src)}" width="${w}" height="${h}" alt="${esc(r.vai_mostrar)}" decoding="sync" draggable="false"${recorte(r.foco)}>${r.selo ? `<span class="selo">${esc(r.selo)}</span>` : ''}</span>`
      : `<span class="foto nossa esboco">${risca(r.plano, cena)}<span class="esboco__falta">${esc(falta(r))}</span><span class="esboco__diz"><b>${esc(falta(r))}.</b> ${esc(r.vai_mostrar)}</span></span>`;
  }
  /** O que o cartão diz de uma foto nossa que ainda é esboço. */
  const vaiMostrar = (...nomes) => { const r = nomes.filter((n) => n && !fotoDe(n)).map((n) => receitas.find((x) => x.nome === n)).filter(Boolean); return r.length ? `${[...new Set(r.map(falta))].join('. ')}. Vai mostrar: ${r.map((x) => x.vai_mostrar).join(' ')}` : undefined; };
  const botaoLista = (id, texto) => `<button type="button" class="botao" data-lista="${id}">${esc(texto)}</button>`;
  /** Lista que não cabe na mesa: abre na folha, por um botão. */
  const lista = (id, titulo, linha, html) => { listas[id] = { titulo, linha, html }; };
  const tabela = (cabeca, linhas) => `<table class="empilha"><thead><tr>${cabeca.map(([t, n]) => `<th scope="col"${n ? ' class="n"' : ''}>${esc(t)}</th>`).join('')}</tr></thead><tbody>${linhas.map(([id, nome, ...cs]) => `<tr class="peca" data-id="${id}"><th scope="row">${abre(id, nome)}</th>${cs.map((c, i) => `<td${cabeca[i + 1][1] ? ' class="n"' : ''} data-r="${esc(cabeca[i + 1][0])}">${esc(c)}</td>`).join('')}</tr>`).join('')}</tbody></table>`;

  // ---------------------------------------------------------------- veredito

  function veredito() {
    const v = T.veredito; if (!v) return [];
    solta([v.titulo, v.decisao, v.lede, v.legenda, ...(v.mudou ?? []).map((x) => x.t), v.pergunta, v.leitura], PERTO.mercado, 'veredito');
    // a foto da abertura abre cartão como as outras; se um painel do jogo já mostra a mesma, o cartão é o de lá
    const r = receitas.find((x) => x.nome === v.foto), id = Object.keys(pecas).find((k) => pecas[k].l === r?.vai_mostrar) ?? peca('jogo', `abertura ${v.foto}`, { t: T.quadro.jogo, l: r?.vai_mostrar, p: [v.legenda], nosso: 1, nota: vaiMostrar(v.foto) });
    const [diz1, ...resto] = (v.legenda ?? 'Foto do jogo.').split(/(?<=\.)\s+/), fraco = (k) => pecas[k].c === 'baixa';
    const fatos = v.fatos.map((x, i) => { const k = licao('fato', x, `veredito.fatos[${i}]`, { n: x.n }); return [k, `<li class="peca${fraco(k) ? ' duvida' : ''}" data-id="${k}"><h2 class="numero">${abre(k, x.n, { antes: `${x.titulo}: ` })}${fraco(k) ? `<i></i>${leitor('(confiança baixa)')}` : ''}</h2><p>${esc(x.t)}</p>${disse(x.quem)}</li>`]; });
    return [{ id: 'veredito', nivel: 1, titulo: v.titulo, lede: v.lede, antes: `<p class="do-jogo">${EMBLEMA}${esc(T.quadro.jogo)} <span class="pergunta">${esc(v.pergunta)}</span></p>`,
      meio: `<p class="vale">${esc(v.decisao)}</p>${v.mudou ? `<dl class="mudou">${v.mudou.map((x) => `<div><dt>${esc(x.que)}</dt><dd>${esc(x.t)}</dd></div>`).join('')}</dl>` : ''}`,
      corpo: `<figure class="heroi peca" data-id="${id}">${nossa(v.foto)}<figcaption><b>${abre(id, diz1)}</b> ${esc(resto.join(' '))}</figcaption></figure>
        <div class="responde">${v.leitura ? `<p class="leitura">${esc(v.leitura)}${fatos.some(([k]) => fraco(k)) ? ' <span class="chave duvida"><i></i>confiança baixa</span>' : ''}</p>` : ''}</div>
        <ol class="fatos">${fatos.map(([, li]) => li).join('')}</ol>` }];
  }
  function aposta() {
    const a = T.aposta; if (!a) return [];
    solta([a.titulo, a.lede], PERTO.mercado, 'aposta'); solta([...a.entra, ...a.fora], PERTO.jogo, 'aposta');
    const risco = licao('aposta', a.risco, 'aposta.risco');
    return [{ id: 'aposta', titulo: a.titulo, lede: a.lede,
      corpo: `<ul class="trio">${a.trio.map((x, i) => ficha(licao('aposta', x, `aposta.trio[${i}]`, { nota: vaiMostrar(x.foto) }), { img: nossa(x.foto), resto: `<p>${esc(x.t)}</p>${disse(x.quem)}${x.perto ? `<p class="perto"><b>Quem chegou perto</b> ${esc(x.perto)}</p>` : ''}` })).join('')}</ul>
        ${ficha(risco, { el: 'article', classe: 'risco retalho', resto: `<p>${esc(a.risco.t)}</p>${disse(a.risco.quem)}` })}
        <div class="decide"><section class="entra"><h3 class="sub">${ic('levamos')}Entra</h3>${itens(a.entra)}</section><section class="fora"><h3 class="sub">${ic('corta')}Fica de fora</h3>${itens(a.fora)}</section></div>` }];
  }

  // ---------------------------------------------------------------- mercado

  /** A imagem de um jogo que está nos dados, pelo nome. */
  function imagemDe(nome, dono) {
    const j = D.analogos?.jogos.find((x) => x.nome === nome) ?? D.concorrentes?.jogos.find((x) => x.nome === nome) ?? D.mercado?.equipes.find((x) => x.jogo === nome);
    if (!j) diz(`${dono}: "${nome}" não está em analogos.json, em concorrentes.json nem em mercado.equipes.`); return j?.imagens?.[0] ?? j?.imagem ?? j?.capa;
  }
  function mercado() {
    const m = T.mercado, d = D.mercado; if (!m || !d) return [];
    solta([m.titulo, m.lede, m.meio], PERTO.mercado, 'mercado');
    // um gênero que passa do dobro de todos os outros espremeria a coluna: a barra dele sai cortada, e as outras ganham o lugar
    const R = d.reguas, UNIDADE = 'de cada 100 lançados, quantos acertam', teto = R.map((r, k) => { const [a, b] = [...d.generos.map((g) => g.taxas[k] ?? 0)].sort((x, y) => y - x), resto = Math.max(b, r.media ?? 0); return a > resto * 2 ? resto * 1.12 : Math.max(a, resto); });
    // sem moeda em nenhum gênero, a última coluna não é dinheiro: é quantas avaliações tem o jogo do meio da fila
    const emMoeda = d.generos.some((g) => /[$€£]/.test(g.receita ?? '')), ULTIMA = emMoeda ? 'Quanto rende' : 'Avaliações do jogo mediano', rende = (g) => (emMoeda ? g.receita : g.receita?.replace(/^mediana:\s*/i, '').replace(/ por jogo$/, '')) ?? '';
    const reguas = R.map((r) => peca('regua', r.nome, { t: r.nome, l: r.conta, b: [['A média', r.media != null && `Na loja inteira, ${decimal(r.media)}% acertam por esta conta. É a linha tracejada.`]], f: fontes(r.fontes) }));
    const generos = d.generos.toSorted((a, b) => (b.taxas[0] ?? -1) - (a.taxas[0] ?? -1) || (b.taxas[1] ?? 0) - (a.taxas[1] ?? 0));
    // a barra vai até a taxa; se ela acaba antes da média, o número pula para depois da linha
    const barra = (v, k) => { const media = R[k].media, m = media == null ? '' : ` style="--media:${fr(media / teto[k])}"`; return v == null ? `<span class="pista"${m}></span>` : `<span class="pista${v > teto[k] ? ' partida' : ''}"${m}><i style="--v:${fr(Math.min(1, v / teto[k]))}"></i><span class="valor"${v < (media ?? 0) ? ` style="--pulo:${fr((media - v) / teto[k])}"` : ''}>${decimal(v)}%</span></span>`; };
    const linha = (g) => { const id = peca('genero', g.nome, { ...daFicha('mercado', 'generos', g), u: UNIDADE, h: [g.por_ano && `Lançados: ${g.por_ano}.`],
      d: [...R.map((r, k) => [r.nome, g.taxas[k] != null && `${decimal(g.taxas[k])}%${g.estimada ? ', estimativa' : ''}`]), ['Lançados', g.por_ano], [ULTIMA, rende(g)], ['Preço', g.preco], ['Equipe', g.equipe]] });
      return `<li class="peca linha${g.estimada ? ' duvida' : ''}" data-id="${id}"><h4 class="nome">${abre(id, g.nome, { nosso: g.nosso && '(o nosso jogo entra aqui)' })}</h4>${R.map((_, k) => barra(g.taxas[k], k)).join('')}<span class="dinheiro">${esc(rende(g))}</span></li>`; };
    const blocos = R.length > 1 ? [['Medidos nas duas réguas', (g) => g.taxas.every((t) => t != null)], ...R.map((r, k) => [`Só na ${r.nome.toLowerCase()}`, (g) => g.taxas[k] != null && g.taxas[1 - k] == null])] : [['', () => true]];
    const chaves = [generos.some((g) => g.nosso) && `<span class="chave">${EMBLEMA}onde entramos</span>`, generos.some((g) => g.estimada) && '<span class="chave duvida"><i></i>confiança baixa: estimativa ou contagem nossa</span>', generos.some((g) => g.taxas.some((t, k) => t > teto[k])) && '<span class="chave partida"><i></i>barra encurtada para caber: leia o número</span>', R.length > 1 && '<span class="leve">Compare só dentro da mesma coluna: cada régua conta jogos diferentes.</span>'].filter(Boolean).join('');
    const x = m.destaque, foto = x && imagemDe(x.jogo, 'mercado.destaque');
    // nome e dinheiro têm a largura do maior deles; as barras ficam com o resto
    const nome = Math.ceil(Math.max(226, ...generos.map((g) => largura(g.nome) * 1.08 + (g.nosso ? 40 : 0)))), fim = Math.ceil(Math.max(emMoeda ? 184 : largura('Avaliações do') * 1.12, ...generos.map((g) => largura(rende(g)) * 1.02)));
    return [{ id: 'mercado', titulo: m.titulo, lede: m.lede,
      corpo: `<section class="reguas${R.length > 1 ? '' : ' uma'}" style="--nome:${nome}px;--rende:${fim}px;--passo-mesa:${Math.max(30, Math.min(42, Math.round(430 / (generos.length + 2))))}px"><div class="linha topo"><p>De cada 100 lançados, quantos acertam</p>${R.map((r, k) => `<p class="peca" data-id="${reguas[k]}"${r.media == null ? '' : ` style="--media:${fr(r.media / teto[k])}"`}><b>${abre(reguas[k], r.nome)}</b> <span class="leve">${esc(r.quem_e ? `${r.quem_e}, ${mes(r.fontes[0].data)}` : assinatura(r.fontes[0]))}</span>${r.media == null ? '' : `<span class="media">média, ${decimal(r.media)}%</span>`}</p>`).join('')}<p>${generos.some((g) => g.receita) ? `<b>${ULTIMA}</b>` : ''}</p></div>
          ${blocos.map(([nome, cabe]) => [nome, generos.filter(cabe)]).filter(([, l]) => l.length).map(([nome, l]) => `${nome ? `<h3 class="grupo-nome">${esc(nome)}</h3>` : ''}<ol>${l.map(linha).join('')}</ol>`).join('')}${m.meio ? `<p class="meio"><b>${esc(m.meio)}</b></p>` : ''}<p class="chaves">${chaves}</p></section>
        ${x ? ficha(licao('mercado', x, 'mercado.destaque', { g: x.jogo }), { el: 'article', classe: 'morador', img: deFora(x.jogo, foto), resto: `<p>${esc(x.t)}</p>${disse(x.quem)}` }) : ''}${preco(m.preco, d.precos)}` }];
  }
  function preco(m, d) {
    if (!d) return m ? ficha(licao('mercado', m, 'mercado.preco'), { el: 'article', classe: 'preco', resto: `<p>${esc(m.t)}</p>${disse(m.quem)}` }) : '';
    const n = (v) => (typeof v === 'number' ? v : parseFloat(v.slice(1).replace(',', '.'))), alto = Math.max(...d.faixas.flatMap((f) => f.valores.map(n)));
    const id = m ? licao('mercado', m, 'mercado.preco') : peca('mercado', 'preco', { t: 'Preço', l: d.mede, c: d.confianca, f: fontes(d.fontes) });
    const fraco = d.confianca === 'baixa';
    return `<section class="preco peca${fraco ? ' duvida' : ''}" data-id="${id}"><h3 class="sub">${abre(id, m?.titulo ?? 'Preço')}</h3><p class="leve">${esc(d.mede)}</p>
          <ol class="colunas">${d.faixas.map((f) => `<li><span class="par">${f.valores.map((v) => `<span${typeof v === 'number' ? '' : ' class="duvida"'} style="--v:${(n(v) / alto).toFixed(3)}"><b>${esc(decimal(v))}</b><i></i></span>`).join('')}</span><span class="faixa">${esc(f.faixa)}${f.nossa ? `<span class="meu">${EMBLEMA}nós</span>` : ''}</span></li>`).join('')}</ol>
          ${d.series.length > 1 || fraco ? `<p class="chave series">${d.series.map((s) => `<i></i>${esc(s)}`).join(' ')}${fraco ? ' <span class="leve">riscado: confiança baixa</span>' : ''}</p>` : ''}${m ? `<p>${esc(m.t)}</p>` : ''}</section>`;
  }

  function equipes() {
    const m = T.equipes, d = D.mercado; if (!m || !d?.equipes.length) return [];
    solta([m.titulo, m.lede], PERTO.mercado, 'equipes');
    const N = m.nosso; if (N) solta([`${N.pessoas} ${N.meses}`, N.prazo, N.licao, N.levamos, N.conta], ['desenho', 'mercado'], 'equipes.nosso');
    for (const n of m.sem ?? []) if (!d.equipes.some((e) => e.jogo === n)) diz(`equipes.sem: "${n}" não está em mercado.equipes.`);
    const por = (e) => e.copias / (e.pessoas * e.meses), prazo = (e) => e.prazo ?? `${decimal(e.meses)} meses`, dolar = (e) => e.receita_usd && `US$ ${porExtenso(e.receita_usd)}`, vendas = (e) => [e.copias && `${porExtenso(e.copias)} cópias${e.em ? ` ${e.em}` : ''}`, dolar(e)].filter(Boolean).join(' e ');
    // com gente, meses e venda, é uma linha da tabela; só com dólar, uma barra do total. A venda sai com o prazo dela: 5 dias não se comparam com 1 mês
    const naMesa = d.equipes.filter((e) => !m.sem?.includes(e.jogo)), vendem = naMesa.filter((e) => e.pessoas && e.meses && (e.copias || e.receita_usd)).toSorted((a, b) => (b.copias ?? 0) - (a.copias ?? 0)), cifras = naMesa.filter((e) => e.receita_usd && !vendem.includes(e)).toSorted((a, b) => b.receita_usd - a.receita_usd), capa = cifras.find((e) => e.imagem) ?? cifras[0], MAX = Math.ceil(Math.max(N?.meses ?? 0, ...vendem.map((e) => e.meses)) / 4) * 4;
    const id = new Map(d.equipes.map((e) => [e, peca('equipe', e.jogo, { t: e.jogo, g: maiuscula(e.faz), u: vendem.includes(e) ? 'venda no prazo ao lado dela' : 'faturamento bruto', l: `${e.pessoas && e.meses ? `${gente(e.pessoas)}, ${prazo(e)}: ` : ''}${vendas(e)}.`, c: e.confianca, f: fontes(e.fontes), nota: e.estimada ? 'Venda estimada de fora, e não informada por quem fez.' : undefined,
      b: [['A nossa conta', e.copias && e.pessoas && e.meses && `${porExtenso(e.copias)} cópias${e.em ? ` ${e.em}` : ''}, divididas por ${gente(e.pessoas)} e ${decimal(e.meses)} meses: ${porExtenso(Math.round(por(e) / 100) * 100)} por pessoa e mês de obra. Não desconta taxa de loja nem gasto.`]] })]));
    // uma linha por pessoa, do tamanho dos meses de trabalho
    const fio = (q, nome, nossoId) => `<li class="peca fio${nossoId ? ' nosso' : ''}" data-id="${nossoId ?? id.get(q)}"><div class="fio__quem"><h3 class="nome">${abre(nossoId ?? id.get(q), nome)}</h3>${q.faz ? `<p class="leve">${esc(q.faz)}</p>` : ''}</div><div class="fio__gente" style="--m:${pc(q.meses / MAX)}"><span class="fio__linhas">${'<i></i>'.repeat(Math.min(q.pessoas, 8))}</span><p>${gente(q.pessoas)}, ${esc(prazo(q))}${nossoId ? ', no máximo' : ''}</p></div>
      ${nossoId ? (q.conta ? `<p class="fio__venda">${esc(q.conta)}</p>` : '') : `<p class="fio__venda${q.estimada ? ' duvida' : ''}"><b>${q.copias ? `${esc(porExtenso(q.copias))} cópias` : esc(dolar(q))}</b> <span class="leve">${esc([q.em, q.copias && dolar(q), q.estimada && 'estimativa'].filter(Boolean).join(', '))}</span></p>`}</li>`;
    const conta = m.conta && licao('equipe', { titulo: m.conta.titulo, licao: m.conta.licao, quem: m.conta.quem, de: m.conta.de }, 'equipes.conta', { d: m.conta.linhas.map((x) => { for (const l of [x.que, x.quanto, x.porque]) confere(l, m.conta.de, 'equipes.conta'); return [x.que, `${x.quanto}. ${x.porque}`]; }) });
    const contra = (m.contra ?? []).map((n) => { const a = d.avisos.find((x) => x.risco === n); if (!a) diz(`equipes.contra: não há risco "${n}" em mercado.avisos. Os que existem: ${d.avisos.map((x) => x.risco).join('; ')}.`); return a; }).filter(Boolean);
    // na mesa cabem quatro; os outros não somem: estão a um toque, na lista
    const riscos = new Map((contra.length ? d.avisos : []).map((a) => [a, peca('aviso', a.risco, daFicha('mercado', 'avisos', a))])), maisRiscos = contra.length && d.avisos.length > contra.length; if (maisRiscos) lista('riscos', `Os ${d.avisos.length} riscos`, 'O que joga contra. No cartão, a prova e o que fazemos.', tabela([['Risco'], ['O que diz']], d.avisos.map((a) => [riscos.get(a), a.risco, a.linha])));
    return [{ id: 'equipes', titulo: m.titulo, lede: m.lede,
      corpo: `${vendem.length ? `<section class="fios"><div class="fio topo so-mesa"><p></p><p>Meses, uma linha por pessoa</p><p>Vendeu, e em quanto tempo</p></div>
          <ol>${vendem.map((e) => fio(e, e.jogo)).join('')}${N ? fio(N, T.quadro.jogo, peca('equipe', 'nosso-teto', { t: T.quadro.jogo, l: N.licao, b: [['Levamos', N.levamos]], nosso: 1 })) : ''}</ol>
          <p class="fios__eixo so-mesa" aria-hidden="true">${[0, 1, 2, 3, 4].map((k) => `<span style="left:${k * 25}%">${(MAX / 4) * k}</span>`).join('')}</p></section>` : ''}
        ${conta ? `<section class="custa peca" data-id="${conta}"><h3 class="sub">${abre(conta, m.conta.titulo)}</h3><dl class="contas em-fila">${m.conta.linhas.map((x) => `<div><dt>${esc(x.que)}</dt><dd><b>${esc(x.quanto)}</b> <span class="leve">${esc(x.porque)}</span></dd></div>`).join('')}</dl>${disse(m.conta.quem)}</section>` : ''}
        ${cifras.length ? `<section class="cifras">${deFora(capa.jogo, capa.imagem)}<div><h3 class="sub">Em dólar, faturamento bruto</h3><ol>${cifras.map((e) => `<li class="peca cifra${e.estimada ? ' duvida' : ''}" data-id="${id.get(e)}"><h4 class="nome">${abre(id.get(e), e.jogo)}</h4><span class="pista">${cifras.length > 1 ? `<i style="--v:${fr(e.receita_usd / cifras[0].receita_usd)}"></i>` : ''}<span class="valor">US$ ${esc(porExtenso(e.receita_usd))}</span></span></li>`).join('')}</ol>${cifras.some((e) => e.estimada) ? '<p class="chave duvida"><i></i>confiança baixa: estimativa</p>' : ''}</div></section>` : ''}
        ${contra.length ? `<section class="contra retalho"><h3 class="sub">O que pesa contra</h3><ul>${contra.map((a) => ficha(riscos.get(a), { nivel: 4, resto: `<p>${esc(a.linha)}</p>${quemDisse(a)}` })).join('')}</ul>${maisRiscos ? botaoLista('riscos', `Ver os ${d.avisos.length} riscos`) : ''}</section>` : ''}` }];
  }

  const CUSTO = { baixo: 'baixo', medio: 'médio', alto: 'alto' }, naLoja = (e) => `${milhar(e.avaliacoes)} avaliações${e.pct_positivas ? `, ${decimal(e.pct_positivas)}% positivas` : ''}`;
  function mecanicas() {
    const m = T.mecanicas, d = D.mercado; if (!m || !d) return [];
    solta([m.titulo, m.lede], PERTO.mecanicas, 'mecanicas');
    const l = d.mecanicas.toSorted((a, b) => b.encaixe - a.encaixe), id = new Map(l.map((x) => [x, peca('mecanica', x.nome, { ...daFicha('mercado', 'mecanicas', x), g: x.nome, p: [x.por_que_paga],
      d: [['Encaixe, nota nossa', `${x.encaixe} de 10. ${x.motivo_encaixe}`], ['Custo de fazer', CUSTO[x.custo]], ...x.exemplos.map((e) => [e.jogo, naLoja(e)])] })]));
    // a captura pode ser de qualquer um dos exemplos: o número da loja, no endereço dela, diz de qual. Se a prova fala de outro jogo, a mesa conta o da foto, e a prova fica no cartão
    const daFoto = (x) => x.exemplos.find((e) => e.appid && x.imagem?.includes(`/apps/${e.appid}/`)) ?? x.exemplos[0], provaDe = (x) => { const e = daFoto(x); return !x.imagem || x.prova.includes(e.jogo.split(':')[0]) ? x.prova : `${e.jogo}: ${naLoja(e)}.`; };
    const carta = (x, semNome) => ficha(id.get(x), { nivel: 4, classe: 'mec', img: deFora(daFoto(x).jogo, x.imagem, { semNome }), resto: `<p class="custo">encaixe ${x.encaixe}${x === l[0] ? ' de 10, nota nossa' : ''}, custo ${CUSTO[x.custo]}</p><p class="porque">${esc(x.por_que_paga)}</p><p class="prova">${esc(provaDe(x))}</p>` });
    // só tempero: sem foto, com o motivo da nota no lugar da prova
    const dose = (x) => ficha(id.get(x), { nivel: 4, junto: ` <span class="leve">encaixe ${x.encaixe}</span>`, resto: `<p>${esc(x.motivo_encaixe)}</p>` });
    // cabem seis na frente e sete na coluna do lado: quem sobra está na lista
    const nota = (de, ate, n) => l.filter((x) => x.encaixe >= de && x.encaixe <= ate).slice(0, n), primeiro = nota(9, 10, 6), fora = nota(0, 6, 2), depois = nota(8, 8, 5 - fora.length), tempero = nota(7, 7, 2), naMesa = primeiro.length + depois.length + tempero.length + fora.length;
    if (naMesa < l.length) lista('mecanicas', `As ${l.length} mecânicas`, 'Em ordem de quanto servem a este jogo. A nota é nossa.', tabela([['Mecânica'], ['Encaixe', 1], ['Custo'], ['Prova']], l.map((x) => [id.get(x), x.titulo, x.encaixe, CUSTO[x.custo], x.prova])));
    const grupo = (classe, nome, g, icone = '') => (g.length ? `<section class="${classe}"><h3 class="sub">${icone}${nome}</h3><ul>${g.map((x) => carta(x, classe !== 'primeiro')).join('')}</ul></section>` : '');
    return [{ id: 'mecanicas', titulo: m.titulo, lede: m.lede, botao: naMesa < l.length ? botaoLista('mecanicas', `Ver as ${l.length} em lista`) : '',
      corpo: `${grupo('primeiro', 'Vem primeiro', primeiro)}<div class="ao-lado">${grupo('depois', 'Vem depois', depois)}${grupo('cortada', 'Vende bem, mas não serve aqui', fora, ic('corta'))}</div>${tempero.length ? `<section class="tempero"><h3 class="sub">Só tempero</h3><ul>${tempero.map(dose).join('')}</ul></section>` : ''}` }];
  }

  // ---------------------------------------------------------------- parecidos e vizinhos

  const contagem = (j) => (j.avaliacoes ? `${milhar(j.avaliacoes)}${j.pct_positivas != null ? `, ${decimal(j.pct_positivas)}% positivas` : ''}` : j.avaliacoes == null ? 'a loja não mostra' : 'ainda não tem');
  function parecidos() {
    const m = T.parecidos, d = D.analogos; if (!m || !d) return [];
    solta([m.titulo, m.lede, m.outros?.titulo, m.outros?.lede], PERTO.parecidos, 'parecidos');
    const acha = (n, onde) => { const j = d.jogos.find((x) => x.nome === n); if (!j) diz(`${onde}: "${n}" não está em analogos.jogos.`); return j; };
    for (const [n, t] of Object.entries(m.entrou ?? {})) { acha(n, 'parecidos.entrou'); if (!doJogo.has(t)) diz(`parecidos.entrou: ${n} aponta para "${t}", que não é título de peça em "jogo". Os que existem: ${[...doJogo.keys()].join('; ')}.`); }
    const id = new Map(d.jogos.map((j) => [j, peca('parecido', j.nome, { ...daFicha('analogos', 'jogos', j), t: j.licao, g: j.nome, o: j.mecanica, go: doJogo.get(m.entrou?.[j.nome]), h: [j.o_que_levamos, `Não repetir: ${j.o_que_evitar}`],
      f: [...fontes(j.fontes), [`Loja: ${j.nome}`, j.loja, mes(d.lido_em)]], d: [['Mecânica', j.mecanica], ['Avaliações', contagem(j)], ['Preço cheio', j.preco], ['Lançamento', dia(j.lancamento)]] })]));
    const grandes = m.grandes.map((n) => acha(n, 'parecidos.grandes')).filter(Boolean), resto = d.jogos.filter((j) => !grandes.includes(j)), entrou = (j) => !!m.entrou?.[j.nome];
    // dos menores, a mesa mostra os que entraram, com o que levamos de cada um; quem não entrou está na lista
    const naMesa = resto.some(entrou) ? resto.filter(entrou) : resto, guardados = resto.filter((j) => !naMesa.includes(j)), grupos = [...new Set(naMesa.map((j) => j.grupo))].map((g) => [g, naMesa.filter((j) => j.grupo === g)]), fraca = (j) => j.avaliacoes != null && j.avaliacoes < 500;
    // três colunas parecidas: do grupo maior ao menor, cada um vai para a mais curta
    const colunas = [[], [], []], altura = (c) => c.reduce((s, [, l]) => s + l.length + .4, 0); for (const g of grupos.toSorted((a, b) => b[1].length - a[1].length)) colunas.reduce((m, c) => (altura(c) < altura(m) ? c : m)).push(g);
    if (guardados.length && m.outros) lista('outros', guardados.length > 1 ? `Os ${guardados.length} guardados` : 'O guardado', 'Lidos e guardados para depois: não entraram no jogo.', tabela([['Lição'], ['Jogo'], ['O que levaríamos']], guardados.map((j) => [id.get(j), j.licao, j.nome, j.o_que_levamos])));
    return [{ id: 'parecidos', titulo: m.titulo, lede: m.lede,
      corpo: `<ul class="legenda"><li>${EMBLEMA}entrou no nosso jogo</li>${grandes.every(entrou) ? '' : `<li>${ic('alfinete')}guardada para depois</li>`}<li>${ic('corta')}não repetir</li></ul>
        <ul class="grandes g${grandes.length}">${grandes.map((j) => ficha(id.get(j), { classe: 'ana', img: deFora(j.nome, j.imagens?.[0]), junto: ` <span class="de">${esc(j.nome)}</span>`, resto: `<p class="entrou${entrou(j) ? '' : ' leve'}">${entrou(j) ? EMBLEMA : ic('alfinete')}${leitor(entrou(j) ? 'Entrou:' : 'Guardada:')}<span>${esc(j.o_que_levamos)}</span></p><p class="corta">${ic('corta')}${leitor('Não repetir:')}<span>${esc(j.o_que_evitar)}</span></p>` })).join('')}</ul>` },
    ...(resto.length && m.outros ? [{ id: 'outros', titulo: m.outros.titulo, lede: m.outros.lede, botao: guardados.length ? botaoLista('outros', guardados.length > 1 ? `Ver os ${guardados.length} guardados` : 'Ver o guardado') : '',
      corpo: (resto.some(entrou) ? `<p class="chave">${EMBLEMA}o que entrou no nosso jogo</p>` : '') + colunas.flat().map(([g, l]) => `<section class="grupo"><h3 class="grupo-nome">${esc(maiuscula(g))}</h3><ul>${l.map((j) => `<li class="peca curta" data-id="${id.get(j)}">${deFora(j.nome, j.capa, { classe: 'capa', alt: `Capa de ${j.nome}` })}<div><h4 class="nome">${abre(id.get(j), j.licao)}</h4><p class="leve">${esc(j.nome)}${fraca(j) ? ': ideia boa, venda fraca' : ''}</p>${entrou(j) ? `<p class="entrou">${EMBLEMA}${leitor('Entrou:')}<span>${esc(j.o_que_levamos)}</span></p>` : ''}</div></li>`).join('')}</ul></section>`).join('') }] : [])];
  }

  function vizinhos() {
    const v = T.vizinhos, d = D.concorrentes; if (!v || !d) return [];
    solta([v.titulo, v.lede, v.fora, v.plano, d.lacuna], PERTO.vizinhos, 'vizinhos');
    if (v.nossa && !T.vender?.calendario?.marcos.some((x) => x.quando === mes(v.nossa.em))) diz(`vizinhos.nossa: ${mes(v.nossa.em)} não é marco de vender.calendario. Os que existem: ${T.vender?.calendario?.marcos.map((x) => x.quando).join(', ') ?? 'nenhum'}.`);
    const l = d.jogos.toSorted((a, b) => b.sobreposicao - a.sobreposicao), por = new Map(l.map((j) => [j.nome, j])), curto = (j) => v.curtos?.[j.nome] ?? j.nome;
    for (const [k, ns] of [['destaques', v.destaques ?? []], ['capas', v.capas ?? []], ['curtos', Object.keys(v.curtos ?? {})]]) for (const n of ns) if (!por.has(n)) diz(`vizinhos.${k}: "${n}" não está em concorrentes.jogos.`);
    const quando = (j) => [j.data ? (j.data.length > 7 ? dia(j.data) : `${mes(j.data)}, sem dia`) : j.situacao === 'lançado' ? 'já saiu' : 'sem data', j.situacao !== 'lançado' && j.situacao].filter(Boolean).join(', '), demo = (j) => (j.demo ? 'sim' : j.demo_em ? `prometida: ${mes(j.demo_em)}` : '');
    const id = new Map(l.map((j) => [j, peca('vizinho', j.nome, { ...daFicha('concorrentes', 'jogos', j), t: j.nome, g: j.desenvolvedora, h: [`*${j.nome}*`, j.pitch, `${j.avaliacoes ? `${contagem(j)}.` : j.avaliacoes == null ? '' : 'Ainda sem avaliação.'} ${j.preco ?? ''}`.trim(), `Lançamento: ${quando(j)}${j.demo ? '; tem demo' : j.demo_em ? `; demo em ${mes(j.demo_em)}` : ''}`],
      d: [['Parecido conosco', `${j.sobreposicao} de 10, nota nossa`], ['A cara dele', j.visual], ['Lançamento', quando(j)], ['Demo', demo(j)], ['Avaliações', contagem(j)], ['Preço cheio', j.preco ?? 'ainda não tem']] })]));
    lista('vizinhos', `Os ${l.length} vizinhos`, `Do mais parecido para o menos. A nota é nossa. Preço e avaliações lidos em ${dia(d.lido_em)}.`, tabela([['Jogo'], ['Parecido', 1], ['Avaliações', 1], ['Preço cheio', 1], ['Demo'], ['Lançamento']], l.map((j) => [id.get(j), j.nome, j.sobreposicao, j.avaliacoes ? contagem(j).replace(' positivas', '') : '', j.preco ?? '', demo(j), quando(j)])));

    // o mapa: os eixos saem do meio para dar mais lugar ao lado em que há mais gente
    const W = 820, H = 500, B = 26, M = d.mapa, parte = (k) => M.pontos.filter((p) => p[k] > 0).length / M.pontos.length, ex = Math.round(W * (0.5 - (parte('x') - 0.5) * 0.3)), ey = Math.round(H * (0.5 + (parte('y') - 0.5) * 0.36));
    const px = (x) => Math.round(ex + x * (x < 0 ? ex - B : W - B - ex)), py = (y) => Math.round(ey - y * (y > 0 ? ey - B : H - B - ey)), destaques = (v.destaques ?? l.slice(0, 4).map((j) => j.nome)).filter((n) => por.has(n));
    // o nosso nome tem quatro lugares em volta do emblema, e cada nome de eixo tem dois ou três: fica o que não esbarra em quem já tem lugar e cobre menos alfinetes
    const caixa = (x, y, w, h) => [x, y, x + w, y + h], bate = (a, b) => a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1], alfinetes = M.pontos.map((p) => [...caixa(px(p.x) - 6, py(p.y) - 6, 12, 12), p.nome]), cobre = (c) => alfinetes.filter((a) => bate(c, a)), presos = [];
    const poe = (...lugares) => { const custo = (c) => cobre(c).length + 99 * ((c[0] < 0 || c[1] < 0 || c[2] > W || c[3] > H) + presos.filter((p) => bate(c, p)).length), c = lugares.toSorted((a, b) => custo(a) - custo(b))[0]; presos.push(c); return c; };
    const nx = px(M.nosso.x), ny = py(M.nosso.y), nw = largura(T.quadro.jogo) * 1.6, nl = Math.max(0, Math.min(W - nw, nx - nw / 2)), emblema = poe(caixa(nx - 32, ny - 24, 64, 48)), batismo = poe(caixa(nl, ny + 26, nw, 28), caixa(nl, ny - 54, nw, 28), caixa(nx - 38 - nw, ny - 14, nw, 28), caixa(nx + 38, ny - 14, nw, 28));
    for (const a of new Set([emblema, batismo].flatMap(cobre))) diz(`no mapa, ${T.quadro.jogo} cobre o alfinete de "${a[4]}". Afaste um do outro em concorrentes.mapa.`);
    const area = [0, 1, 2, 3].map((k) => Math[k < 2 ? 'min' : 'max'](emblema[k], batismo[k])), dentro = (c) => `style="margin:${Math.round(c[1] - area[1])}px 0 0 ${Math.round(c[0] - area[0])}px;width:${Math.ceil(c[2] - c[0])}px"`;
    const eixo = (t) => largura(t) * 1.08 + 18, deitado = (t, x) => poe(caixa(x, ey - 30, eixo(t), 28), caixa(x, ey + 3, eixo(t), 28))[1] > ey ? ' sob' : '', emPe = (t, y) => { const c = poe(...[0, -1, 1].map((k) => caixa(ex - eixo(t) / 2 + (k * (nw + eixo(t))) / 2, y, eixo(t), 26))); return pc((c[0] + c[2]) / 2 / W); };
    const EIXOS = { esq: deitado(M.eixo_x[0], 0), dir: deitado(M.eixo_x[1], W - eixo(M.eixo_x[1])), cima: emPe(M.eixo_y[1], 0), baixo: emPe(M.eixo_y[0], H - 26) };
    const tenta = (capas) => assenta(M.pontos.map((p) => { const j = por.get(p.nome), capa = capas.includes(p.nome); return { j, nome: curto(j), capa, ax: px(p.x), ay: py(p.y), w: Math.max(capa ? 104 : 0, Math.ceil(largura(curto(j)) * (capa ? 1.08 : 1.02)) + 6), h: capa ? 78 : 24 }; }), W, H, ex, ey, presos, v.capas || !capas.length ? 10 : 3);
    // sem vizinhos.capas escrito, a capa que não cabe, ou que a loja não mostra, vira só o nome
    let capas = v.capas ?? destaques.filter((n) => por.get(n).imagem),[pontos, faltas] = tenta(capas); while (faltas.length && !v.capas && capas.length) [pontos, faltas] = tenta(capas = capas.slice(0, -1));
    faltas.forEach(diz);
    const preso = (a, x, b) => Math.max(a, Math.min(b, x)), ponta = (m) => [preso(m.l, m.ax, m.l + m.w), preso(m.t, m.ay, m.t + m.h)], longe = (m) => { const [x, y] = ponta(m); return Math.hypot(x - m.ax, y - m.ay) > 2; }, onde = (x, y) => `left:${pc(x / W)};top:${pc(y / H)}`;
    const nosso = peca('vizinho', 'como-lemos-o-mapa', { ...daFicha('concorrentes', 'mapa', M), t: 'Como lemos o mapa', nota: 'Posição é avaliação nossa, e não medida. O alfinete marca o ponto; o nome se afasta para não cobrir o vizinho.' });
    const foraDoMapa = l.filter((j) => !M.pontos.some((p) => p.nome === j.nome));
    return [{ id: 'vizinhos', titulo: v.titulo, lede: v.lede, botao: botaoLista('vizinhos', `Ver os ${l.length} em lista`),
      corpo: `<div class="mapa-janela"><div class="mapa" data-w="${W}">
          <svg class="mapa__fios" viewBox="0 0 ${W} ${H}" aria-hidden="true"><path d="${pontos.filter(longe).map((m) => `M${m.ax} ${m.ay}L${ponta(m).join(' ')}`).join('')}"/></svg>
          <ul>${pontos.map((m) => `<li class="peca ponto${m.capa ? ' capa' : ''}" data-id="${id.get(m.j)}" data-em="${[m.ax, m.ay, m.l, m.t, m.w, m.h].join()}" style="${onde(m.l, m.t)};width:${pc(m.w / W)};height:${pc(m.h / H)}">${m.capa ? deFora(m.j.nome, m.j.imagem, { classe: 'capa', alt: `Capa de ${m.j.nome}` }) : ''}<p>${abre(id.get(m.j), m.nome)}</p></li>`).join('')}</ul>
          <svg class="mapa__eixos" viewBox="0 0 ${W} ${H}" aria-hidden="true"><path d="M${ex} 30V${H - 30}M4 ${ey}H${W - 4}"/></svg>
          <p class="eixo cima" style="left:${EIXOS.cima}">${esc(M.eixo_y[1])}</p><p class="eixo baixo" style="left:${EIXOS.baixo}">${esc(M.eixo_y[0])}</p><p class="eixo esq${EIXOS.esq}" style="top:${pc(ey / H)}">${esc(M.eixo_x[0])}</p><p class="eixo dir${EIXOS.dir}" style="top:${pc(ey / H)}">${esc(M.eixo_x[1])}</p>
          <svg class="mapa__alfinetes" viewBox="0 0 ${W} ${H}" aria-hidden="true">${pontos.map((m) => `<circle cx="${m.ax}" cy="${m.ay}" r="5"/>`).join('')}</svg>
          <div class="nosso-ponto peca" data-id="${nosso}" style="${onde(...area)};width:${Math.round(area[2] - area[0])}px;height:${Math.round(area[3] - area[1])}px"><span ${dentro(emblema)}>${EMBLEMA}</span><p ${dentro(batismo)}>${abre(nosso, T.quadro.jogo)}</p></div></div></div>
        <div class="lado"><h3 class="sub">Os mais parecidos</h3><ul class="lista-viz">${destaques.map((n) => por.get(n)).sort((a, b) => b.sobreposicao - a.sobreposicao).map((j, k) => ficha(id.get(j), { nivel: 4, junto: ` <span class="leve">${j.sobreposicao} de 10${k ? '' : ', nota nossa'}</span>`, resto: `<p>${esc(j.perto ?? j.pitch)}</p>` })).join('')}</ul></div>${datas(l, d.lido_em, id, curto, v.nossa)}
        <div class="fora-do-mapa"><p><b>O lugar vago.</b> ${esc(d.lacuna)}</p>${v.plano ? `<p>${esc(v.plano)}</p>` : ''}${foraDoMapa.length || v.fora ? '<h3 class="grupo-nome">Fora do mapa</h3>' : ''}${foraDoMapa.length ? `<ul class="lista-viz soltos">${foraDoMapa.map((j) => ficha(id.get(j), { nivel: 4, junto: ` <span class="leve">${esc(quando(j))}</span>` })).join('')}</ul>` : ''}${v.fora ? `<p class="leve sem-ficha">${esc(v.fora)}</p>` : ''}</div>` }];
  }
  /** Os lançamentos que vêm aí, cada um no seu dia. O nome desce até caber, para um não tapar o outro. */
  function datas(l, hoje, id, curto, nossa) {
    const D1 = (d) => Date.parse(`${d}T00:00:00Z`) / 864e5, mesDe = (t) => new Date(t * 864e5).toISOString().slice(0, 7), soma = (m, n) => { const [a, b] = m.split('-').map(Number), i = a * 12 + b - 1 + n; return `${Math.floor(i / 12)}-${String((i % 12) + 1).padStart(2, '0')}`; };
    const perto = l.filter((j) => j.data?.length > 7 && D1(j.data) > D1(hoje) - 45 && D1(j.data) < D1(hoje) + 300), semDia = l.filter((j) => j.situacao === 'em breve' && (j.data?.length ?? 0) < 8);
    // demo prometida só com o mês entra no último dia dele: antes disso ninguém pode cobrar. A nossa também
    const fimDo = (m) => D1(`${soma(m.slice(0, 7), 1)}-01`) - 1, demos = l.filter((j) => j.demo_em).map((j) => ({ j, t: fimDo(j.demo_em) })).filter((m) => m.t > D1(hoje) && m.t < D1(hoje) + 300), datados = [...perto.map((j) => ({ j, t: D1(j.data) })), ...demos.map((m) => ({ ...m, demo: 1 })), ...(nossa ? [{ nos: nossa.t, demo: 1, t: fimDo(nossa.em) }] : [])];
    if (datados.length + semDia.length < 2) return '';
    const de = mesDe(D1(hoje) - 20), ate = soma(mesDe(Math.max(D1(hoje) + 60, ...datados.map((m) => m.t))), 1), t0 = D1(`${de}-01`), t1 = D1(`${ate}-01`), H = Math.max(Math.round((t1 - t0) / 30.4) * 42, Math.min(360, datados.length * 46)), y = (t) => Math.round(((t - t0) / (t1 - t0)) * H);
    const marcos = [...datados.filter((m) => m.t >= t0), { hoje: 1, t: D1(hoje) }].sort((a, b) => a.t - b.t).map((m) => ({ ...m, y: y(m.t), nome: m.hoje ? 'lemos aqui' : m.nos ?? `${m.demo ? 'demo de ' : ''}${curto(m.j)}`, d: m.demo ? mes(mesDe(m.t)).slice(0, 3) : new Date(m.t * 864e5).toISOString().slice(5, 10).split('-').reverse().join('/') }));
    marcos.reduce((antes, m) => (m.ly = Math.max(m.y, antes + 26)), -Infinity); const alto = Math.max(H, marcos.at(-1).ly);
    const meses = []; for (let m = de; m < ate; m = soma(m, 1)) meses.push([m, y(D1(`${m}-01`))]);
    return `<section class="datas"><h3 class="sub">Quando saem</h3><div class="metro" style="--alto:${alto}px;--fim:${H}px;--larga:calc(var(--fita) + ${Math.ceil(39 + largura('00/00') * 1.1 + Math.max(...marcos.map((m) => largura(m.nome) * 1.05)))}px)"><ol class="metro__meses" aria-hidden="true">${meses.map(([m, t], i) => `<li style="top:${t}px"><b>${mes(m).slice(0, 3)}</b>${!i || m.endsWith('-01') ? m.slice(0, 4) : ''}</li>`).join('')}</ol>
      <svg class="metro__fios" viewBox="0 0 26 ${alto}" aria-hidden="true"><path d="${marcos.map((m) => `M0 ${m.y + 1}H7L19 ${m.ly + 1}H26`).join('')}"/></svg>
      <ol class="metro__jogos">${marcos.map((m) => `<li class="${m.j ? 'peca' : 'hoje'}"${m.j ? ` data-id="${id.get(m.j)}"` : ''} style="top:${m.ly}px"><span class="dia-mes">${m.d}</span> ${m.j ? abre(id.get(m.j), m.nome) : m.nos ? `<span class="meu">${esc(m.nome)}</span>` : esc(m.nome)}</li>`).join('')}</ol></div>
      ${semDia.length ? `<h3 class="grupo-nome">Sem dia marcado</h3><ul class="sem-dia">${semDia.map((j) => `<li class="peca" data-id="${id.get(j)}">${abre(id.get(j), curto(j))}</li>`).join('')}</ul>` : ''}</section>`;
  }

  // ---------------------------------------------------------------- arte

  const cm = (n) => (n >= 200 ? `${decimal(+(n / 100).toFixed(2))} m` : `${decimal(n)} cm`);
  function arte() {
    const m = T.arte, d = D.arte; if (!m || !d) return [];
    for (const [k, s] of [...(m.referencias ?? []).map((s, i) => [`referencias[${i}]`, s]), ...['regras', 'cores', 'medida'].filter((n) => m[n]).map((n) => [n, m[n]])]) solta([s.titulo, s.lede], PERTO.arte, `arte.${k}`);
    return [...(m.referencias ?? []).map((s, i) => mural(s, i, d)), m.regras && regras(m.regras, d), m.cores && cores(m.cores, d), m.medida && medida(m.medida, d)].filter(Boolean);
  }
  /** Mural de referências: um abre com uma foto grande, o seguinte é só de fileiras, e assim por diante. */
  function mural(s, i, d) {
    const porGrupo = s.grupos.map((g) => d.referencias.filter((r) => r.grupo === g)), l = porGrupo.flat(), n = l.length, grande = i % 2 === 0 && n > 4 && n < 10;
    s.grupos.forEach((g, k) => { if (!porGrupo[k].length) diz(`arte.referencias[${i}].grupos: não há referência do grupo "${g}". Os que existem: ${[...new Set(d.referencias.map((r) => r.grupo))].join(', ')}.`); });
    if (n < 3 || n > 12) diz(`arte.referencias[${i}] junta ${n} imagens, e um painel fica bom com 3 a 12. Mude os grupos.`);
    // dois assuntos que enchem uma fileira cada ficam um embaixo do outro
    const umACadaFileira = porGrupo.length === 2 && porGrupo.every((g) => g.length > 2 && g.length < 7), G = grade(grande ? emVolta(n - 1) : umACadaFileira ? porGrupo.map((g) => g.length) : reparte(n, n < 5 ? 4 : Math.ceil(n / 2))), vaos = grande ? ['', ...G.peca] : G.peca;
    const quadro = (r, k) => ficha(peca('arte', r.titulo, { ...daFicha('arte', 'referencias', r), g: r.obra, cr: r.credito, nota: 'Leitura nossa de uma imagem.', f: [[r.obra, r.pagina, mes(d.lido_em)]] }), { classe: `lad${grande && !k ? ' grande' : ''}`, style: vaos[k], img: deFora(r.titulo, r.imagem, { foco: r.foco, alt: `${r.titulo}: ${r.obra}`, grande: grande && !k, semNome: true }), resto: `<p>${esc(r.licao)} <span class="leve">${esc(r.obra)}</span></p>` });
    return { id: `arte-${i + 1}`, tipo: 'mural', titulo: s.titulo, lede: s.lede, corpo: `<ul class="mural em-grade${grande ? ' com-grande' : ''}" style="${G.lista}">${l.map(quadro).join('')}</ul>` };
  }
  /** Duas fotos do mesmo lugar, lado a lado: [chave, etiqueta] de cada uma. Enquanto são esboço, a cena é a mesma nas duas. */
  const par = (x, lados) => `<ul class="dupla">${lados.map(([k, etiqueta]) => `<li>${nossa(x[k].foto, x[lados[1][0]].foto)}<p><b>${etiqueta}</b> ${esc(x[k].t)}</p></li>`).join('')}</ul><p>${esc(x.licao)}</p>`;
  function regras(s, d) {
    for (const [n, m] of Object.entries(s.medidas ?? {})) { solta([m], PERTO.arte, 'arte.regras.medidas'); if (!d.principios.some((p) => p.titulo === n)) diz(`arte.regras.medidas: não há regra "${n}" em arte.principios. As que existem: ${d.principios.map((p) => p.titulo).join('; ')}.`); }
    const cabem = s.pares ? 6 : 9, id = d.principios.map((p) => peca('regra', p.titulo, daFicha('arte', 'principios', p)));
    if (d.principios.length > cabem) lista('regras', `As ${d.principios.length} regras`, 'Cada uma com o número que entra no código.', tabela([['Regra'], ['Em número'], ['Não fazer']], d.principios.map((p, i) => [id[i], p.titulo, p.numero, p.nao_fazer])));
    return { id: 'arte-regras', tipo: 'regras', titulo: s.titulo, lede: s.lede, botao: d.principios.length > cabem ? botaoLista('regras', `Ver as ${d.principios.length} regras`) : '',
      corpo: `${s.pares ? `<div class="pares">${s.pares.map((x) => { solta([x.titulo, x.nao.t, x.sim.t, x.licao], PERTO.arte, 'arte.regras.pares'); const p = peca('regra', x.titulo, { t: x.titulo, l: x.licao, nosso: 1, nota: vaiMostrar(x.nao.foto, x.sim.foto) }); return `<section class="peca" data-id="${p}"><h3 class="sub">${abre(p, x.titulo)}</h3>${par(x, [['nao', 'Não'], ['sim', 'Sim']])}</section>`; }).join('')}</div>` : ''}
        <ul class="regras${s.pares ? '' : ' cheio'}">${d.principios.slice(0, cabem).map((p, i) => ficha(id[i], { resto: `${s.medidas?.[p.titulo] ? `<p class="medida"><b>${esc(s.medidas[p.titulo])}</b></p>` : ''}<p>${esc(p.regra)}</p><p class="corta">${ic('corta')}${leitor('Não fazer:')}<span>${esc(p.nao_fazer)}</span></p>` })).join('')}</ul>` };
  }
  const CORES = [['luz', 'luz'], ['sombra', 'sombra'], ['neblina', 'neblina'], ['chao', 'chão'], ['destaque', 'destaque']];
  /** Paisagem de cinco cores, para a paleta que não tem foto. */
  const paisagem = (p) => `<span class="foto paisagem"><svg viewBox="0 0 320 180" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><path fill="${p.neblina}" d="M0 0h320v180H0z"/><circle fill="${p.luz}" cx="238" cy="58" r="34"/><path fill="${p.sombra}" d="M0 118 62 74l44 28 50-46 66 58 40-20 58 34v60H0z"/><path fill="${p.chao}" d="M0 132q90-18 170-4t150-6v58H0z"/><path fill="${p.destaque}" d="M92 148v-34l14-12 14 12v34z"/></svg></span>`;
  function cores(s, d) {
    for (const n of Object.keys(s.fotos ?? {})) if (!d.paletas.some((p) => p.momento === n)) diz(`arte.cores.fotos: não há paleta "${n}". As que existem: ${d.paletas.map((p) => p.momento).join(', ')}.`);
    return { id: 'arte-cores', tipo: 'cores', titulo: s.titulo, lede: s.lede,
      corpo: `<div class="paletas"><ul class="paletas__nomes" aria-hidden="true">${CORES.map(([, n]) => `<li>${n}</li>`).join('')}</ul><ol class="horas">${d.paletas.map((p) => { const foto = s.fotos?.[p.momento]; return ficha(peca('paleta', p.momento, { ...daFicha('arte', 'paletas', p), t: p.momento, cores: CORES.map(([k, n]) => [n, p[k]]), nota: vaiMostrar(foto) }), { img: foto ? nossa(foto) : paisagem(p), resto: `<p>${esc(p.clima)}</p><ul class="amostras">${CORES.map(([k, n]) => `<li style="background:${p[k]}"><span>${n}</span></li>`).join('')}</ul>` }); }).join('')}</ol></div>
        <section class="materia"><h3 class="sub">Do que tudo é feito</h3><ul>${d.materiais.slice(0, 8).map((x) => { const [a, b] = x.rugosidade, liso = 1 - (a + b) / 2;
          return ficha(peca('materia', x.nome, { ...daFicha('arte', 'materiais', x), l: maiuscula(x.uso), cores: [['de', x.cor_de], ['até', x.cor_ate]], d: [['Rugosidade', `${decimal(a)} a ${decimal(b)}`], ['Metal', decimal(x.metal)]] }), { nivel: 4, img: `<span class="bola" style="--de:${x.cor_de};--ate:${x.cor_ate};--liso:${liso.toFixed(2)};--metal:${x.metal}" aria-hidden="true"></span>`, resto: `<p class="leve">${esc(x.uso)}</p>` }); }).join('')}</ul></section>` };
  }
  function medida(s, d) {
    const P = d.personagem, da = s.regua.map((n) => { const o = d.objetos.find((x) => x.nome === n); if (!o) diz(`arte.medida.regua: "${n}" não está em arte.objetos. Os que existem: ${d.objetos.map((x) => x.nome).join(', ')}.`); return o; }).filter(Boolean), todos = [P, ...da];
    // a maior escala em que a fila cabe na largura do painel. O nome embaixo pede 96 px: com dez coisas ainda sobra lugar para o desenho mais largo
    let escala = 190 / Math.max(...todos.map((o) => o.altura_cm)); while (todos.reduce((w, o) => w + Math.max(o.largura_cm * escala, 96) + 26, 0) > 1352) escala *= 0.96;
    const tamanho = (o) => (o.largura_cm > o.altura_cm ? `${cm(o.largura_cm)} de ponta a ponta` : `${cm(o.altura_cm)}${o.largura_cm < o.altura_cm ? ' de alto' : ''}`);
    const vezes = (o) => o.altura_cm / P.altura_cm, v = (o) => { const x = vezes(o), n = x >= 1 ? x : 1 / x, t = decimal(+n.toFixed(n < 10 ? 1 : 0)); return Math.abs(x - 1) < 0.05 ? `da altura de: ${P.nome.toLowerCase()}` : x >= 1 ? `${t} vezes a altura de: ${P.nome.toLowerCase()}` : `cabe ${t} vezes em: ${P.nome.toLowerCase()}`; };
    const id = new Map(d.objetos.map((o) => [o, peca('coisa', o.nome, { ...daFicha('arte', 'objetos', o), l: `${maiuscula(o.vira)}. ${cm(o.altura_cm)} de altura e ${cm(o.largura_cm)} de largura.`, d: [['Na escala', v(o)]], h: [o.detalhe] })]));
    const deQuem = peca('coisa', P.nome, { t: P.nome, l: P.silhueta, b: [['Proporção', P.proporcao]], c: P.confianca, f: fontes(P.fontes), d: [['Altura', cm(P.altura_cm)], ['Largura', cm(P.largura_cm)], ['Altura em cabeças', P.cabecas && decimal(P.cabecas)]] });
    const semDesenho = ['personagem', ...da.map((o) => `coisa-${slug(o.nome)}`)].filter((n) => !desenhado(n)); if (semDesenho.length) avisos.push(`desenhos.svg não tem ${semDesenho.join(', ')}: a régua mostra uma caixa lisa no lugar. O começo de exemplo/desenhos.svg diz como desenhar`);
    const figura = (o, nome) => { const [, , w, h] = desenhado(nome)?.split(' ').map(Number) ?? [], lados = `--l:${o.largura_cm};--a:${o.altura_cm}`;
      if (w && Math.abs(Math.log((w * o.altura_cm) / (h * o.largura_cm))) > 0.08) avisos.push(`desenhos.svg: "${nome}" tem viewBox de ${w} por ${h}, e em arte.json a coisa mede ${o.largura_cm} por ${o.altura_cm} cm. Desenhe na mesma proporção, ou a régua mente`);
      return `<span class="desenho">${w ? `<svg style="${lados}" aria-hidden="true"><use href="#${nome}"/></svg>` : `<i class="caixa" style="${lados}"></i>`}</span>`; };
    if (d.objetos.length > da.length) lista('objetos', `As ${d.objetos.length} coisas`, `${P.nome}: ${cm(P.altura_cm)}. A última coluna compara a altura com a dele.`, tabela([['Coisa'], ['Vira'], ['Altura', 1], ['Largura', 1], ['Vezes', 1]], d.objetos.toSorted((a, b) => b.altura_cm - a.altura_cm).map((o) => [id.get(o), o.nome, o.vira, cm(o.altura_cm), cm(o.largura_cm), decimal(+vezes(o).toFixed(2))])));
    return { id: 'arte-medida', tipo: 'medida', titulo: s.titulo, lede: s.lede, botao: d.objetos.length > da.length ? botaoLista('objetos', `Ver as ${d.objetos.length} coisas`) : '',
      corpo: `<ul class="regua" style="--cm:${escala.toFixed(3)}px">${ficha(deQuem, { classe: 'dono', img: figura(P, 'personagem'), resto: `<p class="leve">${esc(tamanho(P))}</p>` })}${da.map((o) => ficha(id.get(o), { img: figura(o, `coisa-${slug(o.nome)}`), resto: `<p>${esc(o.vira)}</p><p class="leve">${esc(tamanho(o))}</p>` })).join('')}</ul>${camera(d)}` };
  }
  /** Cada posição da câmera vista de lado: a lente, a abertura e quem está na frente dela, na mesma escala. */
  function camera({ camera: c, personagem: P }) {
    const id = peca('regra', 'camera', { ...daFicha('arte', 'camera', c), t: 'Câmera', d: [['Abertura', `${decimal(c.abertura_graus)} graus, na vertical`], ...c.posicoes.map((p) => [p.nome, p.uso])] });
    const vista = (p) => {
      const g = Math.PI / 180, olho = P.altura_cm * 0.9, i = p.inclinacao_graus * g, D2 = p.distancia_cm, mira = P.altura_cm * 0.55, primeira = !D2, x = primeira ? 0 : -D2 * Math.cos(i), y = primeira ? olho : mira + D2 * Math.sin(i), alcance = primeira ? P.altura_cm * 2.6 : D2 * 1.25, lado = (k) => { const a = -i + (k * c.abertura_graus * g) / 2; return [x + Math.cos(a) * alcance, y + Math.sin(a) * alcance]; }, [a, b] = [lado(1), lado(-1)];
      const xs = [x, a[0], b[0], -P.largura_cm, P.largura_cm], ys = [0, y, P.altura_cm, a[1]], x0 = Math.min(...xs), y1 = Math.max(...ys), k = Math.min(268 / (Math.max(...xs) - x0), 126 / y1), X = (v) => +(16 + (v - x0) * k).toFixed(1), Y = (v) => +(146 - Math.max(v, 0) * k).toFixed(1), l = P.largura_cm * k, h = P.altura_cm * k;
      return `<svg class="visao" viewBox="0 0 300 158" aria-hidden="true"><path class="visao__luz" d="M${X(x)} ${Y(y)}L${X(a[0])} ${Y(a[1])}L${X(b[0])} ${Y(b[1])}Z"/><path class="visao__chao" d="M4 146.500H296"/>${desenhado('personagem') ? `<use class="visao__quem" href="#personagem" x="${X(-P.largura_cm / 2)}" y="${Y(P.altura_cm)}" width="${l.toFixed(1)}" height="${h.toFixed(1)}"/>` : `<rect class="visao__quem" x="${X(-P.largura_cm / 2)}" y="${Y(P.altura_cm)}" width="${l.toFixed(1)}" height="${h.toFixed(1)}" rx="${Math.min(l, h) / 3}"/>`}<g transform="translate(${X(x)} ${Y(y)}) rotate(${p.inclinacao_graus})"><path class="visao__lente" d="M-15-7H3v14h-18zM3-3l7-4v14l-7-4z"/></g></svg>`;
    };
    return `<section class="camera peca" data-id="${id}"><h3 class="sub">${abre(id, 'Onde fica a câmera')}</h3><ul>${c.posicoes.map((p) => `<li>${vista(p)}<h4 class="nome">${esc(p.nome)}</h4><p class="leve">${p.distancia_cm ? `a ${esc(cm(p.distancia_cm))}` : 'nos olhos'}, ${p.inclinacao_graus ? `${decimal(Math.abs(p.inclinacao_graus))} graus para ${p.inclinacao_graus > 0 ? 'baixo' : 'cima'}` : 'reta'}</p><p>${esc(p.uso)}</p></li>`).join('')}</ul></section>`;
  }

  // ---------------------------------------------------------------- nosso jogo: os tipos de bloco

  const COLUNAS = { tela: 7, laco: 5, cartoes: 12, ciclo: 12, minutos: 12, numeros: 5, niveis: 12, antes_depois: 5 };
  function jogo() {
    if (!T.jogo) return [];
    return T.jogo.map((s, i) => { const dono = `jogo[${i}] (${semAsterisco(s.titulo)})`; solta([s.titulo, s.lede], PERTO.jogo, dono);
      const corpo = s.blocos.map((b, k) => { const aqui = `${dono}.blocos[${k}]`; return `<section class="bloco b-${b.tipo.replace('_', '-')}" style="--colunas:${b.colunas ?? COLUNAS[b.tipo]}">${BLOCO[b.tipo](b, aqui, i)}</section>`; }).join('');
      return { id: `jogo-${i + 1}`, tipo: 'jogo', titulo: s.titulo, lede: s.lede, corpo }; });
  }
  /** Peça do nosso jogo: decisão nossa, com a obra de onde a ideia veio quando houver uma. */
  function doNosso(nome, p, veio, dono) {
    const v = veio && lugar(veio.de, dono); if (veio) confere(veio.t, [veio.de], dono);
    if (v && !semAcento(JSON.stringify(v)).includes(semAcento(veio.obra))) diz(`${dono}: "${veio.obra}" não aparece em ${veio.de}.`);
    const id = peca('jogo', nome, { ...p, nosso: 1, b: [...(p.b ?? []), ['De onde veio', veio ? `${veio.obra}. ${veio.t}` : veio === null && 'Ideia nossa, sem jogo de referência.']], f: v ? fontes([...fontesEm(v)].map(([f]) => f)) : [] });
    if (!doJogo.has(nome)) doJogo.set(nome, id); return id;
  }
  const cabeca = (id, titulo) => `<h3 class="sub">${id ? abre(id, titulo) : esc(titulo)}</h3>`;
  const relogio = (s) => (s < 60 ? `${s} s` : `${Math.floor(s / 60)} min${s % 60 ? ` ${s % 60} s` : ''}`);
  const BLOCO = {
    tela(b, dono, i) { solta([b.legenda], PERTO.jogo, dono); const r = receitas.find((x) => x.nome === b.foto), id = doNosso(`tela ${i + 1} ${b.foto}`, { t: semAsterisco(b.legenda), l: r?.vai_mostrar, nota: fotoDe(b.foto) ? undefined : 'A foto ainda não foi tirada: o esboço guarda o lugar dela.' });
      return `<figure class="peca" data-id="${id}">${nossa(b.foto)}${b.detalhe ? `<div class="lupa">${nossa(b.detalhe)}</div>` : ''}<figcaption>${abre(id, b.legenda)}</figcaption></figure>`; },
    laco(b, dono) { solta([b.titulo, b.fecho, ...b.passos.flatMap((p) => [p.titulo, p.t])], PERTO.jogo, dono); const id = doNosso(b.titulo, { t: b.titulo, l: b.fecho ?? 'O que se repete, na ordem.', passos: b.passos.map((p) => [p.titulo, p.t]) }, b.veio, dono);
      return `<div class="peca" data-id="${id}">${cabeca(id, b.titulo)}<ol class="volta p${b.passos.length}">${b.passos.map((p) => `<li><b>${esc(p.titulo)}</b><p>${esc(p.t)}</p></li>`).join('')}</ol>${b.fecho ? `<p class="fecho">${esc(b.fecho)}</p>` : ''}</div>`; },
    cartoes(b, dono) {
      const n = b.itens.length, naMesa = Math.min(b.na_mesa ?? 12, n, b.feitio === 'grande' ? 9 : 12), largo = (1436 * (b.colunas ?? COLUNAS.cartoes)) / 12 - 10, cabem = (minimo) => Math.max(1, Math.floor(largo / (minimo + 26))), truque = b.truque_e ?? 'Como lidar';
      // foto em cima enquanto todos couberem em uma fileira; daí em diante, foto ao lado
      const feitio = b.feitio ?? (b.itens.some((x) => x.foto) && naMesa <= cabem(210) ? 'em_pe' : 'deitado'), G = grade(feitio === 'grande' ? emVolta(naMesa - 1) : reparte(naMesa, cabem(feitio === 'em_pe' ? 210 : 320))), vaos = feitio === 'grande' ? ['', ...G.peca] : G.peca;
      const id = b.itens.map((x, k) => { const d = `${dono}.itens[${k}] (${x.titulo})`; solta([x.titulo, x.t, x.truque, x.mais], PERTO.jogo, d); return doNosso(x.titulo, { t: x.titulo, l: x.t, b: [[truque, x.truque], ['Como é', x.mais]], nota: vaiMostrar(x.foto) }, x.veio, d); });
      const carta = (x, k, style, classe) => ficha(id[k], { nivel: 4, classe, style, img: x.foto ? nossa(x.foto) : '', resto: `<p>${esc(x.t)}</p>${x.truque ? `<p class="truque">${ic('levamos')}${leitor(`${truque}:`)}<span>${esc(x.truque)}</span></p>` : ''}` }), qual = `cartoes-${slug(b.titulo ?? dono)}`;
      if (b.titulo) doJogo.set(b.titulo, doJogo.get(b.titulo) ?? id[0]);
      if (naMesa < n) lista(qual, b.titulo ?? 'Todos', `São ${n}. Na mesa estão ${naMesa}.`, `<ul class="catalogo">${b.itens.map((x, k) => carta(x, k)).join('')}</ul>`);
      return `${b.titulo ? `<div class="sub-linha">${cabeca('', b.titulo)}${naMesa < n ? botaoLista(qual, `Ver os ${n}`) : ''}</div>` : ''}<ul class="cartas em-grade ${feitio.replace('_', '-')}" style="${G.lista}">${b.itens.slice(0, naMesa).map((x, k) => carta(x, k, vaos[k], feitio === 'grande' && !k ? 'grande' : '')).join('')}</ul>`;
    },
    ciclo(b, dono) {
      const total = b.partes.reduce((s, p) => s + p.dura, 0), UN = { s: 's', min: 'min', h: 'h' }[b.unidade], cor = (p) => p.cor ?? D.arte?.paletas.find((q) => semAcento(q.momento) === semAcento(p.nome))?.luz;
      solta([b.titulo, ...b.partes.flatMap((p) => [p.nome, decimal(p.dura), p.t])], PERTO.jogo, dono);
      const id = doNosso(b.titulo, { t: b.titulo, l: `São ${b.unidade === 's' ? relogio(total) : `${decimal(total)} ${UN}`} do começo ao fim.`, passos: b.partes.map((p) => [`${p.nome}, ${decimal(p.dura)} ${UN}`, p.t]) }, b.veio, dono), pinta = (p, i) => (cor(p) ? `--cor:${cor(p)}` : `--tom:${[0, 45, 22, 62, 10, 50, 30, 70][i]}%`);
      // se o menor trecho dá para um nome curto, cada texto fica embaixo do trecho dele; senão, as colunas dividem o espaço e quem liga é a cor
      const noLugar = Math.min(...b.partes.map((p) => p.dura)) / total * (1436 * (b.colunas ?? COLUNAS.ciclo) / 12 - 10) >= 78;
      return `<div class="peca" data-id="${id}">${cabeca(id, b.titulo)}<p class="fita" aria-hidden="true">${b.partes.map((p, i) => `<i style="flex-grow:${p.dura};${pinta(p, i)}"></i>`).join('')}</p><ol class="partes${noLugar ? ' no-lugar' : ''}">${b.partes.map((p, i) => `<li style="flex-grow:${p.dura}"><h4 class="nome"><i style="${pinta(p, i)}"></i>${esc(p.nome)}</h4><p class="quanto">${esc(`${decimal(p.dura)} ${UN}`)}, ${Math.round((p.dura / total) * 100)}%</p><p>${esc(p.t)}</p></li>`).join('')}</ol></div>`;
    },
    minutos(b, dono) {
      const crono = new Set((D.mecanicas?.primeiros_5_minutos ?? []).map((p) => p.segundo)); solta([b.titulo, ...b.itens.map((x) => x.t)], PERTO.jogo, dono);
      for (const x of b.itens) if (!crono.has(x.s)) confere(String(x.s), ['desenho'], `${dono}: o segundo ${x.s} não está em mecanicas.primeiros_5_minutos, e`);
      const id = doNosso(b.titulo, { t: b.titulo, l: `Do segundo ${b.itens[0].s} a ${relogio(b.itens.at(-1).s)}, sem uma tela de ajuda.`, passos: b.itens.map((x) => [relogio(x.s), x.t]) }, b.veio, dono);
      return `<div class="peca" data-id="${id}">${cabeca(id, b.titulo)}<ol class="relogio">${b.itens.map((x) => `<li><b>${esc(relogio(x.s))}</b><p>${esc(x.t)}</p></li>`).join('')}</ol></div>`;
    },
    numeros(b, dono) { solta([b.titulo, ...b.linhas.flatMap((x) => [x.que, x.quanto, x.porque])], PERTO.jogo, dono);
      const id = doNosso(b.titulo, { t: b.titulo, l: 'Números prontos para o código.', d: b.linhas.map((x) => [x.que, `${x.quanto}. ${x.porque}`]) });
      return `<div class="peca" data-id="${id}">${cabeca(id, b.titulo)}<dl class="contas${{ 12: ' em-fila' }[b.colunas] ?? (b.colunas > 7 ? ' em-linha' : '')}">${b.linhas.map((x) => `<div><dt>${esc(x.que)}</dt><dd><b>${esc(x.quanto)}</b> <span class="leve">${esc(x.porque)}</span></dd></div>`).join('')}</dl></div>`; },
    niveis(b, dono) { solta([b.titulo], PERTO.jogo, dono);
      const l = b.itens.map((x) => { solta([x.titulo, x.quando, x.t], PERTO.jogo, `${dono} (${x.titulo})`); return ficha(doNosso(x.titulo, { t: x.titulo, l: `${maiuscula(x.quando)}. ${x.t}`, nota: vaiMostrar(x.foto) }), { nivel: 4, img: x.foto ? nossa(x.foto) : '', resto: `<p class="leve">${esc(x.quando)}</p><p>${esc(x.t)}</p>` }); });
      doJogo.set(b.titulo, doJogo.get(b.titulo) ?? doJogo.get(b.itens[0].titulo)); return `${cabeca('', b.titulo)}<ol class="escada n${l.length}">${l.join('')}</ol>`; },
    antes_depois(b, dono) { solta([b.titulo, b.antes.t, b.depois.t, b.licao], PERTO.jogo, dono); const id = doNosso(b.titulo, { t: b.titulo, l: b.licao, nota: vaiMostrar(b.antes.foto, b.depois.foto) });
      return `<div class="peca" data-id="${id}">${cabeca(id, b.titulo)}${par(b, [['antes', 'Antes'], ['depois', 'Depois']])}</div>`; },
  };

  // ---------------------------------------------------------------- como vender e fontes

  /** O nome na capa, quebrado nas linhas em que a letra sai maior: ele ocupa uns 300 por 190 px e deixa ver a foto. */
  function etiqueta(nome) {
    const p = nome.split(' '), jeitos = p.flatMap((_, i) => p.slice(i).map((_, k) => [p.slice(0, i), p.slice(i, i + k), p.slice(i + k)].map((l) => l.join(' ')).filter(Boolean)));
    const letra = (linhas) => Math.min(600 / Math.max(...linhas.map((l) => l.length)), 190 / linhas.length), [melhor] = jeitos.sort((a, b) => letra(b) - letra(a));
    return `<p class="marca-do-jogo" style="--letra:${Math.round(letra(melhor))}px">${melhor.map(esc).join('<br>')}</p>`;
  }
  function vender() {
    const v = T.vender, d = D.mercado; if (!v || !d) return [];
    solta([v.titulo, v.lede], PERTO.mercado, 'vender');
    const nomes = D.concorrentes?.nomes ?? [], capa = licao('vender', v.capa, 'vender.capa', { nota: vaiMostrar(v.capa.foto) }), nome = v.nome && licao('vender', v.nome, 'vender.nome', { d: nomes.map((n) => [n.titulo, `${n.livre ? 'livre' : 'tomado'}. ${n.conflito}`]) });
    const licoes = v.licoes.map((t) => { const x = d.lancamento.find((l) => l.tema === t); if (!x) diz(`vender.licoes: não há tema "${t}" em mercado.lancamento. Os que existem: ${d.lancamento.map((l) => l.tema).join(', ')}.`); return x; }).filter(Boolean);
    // com vizinhas, a nossa capa vai para a prateleira: do mesmo tamanho das outras, que é como a loja a mostra
    const arte = `<div class="capa-nossa__arte">${nossa(v.capa.foto)}${etiqueta(T.quadro.jogo)}</div>`, vizinhas = (v.vizinhas ?? []).map((n) => { const j = D.concorrentes?.jogos.find((x) => x.nome === n); if (!j?.imagem) diz(`vender.vizinhas: "${n}" não está em concorrentes.jogos, ou está sem imagem.`); return j; }).filter((j) => j?.imagem);
    const naPrateleira = (j) => { const id = `vizinho-${slug(j.nome)}`, img = deFora(j.nome, j.imagem, { classe: 'capa', alt: `Capa de ${j.nome}` }); return pecas[id] ? ficha(id, { nivel: 4, img }) : `<li>${img}<p class="nome">${esc(j.nome)}</p></li>`; };
    const C = v.calendario, prazos = C && licao('vender', { titulo: C.titulo, licao: C.licao, quem: C.quem, de: C.de }, 'vender.calendario', { passos: C.marcos.map((x) => { for (const l of [x.quando, x.t]) confere(l, C.de, 'vender.calendario'); return [x.quando, x.t]; }) });
    // o começo do vídeo, quadro a quadro: quem promete três segundos mostra os três
    const V = v.video; if (V) solta([V.titulo, ...V.quadros.map((q) => q.t)], PERTO.jogo, 'vender.video');
    const video = V && peca('vender', V.titulo, { t: V.titulo, l: `${V.quadros.length} quadros do jogo, na ordem do vídeo.`, passos: V.quadros.map((q, i) => [`Quadro ${i + 1}`, q.t]), nosso: 1, nota: vaiMostrar(...V.quadros.map((q) => q.foto)) });
    return [{ id: 'vender', titulo: v.titulo, lede: v.lede,
      corpo: `<div class="vitrine"><article class="capa-nossa peca" data-id="${capa}">${vizinhas.length ? `<ul class="prateleira"><li>${arte}<p class="nome">${esc(T.quadro.jogo)} <span class="leve">rascunho</span></p></li>${vizinhas.map(naPrateleira).join('')}</ul>` : `${arte}<p class="leve">Rascunho de capa.</p>`}<h3 class="sub">${abre(capa, v.capa.titulo)}</h3><p>${esc(v.capa.t)}</p>${disse(v.capa.quem)}</article>
        ${prazos ? `<section class="prazos peca" data-id="${prazos}"><h3 class="sub">${abre(prazos, C.titulo)}</h3><ol>${C.marcos.map((x) => `<li${x.solto ? ' class="solta"' : ''}><b>${esc(x.quando)}</b><p>${esc(x.t)}</p></li>`).join('')}</ol></section>` : ''}</div>
        ${video ? `<section class="video peca" data-id="${video}"><h3 class="sub">${abre(video, V.titulo)}</h3><ol>${V.quadros.map((q) => `<li>${nossa(q.foto)}<p>${esc(q.t)}</p></li>`).join('')}</ol></section>` : ''}
        <details class="recolhe licoes" open><summary class="so-pagina"><h3 class="sub">Quem já lançou ensina</h3></summary><ol>${licoes.map((x) => ficha(peca('lancamento', x.titulo, daFicha('mercado', 'lancamento', x)), { resto: `<p>${esc(x.linha)}</p>${quemDisse(x)}` })).join('')}</ol></details>
        ${nome ? ficha(nome, { el: 'article', classe: 'batismo retalho', resto: `<p>${esc(v.nome.t)}</p>${disse(v.nome.quem)}${nomes.length > 1 ? `<ul>${nomes.map((n) => `<li>${ic(n.livre ? 'livre' : 'corta')}<span>${esc(n.titulo)}${n.em_ingles ? ` <span class="leve">${esc(n.em_ingles)}</span>` : ''}${leitor(n.livre ? '(livre)' : '(tomado)')}</span></li>`).join('')}</ul>` : ''}` }) : ''}` }];
  }

  const ARQUIVOS = { mercado: 'Mercado', mecanicas: 'Mecânicas do jogo', analogos: 'Jogos parecidos', concorrentes: 'Vizinhos', arte: 'Arte' };
  /** Toda página citada, uma vez só em cada arquivo. É esta lista que o painel conta e que o botão Fontes abre. */
  const citadas = Object.entries(D).map(([a, d]) => { const l = new Map([...fontesEm(d)].map(([f]) => [f.url, daFonte(f)])); for (const r of d.referencias ?? []) l.set(r.pagina, [r.obra, r.pagina, mes(d.lido_em)]); return { nome: ARQUIVOS[a], itens: [...l.values()].sort((x, y) => x[0].localeCompare(y[0], 'pt-BR')) }; });
  function deOnde() {
    const s = T.fontes; if (!s) return [];
    solta([s.titulo, s.lede], Object.keys(D), 'fontes');
    const urls = new Set(citadas.flatMap((g) => g.itens.map((i) => i[1]))), lugares = new Set([...urls].map((u) => new URL(u).hostname.replace(/^www\./, '')));
    const paginas = new Map(Object.values(D).flatMap((d) => [...fontesEm(d)].map(([f]) => [f.url, f]))), sites = new Map(); for (const f of paginas.values()) sites.set(f.quem, (sites.get(f.quem) ?? 0) + 1);
    const maiores = [...sites].sort((a, b) => b[1] - a[1]).slice(0, 7), datas = [...paginas.values()].map((f) => f.data).sort(), fracas = Object.entries(pecas).filter(([, p]) => p.c === 'baixa');
    // uma lacuna de cada arquivo por vez: em fila, as da mesa seriam todas do primeiro, e as outras não apareceriam em lugar nenhum
    const porArquivo = Object.entries(D).map(([a, d]) => [ARQUIVOS[a], d.lacunas ?? []]).filter(([, l]) => l.length), lacunas = [0, 1, 2, 3, 4, 5, 6, 7].flatMap((i) => porArquivo.filter(([, l]) => l[i]).map(([a, l]) => [a, l[i]])), sobram = lacunas.length > 6;
    if (sobram) lista('lacunas', `As ${lacunas.length} sem resposta`, 'O que procuramos e não deu para confirmar.', porArquivo.map(([a, l]) => `<h3>${esc(a)}</h3><ul class="passos">${l.map((t) => `<li>${esc(t)}</li>`).join('')}</ul>`).join(''));
    lista('fracas', `As ${fracas.length} de confiança baixa`, 'Estimativa, contagem nossa ou uma fonte só. Vale pesquisar de novo antes de apostar nelas.', tabela([['Peça'], ['O que diz']], fracas.map(([id, p]) => [id, p.t, p.l])));
    return [{ id: 'fontes', titulo: s.titulo, lede: s.lede, botao: '<button type="button" class="botao" data-abre="fontes">Abrir as fontes</button>',
      corpo: `<section class="resumo"><p><b>${urls.size}</b> páginas lidas, de <b>${lugares.size}</b> lugares.</p><p>A mais antiga é de ${esc(mes(datas[0]))}. A última leitura foi em ${esc(dia(Object.values(D).map((d) => d.lido_em).sort().at(-1)))}.</p>${fracas.length ? `<p class="fraco"><b>${fracas.length}</b> peças têm confiança baixa.</p>${botaoLista('fracas', 'Ver quais')}` : ''}</section>
        <section class="citados"><h3 class="sub">Quem mais citamos</h3><ol>${maiores.map(([q, n]) => `<li><span>${esc(q)}</span><span class="pista"><i style="--v:${fr(n / maiores[0][1])}"></i><span class="valor">${n}</span></span></li>`).join('')}</ol></section>
        ${lacunas.length ? `<section class="lacunas retalho"><h3 class="sub">Ficou sem resposta</h3><ul>${lacunas.slice(0, sobram ? 5 : 6).map(([a, t]) => `<li>${esc(t)} <span class="leve">${esc(a)}</span></li>`).join('')}</ul>${sobram ? botaoLista('lacunas', `Ver as ${lacunas.length}`) : ''}</section>` : ''}` }];
  }

  // ---------------------------------------------------------------- junta tudo, na ordem de leitura

  const FAZ = { jogo: [jogo], veredito: [veredito, aposta], mercado: [mercado, equipes], mecanicas: [mecanicas], parecidos: [parecidos], vizinhos: [vizinhos], arte: [arte], vender: [vender], fontes: [deOnde] };
  const daAba = {}; for (const [a, fs] of Object.entries(FAZ)) { aba = a; daAba[a] = fs.flatMap((f) => f()); } // o jogo vem antes porque os parecidos apontam para as peças dele
  const ABAS = [['veredito', 'Veredito'], ['mercado', 'Mercado'], ['mecanicas', 'Mecânicas'], ['parecidos', 'Parecidos'], ['vizinhos', 'Vizinhos'], ['arte', 'Arte'], ['jogo', 'Nosso jogo'], ['vender', 'Como vender'], ['fontes', 'Fontes']].filter(([a]) => daAba[a].length);
  const fila = ABAS.flatMap(([a]) => daAba[a].map((p) => [a, p])); // o botão de passar segue a fila inteira, e não só a da aba
  const paineis = fila.map(([a, p], i) => { const n = p.nivel ?? 2, depois = fila[i + 1]?.[1];
    return `<section class="pano" id="${p.id}" data-aba="${a}" aria-labelledby="t-${p.id}" tabindex="-1">
      <header class="cabeca">${p.antes ?? ''}<h${n} class="titulo" id="t-${p.id}"><span>${manchete(p.titulo)}</span></h${n}>${p.meio ?? ''}<div class="cabeca__pe"><p class="lede">${esc(p.lede)}</p>${p.botao ?? ''}${depois ? `<a class="botao passa so-mesa" href="#${depois.id}">${esc(semAsterisco(depois.titulo))}${ic('seta')}</a>` : ''}</div></header>
      <div class="corpo c-${p.tipo ?? p.id}">${p.corpo}</div>
    </section>`; });

  // ---------------------------------------------------------------- o que não pode passar

  const jaDito = new Map(); // parágrafo -> cartão
  for (const p of Object.values(pecas)) for (const t of [p.l, ...p.b.map((b) => b[1])]) if (palavras(t) >= 8 && t !== 'Ideia nossa, sem jogo de referência.') {
    if (jaDito.has(t)) diz(`os cartões "${jaDito.get(t)}" e "${p.t}" trazem o mesmo parágrafo. Reescreva um deles: "${t}"`); jaDito.set(t, p.t); }
  const soltas = receitas.filter((r) => !usadas.has(r.nome)).map((r) => r.nome), nosPaineis = new Set((T.arte?.referencias ?? []).flatMap((s) => s.grupos)), semPainel = (D.arte?.referencias ?? []).filter((r) => !nosPaineis.has(r.grupo));
  if (soltas.length) avisos.push(`receitas de fotos.json que nenhum texto usa: ${soltas.join(', ')}`);
  if (T.arte?.referencias && semPainel.length) avisos.push(`${semPainel.length} referências de arte ficaram fora: nenhum painel junta o grupo ${[...new Set(semPainel.map((r) => `"${r.grupo}"`))].join(', ')}`);
  return { erros: F.erros, avisos, abas: ABAS.map(([a, nome]) => [daAba[a][0].id, nome, a]), paineis, pecas, listas, fontes: citadas, fotos: { usadas: [...usadas], faltam: [...usadas].filter((n) => !fotoDe(n)) } };
}
