// O contrato, em um lugar só: validar.mjs confere por aqui e escreve o CONTRATO.md daqui.
// Chave com "?" no fim pode faltar (ou ser null). O número de `texto` é o teto de palavras. A nota de cada
// linha é o que a pessoa lê no contrato e também na mensagem de erro, por isso ela diz o que escrever ali.

export const texto = (max, nota = '', mais) => ({ tipo: 'texto', max, nota, ...mais });
const numero = (min, max, nota = '') => ({ tipo: 'numero', min, max, nota });
const inteiro = (min, max, nota = '') => ({ tipo: 'numero', inteiro: true, min, max, nota });
const dia = (nota) => ({ tipo: 'dia', nota });
const endereco = (nota) => ({ tipo: 'endereco', nota });
const cor = (nota = '') => ({ tipo: 'cor', nota });
const um = (opcoes, nota) => ({ tipo: 'um', opcoes, nota });
const sim = (nota) => ({ tipo: 'sim', nota });
const caminho = (nota = '') => ({ tipo: 'caminho', nota });
export const lista = (min, max, item, nota = '') => ({ tipo: 'lista', min, max, item, nota });
export const ficha = (campos, nota = '') => ({ tipo: 'ficha', campos, nota });
const porNome = (item, nota) => ({ tipo: 'porNome', item, nota }); // objeto em que as chaves são nomes livres
const variantes = (casos, nota) => ({ tipo: 'variantes', casos, nota }); // ficha que muda conforme a chave `tipo`

/** O cartão de cada ficha dos dados: a primeira linha e até quatro blocos [título, campo...]. Somado, tem até 90 palavras. */
export const TETO_DO_CARTAO = 90;
export const CARTAO = {
  mercado: {
    generos: ['leitura', ['Levamos', 'levamos'], ['Evitamos', 'evitamos']],
    mecanicas: ['o_que_e', ['Prova', 'prova', 'evidencia'], ['Levamos', 'levamos'], ['Evitamos', 'evitamos']],
    lancamento: ['linha', ['Prova', 'dado'], ['Levamos', 'levamos']],
    avisos: ['linha', ['Prova', 'dado'], ['O que fazemos', 'o_que_fazemos']],
  },
  mecanicas: {
    licoes: ['regra_para_nos', ['Prova', 'evidencia'], ['Em número', 'numero_sugerido']],
    diferenciais: ['ideia', ['Por que é novo', 'por_que_e_novo'], ['Custo', 'custo'], ['Risco', 'risco']],
  },
  analogos: { jogos: ['como_funciona', ['Levamos', 'o_que_levamos'], ['Evitamos', 'o_que_evitar']] },
  concorrentes: { jogos: ['pitch', ['Faz bem', 'faz_bem'], ['Deixa aberto', 'deixa_aberto']], mapa: ['leitura', ['O nosso canto', 'vazio']] },
  arte: {
    principios: ['regra', ['Por quê', 'porque'], ['Em número', 'numero'], ['Não fazer', 'nao_fazer']],
    paletas: ['clima'],
    objetos: ['vira', ['Detalhe', 'detalhe']],
    materiais: ['uso', ['Desgaste', 'desgaste']],
    camera: ['resumo', ['Movimento', 'movimento'], ['Não fazer', 'nao_fazer']],
    referencias: ['licao', ['No nosso jogo', 'no_nosso_jogo'], ['Não copiar', 'nao_copiar']],
  },
};

export const FONTE = ficha({
  quem: texto(6, 'Quem publicou, com o nome que a pessoa conhece. O mesmo site leva sempre o mesmo nome.'),
  'titulo?': texto(24, 'Título da página.'),
  url: endereco('Endereço completo da página lida, e não o da entrada do site.'),
  data: dia('Data da página. Se ela não tem data, o dia em que você leu.'),
  'diz?': texto(35, 'O que a página diz, com o número. É por aqui que o cético confere.'),
});
const fontes = lista(1, 8, FONTE);
const confianca = um(['alta', 'media', 'baixa'], 'alta: número lido na origem. media: fonte boa, com conta ou interpretação no meio. baixa: estimativa, contagem nossa ou uma fonte fraca só.');
const comum = { 'exemplo?': texto(30, 'Só existe nos dados inventados da pasta exemplo, e põe um aviso na página. Em pesquisa de verdade, não escreva.'), lido_em: dia('Dia em que a pesquisa deste arquivo fechou.') };
const lacunas = { 'lacunas?': lista(0, 8, texto(24), 'O que você procurou e não conseguiu confirmar. Vai para a seção Fontes: esconder isso é pior que não saber.') };
const levamos = texto(18, 'O que o nosso jogo faz com isso. Concreto: um gesto, uma regra, um lugar.');
const evitamos = texto(18, 'O erro que não vamos repetir.');
const JOGO = texto(12, 'Nome do jogo, igual em todos os arquivos.');
const ID = inteiro(1, 1e9, 'Número do jogo na Steam (appid), se ele tiver.');
const contagem = { avaliacoes: inteiro(0, 1e8, 'Total de avaliações na loja. O mesmo jogo tem de ter o mesmo total em todo arquivo (tolerância de 3%).'), 'pct_positivas?': numero(0, 100, 'Porcentagem positiva.') };

