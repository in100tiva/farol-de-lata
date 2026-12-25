// O que se escreve à mão no quadro. Uma seção por `export`; a que falta some da página.
//
// Todo número daqui é procurado no lugar que `de` aponta ("arquivo/lista/nome"), e montar.mjs para se não achar.
// `quem` é a assinatura embaixo da linha: "Nome do site, mês/ano", igual à fonte que está naquele lugar. Conta que nós
// fizemos por script assina "Contagem nossa na Steam": a Steam não publicou aquele número.
// O formato de cada chave, com o teto de palavras, está em CONTRATO.md. Número do nosso jogo é o de docs/desenho.md.

export const quadro = { jogo: 'Farol de Lata', tema: 'lata' };

const CONTAMOS = 'Contagem nossa na Steam, feita uma vez, dez/2026';

export const veredito = {
  pergunta: 'Que jogo assim dá certo, e por quê?',
  titulo: 'Luz que se mira, *em noites curtas*',
  decisao: 'Vale testar com dez pessoas, e só depois pagar o resto.',
  lede: 'Incremental: rodada curta, uma melhoria, rodada de novo. Um gesto só, barato de fazer, e cada noite deixa a luz mais forte.',
  foto: 'noite',
  legenda: 'A luz chama; olhar demais acorda. A mariposa segue a mesma luz: se cobrir a lâmpada, apaga três lanternas.',
  mudou: [
    { que: 'Você pediu', t: '“quero um jogo de faroleiro, em que eu controlo a luz do farol pra guiar os barcos no meio da tempestade”' },
    { que: 'Ficou', t: 'Isso, em noites de 1 min 25 s a 5 minutos, com uma compra por manhã, a US$ 6,99.' },
    { que: 'Tempestade', t: 'Chuva desde o primeiro segundo, onda na noite 3, raio na 4, temporal da 9 em diante.' },
    { que: 'Caiu', t: 'A defesa de torre, que nós supusemos.' },
  ],
  leitura: 'Mil avaliações valem perto de US$ 150 mil. Toque no número: conta, fonte e confiança.',
  fatos: [
    { n: '330 mil', titulo: 'Duas pessoas bastam', t: 'cópias de Bills Must Be Paid em 20 dias: duas pessoas, sete meses e o nosso preço, US$ 6,99.', quem: 'How To Market A Game, ago/2026',
      de: ['mercado/equipes/Bills Must Be Paid', 'mercado/lancamento/Preço no Brasil', 'mercado/lancamento/Demo'],
      prova: 'O jogo anterior da dupla, No Pain No Gain, seguiu o mesmo plano e não pegou.', levamos: 'A mesma volta: rodada curta, uma compra, rodada de novo.', evitamos: 'Estrear sem demo: a dele levou as listas de desejos de 528 a 61 mil.' },
    { n: '44 de 628', titulo: 'Neste preço, incremental passa mais', t: 'incrementais de US$ 5 a 7,99 passaram de mil avaliações. Nas defesas de torre, 2 de 228.', quem: CONTAMOS,
      de: ['mercado/lancamento/Etiquetas', 'mercado/lancamento/Preço', 'mercado/mecanicas/Rodada curta, melhoria, rodada de novo', 'desenho'],
      prova: 'Na loja toda, na mesma faixa, foram 131 de 5.919. Não prova causa: mostra a prateleira, e não garante o resultado.', levamos: 'Noites de 1 min 25 s a 5 minutos, e três peças por manhã: leva-se uma.', evitamos: 'Repetir noite antiga só para juntar lanterna.' },
    { n: '3 de 27', titulo: 'Farol no nome não decide', t: 'jogos com farol no nome passaram de mil avaliações; 14 nem chegaram a dez. Não ajuda nem condena, mas vêm mais 23.', quem: CONTAMOS,
      de: ['mercado/avisos/Farol já tem dono', 'concorrentes/nomes/Farol de Lata'],
      prova: 'Contam lighthouse e lightkeeper no título. A conta junta todos os anos e preços: não se compara com as outras desta fila.', levamos: 'Lata e cor na frente. Farol de Lata estava livre nas quatro lojas em 24/12.', evitamos: 'Farol mal-assombrado, que é a capa dos outros.' },
    { n: '2 horas', titulo: 'Contra nós: cabe no reembolso', t: 'é o limite da Steam para devolver o dinheiro, e a nossa campanha dura de 1,6 a 1,7 hora. Pesa contra nós.', quem: 'GameDiscoverCo, fev/2025',
      de: ['mercado/avisos/A campanha cabe no reembolso', 'desenho'],
      prova: 'Entre cerca de 150 estúdios, a mediana de reembolso foi 9,5%; com menos de 2 horas jogadas em média, 12,6%.', levamos: 'Decidir antes do dinheiro o que passa das 2 horas.', evitamos: 'Esticar a campanha com noite repetida.' },
  ],
};

