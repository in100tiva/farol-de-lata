// O que se escreve à mão no quadro. Uma seção por `export`; a que falta some da página.
//
// Todo número daqui é procurado no lugar que `de` aponta ("arquivo/lista/nome"), e montar.mjs para se não achar.
// `quem` é a assinatura embaixo da linha: "Nome do site, mês/ano", igual à fonte que está naquele lugar.
// O formato de cada chave, com o teto de palavras, está em CONTRATO.md.

export const quadro = { jogo: 'Copiloto', tema: 'rali' };

export const veredito = {
  titulo: 'Você lê a estrada. *Ele obedece.*',
  decisao: 'Vale fazer, sem volante nenhum.',
  lede: 'Um jogo de rali em que você é o copiloto, e a nota errada vira cerca.',
  foto: 'banco',
  legenda: 'O papel é seu. O volante, não.',
  pergunta: 'Por que mandar vende mais que dirigir?',
  fatos: [
    { n: '9,8%', titulo: 'A prateleira certa existe', t: 'dos jogos de comunicação passam de mil avaliações. Na loja inteira, 3,8%.', quem: 'Índice Inventado, set/2026',
      de: ['mercado/generos/Comunicação', 'mercado/reguas/Régua larga'],
      prova: 'Na régua dura são 3,7%, e só 41 jogos saíram em 2025.', levamos: 'Comunicação é a primeira etiqueta da página na loja.', evitamos: 'Entrar como corrida e ser comparado com quem tem volante.' },
    { n: '310 mil', titulo: 'Dupla pequena vende', t: 'cópias de Torre Muda em um ano, com 2 pessoas na equipe.', quem: 'Boletim Inventado, mai/2026',
      de: ['mercado/mecanicas/Orientar quem não vê', 'mercado/lancamento/Demo'],
      prova: 'A demo tinha uma fase só, de 12 minutos, e ficou quatro meses no ar.', levamos: 'Uma regra que cabe em uma frase: você fala, ele faz.', evitamos: 'Esconder o estrago. Lá, nunca se vê o avião.' },
    { n: '52%', titulo: 'Letra torta traz de volta', t: 'de quem joga Carta Náutica 9 refaz o próprio mapa depois da primeira viagem.', quem: 'Revista de Mentira, nov/2025',
      de: ['mercado/mecanicas/Nota escrita por quem joga'],
      levamos: 'A página de notas é escrita por quem vai ler, a 40 km/h.', evitamos: 'Papel pronto, que tira a culpa e a vontade de tentar de novo.' },
    { n: '0,6%', titulo: 'Corrida não perdoa', t: 'das corridas de arcade acertam na régua dura. Por isso o volante ficou de fora.', quem: 'Boletim Inventado, jan/2026',
      de: ['mercado/generos/Corrida de arcade'],
      prova: 'Foram 214 lançamentos em 2025, e já são 260 em 2026.', levamos: 'Estrada, poeira e pressa, sem pedir que alguém saiba dirigir.', evitamos: 'Brigar em física, pista e licença de carro.' },
  ],
};

