# Farol de Lata: andamento

Quem retomar este projeto começa por aqui. Quem coordena atualiza ao fim de cada etapa e sempre que toma uma decisão.

**Agora:** o jogo está inteiro, 24 noites do título ao fim, e publicado com instaladores para Windows e Linux Mint na página de versões. Falta o que
robô não faz: gente jogar e dizer se deu vontade de ir de novo. A graça não foi provada.
**Até onde ir:** o jogo inteiro, publicado no GitHub.

| Etapa | Estado | O que ficou |
|---|---|---|
| 1. Ideia | pronta | `docs/ideia.md` |
| 2. Pesquisa | pronta e conferida por dois céticos | `docs/pesquisa/dados` |
| 3. Veredito e desenho | pronto | `docs/desenho.md` |
| 4. Quadro entregue | pronto: montado, criticado duas vezes por quem nunca o viu e consertado | `docs/pesquisa/index.html` |
| 5. Esqueleto jogável | pronto e jogado pelo robô; falta gente jogar | `crates/simula` (as regras), `crates/jogo` |
| 6. Encomendas (peças, gente, texturas, som) | prontas, em três rodadas: `texturas` e `som`; `barcos` e `rochedo`; `mariposa` e `letreiro` | `crates/barcos`, `rochedo`, `mariposa` e `letreiro`; `Mat::Laca`, `Mat::Pluma` e a lata refeita; 7 músicas e 17 efeitos novos; a luz em `crates/jogo/src/cenario.rs` |
| 7. Interface | pronta: nota 7,2 do crítico, e os 18 defeitos dele consertados | `crates/painel`, `crates/tela`, `docs/encomendas/interface.md` |
| 8. Jogo inteiro, jogado do começo ao fim | pronto: sem tela, os robôs jogam as 24 noites; com a tela e o mouse, as duas primeiras; a última e a tela do fim, vistas em foto | exemplo `partidas`, em `crates/simula`; `crates/jogo/src/prova.rs` |
| 9. Lapidar | uma volta. Notas: mundo 5,5, peças 7; o olhar da jogada foi interrompido antes da nota. Os defeitos dos três foram consertados e ninguém deu nota nova | as decisões de 24/12, abaixo |
| 10. Revisar o código | pronta, em 2 h 49 min: 29 achados, 28 confirmados pelos céticos. Todos consertados, um deles só com aviso na tela: abrir o jogo de novo enquanto ele ainda monta | os testes de cada conserto |
| 11. Medir e entregar | pronto: 60 quadros por segundo na placa integrada desta máquina, e em 20 s só um passou de 20 ms (20,1; a placa gasta 9,4). O título aparece em 1,1 s | `pronto/farol-de-lata.exe` |
| 12. Publicar | pronto: cada versão é compilada, instalada, aberta e desinstalada em máquinas limpas antes de ir ao ar | `.github/workflows/instaladores.yml` |

## Decisões

- 24/12/2026: **vale com um recorte.** Como defesa de torre curta não se paga; como incremental de mão ativa, a US$ 6,99, sim. A campanha
  passou de 8 para 24 noites (três luas), sem regra nova nas duas últimas.
- 24/12/2026: o nome virou "Farol de Lata". "Faroleiro" já é nome de jogo na App Store e no itch.io.
- 24/12/2026: o barco falso virou mariposa de verdade num mundo de brinquedo: o sinal que a entrega (duas luzes da mesma cor) se aprende.
- 24/12/2026: os robôs mostraram que o nevoeiro era impossível (barco nascia fora do alcance) e as duas primeiras luas, fáceis demais.
  O mar passou a acabar onde a luz acaba, e o número de barcos subiu.

- 24/12/2026: o cético achou contradições entre arte e mecânicas. Ficou assim: as luzes de bordo ficam **sempre acesas** (são o que se
  procura no escuro, e a mariposa se entrega por elas); quem segue a luz por engano é a **mariposa**, não um barco cinza; só a **luz
  parada** dá corda, passar por cima apenas mostra; não há óleo; o facho tem miolo nítido na regra e beirada mole só na pintura.

