// Cria uma família de modelos (um crate) no molde de `pecas` e liga ela ao jogo.
//   node ferramentas/familia.mjs ferreiro "Bigorna, fole e fornalha."
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const raiz = join(dirname(fileURLToPath(import.meta.url)), "..");
const crates = join(raiz, "crates");
const [nome, descricao] = process.argv.slice(2);

function parar(motivo) {
  console.error(motivo);
  process.exit(1);
}

// ---------- o nome serve? ----------

const RESERVADOS =
  "abstract alloc as async await become box break const continue core crate do dyn else enum extern false final fn for gen if impl in let loop macro match mod move mut override priv proc_macro pub ref return self static std struct super test trait true try type typeof unsafe unsized use virtual where while yield";
if (!nome || !descricao?.trim()) parar('Uso: node ferramentas/familia.mjs <nome> "<descrição>"');
if (!/^[a-z][a-z0-9_]*$/.test(nome)) parar(`"${nome}" não serve: use letras minúsculas sem acento, números e _, começando por letra.`);
if (RESERVADOS.split(" ").includes(nome)) parar(`"${nome}" é palavra do Rust: escolha outro nome.`);
// No Windows, `Pecas` e `pecas` são a mesma pasta: a lista já vem do disco em minúsculas.
if (readdirSync(crates).some((c) => c.toLowerCase() === nome)) parar(`crates/${nome} já existe.`);
if (existsSync(join(crates, "jogo/src", `${nome}.rs`))) parar(`"${nome}" já é um arquivo do crate jogo: escolha outro nome.`);
if (readFileSync(join(raiz, "Cargo.lock"), "utf8").includes(`name = "${nome}"`)) parar(`"${nome}" já é nome de uma dependência: escolha outro.`);

// ---------- os dois lugares que o jogo lê ----------

// Cada um tem um comentário com o nome desta ferramenta: a linha nova entra logo acima dele.
const ligar = (arq, linha) => {
  const caminho = join(crates, "jogo", arq);
  const linhas = readFileSync(caminho, "utf8").split("\n");
  const k = linhas.findIndex((l) => l.includes("ferramentas/familia.mjs"));
  if (k < 0) parar(`Não achei em crates/jogo/${arq} o comentário que marca onde entram as famílias.`);
  linhas.splice(k, 0, linhas[k].match(/^\s*/)[0] + linha + (linhas[k].endsWith("\r") ? "\r" : ""));
  return () => writeFileSync(caminho, linhas.join("\n"));
};
const ligacoes = [ligar("Cargo.toml", `${nome} = { path = "../${nome}" }`), ligar("src/acervo.rs", `${nome},`)];

// ---------- o crate ----------

const arquivos = {
  "Cargo.toml": `[package]
name = "${nome}"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
forja = { path = "../forja" }

[dev-dependencies]
vitrine = { path = "../vitrine" }
`,
  "src/lib.rs": `//! ${descricao.trim().replace(/\s+/g, " ")}
use forja::prelude::*;

/// Nome do modelo e a função que o esculpe.
pub type Receita = (&'static str, fn() -> Modelo);
/// Tudo que a família tem, para a vitrine e para o jogo. Uma linha por modelo, um arquivo por modelo ou por
/// grupo parecido: \`("bigorna", bigorna::bigorna),\`. O nome não pode repetir o de outra família.
pub const CATALOGO: &[Receita] = &[];

#[cfg(test)]
mod testes {
    use super::*;

    /// O que a encomenda pediu diferente da conta da casa, que é até 8 mil triângulos e base no chão:
    /// \`("farol", 45_000, [-0.4, 0.05]),\` = nome, teto de triângulos, onde a base pode ficar.
    const PEDIDO: &[(&str, usize, [f32; 2])] = &[];

    #[test]
    fn tudo_inteiro_no_chao_e_no_orcamento() {
        for (nome, faz) in CATALOGO {
            let (_, teto, [de, ate]) = PEDIDO.iter().find(|p| p.0 == *nome).copied().unwrap_or((nome, 8_000, [-0.4, 0.05]));
            let m = faz();
            let cheia = m.montada(0.0);
            let problemas = cheia.inspecionar(0.4).problemas();
            assert!(problemas.is_empty(), "{nome}: {problemas:?}");
            let base = cheia.limites().0.y;
            assert!((de..=ate).contains(&base), "{nome}: base em {base} u, fora de {de} a {ate}");
            assert!(m.triangulos() <= teto, "{nome}: {} triângulos, e a conta é {teto}", m.triangulos());
        }
    }
}
`,
  [`examples/ver_${nome}.rs`]: `//! Fotos sem janela: \`-- <modelo>\` ou \`-- todos\`.
fn main() {
    vitrine::rodar(${nome}::CATALOGO);
}
`,
};
for (const [arq, texto] of Object.entries(arquivos)) {
  const caminho = join(crates, nome, arq);
  mkdirSync(dirname(caminho), { recursive: true });
  writeFileSync(caminho, texto);
}
for (const gravar of ligacoes) gravar();

console.log(`crates/${nome} criado e ligado ao jogo. Agora:
1. Esculpa em crates/${nome}/src e ponha cada modelo no CATALOGO.
2. Veja: cargo run -p ${nome} --example ver_${nome} -- <modelo>
3. Confira: cargo test -p ${nome}. Peça que a encomenda deixou maior, ou fora do chão, entra em PEDIDO.
4. Use no jogo: a.acha("<modelo>"), ou o nome numa Coisa do mapa.`);
