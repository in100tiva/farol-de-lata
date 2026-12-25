<!-- Escrito por "node validar.mjs contrato" a partir de contrato.mjs. Não edite aqui: mude lá e rode de novo. -->
# Contrato dos dados

Cada frente de pesquisa grava **um** arquivo em `docs/pesquisa/dados/` e roda `node validar.mjs dados/<arquivo>.json` até sair "ok". As chaves são estas, sem inventar nem renomear. **Leia até "O que se repete" e, depois, só a seção do seu arquivo.** O que aparece mais de uma vez na mesma seção é explicado na primeira.

1. **Número tem fonte e data.** O que você não confirmou fica de fora, entra com confiança `baixa` ou vai para `lacunas`.
2. **Palavra tem teto.** Os textos vão direto para a mesa e para os cartões; o que passa do teto não cabe. Português do Brasil, frase curta, sem enfeite.
3. **Manchete afirma.** "Falar já é jogar" serve. "Análise de comunicação" não.
4. **Imagem é endereço**, conferido (responde 200, tipo de imagem). Nenhum arquivo de outro jogo entra na pasta.
5. **O mesmo jogo tem o mesmo nome e o mesmo total de avaliações** em todos os arquivos.

## O que se repete

- **data**: `"2026-09-27"`, `"2026-09"` ou `"2026"`, entre aspas. Nunca depois de `lido_em`.
- **confianca**: `alta` é número lido na origem; `media`, fonte boa com conta ou interpretação no meio; `baixa`, estimativa, contagem nossa ou uma fonte fraca só.
- **fontes**: lista de fichas assim. A assinatura do quadro ("Nome do site, mês/ano") sai de `quem` e `data`.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `quem` | texto, até 6 palavras | Quem publicou, com o nome que a pessoa conhece. O mesmo site leva sempre o mesmo nome. |
| `titulo` | texto, até 24 palavras (pode faltar) | Título da página. |
| `url` | endereço | Endereço completo da página lida, e não o da entrada do site. |
| `data` | data | Data da página. Se ela não tem data, o dia em que você leu. |
| `diz` | texto, até 35 palavras (pode faltar) | O que a página diz, com o número. É por aqui que o cético confere. |

## dados/mercado.json

Que gêneros e mecânicas dão retorno, quem já conseguiu com equipe pequena, como se lança e o que pesa contra.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `exemplo` | texto, até 30 palavras (pode faltar) | Só existe nos dados inventados da pasta exemplo, e põe um aviso na página. Em pesquisa de verdade, não escreva. |
| `lido_em` | data | Dia em que a pesquisa deste arquivo fechou. |
| `veredito` | texto, até 90 palavras | Vale fazer? Com que recorte, a que preço, com que risco? Se do jeito que a ideia chegou ela não se paga, diga isso e diga que recorte se paga. |
| `reguas` | lista de 1 a 2 | Cada jeito de medir a chance de dar certo. Taxas de réguas diferentes nunca se comparam. |
| `reguas[].nome` | texto, até 3 palavras | Nome curto, que vai em cima da coluna. Ex.: "Régua larga". |
| `reguas[].quem_e` | texto, até 8 palavras (pode faltar) | Quem fez a conta, se o nome da coluna não disser. Ex.: "do site How To Market A Game". |
| `reguas[].conta` | texto, até 45 palavras | Que jogos entram na conta, de que período, e o que vale como acerto. |
| `reguas[].media` | número de 0 a 100 (pode faltar) | A mesma taxa para todos os jogos dessa régua, em %. Vira a linha tracejada do gráfico. |
| `reguas[].fontes` | lista de 1 a 8 fontes |  |
| `generos` | lista de 4 a 14 | O gênero do jogo, os vizinhos que disputam o mesmo jogador e os que mais pagam hoje. Peça de 8 a 12. |
| `generos[].nome` | texto, até 4 palavras | Nome curto do gênero, como na barra do gráfico. Ex.: "Corrida de arcade". |
| `generos[].taxas` | lista de 1 a 2: número de 0 a 100 ou null | De cada 100 lançados, quantos acertam: uma taxa por régua, na ordem de `reguas`. null onde a régua não mediu. |
| `generos[].estimada` | true ou false (pode faltar) | true quando a taxa é contagem nossa ou estimativa. A barra sai riscada. |
| `generos[].por_ano` | texto, até 16 palavras (pode faltar) | Quantos jogos saem por ano. Ex.: "221 em 2025, 251 até set/2026". |
| `generos[].receita` | texto, até 6 palavras (pode faltar) | Quanto rende um jogo comum do gênero. Ex.: "US$ 150 a 400 mil". Se ninguém publica receita, a mediana de avaliações: "mediana: 7 avaliações". Sem moeda em nenhum gênero, a coluna se chama "Avaliações do jogo mediano". |
| `generos[].preco` | texto, até 16 palavras (pode faltar) | Preço comum de quem acerta. |
| `generos[].equipe` | texto, até 16 palavras (pode faltar) | Tamanho comum da equipe e tempo de obra. |
| `generos[].leitura` | texto, até 32 palavras | O que os vencedores têm em comum. É a primeira linha do cartão. |
| `generos[].nosso` | true ou false (pode faltar) | true nas prateleiras em que o nosso jogo entra. No máximo 3. |
| `generos[].levamos` | texto, até 18 palavras | O que o nosso jogo faz com isso. Concreto: um gesto, uma regra, um lugar. |
| `generos[].evitamos` | texto, até 18 palavras | O erro que não vamos repetir. |
| `generos[].confianca` | `alta`, `media` ou `baixa` | alta: número lido na origem. media: fonte boa, com conta ou interpretação no meio. baixa: estimativa, contagem nossa ou uma fonte fraca só. |
| `generos[].fontes` | lista de 1 a 8 fontes |  |
| `precos` | ficha { } (pode faltar) | Chance de acerto por faixa de preço. Sem isso, o gráfico não aparece. |
| `precos.mede` | texto, até 12 palavras | O que a altura da coluna mede. Ex.: "% com mil avaliações, por preço em US$". |
| `precos.series` | lista de 1 a 2: texto, até 3 palavras cada | Nome de cada série. Ex.: ["aconchegante", "colônia"]. |
| `precos.faixas` | lista de 3 a 6 |  |
| `precos.faixas[].faixa` | texto, até 4 palavras | Ex.: "10 a 15". |
| `precos.faixas[].valores` | lista de 1 a 2: número ou "<5" | Um valor por série. |
| `precos.faixas[].nossa` | true ou false (pode faltar) | true na faixa em que vamos vender. Só uma. |
| `precos.confianca` | `alta`, `media` ou `baixa` |  |
| `precos.fontes` | lista de 1 a 8 fontes |  |
| `mecanicas` | lista de 5 a 16 | Mecânicas com prova de que vendem agora. Peça de 10 a 12, com pelo menos duas que ficam de fora. |
| `mecanicas[].nome` | texto, até 8 palavras | A mecânica, sem enfeite. Ex.: "O jogador orienta quem não vê". |
| `mecanicas[].titulo` | texto, até 4 palavras | Manchete que afirma o que ela ensina. Ex.: "Falar já é jogar". |
| `mecanicas[].o_que_e` | texto, até 28 palavras | Para quem nunca jogou entender. |
| `mecanicas[].por_que_paga` | texto, até 18 palavras | Por que rende para equipe pequena. Vai na mesa. |
| `mecanicas[].prova` | texto, até 18 palavras | O número mais forte, com o nome do jogo. Vai na mesa. |
| `mecanicas[].evidencia` | texto, até 38 palavras (pode faltar) | O resto da prova: outros jogos, outros números, prazo. |
| `mecanicas[].exemplos` | lista de 2 a 6 |  |
| `mecanicas[].exemplos[].jogo` | texto, até 12 palavras | Nome do jogo, igual em todos os arquivos. |
| `mecanicas[].exemplos[].appid` | inteiro de 1 a 1.000.000.000 (pode faltar) | Número do jogo na Steam (appid), se ele tiver. |
| `mecanicas[].exemplos[].avaliacoes` | inteiro de 0 a 100.000.000 | Total de avaliações na loja. O mesmo jogo tem de ter o mesmo total em todo arquivo (tolerância de 3%). |
| `mecanicas[].exemplos[].pct_positivas` | número de 0 a 100 (pode faltar) | Porcentagem positiva. |
| `mecanicas[].exemplos[].url` | endereço | Página de onde saiu a contagem. |
| `mecanicas[].exemplos[].lido_em` | data | Dia da leitura. |
| `mecanicas[].imagem` | endereço (pode faltar) | Captura de um dos exemplos, com a mecânica acontecendo. |
| `mecanicas[].custo` | `baixo`, `medio` ou `alto` | Quanto custa fazer, para uma equipe pequena. |
| `mecanicas[].encaixe` | inteiro de 0 a 10 | Quanto serve a ESTE jogo. De 9 a 10 vem primeiro; 8, depois; 7 é só tempero; abaixo disso fica de fora. |
| `mecanicas[].motivo_encaixe` | texto, até 30 palavras | Por que essa nota. No tempero, vai na mesa: curto. |
| `mecanicas[].levamos` | texto, até 18 palavras |  |
| `mecanicas[].evitamos` | texto, até 18 palavras |  |
| `mecanicas[].confianca` | `alta`, `media` ou `baixa` |  |
| `mecanicas[].fontes` | lista de 1 a 8 fontes |  |
| `equipes` | lista de 0 a 9 | Equipes pequenas com venda de verdade: quem fez, em quanto tempo e quanto vendeu. O quadro faz a conta por pessoa e mês. |
| `equipes[].jogo` | texto, até 12 palavras |  |
| `equipes[].faz` | texto, até 7 palavras | O que o jogo é. Ex.: "laço curto de melhoria". |
| `equipes[].pessoas` | inteiro de 1 a 200 (pode faltar) |  |
| `equipes[].meses` | número de 1 a 120 (pode faltar) | Meses de trabalho até o lançamento. |
| `equipes[].prazo` | texto, até 5 palavras (pode faltar) | Como a fonte disse o prazo, quando ele não é redondo. Ex.: "4 meses e pouco". |
| `equipes[].copias` | inteiro de 1 a 1.000.000.000 (pode faltar) | Cópias vendidas. Com `pessoas` e `meses`, a equipe entra na conta por pessoa e mês. |
| `equipes[].em` | texto, até 5 palavras (pode faltar) | Em quanto tempo vendeu. Ex.: "em 20 dias". |
| `equipes[].receita_usd` | inteiro de 1 a 10.000.000.000 (pode faltar) | Faturamento bruto em dólar. Serve sozinho, para quem não diz o tamanho da equipe. |
| `equipes[].estimada` | true ou false (pode faltar) | true quando a venda é estimativa de fora. |
| `equipes[].imagem` | endereço (pode faltar) | Captura do jogo. |
| `equipes[].confianca` | `alta`, `media` ou `baixa` |  |
| `equipes[].fontes` | lista de 1 a 8 fontes |  |
| `lancamento` | lista de 3 a 16 | Capa, vídeo curto, demo, festival, preço, idiomas, Brasil. |
| `lancamento[].tema` | texto, até 4 palavras | O assunto, usado para escolher a lição em textos.mjs. Ex.: "Demo", "Capa", "Brasil". |
| `lancamento[].titulo` | texto, até 5 palavras | Manchete que afirma. Ex.: "Demo meses antes". |
| `lancamento[].linha` | texto, até 24 palavras | A lição em uma linha, com número. Vai na mesa. |
| `lancamento[].dado` | texto, até 45 palavras | A prova inteira: jogo, número, período. |
| `lancamento[].levamos` | texto, até 18 palavras |  |
| `lancamento[].confianca` | `alta`, `media` ou `baixa` |  |
| `lancamento[].fontes` | lista de 1 a 8 fontes |  |
| `avisos` | lista de 3 a 14 | O que pesa contra. Inclua o que joga contra a própria ideia. |
| `avisos[].risco` | texto, até 6 palavras | Manchete do risco. Ex.: "Copiar ficou rápido". |
| `avisos[].linha` | texto, até 24 palavras | O risco em uma linha, com número. Vai na mesa. |
| `avisos[].dado` | texto, até 45 palavras | O que já derrubou jogos parecidos, com dado. |
| `avisos[].o_que_fazemos` | texto, até 18 palavras |  |
| `avisos[].confianca` | `alta`, `media` ou `baixa` |  |
| `avisos[].fontes` | lista de 1 a 8 fontes |  |
| `lacunas` | lista de 0 a 8: texto, até 24 palavras cada (pode faltar) | O que você procurou e não conseguiu confirmar. Vai para a seção Fontes: esconder isso é pior que não saber. |