export const aposta = {
  titulo: 'Três coisas *só dele*',
  lede: 'Cada uma já deu certo em algum lugar. Juntas, na estrada e com pressa, não achamos em nenhum dos 14 lidos.',
  trio: [
    { foto: 'obedece', titulo: 'Obedece ao pé da letra', licao: 'Disse direita, é direita, com cabra ou sem cabra. O desastre é seu.', t: 'Alô, Base, em que se obedece ao rádio: 5.120 avaliações.',
      de: ['mercado/mecanicas/Obedecer ao pé da letra', 'concorrentes/jogos/Alô, Base'], quem: 'Loja Inventada, dez/2026',
      levamos: 'O silêncio antes do estrago, e o olhar do piloto depois.', evitamos: 'Piloto que se corrige sozinho.' },
    { foto: 'papel', titulo: 'A nota é sua', licao: 'Você anota devagar e lê depressa. Letra ruim é problema de quem escreveu.', t: 'Carta Náutica 9, em que se desenha o mapa: 96% de aprovação.',
      de: ['analogos/jogos/Carta Náutica 9'], quem: 'Loja Inventada, dez/2026',
      levamos: 'Doze símbolos, um dedo cada, sem menu.', evitamos: 'Caderno que se passa a limpo sozinho.' },
    { foto: 'tonho', titulo: 'Piloto com defeito', licao: 'Cada piloto torce a nota de um jeito, e o corpo dele avisa antes.', t: 'Aposta nossa: mania e obediência juntas não aparecem em nenhum vizinho.',
      de: ['mecanicas/diferenciais/Obedece com defeito'],
      levamos: 'Quatro pilotos, quatro jeitos de sentar no banco.', evitamos: 'Defeito que só se descobre perdendo.' },
  ],
  entra: ['Página de notas escrita por você', 'Quatro pilotos teimosos', 'Oficina de 60 segundos', 'Quatro ralis que tampam a estrada'],
  fora: ['Volante na mão do jogador', 'Garagem com peças', 'Carro de marca', 'Partida pela internet'],
  risco: { titulo: 'A piada pode acabar cedo', t: 'Em Alô, Base, 38% param antes da primeira hora: já tinham visto todas as ordens.', de: ['mercado/avisos/A piada pode acabar', 'mercado/avisos/Só olhamos quem venceu'], quem: 'Revista de Mentira, fev/2026',
    prova: 'A equipe consertou com personagens de temperamento diferente, dois meses depois.', levamos: 'Um piloto novo por rali, e teste com 10 pessoas antes do segundo.', evitamos: 'Contar que a mesma cabra faz rir dez vezes.' },
};

export const mercado = {
  titulo: 'A prateleira muda *a chance*',
  lede: 'O mesmo jogo pode entrar como comunicação ou como corrida. Uma acerta três vezes mais que a outra.',
  destaque: { jogo: 'Torre Muda', titulo: 'Papel na mão, na capa', t: 'Os acertos de comunicação mostram um papel na mão de quem joga.', quem: 'Leitura nossa de Torre Muda e Alô, Base',
    levamos: 'Papel rabiscado na capa, no vídeo e no primeiro segundo.', evitamos: 'Capa com carro de lado: diz a coisa errada.' },
  preco: { titulo: 'Preço de lanche', t: 'Vamos de US$ 9,99 (R$ 32,90), a melhor faixa que não promete jogo grande.', de: ['mercado/precos', 'desenho'], quem: 'Índice Inventado, set/2026',
    prova: 'De US$ 10 a 15 acertam 14,2%, quase o mesmo que os 13,4% da nossa faixa.', levamos: 'Rali de 35 minutos por preço de lanche.', evitamos: 'Cobrar como corrida grande.' },
};

export const equipes = {
  titulo: 'Quem fez *com pouca gente*',
  lede: 'Venda dividida por pessoa e por mês de trabalho. Quem cortou mais rendeu mais.',
  nosso: { pessoas: 2, meses: 9, prazo: '9 meses', licao: 'É o nosso teto, e não uma previsão: duas pessoas e nove meses.', levamos: 'Se não couber, sai um rali. Não sai um piloto.' },
  contra: ['A piada pode acabar', 'Etiqueta de corrida atrapalha', 'Só olhamos quem venceu'],
};

export const mecanicas = {
  titulo: 'O que vale *copiar*',
  lede: 'Em ordem de quanto servem a este jogo. As duas últimas pagam bem e ficam de fora.',
};

export const parecidos = {
  titulo: 'Com quem *aprender*',
  lede: 'O que cada um ensina, o que trazemos e o erro que não vamos repetir.',
  grandes: ['Torre Muda', 'Carta Náutica 9', 'Alô, Base', 'Meia-Noite no Posto', 'Compasso Torto', 'Mão de Graxa'],
  outros: { titulo: 'Mais oito *lições*', lede: 'Uma coisa de cada um, e chega.' },
  entrou: {
    'Torre Muda': 'O laço', 'Carta Náutica 9': 'O laço', 'Compasso Torto': 'Regras com número', 'Meia-Noite no Posto': 'Quem dirige', 'Mão de Graxa': 'Uma volta inteira',
    'Curva Cega': 'Quatro ralis', 'Vento Contra': 'Quatro ralis', Faroleiro: 'Noite', 'Último Semáforo': 'Uma volta inteira',
  },
};

export const vizinhos = {
  titulo: 'O canto *está vazio*',
  lede: 'Quem dirige se amontoa de um lado. Mandar, com cara de desenho e estrada na frente, ninguém fez.',
};