export const DADOS = {
  mercado: ficha({
    ...comum,
    veredito: texto(90, 'Vale fazer? Com que recorte, a que preço, com que risco? Se do jeito que a ideia chegou ela não se paga, diga isso e diga que recorte se paga.'),
    reguas: lista(1, 2, ficha({
      nome: texto(3, 'Nome curto, que vai em cima da coluna. Ex.: "Régua larga".'),
      'quem_e?': texto(8, 'Quem fez a conta, se o nome da coluna não disser. Ex.: "do site How To Market A Game".'),
      conta: texto(45, 'Que jogos entram na conta, de que período, e o que vale como acerto.'),
      'media?': numero(0, 100, 'A mesma taxa para todos os jogos dessa régua, em %. Vira a linha tracejada do gráfico.'),
      fontes,
    }), 'Cada jeito de medir a chance de dar certo. Taxas de réguas diferentes nunca se comparam.'),
    generos: lista(4, 14, ficha({
      nome: texto(4, 'Nome curto do gênero, como na barra do gráfico. Ex.: "Corrida de arcade".'),
      taxas: lista(1, 2, { tipo: 'numero', min: 0, max: 100, nulo: true }, 'De cada 100 lançados, quantos acertam: uma taxa por régua, na ordem de `reguas`. null onde a régua não mediu.'),
      'estimada?': sim('true quando a taxa é contagem nossa ou estimativa. A barra sai riscada.'),
      'por_ano?': texto(16, 'Quantos jogos saem por ano. Ex.: "221 em 2025, 251 até set/2026".'),
      'receita?': texto(6, 'Quanto rende um jogo comum do gênero. Ex.: "US$ 150 a 400 mil". Se ninguém publica receita, a mediana de avaliações: "mediana: 7 avaliações". Sem moeda em nenhum gênero, a coluna se chama "Avaliações do jogo mediano".'),
      'preco?': texto(16, 'Preço comum de quem acerta.'),
      'equipe?': texto(16, 'Tamanho comum da equipe e tempo de obra.'),
      leitura: texto(32, 'O que os vencedores têm em comum. É a primeira linha do cartão.'),
      'nosso?': sim('true nas prateleiras em que o nosso jogo entra. No máximo 3.'),
      levamos, evitamos, confianca, fontes,
    }), 'O gênero do jogo, os vizinhos que disputam o mesmo jogador e os que mais pagam hoje. Peça de 8 a 12.'),
    'precos?': ficha({
      mede: texto(12, 'O que a altura da coluna mede. Ex.: "% com mil avaliações, por preço em US$".'),
      series: lista(1, 2, texto(3), 'Nome de cada série. Ex.: ["aconchegante", "colônia"].'),
      faixas: lista(3, 6, ficha({
        faixa: texto(4, 'Ex.: "10 a 15".'),
        valores: lista(1, 2, { tipo: 'medida', nota: 'Número, ou "<5" quando a fonte só dá o teto.' }, 'Um valor por série.'),
        'nossa?': sim('true na faixa em que vamos vender. Só uma.'),
      })),
      confianca, fontes,
    }, 'Chance de acerto por faixa de preço. Sem isso, o gráfico não aparece.'),
    mecanicas: lista(5, 16, ficha({
      nome: texto(8, 'A mecânica, sem enfeite. Ex.: "O jogador orienta quem não vê".'),
      titulo: texto(4, 'Manchete que afirma o que ela ensina. Ex.: "Falar já é jogar".'),
      o_que_e: texto(28, 'Para quem nunca jogou entender.'),
      por_que_paga: texto(18, 'Por que rende para equipe pequena. Vai na mesa.'),
      prova: texto(18, 'O número mais forte, com o nome do jogo. Vai na mesa.'),
      'evidencia?': texto(38, 'O resto da prova: outros jogos, outros números, prazo.'),
      exemplos: lista(2, 6, ficha({ jogo: JOGO, 'appid?': ID, ...contagem, url: endereco('Página de onde saiu a contagem.'), lido_em: dia('Dia da leitura.') })),
      'imagem?': endereco('Captura de um dos exemplos, com a mecânica acontecendo.'),
      custo: um(['baixo', 'medio', 'alto'], 'Quanto custa fazer, para uma equipe pequena.'),
      encaixe: inteiro(0, 10, 'Quanto serve a ESTE jogo. De 9 a 10 vem primeiro; 8, depois; 7 é só tempero; abaixo disso fica de fora.'),
      motivo_encaixe: texto(30, 'Por que essa nota. No tempero, vai na mesa: curto.'),
      levamos, evitamos, confianca, fontes,
    }), 'Mecânicas com prova de que vendem agora. Peça de 10 a 12, com pelo menos duas que ficam de fora.'),
    equipes: lista(0, 9, ficha({
      jogo: JOGO,
      faz: texto(7, 'O que o jogo é. Ex.: "laço curto de melhoria".'),
      'pessoas?': inteiro(1, 200), 'meses?': numero(1, 120, 'Meses de trabalho até o lançamento.'),
      'prazo?': texto(5, 'Como a fonte disse o prazo, quando ele não é redondo. Ex.: "4 meses e pouco".'),
      'copias?': inteiro(1, 1e9, 'Cópias vendidas. Com `pessoas` e `meses`, a equipe entra na conta por pessoa e mês.'),
      'em?': texto(5, 'Em quanto tempo vendeu. Ex.: "em 20 dias".'),
      'receita_usd?': inteiro(1, 1e10, 'Faturamento bruto em dólar. Serve sozinho, para quem não diz o tamanho da equipe.'),
      'estimada?': sim('true quando a venda é estimativa de fora.'),
      'imagem?': endereco('Captura do jogo.'),
      confianca, fontes,
    }), 'Equipes pequenas com venda de verdade: quem fez, em quanto tempo e quanto vendeu. O quadro faz a conta por pessoa e mês.'),
    lancamento: lista(3, 16, ficha({
      tema: texto(4, 'O assunto, usado para escolher a lição em textos.mjs. Ex.: "Demo", "Capa", "Brasil".'),
      titulo: texto(5, 'Manchete que afirma. Ex.: "Demo meses antes".'),
      linha: texto(24, 'A lição em uma linha, com número. Vai na mesa.'),
      dado: texto(45, 'A prova inteira: jogo, número, período.'),
      levamos, confianca, fontes,
    }), 'Capa, vídeo curto, demo, festival, preço, idiomas, Brasil.'),
    avisos: lista(3, 14, ficha({
      risco: texto(6, 'Manchete do risco. Ex.: "Copiar ficou rápido".'),
      linha: texto(24, 'O risco em uma linha, com número. Vai na mesa.'),
      dado: texto(45, 'O que já derrubou jogos parecidos, com dado.'),
      o_que_fazemos: levamos, confianca, fontes,
    }), 'O que pesa contra. Inclua o que joga contra a própria ideia.'),
    ...lacunas,
  }),

  mecanicas: ficha({
    ...comum,
    licoes: lista(5, 30, ficha({
      tema: texto(10, 'O problema de projeto. Ex.: "Repetir a mesma ordem cansa".'),
      evidencia: texto(60, 'Quem passou por isso, o que fez e o que aconteceu, com data.'),
      regra_para_nos: texto(35, 'A regra que isso vira no nosso jogo, em frase com verbo.'),
      'numero_sugerido?': texto(40, 'O número que dá para pôr no código, e de onde ele saiu.'),
      confianca, fontes,
    }), 'Lições de quem já resolveu os verbos deste jogo.'),
    progressao: lista(3, 14, ficha({
      passo: texto(6, 'Nome do passo.'), quando: texto(8, 'Em que momento da partida ou da campanha.'),
      o_que_muda: texto(28, 'O que o jogador passa a poder, ou a sofrer.'), 'numero?': texto(24, 'Custo, prazo ou quantidade.'),
    }), 'A economia ou a progressão, passo a passo. É matéria-prima do docs/desenho.md.'),
    'ameacas?': lista(0, 12, ficha({ nome: texto(4), faz: texto(18, 'O que ela faz.'), pede: texto(18, 'A resposta diferente que ela pede do jogador.') }), 'Inimigos, obstáculos ou quebra-cabeças.'),
    diferenciais: lista(3, 6, ficha({
      titulo: texto(5, 'Manchete que afirma. Ex.: "A nota é sua".'), ideia: texto(28, 'O que nenhum concorrente tem.'), por_que_e_novo: texto(50, 'Onde você procurou e não achou.'),
      custo: texto(24, 'Quanto dá para fazer.'), risco: texto(45, 'Como pode dar errado.'), fontes,
    })),
    primeiros_5_minutos: lista(6, 16, ficha({
      segundo: inteiro(0, 300, 'Segundo da partida em que a batida começa.'),
      o_que_acontece: texto(35), o_que_ensina: texto(18, 'O que o jogador aprende sem ninguém explicar.'),
    })),
    ...lacunas,
  }),

  analogos: ficha({
    ...comum,
    jogos: lista(6, 26, ficha({
      nome: JOGO, grupo: texto(4, 'De cinco a seis grupos, cada um em volta de um verbo ou sentimento.'), 'appid?': ID,
      loja: endereco('Página da loja.'), lancamento: dia('Data de lançamento.'), 'preco?': texto(4, 'Ex.: "R$ 29,00".'), ...contagem,
      'capa?': endereco('Capa larga da loja (header_image).'),
      'imagens?': lista(0, 3, endereco(), 'Capturas em tamanho cheio. A primeira mostra a mecânica acontecendo.'),
      licao: texto(4, 'Manchete do que ele ensina. Ex.: "Convite chama".'),
      mecanica: texto(8, 'Nome da mecânica. Uma só por jogo.'),
      como_funciona: texto(45, 'Como ela funciona lá.'),
      o_que_levamos: texto(14, 'Vai na mesa. Ex.: "Doce no posto chama, e cada um decide se vai".'),
      o_que_evitar: texto(10, 'Vai na mesa. Vem de crítica negativa de verdade. Ex.: "Travar no cenário".'),
      confianca, fontes,
    }), 'Os jogos com que este aprende. Peça de 20 a 24.'),
    'padroes?': lista(0, 6, ficha({ padrao: texto(16, 'O que se repete.'), jogos: lista(3, 24, JOGO) }), 'O que aparece em três ou mais deles.'),
    ...lacunas,
  }),

  concorrentes: ficha({
    ...comum,
    jogos: lista(5, 40, ficha({
      nome: JOGO, 'appid?': ID, desenvolvedora: texto(8),
      'data?': dia('Lançamento, ou o que a loja promete: "2027" e "2027-03" servem. Falta quando não há data.'),
      situacao: um(['lançado', 'acesso antecipado', 'em breve', 'cancelado'], 'Como está hoje.'),
      'demo?': sim('true quando tem demo grátis.'), 'demo_em?': dia('Mês em que ele promete a demo: "2027-01". Entra na fita dos lançamentos.'), 'preco?': texto(4, 'Preço cheio. Ex.: "R$ 19,99".'),
      'avaliacoes?': inteiro(0, 1e8, 'Total de avaliações na loja; 0 quando ainda não há nenhuma. Falta se a loja não publica a conta, como no itch.io.'), 'pct_positivas?': contagem['pct_positivas?'],
      pitch: texto(26, 'O jogo em uma frase.'), visual: texto(12, 'A cara dele.'),
      'imagem?': endereco('Capa larga da loja, conferida.'),
      faz_bem: texto(30), deixa_aberto: texto(30, 'O espaço que ele deixa para nós.'),
      'perto?': texto(24, 'O que ele já faz igual a nós e o que sobra. Vai na mesa se ele for um dos mais parecidos. Ex.: "Já faz: ... Sobra: ..."'),
      sobreposicao: inteiro(0, 10, 'Quanto disputa conosco.'),
      confianca, fontes,
    }), 'Quem disputa o mesmo lugar. Peça pelo menos 12.'),
    mapa: ficha({
      eixo_x: lista(2, 2, texto(4), 'Os dois lados do eixo deitado, da esquerda para a direita. Fale de como se joga.'),
      eixo_y: lista(2, 2, texto(4), 'De baixo para cima. Fale de como parece.'),
      pontos: lista(4, 40, ficha({ nome: JOGO, x: numero(-1, 1), y: numero(-1, 1) }), 'Jogo sem ponto aqui aparece ao lado do mapa, como não avaliado.'),
      nosso: ficha({ x: numero(-1, 1), y: numero(-1, 1) }),
      leitura: texto(60, 'O que o mapa mostra, e como as posições foram dadas (jogando, pelo texto da loja, pelas capturas).'),
      vazio: texto(35, 'Por que o nosso canto está vazio: oportunidade, ou ninguém quer? Diga o que sustenta a resposta.'),
    }),
    nomes: lista(1, 8, ficha({
      titulo: texto(6, 'O nome provisório e as alternativas.'), 'em_ingles?': texto(6), livre: sim('true quando a busca não achou outro jogo com ele.'),
      conflito: texto(32, 'O que a busca achou, onde e em que dia.'),
    })),
    lacuna: texto(60, 'O lugar que ninguém ocupa hoje.'),
    ...lacunas,
  }),

  arte: ficha({
    ...comum,
    frase: texto(30, 'O que faz uma foto deste jogo ser reconhecida sem o nome.'),
    principios: lista(4, 24, ficha({
      titulo: texto(5, 'Manchete da regra. Ex.: "Sombra nunca é preta".'),
      regra: texto(22, 'A regra, em frase com verbo. Vai na mesa.'),
      porque: texto(40, 'Por que funciona, e quem provou.'),
      numero: texto(28, 'A regra em número: tamanho, ângulo, contraste, temperatura.'),
      nao_fazer: texto(14, 'O erro que ela evita. Vai na mesa.'),
      confianca, fontes,
    }), 'Regras que viram número no código.'),
    paletas: lista(3, 6, ficha({
      momento: texto(4, 'A hora ou o lugar. Ex.: "Fim de tarde".'),
      luz: cor(), sombra: cor('Nunca #000000.'), neblina: cor(), chao: cor(), destaque: cor('O que o olho procura primeiro.'),
      clima: texto(14, 'Uma linha. Vai na mesa.'), confianca, fontes,
    })),
    personagem: ficha({
      nome: texto(4, 'Quem dá a medida do mundo: gente, bicho, carro, nave.'),
      altura_cm: numero(0.1, 1e6), largura_cm: numero(0.1, 1e6), 'cabecas?': numero(1, 12, 'Altura do corpo contada em cabeças, se for gente.'),
      silhueta: texto(18, 'As duas ou três massas que se leem de longe, em preto.'), proporcao: texto(28, 'O que exageramos e quanto.'),
      confianca, fontes,
    }, 'É a referência de escala: os objetos são medidos nele.'),
    objetos: lista(4, 40, ficha({
      nome: texto(4), vira: texto(6, 'Para que serve no jogo.'), altura_cm: numero(0.1, 1e6), largura_cm: numero(0.1, 1e6),
      'detalhe?': texto(32), confianca, fontes,
    }), 'Coisas do mundo com o tamanho real delas.'),
    materiais: lista(3, 16, ficha({
      nome: texto(4), uso: texto(9, 'Onde aparece.'), cor_de: cor(), cor_ate: cor(),
      rugosidade: lista(2, 2, numero(0, 1), 'Do mais liso ao mais áspero.'), metal: numero(0, 1), desgaste: texto(20, 'O que conta que ele foi usado.'),
      confianca, fontes,
    })),
    camera: ficha({
      resumo: texto(24), abertura_graus: numero(5, 120, 'Abertura vertical da lente.'),
      posicoes: lista(1, 4, ficha({
        nome: texto(3), distancia_cm: numero(0, 1e7, 'Até o assunto. 0 é primeira pessoa.'), inclinacao_graus: numero(-90, 90, 'Quanto ela olha para baixo. 90 é de cima.'), uso: texto(14, 'O que se faz nessa câmera.'),
      })),
      'movimento?': lista(0, 5, texto(28)), 'nao_fazer?': texto(16), confianca, fontes,
    }),
    referencias: lista(6, 28, ficha({
      titulo: texto(5, 'Manchete da lição. Ex.: "Livro aberto é tenda".'), licao: texto(14, 'O que se aprende olhando. Vai na mesa.'),
      no_nosso_jogo: texto(16), nao_copiar: texto(14), obra: texto(10, 'De onde é a imagem.'),
      grupo: texto(3, 'Assunto do painel. Ex.: "mundo", "gente", "luz". De dois a três grupos no total.'),
      'imagem?': endereco('Foto da loja da Steam ou da Wikimedia Commons, conferida.'), pagina: endereco('Página da obra.'), credito: texto(12),
      'foco?': { tipo: 'foco', nota: 'Onde está o assunto na imagem, para o recorte não comer. Ex.: "50% 20%". Com "46% 42% 1.4x" ele ainda aproxima e tira faixa preta, letreiro ou botão da beira. "inteira" não corta nada: serve à foto em pé em que o assunto vai de uma ponta à outra.' },
    }), 'Peça de 20 a 28.'),
    ...lacunas,
  }),
};