export const aposta = {
  titulo: 'O que *só ele junta*',
  lede: 'Farol que mira já existe, e muito. Estas três juntas, em nenhum dos 27 textos lidos. Fotos de perto, fora da câmera do jogo.',
  trio: [
    { foto: 'cor', titulo: 'Cor só na luz', licao: 'No escuro, todo barco é preto. A luz encosta, e ele é vermelho.', t: 'Spilled!, de barquinho que limpa a água, vendeu 50 mil cópias no primeiro mês.', perto: 'Beacon: Faroleiro, de iPhone, já acende o navio só no facho.',
      de: ['mercado/mecanicas/Apontar e ver a coisa mudar', 'concorrentes/jogos/Beacon: Faroleiro'], quem: 'GamesRadar, mai/2025',
      prova: 'Sozinha, a ideia já não é nossa. Com lata e com perigo que segue a luz, não lemos em nenhum.', levamos: 'Um vídeo de três segundos que se explica sem legenda.', evitamos: 'Mostrar a cor antes da luz: acaba a surpresa.' },
    { foto: 'casco', titulo: 'O mar cobra de volta', licao: 'O erro fica no mapa nas noites seguintes. E a moeda é a luz da parede: gastou, o mar perto escurece.', t: 'Barco perdido vira pedra, e pagar a peça escurece o mar. Nas 26 páginas do itch.io que lemos, nenhuma das duas existe.', perto: 'Brightwatch Bay já tem recife que muda de lugar.',
      de: ['mecanicas/diferenciais/O naufrágio vira pedra', 'mecanicas/diferenciais/Pagar escurece o mar', 'desenho'], quem: 'Leitura nossa; itch.io, dez/2026',
      levamos: 'Casco aceso serve de boia por 10 segundos: até o erro ajuda.', evitamos: 'Mar igual toda noite, que se joga de cabeça.' },
    { foto: 'asas', titulo: 'Olhar demais acorda', licao: 'Duas luzes iguais não são barco: barco tem três. Parar a luz para ter certeza já é chamar.', t: 'No, I’m not a Human, de desconfiar de quem bate na porta, tem 29.235 avaliações, 93% positivas.', perto: 'Em Last Light Maintenance, a luz às vezes revela você. Em Brennan’s Light, há luz falsa no mar.',
      de: ['mercado/mecanicas/Decidir se quem chega é de confiança', 'concorrentes/jogos/Last Light Maintenance', "concorrentes/jogos/Brennan's Light", 'mecanicas/diferenciais/A cor separa o falso', 'desenho'], quem: 'Steam, dez/2026',
      prova: 'Nosso: o mesmo segundo de luz parada dá corda no barco e acorda a mariposa.', levamos: 'Uma pista que nunca mente: três luzes no barco, duas na mariposa.', evitamos: 'Bicho que imita barco até debaixo da luz.' },
  ],
  entra: ['Um gesto só: mover a luz e parar', 'Noites de 1 min 25 s a 5 minutos', 'Novidade em cada noite, até a 7', 'Três peças de manhã, leva-se uma', 'Noite perdida também paga'],
  fora: ['Combate, vida e óleo para abastecer', 'Segunda tecla', 'Faroleiro andando, rádio e história escrita', 'Partida em rede e segundo farol', 'Peça que gira o facho sozinha'],
  risco: { titulo: 'Só robô jogou até hoje', t: 'Dez pessoas jogam três noites, uns 8 minutos por pessoa. Se menos de seis pedirem mais uma, o jogo para aqui.', de: ['mercado/avisos/Girar o facho pode cansar', 'desenho'],
    prova: 'Girar a luz pode cansar: The King is Watching ficou repetitivo no modo sem fim de 2024 e foi refeito.', levamos: 'O teste vem antes da arte final e do dinheiro. Falta marcar o dia.', evitamos: 'Seguir porque o robô chegou ao fim: ele mede dificuldade, não graça.' },
};