export const arte = {
  referencias: [
    { titulo: 'A estrada *assusta*', lede: 'O que olhamos antes de modelar a primeira curva.', grupos: ['estrada'] },
    { titulo: 'Cabine e *gente*', lede: 'Lugar pequeno, coisa usada e mão grande.', grupos: ['cabine', 'gente'] },
  ],
  regras: {
    titulo: 'Regras que viram *número*', lede: 'Cada uma já entra no código com medida.',
    pares: [{ titulo: 'Noite azul, nunca preta', nao: { foto: 'farol_preto', t: 'Fundo preto: a curva some' }, sim: { foto: 'farol_azul', t: 'Fundo azul: o barranco avisa' }, licao: 'A mesma curva nas duas. Só muda a cor do que o farol não alcança.' }],
  },
  cores: { titulo: 'Quatro ralis, quatro *climas*', lede: 'Luz, sombra, neblina, chão e o que o olho procura primeiro.', fotos: { Poeira: 'poeira', Serra: 'serra', Noite: 'noite', 'Fim do mundo': 'fim' } },
  medida: { titulo: 'Tudo medido *no piloto*', lede: 'Sentado, ele tem 128 cm. O resto se compara com ele.', regua: ['Cabra', 'Pneu', 'Cone', 'Volante', 'Alavanca de marcha', 'Capacete', 'Página de notas'] },
};

