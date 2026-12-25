# Mapa do código

Farol de Lata: o mouse aponta a lanterna de um farol. Luz parada em cima de um barco de corda dá corda nele, e ele vem atrás da
luz. Aqui está onde fica cada coisa; o que o jogo é, com os números, está em `docs/desenho.md`.

Os comandos rodam da pasta raiz, no PowerShell. Nenhum abre janela visível nem toca som.

## Os crates

- **`simula`**: as regras. `noite.rs` tem as tabelas do desenho (o que muda a cada noite, os barcos, as peças); `mar.rs`, as pedras;
  `mundo.rs`, a `Partida`, que se grava de manhã, e o `Mundo`, que é uma noite dela; `robo.rs`, os cinco jogadores automáticos. Não sabe
  de desenho, som nem relógio: anda só quando alguém chama `Mundo::passar(dt)`. Mesma semente e mesmas ações, mesma história.
- **`forja`**: escultura em código (formas, detalhe, material). Todo modelo sai dela: `docs/guia-da-forja.md`. A paleta é `cor.rs`.
- **`barcos`**, **`rochedo`** e **`mariposa`**: as famílias deste jogo, com os nomes de peça, parte e ponto que as encomendas pedem. É por
  esses nomes que o jogo as acha: escultura nova entra sem mexer no resto.
- **`letreiro`**: o título em 3D: letras de lata com lampadinhas, penduradas numa baliza de latão que sai da água.
- **`motor`**: recebe uma `Cena` (corpos, luzes, marcas, partículas, câmera, clima) e pinta: `docs/guia-do-motor.md`. A noite deste
  jogo é `clima::LACA`; o jogo e o estúdio leem a mesma.
- **`tela`** e **`painel`**: `tela` desenha letra, material e botão; `painel` é a interface deste jogo em cima dela.
- **`som`**: efeitos, vozes, ambiente e música, tudo sintetizado: `docs/guia-do-som.md`.
- **`vitrine`**: o estúdio, que fotografa um modelo sozinho no mar do jogo. Das 6h30 às 18h a peça está dentro do facho; no resto das
  horas, no escuro. A vista que vale é a do jogador, do alto: nas rasantes o mar fica dourado pelo sol baixo que faz as vezes do facho.
- **`jogo`**: junta tudo. Um arquivo por assunto, com o assunto escrito na primeira linha.
- **`pecas`**, **`gente`** e **`gestos`**: vieram com a base (plantas e móveis, corpo com ossos, 59 gestos). O jogo não usa nenhum dos três;
  `pecas` segue de molde para quem faz família nova. Nenhum crate do jogo depende deles: se incomodarem, podem sair.

| Família | Peças | Partes | Pontos |
|---|---|---|---|
| `barcos` | `pesqueiro1` a `pesqueiro3`, `cargueiro`, `lancha`, `espelho`, `encalhado` | `chave`, `bandeira` | `luz_verde`, `luz_vermelha`, `luz_branca`, `esteira`, `fumaca`, `lanterna` |
| `rochedo` | `farol`, `faroleiro`, `rochedo`, `lanterna` a `lanterna3`, `relogio`, `pedra1` a `pedra5`, `boia`, `vaga` (um pedaço da onda grande) | no farol `lanterna`, no relógio `ponteiro` | no farol `lampada` e `manivela`, no rochedo `lanterna1` a `lanterna30` |
| `mariposa` | `mariposa` | `asa_esquerda`, `asa_direita`, `asa_baixo_esquerda`, `asa_baixo_direita`, `antenas` | `olho_esquerdo`, `olho_direito`, `patas` |

## O caminho de um quadro

1. `janela.rs` recebe mouse, toque e teclado e escreve em `Entrada`. O robô de `prova.rs` escreve no mesmo lugar. Antes disso,
   `Abrindo` já mostra a janela enquanto o motor se monta em outro fio.
2. `Jogo::quadro` (`jogo.rs`) escolhe pela `Fase`: `Esperando` e `Retratando` (barra), `Titulo` ou `Partida`.
3. `Mao::passar` (`entrada.rs`) traduz: o lugar do mar debaixo do mouse vira `Mundo::mirar`; com a lâmpada apagada, mexer o mouse ou
   segurar um botão vira `rodar_manivela`. Não há outro controle: Espaço e Esc pausam, F para o mundo para uma foto.
4. `Mundo::passar(dt)` anda. O que aconteceu sai em `m.eventos`, e cada `Evento` vai, em `Jogo::partida`, a `sons` (o que se ouve),
   `efeitos` (faísca, espuma, anel na água), `cenario` (a lanterna que sobe), `atores` (quem saiu do mar, e como) e `painel` (quem se salvou).
   A câmera treme ali mesmo.
5. `Orbita` (`camera.rs`) é parada: só escorrega um pouco para o lado da luz.
6. `Jogo::cena` monta a `Cena`: `cenario` (as três luas em `LUAS`, farol, facho, pedras, a onda grande, lanternas, a manhã que chega),
   `atores` (barcos e mariposa) e `efeitos` (partículas e chuva).
