// Fotografa o jogo de verdade sem abrir janela e junta as fotos numa folha.
//   node ferramentas/olhar.mjs --congelar                       guarda uma cópia do jogo compilado, para as fotos não mudarem enquanto alguém mexe
//   node ferramentas/olhar.mjs <folha> [--tam 960x640] [--col 2] -- "--t 30" "--noite 2 --acha mariposa"
// Cada texto depois de -- é uma foto, com as opções de --foto que estão em docs/mapa-do-codigo.md.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { ALVO, PROGRAMA } from './projeto.mjs'

const PASTA = path.join(ALVO, 'olhar')
const congelado = path.join(PASTA, PROGRAMA)
const compilado = path.join(ALVO, 'debug', PROGRAMA)
const pare = (m) => { console.error(`Parei: ${m}`); process.exit(1) }

const corte = process.argv.indexOf('--')
const [folha, ...opcoes] = process.argv.slice(2, corte < 0 ? undefined : corte)
if (folha === '--congelar') {
  if (!fs.existsSync(compilado)) pare('o jogo ainda não foi compilado: cargo build -p jogo')
  fs.mkdirSync(PASTA, { recursive: true })
  fs.copyFileSync(compilado, congelado)
  console.log(`Cópia guardada em ${congelado}`)
  process.exit()
}
const fotos = corte < 0 ? [] : process.argv.slice(corte + 1)
if (!/^[\w-]+$/.test(folha ?? '') || !fotos.length) pare('use  node ferramentas/olhar.mjs <nome da folha> [--tam LxA] [--col N] -- "<opções>" "<opções>"')
const opcao = (nome, padrao) => (opcoes.includes(nome) ? opcoes[opcoes.indexOf(nome) + 1] : padrao)
const tam = opcao('--tam', '960x640')
const col = Math.min(+opcao('--col', 2), fotos.length)

const exe = fs.existsSync(congelado) ? congelado : compilado
if (!fs.existsSync(exe)) pare('o jogo ainda não foi compilado: cargo build -p jogo')
const de = (p) => fs.statSync(p).mtime
console.log(`Programa: ${exe} (${de(exe).toLocaleString('pt-BR')})`)
if (exe === congelado && fs.existsSync(compilado) && de(compilado) > de(congelado)) console.log('ATENÇÃO: há um jogo compilado depois desta cópia. Para fotografar o novo: node ferramentas/olhar.mjs --congelar')
fs.mkdirSync(PASTA, { recursive: true })
const foto = (i) => path.join(PASTA, `${folha}_${i}.png`)
fotos.forEach((o, k) => {
  const p = spawnSync(exe, ['--foto', foto(k + 1), '--tam', tam, ...o.split(/\s+/).filter(Boolean)], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] })
  if (p.status !== 0) pare(`a foto ${k + 1} (${o}) falhou: ${p.error?.message ?? p.stdout.trim()}`)
  console.log(`${foto(k + 1)}   ${o}`)
})

const saida = path.join(PASTA, `${folha}.jpg`)
const r = spawnSync('ffmpeg', ['-y', '-v', 'error', '-framerate', '1', '-start_number', '1', '-i', path.join(PASTA, `${folha}_%d.png`),
  '-vf', `trim=end_frame=${fotos.length},tile=${col}x${Math.ceil(fotos.length / col)}:padding=6`, '-frames:v', '1', '-q:v', '3', saida], { encoding: 'utf8' })
console.log(r.status === 0 ? `Folha: ${saida}` : `Sem folha (ffmpeg: ${r.error?.message ?? r.stderr.trim()}). Abra as fotos uma a uma.`)
