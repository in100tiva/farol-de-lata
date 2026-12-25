'use strict';
/* O quadro na tela. montar.mjs já escreveu as seções; daqui para a frente:
   1. põe os painéis na mesa, em fileiras, e passa a linha de um para o outro
   2. move a câmera (em janela pequena a página rola, sem câmera)
   3. abre o cartão da peça, a busca, a lista de fontes e o filtro de marcadas
   Mexeu aqui? Rode "node montar.mjs": a página usa a cópia que está dentro do index.html. */
(() => {
  const D = window.DADOS, P = D.pecas, raiz = document.documentElement;
  const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
  // a mesma limpeza de secoes.mjs: escapa e segura número e unidade na mesma linha
  const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c])).replace(/(\d) (mil|milhão|milhões|cm|mm|m|km\/h|s|min|h|meses|pessoas?|pontos)(?![\wÀ-ú])/g, '$1\u00a0$2').replace(/(R\$|US\$) (?=\d)/g, '$1\u00a0');
  const semAcento = (s) => String(s ?? '').normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  const ic = (n, classe = '') => `<svg class="ic ${classe}" aria-hidden="true"><use href="#i-${n}"/></svg>`;
  const EMBLEMA = '<svg class="emblema" aria-hidden="true"><use href="#emblema"/></svg>';
  const preso = (min, v, max) => Math.max(min, Math.min(max, v));

  const mesa = $('#mesa'), mundo = $('#mundo'), panos = $$('.pano'), abas = $$('#abas a'), barra = $('#abas');
  const dica = $('#dica'), folha = $('#folha'), aviso = $('#aviso'), topoMarcadas = $('#marcadas-topo'), ferramentas = $('.canto');
  // Daqui para cima é mesa; abaixo, página que rola. Só aqui: quadro.css obedece à classe na-mesa.
  const MESA = matchMedia('(min-width: 900px) and (min-height: 480px)'), calma = matchMedia('(prefers-reduced-motion: reduce)');

  // Imagem que não veio: tenta o endereço inteiro; se nem ele, fica o cartaz que já mora atrás dela.
  const deFora = () => $$('.de-fora img', mundo);
  let faltou = 0, avisei = false;
  const falhou = (img) => { const r = img.dataset.reserva, caixa = img.closest('.de-fora'); if (r) { img.removeAttribute('data-reserva'); img.src = r; return; } if (!caixa) return; const dentro = mundo.contains(img); img.remove(); caixa.classList.add('nao-abriu'); if (dentro && ++faltou === 3) semInternet(); };
  function semInternet() { if (avisei || !deFora().length && !faltou || deFora().some((i) => i.naturalWidth)) return; avisei = true; avisa('As fotos dos outros jogos vêm da internet e não abriram aqui. As lições continuam todas na mesa.', 9000); }

  // ---------------------------------------------------------------- 1. a mesa

  const VAO = 170, ENTRE = 210; // espaço entre dois painéis e entre duas fileiras
  const lugar = {};             // id do painel -> retângulo na mesa
  let BORDA = { x0: 0, y0: 0, x1: 1, y1: 1 }, fileiras = [];
  const PARTES = {};            // aba -> painéis dela, em ordem: a mesma tecla passa para o seguinte
  for (const p of panos) (PARTES[p.dataset.aba] ??= []).push(p.id);
  const mae = (id) => Object.keys(PARTES).find((k) => PARTES[k].includes(id)) || id;

  /** Palavra comprida não vaza da coluna do título: a letra encolhe até ela caber. */
  const cabeTitulo = () => $$('.pano .titulo').forEach((t) => { t.style.fontSize = ''; const k = t.clientWidth / t.scrollWidth; if (k < 0.995) t.style.fontSize = `${Math.floor(parseFloat(getComputedStyle(t).fontSize) * k)}px`; });
  /** Mede os painéis e os põe em fileiras, na ordem de leitura, para a mesa inteira ficar deitada como a tela. */
  function dispoe() {
    cabeTitulo();
    const c = panos.map((p) => ({ p, id: p.id, aba: p.dataset.aba, w: p.offsetWidth, h: p.offsetHeight })), n = c.length;
    const larg = (de, ate) => c.slice(de, ate).reduce((s, x) => s + x.w, VAO * (ate - de - 1)), alto = (de, ate) => Math.max(...c.slice(de, ate).map((x) => x.h));
    // para cada número de fileiras, a divisão mais igual; quebrar no meio de uma seção custa mais
    const divide = (k) => { const media = larg(0, n) / k, melhor = Array.from({ length: k + 1 }, () => Array(n + 1).fill(null)); melhor[0][0] = { custo: 0, cortes: [] };
      for (let f = 1; f <= k; f++) for (let ate = f; ate <= n; ate++) for (let de = f - 1; de < ate; de++) { const a = melhor[f - 1][de]; if (!a) continue;
        const custo = a.custo + ((larg(de, ate) - media) / media) ** 2 + (de && c[de].aba === c[de - 1].aba ? 0.02 : 0); if (!melhor[f][ate] || custo < melhor[f][ate].custo) melhor[f][ate] = { custo, cortes: [...a.cortes, [de, ate]] }; }
      return melhor[k][n].cortes; };
    const feio = (l) => Math.abs(Math.log((Math.max(...l.map((f) => larg(...f))) + 280) / (l.reduce((s, f) => s + alto(...f), ENTRE * (l.length - 1)) + 230) / 1.8));
    const linhas = Array.from({ length: Math.min(n, 6) }, (_, i) => divide(i + 1)).reduce((a, b) => (feio(b) < feio(a) ? b : a)), W = Math.max(...linhas.map((f) => larg(...f)));
    let y = 0; fileiras = linhas.map(([de, ate], f) => {
      const l = c.slice(de, ate), sobra = W - larg(de, ate), vao = VAO + Math.min(120, (sobra / Math.max(1, l.length)) * 0.5), resto = sobra - (vao - VAO) * (l.length - 1), H = alto(de, ate);
      let x = Math.round(resto * (!f ? 0 : f === linhas.length - 1 ? 0.5 : f % 2 ? 0.3 : 0.62));
      const deX = x; l.forEach((r, i) => { const desce = ((i * 7 + f * 3) % 4) * 9 - 12 + Math.max(0, H - r.h - 60) * 0.2; lugar[r.id] = { x: Math.round(x), y: Math.round(y + desce), w: r.w, h: r.h, tw: $('.titulo > span', r.p).offsetWidth }; for (const k of 'xy') r.p.style.setProperty(`--${k}`, `${lugar[r.id][k]}px`); x += r.w + vao; });
      const linha = { ids: l.map((r) => r.id), y, h: H, x0: deX, x1: x - vao }; y += H + ENTRE; return linha;
    });
    const todos = Object.entries(lugar).filter(([id]) => id !== 'tudo').map(([, r]) => r);
    BORDA = { x0: Math.min(...todos.map((r) => r.x)) - 290, y0: Math.min(...todos.map((r) => r.y)) - 110, x1: Math.max(...todos.map((r) => r.x + r.w)) + 130, y1: Math.max(...todos.map((r) => r.y + r.h)) + 60 };
    lugar.tudo = { x: BORDA.x0, y: BORDA.y0, w: BORDA.x1 - BORDA.x0, h: BORDA.y1 - BORDA.y0, topo: 60 }; // de longe, os botões ficam acima da mesa
    larga(W);
  }

  /** O que ficou largado na mesa vai para onde sobrou lugar: as pontas das fileiras e embaixo de painel baixo. */
  function larga(W) {
    const vagas = fileiras.flatMap((f) => [{ x: 0, y: f.y, w: f.x0 - 150, h: f.h }, { x: f.x1 + 90, y: f.y, w: W - f.x1 - 90, h: f.h }, ...f.ids.map((id) => { const r = lugar[id]; return { x: r.x + r.w * 0.35, y: r.y + r.h + 50, w: r.w * 0.6, h: f.y + f.h - r.y - r.h - 30 }; })]);
    const soltos = $$('.solto', mundo).map((el) => ({ el, w: +el.getAttribute('width'), h: +el.getAttribute('height') }));
    for (const s of soltos.toSorted((a, b) => b.w * b.h - a.w * a.h)) {
      const v = vagas.filter((q) => q.w > s.w + 30 && q.h > s.h + 20).sort((a, b) => b.w * b.h - a.w * a.h)[0]; s.el.style.display = v ? '' : 'none'; if (!v) continue;
      s.el.style.left = `${v.x + (v.w - s.w) / 2}px`; s.el.style.top = `${v.y + (v.h - s.h) / 2}px`; vagas.splice(vagas.indexOf(v), 1);
    }
  }

  /** De longe só se leem os títulos: eles crescem até a bolinha do vizinho deixar; os de duas linhas, até a beira da coluna deles. O do primeiro painel, que é a resposta, sai o maior de todos. */
  const cresce = (p, i) => { const r = lugar[p.id], v = lugar[panos[i + 1]?.id], cabe = i && !umaLinha(p) ? $('.titulo', p).offsetWidth : v?.x > r.x ? v.x - r.x - 185 : r.w + 60; return Math.min(i ? 1.5 : 1.8, cabe / r.tw); };
  const umaLinha = (p) => { const t = $('.titulo', p); return t.offsetHeight < parseFloat(getComputedStyle(t).lineHeight) * 1.5; };
  /** A linha que atravessa a mesa: sai da última letra de cada título, entra no painel seguinte e, no fim da fileira, volta por baixo. */
  function costura() {
    const svg = $('#costura'), longe = mundo.classList.contains('longe'), d = { linha: '', nosso: '' }, n1 = Math.round;
    const nos = panos.map((p, i) => { const r = lugar[p.id], uma = umaLinha(p), k = cresce(p, i), h = $('.titulo', p).offsetHeight; p.style.setProperty('--cresce', k);
      return { r, y: n1(r.y + (uma ? h * (longe ? 1 - k / 2 : 0.5) : 50) + 3), sai: n1(uma ? r.x + r.tw * (longe ? k : 1) + 26 : r.x + r.w + 26), entra: n1(r.x - (longe ? 158 : 34)) }; });
    nos.slice(0, -1).forEach((a, i) => {
      const b = nos[i + 1], x0 = Math.max(a.sai, a.r.x + a.r.w), meio = n1(fileiras.find((l) => l.ids.includes(panos[i].id)).y + fileiras.find((l) => l.ids.includes(panos[i].id)).h + ENTRE * 0.44), aqui = `M${a.sai} ${a.y}H${x0}`;
      d[panos[i].dataset.aba === 'jogo' && panos[i + 1].dataset.aba === 'jogo' ? 'nosso' : 'linha'] += aqui + (b.r.x > a.r.x ? `C${x0 + 46} ${a.y} ${b.entra - 46} ${b.y} ${b.entra} ${b.y}` : `c110 0 110 ${meio - a.y} 0 ${meio - a.y}H${b.entra}c-110 0-110 ${b.y - meio} 0 ${b.y - meio}`);
    });
    const t = lugar.tudo; svg.style.cssText = `left:${t.x}px;top:${t.y}px;width:${t.w}px;height:${t.h}px`; svg.setAttribute('viewBox', `${t.x} ${t.y} ${t.w} ${t.h}`);
    // até três traços, um por cima do outro: é o tema que diz a cor, a largura e o tracejado de cada um
    svg.innerHTML = [1, 2, 3].map((k) => `<path class="fio-${k}" d="${d.linha}"/>${d.nosso ? `<path class="fio-${k} nosso" d="${d.nosso}"/>` : ''}`).join('');
  }

  // ---------------------------------------------------------------- 2. câmera

  const cam = { x: 0, y: 0, s: 1 };
  let quadro = 0, parou = 0;
  /** O espaço que sobra entre os botões de cima e as abas. Em janela baixa eles encostam na beira. */
  const folga = () => { const baixa = innerHeight < 700; return { x: innerWidth >= 1272 ? 48 : 24, t: baixa ? 4 : 14, b: innerHeight - barra.getBoundingClientRect().top + (baixa ? 6 : 8) }; };
  const prende = (c) => { // a mesa nunca foge da tela
    const w = innerWidth / c.s, h = innerHeight / c.s, x = preso(BORDA.x0 - w * 0.4, -c.x / c.s, BORDA.x1 - w * 0.6), y = preso(BORDA.y0 - h * 0.4, -c.y / c.s, BORDA.y1 - h * 0.6);
    c.x = -x * c.s; c.y = -y * c.s; return c;
  };
  /** Câmera que mostra o retângulo inteiro, acima das abas. Se o título passaria por baixo das ferramentas, desce o painel. */
  function enquadra(r) {
    const f = folga(), por = (t) => { const h = innerHeight - t - f.b, s = Math.min((innerWidth - f.x * 2) / r.w, h / r.h, r.max || 1.5); return { s, x: innerWidth / 2 - (r.x + r.w / 2) * s, y: t + (h - r.h * s) / 2 - r.y * s }; };
    const c = por(r.topo || f.t), b = ferramentas.getBoundingClientRect(); return r.tw && c.x + (r.x + r.tw) * c.s > b.left - 16 && c.y + r.y * c.s < b.bottom + 4 ? por(b.bottom + 8) : c;
  }
  const leitura = () => enquadra({ x: 0, y: 0, w: 1360, h: 640 }).s; // a escala em que se lê um painel comum
  const limite = (s) => preso(enquadra(lugar.tudo).s * 0.8, s, 5);
  const pinta = () => { quadro = 0; mundo.style.transform = `translate(${cam.x}px,${cam.y}px) scale(${cam.s})`; };

  const PRIMEIRO = panos[0].id;
  let onde = PRIMEIRO;      // o painel do endereço e da aba acesa
  let encaixe = onde;       // o painel enquadrado por inteiro; null depois que a pessoa mexe na mesa
  let centro = null;        // o ponto da mesa no meio da tela e a escala perto da de leitura, para sobreviver à mudança de janela
  let junto = null, deOnde = null; // o lugar das marcadas reunidas; a câmera de antes do filtro
  const endereco = (id) => { try { history.replaceState(history.state, '', `#${id}`); } catch { /* file:// às vezes recusa */ } };

  /** O Tab seguinte entra na primeira peça do painel aberto. Não tira o foco de quem já está em um botão. */
  const comecaDaqui = () => { const a = document.activeElement; if (!a || a === document.body || a.matches('.pano')) panos.find((p) => p.id === onde)?.focus({ preventScroll: true }); };
  /** Enquanto anda, a mesa vira uma folha só (rápido). Ao parar, o texto é redesenhado nítido. */
  const mexe = () => { encaixe = null; mundo.classList.add('andando'); escondeDica(); clearTimeout(parou); parou = setTimeout(pousa, 140); if (!quadro) quadro = requestAnimationFrame(pinta); };
  function pousa() {
    const longe = !junto && cam.s < leitura() * 0.55, mudou = mundo.classList.contains('longe') !== longe;
    mundo.classList.remove('andando'); if (mudou) { mundo.classList.toggle('longe', longe); costura(); }
    if (junto) { marcaAba(''); return; }
    const v = vista(); marcaAba(v); if (v !== onde) { onde = v; endereco(v); comecaDaqui(); }
    centro = { x: (innerWidth / 2 - cam.x) / cam.s, y: (innerHeight / 2 - cam.y) / cam.s, perto: cam.s / leitura() };
  }

  // O único movimento coreografado: a câmera recua, atravessa a mesa e pousa (van Wijk e Nuij, 2003).
  let voo = 0, alvo = null; // para onde a câmera está indo: o passo do zoom soma sobre ele, e não sobre o meio do caminho
  const cancela = () => { cancelAnimationFrame(voo); voo = 0; alvo = null; };
  function vai(destino, depois) {
    cancela(); escondeDica();
    const chega = () => { voo = 0; alvo = null; Object.assign(cam, destino); pinta(); pousa(); depois?.(); };
    if (calma.matches || document.hidden) { chega(); return; }
    const olho = (c) => [(innerWidth / 2 - c.x) / c.s, (innerHeight / 2 - c.y) / c.s, innerWidth / c.s], [ax, ay, aw] = olho(cam), [bx, by, bw] = olho(destino);
    const rho = 1.15, dx = bx - ax, dy = by - ay, d2 = dx * dx + dy * dy, d1 = Math.sqrt(d2);
    let S, em;
    if (d1 < 1) { S = Math.log(bw / aw) / rho; em = (t) => [ax + t * dx, ay + t * dy, aw * Math.exp(rho * t * S)]; S = Math.abs(S) < 1e-3 ? 0 : S; } else {
      const r2 = rho * rho, b0 = (bw * bw - aw * aw + r2 * r2 * d2) / (2 * aw * r2 * d1), b1 = (bw * bw - aw * aw - r2 * r2 * d2) / (2 * bw * r2 * d1), r0 = Math.log(Math.sqrt(b0 * b0 + 1) - b0), r1 = Math.log(Math.sqrt(b1 * b1 + 1) - b1), ch = Math.cosh(r0);
      S = (r1 - r0) / rho;
      em = (t) => { const s = t * S, u = (aw / (r2 * d1)) * (ch * Math.tanh(rho * s + r0) - Math.sinh(r0)); return [ax + u * dx, ay + u * dy, (aw * ch) / Math.cosh(rho * s + r0)]; };
    }
    if (!S) { chega(); return; }
    alvo = destino;
    const dura = preso(480, Math.abs(S) * 420, 950), t0 = performance.now(), leva = (t) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);
    // recuando até a mesa inteira, a folha pronta obrigaria o navegador a desenhar tudo no tamanho de leitura, e a tela parava meio segundo: esse voo vai sem ela
    mundo.classList.toggle('andando', destino.s >= leitura() * 0.55); clearTimeout(parou);
    const passo = (agora) => {
      const t = Math.min(1, (agora - t0) / dura); if (t === 1) { chega(); return; }
      const [x, y, w] = em(leva(Math.max(0, t))), s = innerWidth / w; cam.s = s; cam.x = innerWidth / 2 - x * s; cam.y = innerHeight / 2 - y * s; pinta(); voo = requestAnimationFrame(passo);
    };
    voo = requestAnimationFrame(passo);
  }

  /** Leva a um painel. O foco vai junto: o Tab seguinte entra na primeira peça dele. */
  function pula(id, seco) {
    if (id !== 'tudo' && !panos.some((p) => p.id === id)) return;
    if (!folha.hidden && history.state?.folha) { fecha(true, () => pula(id, seco)); return; } // no celular o cartão tem lugar no histórico: sai dele primeiro
    fecha(true);
    const pano = panos.find((p) => p.id === id);
    if (!MESA.matches) { if (!pano) return; onde = id; endereco(id); if (!seco) pano.focus({ preventScroll: true }); pano.scrollIntoView({ behavior: calma.matches || seco ? 'auto' : 'smooth', block: 'start' }); return; }
    if (junto) filtra(false, true); // escolher uma seção sai do filtro
    onde = encaixe = id; endereco(id);
    if (seco) { cancela(); escondeDica(); Object.assign(cam, enquadra(lugar[id])); pinta(); pousa(); } else { (pano || document.activeElement)?.focus?.({ preventScroll: true }); vai(enquadra(lugar[id])); }
  }
  const escolhe = (aba) => { const l = PARTES[aba], i = l && MESA.matches && encaixe === onde ? l.indexOf(onde) : -1; pula(l ? l[(i + 1) % l.length] : aba); };

  /** Painel que está no meio da tela; de longe, "tudo". */
  function vista() {
    if (cam.s < leitura() * 0.55) return 'tudo';
    const cx = (innerWidth / 2 - cam.x) / cam.s, cy = (innerHeight / 2 - cam.y) / cam.s;
    return panos.reduce((m, { id }) => { const r = lugar[id], d = Math.hypot((r.x + r.w / 2 - cx) / r.w, (r.y + r.h / 2 - cy) / r.h); return d < m[1] ? [id, d] : m; }, ['', Infinity])[0];
  }
  function marcaAba(v) {
    for (const a of abas) { const aba = a.dataset.aba, sim = aba === mae(v), l = PARTES[aba]; if (sim) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); if (l?.length > 1) a.dataset.parte = sim && MESA.matches ? `${l.indexOf(v) + 1} de ${l.length}` : ''; }
  }
  // Na página que rola, a aba e o endereço acompanham a seção que está no meio da tela.
  const olheiro = new IntersectionObserver((es) => {
    const e = es.find((x) => x.isIntersecting); if (!e || MESA.matches) return;
    $$('img', e.target).forEach((i) => { i.loading = 'eager'; }); // a fila que anda de lado já vem pronta
    onde = e.target.id; marcaAba(onde); endereco(onde); const a = $('[aria-current]', barra); barra.scrollTo({ left: a.offsetLeft - (barra.clientWidth - a.offsetWidth) / 2, behavior: calma.matches ? 'auto' : 'smooth' });
  }, { rootMargin: '-45% 0px -54%' });

  const aproxima = (f, x = innerWidth / 2, y = innerHeight / 2) => { const s = limite(cam.s * f), k = s / cam.s; cam.x = x - (x - cam.x) * k; cam.y = y - (y - cam.y) * k; cam.s = s; prende(cam); mexe(); };
  const arrasta = (dx, dy) => { cam.x += dx; cam.y += dy; prende(cam); mexe(); };
  const passoZoom = (f) => { const c = alvo || cam, s = limite(c.s * f), k = s / c.s, w = innerWidth / 2, h = innerHeight / 2; encaixe = null; vai(prende({ s, x: w - (w - c.x) * k, y: h - (h - c.y) * k })); };

  // Ponteiros: um arrasta, dois aproximam. Clique que não andou 5 px continua sendo clique.
  const dedos = new Map();
  let andou = 0, segurou = false, porMouse = false, ponta = [0, 0]; // se o último gesto foi do mouse, e onde ele parou: a mesa que anda embaixo do mouse parado não conta
  mesa.addEventListener('pointerdown', (e) => {
    if (!MESA.matches || e.button > 1) return;
    cancela(); dedos.set(e.pointerId, { x: e.clientX, y: e.clientY }); if (dedos.size === 1) { andou = 0; segurou = false; }
  });
  addEventListener('pointermove', (e) => {
    if (e.pointerType === 'mouse' && (e.clientX !== ponta[0] || e.clientY !== ponta[1])) { ponta = [e.clientX, e.clientY]; porMouse = true; }
    const d = dedos.get(e.pointerId); if (!d) return;
    const dx = e.clientX - d.x, dy = e.clientY - d.y;
    if (dedos.size === 1) {
      andou = Math.max(andou, Math.hypot(dx, dy));
      if (!segurou) { if (andou < 5) return; segurou = true; mesa.classList.add('pegando'); try { mesa.setPointerCapture(e.pointerId); } catch { /* ponteiro já solto */ } }
      arrasta(dx, dy);
    } else {
      const outro = [...dedos].find(([k]) => k !== e.pointerId)[1], antes = Math.hypot(d.x - outro.x, d.y - outro.y), agora = Math.hypot(e.clientX - outro.x, e.clientY - outro.y);
      segurou = true; cam.x += dx / 2; cam.y += dy / 2; if (antes > 0) aproxima(agora / antes, (e.clientX + outro.x) / 2, (e.clientY + outro.y) / 2);
    }
    d.x = e.clientX; d.y = e.clientY;
  });
  const solta = (e) => { if (dedos.delete(e.pointerId) && !dedos.size) mesa.classList.remove('pegando'); };
  addEventListener('pointerup', solta); addEventListener('pointercancel', solta);
  addEventListener('click', (e) => { if (segurou && mesa.contains(e.target)) { e.stopPropagation(); e.preventDefault(); } segurou = false; }, true);
  mesa.addEventListener('dragstart', (e) => e.preventDefault());

  // Roda do mouse aproxima no ponteiro; dois dedos no trackpad deslizam; pinça chega como ctrl + roda.
  let tipo = '', ultima = 0;
  mesa.addEventListener('wheel', (e) => {
    if (!MESA.matches) return;
    e.preventDefault(); cancela();
    const agora = performance.now();
    if (agora - ultima > 180) { const w = Math.abs(e.wheelDeltaY || 0); tipo = e.deltaMode || (!e.deltaX && w >= 120 && w % 120 === 0) || (!e.deltaX && Math.abs(e.deltaY) >= 100) ? 'roda' : 'dedos'; }
    ultima = agora;
    const linha = e.deltaMode === 1 ? 32 : 1, dy = preso(-240, e.deltaY * linha, 240);
    if (e.ctrlKey) aproxima(Math.exp(-dy * (Math.abs(dy) >= 100 ? 0.0022 : 0.01)), e.clientX, e.clientY);
    else if (tipo === 'roda') aproxima(Math.exp(-dy * 0.0022), e.clientX, e.clientY);
    else arrasta(-e.deltaX * linha, -dy);
  }, { passive: false });
  // Chegar numa peça com Tab leva a câmera, não a barra de rolagem; a etiqueta espera a câmera pousar.
  mesa.addEventListener('scroll', () => { if (MESA.matches) mesa.scrollTo(0, 0); });
  mesa.addEventListener('focusin', (e) => {
    const pano = e.target.closest('.pano'); if (e.target === pano || !e.target.matches(':focus-visible')) return; porMouse = false;
    const el = e.target.closest('.peca'), etiqueta = () => { if (el && e.target === document.activeElement) mostraDica(el); };
    if (MESA.matches && pano) {
      mesa.scrollTo(0, 0);
      const r = (el || e.target).getBoundingClientRect();
      if (mundo.classList.contains('longe') || r.left < 0 || r.top < 0 || r.right > innerWidth || r.bottom > innerHeight - folga().b) { if (!junto) encaixe = pano.id; vai(enquadra(junto || lugar[pano.id]), etiqueta); return; }
    }
    etiqueta();
  });

  // ---------------------------------------------------------------- 3. etiqueta, marcadas, cartão, busca, fontes

  let espera = 0, dono = null;
  function escondeDica() { clearTimeout(espera); if (!dica.hidden) dica.hidden = true; }
  /** Ao lado da peça, onde houver lugar; em cima se não houver. Nunca embaixo, para não cobrir a próxima. No mapa ela abre do lado de fora, para não tapar vizinho. Linha de tabela atravessa o painel: a dela abre em cima, onde o mouse está. */
  function mostraDica(el) {
    const id = el.dataset.id, l = P[id]?.h?.filter(Boolean); if (!l?.length || (!folha.hidden && folha.dataset.de === id)) return;
    dica.innerHTML = l.map((x) => `<span>${esc(x).replace(/\*([^*]+)\*/, '<b>$1</b>')}</span>`).join(''); dica.hidden = false;
    const r = el.getBoundingClientRect(), d = dica.getBoundingClientRect(), V = 12, fora = el.closest('.mapa')?.getBoundingClientRect().right;
    let x = (fora || r.right) + V, y = r.top + r.height / 2 - d.height / 2;
    if (x + d.width > innerWidth - V) x = r.left - V - d.width;
    if (x < V) { x = preso(V, r.left + r.width / 2 - d.width / 2, innerWidth - d.width - V); y = r.top - d.height - V; }
    if (el.matches('.linha, .fio, .cifra')) { x = preso(V, porMouse ? ponta[0] - d.width / 2 : r.left, innerWidth - d.width - V); y = r.top > d.height + V * 2 ? r.top - d.height - V : r.bottom + V; }
    dica.style.left = `${x}px`; dica.style.top = `${preso(V, y, innerHeight - folga().b - d.height)}px`;
  }
  mesa.addEventListener('pointerover', (e) => {
    if (e.pointerType !== 'mouse') return;
    const el = e.target.closest?.('.peca'); if (el === dono) return;
    dono = el; escondeDica(); if (el && !dedos.size) espera = setTimeout(() => mostraDica(el), 350);
  });
  mesa.addEventListener('pointerleave', () => { dono = null; escondeDica(); });
  mesa.addEventListener('focusout', escondeDica);

  // Marcadas ficam neste navegador; onde ele não deixa guardar, valem até fechar a página.
  const COFRE = `${D.cofre}:marcadas`;
  const marcadas = new Set((() => { try { return JSON.parse(localStorage.getItem(COFRE)) || []; } catch { return []; } })().filter((id) => P[id]));
  const filtrando = () => raiz.classList.contains('so-marcadas');
  const textoMarca = (id) => (marcadas.has(id) ? `Marcada, ${marcadas.size} no total` : 'Marcar');
  function pintaMarcadas() {
    // de onde a peça veio e o que o número dela mede: é o que se lê quando ela sai do lugar
    $$('.peca[data-id]').forEach((el) => { const id = el.dataset.id, sim = marcadas.has(id); el.classList.toggle('marcada', sim); if (sim) el.dataset.de = `${D.secoes[P[id].s]}${P[id].u ? `: ${P[id].u}` : ''}`; });
    $('#n-marcadas').textContent = marcadas.size;
  }
  function marca(id) {
    if (marcadas.has(id)) marcadas.delete(id); else marcadas.add(id);
    aviso.hidden = true;
    try { localStorage.setItem(COFRE, JSON.stringify([...marcadas])); } catch { /* sem armazenamento */ }
    pintaMarcadas(); if (filtrando()) filtra(marcadas.size > 0);
    const b = $('.marcar', folha); if (b && folha.dataset.de === id) { b.setAttribute('aria-pressed', marcadas.has(id)); $('span', b).textContent = textoMarca(id); }
  }
  // Na página, os textos compridos começam recolhidos.
  const recolhe = () => $$('details.recolhe').forEach((d) => { d.open = MESA.matches || (filtrando() && !!$('.marcada', d)); $('summary', d).tabIndex = MESA.matches ? -1 : 0; });
  function filtra(liga, fica) {
    if (liga && !marcadas.size) { avisa('Nada marcado ainda. Abra uma peça e toque em Marcar.'); return; }
    raiz.classList.toggle('so-marcadas', liga); topoMarcadas.hidden = !liga; $('#b-marcadas').setAttribute('aria-pressed', liga); recolhe();
    if (!MESA.matches) { if (liga) scrollTo(0, 0); return; }
    if (liga) { if (!junto) deOnde = { ...cam }; reune(); vai(enquadra(junto)); } else if (junto) { espalha(); if (!fica) vai(deOnde); }
  }
  function espalha() { $$('.junta', mundo).forEach((el) => { el.classList.remove('junta'); el.style.transform = ''; }); junto = null; }
  /** Na mesa, as marcadas vêm para perto umas das outras. Cada uma aparece uma vez, no maior tamanho que tem. */
  function reune() {
    espalha(); cancela(); mundo.classList.remove('longe'); pinta();
    const maior = {}, V = 40, ROTULO = 34, MIN = 250; // o rótulo de onde ela veio pede um lugar em cima e uma largura mínima
    for (const el of $$('.marcada', mundo)) {
      const r = el.getBoundingClientRect(), p = { el, x: (r.left - cam.x) / cam.s, y: (r.top - cam.y) / cam.s, w: r.width / cam.s, h: r.height / cam.s }, m = maior[el.dataset.id];
      if (p.w && !el.parentElement.closest('.marcada') && !(m && m.w * m.h > p.w * p.h)) maior[el.dataset.id] = p;
    }
    const l = Object.values(maior).sort((a, b) => b.h - a.h), larg = (p) => Math.max(p.w, P[p.el.dataset.id].u ? MIN * 1.7 : MIN), maisLarga = Math.max(...l.map(larg));
    // em fileiras, da mais alta para a mais baixa; das larguras testadas, fica a que deixa tudo maior na tela
    const poe = (teto) => { let x = 0, y = 0, alto = 0, w = 0; for (const p of l) { if (x && x + larg(p) > teto) { x = 0; y += alto + V; alto = 0; } p.px = x; p.py = y + ROTULO; x += larg(p) + V; alto = Math.max(alto, p.h + ROTULO); w = Math.max(w, x - V); } return { x: 0, y: 0, w, h: y + alto + 24, topo: 92, max: 1.3 }; };
    const teto = Array.from({ length: 40 }, (_, i) => maisLarga + i * 100).reduce((m, v) => (enquadra(poe(v)).s > enquadra(poe(m)).s ? v : m));
    junto = poe(teto); junto.x = (BORDA.x0 + BORDA.x1 - junto.w) / 2; junto.y = (BORDA.y0 + BORDA.y1 - junto.h) / 2;
    for (const p of l) { p.el.classList.add('junta'); p.el.style.transform = `translate(${junto.x + p.px - p.x}px,${junto.y + p.py - p.y}px)`; }
  }
  let somem = 0;
  function avisa(t, ms = 4200) { aviso.textContent = t; aviso.hidden = false; clearTimeout(somem); somem = setTimeout(() => { aviso.hidden = true; }, ms); }

  // o desenho da seta anda grudado na última palavra
  const elo = ([titulo, url, quando, diz]) => `<li><a href="${esc(url)}" target="_blank" rel="noreferrer noopener">${esc(titulo).replace(/\S+$/, (fim) => `<span class="junto">${fim}${ic('sai')}</span>`)}</a> <span class="quando">${esc(quando)}</span>${diz ? `<p class="quando">${esc(diz)}</p>` : ''}</li>`;
  const NIVEL = { alta: ['Confiança alta', 3], media: ['Confiança média', 2], baixa: ['Confiança baixa', 1] };
  const ICONE = { Levamos: 'levamos', 'O que fazemos': 'levamos', 'Como lidar': 'levamos', 'No nosso jogo': 'levamos', Evitamos: 'corta', 'Não copiar': 'corta', 'Não fazer': 'corta' };
  const cabecaFolha = (titulo, extra = '') => `<header class="folha__topo"><h2 id="folha-titulo" class="folha__titulo">${esc(titulo)}</h2>${extra}<button type="button" class="botao so-icone fechar" aria-label="Fechar">${ic('fecha')}</button></header>`;
  const BOTOES = ['busca', 'fontes', 'teclas'];

  let volta = null, lista = null; // quem abriu o cartão; a lista de onde ele saiu, para poder voltar a ela
  function abreFolha(html, de, el, larga) {
    volta = el || document.activeElement; escondeDica();
    // no celular o cartão cobre a tela: o gesto de voltar fecha o cartão, não a página. Manual: senão o navegador rola até a âncora do endereço
    if (folha.hidden && !MESA.matches) try { history.scrollRestoration = 'manual'; history.pushState({ folha: true }, ''); } catch { /* file:// às vezes recusa */ }
    folha.innerHTML = html; folha.dataset.de = de; folha.classList.toggle('larga', !!larga);
    // do lado oposto ao da peça, para ela continuar à vista; a câmera não se mexe
    const r = el && mesa.contains(el) && (el.closest('.peca') || el).getBoundingClientRect(); folha.dataset.lado = r && r.left + r.width / 2 > innerWidth / 2 ? 'esq' : 'dir';
    folha.hidden = false; folha.scrollTop = 0; folha.focus({ preventScroll: true });
    for (const b of BOTOES) $(`#b-${b}`).setAttribute('aria-expanded', de === b);
  }
  const naTela = (el) => { const r = el.getBoundingClientRect(); return el.isConnected && r.width > 0 && r.right > 0 && r.bottom > 0 && r.left < innerWidth && r.top < innerHeight; };
  /** calado: quem fechou já sabe para onde vai o foco. */
  function fecha(calado, depois) {
    if (folha.hidden) return;
    folha.hidden = true; folha.innerHTML = ''; for (const b of BOTOES) $(`#b-${b}`).setAttribute('aria-expanded', 'false');
    if (history.state?.folha) { if (depois) addEventListener('popstate', depois, { once: true }); history.back(); }
    if (calado !== true && volta && naTela(volta)) volta.focus({ preventScroll: true }); volta = null;
  }
  addEventListener('popstate', () => { fecha(); setTimeout(() => { history.scrollRestoration = 'auto'; }); });

  /** As fotos da peça na mesa, copiadas para o cartão. A de fora troca para o tamanho inteiro. */
  function fotosDe(id) {
    const el = $$(`.peca[data-id="${id}"]`, mundo).find((e) => $('.foto', e)); if (!el) return '';
    return $$('.foto', el).filter((f) => f.closest('.peca') === el).map((f) => { const c = f.cloneNode(true), i = $('img', c); c.classList.remove('capa'); if (i) { i.loading = 'eager'; i.removeAttribute('style'); if (i.dataset.reserva) { i.src = i.dataset.reserva; i.removeAttribute('data-reserva'); } } return c.outerHTML; }).join('');
  }
  function abrePeca(id, el) {
    const p = P[id]; if (!p) return;
    const fotos = fotosDe(id), [conf, pontos] = NIVEL[p.c] || [], bloco = ([r, t]) => `<section><h3>${ICONE[r] ? ic(ICONE[r]) : ''}${esc(r)}</h3><p>${esc(t)}</p></section>`, d = (p.d || []).filter(([, v]) => v || v === 0), rodape = [p.cr, p.nota].filter(Boolean);
    abreFolha(`${cabecaFolha(p.t, lista ? `<button type="button" class="botao so-icone voltar" aria-label="Voltar">${ic('seta', 'vira')}</button>` : '')}
      <p class="folha__acoes"><button type="button" class="botao marcar" aria-pressed="${marcadas.has(id)}" data-marca="${id}">${ic('alfinete')}<span>${textoMarca(id)}</span></button>${p.go ? `<button type="button" class="botao" data-peca="${p.go}">${EMBLEMA}No nosso jogo: ${esc(P[p.go].t)}</button>` : ''}</p>
      ${p.g ? `<p class="folha__obra">${esc(p.g)}</p>` : ''}
      ${fotos ? `<figure>${fotos}${rodape.length ? `<figcaption>${rodape.map(esc).join(' ')}</figcaption>` : ''}</figure>` : ''}
      <p class="folha__linha">${p.n ? `<b>${esc(p.n)}</b> ` : ''}${esc(p.l)}</p>
      ${(p.p || []).filter(Boolean).map((t) => `<p>${esc(t)}</p>`).join('')}
      ${p.cores ? `<ul class="cores">${p.cores.map(([n, c]) => `<li><i style="background:${c}"></i>${esc(n)}<code>${c}</code></li>`).join('')}</ul>` : ''}
      ${p.passos ? `<ol class="passos">${p.passos.map(([t, r]) => `<li><b>${esc(t)}.</b> ${esc(r)}</li>`).join('')}</ol>` : ''}
      ${p.b.map(bloco).join('')}
      ${d.length ? `<dl class="dados">${d.map(([r, v]) => `<div><dt>${esc(r)}</dt><dd>${esc(v)}</dd></div>`).join('')}</dl>` : ''}
      ${!fotos && rodape.length ? `<p class="nota">${rodape.map(esc).join(' ')}</p>` : ''}
      ${p.nosso ? `<p class="conf">${EMBLEMA}Decidido por nós, em docs/desenho.md</p>` : conf ? `<p class="conf" data-n="${pontos}"><i></i><i></i><i></i>${conf}</p>` : ''}
      ${p.f.length ? `<section><h3>${p.f.length > 1 ? 'Fontes' : 'Fonte'}</h3><ul class="elos">${p.f.map(elo).join('')}</ul></section>` : ''}`, id, el);
  }
  const abreFontes = (el) => abreFolha(`${cabecaFolha('Fontes')}<p>Tudo foi lido até ${esc(D.lido)}. A data ao lado é a da página: publicação, última edição ou consulta.</p>${D.fontes.map((g) => `<details><summary>${esc(g.nome)} <span class="quando">${g.itens.length}</span></summary><ul class="elos">${g.itens.map(elo).join('')}</ul></details>`).join('')}`, 'fontes', el);
  const TECLAS = [[`1 a ${abas.length - 1}`, 'pulam de seção; repetir passa para a próxima parte'], ['Espaço', 'passa para o painel seguinte, como Page Down; com Shift, volta'], ['0', 'mostra a mesa inteira'], ['/', 'busca'], ['+ e \u2212', 'aproximam e afastam'], ['Setas', 'andam pela mesa'], ['Tab', 'passa de peça em peça, a partir da seção aberta'], ['Enter', 'abre o cartão da peça'], ['M', 'marca a peça em foco ou embaixo do mouse'], ['Esc', 'fecha o cartão e sai das marcadas']];
  const abreTeclas = (el) => abreFolha(`${cabecaFolha('Teclas')}<dl class="dados teclas">${TECLAS.map(([k, t]) => `<div><dt>${k}</dt><dd>${t}</dd></div>`).join('')}</dl><section><h3>Mouse e dedo</h3><p>Arraste para andar. A roda aproxima onde está o ponteiro. Na mesa inteira, clicar em um painel leva a ele. No trackpad, dois dedos deslizam e a pinça aproxima.</p></section>`, 'teclas', el);
  /** Lista que não cabe na mesa: montar.mjs a deixou pronta em um <template>. */
  function abreLista(id, el) { const t = $(`#lista-${id}`); abreFolha(`${cabecaFolha(t.dataset.titulo)}<p>${esc(t.dataset.linha)}</p>`, `lista-${id}`, el, true); folha.append(t.content.cloneNode(true)); pintaMarcadas(); }

  // Busca: sem acento e em qualquer ordem. Quem tem a palavra no título vem primeiro.
  const INDICE = Object.entries(P).map(([id, p]) => ({ id, titulo: semAcento(`${p.t} ${p.g || ''}`), tudo: semAcento([p.t, p.g, p.o, p.l, ...(p.p || []), ...p.b.flat(), ...(p.d || []).flat(), ...(p.passos || []).flat()].join(' ')) }));
  function acha(q) { const ps = semAcento(q).split(/\s+/).filter(Boolean); return ps.length ? INDICE.filter((x) => ps.every((w) => x.tudo.includes(w))).sort((a, b) => ps.every((w) => b.titulo.includes(w)) - ps.every((w) => a.titulo.includes(w))) : []; }
  function abreBusca(el, q = '') { abreFolha(`${cabecaFolha('Buscar')}<p><input type="search" id="q" aria-label="O que procurar" placeholder="jogo, regra, número…" autocomplete="off" spellcheck="false" value="${esc(q)}"></p><p id="q-conta" class="quando" role="status"></p><ul id="q-achados" class="achados"></ul>`, 'busca', el); mostraAchados(q); const c = $('#q'); c.focus({ preventScroll: true }); c.setSelectionRange(q.length, q.length); }
  function mostraAchados(q) {
    const l = acha(q), TETO = 30; $('#q').setAttribute('value', q); // o atributo é o que sobra quando se volta do cartão para cá
    $('#q-conta').textContent = !q.trim() ? `São ${INDICE.length} peças na mesa.` : l.length ? `${l.length} ${l.length > 1 ? 'peças' : 'peça'}${l.length > TETO ? `, as ${TETO} primeiras aqui` : ''}.` : 'Nada com essas palavras. Tente uma só.';
    $('#q-achados').innerHTML = l.slice(0, TETO).map(({ id }) => { const p = P[id]; return `<li><button type="button" data-peca="${id}"><b>${esc(p.t)}</b> <span class="quando">${esc([D.secoes[p.s], p.g].filter(Boolean).join(', '))}</span><span>${esc(p.l)}</span></button></li>`; }).join('');
  }
  folha.addEventListener('input', (e) => { if (e.target.id === 'q') mostraAchados(e.target.value); });
  /** Achou pela busca: a câmera vai até a peça, e o cartão abre do lado. */
  function leva(id) {
    const el = $$(`.peca[data-id="${id}"]`, mundo).find((e) => e.offsetWidth), pano = el?.closest('.pano');
    if (MESA.matches && pano) { if (junto) filtra(false, true); onde = encaixe = pano.id; endereco(onde); vai(enquadra(lugar[onde]), () => { el.classList.add('achada'); setTimeout(() => el.classList.remove('achada'), 2600); }); }
    return el;
  }

  // No mapa o alfinete também abre, e o dedo não precisa acertar a letra: vale o vizinho mais perto, a até 22 px.
  const pontos = $$('.ponto').map((el) => ({ el, em: el.dataset.em.split(',').map(Number) }));
  function maisPerto(e) {
    const m = !junto && e.target.closest('.mapa'); if (!m) return null;
    const r = m.getBoundingClientRect(), k = r.width / +m.dataset.w, x = (e.clientX - r.left) / k, y = (e.clientY - r.top) / k;
    const d = ({ em: [ax, ay, l, t, w, h] }) => k * Math.min(Math.hypot(x - ax, y - ay), Math.hypot(x - preso(l, x, l + w), y - preso(t, y, t + h)));
    const p = pontos.reduce((a, b) => (d(b) < d(a) ? b : a)); return d(p) <= 22 ? $('.abre', p.el) : null;
  }

  document.addEventListener('click', (e) => {
    // de longe ninguém lê a peça: o painel inteiro é o botão que leva a ele (quadro.css desliga as peças). Clique vindo do teclado tem detail 0
    const longe = e.detail && MESA.matches && !junto && mundo.classList.contains('longe') && mesa.contains(e.target) && e.target.closest('.pano'); if (longe) { e.preventDefault(); pula(longe.id); return; }
    const t = e.target.closest('button, a, summary') || maisPerto(e), alterna = (de, f) => { if (folha.dataset.de === de && !folha.hidden) fecha(); else { lista = null; f(t); } };
    if (!t) { if (!folha.hidden && mesa.contains(e.target)) fecha(); return; }
    if (t.tagName === 'SUMMARY') { if (MESA.matches && mesa.contains(t)) e.preventDefault(); return; }
    if (t.dataset.peca) {
      const dentro = folha.contains(t), achado = dentro && folha.dataset.de === 'busca';
      lista = dentro ? { html: folha.innerHTML, de: folha.dataset.de, larga: folha.classList.contains('larga'), desceu: folha.scrollTop } : null;
      abrePeca(t.dataset.peca, achado ? leva(t.dataset.peca) || volta : dentro ? volta : t);
    } else if (t.classList.contains('voltar')) { const l = lista; lista = null; abreFolha(l.html, l.de, volta, l.larga); folha.scrollTop = l.desceu; pintaMarcadas(); }
    else if (t.dataset.marca) marca(t.dataset.marca);
    else if (t.dataset.lista) { lista = null; abreLista(t.dataset.lista, t); }
    else if (t.classList.contains('fechar')) fecha();
    else if (t.id === 'b-busca') alterna('busca', abreBusca);
    else if (t.id === 'b-fontes' || t.dataset.abre === 'fontes') alterna('fontes', abreFontes);
    else if (t.id === 'b-teclas') alterna('teclas', abreTeclas);
    else if (t.id === 'b-marcadas') { fecha(true); filtra(!filtrando()); }
    else if (t.id === 'b-solta') filtra(false);
    else if (t.id === 'b-mais') passoZoom(1.5); else if (t.id === 'b-menos') passoZoom(1 / 1.5);
    else if (t.matches('#abas a')) { e.preventDefault(); escolhe(t.dataset.aba); }
    else if (t.matches('.passa')) { e.preventDefault(); pula(t.hash.slice(1)); }
  });
  folha.addEventListener('wheel', (e) => e.stopPropagation());

  addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { if (!folha.hidden) fecha(); else if (filtrando()) filtra(false); return; }
    if (e.ctrlKey || e.metaKey || e.altKey || e.target.closest?.('input, textarea')) return;
    if (e.key === '/') { e.preventDefault(); lista = null; abreBusca(); return; }
    if (!MESA.matches) return;
    const n = '123456789'.indexOf(e.key), setas = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key], passo = { PageDown: 1, PageUp: -1, ' ': e.shiftKey ? -1 : 1 }[e.key];
    if (e.key.length === 1 && n >= 0) { if (abas[n]) escolhe(abas[n].dataset.aba); }
    else if (e.key === '0') pula('tudo');
    else if (passo) { if (folha.contains(e.target) || (e.key === ' ' && e.target.closest?.('button, a, summary'))) return; e.preventDefault(); const p = panos[panos.findIndex((x) => x.id === onde) + passo]; if (p) pula(p.id); }
    else if (e.key === '+' || e.key === '=') passoZoom(1.5); else if (e.key === '-') passoZoom(1 / 1.5);
    else if (e.key.toLowerCase() === 'm') { const foco = e.target.closest?.('.peca'), el = porMouse ? dono || foco : foco || dono; if (el?.dataset.id) marca(el.dataset.id); }
    else if (setas && !folha.contains(e.target)) { e.preventDefault(); cancela(); arrasta(setas[0] * 110, setas[1] * 110); }
  });

  // ---------------------------------------------------------------- partida

  pintaMarcadas();
  const doEndereco = () => { const id = location.hash.slice(1); return id === 'tudo' || panos.some((p) => p.id === id) ? id : PARTES[id]?.[0] || ''; };
  /** A janela mudou: o painel enquadrado continua enquadrado; quem passeava volta ao mesmo ponto da mesa, na mesma distância. */
  function reajusta() {
    cancela();
    if (filtrando()) { deOnde ??= enquadra(lugar[onde]); reune(); Object.assign(cam, enquadra(junto)); }
    else if (encaixe || !centro) Object.assign(cam, enquadra(lugar[encaixe || onde]));
    else { cam.s = limite(centro.perto * leitura()); cam.x = innerWidth / 2 - centro.x * cam.s; cam.y = innerHeight / 2 - centro.y * cam.s; }
    pinta(); pousa();
  }
  /** Troca entre a mesa e a página que rola. */
  function arruma() {
    raiz.classList.toggle('na-mesa', MESA.matches); recolhe();
    if (MESA.matches) { olheiro.disconnect(); encaixe = onde; dispoe(); costura(); reajusta(); return; }
    cancela(); espalha(); cabeTitulo(); mundo.style.transform = ''; mundo.classList.remove('andando', 'longe'); panos.forEach((p) => olheiro.observe(p));
    // o mapa que não cabe começa com o nosso jogo no meio
    const j = $('.mapa-janela'); if (j) { const [a, n] = [j, $('.nosso-ponto')].map((x) => x.getBoundingClientRect()); j.scrollLeft += n.left + n.width / 2 - a.left - a.width / 2; }
  }
  onde = doEndereco() || onde; arruma();
  if (!MESA.matches && location.hash) { const id = onde; requestAnimationFrame(() => pula(id, true)); }
  addEventListener('resize', () => { if (MESA.matches) reajusta(); });
  MESA.addEventListener('change', () => { const id = onde; arruma(); if (!MESA.matches) pula(id === 'tudo' ? PRIMEIRO : id, true); });
  addEventListener('hashchange', () => { const id = doEndereco(); if (id && id !== onde) pula(id); });
  // altura e largura só valem com a letra certa: a página espera por ela para aparecer, e não pula. Se demorar, abre assim mesmo
  const aparece = () => { raiz.classList.remove('montando'); if (MESA.matches && location.hash) comecaDaqui(); }; setTimeout(aparece, 800);
  document.fonts.ready.then(() => { if (MESA.matches) { dispoe(); costura(); reajusta(); } else cabeTitulo(); aparece(); });
  window.falhou = falhou; window.FALHARAM.forEach(falhou); // sem internet, a imagem falha antes deste script: quem ouviu foi o <head>
  addEventListener('load', () => {
    // com a primeira seção na tela, as outras fotos vêm em seguida: ao pular, elas já estão lá
    if (MESA.matches && !navigator.connection?.saveData) setTimeout(() => { deFora().forEach((i) => { i.loading = 'eager'; }); setTimeout(semInternet, 8000); }, 300); // o aviso serve ao painel que segura o pedido sem dar erro
  });

  // Janela para as provas: nada aqui é usado pela página.
  window.QUADRO = { cam, lugar, pula, vai, enquadra, vista, leitura, folga, PARTES, acha, get onde() { return onde; }, get voando() { return !!voo; } };
})();
