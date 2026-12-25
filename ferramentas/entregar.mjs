// Fecha a versão que a pessoa vai abrir: testa, compila a versão final, joga com ela e só então põe em pronto/.
//   node ferramentas/entregar.mjs
// Uma volta leva uns 5 minutos; a primeira, 10. CARGO_BUILD_JOBS diz quantos processadores ela pode ocupar.
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { ALVO, PROGRAMA, RAIZ } from './projeto.mjs'

function passo(nome, programa, args, opcoes = {}) {
  console.log(`\n== ${nome}`)
  const inicio = performance.now()
  const r = spawnSync(programa, args, { cwd: RAIZ, stdio: 'inherit', ...opcoes })
  if (r.status !== 0) {
    console.error(`Parei em "${nome}" (${r.error?.message ?? `código ${r.status}`}). Nada foi posto em pronto/.`)
    process.exit(1)
  }
  console.log(`   ${((performance.now() - inicio) / 1000).toFixed(0)} s`)
}

const final = path.join(ALVO, 'release', PROGRAMA)
const destino = path.join(RAIZ, 'pronto', PROGRAMA)
// Programa aberto não se troca: melhor saber agora do que daqui a cinco minutos.
try { fs.closeSync(fs.openSync(destino, 'r+')) } catch (e) {
  if (e.code !== 'ENOENT') {
    console.error(`Não dá para trocar ${destino} (${e.code}): o jogo deve estar aberto. Peça à pessoa que feche e rode de novo.`)
    process.exit(1)
  }
}
// Sem parar na primeira falha: quem conserta quer ver todas.
passo('testes', 'cargo', ['test', '-q', '--workspace', '--no-fail-fast'])
passo('versão final', 'cargo', ['build', '-q', '--release', '-p', 'jogo'])
// A partida desta prova fica ao lado do compilado, longe da de quem joga por pronto/.
passo('o robô joga a versão final', final, ['--robo', path.join(ALVO, 'robo-final'), '--grava'])
// O tempo de quadro se mede como a pessoa joga, na prioridade normal. No Linux só o administrador volta atrás: lá a medida sai pior.
try { os.setPriority(os.constants.priority.PRIORITY_NORMAL) } catch { /* segue na baixa */ }
// Só com o caminho do sistema: se faltar uma biblioteca no computador dos outros, falta aqui também.
const sistema = process.platform === 'win32' ? path.join(process.env.SystemRoot, 'System32') : '/usr/bin:/bin'
passo('janela escondida, sem as ferramentas desta máquina', final, ['--janela', '20'], { env: { ...process.env, PATH: sistema } })

fs.mkdirSync(path.dirname(destino), { recursive: true })
fs.copyFileSync(final, destino)
const soma = (p) => createHash('sha256').update(fs.readFileSync(p)).digest('hex')
if (soma(final) !== soma(destino)) {
  console.error('A cópia em pronto/ não bate com a compilada.')
  process.exit(1)
}
console.log(`\nPronto: ${destino} (${(fs.statSync(destino).size / 2 ** 20).toFixed(1)} MB)`)
// Impressão digital da semente que vem com o jogo de exemplo: ninguém percebe que ficou, até ver a barra de tarefas.
if (soma(path.join(RAIZ, 'crates/jogo/icone.ico')).startsWith('daaa0c9fae769cd6')) console.log('ATENÇÃO: o ícone ainda é o do jogo de exemplo. Troque com --icone (docs/mapa-do-codigo.md) e entregue de novo.')