**Teto do cartão.** Estes campos saem juntos em um cartão e somam até 90 palavras, mesmo com cada um dentro do limite dele:

- `generos`: `leitura` + `levamos` + `evitamos`
- `mecanicas`: `o_que_e` + `prova` + `evidencia` + `levamos` + `evitamos`
- `lancamento`: `linha` + `dado` + `levamos`
- `avisos`: `linha` + `dado` + `o_que_fazemos`

Exemplo, com um item de cada lista. O jogo e os números são inventados:

```json
{
  "lido_em": "2026-12-20",
  "veredito": "Vale fazer como jogo de comunicação, não como jogo de corrida. Corrida pequena quase não passa de mil avaliações; jogo em que se fala e alguém obedece passa bem mais. O recorte: uma pessoa no banco do lado, quatro pilotos teimosos, trechos de menos de quatro minutos. Preço perto de US$ 10. O volante fica fora, porque volante põe o jogo na prateleira errada e triplica o trabalho. O maior risco é a piada acabar antes da primeira hora.",
  "reguas": [
    {
      "nome": "Régua larga",
      "conta": "Todo jogo com a etiqueta, lançado de janeiro de 2024 a junho de 2025. Acerto é passar de mil avaliações.",
      "media": 3.8,
      "fontes": [{"quem": "Índice Inventado", "titulo": "Gêneros medidos em 2026", "url": "https://indice-inventado.invalid/generos", "data": "2026-09-14", "diz": "Na loja inteira, 3,8% dos jogos passam de mil avaliações."}]
    }
  ],
  "generos": [
    {
      "nome": "Cooperativo caótico",
      "taxas": [12.6,4.4],
      "por_ano": "188 em 2025, 240 até set/2026",
      "receita": "US$ 200 a 600 mil",
      "preco": "US$ 7 a 12",
      "equipe": "3 a 6 pessoas, 14 meses",
      "leitura": "Vence quem faz a falha render risada em vídeo curto. Quase todos cabem em uma frase que começa por um verbo.",
      "levamos": "A falha engraçada: carro no mato, cabra no capô, piloto olhando para você.",
      "evitamos": "Depender de quatro amigos com a noite livre.",
      "confianca": "alta",
      "fontes": [{"quem": "Índice Inventado", "titulo": "Cooperativo caótico", "url": "https://indice-inventado.invalid/generos/cooperativo", "data": "2026-09-14"}]
    }
  ],
  "precos": {
    "mede": "% com mil avaliações, por preço em US$",
    "series": ["comunicação", "corrida"],
    "faixas": [{"faixa": "até 5", "valores": [3.1, "<2"]}],
    "confianca": "media",
    "fontes": [{"quem": "Índice Inventado", "titulo": "Preço e chance", "url": "https://indice-inventado.invalid/precos", "data": "2026-09-14"}]
  },
  "mecanicas": [
    {
      "nome": "Orientar quem não vê",
      "titulo": "Falar já é jogar",
      "o_que_e": "Uma pessoa sabe o caminho e não controla nada. A outra controla e não sabe o caminho.",
      "por_que_paga": "Uma regra só, sem conteúdo novo, e cada erro vira história para contar.",
      "prova": "Torre Muda: 310 mil cópias em um ano, com 2 pessoas na equipe.",
      "evidencia": "Alô, Base chegou a 5.120 avaliações com o mesmo truque ao contrário: quem joga escuta e obedece. Os dois mostram o papel na capa.",
      "exemplos": [{"jogo": "Torre Muda", "appid": 9000001, "avaliacoes": 8412, "pct_positivas": 94, "url": "https://loja-inventada.invalid/app/9000001", "lido_em": "2026-12-20"}],
      "custo": "baixo",
      "encaixe": 10,
      "motivo_encaixe": "É o jogo inteiro: o copiloto sabe a estrada, e o piloto tem o volante.",
      "levamos": "O papel na frente de tudo e o volante fora do alcance.",
      "evitamos": "Dar um freio de emergência ao jogador. Sem controle, a nota importa.",
      "confianca": "alta",
      "fontes": [{"quem": "Boletim Inventado", "titulo": "Torre Muda, um ano depois", "url": "https://boletim-inventado.invalid/torre-muda", "data": "2026-05-08", "diz": "310 mil cópias em um ano, com 2 pessoas na equipe."}]
    }
  ],
  "equipes": [
    {
      "jogo": "Torre Muda",
      "faz": "orientar pilotos por rádio",
      "pessoas": 2,
      "meses": 9,
      "copias": 310000,
      "em": "em um ano",
      "confianca": "alta",
      "fontes": [{"quem": "Boletim Inventado", "titulo": "Torre Muda, um ano depois", "url": "https://boletim-inventado.invalid/torre-muda", "data": "2026-05-08"}]
    }
  ],
  "lancamento": [
    {
      "tema": "Capa",
      "titulo": "O papel vai na capa",
      "linha": "Capa com a mão segurando alguma coisa teve 2,1 vezes mais cliques que capa com veículo.",
      "dado": "Medição de 300 capas de jogos pequenos em 2026. As dez melhores mostram uma mão, um papel ou uma ferramenta; nenhuma mostra só um veículo.",
      "levamos": "Mão, papel rabiscado e, atrás, a cerca chegando.",
      "confianca": "media",
      "fontes": [{"quem": "Boletim Inventado", "titulo": "300 capas", "url": "https://boletim-inventado.invalid/capas", "data": "2026-06-22"}]
    }
  ],
  "avisos": [
    {
      "risco": "A piada pode acabar",
      "linha": "Em Alô, Base, 38% param antes da primeira hora.",
      "dado": "Quem parou disse, nas críticas, que já tinha visto todas as ordens. A equipe consertou com personagens de temperamento diferente, dois meses depois.",
      "o_que_fazemos": "Um piloto novo por rali, e nota escrita por quem joga.",
      "confianca": "media",
      "fontes": [{"quem": "Revista de Mentira", "titulo": "Por que rimos de quem obedece", "url": "https://revista-de-mentira.invalid/obedece", "data": "2026-02-11", "diz": "38% dos jogadores param antes de 60 minutos."}]
    }
  ],
  "lacunas": ["Quantos jogos de comunicação saíram só em celular.", "Se o público de rali aceita um jogo sem volante."]
}
```