- 24/12/2026: o segundo cético refez a contagem da Steam e achou vizinhos mais próximos (EPIBDA, Brennan's Light, Beacon: Faroleiro). A direção
  não mudou: na mesma faixa de preço, o incremental ganha da defesa de torre em toda régua. Mudou o que se diz que é só nosso.

- 24/12/2026, no esqueleto:
  - A câmera foi de 73 para 88 u. A 73, o barco que vem de baixo nascia fora da tela e levava uns 10 s para aparecer.
  - A manivela roda com o mouse mexendo ou com um botão dele apertado. O jogo inteiro é só mouse; Espaço e Esc pausam, F tira foto.
  - Grava-se a partida de manhã. Quem fecha no meio da noite volta ao começo dela.
  - A letra dos rótulos é Barlow Condensed e a dos textos, Alegreya Sans.
  - O estúdio é um pedaço do mesmo mar: "de dia" a peça está dentro do facho. Ele e o jogo leem a mesma luz, `clima::LACA`.
  - O que acontece no mar soa uns 10 dB acima da chuva e da música. De fábrica: volume geral 100, música 40, efeitos 80.
  - `pecas`, `gente` e `gestos` não entram no jogo. Ficaram de molde para quem fizer peça ou personagem novo.

- 24/12/2026: três regras contavam e não apareciam na tela, e ganharam imagem: o clarão do raio (`CLARAO`, em `cenario.rs`, com a versão suave
  das opções), a onda grande (`vaga`, em `rochedo`, e o algodão em `efeitos.rs`) e a luz que o barco-espelho rebate (`facho`, em
  `cenario.rs`). As três luas ganharam clima próprio (`LUAS`). O Vidro só aparece na bancada quando a noite seguinte tem onda.
- 24/12/2026: o crítico do mundo (nota 5,5) achou regra e imagem discordando. A sombra da pedra agora acaba no mesmo lugar nas duas, ninguém
  nasce em cima de casco, casco não empilha, quem chega surge aos poucos e a névoa fecha pela beira. Sem os barcos que nasciam batidos, o
  nevoeiro ficou fácil: a memória nele caiu de 6,5 para 5,5 s.
- 24/12/2026: o crítico da jogada mediu o sino e achou que um barco em cada quatro batia mesmo com a pedra acesa a tempo: ele trocava de lado
  no meio da curva. Agora sai pelo lado mais perto e segue por ele, e bate um em cada doze. O jogo ficou mais justo e fácil demais; para
  compensar, a folga caiu de um em cinco barcos para um em oito, e os grupos das duas últimas luas cresceram. A onda passou a vir de trás do
  barco mais longe, que é onde a mão está, e o fim da noite deixou de ficar 40 s vazio.
- 25/12/2026: a manhã mostra a noite em longa exposição: cada barco deixa a luz verde e a vermelha riscadas no mar, por onde passou. O ícone é o
  farol. O letreiro é de lata.
- 25/12/2026, na revisão do código:
  - O sino olhava em linha reta e avisava tarde quem vinha em curva: em quatro batidas de cada dez, menos de 1 s antes. Agora `ameaca` anda com
    o barco pela mesma função que o move, avisa 3 s antes (no cargueiro, 6) e toca um terço menos vezes. O anel marca também a pedra.
  - A mariposa acordada só avança enquanto o facho está perto. Longe dele para no ar, e em 4 s pousa. Antes atravessava o escuro até a lâmpada.
  - A primeira batida do jogo só raspa, seja de que barco for. Antes só o primeiro era poupado, e nascia com uma pedra adiante para ensinar o
    sino: em 120 de 400 estreias o sino tocava antes dos 12 s, sem a pessoa saber dar corda. Hoje são 8, e as batidas foram de 60 para 6.
  - Para o descuidado o jogo ficou um pouco mais leve: a noite 9 repetia 43% das vezes e hoje repete 23%; a 10 foi de 35% para 29%.
- 25/12/2026, versão 1.0.1: falhas raras, achadas na revisão da base de onde o jogo nasceu. Ninguém as viu acontecer aqui.
  - A partida não guarda segundos. Quanto se jogou é a noite e as derrotas nela, nessa ordem, que só andam para a frente (`guarda::conta`). Quem
    criar uma regra que volte um deles muda essa conta: o teste `quem_jogou_mais_sempre_conta_mais` acusa. A peça da manhã não conta: quem
    refez a noite trocaria as lanternas de agora pelas de antes.
  - Entre as pastas do jogo, quando se sabe de quem é a partida, vale a mais jogada, e a data do arquivo só desempata (`guarda::trazer`). Uma
    cópia trazida nasce mais nova que a de onde veio, e a data escondia a boa. Se a de hoje estragou, a de ontem responde por ela, aqui e na
    outra pasta. Se sumiu, só aqui: de lá a de ontem não vem sozinha, porque viria de novo a cada abertura. Na 1.0.0, com só a de ontem aqui,
    uma cópia velha apagava a única boa.
  - Quando as duas vêm de outra pasta, a que abre vem primeiro. Se o disco recusar, a outra nem começa: sozinha, a estragada apagaria a boa. Se só
    a de ontem consegue vir, a menos jogada daqui sai da frente dela.
  - "Não há arquivo" e "o arquivo não se deixou ler" são respostas diferentes (`guarda::ler`): outro programa segura ele, falta permissão, ou ele
    só existe na nuvem. Antes davam no mesmo, e a gravação seguinte apagava uma partida boa. Nada passa por cima do que não se leu nem de outra
    partida (`guarda::livra`, ao gravar e ao trocar de pasta): sai como `partida-anterior` ou, se nem sai, não se grava, e o jogo avisa.
  - A mesma partida, mais adiante, fica no lugar e abre na próxima vez: não se deixou ler em "Continuar", e se seguiu da de ontem. Gravar por cima
    ou tirar ela dali trocaria a última noite pela anterior, sem aviso, só de fechar o jogo ou mudar de janela. Se nem ao gravar ela se lê, e não
    se passou de noite desde a de ontem, também fica, e a peça comprada vai para a de ontem. O título mostra a que ficou no disco, e não a que se
    jogava. Refeita a noite, vale a de agora, e a do disco vira a de ontem. Ao trocar de pasta é igual: o arquivo pode se soltar no meio, e nada
    mais jogado é coberto.
  - Se nenhuma cópia abre, o jogo diz o motivo que o sistema deu, ao abrir e em "Continuar". No Linux esse motivo vem em inglês. Se
    ela se solta com o título aberto, "Novo jogo" mostra ela, em vez de tirar do caminho sem perguntar. Se tiraram o arquivo da pasta com o
    jogo aberto, o botão "Continuar" sai do título. O robô não vê a caixa de aviso: confere pelo contador `sistema::AVISOS`.
  - Quem manda fechar e o disco recusa lê o aviso, e só a segunda ordem fecha sem guardar. Se no meio uma gravação deu certo, a conta recomeça. A
    janela minimizada, ou atrás de outra, é chamada para a frente: sem isso a primeira ordem parecia não fazer nada. Quem decide se ela se
    levanta é o sistema.
  - Com o disco cheio, no Linux, até escrever a frase de erro falha, e `eprintln!` entra em pânico. No jogo aberto não se usa: é `writeln!`, sem
    olhar o resultado.
  - As setas já alcançavam o botão que divide só um pedaço da altura: ficou o teste.

## Fluxos chamados

Nenhum em andamento. Pesquisa, quadro, oficina em três rodadas, interface, lapidar e revisar terminaram entre 24 e 25/12/2026. O número de cada
chamada só servia na conversa que a fez. Os fluxos em `.claude/workflows` são os da skill em 25/12/2026.

## Pendências e defeitos conhecidos

- Pasta do jogo vazia e a única partida, em outra pasta, presa bem na hora de abrir: o título só oferece jogo novo, calado. Fechar e abrir de novo
  traz ela. Começado outro, ela fica inteira na outra pasta e não vem mais. Avisar pede mais uma caixa, que no Linux podia acusar a partida de
  outra pessoa.
- Duas pastas com partidas diferentes, e nenhuma cópia daqui se lê, mas elas trocam de nome: entra a da outra pasta, se for mais nova, e a daqui
  vira `partida-anterior`, calada. O aviso mais simples assustava à toa quando só a de ontem não se lia.
- Na hora de gravar, a de hoje e a de ontem presas as duas, depois de se ter seguido da de ontem: a de hoje, mais adiante, vira
  `partida-anterior`, calada. Recusar a gravação nesse caso deixaria sem gravar nunca quem perdeu a permissão das duas.
- A pesquisa aconselha provar a graça com dez pessoas antes de fazer a arte. Robô mede dificuldade, não graça.
- Ninguém jogou com a mão nem ouviu os sons. Robô e medida não dizem se diverte.
- Com o giro mais rápido (340° por segundo) o facho fica só 0,04 s em cada barco, e a cor ainda se nota: o casco fica tingido por uns 0,6 s
  depois que a luz passa (fotografado em 25/12/2026).
- Na noite 1 a primeira batida é de graça e a folga é zero: a segunda batida, ou um barco que some no escuro, repete a noite. O robô nunca a perdeu;
  gente que ainda não olha para os outros barcos perde.
- O jogo toca a -23 LUFS e os avisos passam de 11 a 22 dB da música (`ouvir.mjs pedra`). Só o raspar no casco fica baixo, 6 dB, e repete a cada 0,4 s.
- Um barco tem uns 60 pixels de comprido numa tela de 1600 por 900. Detalhe menor que um décimo dele não aparece.
- A tempestade sem fim saiu das promessas do desenho e está em "Em aberto". Quem a fizer muda `Partida::abrir`, que recusa noite acima da 24.
- De 1,6 a 1,7 hora de campanha ficam no limite do reembolso da Steam e abaixo dos incrementais parecidos, de 3 a 5 horas. Decidir depois de gente
  de fora jogar: mais uma lua custa pouco, mas só se as três não cansarem.
- As imagens dos cinco arquivos foram olhadas uma por uma em 24/12/2026; quatro que não mostravam o que o texto diz foram trocadas.
