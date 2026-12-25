// Junta em LICENCAS.txt a licença de tudo que vai dentro do programa: as bibliotecas e as fontes.
// Refaça quando o Cargo.lock ou as fontes mudarem: node instalador/licencas.mjs
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = join(aqui, '..');
const ler = (...p) => readFileSync(join(...p), 'utf8').replaceAll('\r', '').trim();

// O que o jogo usa em cada sistema, sem ferramenta de compilação nem de teste.
const usa = new Map();
for (const alvo of ['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']) {
  const m = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', alvo], { cwd: raiz, maxBuffer: 1 << 28 }));
  const pacote = new Map(m.packages.map(p => [p.id, p]));
  const no = new Map(m.resolve.nodes.map(n => [n.id, n]));
  const fila = new Set([m.packages.find(p => p.name === 'jogo').id]);
  for (const id of fila) {
    const p = pacote.get(id);
    if (p.source) usa.set(`${p.name} ${p.version}`, p);
    no.get(id).deps.filter(d => d.dep_kinds.some(k => k.kind === null)).forEach(d => fila.add(d.pkg));
  }
}

// Texto igual aparece uma vez só, com a lista de quem o usa.
const textos = new Map();
const juntar = (texto, quem) => textos.set(texto, [...(textos.get(texto) ?? []), quem]);
for (const [quem, p] of [...usa].sort(([a], [b]) => (a < b ? -1 : 1))) {
  const pasta = dirname(p.manifest_path);
  const arquivos = readdirSync(pasta, { withFileTypes: true }).filter(a => a.isFile() && /^(licen[cs]e|copying|notice|unlicense)/i.test(a.name)).map(a => a.name);
  if (arquivos.length) arquivos.forEach(a => juntar(ler(pasta, a), quem));
  else juntar(`Licença: ${p.license}. O pacote não traz o texto; ele está em ${p.repository ?? 'https://crates.io/crates/' + p.name}.`, quem);
}
// Das letras da pasta, só as que o jogo usa. Fonte sem o arquivo de licença para aqui.
const letras = ler(raiz, 'crates/tela/src/letras.rs').split('#[cfg(test)]')[0] + ler(raiz, 'crates/letreiro/src/letras.rs');
const fontes = new Set([...letras.matchAll(/fonte!\("(\w+)-|fontes\/(\w+)-\w+\.ttf/g)].map(m => m[1] ?? m[2]));
if (!fontes.size) throw new Error('não achei as fontes em crates/tela/src/letras.rs');
// O Linux distingue maiúscula no nome do arquivo, e o Windows não: a lista da pasta mostra o erro nos dois.
const pasta = join(raiz, 'crates/tela/fontes'), nela = readdirSync(pasta);
fontes.forEach(f => {
  if (!nela.includes(`LICENCA-${f}.txt`)) throw new Error(`falta crates/tela/fontes/LICENCA-${f}.txt, com estas maiúsculas`);
  juntar(ler(pasta, `LICENCA-${f}.txt`), `fonte ${f}`);
});

const risco = '='.repeat(80);
const partes = [...textos].map(([texto, quem]) => `${risco}\n${quem.join(', ')}\n${risco}\n\n${texto}\n`);
writeFileSync(join(aqui, 'LICENCAS.txt'), `Farol de Lata usa estas bibliotecas e fontes de código aberto. Obrigado a quem as fez.\n\n${partes.join('\n')}`);
console.log(`${usa.size} bibliotecas e ${fontes.size} fontes, ${textos.size} textos`);