export const FOTOS = lista(0, 60, ficha({
  nome: texto(1, 'Nome do arquivo, sem acento nem espaço. É como textos.mjs chama a foto.'),
  vai_mostrar: texto(24, 'O que se vê nela. Fica escrito no esboço enquanto a foto não existe, e depois é a descrição para quem ouve a página.'),
  plano: um(['aberto', 'medio', 'detalhe', 'retrato', 'tela'], 'O enquadramento, que escolhe o desenho do esboço. aberto: cenário. medio: cena. detalhe: coisa, bicho ou máquina de perto. retrato: gente. tela: o jogo com a interface.'),
  tam: lista(2, 2, inteiro(64, 3840), 'Largura e altura em pontos.'),
  'opcoes?': texto(40, 'As opções do modo foto do jogo, como na linha de comando. Ex.: "--hora 9 --acha heroi --dist 6 --tomba 20". Sem elas, a foto é posta à mão em fotos/<nome>.jpg.'),
  'foco?': { tipo: 'foco', nota: 'Onde está o assunto, se o recorte comer: "50% 20%".' },
  'recorte?': lista(4, 4, inteiro(0, 3840), 'Um pedaço do quadro: esquerda, alto, largura e altura, em pontos de `tam`. Serve para ampliar sem mexer na câmera.'),
  'selo?': texto(4, 'Etiqueta no canto da foto que não é o que o jogador vê. Ex.: "de perto".'),
  'falta?': texto(4, 'O que falta no jogo para a foto existir. Ex.: "Falta o modelo". Fica escrito no esboço, também no pequeno.'),
}));