## dados/mecanicas.json

Como fazer o verbo do jogo divertir por horas. Quase tudo daqui alimenta o `docs/desenho.md`; no quadro, aparece quando um texto cita.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `exemplo` | texto, até 30 palavras (pode faltar) | Só existe nos dados inventados da pasta exemplo, e põe um aviso na página. Em pesquisa de verdade, não escreva. |
| `lido_em` | data | Dia em que a pesquisa deste arquivo fechou. |
| `licoes` | lista de 5 a 30 | Lições de quem já resolveu os verbos deste jogo. |
| `licoes[].tema` | texto, até 10 palavras | O problema de projeto. Ex.: "Repetir a mesma ordem cansa". |
| `licoes[].evidencia` | texto, até 60 palavras | Quem passou por isso, o que fez e o que aconteceu, com data. |
| `licoes[].regra_para_nos` | texto, até 35 palavras | A regra que isso vira no nosso jogo, em frase com verbo. |
| `licoes[].numero_sugerido` | texto, até 40 palavras (pode faltar) | O número que dá para pôr no código, e de onde ele saiu. |
| `licoes[].confianca` | `alta`, `media` ou `baixa` | alta: número lido na origem. media: fonte boa, com conta ou interpretação no meio. baixa: estimativa, contagem nossa ou uma fonte fraca só. |
| `licoes[].fontes` | lista de 1 a 8 fontes |  |
| `progressao` | lista de 3 a 14 | A economia ou a progressão, passo a passo. É matéria-prima do docs/desenho.md. |
| `progressao[].passo` | texto, até 6 palavras | Nome do passo. |
| `progressao[].quando` | texto, até 8 palavras | Em que momento da partida ou da campanha. |
| `progressao[].o_que_muda` | texto, até 28 palavras | O que o jogador passa a poder, ou a sofrer. |
| `progressao[].numero` | texto, até 24 palavras (pode faltar) | Custo, prazo ou quantidade. |
| `ameacas` | lista de 0 a 12 (pode faltar) | Inimigos, obstáculos ou quebra-cabeças. |
| `ameacas[].nome` | texto, até 4 palavras |  |
| `ameacas[].faz` | texto, até 18 palavras | O que ela faz. |
| `ameacas[].pede` | texto, até 18 palavras | A resposta diferente que ela pede do jogador. |
| `diferenciais` | lista de 3 a 6 |  |
| `diferenciais[].titulo` | texto, até 5 palavras | Manchete que afirma. Ex.: "A nota é sua". |
| `diferenciais[].ideia` | texto, até 28 palavras | O que nenhum concorrente tem. |
| `diferenciais[].por_que_e_novo` | texto, até 50 palavras | Onde você procurou e não achou. |
| `diferenciais[].custo` | texto, até 24 palavras | Quanto dá para fazer. |
| `diferenciais[].risco` | texto, até 45 palavras | Como pode dar errado. |
| `diferenciais[].fontes` | lista de 1 a 8 fontes |  |
| `primeiros_5_minutos` | lista de 6 a 16 |  |
| `primeiros_5_minutos[].segundo` | inteiro de 0 a 300 | Segundo da partida em que a batida começa. |
| `primeiros_5_minutos[].o_que_acontece` | texto, até 35 palavras |  |
| `primeiros_5_minutos[].o_que_ensina` | texto, até 18 palavras | O que o jogador aprende sem ninguém explicar. |
| `lacunas` | lista de 0 a 8: texto, até 24 palavras cada (pode faltar) | O que você procurou e não conseguiu confirmar. Vai para a seção Fontes: esconder isso é pior que não saber. |

**Teto do cartão.** Estes campos saem juntos em um cartão e somam até 90 palavras, mesmo com cada um dentro do limite dele:

- `licoes`: `regra_para_nos` + `evidencia` + `numero_sugerido`
- `diferenciais`: `ideia` + `por_que_e_novo` + `custo` + `risco`

Exemplo, com um item de cada lista. O jogo e os números são inventados:

```json
{
  "lido_em": "2026-12-20",
  "licoes": [
    {
      "tema": "Quando dizer a nota",
      "evidencia": "Torre Muda testou três janelas com 40 pessoas, em março de 2025. Com menos de 1 segundo, elas desistiam. Com mais de 4, liam tudo no começo e largavam o papel.",
      "regra_para_nos": "A nota vale de 1,5 a 3 segundos antes da curva. Cedo demais ele esquece; tarde demais ele não vira.",
      "numero_sugerido": "Janela de 1,5 a 3 s, com 0,4 s de folga nas pontas.",
      "confianca": "alta",
      "fontes": [{"quem": "Boletim Inventado", "titulo": "Torre Muda, um ano depois", "url": "https://boletim-inventado.invalid/torre-muda", "data": "2026-05-08"}]
    }
  ],
  "progressao": [{"passo": "Rali da Poeira", "quando": "no começo", "o_que_muda": "Dia claro e pista larga. Só se aprende a hora da nota.", "numero": "5 trechos"}],
  "ameacas": [{"nome": "Tonho Pé-de-Chumbo", "faz": "Acelera a cada vez que ouve a palavra reta.", "pede": "Dizer a curva antes da reta."}],
  "diferenciais": [
    {
      "titulo": "Sem volante na mão",
      "ideia": "O jogador é o copiloto e não encosta no volante.",
      "por_que_e_novo": "Dos 14 vizinhos lidos, 9 põem o volante na mão de quem joga, e os outros nem têm carro.",
      "custo": "Baixo: tira trabalho, em vez de pôr.",
      "risco": "Quem compra por engano reclama. A loja precisa dizer isso na primeira linha.",
      "fontes": [{"quem": "Loja Inventada", "titulo": "Etiqueta corrida", "url": "https://loja-inventada.invalid/etiqueta/corrida", "data": "2026-12-20"}]
    }
  ],
  "primeiros_5_minutos": [{"segundo": 0, "o_que_acontece": "Você já está no banco do lado. O motor treme, e o papel está na sua mão.", "o_que_ensina": "Quem dirige não é você."}],
  "lacunas": ["Quanto tempo uma pessoa aguenta ler em voz alta sem cansar."]
}
```

## dados/analogos.json

