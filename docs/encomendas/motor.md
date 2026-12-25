# Encomenda: o facho

O facho é o jogo. É a única luz quente e grande da noite, gira com o mouse o tempo todo e só dentro dele o mundo tem cor. Vem antes de
tudo: os outros artesãos vão fotografar as peças com ele.

## O que precisa existir, do mais importante ao menos

1. **Um facho na cena** (`Cena::facho`, vazio por padrão): de onde sai, para onde aponta, miolo e borda em graus, alcance em u, cor e força.
   No jogo: sai de 9 u de altura, no meio do mundo, aponta para o mar a até 30 u; miolo nítido de 7 a 9° para cada lado, que é o da regra, e mais 2° de borda macia.
   Ilumina chão, água e corpos com a forma e o relevo deles, como as outras luzes. Nada de círculo colado no chão.
2. **Cor só na luz.** Um número no clima (`cor_no_escuro`, padrão 1 = como hoje) diz quanto de cor sobra fora do facho. No jogo é 0,06. Dentro
   do miolo a cor é inteira; na borda ela entra aos poucos. Um corpo pode segurar a cor sozinho (`Corpo::viva`, de 0 a 1, padrão 0): o
   barco que acabou de sair da luz leva 1,5 s para apagar.
3. **O feixe no ar.** A luz se vê atravessando a noite, mais densa perto da lâmpada, e some antes de tocar a água. No nevoeiro é parede
   de leite; na noite limpa, quase nada. Um número de 0 a 1.
4. **Chuva e respingo acesos por ele:** partícula fora do facho quase não se vê, dentro brilha.
5. **Sombra do facho:** casco e pedra tapam a luz e deixam escuro o que está atrás. É regra do jogo da noite 6 em diante, então a borda da
   sombra tem de se ler a 88 u de distância. Se custar caro, resolução baixa e borda mole servem.
6. **O brilho na água:** no mar preto, o facho deixa um rastro quente partido pelas cristas. É a foto da capa.
7. **O barco espelhado na água.** Hoje o mar só espelha a cena até 70 u do olho (`mar`, em `shaders/efeitos.wgsl`), e a câmera deste jogo está a 88:
   nada se reflete. Meça pela distância até o alvo da câmera.

## O que o jogo faz hoje no lugar

`facho`, em `crates/jogo/src/cenario.rs`, soma discos de luz no ar e na água, e não devolve a cor de nada; `Vivo::cor`, em `atores.rs`, escurece
cada barco pela tinta. Quando `Cena::facho` e `Corpo::viva` existirem, eles tomam o lugar dos dois. Tire uma foto antes, para comparar:
`cargo run -p jogo -- --foto <sua pasta>/antes.png --acha cheio --tam 1600x900`.

## Limites

Uma cena com 12 barcos, mar, chuva e facho com sombra tem de caber em 16 ms em placa integrada a 1600×900. O que não usa facho
não pode mudar nem um pixel. Acrescente um mundo `farol` ao exemplo `mundos`: mar de noite, o facho, três barcos de caixa em cores
vivas (um no miolo, um na borda, um fora) e uma pedra que tapa a luz.
