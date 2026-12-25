# Farol de Lata: a ideia

## O pedido

> quero um jogo de faroleiro, em que eu controlo a luz do farol pra guiar os barcos no meio da tempestade

## Em uma frase

**Você é o faroleiro de um rochedo no fim do mundo e guia, só com o facho de luz, os barcos que chegam no escuro, enquanto a tempestade apaga a lâmpada, move as pedras e chama coisas que também seguem a luz.**

## O que já está decidido

| | Decisão | De quem |
|---|---|---|
| Nome | Farol de Lata. O primeiro, "Faroleiro", já é nome de jogo | pesquisa |
| Onde roda | Windows e Linux, 60 quadros por segundo em placa integrada | padrão da base |
| Gênero e jogos parecidos | incremental de mão ativa: noite curta, uma peça de manhã, noite de novo. Como defesa de torre curta, não se paga | pesquisa |
| Quem é o jogador e qual é o verbo dele | o faroleiro; o verbo é **apontar a luz**, o tempo todo, com o mouse | pedido |
| Mundo e câmera | `mar`, câmera fixa e alta sobre o rochedo, olhando o mar em volta | suposição nossa |
| Duração de uma partida | noites de 1 min 25 s a 5 minutos; 24 noites em três luas, de 1,6 a 1,7 hora | pesquisa e robôs |
| A cara, em uma frase | mar preto de verniz e barcos de lata pintada que só ganham cor quando a luz passa por cima | suposição nossa |
| Teto | 1 lugar (o rochedo), 4 tipos de barco, 3 ameaças, 6 melhorias de 3 níveis, 3 luas de 8 noites com as mesmas regras | pesquisa |

## O que não sabíamos quando a pesquisa começou

As respostas estão em `docs/desenho.md`.

1. Um facho só, girado à mão, segura a atenção por 45 minutos ou cansa em 10? O que precisa mudar de uma noite para outra?
2. O barco segue a luz, foge da pedra que a luz mostra, ou os dois? Qual dá a melhor confusão?
3. Entre um barco e outro, o que a mão faz? (dar corda, abastecer a lâmpada, tocar o sino, ler o rádio)
4. Noite curta que se repete e melhora, ou campanha com fim?
5. A ameaça que também segue a luz é o que faz contar para um amigo, ou estraga o clima?
6. Que preço e que etiquetas fazem sentido para uma partida tão curta?

## Para a pesquisa

### mercado
Comparar: arcade com melhorias entre rodadas ("roguelite" curto, "incremental" curto), defesa de um ponto, horror leve de mar e pesca, jogos
de comunicação e de guiar os outros, jogos aconchegantes de ofício. Etiquetas candidatas: Arcade, Roguelite, Tower Defense, Atmospheric,
Nautical, Lovecraftian. Dúvidas: jogo de 1 a 3 horas a US$ 5 se paga em 2025 e 2026? Quanto pesa ser leve e jogável só com o mouse?

### mecanicas
O verbo é apontar um recurso só para muitos lados. Quem resolveu: a cúpula de Dome Keeper, a lanterna de Alan Wake e de Luigi's Mansion, o
binóculo e o rádio de Return of the Obra Dinn e Firewatch, os aviões de Flight Control e Mini Metro (tráfego que se acumula), o farol de The
Lighthouse e de We Were Here. Medo: que vire só girar o mouse em círculo. Perguntas: qual é o tempo mínimo de luz para um barco reagir sem irritar?
Quantos alvos ao mesmo tempo antes de virar sorte?

### analogos
1. Um lugar que se defende entre idas e vindas: Dome Keeper, Wall World.
2. Tráfego que se acumula: Mini Metro, Flight Control, Mini Motorways.
3. Luz como ferramenta: Alan Wake, Luigi's Mansion, Lumines não serve (só o nome).
4. Mar que dá medo: Dredge, Sunless Sea, Static Dread.
5. Ofício solitário e ritual: Papers Please, Firewatch, No, I'm not a Human.
6. Partida curta que pede mais uma: Vampire Survivors, Nodebuster, Ballionaire.

### concorrentes
Procurar na loja: lighthouse, farol, keeper, beam, storm, boats, harbor, "guide ships". Já conhecidos: Static Dread: The Lighthouse, The Lighthouse
Keeper, Beacon, Dredge. Eixos para começar: o quanto a mão trabalha (olhar ↔ operar sem parar) e o quanto assusta (acolhe ↔ apavora).

### arte
Mar preto de verniz, barcos de brinquedo de lata litografada dos anos 1930 a 1950, faróis e cartas náuticas, ex-votos marítimos, pintura de Ryder
e de Aivazovsky para onda e luz, esmalte de placa de rua. Evitar: azul petróleo com névoa roxa, polvo gigante genérico, papel de carta náutica
bege, baixo polígono pastel.
