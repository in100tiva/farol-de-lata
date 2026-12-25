// Onde este projeto guarda o que compila, lido dos próprios arquivos dele.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

// Quem chama estas ferramentas herda: compilar e fotografar não passa na frente do que a pessoa tem aberto.
os.setPriority(os.constants.priority.PRIORITY_BELOW_NORMAL)

export const RAIZ = path.dirname(path.dirname(fileURLToPath(import.meta.url)))
const ler = (p) => fs.readFileSync(path.join(RAIZ, p), 'utf8')
const achar = (p, busca) => ler(p).match(busca)?.[1] ?? (() => { throw new Error(`não achei ${busca} em ${p}`) })()

// Quem baixou o projeto do GitHub não tem .cargo/config.toml: lá o cargo compila em target/.
export const ALVO = fs.existsSync(path.join(RAIZ, '.cargo/config.toml')) ? achar('.cargo/config.toml', /target-dir\s*=\s*"([^"]+)"/) : path.join(RAIZ, 'target')
export const PROGRAMA = achar('crates/jogo/Cargo.toml', /\[\[bin\]\][^[]*?name\s*=\s*"([^"]+)"/) + (process.platform === 'win32' ? '.exe' : '')