export const mercado = {
  titulo: 'A US$ 7, *incremental*',
  lede: 'No geral, incremental e defesa empatam. De US$ 5 a 7,99, não: passaram 44 de 628 incrementais e 2 de 228 defesas.',
  meio: 'Metade dos incrementais tem 7 avaliações ou menos.',
  destaque: { jogo: 'Bills Must Be Paid', titulo: 'Este cobra o nosso preço', t: 'Bills Must Be Paid, de quebrar cofrinho, custa US$ 6,99: 16.103 avaliações, 96% positivas.', de: ['mercado/mecanicas/Rodada curta, melhoria, rodada de novo', 'mercado/lancamento/Preço no Brasil'], quem: 'Steam, dez/2026',
    levamos: 'Uma conta por manhã: a peça nova, que se paga em lanternas.', evitamos: 'Conta que só fecha repetindo noite antiga.' },
  preco: { titulo: 'Sete dólares, e não três', t: 'Vamos de US$ 6,99 (R$ 19,99). Nodebuster vendeu muito a US$ 2,99, mas é exceção: dos 2.532 abaixo de US$ 5, passaram 37.', de: ['mercado/lancamento/Preço', 'desenho'], quem: CONTAMOS,
    prova: 'Tower Wizard e Digseum também passaram de 8 mil avaliações a US$ 2,99. Jogo maior custa mais e vende mais: a faixa mostra a prateleira, e não a causa.', levamos: 'Estreia com 20% de desconto.', evitamos: 'Preço de brinde, que some na prateleira.' },
};

export const equipes = {
  titulo: 'Pequeno *também vende*',
  lede: 'Quase sempre uma ou duas pessoas. Quem não vendeu não aparece.',
  sem: ['CRACK'],
  nosso: { pessoas: 2, meses: 9, prazo: '9 meses', licao: 'É teto, e não previsão: até duas pessoas, por nove meses. Passou disso, a conta não fecha.', levamos: 'Se apertar, saem o barco-espelho e a lancha. Lua, nunca: a campanha já é curta.', conta: 'Ainda não vendeu nada; para pagar US$ 100 mil, precisa de 25 mil cópias' },
  conta: { titulo: 'Quanto custa e quanto volta',
    linhas: [{ que: 'Mil avaliações', quanto: 'perto de US$ 150 mil', porque: 'A régua deste quadro, em dinheiro.' }, { que: 'Obra de US$ 100 mil', quanto: '25 mil cópias', porque: 'Sobram uns US$ 4 por cópia.' }, { que: '30 mil listas de desejos', quanto: '3.300 cópias, uns US$ 13 mil', porque: 'Só na primeira semana.' }],
    licao: 'Conta nossa com números de fora, sem descontar promoção nem preço regional. Troque os US$ 100 mil pelo custo real da obra.', quem: 'Leitura nossa; How To Market A Game, jan/2026; GameDiscoverCo, set/2026',
    de: ['desenho', 'mercado/reguas/Zukowski 2025', 'mercado/avisos/Poucos pagam o custo', 'mercado/avisos/Lista de desejos vale metade'] },
  contra: ['Girar o facho pode cansar', 'A campanha cabe no reembolso', 'Poucos pagam o custo', 'A loja transbordou'],
};

export const mecanicas = {
  titulo: '*Oito entram* inteiras',
  lede: 'Duas só temperam, e duas ficam de fora. Todas já venderam; a ordem é quanto servem a um jogo de apontar a luz.',
};

