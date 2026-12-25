# Quadro de pesquisa

Uma mesa sem fim com o veredito, o mercado, os jogos parecidos, a arte e o desenho do jogo. `node montar.mjs` confere tudo e escreve
`index.html`, que abre com dois cliques. Precisa do Node; as provas, do Edge que vem no Windows; `tecido.mjs` e `fotos.mjs`, do ffmpeg.
Nada se instala nem se baixa. Os comandos daqui rodam dentro de `docs/pesquisa`.

Enquanto não há `dados/` nem `textos.mjs`, ele monta o jogo inventado de `exemplo/`. Monte uma vez e olhe: é o nível a alcançar.

## De quem é cada arquivo

| Deste jogo: você escreve | O que é |
|---|---|
| `dados/*.json` | A pesquisa, no formato de `CONTRATO.md`. Se falta um arquivo, as seções dele somem sem deixar buraco. |
| `../desenho.md` | O desenho do jogo. Todo número de "Nosso jogo" é procurado nele. |
| `textos.mjs` | O que se lê na mesa, um `export const` por seção. Seção que você não escreve some. |
| `fotos.json` | O que cada foto do nosso jogo vai mostrar, e como tirá-la. Enquanto ela não existe, sai o esboço. |
| `desenhos.svg` | O emblema do jogo, o personagem, as coisas da régua de tamanho e, se quiser, o esboço de uma foto que falta (`esboco-<nome da foto>`). |
| `temas/<nome>/` | A cara: `tema.css`, `desenhos.svg` e `tecido.jpg`. |

O resto é molde e não sabe de que jogo se trata. Não apague `exemplo/` nem `temas/arte-final/`: contrato, provas e a lista de cores saem deles.

## Do JSON ao quadro

1. **Dados.** Cada frente grava o arquivo dela e roda `node validar.mjs mercado` até ler `ok     dados/mercado.json`. Depois, `node validar.mjs`
   sem nada compara um arquivo com o outro. `node provas/imagens.mjs` põe em `rascunho/imagens/` toda imagem citada, ao lado do que ela devia
   mostrar: abra as folhas e troque a que mente.
2. **Desenho.** Escreva `docs/desenho.md` com número em tudo.
3. **Textos.** Copie para cá `exemplo/textos.mjs`, `exemplo/fotos.json` e `exemplo/desenhos.svg`, só os que ainda não estão aqui, e
   troque o conteúdo inteiro. Comece pelo `veredito`; depois `jogo`, porque `parecidos.entrou` aponta para os títulos dele.
4. **Tema.** Copie `temas/arte-final` para `temas/<nome>`, vista (veja "O tema") e ponha o nome em `quadro.tema`. Depois de escolher `--mesa` e
   `--tecido`, rode `node tecido.mjs <nome>`: sem isso fica a textura do tema copiado.
5. **Monte.** `node montar.mjs` mostra todos os erros de uma vez, com o lugar e o conserto. Este é de verdade:

   ```
   FALHA  veredito.fatos[1]: o número 340 não está em mercado/mecanicas/Orientar quem não vê nem em mercado/lancamento/Demo. A linha: "340 mil". Corrija o número.
   Parei: 1 para consertar. index.html ficou como estava.
   ```

   Quando passa, ele diz `ok     index.html: ...` e a lista do que ainda falta.
6. **Prove e olhe.** `node provas/provas.mjs`, `node provas/olhar.mjs`, e abra as fotos. Conserte, monte, olhe de novo: três voltas, no mínimo.
7. **Fotos, horas depois.** Com o jogo compilado, `node fotos.mjs` tira as que faltam e monta de novo; `node fotos.mjs capa` refaz uma, e
   `node fotos.mjs tudo`, todas. Ele acha o programa por `ferramentas/projeto.mjs`, na raiz do projeto. Conte uns 24 s por foto num jogo pesado.
   Receita sem `opcoes` é foto posta à mão: conte num comentário de `textos.mjs`, ao lado do bloco que a usa, como ela foi feita.
   O jogo mudou de cara? Refaça todas de uma vez, as de mão também: foto velha ao lado de foto nova desmente a mesa.