// ---------------------------------------------------------------- textos.mjs: o que se escreve à mão

const destaque = { destaque: true }; // aceita *asteriscos*
const manchete = texto(5, 'Título de duas a cinco palavras que afirma algo. *Entre asteriscos* sai na cor do nosso jogo.', destaque);
const lede = texto(24, 'Uma linha embaixo do título: a resposta, não a apresentação.');
const foto = texto(1, 'Nome de uma receita de fotos.json.');
const de = lista(1, 6, caminho('Onde estão os números: "mercado/mecanicas/Falar já é jogar" ou "desenho".'), 'Obrigatório quando a linha tem número: cada número tem de estar lá, igual.');
const quem = texto(24, 'Assinatura: "Nome do site, mês/ano", como na fonte. Duas se separam com ponto e vírgula. Se a conta é nossa, comece por "Contagem nossa" ou "Leitura nossa": "Contagem nossa na Steam, dez/2026".');
export const licao = {
  titulo: texto(6, 'Manchete que afirma.'), t: texto(26, 'A linha que vai na mesa.'), 'quem?': quem, 'de?': de,
  'licao?': texto(24, 'Primeira linha do cartão, quando não é a mesma da mesa.'),
  'prova?': texto(34), 'levamos?': levamos, 'evitamos?': evitamos,
};
const veio = ficha({ obra: texto(8), t: texto(20, 'O que lemos lá.'), de: caminho() }, 'De onde veio a ideia. null quando é nossa: o cartão diz isso.');
const colunas = { 'colunas?': inteiro(3, 12, 'Quantas das 12 colunas do painel o bloco ocupa. Blocos seguidos que somam 12 ficam lado a lado.') };
const comTitulo = { titulo: texto(7), ...colunas };

