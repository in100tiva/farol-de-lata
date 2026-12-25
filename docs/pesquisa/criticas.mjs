// As críticas negativas mais votadas de um jogo da Steam: quantos acharam útil, horas de jogo e o texto.
//   node docs/pesquisa/criticas.mjs <número do jogo> [quantas=20] [idioma=english]
// Em português as mais votadas são quase só piada: comece pelas inglesas.
const [jogo, quantas = 20, idioma = 'english'] = process.argv.slice(2);
if (!/^\d+$/.test(jogo ?? '')) { console.error('uso: node criticas.mjs <número do jogo na Steam> [quantas] [idioma]'); process.exit(1); }

const texto = (html) => html.replace(/<div class="date_posted">.*?<\/div>/s, '').replace(/<br\s*\/?>/g, '\n').replace(/<[^>]+>/g, '')
  .replace(/&quot;/g, '"').replace(/&#0?39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&').replace(/\s*\n\s*/g, '\n').trim();
const campo = (html, nome) => html.match(new RegExp(`name="${nome}" value="([^"]*)"`))?.[1];

const achadas = new Map();
let pagina = `https://steamcommunity.com/app/${jogo}/negativereviews/?browsefilter=toprated&l=english&filterLanguage=${idioma}`;
for (let n = 2; pagina && achadas.size < quantas; n++) {
  const r = await fetch(pagina, { signal: AbortSignal.timeout(25000), headers: { 'accept-language': 'en' } });
  if (!r.ok) { console.error(`a Steam respondeu ${r.status}`); process.exit(1); }
  const html = await r.text(), antes = achadas.size;
  for (const cartao of html.split('<div class="apphub_CardContentMain">').slice(1)) {
    const corpo = texto(cartao.match(/<div class="apphub_CardTextContent">(.*?)<\/div>\s*<\/div>/s)?.[1] ?? '');
    const util = cartao.match(/([\d,]+) (?:people|person) found this review helpful/)?.[1] ?? '0', horas = cartao.match(/([\d.,]+) hrs/)?.[1] ?? '?';
    if (corpo) achadas.set(corpo, { util, horas });
  }
  // A página seguinte só vem com o marcador da anterior: trocar o número no endereço traz as mesmas dez.
  const marca = campo(html, 'userreviewscursor');
  pagina = marca && achadas.size > antes && `https://steamcommunity.com/app/${jogo}/homecontent/?userreviewscursor=${encodeURIComponent(marca)}&userreviewsoffset=${10 * (n - 1)}&p=${n}&numperpage=10&browsefilter=toprated&appid=${jogo}&appHubSubSection=17&l=english&filterLanguage=${idioma}&searchText=&maxInappropriateScore=100&forceanon=1`;
}
const lista = [...achadas].slice(0, quantas);
if (!lista.length) { console.error(`Nenhuma crítica negativa em ${idioma}. O número ${jogo} é mesmo o do jogo?`); process.exit(1); }
console.log(`${lista.length} críticas negativas diferentes, das mais votadas (${idioma})\n`);
lista.forEach(([corpo, { util, horas }], k) => console.log(`${k + 1}. útil para ${util}, ${horas} h de jogo\n${corpo.length > 700 ? `${corpo.slice(0, 700)}…` : corpo}\n`));