**Não é para vender?** Sem `mercado.json` e `concorrentes.json` o quadro sai com veredito, parecidos, arte, nosso jogo e fontes. **Não vale fazer?**
Deixe `aposta`, `jogo` e `vender` fora de `textos.mjs`.

## Como escrever

Na mesa ficam o título, uma linha (`t`) e a assinatura (`quem`). No cartão, que abre com um clique, ficam `licao`, `prova`, `levamos`, `evitamos` e as
fontes. Quem só passa os olhos pela mesa tem de sair com a resposta.

| Em vez de | Escreva |
|---|---|
| "Análise de mercado" | "A prateleira muda *a chance*" (título de duas a cinco palavras, que afirma) |
| "O gênero tem ótimo potencial" | "9,8% dos jogos de comunicação passam de mil avaliações. Na loja inteira, 3,8%." |
| "Há risco de retenção" | "Em Alô, Base, 38% param antes da primeira hora." |
| Levamos: "a boa comunicação" | Levamos: "O papel na frente de tudo e o volante fora do alcance." |
| Evitamos: "complexidade em excesso" | Evitamos: "Dar um freio de emergência ao jogador." |

- **Comece pela resposta,** e conte o que pesa contra nós com a mesma letra. O risco vai para a mesa, em `aposta.risco` e `equipes.contra`.
- **O primeiro painel basta sozinho:** o que se faz, o que se ganha, quem atrapalha e como se perde, antes de qualquer número. Se a pesquisa mudou a
  ideia, diga ali: chegou assim, ficou assim.
- **Título não diz mais que o número.** Contagem de loja mostra o que anda junto, não o que causa. Olhe o gráfico do mesmo painel: se a barra mais
  alta não é a nossa, diga por que não fomos atrás dela.
- **Quem mais se parece conosco vem primeiro,** em `vizinhos.destaques`. Se ele já faz a nossa ideia, diga o que sobra de só nosso.
- **Conta feita por nós se diz nossa** na linha, e não só no cartão. Confiança baixa também.
- **Quem põe dinheiro procura três coisas:** o que a pesquisa mudou na ideia (`veredito.mudou`), quanto custa e quanto volta (`equipes.conta`) e quando
  sai (`vender.calendario`). São chaves opcionais, como todas as que levam `?` em `CONTRATO.md`: sem elas, o lugar some.
- **A capa se julga na prateleira:** `vender.vizinhas` põe a nossa ao lado de três concorrentes, do mesmo tamanho, que é como a loja a mostra.
- **Quem chegou perto vai na mesa,** em `aposta.trio[].perto` e em `perto` de cada vizinho: quem procura e acha sozinho deixa de acreditar no resto.
- **Todo número tem `de`,** o lugar de onde veio: `de: ['mercado/mecanicas/Orientar quem não vê']`. Ele tem de estar lá igual; 5200000 no dado vale
  "5,2 milhões" no texto, e "uns 5 milhões" não passa. Número do nosso jogo é o do `desenho.md`.
- **A assinatura é a da fonte:** `quem: 'Boletim Inventado, mai/2026'`. Se a conclusão é sua, escreva "Leitura nossa de Torre Muda e Alô, Base";
  se a conta é sua, "Contagem nossa na Steam, dez/2026". Número que cita lugar de confiança baixa sai riscado embaixo, sozinho.
- **`*Asteriscos*` põem o trecho na cor do nosso jogo.** Um trecho por título, e é o que surpreende.
- **`veio: null`** diz no cartão que a ideia é nossa. Só use se procurou e não achou outro jogo com ela.

## Os blocos de "Nosso jogo"

De 1 a 4 painéis em `jogo`, cada um com os blocos que você escolher. A mesa tem 12 colunas; blocos seguidos que somam 12 ficam lado a lado.