export const jogo = [
  {
    titulo: 'Leia, cante, *aguente*',
    lede: 'Uma volta inteira leva 6 min 20 s: anotar, cantar, remendar.',
    blocos: [
      { tipo: 'tela', foto: 'banco', legenda: 'O jogo inteiro cabe neste banco.', colunas: 7 },
      { tipo: 'laco', titulo: 'O laço', colunas: 5,
        passos: [{ titulo: 'Anote', t: 'Devagar, a 40 km/h.' }, { titulo: 'Cante', t: 'O mesmo trecho, a 140 km/h.' }, { titulo: 'Aguente', t: 'Mato, cerca ou cabra.' }, { titulo: 'Conserte', t: '60 segundos, 5 peças.' }],
        fecho: 'Nota curta se lê a tempo. Nota completa salva na curva cega.',
        veio: { obra: 'Carta Náutica 9', t: 'Lá se desenha o mapa com calma e se usa com medo.', de: 'analogos/jogos/Carta Náutica 9' } },
    ],
  },
  {
    titulo: 'O defeito vem *sentado*',
    lede: 'Quatro pilotos. O corpo avisa antes da primeira curva.',
    blocos: [
      { tipo: 'cartoes', titulo: 'Quem dirige', colunas: 12,
        itens: [
          { foto: 'tonho', titulo: 'Tonho Pé-de-Chumbo', t: 'Acelera a cada “reta”.', truque: 'Diga a curva antes da reta.', mais: 'Braço duro, queixo na frente. Ouve “reta” até quando você não disse.', veio: { obra: 'Meia-Noite no Posto', t: 'Lá, cada freguês tem uma regra só.', de: 'analogos/jogos/Meia-Noite no Posto' } },
          { foto: 'cida', titulo: 'Dona Cida', t: 'Freia assim que ouve “curva”.', truque: 'Cante mais tarde.', mais: 'Óculos na ponta do nariz. Dirige há quarenta anos e nunca passou da terceira.', veio: null },
          { foto: 'juca', titulo: 'Juca Meio-Ouvido', t: 'Só escuta na segunda vez.', truque: 'Repita a nota curta.', mais: 'A cabeça fica virada para a janela. Na primeira vez ele responde “hein?”.', veio: { obra: 'Torre Muda', t: 'O piloto repete o que entendeu antes de cumprir.', de: 'analogos/jogos/Torre Muda' } },
          { foto: 'gemeos', titulo: 'Gêmeos Pinto', t: 'Um puxa para cada lado.', truque: 'Dê o número, nunca o lado só.', mais: 'Dois capacetes, um volante. Concordam em uma coisa: a culpa é sua.', veio: null },
        ] },
    ],
  },
  {
    titulo: 'O relógio *da partida*',
    lede: 'Cinco trechos fazem um rali de uns 35 minutos.',
    blocos: [
      { tipo: 'ciclo', titulo: 'Uma volta inteira', unidade: 's', colunas: 12,
        partes: [{ nome: 'Levantamento', dura: 90, t: 'Estrada vazia. Você escreve.' }, { nome: 'Largada', dura: 10, t: 'Contagem.' }, { nome: 'Trecho', dura: 220, t: 'Você canta, ele obedece.' }, { nome: 'Oficina', dura: 60, t: 'Remendo com o relógio andando.' }] },
      { tipo: 'minutos', titulo: 'Os primeiros cinco minutos', colunas: 7,
        itens: [{ s: 0, t: 'Você já está no banco do lado, papel na mão.' }, { s: 6, t: 'Primeira curva: o dedo encosta, e ele vira.' }, { s: 20, t: 'Nota tarde. Mato. Ele olha para você.' }, { s: 48, t: 'Lombada: só o papel sabe o que vem.' }, { s: 100, t: 'Chegada. Ele entrega o lápis.' }, { s: 200, t: 'A sua letra, a 140 km/h.' }],
        veio: { obra: 'Alô, Base', t: 'Trocou 9 telas de ajuda por 3 ordens faladas.', de: 'mecanicas/licoes/Ninguém lê ajuda em movimento' } },
      { tipo: 'numeros', titulo: 'Regras com número', colunas: 5,
        linhas: [{ que: 'Hora certa da nota', quanto: '1,5 a 3 s antes', porque: 'Menos que isso ele não vira.' }, { que: 'Símbolos', quanto: '12', porque: 'Cabem em uma mão, sem menu.' }, { que: 'Notas por página', quanto: 'até 8', porque: 'Lê-se em um olhar.' }, { que: 'Folga do desvio', quanto: '0,4 s', porque: 'Erro pequeno vira susto.' }] },
    ],
  },
  {
    titulo: 'Cada rali *tampa a vista*',
    lede: 'A estrada é a mesma ideia. Muda o que não deixa enxergar.',
    blocos: [
      { tipo: 'niveis', titulo: 'Quatro ralis', colunas: 7,
        itens: [{ foto: 'poeira', titulo: 'Poeira', quando: 'no começo', t: 'Dia claro, pista larga.' }, { foto: 'serra', titulo: 'Serra', quando: 'com 2 vitórias', t: 'Neblina e curva sem fim.' }, { foto: 'noite', titulo: 'Noite', quando: 'com 5 vitórias', t: 'Só se vê o que o farol mostra.' }, { foto: 'fim', titulo: 'Fim do mundo', quando: 'com 9 vitórias', t: 'A chuva apaga a tinta das notas.' }] },
      { tipo: 'antes_depois', titulo: 'O vidro também tampa', colunas: 5, antes: { foto: 'vidro_limpo', t: 'Largada: vidro limpo' }, depois: { foto: 'vidro_barro', t: 'Quebrou o limpador: barro' }, licao: 'O limpador é uma das 5 peças que quebram, e 60 segundos não pagam todas.' },
    ],
  },
];

export const vender = {
  titulo: 'Como se vende *uma ordem*',
  lede: 'Uma nota, um silêncio, uma cabra. Cabe em sete segundos.',
  capa: { foto: 'capa', titulo: 'A cerca chega, você lê', t: 'Capa com a mão segurando alguma coisa teve 2,1 vezes mais cliques.', de: ['mercado/lancamento/Capa'], quem: 'Boletim Inventado, jun/2026',
    prova: 'Entre 300 capas, nenhuma das dez melhores mostra só um veículo.', levamos: 'Mão, papel rabiscado e a cerca no vidro.', evitamos: 'Carro de lado, que promete corrida.' },
  licoes: ['Demo', 'Vídeo', 'Idiomas', 'Brasil'],
  nome: { titulo: 'O nome diz o banco', t: 'Copiloto já conta onde você senta. A busca não achou outro jogo com ele.', de: ['concorrentes/nomes/Copiloto'],
    prova: 'Há dois aplicativos de mapa com o mesmo nome.', levamos: 'Uma palavra só, que vira pergunta: copiloto de quem?', evitamos: 'Nome em inglês que lembra jogo de tiro.' },
};

export const fontes = {
  titulo: 'De onde veio *cada coisa*',
  lede: 'Página, data e o que ficou sem resposta.',
};