Os jogos com que este aprende, um por mecânica: o que levamos e o que não repetir.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `exemplo` | texto, até 30 palavras (pode faltar) | Só existe nos dados inventados da pasta exemplo, e põe um aviso na página. Em pesquisa de verdade, não escreva. |
| `lido_em` | data | Dia em que a pesquisa deste arquivo fechou. |
| `jogos` | lista de 6 a 26 | Os jogos com que este aprende. Peça de 20 a 24. |
| `jogos[].nome` | texto, até 12 palavras | Nome do jogo, igual em todos os arquivos. |
| `jogos[].grupo` | texto, até 4 palavras | De cinco a seis grupos, cada um em volta de um verbo ou sentimento. |
| `jogos[].appid` | inteiro de 1 a 1.000.000.000 (pode faltar) | Número do jogo na Steam (appid), se ele tiver. |
| `jogos[].loja` | endereço | Página da loja. |
| `jogos[].lancamento` | data | Data de lançamento. |
| `jogos[].preco` | texto, até 4 palavras (pode faltar) | Ex.: "R$ 29,00". |
| `jogos[].avaliacoes` | inteiro de 0 a 100.000.000 | Total de avaliações na loja. O mesmo jogo tem de ter o mesmo total em todo arquivo (tolerância de 3%). |
| `jogos[].pct_positivas` | número de 0 a 100 (pode faltar) | Porcentagem positiva. |
| `jogos[].capa` | endereço (pode faltar) | Capa larga da loja (header_image). |
| `jogos[].imagens` | lista de 0 a 3: endereço (pode faltar) | Capturas em tamanho cheio. A primeira mostra a mecânica acontecendo. |
| `jogos[].licao` | texto, até 4 palavras | Manchete do que ele ensina. Ex.: "Convite chama". |
| `jogos[].mecanica` | texto, até 8 palavras | Nome da mecânica. Uma só por jogo. |
| `jogos[].como_funciona` | texto, até 45 palavras | Como ela funciona lá. |
| `jogos[].o_que_levamos` | texto, até 14 palavras | Vai na mesa. Ex.: "Doce no posto chama, e cada um decide se vai". |
| `jogos[].o_que_evitar` | texto, até 10 palavras | Vai na mesa. Vem de crítica negativa de verdade. Ex.: "Travar no cenário". |
| `jogos[].confianca` | `alta`, `media` ou `baixa` | alta: número lido na origem. media: fonte boa, com conta ou interpretação no meio. baixa: estimativa, contagem nossa ou uma fonte fraca só. |
| `jogos[].fontes` | lista de 1 a 8 fontes |  |
| `padroes` | lista de 0 a 6 (pode faltar) | O que aparece em três ou mais deles. |
| `padroes[].padrao` | texto, até 16 palavras | O que se repete. |
| `padroes[].jogos` | lista de 3 a 24: texto, até 12 palavras cada | Nome do jogo, igual em todos os arquivos. |
| `lacunas` | lista de 0 a 8: texto, até 24 palavras cada (pode faltar) | O que você procurou e não conseguiu confirmar. Vai para a seção Fontes: esconder isso é pior que não saber. |

**Teto do cartão.** Estes campos saem juntos em um cartão e somam até 90 palavras, mesmo com cada um dentro do limite dele:

- `jogos`: `como_funciona` + `o_que_levamos` + `o_que_evitar`

Exemplo, com um item de cada lista. O jogo e os números são inventados:

```json
{
  "lido_em": "2026-12-20",
  "jogos": [
    {
      "nome": "Torre Muda",
      "grupo": "Voz e ordem",
      "appid": 9000001,
      "loja": "https://loja-inventada.invalid/app/9000001",
      "lancamento": "2025-04-24",
      "preco": "R$ 32,90",
      "avaliacoes": 8412,
      "pct_positivas": 94,
      "capa": null,
      "imagens": [],
      "licao": "Quem fala não pilota",
      "mecanica": "Pousar um avião só pelo rádio",
      "como_funciona": "Você vê o radar; o piloto, só nuvem. Cada ordem demora a chegar, e ele repete o que entendeu antes de cumprir.",
      "o_que_levamos": "Ele repete a nota em voz alta, e dá para ouvir o erro",
      "o_que_evitar": "Ordem com cinco palavras",
      "confianca": "alta",
      "fontes": [{"quem": "Loja Inventada", "titulo": "Torre Muda", "url": "https://loja-inventada.invalid/app/9000001", "data": "2026-12-20"}]
    }
  ],
  "padroes": [{"padrao": "O erro tem um segundo de silêncio antes do estrago.", "jogos": ["Torre Muda", "Alô, Base", "Compasso Torto"]}]
}
```

## dados/concorrentes.json

Quem disputa o mesmo lugar, o mapa e os nomes.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `exemplo` | texto, até 30 palavras (pode faltar) | Só existe nos dados inventados da pasta exemplo, e põe um aviso na página. Em pesquisa de verdade, não escreva. |
| `lido_em` | data | Dia em que a pesquisa deste arquivo fechou. |
| `jogos` | lista de 5 a 40 | Quem disputa o mesmo lugar. Peça pelo menos 12. |
| `jogos[].nome` | texto, até 12 palavras | Nome do jogo, igual em todos os arquivos. |
| `jogos[].appid` | inteiro de 1 a 1.000.000.000 (pode faltar) | Número do jogo na Steam (appid), se ele tiver. |
| `jogos[].desenvolvedora` | texto, até 8 palavras |  |
| `jogos[].data` | data (pode faltar) | Lançamento, ou o que a loja promete: "2027" e "2027-03" servem. Falta quando não há data. |
| `jogos[].situacao` | `lançado`, `acesso antecipado`, `em breve` ou `cancelado` | Como está hoje. |
| `jogos[].demo` | true ou false (pode faltar) | true quando tem demo grátis. |
| `jogos[].demo_em` | data (pode faltar) | Mês em que ele promete a demo: "2027-01". Entra na fita dos lançamentos. |
| `jogos[].preco` | texto, até 4 palavras (pode faltar) | Preço cheio. Ex.: "R$ 19,99". |
| `jogos[].avaliacoes` | inteiro de 0 a 100.000.000 (pode faltar) | Total de avaliações na loja; 0 quando ainda não há nenhuma. Falta se a loja não publica a conta, como no itch.io. |
| `jogos[].pct_positivas` | número de 0 a 100 (pode faltar) | Porcentagem positiva. |
| `jogos[].pitch` | texto, até 26 palavras | O jogo em uma frase. |
| `jogos[].visual` | texto, até 12 palavras | A cara dele. |
| `jogos[].imagem` | endereço (pode faltar) | Capa larga da loja, conferida. |
| `jogos[].faz_bem` | texto, até 30 palavras |  |
| `jogos[].deixa_aberto` | texto, até 30 palavras | O espaço que ele deixa para nós. |
| `jogos[].perto` | texto, até 24 palavras (pode faltar) | O que ele já faz igual a nós e o que sobra. Vai na mesa se ele for um dos mais parecidos. Ex.: "Já faz: ... Sobra: ..." |
| `jogos[].sobreposicao` | inteiro de 0 a 10 | Quanto disputa conosco. |
| `jogos[].confianca` | `alta`, `media` ou `baixa` | alta: número lido na origem. media: fonte boa, com conta ou interpretação no meio. baixa: estimativa, contagem nossa ou uma fonte fraca só. |
| `jogos[].fontes` | lista de 1 a 8 fontes |  |
| `mapa` | ficha { } |  |
| `mapa.eixo_x` | lista de 2: texto, até 4 palavras cada | Os dois lados do eixo deitado, da esquerda para a direita. Fale de como se joga. |
| `mapa.eixo_y` | lista de 2: texto, até 4 palavras cada | De baixo para cima. Fale de como parece. |
| `mapa.pontos` | lista de 4 a 40 | Jogo sem ponto aqui aparece ao lado do mapa, como não avaliado. |
| `mapa.pontos[].nome` | texto, até 12 palavras |  |
| `mapa.pontos[].x` | número de -1 a 1 |  |
| `mapa.pontos[].y` | número de -1 a 1 |  |
| `mapa.nosso` | ficha { } |  |
| `mapa.nosso.x` | número de -1 a 1 |  |
| `mapa.nosso.y` | número de -1 a 1 |  |
| `mapa.leitura` | texto, até 60 palavras | O que o mapa mostra, e como as posições foram dadas (jogando, pelo texto da loja, pelas capturas). |
| `mapa.vazio` | texto, até 35 palavras | Por que o nosso canto está vazio: oportunidade, ou ninguém quer? Diga o que sustenta a resposta. |
| `nomes` | lista de 1 a 8 |  |
| `nomes[].titulo` | texto, até 6 palavras | O nome provisório e as alternativas. |
| `nomes[].em_ingles` | texto, até 6 palavras (pode faltar) |  |
| `nomes[].livre` | true ou false | true quando a busca não achou outro jogo com ele. |
| `nomes[].conflito` | texto, até 32 palavras | O que a busca achou, onde e em que dia. |
| `lacuna` | texto, até 60 palavras | O lugar que ninguém ocupa hoje. |
| `lacunas` | lista de 0 a 8: texto, até 24 palavras cada (pode faltar) | O que você procurou e não conseguiu confirmar. Vai para a seção Fontes: esconder isso é pior que não saber. |

**Teto do cartão.** Estes campos saem juntos em um cartão e somam até 90 palavras, mesmo com cada um dentro do limite dele:

- `jogos`: `pitch` + `faz_bem` + `deixa_aberto`
- `mapa`: `leitura` + `vazio`

Exemplo, com um item de cada lista. O jogo e os números são inventados:

```json
{
  "lido_em": "2026-12-20",
  "jogos": [
    {
      "nome": "Dois no Volante",
      "appid": 9000012,
      "desenvolvedora": "Oficina Fictícia",
      "data": "2025-06-05",
      "situacao": "lançado",
      "preco": "R$ 27,90",
      "avaliacoes": 980,
      "pct_positivas": 61,
      "pitch": "Uma pessoa dirige, a outra lê o mapa, pela internet.",
      "visual": "Desenho animado liso, carro de brinquedo",
      "imagem": null,
      "faz_bem": "A briga entre quem lê e quem dirige aparece no primeiro minuto.",
      "deixa_aberto": "Quem não tem dupla não joga.",
      "perto": "Também tem mapa lido em voz alta. Exige dupla e volante.",
      "sobreposicao": 8,
      "confianca": "alta",
      "fontes": [{"quem": "Loja Inventada", "titulo": "Dois no Volante", "url": "https://loja-inventada.invalid/app/9000012", "data": "2026-12-20"}]
    }
  ],
  "mapa": {
    "eixo_x": ["você dirige", "você orienta"],
    "eixo_y": ["parece foto", "parece desenho"],
    "pontos": [{"nome": "Dois no Volante", "x": 0.1, "y": 0.42}],
    "nosso": {"x": 0.85, "y": 0.85},
    "leitura": "Quem dirige se amontoa à esquerda. À direita ficam os jogos em que se manda, e quase todos são escuros ou sérios. As posições vêm do texto da loja e de uma captura de cada jogo.",
    "vazio": "Parece oportunidade: os dois jogos mais perto do canto passaram de cinco mil avaliações, e nenhum deles tem estrada."
  },
  "nomes": [{"titulo": "Copiloto", "em_ingles": "Co-Driver", "livre": true, "conflito": "Nenhum jogo com este nome na busca de 20 de dezembro. Há dois aplicativos de mapa."}],
  "lacuna": "Mandar em quem dirige, com pressa, estrago à vista e papel escrito por quem joga. Dos 14 lidos, nenhum junta as três coisas.",
  "lacunas": ["Bilhete de Volta ainda não mostrou imagem de jogo, por isso ficou fora do mapa."]
}
```

## dados/arte.json

Regras visuais que viram número, paletas, escala, matéria, câmera e referências.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `exemplo` | texto, até 30 palavras (pode faltar) | Só existe nos dados inventados da pasta exemplo, e põe um aviso na página. Em pesquisa de verdade, não escreva. |
| `lido_em` | data | Dia em que a pesquisa deste arquivo fechou. |
| `frase` | texto, até 30 palavras | O que faz uma foto deste jogo ser reconhecida sem o nome. |
| `principios` | lista de 4 a 24 | Regras que viram número no código. |
| `principios[].titulo` | texto, até 5 palavras | Manchete da regra. Ex.: "Sombra nunca é preta". |
| `principios[].regra` | texto, até 22 palavras | A regra, em frase com verbo. Vai na mesa. |
| `principios[].porque` | texto, até 40 palavras | Por que funciona, e quem provou. |
| `principios[].numero` | texto, até 28 palavras | A regra em número: tamanho, ângulo, contraste, temperatura. |
| `principios[].nao_fazer` | texto, até 14 palavras | O erro que ela evita. Vai na mesa. |
| `principios[].confianca` | `alta`, `media` ou `baixa` | alta: número lido na origem. media: fonte boa, com conta ou interpretação no meio. baixa: estimativa, contagem nossa ou uma fonte fraca só. |
| `principios[].fontes` | lista de 1 a 8 fontes |  |
| `paletas` | lista de 3 a 6 |  |
| `paletas[].momento` | texto, até 4 palavras | A hora ou o lugar. Ex.: "Fim de tarde". |
| `paletas[].luz` | cor #RRGGBB |  |
| `paletas[].sombra` | cor #RRGGBB | Nunca #000000. |
| `paletas[].neblina` | cor #RRGGBB |  |
| `paletas[].chao` | cor #RRGGBB |  |
| `paletas[].destaque` | cor #RRGGBB | O que o olho procura primeiro. |
| `paletas[].clima` | texto, até 14 palavras | Uma linha. Vai na mesa. |
| `paletas[].confianca` | `alta`, `media` ou `baixa` |  |
| `paletas[].fontes` | lista de 1 a 8 fontes |  |
| `personagem` | ficha { } | É a referência de escala: os objetos são medidos nele. |
| `personagem.nome` | texto, até 4 palavras | Quem dá a medida do mundo: gente, bicho, carro, nave. |
| `personagem.altura_cm` | número de 0,1 a 1.000.000 |  |
| `personagem.largura_cm` | número de 0,1 a 1.000.000 |  |
| `personagem.cabecas` | número de 1 a 12 (pode faltar) | Altura do corpo contada em cabeças, se for gente. |
| `personagem.silhueta` | texto, até 18 palavras | As duas ou três massas que se leem de longe, em preto. |
| `personagem.proporcao` | texto, até 28 palavras | O que exageramos e quanto. |
| `personagem.confianca` | `alta`, `media` ou `baixa` |  |
| `personagem.fontes` | lista de 1 a 8 fontes |  |
| `objetos` | lista de 4 a 40 | Coisas do mundo com o tamanho real delas. |
| `objetos[].nome` | texto, até 4 palavras |  |
| `objetos[].vira` | texto, até 6 palavras | Para que serve no jogo. |
| `objetos[].altura_cm` | número de 0,1 a 1.000.000 |  |
| `objetos[].largura_cm` | número de 0,1 a 1.000.000 |  |
| `objetos[].detalhe` | texto, até 32 palavras (pode faltar) |  |
| `objetos[].confianca` | `alta`, `media` ou `baixa` |  |
| `objetos[].fontes` | lista de 1 a 8 fontes |  |
| `materiais` | lista de 3 a 16 |  |
| `materiais[].nome` | texto, até 4 palavras |  |
| `materiais[].uso` | texto, até 9 palavras | Onde aparece. |
| `materiais[].cor_de` | cor #RRGGBB |  |
| `materiais[].cor_ate` | cor #RRGGBB |  |
| `materiais[].rugosidade` | lista de 2: número de 0 a 1 | Do mais liso ao mais áspero. |
| `materiais[].metal` | número de 0 a 1 |  |
| `materiais[].desgaste` | texto, até 20 palavras | O que conta que ele foi usado. |
| `materiais[].confianca` | `alta`, `media` ou `baixa` |  |
| `materiais[].fontes` | lista de 1 a 8 fontes |  |
| `camera` | ficha { } |  |
| `camera.resumo` | texto, até 24 palavras |  |
| `camera.abertura_graus` | número de 5 a 120 | Abertura vertical da lente. |
| `camera.posicoes` | lista de 1 a 4 |  |
| `camera.posicoes[].nome` | texto, até 3 palavras |  |
| `camera.posicoes[].distancia_cm` | número de 0 a 10.000.000 | Até o assunto. 0 é primeira pessoa. |
| `camera.posicoes[].inclinacao_graus` | número de -90 a 90 | Quanto ela olha para baixo. 90 é de cima. |
| `camera.posicoes[].uso` | texto, até 14 palavras | O que se faz nessa câmera. |
| `camera.movimento` | lista de 0 a 5: texto, até 28 palavras cada (pode faltar) |  |
| `camera.nao_fazer` | texto, até 16 palavras (pode faltar) |  |
| `camera.confianca` | `alta`, `media` ou `baixa` |  |
| `camera.fontes` | lista de 1 a 8 fontes |  |
| `referencias` | lista de 6 a 28 | Peça de 20 a 28. |
| `referencias[].titulo` | texto, até 5 palavras | Manchete da lição. Ex.: "Livro aberto é tenda". |
| `referencias[].licao` | texto, até 14 palavras | O que se aprende olhando. Vai na mesa. |
| `referencias[].no_nosso_jogo` | texto, até 16 palavras |  |
| `referencias[].nao_copiar` | texto, até 14 palavras |  |
| `referencias[].obra` | texto, até 10 palavras | De onde é a imagem. |
| `referencias[].grupo` | texto, até 3 palavras | Assunto do painel. Ex.: "mundo", "gente", "luz". De dois a três grupos no total. |
| `referencias[].imagem` | endereço (pode faltar) | Foto da loja da Steam ou da Wikimedia Commons, conferida. |
| `referencias[].pagina` | endereço | Página da obra. |
| `referencias[].credito` | texto, até 12 palavras |  |
| `referencias[].foco` | foco (pode faltar) | Onde está o assunto na imagem, para o recorte não comer. Ex.: "50% 20%". Com "46% 42% 1.4x" ele ainda aproxima e tira faixa preta, letreiro ou botão da beira. "inteira" não corta nada: serve à foto em pé em que o assunto vai de uma ponta à outra. |
| `lacunas` | lista de 0 a 8: texto, até 24 palavras cada (pode faltar) | O que você procurou e não conseguiu confirmar. Vai para a seção Fontes: esconder isso é pior que não saber. |

**Teto do cartão.** Estes campos saem juntos em um cartão e somam até 90 palavras, mesmo com cada um dentro do limite dele:

- `principios`: `regra` + `porque` + `numero` + `nao_fazer`
- `objetos`: `vira` + `detalhe`
- `materiais`: `uso` + `desgaste`
- `camera`: `resumo` + `movimento` + `nao_fazer`
- `referencias`: `licao` + `no_nosso_jogo` + `nao_copiar`

Exemplo, com um item de cada lista. O jogo e os números são inventados:

```json
{
  "lido_em": "2026-12-20",
  "frase": "Painel de lata pintada, a estrada só no facho do farol e um papel rabiscado na frente de tudo.",
  "principios": [
    {
      "titulo": "O papel manda",
      "regra": "A página de notas é a coisa mais clara e mais perto da câmera, em qualquer clima.",
      "porque": "O olho vai ao ponto mais claro. Em Carta Náutica 9, o mapa é cinco vezes mais claro que o convés, e ninguém se perde.",
      "numero": "Contraste de 5 para 1 com o painel; ocupa 22% da tela.",
      "nao_fazer": "Aviso flutuando por cima do papel.",
      "confianca": "media",
      "fontes": [{"quem": "Revista de Mentira", "titulo": "O mapa que ninguém entende", "url": "https://revista-de-mentira.invalid/mapa", "data": "2025-11-03"}]
    }
  ],
  "paletas": [
    {
      "momento": "Poeira",
      "luz": "#F6D9A0",
      "sombra": "#4A4E78",
      "neblina": "#DDBB8A",
      "chao": "#B47A45",
      "destaque": "#F2C230",
      "clima": "Meio-dia seco. A poeira fica no ar depois do carro.",
      "confianca": "media",
      "fontes": [{"quem": "Museu Inventado", "titulo": "Cartazes de rali", "url": "https://museu-inventado.invalid/cartazes", "data": "2023-04"}]
    }
  ],
  "personagem": {
    "nome": "Piloto sentado",
    "altura_cm": 128,
    "largura_cm": 58,
    "cabecas": 3.5,
    "silhueta": "Capacete grande, ombro estreito e duas luvas enormes no volante.",
    "proporcao": "Cabeça um terço maior que a real e mãos com o dobro do tamanho: é nelas que se lê o defeito.",
    "confianca": "media",
    "fontes": [{"quem": "Revista de Mentira", "titulo": "Bonecos que se leem de longe", "url": "https://revista-de-mentira.invalid/bonecos", "data": "2025-02-20"}]
  },
  "objetos": [
    {
      "nome": "Página de notas",
      "vira": "a tela do jogo",
      "altura_cm": 21,
      "largura_cm": 15,
      "detalhe": "Papel de caderno, com espiral em cima. Mancha de café na terceira linha.",
      "confianca": "alta",
      "fontes": [{"quem": "Enciclopédia de Faz de Conta", "titulo": "Folha de caderno", "url": "https://enciclopedia-faz-de-conta.invalid/folha", "data": "2025-01-15"}]
    }
  ],
  "materiais": [
    {
      "nome": "Lata pintada",
      "uso": "painel, porta e capô",
      "cor_de": "#2E4F86",
      "cor_ate": "#4F74AC",
      "rugosidade": [0.35,0.6],
      "metal": 0.2,
      "desgaste": "Lasca na quina, com a tinta creme de baixo.",
      "confianca": "media",
      "fontes": [{"quem": "Museu Inventado", "titulo": "Painéis de lata", "url": "https://museu-inventado.invalid/lata", "data": "2022"}]
    }
  ],
  "camera": {
    "resumo": "Sentada no banco do lado, na altura dos olhos. Só sai do carro na oficina e na repetição.",
    "abertura_graus": 62,
    "posicoes": [{"nome": "Banco do lado", "distancia_cm": 0, "inclinacao_graus": 6, "uso": "O trecho inteiro. O papel sobe quando você olha para ele."}],
    "movimento": ["Olhar do papel para a estrada leva 0,25 s.", "Na batida, a câmera para antes do carro."],
    "nao_fazer": "Câmera atrás do carro: vira jogo de corrida.",
    "confianca": "media",
    "fontes": [{"quem": "Revista de Mentira", "titulo": "Por dentro da cabine", "url": "https://revista-de-mentira.invalid/cabine", "data": "2025-09-09"}]
  },
  "referencias": [
    {
      "titulo": "Cartaz de duas cores",
      "licao": "Um carro, uma faixa de poeira e quase nada mais.",
      "no_nosso_jogo": "Capa com papel, mão e estrada.",
      "nao_copiar": "O carro de lado, inteiro.",
      "obra": "Rali das Três Serras, cartaz de 1974",
      "grupo": "estrada",
      "imagem": null,
      "pagina": "https://museu-inventado.invalid/cartaz-1974",
      "credito": "Museu Inventado"
    }
  ],
  "lacunas": ["Se o papel em 22% da tela serve em telas pequenas."]
}
```

## fotos.json

Lista de receitas de foto do nosso jogo, lida por `fotos.mjs`. Antes de a foto existir, a receita já desenha o esboço.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `[].nome` | texto, até 1 palavra | Nome do arquivo, sem acento nem espaço. É como textos.mjs chama a foto. |
| `[].vai_mostrar` | texto, até 24 palavras | O que se vê nela. Fica escrito no esboço enquanto a foto não existe, e depois é a descrição para quem ouve a página. |
| `[].plano` | `aberto`, `medio`, `detalhe`, `retrato` ou `tela` | O enquadramento, que escolhe o desenho do esboço. aberto: cenário. medio: cena. detalhe: coisa, bicho ou máquina de perto. retrato: gente. tela: o jogo com a interface. |
| `[].tam` | lista de 2: inteiro de 64 a 3.840 | Largura e altura em pontos. |
| `[].opcoes` | texto, até 40 palavras (pode faltar) | As opções do modo foto do jogo, como na linha de comando. Ex.: "--hora 9 --acha heroi --dist 6 --tomba 20". Sem elas, a foto é posta à mão em fotos/<nome>.jpg. |
| `[].foco` | foco (pode faltar) | Onde está o assunto, se o recorte comer: "50% 20%". |
| `[].recorte` | lista de 4: inteiro de 0 a 3.840 (pode faltar) | Um pedaço do quadro: esquerda, alto, largura e altura, em pontos de `tam`. Serve para ampliar sem mexer na câmera. |
| `[].selo` | texto, até 4 palavras (pode faltar) | Etiqueta no canto da foto que não é o que o jogador vê. Ex.: "de perto". |
| `[].falta` | texto, até 4 palavras (pode faltar) | O que falta no jogo para a foto existir. Ex.: "Falta o modelo". Fica escrito no esboço, também no pequeno. |

```json
[
  {
    "nome": "banco",
    "vai_mostrar": "A vista do banco do lado: papel embaixo, estrada no vidro e a luva do piloto no volante.",
    "plano": "tela",
    "tam": [1600,900],
    "opcoes": "--hora 16 --acha banco_do_lado --dist 0 --tomba 6 --segundos 4"
  },
  {
    "nome": "capa",
    "vai_mostrar": "Mão com o papel rabiscado na frente; atrás do vidro, a cerca chegando.",
    "plano": "detalhe",
    "tam": [1200,900],
    "opcoes": "--hora 16 --acha banco_do_lado --dist 0 --tomba 12 --segundos 9"
  }
]
```

## textos.mjs

O que se escreve à mão, depois da pesquisa. Um `export const` por seção; seção que falta some do quadro. Veja `exemplo/textos.mjs` inteiro.

- **Caminho** (`de`): arquivo, lista e nome, com barra: `"mercado/mecanicas/Falar já é jogar"`. Serve qualquer nome do item (`nome`, `titulo`, `jogo`, `tema`, `risco`). `"desenho"` é o `docs/desenho.md`.
- **Todo número da linha** (em `n`, `t`, `prova`, `levamos`...) precisa estar, igual, em um dos lugares de `de`.
- **Cartão**: tudo que ele mostra soma até 90 palavras.