| Tipo | Colunas | Serve para |
|---|---|---|
| `tela` | 7 | A foto que explica o jogo. Abre o primeiro painel, com `laco` ao lado. |
| `laco` | 5 | O que se repete, em 3 a 5 verbos. A tensão vai em `fecho`. |
| `cartoes` | 12 | Quem aparece, lugares, ferramentas, poderes: foto, uma linha e o truque. |
| `ciclo` | 12 | As partes de um dia ou de uma partida, com a duração de cada uma. |
| `minutos` | 12 | Os primeiros cinco minutos, em 4 a 7 batidas. |
| `numeros` | 5 | Os números que já vão para o código. Cabe ao lado de `minutos` com `colunas: 7`. Com 8 ou mais sai um por linha; com 12, lado a lado. |
| `niveis` | 12 | Mundos, capítulos, fases: o que se abre e quando. |
| `antes_depois` | 5 | Uma escolha que se vê: o mesmo lugar em duas fotos. |

## O tema

A mesa é um lugar que pertence ao jogo: o de costura vive na mesa do alfaiate, o de farol na carta náutica, o de oficina na bancada. Vêm dois
prontos para estudar, e não para usar: `arte-final`, a prancha de uma revista, e `rali`, a lateral de um carro. Responda antes de escolher cor:

1. **Em que superfície essa gente trabalha?** `--mesa` e `--tecido`, e o fundo em `html.na-mesa .mundo::before`.
2. **Com que se escreve e se risca nela?** Os títulos (`.titulo`) e a linha que liga os painéis (`.fio-1` a `.fio-3`): giz e alinhavo, rota de navio.
3. **Como se prende uma foto ali?** `.foto`: alfinete, fita, tacha, cola.
4. **Onde se anota uma dúvida?** `.retalho` é a ressalva; `.duvida`, a barra que é só estimativa.
5. **O que ficou largado em cima?** `solto-1`, `solto-2`... em `temas/<nome>/desenhos.svg`. Um ou dois, bem desenhados.
6. **Que cor não aparece em mais nada?** `--nosso`. É o emblema, o nosso ponto no mapa, o trecho do título. Se outra coisa usa, ela para de avisar.

Mantenha todos os nomes de `temas/arte-final/tema.css`, que explica cada um; se faltar algum, `montar.mjs` diz qual. As texturas abaixo ficaram boas:

| `--tecido` | `--mesa` em que foi testado | Mundo |
|---|---|---|
| `feltro` | `oklch(.30 .045 134)` | alfaiate, carteado, bilhar |
| `papel` | `oklch(.93 .018 85)`; de noite, `oklch(.255 .035 245)` com força .7 | caderno, prancha; planta, carta náutica |
| `cortica` | `oklch(.67 .075 66)` e `--tecido-outra: oklch(.42 .055 48)` | investigação, escola |
| `madeira` | `oklch(.44 .065 52)`; escura, `oklch(.33 .045 52)` com força .8 | bancada, balcão, convés |
| `ardosia` | `oklch(.29 .014 230)` | lousa, cozinha, templo |
| `metal` | escovado, `oklch(.70 .008 250)`; pintado, `oklch(.40 .125 259)` com outra `oklch(.70 .012 250)` | nave, garagem, robô |
| `lona` | `oklch(.80 .032 88)` | barraca, circo, expedição |

Letra só da pasta `fontes/`: `newsreader` tem voz de jornal; `alegreya-sans`, de caderno, e aguenta texto pequeno; `barlow-condensed`, de placa de estrada;
`londrina-solid`, de cartaz recortado à mão; `jetbrains-mono`, de máquina; `overlock`, de rótulo de geleia. Uma para título e uma para texto bastam.
Fuja do que toda máquina faz: creme com serifa e terracota, preto com neon, degradê roxo, vidro, caixas iguais em grade, rótulo em maiúsculas em
cima de cada título, emoji de ícone.

## As provas

