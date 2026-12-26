# Farol de Lata

**Você é a luz de um farol de brinquedo. Tudo o que ela toca ganha cor e vem atrás dela, inclusive o que não é barco.**

![O facho do farol acende um barco no mar escuro](docs/pesquisa/fotos/capa.jpg)

São 24 noites, perto de uma hora e meia de jogo, só com o mouse. É de graça.

| ![De noite, a luz acende um barco e, mais longe, uma mariposa](docs/pesquisa/fotos/noite.jpg) | ![De manhã, as lanternas compram uma peça para o farol](docs/pesquisa/fotos/bancada.jpg) |
|---|---|

Feito em Rust, sem motor pronto. Modelos, texturas, animação, música e efeitos saem de código: não há nenhum
arquivo de arte no projeto, só as fontes das letras. As regras, o código, a arte e a música foram feitos com agentes
de IA, a partir de uma frase.

## Instalar

Os instaladores estão na [página de versões](../../releases/latest).

### Windows 10 ou 11

1. Baixe e abra o arquivo que termina em `-windows.exe`. Ele não pede senha de administrador.
2. Se aparecer "O Windows protegeu o computador", clique em **Mais informações** e depois em **Executar assim
   mesmo**. O aviso sai porque o instalador não tem assinatura paga.

### Linux Mint 21 e 22, e LMDE 7

1. Baixe o arquivo que termina em `.deb`.
2. Dê dois cliques nele e mande instalar. Pelo terminal, na pasta em que ele está:

```sh
sudo apt install ./farol-de-lata_*_amd64.deb
```

O jogo aparece no menu, em Jogos. Serve também para Ubuntu 22.04 em diante.

Nos dois, o jogo pede placa de vídeo com Vulkan (no Windows, DirectX 12 também serve). Na primeira vez ele
esculpe os modelos, e isso leva alguns segundos.

## Jogar

| Faça | Para |
|---|---|
| Mexa o mouse | virar a luz |
| Pare a luz em um barco | dar corda: a chave do casco gira e ele vem atrás dela |
| Pare a luz em uma pedra | os barcos desviarem dela |
| Mexa o mouse sem parar, ou segure um botão dele | girar a manivela, quando a lâmpada apaga |
| Espaço ou Esc | pausar |
| F | esconder a interface; F ou Esc traz de volta |
| F11 | tela cheia |

Três luzinhas no escuro, verde, vermelha e branca, são um barco. Duas da mesma cor não são. São 24 noites, de 1 min 25 s a 5 minutos cada, e de manhã
as lanternas compram uma peça nova para o farol.

Achou um defeito, ou quer contar até que noite chegou? Escreva em [Issues](../../issues).

## Onde fica a partida

O jogo grava sozinho. No Windows, tudo fica na pasta `dados`, ao lado do programa (instalado, em
`%LOCALAPPDATA%\Programs\farol-de-lata\dados`), ou em `%APPDATA%\farol-de-lata`, se ali não der para gravar. No Linux, em
`~/.local/share/farol-de-lata`. Desinstalar não apaga a partida. As fotos que você tira (`F` e um clique) ficam ali, na pasta
`fotos`. O resto, fora a partida e as opções, são os modelos já esculpidos: se apagar, o jogo esculpe de novo.

## O que tem aqui

- [docs/pesquisa](docs/pesquisa): o quadro de pesquisa e conceito. Abra o `index.html` no navegador.
- [docs/desenho.md](docs/desenho.md): as regras, os números e o motivo de cada um.
- [docs/mapa-do-codigo.md](docs/mapa-do-codigo.md): onde fica cada coisa no código.
- [docs/guia-do-motor.md](docs/guia-do-motor.md): mundos, luz, câmeras, interface e quanto cada coisa custa.
- Como se faz por código: [modelos](docs/guia-da-forja.md), [gente e bichos](docs/guia-da-gente.md), [som e
  música](docs/guia-do-som.md).
- [instalador](instalador): o que monta e prova os instaladores.

## Mexer no código

Pede [Rust](https://rustup.rs) 1.91 ou mais novo. No Linux, também `sudo apt install build-essential pkg-config libasound2-dev`.

```sh
cargo test --workspace --no-fail-fast
cargo build --release -p jogo
```

O programa sai em `target/release`. Ele se fotografa e se joga sozinho, sem abrir janela, e é assim que se
confere uma mudança:

```sh
farol-de-lata --foto cena.png
farol-de-lata --robo fotos-do-robo
```

Mudou um número do jogo? Robôs de vários jeitos jogam centenas de partidas e dizem quem ganha:

```sh
cargo run --release -p simula --example partidas
```

Para publicar uma versão: suba o número em `Cargo.toml` e compile uma vez, para o `Cargo.lock` acompanhar; escreva
`instalador/NOVIDADES.md` e envie a etiqueta `v` com o mesmo número. O GitHub compila, instala e abre o jogo nos dois
sistemas antes de publicar.

## Licenças

O jogo é de graça para jogar. O código está aqui para ler e aprender; ainda não tem licença para ser usado em outros
projetos.

As fontes das letras e as bibliotecas usadas, com as licenças, estão em
[instalador/LICENCAS.txt](instalador/LICENCAS.txt), que vai junto na instalação.
