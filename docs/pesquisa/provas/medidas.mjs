// O que as provas medem dentro da página. `medidas` vai para lá antes do script do quadro, como window.MEDE: por isso só
// enxerga o que está dentro dela. Cada função devolve a lista do que está errado, já com o lugar.
export function medidas() {
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const caixa = (e) => { const r = e.getBoundingClientRect(); return { x0: r.left, y0: r.top, x1: r.right, y1: r.bottom }; };
  const cruza = (a, b, f = 1) => Math.min(a.x1, b.x1) - Math.max(a.x0, b.x0) > f && Math.min(a.y1, b.y1) - Math.max(a.y0, b.y0) > f;
  const dentro = (a, b, f = 0) => a.x0 >= b.x0 - f && a.y0 >= b.y0 - f && a.x1 <= b.x1 + f && a.y1 <= b.y1 + f;
  const miolo = (a) => { const h = a.y1 - a.y0; return { ...a, y0: a.y0 + h * 0.22, y1: a.y1 - h * 0.18 }; }; // só onde há tinta, sem a sobra da linha
  const diz = (a) => `"${a.t.replace(/\s+/g, ' ').slice(0, 44)}"`, n1 = (v) => String(Math.round(v * 10) / 10).replace('.', ',');
  const naMesa = () => document.documentElement.classList.contains('na-mesa'), escala = () => (naMesa() ? QUADRO.cam.s : 1);
  /** De ponto da tela para ponto da mesa. */
  const naChapa = (a) => { const c = QUADRO.cam; return { ...a, x0: (a.x0 - c.x) / c.s, y0: (a.y0 - c.y) / c.s, x1: (a.x1 - c.x) / c.s, y1: (a.y1 - c.y) / c.s }; };

  function escondido(e) {
    if (getComputedStyle(e).visibility === 'hidden') return true;
    for (let a = e; a; a = a.parentElement) { const c = getComputedStyle(a); if (c.clipPath === 'inset(50%)' || c.opacity === '0') return true; }
    const f = e.closest('.cartaz__arte')?.closest('.foto'); return !!f && !!$$('img', f)[0]?.naturalWidth; // o nome do cartaz, atrás da imagem que veio
  }
  /** Cada linha de texto que se vê em `onde`, com a caixa dela na tela. */
  function linhas(onde) {
    const l = [], r = document.createRange(), sabe = new Map();
    for (const topo of typeof onde === 'string' ? $$(onde) : [onde]) {
      const anda = document.createTreeWalker(topo, NodeFilter.SHOW_TEXT);
      for (let n; (n = anda.nextNode());) {
        const e = n.parentElement; if (!n.data.trim() || e.closest('script, style, template') || (e.closest('details:not([open])') && !e.closest('summary'))) continue;
        if (!sabe.has(e)) sabe.set(e, escondido(e)); if (sabe.get(e)) continue;
        r.selectNodeContents(n); for (const b of r.getClientRects()) if (b.width > 1 && b.height > 1) l.push({ e, t: n.data.trim(), x0: b.left, y0: b.top, x1: b.right, y1: b.bottom });
      }
    }
    return l;
  }
  const letra = (e) => parseFloat(getComputedStyle(e).fontSize) * (e.currentCSSZoom ?? 1);

  /** Um painel que está na tela: texto fora do lugar, cortado, coberto ou miúdo. */
  function painel(id) {
    const p = document.getElementById(id), B = caixa(p), l = linhas(p).map(miolo), k = escala(), m = { fora: [], cortado: [], coberto: [], miudo: [], altura: p.offsetHeight, menor: Infinity };
    const fotos = $$('.foto', p).filter((f) => f.offsetWidth).map((f) => ({ de: f.parentElement, ...caixa(f) })), barras = $$('.ferramentas, .de-mentira, #abas').filter((e) => e.offsetWidth).map(caixa);
    if (naMesa() && !dentro(B, { x0: 0, y0: 0, x1: innerWidth, y1: innerHeight - QUADRO.folga().b }, 1)) m.fora.push(`${id} passa da janela ou das abas`);
    if (naMesa()) for (const d of $$('.regua .desenho > *', p)) if (!dentro(caixa(d), B, 2)) m.fora.push(`${id}: o desenho de ${diz({ t: d.closest('li').textContent.trim() })} sai do painel`);
    l.forEach((a, i) => {
      const cortam = []; let rola = false; for (let e = a.e; e !== p && !rola; e = e.parentElement) { const o = getComputedStyle(e).overflowX; if (/auto|scroll/.test(o)) rola = true; else if (o !== 'visible') cortam.push(e); }
      if (!rola && !dentro(a, B, 2)) m.fora.push(`${id}: ${diz(a)} sai do painel`);
      if (cortam.some((e) => !dentro(a, caixa(e), 1.5))) m.cortado.push(`${id}: ${diz(a)} está cortado`);
      if (barras.some((b) => cruza(a, b))) m.coberto.push(`${id}: ${diz(a)} passa por baixo de uma barra`);
      for (const b of l.slice(0, i)) if (cruza(a, b)) m.coberto.push(`${id}: ${diz(a)} em cima de ${diz(b)}`);
      for (const f of fotos) if (!f.de.contains(a.e) && cruza(a, f, 2)) m.coberto.push(`${id}: ${diz(a)} em cima da foto de ${diz({ t: f.de.textContent.trim() })}`);
      const px = letra(a.e); m.menor = Math.min(m.menor, px * k); if (px < 17.9) m.miudo.push(`${id}: ${diz(a)} tem letra de ${n1(px)} px`);
    });
    return m;
  }

  const num = (t) => { const m = /(\d[\d.]*(?:,\d+)?)\s*(milh|mil|m\b)?/.exec(t.replace(/\u00a0/g, ' ')); return m ? parseFloat(m[1].replace(/\./g, '').replace(',', '.')) * ({ mil: 1e3, milh: 1e6, m: 100 }[m[2]] ?? 1) : NaN; };
  /** O que se desenha do tamanho de um número: a razão entre os dois tem de ser a mesma na coluna inteira. */
  function desenho(id) {
    const p = document.getElementById(id), maus = []; let n = 0; const largo = (e) => e.getBoundingClientRect().width, alto = (e) => e.getBoundingClientRect().height;
    const compara = (l) => { l = l.filter(([v]) => v > 0); if (!l.length) return; n += l.length; const [V, W] = l.reduce((a, b) => (b[0] > a[0] ? b : a)); for (const [v, w, t] of l) { const devia = (v / V) * W; if (Math.abs(w - devia) > Math.max(1.6, devia * 0.03)) maus.push(`${id}: ${diz({ t })} está com ${n1(w)} px e devia ter ${n1(devia)}`); } };
    // a barra cortada (.partida) passa muito das outras: não entra na conta da coluna, mas tem de ser a mais larga dela
    const pistas = (l) => { const cheias = l.filter((x) => x && x.querySelector('i')), inteiras = cheias.filter((x) => !x.matches('.partida')), maior = Math.max(0, ...inteiras.map((x) => largo(x.querySelector('i'))));
      compara(inteiras.map((x) => [num(x.querySelector('.valor').textContent), largo(x.querySelector('i')), x.parentElement.textContent.trim()]));
      for (const x of cheias) if (x.matches('.partida')) { n++; if (largo(x.querySelector('i')) < maior) maus.push(`${id}: a barra cortada de ${diz({ t: x.parentElement.textContent.trim() })} é menor que uma inteira`); } };
    const linha = $$('.reguas ol .linha', p); [0, 1].forEach((k) => pistas(linha.map((l) => $$('.pista', l)[k])));
    pistas($$('.cifras .pista', p)); pistas($$('.citados .pista', p));
    compara($$('.colunas .par > span:not(.duvida)', p).map((s) => [num(s.textContent), alto(s.querySelector('i')), s.closest('li').textContent.trim()]));
    compara($$('.regua > li', p).map((l) => { const t = [...l.querySelectorAll('.leve')].at(-1).textContent; return [num(t), (/ponta/.test(t) ? largo : alto)(l.querySelector('.desenho > *')), l.textContent.trim()]; }));
    $$('.fita', p).forEach((f) => { const q = $$('.quanto', f.parentElement); compara($$('i', f).map((i, k) => [num(q[k].textContent), largo(i), q[k].parentElement.textContent.trim()])); });
    const fios = $$('.fio .fio__gente', p); compara(fios.map((f) => [parseFloat((/([\d,]+)\s+meses/.exec(f.textContent)?.[1] ?? '').replace(',', '.')), largo(f.querySelector('.fio__linhas')), f.parentElement.textContent.trim()]));
    fios.forEach((f) => { n++; if ($$('i', f).length !== Math.min(8, num(f.textContent))) maus.push(`${id}: ${diz({ t: f.parentElement.textContent.trim() })} tem ${$$('i', f).length} linhas de gente`); });
    return { maus, n };
  }

  /** A mesa inteira: painel sobre painel, coisa solta em cima de alguém, e a linha riscando texto. De longe só contam os títulos e as bolinhas. */
  function mesaToda() {
    const longe = document.querySelector('#mundo').classList.contains('longe'), maus = [], bolinha = (p) => { const s = getComputedStyle(p, '::before'), a = naChapa(caixa(p)), x = a.x0 + parseFloat(s.left), y = a.y0 + parseFloat(s.top); return { t: `número de ${p.id}`, de: p.id, x0: x, y0: y, x1: x + parseFloat(s.width), y1: y + parseFloat(s.height) }; };
    const panos = $$('.pano').flatMap((p) => (longe ? [{ t: `título de ${p.id}`, de: p.id, ...naChapa(caixa(p.querySelector('.titulo > span'))) }, bolinha(p)] : [{ t: p.id, de: p.id, ...naChapa(caixa(p)) }]));
    const tudo = [...panos, ...$$('.solto').filter((e) => e.style.display !== 'none').map((e) => ({ t: e.querySelector('use').getAttribute('href').slice(1), ...naChapa(caixa(e)) })), ...(longe ? $$('.ferramentas, .de-mentira, #abas').filter((e) => e.offsetWidth).map((e) => ({ t: e.className || e.id, ...naChapa(caixa(e)) })) : [])];
    tudo.forEach((a, i) => tudo.slice(0, i).forEach((b) => { if ((!a.de || a.de !== b.de) && cruza(a, b, 3)) maus.push(`${a.t} em cima de ${b.t}`); }));
    const l = (longe ? $$('.titulo > span') : [document.querySelector('#mundo')]).flatMap(linhas).map(miolo).map(naChapa);
    for (const f of $$('#costura .fio-1')) for (let d = 0, n = f.getTotalLength(); d < n; d += 6) { const q = f.getPointAtLength(d), a = l.find((b) => q.x > b.x0 && q.x < b.x1 && q.y > b.y0 && q.y < b.y1); if (a) maus.push(`a linha risca ${diz(a)}, em ${a.e.closest('.pano').id}`); }
    return [...new Set(maus)];
  }
  /** A peça inteira é o botão: o meio dela tem de abrir o cartão dela. */
  const alvos = (id) => $$('.peca[data-id]', document.getElementById(id)).filter((p) => p.offsetWidth).filter((p) => { const r = p.getBoundingClientRect(), e = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2), dele = e?.closest('.peca'); return e?.closest('.abre')?.dataset.peca !== p.dataset.id && !(dele !== p && p.contains(dele)); }).map((p) => `${id}: o meio de ${diz({ t: p.textContent.trim() })} não abre o cartão dela`);

  /** A cor de cada linha, para comparar com o que está atrás dela na foto da tela. */
  function tintas(onde) {
    const t = document.createElement('canvas').getContext('2d', { willReadFrequently: true }), sabe = new Map();
    const cor = (e) => { if (sabe.has(e)) return sabe.get(e); t.clearRect(0, 0, 1, 1); t.fillStyle = getComputedStyle(e).webkitTextFillColor; t.fillRect(0, 0, 1, 1); const [r, g, b, a] = t.getImageData(0, 0, 1, 1).data; let o = a / 255; for (let p = e; p; p = p.parentElement) o *= +getComputedStyle(p).opacity; sabe.set(e, [r, g, b, o]); return sabe.get(e); };
    // só o que está à vista: nem rolado para fora de uma folha, nem embaixo de uma barra
    const aVista = (a) => { for (let e = a.e.parentElement; e; e = e.parentElement) if (getComputedStyle(e).overflowY !== 'visible' || e === document.body) { const c = e === document.body ? { x0: 0, y0: 0, x1: innerWidth, y1: innerHeight } : caixa(e); a = { ...a, y0: Math.max(a.y0, c.y0), y1: Math.min(a.y1, c.y1), x0: Math.max(a.x0, c.x0), x1: Math.min(a.x1, c.x1) }; } const em = a.x1 > a.x0 && a.y1 > a.y0 && document.elementFromPoint((a.x0 + a.x1) / 2, (a.y0 + a.y1) / 2)?.closest('#abas, .canto, #folha, .folha__topo'); return em === false || (em && !em.contains(a.e)) ? [] : [a]; };
    return linhas(onde).map(miolo).flatMap(aVista).map((a) => ({ t: `${a.e.closest('.pano')?.id ?? (a.e.closest('[id]')?.id || onde)}: ${diz(a)}`, cor: cor(a.e), x0: a.x0, y0: a.y0, x1: a.x1, y1: a.y1 }));
  }
  /** Some só com as letras; o fundo delas continua. */
  function apaga(sim) { document.getElementById('sem-letra')?.remove(); if (sim) document.head.insertAdjacentHTML('beforeend', '<style id="sem-letra">*, *::before, *::after { -webkit-text-fill-color: transparent !important; text-shadow: none !important; text-decoration: none !important; caret-color: transparent !important; transition: none !important; }</style>'); }

  /** Celular: alvo menor que o dedo. No mapa vale o vizinho mais perto (quadro.js), e por isso ele fica de fora. */
  const dedos = () => $$('#mundo :is(button, a, summary), #abas a, .ferramentas button, #marcadas-topo button').filter((e) => e.offsetWidth && !escondido(e) && !e.closest('.mapa')).flatMap((e) => { const r = (e.matches('.abre') ? e.closest('.peca') ?? e : e).getBoundingClientRect(); return r.width < 43.5 || r.height < 43.5 ? `${e.closest('.pano')?.id ?? 'barra'}: ${diz({ t: e.textContent.trim() || e.ariaLabel || e.id })} tem ${Math.round(r.width)} por ${Math.round(r.height)} px` : []; });
  /** As fileiras que andam de lado no celular. */
  const filas = () => $$('#mundo *').filter((e) => /auto|scroll/.test(getComputedStyle(e).overflowX) && e.scrollWidth > e.clientWidth + 40);
  /** O mapa e a régua ficam de fora: o risco deles sai pela beira e já diz que há mais. */
  const semBeira = () => filas().filter((e) => !e.matches('.mapa-janela, .regua') && ![...e.children].some((c) => { const r = c.getBoundingClientRect(); return r.left < innerWidth - 12 && r.right > innerWidth + 2; })).map((e) => `${e.closest('.pano').id}: a fileira "${e.className}" não mostra a beira do próximo, e ninguém descobre que ela anda`);
  const repetido = (l) => l.some((x, i) => l.indexOf(x) !== i);
  /** Abre todos os cartões, um por um. */
  function cartoes() {
    const f = document.querySelector('#folha'), maus = [], ids = Object.keys(DADOS.pecas);
    for (const id of ids) {
      const b = document.createElement('button'); b.dataset.peca = id; document.body.append(b); b.click(); b.remove(); const mau = (m) => maus.push(`cartão ${id}: ${m}`);
      if (f.scrollWidth > f.clientWidth + 1) mau('passa da largura'); if (repetido($$('h3', f).map((h) => h.textContent.trim()))) mau('repete título de bloco'); if (/undefined|\bnull\b|\bNaN\b|\[object/.test(f.innerText)) mau('mostra um valor vazio');
      if (!f.querySelector('.folha__linha')?.textContent.trim()) mau('não tem linha'); for (const a of $$('.elos a', f)) if (!/^https?:/.test(a.getAttribute('href')) || !a.parentElement.querySelector('.quando').textContent.trim()) mau(`fonte sem endereço ou sem data: ${a.textContent.trim()}`);
    }
    f.querySelector('.fechar')?.click(); return { maus, n: ids.length };
  }
  // imagem de fora que não abriu nem no endereço inteiro (o reduzido falhar é normal: a página tenta o outro)
  const mortas = []; addEventListener('error', (e) => { if (e.target instanceof HTMLImageElement && !e.target.dataset.reserva) mortas.push(e.target.src); }, true);
  window.MEDE = { painel, desenho, mesaToda, alvos, tintas, apaga, dedos, filas, semBeira, cartoes, mortas, cruza, dentro, caixa, naChapa, linhas };
}