| Comando | Leva | Diz |
|---|---|---|
| `node provas/provas.mjs` | 3 a 4 min | Tudo: `molde`, `mesa`, `uso`, `casos` e `celular`. Escreva só os grupos que quiser (`mesa` leva 1 min). |
| `node provas/olhar.mjs` | 3 min | Umas 80 fotos em `rascunho/olhar/`: abra primeiro `1920-tudo`, `1920-veredito`, `1366-vizinhos`, `1366-cartao` e `390-tela`. |
| `node provas/olhar.mjs tudo jogo-2` | 15 s | Só estes painéis: `veredito`, `aposta`, `mercado`, `equipes`, `mecanicas`, `parecidos`, `outros`, `vizinhos`, `arte-1`, `arte-regras`... |

Prova que passa não quer dizer quadro bonito. Para usar a página de verdade sem abrir janela, um roteiro em `rascunho/`:

```js
import { abre, desliga } from '../provas/navegador.mjs';
const p = await abre({ w: 1366, h: 768 });    // também: movel: true (dedo), semInternet: true, calma: true (sem animação)
await p.vai('mercado');                       // pula para um painel
await p.clica('#mercado .linha .abre');       // clica no primeiro que casar; p.tecla('Escape') fecha
await p.foto('rascunho/cartao.jpg');          // caminho a partir de onde você rodou
await p.tecla('5'); await p.pousa();          // voa até a quinta aba e espera chegar
await p.roda(600, 400, -240); await p.arrasta([900, 400], [600, 400]); await p.tamanho(700, 900); // aproxima, arrasta, muda a janela
console.log(await p.js('location.hash'), p.erros()); await p.fecha(); await desliga();
```

## Armadilhas

- **Painel tem altura:** uns 700 px. Além disso ele encolhe para caber, e a letra chega miúda na tela de 1366. A prova diz qual e quanto.
- **Título largo empurra o painel:** passando de uns 23 sinais, ele encosta nos botões de cima em 1366, o painel desce e a letra encolhe.
- **Recorte que come a lição:** `foco: "inteira"` mostra a imagem toda, com faixa dos lados. Na foto nossa que ainda não dá para tirar, `falta: "Falta o modelo"`
  diz o motivo no esboço, também no pequeno.
- **Foto de perto promete demais:** quando a câmera dela não é a do jogo, ponha `selo: "de perto"` na receita. Para ampliar sem trocar de câmera, `recorte`
  tira um pedaço de foto grande, e `detalhe`, no bloco `tela`, põe a ampliação ao lado da tela inteira. Se a foto tem um canto vazio, `.lupa` no `tema.css` a leva para lá.
- **Mapa cheio:** se dois nomes não cabem, separe os pontos em `concorrentes.mapa`, dê nome curto em `vizinhos.curtos` ou tire capas em `vizinhos.capas`.
- **Esboço errado:** `plano: "retrato"` desenha gente. Barco, bicho e máquina são `detalhe`, que sai como folha ou roda. Não parece com a coisa? Desenhe
  `<symbol id="esboco-<nome da foto>" viewBox="0 0 320 200">` em `desenhos.svg`, com `var(--esboco-traco)`, `--esboco-tom` e `--esboco-seta`.
- **Régua que mente:** em `desenhos.svg`, o viewBox tem a proporção da medida em `arte.json`. Junte na régua coisas que se comparam: um prédio esmaga a xícara.
- **Número por extenso não é conferido.** "Nove meses" passa mesmo errado: número de pesquisa vai em algarismo.
- **Dentro de um aplicativo,** página aberta pelo caminho não carrega foto de fora. Rode `node servir.mjs` e abra o endereço que ele diz.
- **`index.html` não anda sozinho,** porque letra, foto e textura são arquivos ao lado, e não se edita: mude a origem e monte. Só `quadro.css` e as cores do
  tema valem sem montar.
- **Rascunho é em `rascunho/`,** aqui dentro. Apague no fim.
