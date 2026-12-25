# Encomenda: a interface

## Que objeto ela é

A **tampa da caixa** em que o farol de brinquedo veio da fábrica: lata litografada, impressa em poucas cores chapadas sobre creme, com a tinta 1 ou
2 px fora do lugar, a retícula aparecendo de perto, a borda dobrada e grossa com um fio claro de metal na quina, um amassado e uns riscos de quem já
brincou muito. Tudo que se lê está impresso nela ou preso nela: etiqueta de papelão com barbante, quadrinho de lata, rebite de latão.

Ela **só existe quando não há luz para apontar**: no título, na pausa, nas opções e de manhã. À noite a tela fica vazia, de propósito: a parede de
lanternas é o placar e a chave de corda no rochedo é o relógio. Não ponha nada ali fora o que está no item 3.

Nunca: madeira, papel pautado, tecido, plástico, vidro fosco, água azul. O material é `Mat::Lata` para o que é tampa e `Mat::Metal` com `cor::LATAO`
para rebite, trilho e borda; `Mat::Laca` se precisar de um preto espelhado. Hoje as telas funcionam, com o arranjo que veio da base e só a paleta trocada:
**mude o arranjo, não só a pele.**

## As telas, na ordem de importância

1. **A manhã** (metade do esforço: é onde o jogador decide, e a tela que ele mais vê). Entra 2,4 s depois do fim da noite, sobre o mar clareando, e
   fica uns 40 segundos. O jogador precisa responder a duas perguntas: *como foi a noite?* e *que peça eu levo?*
   - **Como foi:** o título ("Amanheceu", ou "O mar levou demais" se perdeu), quantos de quantos barcos, e um quadrinho de lata para cada barco que
     apareceu, com a pintura dele (`ico_barco1` a `ico_barco3`); o perdido fica no lugar dele, só a silhueta gasta. De 4 a 45 quadrinhos: com 45, em
     mais de uma fileira, ainda se vê qual é qual.
   - **A bancada:** três peças, uma escolha. Cada uma diz o nome, o que faz em uma frase, o nível (0 a 3), o preço e se dá para pagar. Quem não
     tem lanterna para nenhuma precisa ver isso num olhar, e seguir sem culpa. Depois de comprar, a escolhida se destaca e as outras saem.
     Hoje são três caixas iguais: cada peça merece o desenho dela impresso (`ico_lente`, `ico_rolamento`, `ico_pavio`, `ico_vidro`, `ico_boia`,
     `ico_bote`, que você pede no relato).
   - **As lanternas** que se tem, sempre à vista perto dos preços.
   - **Seguir:** "Próxima noite" ou "Repetir a noite", o botão principal. "Ir para o título", pequeno.
   - **Casos:** primeira abertura sem noite passada; peça já comprada; nenhuma peça que se possa pagar; noite perdida; peça no nível 3 não aparece.
2. **O título.** O nome do jogo é um modelo 3D da cena, à esquerda e em cima: não o desenhe. Botões: Continuar (com a noite e as lanternas), Novo
   jogo (que pede confirmação se já há partida: o jogo antigo sai de cena e fica uma cópia), Opções, Sair. Sem partida gravada, Novo jogo é o principal.
3. **À noite,** só isto: a manivela quando a lâmpada apaga (anel que enche no pé da tela, com o recado do que fazer), o recado do modo foto e o aviso de
   erro no disco, que é raro. Nada na metade de cima, onde o olho procura barco.
4. **A noite 24 vencida:** "O farol é seu". É o fim do jogo, e hoje é a tela da manhã com outra frase. Merece ser outra coisa: a tampa inteira, com a frota
   impressa em volta e o total de barcos salvos.
5. **A pausa:** Voltar ao jogo, Opções, Ir para o título, Sair do jogo; os quatro controles; e que sair no meio da noite volta ao começo dela.
6. **As opções:** três volumes, qualidade da imagem (Leve, Boa, Linda), tamanho da interface (P, M, G, GG), tela cheia e uma nova, **"Relâmpago suave"**:
   acrescente `relampago_suave: bool` em `Opcoes`, desligado de fábrica. Quem faz o clarão obedecer é o jogo.
7. **Carregando:** na primeira abertura leva até 40 segundos esculpindo os modelos; nas outras, um piscar. Diga o que está acontecendo.

## Os maiores números e textos

- Noite 24. Lanternas: 9.999. Barcos numa noite: 45. Preço: 50. Nível: 3 de 3.
- "29 de 42 barcos salvos" e, na linha de baixo, "Noite 24. Só podia levar 5; agora pode 6." ou "Noite 23. Na próxima, o mar só pode levar 5 dos 42 barcos."
- "O jogo da noite 24 sai de cena. Fica uma cópia dele na pasta do jogo."
- "Dá corda mais depressa. Na mariposa também." e "Mais uma pedra perto fica acesa a noite toda."
- "A lâmpada apagou. Mexa o mouse sem parar para dar manivela."

## O contrato com o código

- `Painel`, `Pedido`, `Vista`, `Resumo` e `Opcoes` continuam com os nomes e campos de hoje. Campo novo pode; campo que some, não.
- O robô acha cada botão pelo nome e confere o jogo inteiro por eles. Estes nomes ficam: `Novo jogo`, `Continuar`, `Começar outro`, `Voltar`, `Opções`,
  `Sair`, `Pronto`, `Voltar ao jogo`, `Ir para o título`, `Sair do jogo`, `Próxima noite`, `Repetir a noite`, o nome de cada peça (`Lente`, `Rolamento`,
  `Pavio`, `Vidro`, `Boia`, `Bote`) e o de cada opção.
- Botão que não tem volta (Começar outro, levar uma peça) não pode nascer debaixo da mão de quem acabou de clicar.
- Tudo cabe em 1024 × 768 com a interface no GG.

## Ordem de importância

A manhã. Depois a manhã de novo, com 45 barcos e sem dinheiro. Depois o título, o fim, a pausa, as opções, e por último o carregando.