export const parecidos = {
  titulo: 'Já deu *certo*',
  lede: 'De cada um, uma regra que trazemos e um erro que não vamos repetir.',
  grandes: ['Alan Wake', 'Mini Motorways', 'DREDGE', 'Nodebuster', "No, I'm not a Human", 'Papers, Please'],
  outros: { titulo: 'Uma coisa *de cada*', lede: 'Dos outros dezoito, treze entraram: a lição, o jogo e o que virou no nosso.' },
  entrou: {
    Nodebuster: 'O laço', 'Mini Motorways': 'Quem aparece', "No, I'm not a Human": 'Quem aparece', 'Papers, Please': 'Vinte e quatro noites', DREDGE: 'Quem aparece', 'Alan Wake': 'O laço',
    'Missile Command: Recharged': 'Quem aparece', '911 Operator': 'Quem aparece', "Five Nights at Freddy's 2": 'Regras com número', Ballionaire: 'Seis peças, três níveis', 'Darkest Dungeon': 'Seis peças, três níveis', 'Mini Metro': 'Vinte e quatro noites', '20 Minutes Till Dawn': 'Os primeiros quatro minutos', 'Wall World': 'Seis peças, três níveis',
    'SUNLESS SEA': 'O laço', 'Dome Keeper': 'Regras com número', 'Flight Control HD': 'Regras com número', 'Amnesia: The Bunker': 'Regras com número', Thronefall: 'Seis peças, três níveis',
  },
};

export const vizinhos = {
  titulo: 'Ninguém fala *em lata*',
  lede: 'Farol sobra. Nos 27 textos que lemos, nenhum diz lata; as imagens não abrimos. Outros 30, de iPhone, com farol e navio, só contamos.',
  destaques: ["Brennan's Light", "Lighthouse's Vigil", 'EPIBDA', 'Brightwatch Bay'],
  nossa: { em: '2027-04', t: 'a nossa demo' },
  plano: "Se Brennan's Light chegar antes, jogamos a demo dele em janeiro, e a nossa abre pelo que ele não tem: lata, e cor só na luz.",
  fora: 'Ficaram sem ficha outras páginas de farol do itch.io: lemos 26.',
};

export const arte = {
  referencias: [
    { titulo: 'O mar é *laca preta*', lede: 'Nada de água azul. Preto, polido, riscado de branco: a onda só aparece quando a luz encosta.', grupos: ['mar'] },
    { titulo: 'O detalhe *é tinta*', lede: 'Janela, rebite e nome são tinta na chapa. Volume, só casco, cabine, mastro, chaminé e chave.', grupos: ['lata'] },
    { titulo: 'A luz *faz o quadro*', lede: 'Uma fonte só, forte e quente. O resto da cena é o que ela encosta.', grupos: ['luz'] },
  ],
  regras: {
    titulo: 'Regra boa *tem medida*', lede: 'A medida vem embaixo do nome, e é ela que entra no código. Quem desenha não precisa adivinhar.',
    medidas: { 'Cor só no facho': 'fora da luz, 6% da cor', 'Preto aparece pelo brilho': 'aspereza de 0,05 a 0,25', 'Mar penteado': 'um sulco a cada 4 a 8 px', 'Detalhe é impresso': '4 a 6 cores por barco', 'Casco curto e gordo': 'três vezes mais comprido que largo', 'Facho com miolo': '14° de miolo, 2° de beirada' },
    pares: [{ titulo: 'De cima se joga', nao: { foto: 'baixa', t: 'De baixo é bonito, mas tudo se mistura' }, sim: { foto: 'alta', t: 'De cima, o mar inteiro à vista' }, licao: 'O mesmo segundo da mesma noite. Só de cima se vê a folga entre o cargueiro e a pedra. A câmera baixa fica para a capa.' }],
  },
  cores: { titulo: 'Três luas e *uma manhã*', lede: 'A lâmpada é a mesma do começo ao fim. O que muda é o mar em volta dela.', fotos: { 'Mar manso': 'manso', Temporal: 'temporal', 'Relâmpago': 'raio', Nevoeiro: 'nevoeiro', Bancada: 'bancada', Amanhecer: 'amanhece' } },
  medida: { titulo: 'Mariposa *ganha do barco*', lede: 'Tudo aqui tem o tamanho de um brinquedo de verdade. Só a mariposa é bicho, e chega a 30 cm.', regua: ['Lancha de lata', 'Mariposa-imperador', 'Ex-voto', 'Cargueiro'] },
};

