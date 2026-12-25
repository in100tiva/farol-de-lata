# Encomenda: o letreiro

É a capa do jogo: o nome "Farol de Lata" num mar preto, de noite, com o farol varrendo a água atrás dele. O jogador olha uns 10 segundos toda vez
que abre o jogo, e a mesma imagem aparece na loja com 230 pixels de largura.

Hoje é a placa de tábua, corda e musgo que veio da base. Nada disso existe neste mundo: não pode sobrar madeira, corda nem pano.

1. **As letras** (dois terços do esforço): lata estampada, como letra de fachada de parque de diversões. Cada uma é uma caixinha rasa: borda
   dobrada e grossa, um fio claro de metal na quina, a chapa pintada no fundo e, no meio do traço, uma fileira de lampadinhas de vidro acesas.
   "Farol" em creme `#F2E3BF`; "de Lata" em vermelho `#E8563F`, com as lampadinhas creme. Uma letra um pouco torta, uma lampadinha
   queimada, um amassado: o farol é velho e alguém cuida dele.
2. **O que as segura:** uma armação de latão que sai da água em duas pernas, como uma baliza de navegação, com rebites e travessas. Fina: quem
   aparece são as letras. Se couber, um remate que só este jogo teria, como a chave de corda do lado. Até 8,6 u de largura por 4,6 u de texto; a
   primeira linha começa a 0,75 u da água, e as pernas descem 0,6 u abaixo dela.

**O contrato com o código:**
- `pub fn letreiro(titulo: &str) -> Modelo` continua igual, e qualquer título serve, com acento e pontuação: o teste do crate prova cinco.
- Cada letra é uma parte de nome `letra`, na ordem de leitura, com o pivô onde ela se prende e eixo X. O jogo balança todas as partes, umas
  depois das outras, até 4° para cada lado: nada pode bater nem se soltar.
- Lampadinha brilha com `.brilhar(1.0)`. Luz de verdade (`.luz`), no máximo três, espalhadas, raio 6 e força 2: mais do que isso junto risca a água.
- O jogo põe duas luzes na frente para a leitura e ocupa com o letreiro 56% da largura da tela. Até 60 mil triângulos.

**Ordem de importância:** ler o nome a 400 pixels de largura, com as letras vistas de frente no escuro; a silhueta da armação; as lampadinhas; os detalhes.