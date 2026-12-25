# Encomenda: a mariposa

É o susto e a piada do jogo: num mundo de lata, a única coisa viva. Pousada na água, no escuro, engana como barco. Na luz não ganha cor: é
pó, pluma e olho. Do tamanho de um barco de pesca, e por isso enorme.

O jogador a vê de longe, no escuro, por duas manchas claras do mesmo tom; depois dentro do facho, por um segundo, enquanto ela abre as asas; e
por fim de perto, cobrindo a lâmpada.

1. **mariposa** (tudo aqui): 3,4 u de comprimento fechada; asas abertas, 6,5 u de ponta a ponta. Corpo gordo de pluma, antenas de pente,
   patas finas. Asa cinza-parda com desenho de casca de árvore, e em cada asa de baixo um olho pálido: são eles que passam por luzes.
   Pó que solta da borda. Olho e desenho da asa são impressos (`forja::estampa`, no guia da forja): não flutuam nem piscam de longe. Bonita de verdade, não nojenta: quem tem medo de inseto continua jogando. Até 26 mil triângulos.

**Partes:** `asa_esquerda`, `asa_direita`, `asa_baixo_esquerda`, `asa_baixo_direita` (pivô na raiz, eixo do corpo), `antenas`. Fechadas, as asas
fazem um telhado que de cima lembra um casco. Só com esse eixo a ponta da asa entraria na água: o jogo, ao fechar, encolhe a envergadura
para 42% (`mariposa`, em `crates/jogo/src/atores.rs`). Esculpa a asa aberta. **Pontos:** `olho_esquerdo` e `olho_direito` (onde ficam as manchas), `patas`.
Origem na barriga, cabeça em +Z.