export const jogo = [
  {
    titulo: 'Ache, chame, *desconfie*',
    lede: 'O mouse é a luz, e mais nada. Passar acha o barco; parar dá corda nele.',
    blocos: [
      { tipo: 'tela', foto: 'tela', detalhe: 'tela-perto', legenda: 'Noite 5, na câmera do jogo. Ampliados, um barco na luz e a mariposa chegando.', colunas: 7 },
      { tipo: 'laco', titulo: 'O laço', colunas: 5,
        passos: [{ titulo: 'Ache', t: 'No escuro, um barco são três luzinhas.' }, { titulo: 'Chame', t: 'Luz parada dá corda na chave dele.' }, { titulo: 'Desconfie', t: 'Duas luzes iguais são uma mariposa.' }, { titulo: 'Largue', t: 'Ele lembra da luz por 8 segundos.' }, { titulo: 'Gaste', t: 'Barco no cais vira lanterna, e lanterna compra peça.' }],
        fecho: 'Quem você larga esquece. Perdeu mais de um em cada oito barcos, a noite se repete.',
        veio: { obra: 'Nodebuster', t: 'Lá, o cursor age sozinho onde passa. Aqui, passar acha e parar chama.', de: 'analogos/jogos/Nodebuster' } },
      { tipo: 'numeros', titulo: 'Regras com número', colunas: 12,
        linhas: [{ que: 'Cor na luz', quanto: '0,1 segundo', porque: 'Encostou, acendeu.' }, { que: 'Luz parada, para dar corda', quanto: '1 segundo', porque: 'Passar correndo acha, mas não chama.' }, { que: 'Memória do barco', quanto: '8 segundos', porque: 'Dá para largar um e buscar outro.' }, { que: 'Sino, antes da batida', quanto: '3 segundos', porque: 'Chama a luz de volta.' }, { que: 'Onda grande', quanto: '3 segundos de aviso', porque: 'Se o vidro estiver virado para ela, a lâmpada apaga.' }, { que: 'Manivela, sem lâmpada', quanto: '4 segundos', porque: 'É mexer o mouse no escuro.' }] },
    ],
  },
  {
    titulo: 'Quem *a luz acorda*',
    lede: 'Cada um pede um jeito de apontar. As fotos são de perto, fora da câmera do jogo.',
    blocos: [
      { tipo: 'cartoes', titulo: 'Quem aparece', colunas: 12,
        itens: [
          { foto: 'pesca', titulo: 'Barco de pesca', t: 'Segue a luz e esquece depressa.', truque: 'Dê corda, saia e volte antes de 8 segundos.', mais: 'Janela, nome e rebite são pintados na chapa. A chave do casco gira enquanto a luz está nele e vai parando depois que ela sai.', veio: { obra: 'Mini Motorways', t: 'Lá, cada prédio abre um relógio, e cada carro que chega faz ele voltar um pouco.', de: 'analogos/jogos/Mini Motorways' } },
          { foto: 'mariposa', titulo: 'Mariposa', t: 'Duas luzes iguais; barco tem três. Voa para a lâmpada.', truque: 'Tire a luz antes que abra as asas.', mais: 'Com daltonismo também se lê: contam as luzes, e a asa tem forma de asa. Se já abriu, vire o facho 60° e segure 4 segundos; se cobriu a lâmpada, 3 lanternas se apagam.', veio: { obra: "No, I'm not a Human", t: 'Lá, quem pede ajuda pode não ser gente, e a pista está no corpo dele.', de: "analogos/jogos/No, I'm not a Human" } },
          { foto: 'cargueiro', titulo: 'Cargueiro', t: 'Três vezes maior. Leva 3 segundos para virar.', truque: 'Acenda cedo, com a curva já pensada.', mais: 'Vale 3 lanternas. O sino dele toca 6 segundos antes da batida, o dobro do aviso dos outros.', veio: { obra: 'Missile Command: Recharged', t: 'Lá, acerta quem clica no caminho do míssil, e não no míssil.', de: 'analogos/jogos/Missile Command: Recharged' } },
          { foto: 'espelho', titulo: 'Barco-espelho', t: 'Sem pintura. Rebate o facho para trás da pedra.', truque: 'Mire nele para iluminar outro.', mais: 'Chega na noite 6, junto com a sombra: pedra grande passa a esconder o que está atrás dela, e só o casco polido leva a luz até lá.', veio: null },
          { foto: 'lancha', titulo: 'Lancha do correio', t: 'Vermelha e branca. Corre o dobro e lembra metade.', truque: 'Volte nela duas vezes.', mais: 'Chega na noite 7. Quem só olha para ela perde os lentos; quem esquece dela perde a carta.', veio: { obra: '911 Operator', t: 'Lá, atender um chamado é deixar outro na fila.', de: 'analogos/jogos/911 Operator' } },
          { foto: 'boia', titulo: 'Casco encalhado', t: 'O barco que você perdeu, virado em pedra.', truque: 'Aceso, serve de boia por 10 segundos.', mais: 'Fica tombado e enferrujado onde bateu e volta nas noites seguintes. Cabem 6 no mar; passou disso, o mais velho se desfaz.', veio: null },
        ] },
      { tipo: 'antes_depois', titulo: 'Um segundo de luz', colunas: 8, antes: { foto: 'vulto', t: 'Fora do facho: três luzinhas, e só' }, depois: { foto: 'aceso', t: 'Dentro do facho: vermelho, e vindo' }, licao: 'O mesmo barco, na câmera do jogo e ampliado, dois segundos depois. A cor vem na hora; a corda pede um segundo de luz parada.' },
      // Foto posta à mão: duas do jogo em 1280x1600, cortadas no ffmpeg, reduzidas a 440x514 e postas lado a lado.
      // barco:    --noite 5 --semente 12 --acha mariposa --dist 10 --x -13.9 --z 10 --tomba 34 --giro 195   crop=597:700:342:440
      // mariposa: --noite 5 --semente 7 --acha mariposa --dist 15 --x 9.8 --z -26.8 --tomba 40 --giro 12    crop=597:700:324:440
      // Por cima, a deuteranopia de Machado (2009), em luz linear:
      // colorchannelmixer=rr=.367322:rg=.860646:rb=-.227968:gr=.280085:gg=.672501:gb=.047413:br=-.01182:bg=.04294:bb=.968881
      { tipo: 'tela', foto: 'daltonismo', legenda: 'Com daltonismo também se lê: três luzes no barco, duas na mariposa.', colunas: 4 },
    ],
  },
  {
    titulo: 'A noite *tem relógio*',
    lede: 'A primeira dura 1 min 25 s. Depois vem manhã sem pressa, uma compra e a noite seguinte.',
    blocos: [
      { tipo: 'ciclo', titulo: 'Os primeiros quatro minutos', unidade: 's', colunas: 12,
        partes: [{ nome: 'Noite 1', dura: 85, t: 'Quatro barcos e nenhuma ameaça.', cor: '#22344a' }, { nome: 'Manhã', dura: 40, t: 'Um quadrinho por barco salvo, e a bancada.', cor: '#ffd7a6' }, { nome: 'Noite 2', dura: 130, t: 'Oito barcos e a primeira mariposa.', cor: '#22344a' }],
        veio: { obra: '20 Minutes Till Dawn', t: 'Lá, também se aguenta no escuro até o relógio zerar.', de: 'analogos/jogos/20 Minutes Till Dawn' } },
      { tipo: 'minutos', titulo: 'O que se aprende sem ler', colunas: 12,
        itens: [{ s: 0, t: 'Chuva na lata, apito ao longe, luz na mão.' }, { s: 5, t: 'O facho passa por um barquinho: é vermelho.' }, { s: 8, t: 'Luz parada: a chave gira, e ele vem.' }, { s: 20, t: 'Chegam mais dois. Um vai ficar no escuro.' }, { s: 30, t: 'O primeiro encosta no cais, e a lanterna dele sobe.' }, { s: 85, t: 'Amanhece: quatro quadrinhos e três peças para escolher.' }, { s: 135, t: 'Noite 2: duas luzes iguais abrem. São asas.' }] },
      { tipo: 'cartoes', titulo: 'Seis peças, três níveis', colunas: 12, truque_e: 'O preço',
        itens: [
          { titulo: 'Lente', t: 'O facho abre de 14° para 18°.', truque: 'custa 6, 15 e 30 lanternas', mais: 'A luz fica mais larga e pega dois barcos juntos. Dá para ver na hora, até em foto.', veio: null },
          { titulo: 'Rolamento', t: 'A luz gira duas vezes mais depressa.', truque: 'custa 6, 15 e 30 lanternas', mais: 'De 160° para 340° por segundo. É a peça de quem chega sempre tarde.', veio: null },
          { titulo: 'Pavio', t: 'O barco vem com 0,6 s de luz parada, e não 1.', truque: 'custa 8, 20 e 40 lanternas', mais: 'Chama mais depressa, e acorda a mariposa mais depressa também: é a única peça que cobra duas vezes.', veio: null },
          { titulo: 'Vidro', t: 'Aguenta 1, 2 ou 3 ondas por noite.', truque: 'custa 7, 17 e 35 lanternas', mais: 'A onda bate, e a lâmpada continua acesa. Sem ele, são 4 segundos de manivela no escuro.', veio: null },
          { titulo: 'Boia', t: 'Deixa 1, 2 ou 3 pedras acesas.', truque: 'custa 9, 22 e 45 lanternas', mais: 'Pedra acesa a noite toda é um aviso a menos para dar com a luz.', veio: null },
          { titulo: 'Bote', t: 'Salva a gente de 1, 2 ou 3 naufrágios.', truque: 'custa 10, 25 e 50 lanternas', mais: 'O barco se perde e vira pedra, mas a noite conta a gente como salva.', veio: null },
        ] },
    ],
  },
  {
    titulo: 'Três luas, *outro mar*',
    lede: 'Oito noites por lua. Cada uma muda o vento, a memória do barco e o alcance da luz.',
    blocos: [
      { tipo: 'niveis', titulo: 'Vinte e quatro noites', colunas: 12,
        itens: [{ foto: 'manso', titulo: 'Mar manso', quando: 'noites 1 a 8', t: 'Uma coisa nova por noite; a fila está embaixo.' }, { foto: 'temporal', titulo: 'Temporal', quando: 'noites 9 a 16', t: 'O vento empurra mais, e o barco esquece mais cedo.' }, { foto: 'nevoeiro', titulo: 'Nevoeiro', quando: 'noites 17 a 24', t: 'A luz encurta, e o barco aparece em cima da hora.' }] },
      { tipo: 'ciclo', titulo: 'A primeira lua, noite a noite', unidade: 's', colunas: 12,
        partes: [['1', 85, 'o gesto'], ['2', 130, 'mariposa'], ['3', 155, 'onda'], ['4', 190, 'raio'], ['5', 200, 'cargueiro'], ['6', 215, 'espelho e sombra'], ['7', 240, 'lancha'], ['8', 270, 'tudo junto']].map(([n, dura, t]) => ({ nome: `Noite ${n}`, dura, t })) },
      // Foto posta à mão: a tela da manhã só sai pelo robô do jogo (--robo <pasta> --cenas noites --so bancada --tam 1600x900).
      { tipo: 'tela', foto: 'bancada', legenda: 'A manhã: três peças, e leva-se uma.', colunas: 4 },
      { tipo: 'numeros', titulo: 'O que aperta de lua em lua', colunas: 8,
        linhas: [{ que: 'Memória do barco', quanto: '8, 7 e 5,5 s', porque: 'Menos tempo para cuidar de dois ao mesmo tempo.' }, { que: 'Vento, por segundo', quanto: '14°, 24° e 16°', porque: 'O pior é no temporal; no nevoeiro ele amansa.' }, { que: 'Alcance da luz', quanto: '30, 30 e 23', porque: 'Em unidades do jogo; um barco mede 3.' }, { que: 'Barcos na última noite', quanto: '28, 38 e 42', porque: 'Metade a mais, da primeira para a terceira lua.' }, { que: 'Falta decidir', quanto: 'só 18 compras', porque: 'E são 23 manhãs. Um quarto nível nas seis peças dá 24.' }, { que: 'Depois do fim', quanto: 'ainda não existe', porque: 'Ideia: tempestade sem fim, mais um barco por minuto.' }] },
    ],
  },
];