const BLOCOS = {
  tela: { foto, 'detalhe?': texto(1, 'Foto que entra no canto desta: um pedaço do mesmo quadro, ampliado.'), legenda: texto(20), ...colunas },
  laco: { ...comTitulo, passos: lista(3, 5, ficha({ titulo: texto(4, 'Um verbo.'), t: texto(10) })), 'fecho?': texto(26, 'A tensão que faz dar mais uma volta.'), 'veio?': veio },
  cartoes: {
    'titulo?': texto(7), ...colunas,
    'feitio?': um(['em_pe', 'deitado', 'grande'], 'Foto em cima, foto ao lado, ou o primeiro grande e até 8 em volta. Sem isso, em_pe se todos couberem em uma fileira, e deitado se não.'),
    'truque_e?': texto(3, 'Nome do truque no cartão. O normal é "Como lidar".'),
    'na_mesa?': inteiro(2, 12, 'Quantos ficam na mesa. O resto abre em uma lista, por um botão.'),
    itens: lista(2, 40, ficha({
      'foto?': foto, titulo: texto(4), t: texto(16), 'truque?': texto(12, 'O que o jogador faz com isso.'), 'mais?': texto(40, 'Só no cartão.'), 'veio?': veio,
    })),
  },
  ciclo: { ...comTitulo, unidade: um(['s', 'min', 'h'], ''), partes: lista(2, 8, ficha({ nome: texto(3), dura: numero(1, 1e4), t: texto(12), 'cor?': cor('Sem ela, a luz da paleta de mesmo nome em arte.json.') })), 'veio?': veio },
  minutos: { ...comTitulo, itens: lista(4, 7, ficha({ s: inteiro(0, 600, 'Segundo, conferido no desenho ou em mecanicas.primeiros_5_minutos.'), t: texto(14) })), 'veio?': veio },
  numeros: { ...comTitulo, linhas: lista(3, 9, ficha({ que: texto(6), quanto: texto(6), porque: texto(14) })) },
  niveis: { ...comTitulo, itens: lista(3, 6, ficha({ titulo: texto(4), quando: texto(6), t: texto(14), 'foto?': foto })) },
  antes_depois: { ...comTitulo, antes: ficha({ foto, t: texto(8) }), depois: ficha({ foto, t: texto(8) }), licao: texto(26, 'O que mudou e o que isso custa ou rende.') },
};

