# Farol de Lata: desenho do jogo

## Em uma frase

**Você é a luz de um farol de brinquedo: tudo que o facho toca ganha cor e vem atrás dele, inclusive o que não é barco.**

- **Gênero na loja:** incremental de mão ativa. Etiquetas: Incremental, Atmospheric, Naval, Roguelite, Lovecraftian. Tower Defense, se
  entrar, por último; Horror e Lighthouse, fora do título.
- **Preço-alvo:** US$ 6,99 e R$ 19,99, com 20% de desconto na estreia.
- **Tamanho de uma partida:** noites de 1 min 25 s a 5 minutos; 24 noites em três luas, de 1,6 a 1,7 hora.

## Por que este jogo

| O que a pesquisa achou | O que fizemos com isso |
|---|---|
| Defesa de torre de US$ 3 a 8: 3 de 487 passaram de mil avaliações. Incremental de US$ 5 a 8: 44 de 628. | Noite curta, uma peça de manhã, noite de novo; nenhuma torre, nenhum tiro. Mudou o jogo, não só a etiqueta: trocar a etiqueta não muda a chance. |
| Uma campanha de 45 minutos cabe inteira no prazo de reembolso da Steam, que é de 2 horas. | Três luas com as mesmas regras e outro mar. Nenhuma peça de código a mais. Ainda cabe no prazo: veja "Em aberto". |
| Em "só funciona onde você olha" (The King is Watching, 600 mil cópias), a mesma noite sem fim cansou. | Cada noite da primeira lua, até a 7, traz novidade. A 6 traz duas: o barco-espelho e a sombra. |
| Apontar um facho já tem 27 vizinhos com ficha. Em alguns a luz também guia navios (Brennan's Light, EPIBDA, Beacon: Faroleiro), e em Brightwatch Bay a pedra também muda de lugar. | O gesto não é novidade, e não se vende como se fosse. Só nosso, pelo texto das lojas: olhar demais acorda o que não devia, o barco perdido vira pedra e pagar a peça escurece o mar. |
| Decidir se quem chega é de confiança dá medo com pouca arte (No, I'm not a Human, 93% positivas). | A mariposa: a mesma luz que mostra o que ela é já está acordando ela. |

## O laço

1. **Ache.** No escuro, um barco são três luzinhas: verde, vermelha e branca. Passar o facho mostra a cor dele.
2. **Chame.** Parar a luz dá corda: a chave do casco gira e ele vem atrás dela.
3. **Desconfie.** Duas luzes da mesma cor não são um barco. São as manchas da asa de uma mariposa de verdade.
4. **Largue.** O barco lembra da luz por 8 segundos. Acender uma pedra para ele desviar é deixar outro no escuro.
5. **Gaste.** Barco que encosta no cais vira lanterna na parede. De manhã, lanterna compra uma peça nova, e o mar perto escurece.

A tensão que sustenta tudo: **a luz é uma só. Quem você ilumina vem, quem você larga esquece, e olhar bem uma coisa é chamar essa coisa.**

## A partida

- **A noite** sempre chega ao amanhecer. Perder mais de um em cada oito barcos repete a noite, com um de folga a mais por derrota, até três.
  Noite perdida também paga: as lanternas ganhas ficam.
- **Dentro da noite** a novidade vem primeiro e sozinha; depois, grupos com um barco solto entre eles, para respirar: de três a cinco barcos na
  primeira lua, de seis a nove nas outras. O último chega 38 s antes de amanhecer: o fim da noite não fica vazio.
- **A manhã** mostra a noite em longa exposição, pendura um quadrinho de lata por barco salvo e põe três peças na bancada, sorteadas.
  Leva-se uma. Dura uns 40 segundos.
- **Grava** ao amanhecer. Sair no meio recomeça a noite.
- **Ganha** quem chega ao fim da noite 24.

## Regras com número

Medidas em u, com o farol no zero. Um barco de pesca tem 3 u.

| O facho | Começa | Nível 1 | Nível 2 | Nível 3 |
|---|---|---|---|---|
| Largura (Lente) | 14° | 15° | 16,5° | 18° |
| Giro por segundo (Rolamento) | 160° | 210° | 270° | 340° |
| Luz parada para dar corda (Pavio) | 1,0 s | 0,85 s | 0,72 s | 0,6 s |

| O barco | Quanto |
|---|---|
| Ganha cor | 0,1 s de luz, e perde em 1,5 s: uma passada rápida deixa um rastro de meia cor, e é assim que se acha um barco |
| Velocidade e curva | 1 u e 40° por segundo |
| Pedra acesa | os barcos sabem dela por 3 s; desviar ganha de seguir a luz |
| Sino de perigo | toca 3 s antes de a proa bater, já contando a curva; no cargueiro, 6 s. Um anel claro marca o barco e a pedra. Cala 1 s depois de o perigo passar. Quem põe a luz na pedra em 0,3 s salva quase todos |
| Casco | conta da proa à popa: de proa na pedra, afunda; de costado, raspa, escorrega e segue; entalado entre duas, afunda |
| Dois que se cruzam | cede quem vem atrás; lado a lado, quem chegou depois |
| Perto da parede de lanternas | enxerga sozinho: 0,25 u além do cais por lanterna, até 30 lanternas |

| Lua | Memória do barco | Vento que desvia | Até onde a luz chega |
|---|---|---|---|
| Mar manso (noites 1 a 8) | 8 s | 14° por segundo | 30 u |
| Temporal (9 a 16) | 7 s | 24° por segundo | 30 u |
| Nevoeiro (17 a 24) | 5,5 s | 16° por segundo | 23 u |

| Noite da lua | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Segundos: mar manso | 85 | 130 | 155 | 190 | 200 | 215 | 240 | 270 |
| Segundos: temporal e nevoeiro | 110 | 150 | 180 | 210 | 225 | 240 | 260 | 290 |
| Barcos: mar manso | 4 | 8 | 11 | 15 | 18 | 21 | 24 | 28 |
| Barcos: temporal | 18 | 21 | 24 | 27 | 29 | 32 | 34 | 38 |
| Barcos: nevoeiro | 19 | 23 | 26 | 30 | 32 | 35 | 38 | 42 |
| Estreia na 1ª lua | o gesto | mariposa | onda | raio | cargueiro | espelho | lancha | nada: tudo junto |

- **A onda** avisa por 3 s, e vem de trás do barco mais longe: largar a luz dele por um instante ou arriscar a lâmpada. Se o vidro estiver
  virado para ela, a lâmpada apaga e pede 4 s de manivela: roda enquanto o mouse se mexe ou um botão dele fica apertado. É o mesmo gesto
  depois da mariposa.
- **O raio** cai aos 40% e aos 75% da noite: três ou quatro pedras mudam de lugar, e o clarão as mostra por meio segundo.
- **A sombra:** da noite 6 em diante, pedra grande esconde o que está atrás dela, até onde a luz passa por cima: mais ou menos meia vez a
  distância da pedra ao farol. A tela desenha com o mesmo número: escuro que se vê é escuro que vale.
- **Quem chega** tem pelo menos 5 s de água livre na frente, contando o vento, não nasce a menos de 5 u de outro barco e leva 2 s para sair do
  escuro: primeiro as luzes de bordo.
- **A primeira batida do jogo** só raspa, seja de que barco for: ele perde tinta, solta-se da pedra e segue. Quem demora a achar a luz aprende o
  sino ali, de graça.

**Provado com robôs, 24 campanhas de cada (`crates/simula`, exemplo `partidas`):** luz parada e luz apagada perdem todas as noites da
segunda em diante; luz girando ganha a segunda 2 vezes em 24, e nenhuma depois. O robô atento salva de 94% a 100% dos barcos e quase não repete
noite. O descuidado salva de 97% a 100% na primeira lua e de 90% a 97% nas outras; repete uma vez em cada quatro as duas noites que abrem a
segunda lua, e uma em cada seis as que abrem a terceira. A campanha leva 1,6 hora para um e 1,7 para o outro, sem contar pausa.

## Quem aparece

| Quem | Sinal no corpo | O que faz | Como lidar |
|---|---|---|---|
| Barco de pesca | chave no casco, janelinhas pintadas | segue a luz e esquece | dar corda e voltar |
| Cargueiro | três vezes maior, chave lenta | demora 3 s para virar; vale 3 lanternas | acender cedo, com a curva pensada |
| Barco-espelho | casco sem pintura, polido | rebate o facho e acende o que está atrás da pedra | mirar nele para iluminar outro |
| Lancha do correio | vermelha e branca, chave rápida | corre o dobro, lembra metade do tempo | voltar a ela duas vezes |
| Mariposa | duas luzes da mesma cor; na luz, é pó e pluma, sem cor de lata | pousada, boia como um barco. Acordada, voa para a lâmpada enquanto o facho está perto, cobre a luz e apaga 3 lanternas | tirar a luz antes que ela abra as asas; se abriu, virar o facho 60° para longe: ela para no ar e, em 4 s, pousa |
| Casco encalhado | tombado, enferrujado | é um barco perdido: vira pedra nas noites seguintes, até 6 | aceso, serve de boia por 10 s |

## O que se destrava

Três das seis aparecem por manhã. Todas trabalham sozinhas: nenhuma pede tecla nova.

| O quê | Lanternas por nível | Para que serve |
|---|---|---|
| Lente | 6, 15, 30 | facho mais largo |
| Rolamento | 6, 15, 30 | a luz chega antes |
| Pavio | 8, 20, 40 | dá corda mais depressa, e acorda a mariposa mais depressa |
| Vidro | 7, 17, 35 | aguenta 1, 2 ou 3 ondas por noite |
| Boia | 9, 22, 45 | 1, 2 ou 3 pedras acesas a noite toda |
| Bote | 10, 25, 50 | salva a gente de 1, 2 ou 3 naufrágios por noite |

## Os primeiros cinco minutos

1. **0 s.** Chuva na lata, mar preto e um apito ao longe. O facho já está na mão.
2. **5 s.** O facho passa por um barquinho. Só onde a luz bate ele é vermelho.
3. **8 s.** A luz fica 1 segundo nele: a chave do casco começa a girar, com estalo de corda, e ele vira para o facho. Pedra acesa no caminho,
   ele contorna.
4. **20 s.** Chegam mais dois. Um vai ficar no escuro, e é você quem escolhe qual: a chave dele para em 8 s, ele apita e segue à toa.
5. **30 s.** O primeiro encosta. A lanterna dele sobe por uma corda e o mar perto do rochedo clareia um pouco.
6. **50 s.** O quarto e último vem sozinho, com a luz toda para ele.
7. **1 min 25 s.** Amanhece. Quatro quadrinhos de lata na parede e três peças na bancada.
8. **2 min 15 s.** Noite 2. Duas luzes da mesma cor. O facho para nelas e a cor não vem. Então elas abrem, e são asas.
9. **Na noite 2 ou na 3** toca o primeiro sino: um anel marca quem ficou no escuro e a pedra em que ele vai bater. Com a luz nela, ele desvia.
   Se tocar já na primeira noite, ninguém perde nada: a primeira batida só raspa.

**O momento de contar para um amigo:** "eu iluminei para ver se era barco, e era uma mariposa do tamanho dele; por ter olhado, ela veio".
Chega antes dos 3 minutos.

## Cara própria

- **Uma foto sem o nome é reconhecida por:** mar de laca preta com ondas penteadas, um facho quente e, só dentro dele, barquinhos de lata
  impressa em cor viva.
- **Do que o mundo é feito:** lata impressa, laca preta, latão e vidro grosso. A mariposa é a única coisa viva: pluma e pó. Nunca aparece
  madeira, tecido, plástico nem água azul.
- **Forma:** casco curto e gordo, três vezes mais comprido que largo. Volume é só casco, cabine, mastro, chaminé e chave; janela, rebite e
  gente são impressos na chapa, com a tinta 1 ou 2 px fora do lugar. Borda dobrada, grossa demais, com um fio claro de metal na quina.
- **Luz e hora:** noite sempre. O farol é a única luz quente e grande (2.400 K); lua, espuma e relâmpago são frios. Fora do facho a cor cai a
  6%; dentro, 100%: acende em 0,1 s e apaga em 1,5 s. O facho tem miolo
  nítido, que é o da regra, e 2° de beirada mole, que mostra mas não dá corda. O mar só se vê no reflexo.
- **Cores:** mar `#0C0C0C` a `#1E1B17`, lata vermelha `#E8563F`, creme `#F2E3BF`, azul de fábrica `#2C5F8A`, névoa `#1E2733`. Acento, e só na
  luz: `#FFA23C`. Todo barco leva uma faixa creme: vermelho escuro não se lê no mar.
- **Câmera e movimento:** fixa, alta, de lente fechada (28°), 50° de inclinação, a 88 u e com o farol um pouco acima do meio da tela: mais
  perto, barco que vem de baixo nasceria fora dela. Escorrega até 4% da tela para o lado do facho e nunca gira. O barco parece brinquedo e balança como navio: 4 a 6 s por balanço. Relâmpago clareia uma vez e apaga em 0,5 s, com chave de desligar.
- **A interface é:** a tampa da caixa do brinquedo, em lata litografada, e só existe de manhã. À noite não há nada na tela: a parede de
  lanternas é o placar e uma chave de corda no rochedo é o relógio.
- **O som é:** pente de caixinha de música, tambor de lata, apito de barco e chuva em chapa. Assinatura de quatro notas: lá, dó, si, mi.

## O que fazer, por família

| Família (crate) | Peças | Quem faz |
|---|---|---|
| motor | o facho: cone que devolve a cor, com o feixe no ar e a chuva só dentro dele; o clarão do raio, com versão suave | 1 artesão, primeiro |
| `barcos` | pesqueiro em 3 pinturas, cargueiro, espelho, lancha e o encalhado, com a chave como parte móvel | 1 artesão, a estrela |
| `mariposa` | pousada, abrindo, voando e cobrindo a lâmpada; pluma e pó | 1 artesão |
| `rochedo` | farol com a lanterna que gira, o faroleiro de lata na manivela, parede de lanternas, cais, bancada, cinco pedras e a boia | 1 artesão |
| letreiro | o nome em lata estampada, com lâmpadas | 1 artesão |
| som | corda, apito por barco, sino, onda, trovão, asas; três músicas de caixinha | 1 artesão |
| interface | a tampa da caixa, a bancada, os quadrinhos dos barcos salvos | fluxo da interface |

## A conta

Contas nossas, com os números de `docs/pesquisa/dados/mercado.json`. O custo real da obra ainda não foi posto: quem paga é que o diz.

| Quanto | De onde sai |
|---|---|
| Sobram uns US$ 4 por cópia de US$ 6,99 | US$ 40 mil por 10 mil cópias, sem descontar promoção nem preço regional |
| Uma obra de US$ 100 mil pede 25 mil cópias | a US$ 4 por cópia; os US$ 100 mil são o exemplo da GameDiscoverCo, não o nosso custo |
| 30 mil listas de desejos dão 3.300 cópias, uns US$ 13 mil | 0,11 cópia por lista, só na primeira semana |
| 584 dos 628 incrementais de US$ 5 a 7,99 não passaram de mil avaliações | 628 menos os 44 que passaram |
| O teste com gente leva uns 8 minutos por pessoa | três noites (85, 130 e 155 s) e duas manhãs de 40 s |

## Em aberto

- **O teste que decide:** dez pessoas jogam três noites; se menos de seis pedirem outra, o jogo para. Vem antes da arte final. As noites 1
  e 2 já se jogam em `pronto/farol-de-lata.exe`. Faltam a data e quem chama as dez pessoas.
- **O que passa das 2 horas**, a decidir antes do dinheiro: a campanha de 1,6 a 1,7 hora ainda cabe no reembolso, e os incrementais parecidos
  prendem de 3 a 5. Mais uma lua custa pouco, mas só depois de gente jogar as três sem cansar.
- **A compra acaba antes da campanha:** seis peças de três níveis são 18 compras, e há 23 manhãs. Um quarto nível nas seis dá 24.
- **O fim da demo:** a primeira lua dura uns 30 minutos com as manhãs, e a demo que serve de régua teve mediana de 36. A nossa pode entrar na
  segunda lua.
- **A tempestade sem fim**, com um barco a mais por minuto depois da noite 24, não foi feita. É o que dá motivo para voltar a quem já ganhou:
  entra se o teste com gente mandar seguir.
- **Se o prazo apertar,** saem o barco-espelho e a lancha. Lua, nunca: a campanha já é curta.
- **O nome lá fora:** Tin Sea está livre nas mesmas quatro lojas; falta checar marca registrada.

## O que ficou de fora de propósito

- Combate, vida, óleo, abastecimento e segunda tecla: a mão já tem trabalho.
- Rádio, história com texto, faroleiro andando.
- Segundo farol, segundo mar, jogo em rede, modo para dois.
- Peça que vire o facho sozinha: tira a mão da luz, e a pesquisa mostra que é aí que o jogo acaba.
- Barco salvo pendurado no teto e ex-voto na parede: a lanterna é o placar e o quadrinho da manhã é a lembrança; mais que isso confunde.
- Peça que não apareça em uma foto.