export const vender = {
  titulo: 'Três segundos *bastam*',
  lede: 'Mar preto, facho, barco que acende em cor. O vídeo explica o jogo antes de qualquer palavra.',
  capa: { foto: 'capa', titulo: 'A capa leva o dinheiro', t: 'Gnomes gastou US$ 700 no jogo inteiro, e US$ 600 foram para a capa.', de: ['mercado/lancamento/Capa'], quem: 'How To Market A Game, ago/2025',
    prova: 'Faturou US$ 367.484 brutos em quatro meses.', levamos: 'Barco de lata grande, na frente; o facho cruza o quadro; o farol, cortado na beira.', evitamos: 'Farol listrado como dono da capa: as três vizinhas já têm o delas.' },
  vizinhas: ["Brennan's Light", 'Lighthold: Keep the light', 'Static Dread: The Lighthouse'],
  video: { titulo: 'Os três segundos, no jogo', quadros: [{ foto: 'vulto', t: 'No escuro, três luzinhas.' }, { foto: 'aceso', t: 'A luz encosta: é vermelho.' }, { foto: 'chega', t: 'E ele vem para o cais.' }] },
  calendario: { titulo: 'Quando sai', marcos: [{ quando: 'dia a marcar', t: 'Dez pessoas jogam. Se menos de seis pedirem mais, para aqui.', solto: true }, { quando: 'abr/2027', t: 'Demo no ar, com a primeira lua' }, { quando: 'jun/2027', t: 'Next Fest, já com público' }, { quando: '8 mil listas', t: 'Marca a data: o calendário da Steam dá 300 a 3.000 por dia.', solto: true }, { quando: '30 mil listas', t: 'Lança. Primeira semana: uns US$ 13 mil, contra obra de US$ 100 mil. Resto, não sabemos.', solto: true }],
    licao: 'A primeira semana não paga a obra. O resto viria de meses de venda, com promoção, e esse número nós não temos.', quem: 'Leitura nossa; GameDev Reports, dez/2026; How To Market A Game, jun/2026', de: ['mercado/lancamento/Demo', 'mercado/lancamento/Next Fest', 'mercado/lancamento/Calendário', 'mercado/avisos/Lista de desejos vale metade', 'desenho'] },
  licoes: ['Demo', 'Vídeo curto', 'Idiomas'],
  nome: { titulo: 'Dois nomes, um por língua', t: 'Farol de Lata no Brasil; lá fora, a proposta é Tin Sea. Os dois livres em quatro lojas. Falta checar marca registrada.', de: ['concorrentes/nomes/Farol de Lata', 'concorrentes/nomes/Mar de Lata', 'concorrentes/nomes/Faroleiro', 'mercado/lancamento/Brasil'],
    prova: 'Português do Brasil é a língua de 4,42% da Steam: quem compra lá fora não lê lata nem farol. Tin Lighthouse também está livre, mas cai na prateleira de lighthouse.', levamos: 'Lata diz que é brinquedo; farol diz o que você faz.', evitamos: 'Contar que está livre de marca registrada: isso não conferimos.' },
};

export const fontes = {
  titulo: 'Cada número *tem dono*',
  lede: 'Página, data e, quando a conta é nossa, a conta. No fim, o que ficou sem resposta.',
};