| Chave | Tipo e limite | O que vai ali |
|---|---|---|
| `quadro` | ficha { } |  |
| `quadro.jogo` | texto, até 6 palavras | Nome provisório do jogo. |
| `quadro.tema` | texto, até 1 palavra | Pasta dentro de temas/. |
| `veredito` | ficha { } (pode faltar) |  |
| `veredito.pergunta` | texto, até 16 palavras | A pergunta que o quadro responde. Vai no alto, ao lado do nome do jogo. |
| `veredito.titulo` | texto, até 8 palavras | A resposta, e não o slogan. *Entre asteriscos* sai na cor do nosso jogo. |
| `veredito.decisao` | texto, até 12 palavras | Vale fazer? Ex.: "Vale fazer, se couber em um ano." |
| `veredito.lede` | texto, até 24 palavras | Uma linha embaixo do título: a resposta, não a apresentação. |
| `veredito.foto` | texto, até 1 palavra | Nome de uma receita de fotos.json. |
| `veredito.legenda` | texto, até 24 palavras (pode faltar) | A primeira frase sai grande, como slogan. O resto diz o que se vê na foto e, se couber, como se perde. |
| `veredito.mudou` | lista de 2 a 4 (pode faltar) | O pedido, com as palavras de quem pediu; como ele ficou; e o que caiu, dizendo se era pedido ou suposição nossa. Embaixo da decisão. |
| `veredito.mudou[].que` | texto, até 3 palavras | Ex.: "Você pediu", "Ficou", "Caiu". |
| `veredito.mudou[].t` | texto, até 26 palavras |  |
| `veredito.leitura` | texto, até 20 palavras (pode faltar) | Em cima dos números: quanto vale o acerto, em dinheiro, e o que o número abre. |
| `veredito.fatos` | lista de 3 a 4 |  |
| `veredito.fatos[].n` | texto, até 3 palavras | O número grande. Ex.: "17,3%". |
| `veredito.fatos[].titulo` | texto, até 6 palavras | Manchete que afirma. |
| `veredito.fatos[].t` | texto, até 26 palavras | A linha que vai na mesa. |
| `veredito.fatos[].quem` | texto, até 24 palavras (pode faltar) | Assinatura: "Nome do site, mês/ano", como na fonte. Duas se separam com ponto e vírgula. Se a conta é nossa, comece por "Contagem nossa" ou "Leitura nossa": "Contagem nossa na Steam, dez/2026". |
| `veredito.fatos[].de` | lista de 1 a 6: caminho (pode faltar) | Obrigatório quando a linha tem número: cada número tem de estar lá, igual. |
| `veredito.fatos[].licao` | texto, até 24 palavras (pode faltar) | Primeira linha do cartão, quando não é a mesma da mesa. |
| `veredito.fatos[].prova` | texto, até 34 palavras (pode faltar) |  |
| `veredito.fatos[].levamos` | texto, até 18 palavras (pode faltar) | O que o nosso jogo faz com isso. Concreto: um gesto, uma regra, um lugar. |
| `veredito.fatos[].evitamos` | texto, até 18 palavras (pode faltar) | O erro que não vamos repetir. |
| `aposta` | ficha { } (pode faltar) |  |
| `aposta.titulo` | texto, até 5 palavras | Título de duas a cinco palavras que afirma algo. *Entre asteriscos* sai na cor do nosso jogo. |
| `aposta.lede` | texto, até 24 palavras |  |
| `aposta.trio` | lista de 3 | As três coisas que só o nosso jogo junta. `t` é a prova; `licao`, a ideia. |
| `aposta.trio[].foto` | texto, até 1 palavra |  |
| `aposta.trio[].perto` | texto, até 18 palavras (pode faltar) | Quem chegou perto disto, e até onde foi. Vai na mesa: quem procura e acha sozinho deixa de acreditar no resto. |
| `aposta.trio[]` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `aposta.entra` | lista de 3 a 6: texto, até 9 palavras cada |  |
| `aposta.fora` | lista de 3 a 6: texto, até 9 palavras cada | O que cortamos de propósito. |
| `aposta.risco` | ficha { } | O maior risco, sem suavizar. |
| `aposta.risco` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `mercado` | ficha { } (pode faltar) |  |
| `mercado.titulo` | texto, até 5 palavras |  |
| `mercado.lede` | texto, até 24 palavras |  |
| `mercado.meio` | texto, até 14 palavras (pode faltar) | A última coluna em uma frase. Ex.: "Metade das fazendas tem 19 avaliações ou menos." |
| `mercado.destaque` | ficha { } (pode faltar) |  |
| `mercado.destaque.jogo` | texto, até 12 palavras | Jogo de analogos.json, de concorrentes.json ou de mercado.equipes que dá a foto. Escolha um que prove o título, no preço dele. |
| `mercado.destaque` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `mercado.preco` | ficha { } (pode faltar) | O que decidimos cobrar, e por quê. Aparece embaixo do gráfico de preço. |
| `mercado.preco` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `equipes` | ficha { } (pode faltar) |  |
| `equipes.titulo` | texto, até 5 palavras |  |
| `equipes.lede` | texto, até 24 palavras |  |
| `equipes.nosso` | ficha { } (pode faltar) | O nosso teto, na mesma régua dos outros. |
| `equipes.nosso.pessoas` | inteiro de 1 a 200 |  |
| `equipes.nosso.meses` | número de 1 a 120 |  |
| `equipes.nosso.prazo` | texto, até 4 palavras |  |
| `equipes.nosso.licao` | texto, até 24 palavras |  |
| `equipes.nosso.levamos` | texto, até 18 palavras |  |
| `equipes.nosso.conta` | texto, até 14 palavras (pode faltar) | O que a nossa obra precisa vender para se pagar, dizendo que ainda não vendeu. |
| `equipes.sem` | lista de 1 a 4: texto, até 12 palavras cada (pode faltar) | Quem de mercado.equipes fica fora da mesa: venda estimada, ou jogo de um tipo que recusamos. |
| `equipes.conta` | ficha { } (pode faltar) | Quanto custa, quanto tem de vender e quanto volta, em dinheiro. |
| `equipes.conta.titulo` | texto, até 6 palavras |  |
| `equipes.conta.linhas` | lista de 2 a 3 |  |
| `equipes.conta.linhas[].que` | texto, até 8 palavras |  |
| `equipes.conta.linhas[].quanto` | texto, até 6 palavras |  |
| `equipes.conta.linhas[].porque` | texto, até 14 palavras |  |
| `equipes.conta.licao` | texto, até 24 palavras |  |
| `equipes.conta` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `equipes.contra` | lista de 2 a 4: texto, até 6 palavras cada (pode faltar) | Quais `risco` de mercado.avisos vão para a mesa. |
| `mecanicas` | ficha { } (pode faltar) |  |
| `mecanicas.titulo` | texto, até 5 palavras |  |
| `mecanicas.lede` | texto, até 24 palavras |  |
| `parecidos` | ficha { } (pode faltar) |  |
| `parecidos.titulo` | texto, até 5 palavras |  |
| `parecidos.lede` | texto, até 24 palavras |  |
| `parecidos.grandes` | lista de 4 a 6: texto, até 12 palavras cada | Os que ganham foto grande. Os dois primeiros são os maiores. |
| `parecidos.outros` | ficha { } (pode faltar) |  |
| `parecidos.outros.titulo` | texto, até 5 palavras |  |
| `parecidos.outros.lede` | texto, até 24 palavras |  |
| `parecidos.entrou` | { nome: texto, até 7 palavras } (pode faltar) | Nome do jogo: título da peça de "Nosso jogo" em que a lição entrou. |
| `vizinhos` | ficha { } (pode faltar) |  |
| `vizinhos.titulo` | texto, até 5 palavras |  |
| `vizinhos.lede` | texto, até 24 palavras |  |
| `vizinhos.destaques` | lista de 3 a 5: texto, até 12 palavras cada (pode faltar) | Os mais parecidos. Sem isso, os de maior sobreposição. |
| `vizinhos.capas` | lista de 0 a 10: texto, até 12 palavras cada (pode faltar) | Quem ganha capa no mapa. Sem isso, os destaques que couberem. |
| `vizinhos.curtos` | { nome: texto, até 4 palavras } (pode faltar) | Nome do jogo: nome curto, quando o inteiro não cabe no mapa. |
| `vizinhos.fora` | texto, até 24 palavras (pode faltar) | Quem foi lido e ficou sem ficha. Vai embaixo de "Fora do mapa". |
| `vizinhos.nossa` | ficha { } (pode faltar) | Onde nós entramos na fita dos lançamentos. |
| `vizinhos.nossa.em` | data | O mês da nossa demo ou do nosso jogo, igual a um marco de vender.calendario: "2027-04". |
| `vizinhos.nossa.t` | texto, até 4 palavras | Ex.: "a nossa demo". |
| `vizinhos.plano` | texto, até 28 palavras (pode faltar) | O que fazemos se o mais parecido chegar antes. Fecha o painel. |
| `arte` | ficha { } (pode faltar) |  |
| `arte.referencias` | lista de 1 a 3 (pode faltar) |  |
| `arte.referencias[].titulo` | texto, até 5 palavras |  |
| `arte.referencias[].lede` | texto, até 24 palavras |  |
| `arte.referencias[].grupos` | lista de 1 a 3: texto, até 3 palavras cada | Quais `grupo` de arte.referencias entram neste painel, na ordem. Um painel fica bom com 3 a 12 imagens. |
| `arte.regras` | ficha { } (pode faltar) |  |
| `arte.regras.titulo` | texto, até 5 palavras |  |
| `arte.regras.lede` | texto, até 24 palavras |  |
| `arte.regras.medidas` | { nome: texto, até 8 palavras } (pode faltar) | Título da regra: a medida dela em poucas palavras, que vai na mesa embaixo do nome. |
| `arte.regras.pares` | lista de 1 a 2 (pode faltar) | Certo e errado, com foto nossa. |
| `arte.regras.pares[].titulo` | texto, até 6 palavras |  |
| `arte.regras.pares[].nao` | ficha { } |  |
| `arte.regras.pares[].nao.foto` | texto, até 1 palavra |  |
| `arte.regras.pares[].nao.t` | texto, até 8 palavras |  |
| `arte.regras.pares[].sim` | ficha { } |  |
| `arte.regras.pares[].sim.foto` | texto, até 1 palavra |  |
| `arte.regras.pares[].sim.t` | texto, até 8 palavras |  |
| `arte.regras.pares[].licao` | texto, até 26 palavras |  |
| `arte.cores` | ficha { } (pode faltar) |  |
| `arte.cores.titulo` | texto, até 5 palavras |  |
| `arte.cores.lede` | texto, até 24 palavras |  |
| `arte.cores.fotos` | { nome: texto, até 1 palavra } (pode faltar) | Momento da paleta: foto do nosso jogo nessa hora. |
| `arte.medida` | ficha { } (pode faltar) |  |
| `arte.medida.titulo` | texto, até 5 palavras |  |
| `arte.medida.lede` | texto, até 24 palavras |  |
| `arte.medida.regua` | lista de 3 a 9: texto, até 4 palavras cada | Quais objetos vão para a régua. Escolha tamanhos que se comparem. |
| `jogo` | lista de 1 a 4 (pode faltar) | Os painéis de "Nosso jogo". Todo número daqui é conferido em docs/desenho.md. |
| `jogo[].titulo` | texto, até 5 palavras |  |
| `jogo[].lede` | texto, até 24 palavras |  |
| `jogo[].blocos` | lista de 1 a 6 | Um dos tipos de bloco. |
| **tipo: `tela`** | | |
| `foto` | texto, até 1 palavra |  |
| `detalhe` | texto, até 1 palavra (pode faltar) | Foto que entra no canto desta: um pedaço do mesmo quadro, ampliado. |
| `legenda` | texto, até 20 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) | Quantas das 12 colunas do painel o bloco ocupa. Blocos seguidos que somam 12 ficam lado a lado. |
| **tipo: `laco`** | | |
| `titulo` | texto, até 7 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `passos` | lista de 3 a 5 |  |
| `passos[].titulo` | texto, até 4 palavras | Um verbo. |
| `passos[].t` | texto, até 10 palavras |  |
| `fecho` | texto, até 26 palavras (pode faltar) | A tensão que faz dar mais uma volta. |
| `veio` | ficha { } (pode faltar) | De onde veio a ideia. null quando é nossa: o cartão diz isso. |
| `veio.obra` | texto, até 8 palavras |  |
| `veio.t` | texto, até 20 palavras | O que lemos lá. |
| `veio.de` | caminho |  |
| **tipo: `cartoes`** | | |
| `titulo` | texto, até 7 palavras (pode faltar) |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `feitio` | `em_pe`, `deitado` ou `grande` (pode faltar) | Foto em cima, foto ao lado, ou o primeiro grande e até 8 em volta. Sem isso, em_pe se todos couberem em uma fileira, e deitado se não. |
| `truque_e` | texto, até 3 palavras (pode faltar) | Nome do truque no cartão. O normal é "Como lidar". |
| `na_mesa` | inteiro de 2 a 12 (pode faltar) | Quantos ficam na mesa. O resto abre em uma lista, por um botão. |
| `itens` | lista de 2 a 40 |  |
| `itens[].foto` | texto, até 1 palavra (pode faltar) |  |
| `itens[].titulo` | texto, até 4 palavras |  |
| `itens[].t` | texto, até 16 palavras |  |
| `itens[].truque` | texto, até 12 palavras (pode faltar) | O que o jogador faz com isso. |
| `itens[].mais` | texto, até 40 palavras (pode faltar) | Só no cartão. |
| `itens[].veio` | ficha { } (pode faltar) |  |
| `itens[].veio.obra` | texto, até 8 palavras |  |
| `itens[].veio.t` | texto, até 20 palavras |  |
| `itens[].veio.de` | caminho |  |
| **tipo: `ciclo`** | | |
| `titulo` | texto, até 7 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `unidade` | `s`, `min` ou `h` |  |
| `partes` | lista de 2 a 8 |  |
| `partes[].nome` | texto, até 3 palavras |  |
| `partes[].dura` | número de 1 a 10.000 |  |
| `partes[].t` | texto, até 12 palavras |  |
| `partes[].cor` | cor #RRGGBB (pode faltar) | Sem ela, a luz da paleta de mesmo nome em arte.json. |
| `veio` | ficha { } (pode faltar) |  |
| `veio.obra` | texto, até 8 palavras |  |
| `veio.t` | texto, até 20 palavras |  |
| `veio.de` | caminho |  |
| **tipo: `minutos`** | | |
| `titulo` | texto, até 7 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `itens` | lista de 4 a 7 |  |
| `itens[].s` | inteiro de 0 a 600 | Segundo, conferido no desenho ou em mecanicas.primeiros_5_minutos. |
| `itens[].t` | texto, até 14 palavras |  |
| `veio` | ficha { } (pode faltar) |  |
| `veio.obra` | texto, até 8 palavras |  |
| `veio.t` | texto, até 20 palavras |  |
| `veio.de` | caminho |  |
| **tipo: `numeros`** | | |
| `titulo` | texto, até 7 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `linhas` | lista de 3 a 9 |  |
| `linhas[].que` | texto, até 6 palavras |  |
| `linhas[].quanto` | texto, até 6 palavras |  |
| `linhas[].porque` | texto, até 14 palavras |  |
| **tipo: `niveis`** | | |
| `titulo` | texto, até 7 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `itens` | lista de 3 a 6 |  |
| `itens[].titulo` | texto, até 4 palavras |  |
| `itens[].quando` | texto, até 6 palavras |  |
| `itens[].t` | texto, até 14 palavras |  |
| `itens[].foto` | texto, até 1 palavra (pode faltar) |  |
| **tipo: `antes_depois`** | | |
| `titulo` | texto, até 7 palavras |  |
| `colunas` | inteiro de 3 a 12 (pode faltar) |  |
| `antes` | ficha { } |  |
| `antes.foto` | texto, até 1 palavra |  |
| `antes.t` | texto, até 8 palavras |  |
| `depois` | ficha { } |  |
| `depois.foto` | texto, até 1 palavra |  |
| `depois.t` | texto, até 8 palavras |  |
| `licao` | texto, até 26 palavras | O que mudou e o que isso custa ou rende. |
| `vender` | ficha { } (pode faltar) |  |
| `vender.titulo` | texto, até 5 palavras |  |
| `vender.lede` | texto, até 24 palavras |  |
| `vender.capa` | ficha { } | O nosso rascunho de capa e a lição que ele segue. |
| `vender.capa.foto` | texto, até 1 palavra |  |
| `vender.capa` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `vender.vizinhas` | lista de 3: texto, até 12 palavras cada (pode faltar) | Três capas de concorrentes.json, para ver a nossa na prateleira, do mesmo tamanho. |
| `vender.video` | ficha { } (pode faltar) | O vídeo curto em três ou quatro quadros, na câmera do jogo: quem promete vídeo mostra um. |
| `vender.video.titulo` | texto, até 6 palavras |  |
| `vender.video.quadros` | lista de 3 a 4 |  |
| `vender.video.quadros[].foto` | texto, até 1 palavra |  |
| `vender.video.quadros[].t` | texto, até 6 palavras |  |
| `vender.calendario` | ficha { } (pode faltar) | Quando a demo, o festival e o jogo saem. |
| `vender.calendario.titulo` | texto, até 6 palavras |  |
| `vender.calendario.marcos` | lista de 3 a 5 |  |
| `vender.calendario.marcos[].quando` | texto, até 4 palavras |  |
| `vender.calendario.marcos[].t` | texto, até 16 palavras |  |
| `vender.calendario.marcos[].solto` | true ou false (pode faltar) | true quando não tem data: depende do marco de antes. |
| `vender.calendario.licao` | texto, até 24 palavras |  |
| `vender.calendario` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `vender.licoes` | lista de 3 a 5: texto, até 4 palavras cada | Quais `tema` de mercado.lancamento vão para a mesa. |
| `vender.nome` | ficha { } (pode faltar) | Por que este nome. |
| `vender.nome` | mais `titulo`, `t`, `quem`, `de`, `licao`, `prova`, `levamos`, `evitamos` | Como em `veredito.fatos[]`. |
| `fontes` | ficha { } (pode faltar) |  |
| `fontes.titulo` | texto, até 5 palavras |  |
| `fontes.lede` | texto, até 24 palavras |  |
