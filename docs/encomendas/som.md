# Encomenda: o som

O jogador olha para um lado só; o resto do mar chega pelo ouvido, com o lado certo. O som é metade da regra: ele avisa antes de o olho ver.

**Identidade:** caixinha de música, tambor de lata, apito de barco e chuva em chapa. Menor harmônica. Assinatura de quatro notas: lá, dó, si, mi.
Pente de caixinha canta em toda peça; quando a corda acaba, ela vai ficando lenta e desafina um fio.

## Momentos, do que mais toca ao que menos toca

| O quê | Quando | Como deve soar |
|---|---|---|
| Corda | a luz completa um barco; até 40 vezes por minuto | três dentes de catraca subindo, curto e gostoso: é o som de acertar |
| Chamado | o barco esquece a luz | apito de lata que desafina no fim, com o tom de cada barco |
| Sino de perigo | 3 s antes da pedra | sino pequeno, aflito, repetido; nunca cobre o apito dos outros |
| Batida | barco na pedra | lata amassando e uma mola que salta; dói e não assusta criança |
| Chegada | o barco encosta | a assinatura em duas notas, uma lanterna que acende |
| Asas | a mariposa acorda e voa | pano grosso, grave, perto demais; é o único som mole do jogo |
| Pó | ela cobre a lâmpada | tudo abafa; fica só o bater dela e a manivela |
| Manivela | religar a lâmpada, 4 s | ferro com dente, sobe de tom até pegar |
| Onda | aviso de 3 s e a batida | puxada longa para trás e um tapa de água na lata |
| Raio | aos 40% e aos 75% da noite | seco e perto, com a cauda rolando para longe |
| Carta na bancada | escolher a peça de manhã | latão que encaixa |

**Lugar:** mar, vento e chuva em chapa sempre; no nevoeiro, tudo mais perto e sem agudo.

**Músicas:** `Titulo` (a caixinha inteira, sozinha), `Noite` (quase nada: baixo de corda e a assinatura de longe; ganha uma camada a cada
grupo de barcos) e `Manha` (a caixinha com tambor de lata e um acordeão pequeno, 40 s).

**Volume:** hoje o jogo inteiro toca a uns -29 LUFS, e jogo de computador costuma ficar perto de -23. Traga para lá sem passar de -1 dBFS.

**O que o jogo faz hoje:** `evento`, em `crates/jogo/src/sons.rs`, usa os efeitos da base no lugar destes (a corda é `Moinho` com `Achou`, o chamado é
`Assobio`...). Quem liga os seus lá é quem coordena: diga no relato que efeito entra em cada momento e com que volume. Cenas do robô boas para
`ferramentas/ouvir.mjs`: `pedra`, `mariposa` e `perdeu`.