export const TEXTOS = ficha({
  quadro: ficha({
    jogo: texto(6, 'Nome provisório do jogo.'), tema: texto(1, 'Pasta dentro de temas/.'),
  }),
  'veredito?': ficha({
    pergunta: texto(16, 'A pergunta que o quadro responde. Vai no alto, ao lado do nome do jogo.'),
    titulo: texto(8, 'A resposta, e não o slogan. *Entre asteriscos* sai na cor do nosso jogo.', destaque), decisao: texto(12, 'Vale fazer? Ex.: "Vale fazer, se couber em um ano."'),
    lede, foto, 'legenda?': texto(24, 'A primeira frase sai grande, como slogan. O resto diz o que se vê na foto e, se couber, como se perde.'),
    'mudou?': lista(2, 4, ficha({ que: texto(3, 'Ex.: "Você pediu", "Ficou", "Caiu".'), t: texto(26) }), 'O pedido, com as palavras de quem pediu; como ele ficou; e o que caiu, dizendo se era pedido ou suposição nossa. Embaixo da decisão.'),
    'leitura?': texto(20, 'Em cima dos números: quanto vale o acerto, em dinheiro, e o que o número abre.'),
    fatos: lista(3, 4, ficha({ n: texto(3, 'O número grande. Ex.: "17,3%".'), ...licao })),
  }),
  'aposta?': ficha({
    titulo: manchete, lede,
    trio: lista(3, 3, ficha({ foto, 'perto?': texto(18, 'Quem chegou perto disto, e até onde foi. Vai na mesa: quem procura e acha sozinho deixa de acreditar no resto.'), ...licao }), 'As três coisas que só o nosso jogo junta. `t` é a prova; `licao`, a ideia.'),
    entra: lista(3, 6, texto(9)), fora: lista(3, 6, texto(9), 'O que cortamos de propósito.'), risco: ficha(licao, 'O maior risco, sem suavizar.'),
  }),
  'mercado?': ficha({
    titulo: manchete, lede, 'meio?': texto(14, 'A última coluna em uma frase. Ex.: "Metade das fazendas tem 19 avaliações ou menos."'),
    'destaque?': ficha({ jogo: texto(12, 'Jogo de analogos.json, de concorrentes.json ou de mercado.equipes que dá a foto. Escolha um que prove o título, no preço dele.'), ...licao }), 'preco?': ficha(licao, 'O que decidimos cobrar, e por quê. Aparece embaixo do gráfico de preço.'),
  }),
  'equipes?': ficha({
    titulo: manchete, lede,
    'nosso?': ficha({ pessoas: inteiro(1, 200), meses: numero(1, 120), prazo: texto(4), licao: texto(24), levamos, 'conta?': texto(14, 'O que a nossa obra precisa vender para se pagar, dizendo que ainda não vendeu.') }, 'O nosso teto, na mesma régua dos outros.'),
    'sem?': lista(1, 4, JOGO, 'Quem de mercado.equipes fica fora da mesa: venda estimada, ou jogo de um tipo que recusamos.'),
    'conta?': ficha({ titulo: texto(6), linhas: lista(2, 3, ficha({ que: texto(8), quanto: texto(6), porque: texto(14) })), licao: texto(24), 'quem?': quem, 'de?': de }, 'Quanto custa, quanto tem de vender e quanto volta, em dinheiro.'),
    'contra?': lista(2, 4, texto(6), 'Quais `risco` de mercado.avisos vão para a mesa.'),
  }),
  'mecanicas?': ficha({ titulo: manchete, lede }),
  'parecidos?': ficha({
    titulo: manchete, lede, grandes: lista(4, 6, JOGO, 'Os que ganham foto grande. Os dois primeiros são os maiores.'),
    'outros?': ficha({ titulo: manchete, lede }), 'entrou?': porNome(texto(7), 'Nome do jogo: título da peça de "Nosso jogo" em que a lição entrou.'),
  }),
  'vizinhos?': ficha({
    titulo: manchete, lede, 'destaques?': lista(3, 5, JOGO, 'Os mais parecidos. Sem isso, os de maior sobreposição.'),
    'capas?': lista(0, 10, JOGO, 'Quem ganha capa no mapa. Sem isso, os destaques que couberem.'), 'curtos?': porNome(texto(4), 'Nome do jogo: nome curto, quando o inteiro não cabe no mapa.'),
    'fora?': texto(24, 'Quem foi lido e ficou sem ficha. Vai embaixo de "Fora do mapa".'),
    'nossa?': ficha({ em: dia('O mês da nossa demo ou do nosso jogo, igual a um marco de vender.calendario: "2027-04".'), t: texto(4, 'Ex.: "a nossa demo".') }, 'Onde nós entramos na fita dos lançamentos.'),
    'plano?': texto(28, 'O que fazemos se o mais parecido chegar antes. Fecha o painel.'),
  }),
  'arte?': ficha({
    'referencias?': lista(1, 3, ficha({ titulo: manchete, lede, grupos: lista(1, 3, texto(3), 'Quais `grupo` de arte.referencias entram neste painel, na ordem. Um painel fica bom com 3 a 12 imagens.') })),
    'regras?': ficha({ titulo: manchete, lede, 'medidas?': porNome(texto(8), 'Título da regra: a medida dela em poucas palavras, que vai na mesa embaixo do nome.'), 'pares?': lista(1, 2, ficha({ titulo: texto(6), nao: ficha({ foto, t: texto(8) }), sim: ficha({ foto, t: texto(8) }), licao: texto(26) }), 'Certo e errado, com foto nossa.') }),
    'cores?': ficha({ titulo: manchete, lede, 'fotos?': porNome(foto, 'Momento da paleta: foto do nosso jogo nessa hora.') }),
    'medida?': ficha({ titulo: manchete, lede, regua: lista(3, 9, texto(4), 'Quais objetos vão para a régua. Escolha tamanhos que se comparem.') }),
  }),
  'jogo?': lista(1, 4, ficha({ titulo: manchete, lede, blocos: lista(1, 6, variantes(BLOCOS, 'Um dos tipos de bloco.')) }), 'Os painéis de "Nosso jogo". Todo número daqui é conferido em docs/desenho.md.'),
  'vender?': ficha({
    titulo: manchete, lede, capa: ficha({ foto, ...licao }, 'O nosso rascunho de capa e a lição que ele segue.'),
    'vizinhas?': lista(3, 3, JOGO, 'Três capas de concorrentes.json, para ver a nossa na prateleira, do mesmo tamanho.'),
    'video?': ficha({ titulo: texto(6), quadros: lista(3, 4, ficha({ foto, t: texto(6) })) }, 'O vídeo curto em três ou quatro quadros, na câmera do jogo: quem promete vídeo mostra um.'),
    'calendario?': ficha({ titulo: texto(6), marcos: lista(3, 5, ficha({ quando: texto(4), t: texto(16), 'solto?': sim('true quando não tem data: depende do marco de antes.') })), licao: texto(24), 'quem?': quem, 'de?': de }, 'Quando a demo, o festival e o jogo saem.'),
    licoes: lista(3, 5, texto(4), 'Quais `tema` de mercado.lancamento vão para a mesa.'), 'nome?': ficha(licao, 'Por que este nome.'),
  }),
  'fontes?': ficha({ titulo: manchete, lede }),
});