7. `painel.jogo` desenha a interface e devolve `Pedido`s, que `Jogo::pedir` atende no fim do quadro. À noite ele não desenha quase nada: a
   parede de lanternas é o placar.
8. `motor` pinta a cena e a `tela` pinta por cima.

No fim da noite, `Evento::Amanheceu` troca `Jogo::partida` pela partida da manhã e grava. O painel da manhã abre por cima do mar, e `Pedido::Noite`
começa a noite seguinte. Fechar no meio da noite volta ao começo dela.

Unidades: 1 u é um terço de barco. Y para cima, água em y = 0, farol na origem, proa de tudo em +Z, `giro` em graus (0 = +Z, que é o pé
da tela; 90 = +X, à direita).

**Só o que a luz toca tem cor.** `Clima::cor_no_escuro` tira a cor do mundo, `Facho` a devolve onde bate, e cada barco guarda em `Vivo::cor`, que
vai para `Corpo::viva`, quanto da dele ainda aparece. `cenario::facho` põe dois: a lâmina que ilumina e o cone que se vê no ar.

**O que se vê é o que vale.** De onde a luz sai (`mar::LUZ`), a altura da pedra (`mar::ALTURA`) e até onde o espelho rebate (`mundo::REFLEXO`)
são números da regra que o desenho lê. Pedra que não faz sombra na regra tem `sombra: false` na tela.

## Modos invisíveis

Há alguém usando o computador: foto, robô, vitrine e janela escondida andam em fila, um por vez entre todos os programas, e tudo menos a
janela roda em prioridade baixa. `esperando a vez` é normal: outro teste está na placa de vídeo.

Opção escrita errada e modelo que quebra ao ser esculpido saem com erro, nunca em silêncio. Uma foto de qualquer momento, com o robô jogando
desde a primeira noite até lá:

```powershell
cargo run -p jogo -- --foto provas/mar.png --t 30
cargo run -p jogo -- --foto provas/asas.png --noite 2 --acha mariposa --tam 1600x900
cargo run -p jogo -- --foto provas/perto.png --acha corda --dist 40 --x 6 --z 5 --giro 30 --tomba 25 --medir
```

`--noite` (1) e `--t`, em segundos dela (12), dizem quando; `--acha` anda mais um pouco, até aparecer `corda`, `sino`, `cais`, `cheio` (três
barcos no mar), `mariposa`, `manivela`, `espelho` (a luz rebatida), `onda` (a crista a caminho) ou `manha` (a noite em longa exposição,
inteira com `--segundos 2.8`). O raio da noite 4 cai aos 76 s:
`--noite 4 --t 75.4 --segundos 0.7` é a foto do clarão. `--x`, `--z`, `--dist`, `--giro` e `--tomba` movem a câmera, que sem eles é a do jogo. `--medir`
diz quanto custa cada passe e quem mais pesa. Há também `--semente` (7), `--segundos` de vida antes da foto (0.5), `--escala` da imagem interna
(1), `--qualidade` de 0 a 2 (1) e `--quadros` somados na foto (24).

O robô joga com um mouse de mentira em cima da tela pronta, fotografa e confere: uns dois minutos e meio para todas as cenas. Sai com
erro e a lista do que falhou:

```powershell
cargo run -p jogo -- --robo provas/robo --tam 1600x900
cargo run -p jogo -- --robo provas/robo --cenas pedra,mariposa --so bateu
cargo run -p jogo -- --robo provas/robo --cenas noites --filme provas/noites.mp4 --medir --qualidade 2
cargo run -p jogo -- --robo provas/robo --cenas disco --grava
```

| Cena | O que prova |
|---|---|
| `titulo` | a capa, as opções e o botão que começa |
| `noites` | as noites 1 e 2 inteiras, com a manhã, a compra e a mariposa que estreia: os cinco primeiros minutos do desenho |
| `pedra` | o sino, a primeira batida, que só raspa, a que afunda no escuro e o barco que desvia com luz |
| `mariposa` | ela desiste sem luz, volta, tapa a lâmpada, leva três lanternas, e a manivela acende de novo |
| `perdeu` | a noite perdida, que repete com um barco de folga a mais |
| `pausa` | pausa, opções, teclado e modo foto |
| `disco` | gravar, sair, voltar, disco que recusa e arquivo cortado. Só roda com `--grava` |

`--filme` grava imagem e som na mesma marcha, sem tocar nada no computador. Pede o ffmpeg. O que se ouve também se mede assim:
filma uma cena e diz quantos dB cada acontecimento passa da música e do ambiente.

```powershell
node ferramentas/ouvir.mjs pedra
```

Janela de verdade, escondida, com o robô jogando: diz o tempo até o título, o meio, 95%, 99% e o pior quadro. E o ícone:

```powershell
cargo run -p jogo -- --janela 20
cargo run -p jogo -- --icone crates/jogo/icone.ico --modelo pesqueiro1
```

Cada tela da interface e cada modelo, sem o jogo. As fotos vão para `fotos`, na pasta dos compilados, e `--prefixo antes_` não deixa a
nova gravar por cima da que já existe:

```powershell
cargo run -p painel --example ver_painel -- pausa manha
cargo run -p barcos --example ver_barcos -- pesqueiro1 --prefixo antes_
cargo run -p letreiro --example ver_letreiro -- letreiro --titulo "Ação, já!"
```

A campanha inteira, sem tela: os cinco robôs jogam as 24 noites, e a tabela diz, por noite, quanto cada um salva, quanto repete, as lanternas
e as peças que tem, e quantas vezes cada coisa aconteceu. Um número mudou? Mude no `desenho.md` junto.

```powershell
cargo run -q --release -p simula --example partidas -- 40
```

## Receitas

**Família de modelos.** Cria o crate, o teste e o exemplo, e liga nos dois lugares que o jogo lê. Peça que a encomenda deixou maior que
8 mil triângulos, ou com a base fora do chão, entra em `PEDIDO`, no teste dela:

```powershell
node ferramentas/familia.mjs oficina "Bigorna, fole e fornalha."
```

**Barco novo.** Uma variante em `Tipo` (`simula/noite.rs`), com a noite de estreia, a peça no `CATALOGO` de `barcos` e o nome dela em `modelo`
(`jogo/atores.rs`). Esteira, fumaça e luzinhas saem dos pontos da peça.

**Coisa nova na noite.** `Mariposa` passa por todos os lugares: a linha em `Noite` e a estreia dela em `noite.rs`; `agenda`, que diz quando ela
chega, e o movimento em `voar`, em `mundo.rs`; a função que a desenha em `jogo/atores.rs`; e o que o robô faz com ela, em `robo.rs`.

**Acontecimento com som e faísca.** `Evento::Raspou` mostra o caminho: a variante em `simula/lib.rs`; o `push` em `mundo.rs`; o som em `sons.rs`
e o dono dele em `quem`, de `atores.rs` (o compilador cobra os dois); a faísca em `efeitos.rs` (ele também cobra: ali ninguém usa `_`).

```rust
Evento::Raspou(_) => self.em(Bloqueio, 1.2, c),                      // sons.rs
Evento::Raspou(_) => self.faiscas(c, 24, 2.6, cor::LUZ_QUENTE, 2.6), // efeitos.rs
```

**Cena do robô.** Uma função no `impl Jogador` e um item em `CENAS`:

```rust
fn acorda(&mut self) {
    self.comeca();                                   // noite 1, sempre a mesma
    let onde = |m: &Mundo| barco(m, 0).map(|b| b.p); // o mouse segue o primeiro barco
    let deu = self.ilumina(9.0, onde, |m| barco(m, 0).is_some_and(|b| b.corda > 0.0));
    self.foto("acorda");
    self.confere(deu, "a luz parada dá corda");
}
```

`joga` leva a noite até o fim com a cabeça do robô e fotografa a primeira vez de cada situação. Ela corre com passo largo, menos perto da foto e no
filme. `aperta("Opções")` acha o botão pelo que está escrito nele; `leva`, `clica` e `tecla` fazem o resto.

## Armadilhas

- **O programa final não tem terminal.** Sem um `|` depois, o PowerShell não espera nem mostra nada:
  `& "<compilados>/release/farol-de-lata.exe" --robo provas/robo | Out-Host; $LASTEXITCODE`.
- **Duas cópias do projeto com o mesmo `target-dir`** (`.cargo/config.toml`) se misturam: o cargo compara datas, não
  pastas, e usa o crate da outra sem avisar. Cada cópia com o seu.
- **Partida gravada**: a pasta é `dados`, ao lado do programa. Só `--grava` encosta nela. Não a ponha no pacote do jogo.
- **Campo novo em `Partida`** já nasce com o valor de `Default` quando a gravação é antiga; todo número novo entra na conferência de `abrir`.
- **Modelos em cache**: a primeira abertura esculpe tudo; as outras leem de `dados/acervo`. Mexer num crate refaz os
  modelos dele; mexer na `forja` ou em `acervo.rs`, os de todos. Não há o que apagar à mão.
- **A câmera está a 88 u.** Coisa de 0,1 u dá dois pixels e some: partícula que precisa ser vista tem de 0,15 u para cima.
- **Dois barcos com o mesmo número** viram um só na tela: `Atores` guarda por `id`. Cena que põe um barco à mão usa um número que a noite não
  usa, ou espera o primeiro chegar e toma o lugar dele.
- **Som que sai e ninguém ouve**: o robô confere o acontecimento, não o ouvido. `ferramentas/ouvir.mjs` mede: aviso precisa passar uns 10 dB da
  chuva e da música. `SOBRE`, em `sons.rs`, empurra todos de uma vez.
- **Compilar com menos força**: `$env:CARGO_BUILD_JOBS = 3` antes do comando deixa o computador livre para quem está nele.
- **Meça no `--release`**: em `dev` o código daqui sai com otimização leve. Outros programas usam a mesma placa, por isso
  `--medir` mostra o quarto mais rápido.
- **Windows e Linux**: caixa de aviso, ícone e pasta do jogador mudam só em `sistema.rs`.
