// O fiscal das linhas escritas à mão: todo número existe no lugar que a linha cita, e toda assinatura é de uma
// fonte de lá. O que não passa vira erro com o lugar exato e o jeito de consertar; montar.mjs para se houver um.
import { DADOS } from './contrato.mjs';
import { fontesEm, nomesDe, semAcento } from './validar.mjs';

const MESES = 'jan fev mar abr mai jun jul ago set out nov dez'.split(' ');
export const mes = (d) => (d.length < 7 ? d : `${MESES[d.slice(5, 7) - 1]}/${d.slice(0, 4)}`);
export const assinatura = (f) => `${f.quem}, ${mes(f.data)}`;
export const decimal = (n) => String(n).replace('.', ',');
export const milhar = (n) => n.toLocaleString('pt-BR');
/** 310000 vira "310 mil"; 5200000, "5,2 milhões". */
export const porExtenso = (n) => { const m = n >= 1e6 ? 1e6 : 1e3, v = Math.round((n / m) * 10) / 10; return n < 1e4 ? milhar(n) : `${decimal(v)} ${m === 1e3 ? 'mil' : v < 2 ? 'milhão' : 'milhões'}`; };

/** Tudo que um valor diz, com cada número nas formas em que ele costuma ser escrito, e com o tamanho das listas. */
const falado = (v) => (typeof v === 'number' ? `${v} ${decimal(v)} ${milhar(v)} ${v.toFixed(2).replace('.', ',')} ${v >= 1e3 ? porExtenso(v) : ''}`
  : Array.isArray(v) ? `${v.length} ${v.map(falado).join(' ')}` : v && typeof v === 'object' ? Object.values(v).map(falado).join(' ') : String(v ?? ''));
const temNumero = (n, onde) => new RegExp(`(?<!\\d|\\d[.,])${n.replace(/[.,]/g, '\\$&')}(?!\\d|[.,]\\d)`).test(onde);
const igual = (a, b) => semAcento(a).trim() === semAcento(b).trim();

export function fiscal(D, desenho) {
  const erros = [], diz = (m) => { if (!erros.includes(m)) erros.push(m); }, semArquivo = new Set();
  const itens = Object.entries(D).flatMap(([a, d]) => Object.entries(d).filter(([, l]) => Array.isArray(l)).flatMap(([k, l]) => l.map((x) => [`${a}/${k}/${nomesDe(x)[0]}`, x])));
  const jogos = [...new Set([...(D.analogos?.jogos ?? []), ...(D.concorrentes?.jogos ?? [])].map((j) => j.nome).filter((n) => /\d/.test(n)))];

  /** O que está em "mercado/mecanicas/Nome", em "arte/camera" ou em "desenho". Se falta o arquivo inteiro, devolve null: é um erro só, e não um por linha que o cita. */
  function lugar(caminho, dono) {
    const [arquivo, chave, ...resto] = caminho.split('/'), nome = resto.join('/'), d = arquivo === 'desenho' ? desenho : D[arquivo], v = chave ? d?.[chave] : d;
    if (d == null && (arquivo === 'desenho' || arquivo in DADOS)) { if (!semArquivo.has(arquivo)) diz(`${arquivo === 'desenho' ? 'docs/desenho.md' : `dados/${arquivo}.json`} não existe, e textos.mjs conta com ele (primeiro em ${dono}). Escreva o arquivo, ou tire as linhas que o citam.`); semArquivo.add(arquivo); return null; }
    if (v === undefined) { diz(`${dono}: "${caminho}" não existe. ${d ? `Em ${arquivo} há: ${Object.keys(d).join(', ')}.` : `Os arquivos são: ${Object.keys(DADOS).join(', ')} e desenho.`}`); return ''; }
    if (!nome) return v;
    const x = Array.isArray(v) && v.find((i) => nomesDe(i).some((n) => igual(n, nome)));
    if (!x) { diz(`${dono}: não há "${nome}" em ${arquivo}/${chave}. Os nomes são: ${Array.isArray(v) ? v.map((i) => nomesDe(i)[0]).join('; ') : 'nenhum, porque não é uma lista'}.`); return ''; }
    return x;
  }

  /** Cada número da linha tem de estar, igual, em um dos lugares. */
  function confere(linha, de, dono) {
    let s = String(linha ?? ''); for (const n of jogos) s = s.replaceAll(n, '');
    const ha = s.match(/\d+(?:[.,]\d+)*/g); if (!ha) return linha;
    if (!de?.length) { diz(`${dono}: a linha tem o número ${ha[0]} e não diz de onde ele veio. Escreva o lugar em "de". A linha: "${linha}"`); return linha; }
    const la = de.map((c) => lugar(c, dono)), dito = la.map(falado).join(' '); if (la.includes(null)) return linha;
    for (const n of ha) if (!temNumero(n, dito)) {
      const outros = itens.filter(([, x]) => temNumero(n, falado(x))).map(([c]) => c).slice(0, 3);
      diz(`${dono}: o número ${n} não está em ${de.join(' nem em ')}. A linha: "${linha}". Corrija o número${outros.length ? `, ou aponte em "de" um lugar que o tem: ${outros.join('; ')}` : ''}.`);
    }
    return linha;
  }

  /** "Nome do site, mês/ano" tem de ser uma fonte do lugar citado. "Leitura nossa de..." e "Contagem nossa na..." não são fonte: passam. */
  function assina(quem, de, dono) {
    if (!quem) return;
    const la = (de ?? []).map((c) => lugar(c, dono)), fontes = la.flatMap((v) => [...fontesEm(v)].map(([f]) => assinatura(f))); if (la.includes(null)) return;
    for (const q of quem.split(/;\s*/)) if (!/^(Leitura|Contagem) nossa/.test(q) && !fontes.some((f) => igual(f, q)))
      diz(`${dono}: assina "${q}", que não é fonte de ${de?.join(' nem de ') ?? 'lugar nenhum (falta "de")'}. ${fontes.length ? `As que estão lá: ${[...new Set(fontes)].join('; ')}.` : 'Lá não há fonte.'}`);
  }
  return { erros, diz, lugar, confere, assina };
}
