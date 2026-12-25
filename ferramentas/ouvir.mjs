// Mede o que se ouve sem tocar nada: filma uma cena do robô e diz quanto cada acontecimento passa da música e do ambiente.
//   node ferramentas/ouvir.mjs <cena do robô> [--pede 10]
// Aviso que o jogador precisa perceber pede uns 10 dB. Som de enfeite pode ficar abaixo.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { ALVO, RAIZ } from './projeto.mjs'

const pare = (m) => { console.error(`Parei: ${m}`); process.exit(1) }
const [cena, ...opcoes] = process.argv.slice(2)
if (!/^\w+$/.test(cena ?? '')) pare('use  node ferramentas/ouvir.mjs <cena do robô> [--pede 10]')
const pede = +(opcoes[opcoes.indexOf('--pede') + 1] ?? 10) || 10
const rodar = (programa, args) => {
  const r = spawnSync(programa, args, { cwd: RAIZ, maxBuffer: 2 ** 28 })
  if (r.status !== 0) pare(`${programa} falhou: ${r.error?.message ?? `${r.stdout}${r.stderr}`.trim().slice(-1500)}`)
  return r
}

const pasta = path.join(ALVO, 'ouvir')
const filme = path.join(pasta, `${cena}.mp4`)
fs.mkdirSync(pasta, { recursive: true })
const dito = rodar('cargo', ['run', '-q', '-p', 'jogo', '--', '--robo', pasta, '--cenas', cena, '--so', 'nenhuma_foto', '--filme', filme]).stdout.toString()
const eventos = [...dito.matchAll(/^EV ([\d.]+) (\w+)/gm)].map(([, t, nome]) => ({ t: +t, nome }))
if (!eventos.length) pare(`nada aconteceu na cena "${cena}"`)

const TAXA = 16000
const cru = rodar('ffmpeg', ['-v', 'error', '-i', filme, '-vn', '-ac', '1', '-ar', `${TAXA}`, '-f', 's16le', '-']).stdout
const som = Float64Array.from({ length: cru.length >> 1 }, (_, i) => cru.readInt16LE(i * 2) / 32768)
/** Só o que soa entre `f0` e `f1` hertz. O filtro passa duas vezes, para cortar bem. */
const faixa = (f0, f1) => {
  const c = Math.sqrt(f0 * f1)
  const w = (2 * Math.PI * c) / TAXA
  const al = (Math.sin(w) * (f1 - f0)) / (2 * c)
  let r = som
  for (let k = 0; k < 2; k++) {
    let [x1, x2, y1, y2] = [0, 0, 0, 0]
    r = r.map((v) => {
      const y = (al * (v - x2) + 2 * Math.cos(w) * y1 - (1 - al) * y2) / (1 + al);
      [x2, x1, y2, y1] = [x1, v, y1, y]
      return y
    })
  }
  return r
}
const faixas = [[150, 350], [350, 700], [700, 1400], [1400, 3000], [3000, 7500]].map(([a, b]) => faixa(a, b))
const db = (f, de, ate) => {
  const [i, j] = [Math.max(0, Math.round(de * TAXA)), Math.min(f.length, Math.round(ate * TAXA))]
  let e = 0
  for (let k = i; k < j; k++) e += f[k] * f[k]
  return 10 * Math.log10(e / Math.max(1, j - i) + 1e-9)
}
/** O décimo de segundo mais forte depois do acontecimento, contra a média do segundo anterior, na faixa em que ele mais aparece. */
const passa = (t) => Math.max(...faixas.map((f) => {
  let forte = -90
  for (let a = t - 0.05; a < t + 0.8; a += 0.025) forte = Math.max(forte, db(f, a, a + 0.1))
  return forte - db(f, t - 1.05, t - 0.05)
}))
const meio = (v) => v.toSorted((a, b) => a - b)[v.length >> 1]

const nada = []
for (let t = 1.5; t < som.length / TAXA - 1; t += 0.5) if (eventos.every((e) => t < e.t - 1 || t > e.t + 1.5)) nada.push(passa(t))
const altura = rodar('ffmpeg', ['-hide_banner', '-i', filme, '-vn', '-af', 'ebur128', '-f', 'null', '-']).stderr.toString().match(/I:\s+(-?[\d.]+) LUFS(?![\s\S]*I:\s)/)?.[1]
console.log(`${filme}\nO filme toca a ${altura} LUFS; jogo de computador costuma ficar perto de -23.`)
console.log(nada.length ? `Trecho sem acontecimento nenhum: ${meio(nada).toFixed(1)} dB. É o ruído desta medida.` : 'Não há trecho sem acontecimento para comparar: escolha uma cena mais calma se a dúvida for grande.')
for (const nome of new Set(eventos.map((e) => e.nome))) {
  const v = eventos.filter((e) => e.nome === nome).map((e) => ({ t: e.t, d: passa(e.t) }))
  const pior = v.reduce((a, b) => (b.d < a.d ? b : a))
  const m = meio(v.map((x) => x.d))
  console.log(`${m < pede ? 'BAIXO' : 'ok   '} ${nome.padEnd(16)} ${`${v.length}x`.padStart(4)}   no meio ${m.toFixed(1).padStart(5)} dB   o pior ${pior.d.toFixed(1).padStart(5)} dB, aos ${pior.t.toFixed(1)} s`)
}
