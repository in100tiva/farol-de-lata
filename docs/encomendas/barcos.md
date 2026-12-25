# Encomenda: os barcos

São a estrela do jogo: de 3 a 12 na tela o tempo todo, vistos de cima (50°) e de longe (88 u, lente fechada). O jogador os conhece primeiro
por três luzinhas no escuro e, quando a luz bate, pela cor. Um barco tem de se reconhecer pela **silhueta e pela pintura**, a 40 pixels de
comprimento na tela.

Tudo é brinquedo de lata: casco curto e gordo, volumes só de casco, cabine, mastro, chaminé e chave. Janela, rebite, corda e gente são
**impressos** na chapa, com a tinta 1 ou 2 px fora do lugar. Borda dobrada, grossa demais, com um fio claro de metal na quina. Todo casco
leva uma faixa creme `#F2E3BF`: vermelho escuro não se lê no mar preto.

Origem na linha d'água, no meio do casco, proa em +Z. 1 u vale uns 4,7 m de faz de conta.

1. **pesqueiro** (metade do esforço): 3,0 u × 1,1 u, borda a 0,45 u da água. Cabine torta na popa, chaminé curta, um pescador impresso na
   janela que sorri. **Três pinturas:** vermelho `#E8563F`, azul de fábrica `#2C5F8A` e mostarda. Cada uma com um desenho diferente no
   casco (peixe, estrela, onda), que vira o quadrinho dele na parede da manhã. Até 14 mil triângulos.
2. **cargueiro**: 7,5 u × 2,1 u, baixo e comprido, três porões com tampa, cabine alta na popa, a chave enorme do lado. Tem de parecer
   pesado e teimoso. Até 22 mil.
3. **lancha**: 2,2 u × 0,75 u, branca com listra vermelha, envelope impresso no convés, chave pequena e nervosa. Até 9 mil.
4. **espelho**: o casco do pesqueiro sem pintura, polido, com a marca da solda aparecendo. Até 12 mil.
5. **encalhado**: o pesqueiro tombado 60°, amassado na proa, ferrugem onde a tinta saltou, meio debaixo d'água. Até 14 mil.

**Partes:** `chave` (gira no próprio eixo, do lado do casco) e `bandeira`. **Pontos:** `luz_verde`, `luz_vermelha`, `luz_branca`, `esteira`
(popa, rente à água), `fumaca`, `lanterna` (de onde ela sobe quando o barco chega). As luzinhas quem acende é o jogo.
