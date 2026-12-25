# Como escrever uma encomenda

Uma encomenda é o que um artesão lê antes de fazer a parte dele: um arquivo por família (`casas.md`, `mata.md`) ou por
ofício (`gente.md`, `gestos.md`, `som.md`, `texturas.md`, `letreiro.md`, `interface.md`, `motor.md`, `fases.md`). Quem lê não viu a
conversa nem sabe o que os outros estão fazendo. O que ficar de fora ele inventa, e o jogo não vai encaixar.

## O que não pode faltar

1. **Para que serve no jogo.** O que o jogador faz ali, de que distância vê, quanto tempo olha.
2. **Medida em u** (1 u = a altura de um adulto): comprimento, largura, altura, altura da superfície de trabalho.
3. **Do que é feito**, com os materiais que mandam, e de três a seis detalhes que contam uma história.
4. **O contrato com o código:** nomes de pontos (`posto1`, `porta`), partes que se mexem (nome, pivô, eixo), luzes (raio, força).
5. **Orçamento de triângulos.**
6. **Ordem de importância**, com a estrela primeiro. Se tudo é importante, o esforço se espalha e nada fica bom.

O que fica para o artesão: como fazer. Diga o resultado, não o passo a passo.

## Exemplo de peça bem encomendada

> **1. traineira** (a estrela: aparece em toda tela e na capa; gaste aqui metade do esforço)
> O barco do jogador, visto de cima a uns 45°, sempre no centro. Casco de madeira de 5,2 u por 1,9 u, borda a 0,7 u
> da água, proa alta e gorda, pintura azul lascada até a madeira na linha onde a rede raspa. Cabine torta na popa, 1,6 u de altura,
> com telhado de zinco emendado e uma janela acesa. No convés: caixotes, boia de vidro na malha de corda, um banquinho que não
> combina com nada, a caneca presa por barbante. Do lado, a placa com o nome raspado.
> **Pontos:** `leme` (de pé, olhando para a proa), `guincho`, `fumaca` (chaminé), `esteira` (popa, rente à água).
> **Partes:** `guincho` (eixo X), `bandeira` (eixo Y), `rede` (pivô na borda, eixo Z). **Luz:** farol da proa (raio 9, força 4) e
> janela (raio 3, força 1,2). Até 45 mil triângulos.

O mesmo pedido mal feito seria: "um barco de pesca bonito e detalhado". Volta um barco genérico, do tamanho errado, sem lugar
para o pescador ficar.

## Quando é só uma parte

O fluxo não recebe recado de outro jeito: vai no topo da encomenda, antes de tudo.

> **Refazer**
> - `traineira`: a proa ficou reta, e na foto `<caminho>` parece caixa. Curva de baixo para cima, 0,4 u mais alta que a popa.
> O resto está aceito: não mexa.

São três casos, e quem lê conhece os três pelo nome:

- **Refazer:** o que voltou fraco, com a foto que mostra.
- **Só agora:** a novidade, num jogo que já tem a arte dele.
- **Parou no meio:** a rodada caiu. O que já está bom e o que falta.

Quando ficar bom, apague essa parte.

## Som, texturas, gestos, fases

- **Som:** onde e quando toca, quantas vezes por minuto, que sentimento, e a lista de momentos do jogo que precisam de música.
- **Texturas:** que coisa de verdade é, a que distância se vê, quais peças vão usar, quais materiais da base servem com outra cor.
- **Gestos:** o que a pessoa está fazendo e por quê, quanto dura, quando bate (som e poeira saem aí), se segura algo, se repete.
- **Fases:** quais fases da tabela do desenho, em que ordem, quanto cada uma demora, e as três primeiras, já prontas, como régua.
- **Interface:** que objeto do mundo ela é, cada tela com o que o jogador precisa decidir ali, e os maiores números e textos possíveis.
