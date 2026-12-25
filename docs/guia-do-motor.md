# Guia do motor

`motor` desenha o mundo em 3D, `tela` pinta interface e figuras por cima e `vitrine` fotografa sem abrir janela. As malhas vêm da Forja (`docs/guia-da-forja.md`). 1 u é a altura de um personagem, y sobe, e a câmera padrão olha de +z para a origem.

## 1. Comece pela foto
```
cargo run -q -p vitrine --example mundos -- aberto --hora 17.8    um mundo, na hora pedida
cargo run -q -p vitrine --example mundos -- todos                 os catorze, em cerca de um minuto
cargo run --release -q -p vitrine --example mundos -- medir       as tabelas da seção 9
cargo run -q -p tela --example ver_tela                           formas, panos e letras da interface
```
O terminal diz onde a foto ficou. Rode o mundo mais parecido com o seu jogo, olhe a foto, copie a função de mesmo nome de `crates/vitrine/examples/mundos.rs` e só então mude.

| Função | Serve para | Na foto |
|---|---|---|
| `maquete` | construção, gestão, tabuleiro | casa, riacho e mata vistos do alto, com foco de miniatura; a neblina fecha a volta |
| `aberto`, `deserto`, `neve` | terceira pessoa | personagem de costas na trilha e castelo no morro; ruína nas dunas à tarde; cabana num vale com flocos |
| `masmorra` | interior, exploração, terror | salão de pedra aceso só por tochas, porta de luz fria no fundo |
| `mar`, `tempestade` | navegação, ilha | veleiro diante da praia com palmeiras; o mesmo barco em onda de 3 u, de noite, na chuva |
| `de_lado` | plataforma | blocos de terra quase sem perspectiva, morros em camadas atrás, folhas borradas na frente |
| `de_cima` | ação com multidão | 300 bonecos em volta de uma praça, com anel e faíscas no meio |
| `primeira_pessoa` | tiro, passeio | muralha encostada no olho, tocha na mão, vale ao fundo |
| `figuras` | jogo 2D | cenário plano com casa, árvores e bonecos fotografados da Forja |
| `farol`, `lanterna`, `palco` | luz que guia, terror, cor que a luz devolve, espetáculo | farol varrendo um mar quase cinza, com um barco vivo dentro da luz; a masmorra apagada e alguém de lanterna na mão; holofote no palco e alguém no escuro, atrás do biombo |

## 2. O que vai para o motor
Uma vez por fase vão as malhas, o chão e o mato:
```rust
let mut r = Reserva::default();
let m = fazer(&mut r, hora);
mt.malhas(r);
mt.terreno(&m.terreno);
mt.plantar(m.tipos, &m.plantas);
```
A cada quadro vai uma `Cena`, montada do zero: `mt.desenhar(&cena, &vista, |gpu, enc, v| tela.pintar(gpu, enc, v))`. A função do fim pinta a interface no mesmo quadro. O laço com janela já está pronto em `crates/jogo/src/janela.rs` e `jogo.rs`.

| Campo da `Cena` | O que é | De fábrica |
|---|---|---|
| `t`, `dt` | segundos desde o começo e desde o quadro anterior; onda, nuvem e vento andam por `t` | 0, 1/60 |
| `camera`, `clima` | de onde se vê e com que luz (seções 3 e 4) | |
| `centro`, `piso` | meio do que importa agora, em x e z, e a altura do chão ali | origem, 0 |
| `area` | lado do quadrado com sombra do sol; as lâmpadas alcançam uma vez e meia isso | 64 |
| `corpos`, `ossos` | malhas postas no mundo e as matrizes de quem tem esqueleto | |
| `lampadas`, `marcas`, `particulas` | seção 7 | |
| `fachos` | luz em cone, com sombra: seção Fachos | |
| `vento`, `vento_forca` | para onde sopra e quanto balança mato e folha | (0,8, 0,6), 1 |
| `empurra` | quem abre caminho no mato: x, z, raio e força; os 16 primeiros | |
| `vazia` | só os corpos, sem chão, mato nem céu | não |

`Corpo::novo(malha, lugar)` basta para quase tudo. Os outros campos: `tinta` multiplica a cor; `aceso` liga o que a Forja marcou com `brilhar`; `opacidade` abaixo de 1 vira pontilhado, para prévia e para sumir (luz no ar é `Facho`); `erguido` esconde o que passa de uma altura (obra subindo); `realce` clareia quem está sob o mouse; `viva` guarda a cor do corpo onde `cor_no_escuro` a tira; `sombra: false` é para chama e objeto na mão; `muda: true`, para o que troca de forma inteira de um quadro para o outro.

1. Ponha os corpos sempre na mesma ordem. O motor acha o lugar anterior de cada um pela vez dele na lista; par trocado deixa rastro.
2. O que passa 45 quadros parado tem a sombra guardada e ela deixa de custar. Não mexa em cenário à toa: do vento cuida o motor.
3. Modelo novo com o jogo rodando: `Pronta::de(&malha)` em outro fio e `mt.acrescentar(pronta)` neste, como em `crates/jogo/src/atores.rs`.
4. Corte de câmera pede `mt.cortar()`. Janela que mudou pede `mt.tamanho(w, h, escala)`; `escala` é a fração da resolução em que o mundo é desenhado: 0,58 leve, 0,72 normal, 1 em placa dedicada.
5. Clique no mundo é `camera.raio(uv, aspecto)`; nome em cima de alguém, `camera.na_tela(ponto, aspecto)`.

## 3. Os oito mundos
**Maquete.** Alvo, distância, giro, inclinação e lente. O centro fica na origem, e a neblina de `FLORESTA` fecha o mundo entre 20 e 43 u dela.
```rust
let mut cena = Cena::nova(Camera::em_volta(vec3(0.3, 0.7, -0.8), 25.0, 28.0, 34.0, 30.0), FLORESTA.em(hora));
```
**Aberto.** `centro` e `piso` seguem o personagem a cada quadro, e com eles a sombra, as lâmpadas e a neblina. O chão de 512 u sobe em serras na beira, onde o horizonte some. Deserto e neve usam a mesma `viajante`, com outro clima e outras camadas.
```rust
let camera = Camera { longe: 600.0, ..Camera::nova(pe + vec3(0.9, 1.9, 4.6), pe + vec3(0.75, 1.25, -3.0), 52.0) };
let mut cena = Cena { centro: aqui, piso: pe.y, area: 128.0, ..Cena::nova(camera, clima) };
```
**Masmorra.** `Terreno::default()`, que não tem chão, e `MASMORRA`, que não tem sol. Laje, parede e coluna são corpos repetidos, com `tinta` sorteada para não parecer carimbo. Um par de tochas atrás da câmera acende a frente da cena; a luz fria do fundo chama para a porta.
```rust
cena.corpos.push(Corpo { aceso: 1.0, sombra: false, ..Corpo::novo(tocha, em(fogo, -90.0 * lado, 1.0)) });
cena.lampadas.push(luz(fogo + vec3(-0.25 * lado, 0.35, 0.0), 4.2, 8.0));
```
**Mar.** Uma linha faz o alto-mar. Ilha é um terreno que desce abaixo de `agua_y`; a espuma nasce sozinha na praia. O barco pergunta ao mar onde está (`onda` dá altura e inclinação): no jogo, no instante `c.t`; na foto, que avança `t` por 48 quadros, no do último.
```rust
let terreno = Terreno { agua_y: 0.0, ..Default::default() }.com_mar();
let (h, n) = onda(c.clima.onda, c.t + (QUADROS - 1) as f32 * c.dt, p);
Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(giro.to_radians()), vec3(p.x, h, p.y))
```
**De lado.** Lente de 10 graus a 62 u: quase não há perspectiva. O jogo corre em z = 0, com morros em z = -14, -34 e -62 e folhas em z = 26, que `desfoque: 0.8` borra. Esta câmera só vê o horizonte, então a cor do céu é a da `neblina`, e é ela que separa as camadas.
```rust
let clima = Clima { neblina: vec3(0.52, 1.02, 1.75), neblina_dist: 0.0, neblina_de: 8.0, neblina_ate: 110.0, neblina_alt: 200.0, neblina_max: 0.80, ..CAMPO.em(hora) };
let mut cena = Cena::nova(Camera { longe: 400.0, ..Camera::nova(vec3(0.6, 5.0, 62.0), vec3(0.6, 4.3, 0.0), 10.0) }, clima);
```
**De cima.** Trezentos bonecos de uma malha só, cada um com a sua pose e a sua `tinta`. Sem horizonte à vista, névoa só lavaria a cor.
```rust
let camera = Camera::nova(vec3(0.0, 24.5, 13.5), vec3(0.0, 0.0, 0.4), 40.0);
let mut cena = Cena::nova(camera, Clima { neblina_dist: 0.0, ..CAMPO.em(hora) });
```
**Primeira pessoa.** `perto: 0.05` deixa encostar na parede, e `area: 40.0` dá sombra mais nítida. O que está na mão é um corpo preso aos eixos da câmera.
```rust
let camera = Camera { perto: 0.05, longe: 500.0, ..Camera::nova(olho, olho + vec3(0.18, -0.06, -1.0), 68.0) };
let [direita, cima, frente] = camera.eixos(1.0).map(Vec3::normalize);
let mao = olho + direita * 0.24 - cima * 0.24 + frente * 0.42;
```
**Figuras.** Cada pose de cada ângulo vira uma foto de fundo transparente, tirada uma vez; depois só a `Tela` desenha. `estudio(tam)` enquadra `tam` u a partir do chão: com a mesma câmera, os passos de um movimento saem do mesmo tamanho. Cada foto leva uns 15 ms e ocupa 350 KB na placa: faça poucas por quadro, com a barra de abertura andando. Cabem umas 2400.
```rust
let mut c = estudio(1.7);
gente.por(&mut c, em(Vec3::ZERO, giro, 1.0), &andando(k as f32 / 4.0), Vec3::ONE);
let px = mt.figura(&c, CELULA);
t.guardar_figura(&mt.gpu, &format!("anda_{lado}_{k}"), CELULA, CELULA, &px);
```

## 4. Clima
Prontos por hora, com `.em(h)`: `FLORESTA` (mata fechada), `CAMPO` (céu aberto), `DESERTO` e `NEVE`. Fixos: `MASMORRA`, `TEMPESTADE`, `Clima::estudio()` e as peças dos dias, `BASE`, `AURORA`, `NOITE_ALTA`, `ABERTO`, `NOITE_ABERTA`. Para passar de um a outro, `a.misturar(&b, t)`. Parta sempre de um pronto e troque só o que muda. Um dia inteiro seu, com quatro campos trocados:
```rust
const MORMACO: Clima = Clima { neblina: vec3(1.55, 1.60, 1.05), neblina_dist: 0.022, zenite: vec3(0.42, 0.60, 0.50), nuvens: 0.8, ..ABERTO };
const APAGADO: Clima = Clima { sol_cor: vec3(0.10, 0.10, 0.20), neblina_dist: 0.022, ..NOITE_ABERTA };
const PANTANO: Dia = Dia {
    chaves: &[(5.0, APAGADO), (8.0, MORMACO), (16.0, MORMACO), (19.0, APAGADO), (21.0, NOITE_ABERTA)],
    sol: |h| if (5.0..19.0).contains(&h) { no_ceu(-90.0 + (h - 5.0) * 13.0, 38.0) } else { no_ceu(158.0, 22.0) },
};
```
O sol só pode virar lua com `sol_cor` quase apagada: é para isso a chave `APAGADO` nas duas trocas. Ponha o seu dia na lista do teste `o_dia_nao_da_salto`, em `clima.rs`.

| Grupo | Campos | Valores |
|---|---|---|
| luz direta | `sol`, `sol_cor`, `maciez`, `folhagem` | direção para o astro; de 4 a 8 de dia, 0,4 a 1 de lua (perto de 0,05 quando quem ilumina é o jogador, com farol ou lanterna), zero apaga sol e sombra; borda da sombra; manchas de copa, 0 a céu aberto |
| luz que sobra | `ceu`, `chao`, `noite`, `cor_no_escuro` | a de cima dá a cor da sombra; a rebatida; 0 a 1, com lua e estrelas (use também em `aceso` e nas lâmpadas); quanto da cor fica onde nem lâmpada nem facho chega, 1 = toda |
| ar | `neblina`, `neblina_dist`, `neblina_de`, `neblina_ate`, `neblina_alt`, `neblina_max`, `halo`, `raios` | cor do ar e do horizonte; densidade por u (0,001 limpo, 0,02 pântano); anel fechado em volta do `centro`; altura onde rareia; teto de opacidade; cor para o lado do sol; raios de sol |
| céu | `ceu_aberto`, `zenite`, `nuvens` | 0 só neblina, 1 céu com astro, nuvem e estrela; cor do alto; quanto as nuvens cobrem |
| água | `agua_rasa`, `agua_funda`, `onda` | cores; altura do vale à crista: 0,5 praia, 3 tempestade |
| revelação | `exposicao`, `contraste`, `saturacao`, `vinheta`, `sombra_cor`, `sombra_forca`, `luz_cor`, `estouro` | como a câmera revela a foto: mexa por último |

## 5. Chão, água e céu
O chão são duas funções do lugar: a altura e a mistura, com três camadas que somam 1 e a sombra de contato. `fbm2(uv, células, detalhe, semente)` é ruído de -1 a 1; `degrau(a, b, x)` vai de 0 a 1.
```rust
let altura = |p: Vec2| {
    let uv = p / 512.0 + 0.5;
    -9.0 + fbm2(uv, 9, 4, 101) * 12.0 + degrau(60.0, 220.0, p.length()) * (24.0 + 50.0 * fbm2(uv, 8, 4, 102))
};
let mut terreno = Terreno::novo(512.0, 385, 1024, altura, |p| {
    let terra = degrau(0.15, 0.35, fbm2(p / 512.0 + 0.5, 30, 3, 103));
    [terra, 1.0 - terra, 0.0, 1.0]
});
terreno.agua_y = f32::MIN;
```
Lado em u, pontos da altura e pontos da máscara, por lado. Trilha de beira nítida em 512 u pede máscara de 2048. `mt.mascara(&m)` repinta o chão com o jogo rodando. Os materiais são quatro, com dois tons entre os quais cada um varia; o quarto é o chão molhado, que aparece sozinho perto de `agua_y`:
```rust
terreno.camadas = [
    Camada::de(Mat::Terra, cor::hex(0x9A7852)),
    Camada { mat: Mat::Relva, tons: [cor::hex(0x55702C), cor::hex(0x8C8E3A)] },
    Camada::de(Mat::Pedra, cor::hex(0x8E8778)),
    Camada::de(Mat::Lodo, cor::TERRA),
];
```
- **Mato:** `mt.plantar` recebe o mundo inteiro de uma vez (`aberto` semeia 400 mil sorteios). De longe o motor desenha cada vez menos dele. Em cada tipo, `true` faz sombra. Chamar `plantar` ou `terreno` de novo refaz a sombra guardada: na troca de fase, nunca a cada quadro.
- **Água:** acerte `agua_y` antes de `com_mar()` ou `com_riacho(&eixo, largura)`; um mundo tem um ou outro. Lago é mar onde o chão desce mais que `agua_y`. O leito do riacho é você quem cava, em `altura`. Mundo seco é `agua_y = f32::MIN`.
- **Céu:** com `ceu_aberto: 1.0` o horizonte tem a cor da `neblina` e sobe até `zenite`; o disco fica em `sol`, e a sombra das nuvens anda pelo chão.

## 6. Personagens
A malha tem até dois ossos por vértice, com o peso de cada um (`forja::esqueleto`, `docs/guia-da-gente.md`), é uma só para todos, e a pose vira matrizes na `Cena`. Os gestos prontos estão no crate `gestos`; `vitrine::tira` fotografa um gesto inteiro, pose por pose.
```rust
let (ini, ossos) = (c.ossos.len() as u32, pose.matrizes(&self.rep));
c.ossos.extend(ossos);
c.ossos.extend(ossos);
c.corpos.push(Corpo { ossos: Some((ini, N as u32)), tinta, ..Corpo::novo(self.malha, onde) });
```
O segundo `extend` são os ossos do quadro anterior: no jogo guarde a pose de antes e ponha em `ant` o lugar de antes (`crates/jogo/src/atores.rs`), senão quem anda sai borrado. O que vai na mão usa `onde * p.mundo(rep)[Osso::Item as usize]`.

## 7. Lâmpadas, marcas e partículas
- **Lâmpada:** lugar, cor já multiplicada pela força e raio. Vela 1 e 3 u, tocha 4 e 8 u, lampião 5 e 11 u. Valem as 255 mais fortes por perto e as 8 que mais pesam em cada quadrado de 2 u (com `area` 64). Não faz sombra (luz que precisa dela é facho): atravessa parede, e quem anda flutua. Ponha uma `Marca::Sombra` de raio 1 debaixo dos pés e um raio menor que o cômodo.
- **Marca:** desenho rente ao chão ou, sem terreno, ao `piso`. `Anel` (escolhido), `Alcance`, `Leque` (o que alguém vê, onde o golpe pega), `Sombra` e `Onda`, que abre com `f` de 0 a 1.
- **Partícula:** `Algodao` é fumaça, `Ponto` é faísca, `Cisco` é floco e gota. `luz: Some(força)` soma em vez de cobrir e some em zero; sem ela a partícula é matéria. Quem as move é o jogo.
```rust
Marca::Anel { p: Vec2::ZERO, raio: 1.1, tracos: 18.0, cor: Vec4::new(1.0, 0.92, 0.6, 1.0) },
cena.particulas = (0..2600).map(|_| Particula { estica: 42.0, giro: 0.28, ..Particula::nova(Tipo::Cisco, olho + vec3(d.mm(12.0), d.mm(8.0), -d.entre(1.5, 24.0)), 0.008, Vec4::new(0.75, 0.85, 1.0, 0.45)) }).collect();
```

## Fachos
Luz em cone: lanterna, farol de carro, holofote, farol de porto. Acende chão, mato, água e corpo com o relevo de cada um, aparece no ar, faz sombra, e a chuva brilha dentro dela. Cena sem facho não paga nada por isso. Os mundos são `farol` (com `--hora 75` a luz vem para a câmera e deixa o rastro na água), `lanterna` e `palco`.
```rust
pub struct Facho {
    pub p: Vec3,       // o meio da lente
    pub rumo: Vec3,    // para onde aponta, com qualquer comprimento
    pub boca: f32,     // 0.05: raio da lente, em u; o facho já nasce desta largura
    pub abre: f32,     // 12.0: graus do eixo até onde a luz é inteira
    pub borda: f32,    // 10.0: graus a mais até ela acabar
    pub lamina: f32,   // 0.0: redondo; 20, uma lâmina em pé, do pé do farol ao horizonte; -14, deitada, como a do carro
    pub alcance: f32,  // onde acaba, em u; no meio do caminho chega menos da metade da força
    pub cor: Vec3,     // já com a força: perto da lâmpada, 6 é luz de dia
    pub ar: f32,       // 0.5: quanto o ar a mostra, de 0 a 1
    pub sombra: bool,  // true
}
```
`Facho::novo(p, rumo, alcance, cor)` põe esses números no resto. Os cinco usos, do jeito que foram fotografados:
```rust
// Lanterna, da ponta dela para onde se olha. O corpo é `lanterna_de_mao`, de `mundos.rs`.
cena.fachos.push(Facho::novo(mao, olhar, 12.0, vec3(1.0, 0.9, 0.7) * 14.0));
// A mesma em primeira pessoa, com os eixos da câmera da seção 3. Ela e a luz miram um ponto 5 u à frente do olho.
let mao = olho + direita * 0.22 - cima * 0.20 + frente * 0.55;
let rumo = (olho + frente * 5.0 - mao).normalize();
cena.corpos.push(Corpo { aceso: 1.0, sombra: false, ..Corpo::novo(lanterna, Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, rumo), mao)) });
cena.fachos.push(Facho { ar: 0.05, ..Facho::novo(mao, rumo, 12.0, vec3(1.0, 0.9, 0.7) * 14.0) });
// Dois faróis de carro. `auto` é o `m` do corpo, com a frente em +z.
for x in [-0.45, 0.45] {
    cena.fachos.push(Facho { boca: 0.11, abre: 10.0, borda: 14.0, ar: 0.3, ..Facho::novo(auto.transform_point3(vec3(x, 0.55, 1.42)), auto.transform_vector3(vec3(0.0, -0.06, 1.0)), 25.0, vec3(1.0, 0.93, 0.80) * 3.0) });
}
// Holofote de palco, do alto e da frente.
cena.fachos.push(Facho { boca: 0.15, abre: 14.0, borda: 3.0, ..Facho::novo(vec3(-3.0, 7.0, 6.0), vec3(3.0, -6.6, -6.0), 14.0, vec3(1.0, 0.95, 0.85) * 20.0) });
// Raio de sol por uma janela ou um buraco no teto: boca larga e cone quase reto. Em `MASMORRA`, com as tochas fracas.
cena.fachos.push(Facho { boca: 0.6, abre: 0.5, borda: 1.0, ..Facho::novo(janela, vec3(1.0, -0.72, 0.10), 9.0, vec3(1.0, 0.9, 0.7) * 14.0) });
// Farol de porto, a 9 u do mar. `g`, em radianos, cresce com o tempo.
cena.fachos.push(Facho { boca: 0.28, abre: 6.0, borda: 4.0, ar: 0.4, ..Facho::novo(luz, vec3(g.cos(), -0.36, g.sin()), 30.0, vec3(1.0, 0.78, 0.45) * 60.0) });
```
1. **Deixe um apagado na cena** (`cor: Vec3::ZERO`) desde a barra de abertura. O primeiro quadro com facho na lista, ou com `cor_no_escuro` abaixo de 1, para enquanto a placa prepara os desenhos: 0,8 s na primeira vez em cada PC, 0,1 s nas outras. Acender depois não para nada.
2. **Valem 8 por quadro**, os mais fortes (`cor` vezes `alcance`) entre os que tocam a tela. Dos que pedem `sombra`, os 2 mais fortes a fazem; a luz dos outros atravessa parede. Para a chama que treme não piscar a tela, quem já tem a vaga, ou a sombra, só a perde para um 1,7 vez mais forte. Por isso, mantenha a ordem da lista de um quadro para o outro e, se a lanterna do jogador tem de fazer sombra no meio de outras, dê a ela 1,7 vez a força delas.
3. **Tapam a luz** o corpo com `sombra: true`, o mato plantado com `true` e o chão; fumaça, água e marca, não. Quem segura a lâmpada fica atrás de `p`: varanda, capô ou mão na frente cortam o facho. Só escapa o que está colado na lente, a menos de 2% do `alcance`.
4. **O ar** vem de `neblina_dist`: 0,06 é parede de leite; 0,018, masmorra com pó; 0,005, noite de chuva; 0,0002, quase nada. Com 0,0 a luz no ar some, seja qual for o `ar`; com pouca, `ar` passa de 1 e compensa (0,003 com `ar: 5.0`). Acima de 0,015, luz forte com `ar` alto esconde o que ilumina: baixe os dois. Os faróis de carro acima ainda mostram, a 0,02, quem atravessa a rua. Lâmpada no próprio olho vira um disco chapado.
5. **Chuva, poeira e faísca** sem `luz` (`None`, como nascem) quase somem fora do facho aceso e brilham nele, paradas ou caindo. Pó que só ele mostra é `Tipo::Ponto` de 0,03 sem `luz`; brasa que se vê no escuro leva `luz: Some(3.0)`. Sorteie tamanho, `estica` e `giro` de cada gota, como em `farol`: iguais, elas viram uma cerca de agulhas.
6. **Mar preto engole a luz:** o que o facho pinta na água sai de `agua_rasa`, que fora dele quase não aparece. Suba ela, não a força da luz, até a mancha ler do lado escuro da tela. A cor que se vê é `agua_rasa` vezes a da luz: sob luz quente, um tom neutro puxado para o verde dá ouro, e marrom dá barro. Os fios claros que correm com a onda são do motor.
7. **Farol visto de cima** pede dois: uma lâmina com sombra e `ar: 0.0`, que ilumina do pé da torre ao fim do mar, e um redondo sem sombra, mais fraco, só para o feixe no ar.
8. **A luz que devolve a cor:** `Clima { cor_no_escuro: 0.1, ..TEMPESTADE }` deixa cinza o que nem facho nem lâmpada alcança. É para noite, crepúsculo e interior: de dia parece defeito. Naquele escuro, `Corpo { viva: 0.6, ..corpo }` guarda 60% da cor; mude aos poucos, e ela volta ou se apaga (não vale para corpo com `muda: true`). Luz própria (`aceso`), marca e interface não perdem a cor.

**Custo**, em ms de placa, medido como na seção 9: `farol` com 12 barcos, chuva e sombra, 8,1; `masmorra` com 40 tochas e a lanterna com sombra, 7,9. Na mesma masmorra sem facho, que custa 5,7:

| Soma na `masmorra` | sem sombra | com sombra |
|---|---|---|
| apagado | 0 | 0 |
| a lanterna | 0,9 | 1,5 |
| um que enche a tela | 1,2 | 2,7 |
| cada outro que enche a tela | 0,5 | 1,8 |

Oito de tela cheia, dois com sombra, somam 7,7: é demais. No mar de `farol`, luz, sombra, reflexo e cinza somam 2,1; água perto da câmera que espelha coisa acesa soma mais 1 ou 2. Em `mt.relogio.ms`, `facho` é o mapa de sombra e `ar`, a luz no ar.

**Não faz:** a luz não rebate na parede nem clareia o resto da sala; não passa por vidro nem projeta desenho; o cone para em 75 graus do eixo; o espelho da água mostra o que o facho acende, mas não a luz no ar, e chia de leve na beira dessa coisa acesa. Folha, vela, pele e mato de até 5 cm deixam passar um pouco; parede não, nem a de 6 cm atrás da qual alguém se encosta em `palco`. O mapa de sombra tem 1024 pontos para o cone todo: aberto e comprido, perde o miúdo (60 graus do eixo à beira, a 25 u, dão pontos de 0,08 u). Girando depressa, a beira anda um quadro atrás; confira a sua com `-- <mundo> --varrer`, que grava seis quadros seguidos. Com o jogo em pausa, a chuva parada dentro da luz treme de leve.

## 8. Tela
Não há árvore de componentes. A cada quadro: `comecar`, uma chamada por coisa que se vê, da de trás para a da frente, e `pintar`. A medida é o ponto de uma tela de 1080 linhas (`t.w` e `t.h` dizem quantos cabem); só o mouse entra em pixels.
```rust
t.comecar(W, H, 1.0, 1.0 / 60.0, Rato { p: vec2(1470.0, 60.0), ..Default::default() });
let placa = Ret::em_volta(vec2(larg * 0.5, 84.0), 520.0, 92.0);
t.chapa(placa, &Pano::novo(cor(0xB5342B, 1.0), Some(Mat::Lata)));
t.tinta(placa.dentro(10.0), &Tinta { traco: 2.5, ..Tinta::nova(cor(0xF3ECDC, 1.0)).com(Forma::Caixa, 8.0) });
t.texto_em(placa, &Letra::nova(Fonte::Titulo, 46.0, cor(0xF3ECDC, 1.0)).meio(), "Noite 3");
```
**Impressão.** `chapa` põe a lata; cada `tinta` seguinte é cor sem volume nenhum, impressa nela, e herda os riscos e o lustro. Relevo é da chapa, nunca da tinta. Para uma chapa pequena em cima da grande, `em_chapa(ret, &pano, |t| ...)`.
**Botão.** `toque` diz se o mouse está em cima, se clicou e quanto já esquentou; pintar é com você. Com `anda` e `confirma` do `Rato` preenchidos, o teclado passeia pelos botões.
```rust
let botao = ret(larg - 270.0, 40.0, 210.0, 76.0);
let b = t.toque(id("pausa"), botao, true);
let botao = botao.mais(vec2(0.0, -5.0 * b.calor));
t.pano(botao, &Pano { sombra: 8.0 + 14.0 * b.calor, ..Pano::novo(misto(cor(0x2E5E6B, 1.0), cor(0x4A8796, 1.0), b.calor), Some(Mat::Lata)) });
t.texto_em(botao, &Letra::nova(Fonte::Forte, 30.0, cor(0xF3ECDC, 1.0)).meio(), if b.clicou { "Pausado" } else { "Pausar" });
```
| Para | Chame |
|---|---|
| superfície | `pano` (qualquer `Mat` e `Forma`: `Caixa`, `Redondo`, `Fita`, `Balao`, `Rasgado`, `Morro`...), `liso`, `halo`, `sombra`; `Etiqueta` com corte negativo aponta para a frente |
| impressão | `chapa`, `em_chapa`, `tinta` com `Padrao`: `Cheio`, `Reticula` e `ReticulaDeLado` (de quanto a quanto cobre), `Ondas` (mar penteado) |
| letra | `texto` (linha de base), `texto_em` (centrado na altura), `paragrafo` (quebra sozinho), `largura`; fontes `Titulo`, `Leve`, `Texto`, `Forte`; `falha` na `Letra` é tinta de carimbo |
| progresso | `fio` reto e `anel` redondo, de 0 a 1; `cordao` liga dois pontos |
| figura | `figura(ret, nome, cor, giro)`, `figura_tingida` (silhueta, dano), `pedaco` (recorte), `largar_figura`; `impressa` faz da foto uma litografia e `impressa_no_papel` deixa só a chapa preta |
| movimento | `mola(id("x"), alvo, 12.0)` persegue o alvo; `grupo(opacidade, desvio, f)` entra e sai com painel |
| camadas | `no_topo` (dica), `recortado` (lista que rola), `tapar` (o clique não passa); `t.livre` diz se o mouse é do mundo |
| prova | `pintado` (o que saiu no quadro: onde, de que cor, se é letra) e `alcancavel` (o que a mão e as setas alcançam) |

`t.passou` e `t.clicou` são os avisos para o som. A interface inteira está em `crates/painel`.

## 9. Quanto custa
Medido com `-- medir` num processador de 6 núcleos com vídeo integrado (Ryzen 5 4600G), 1600 × 900, escala 0,72, em `--release`. Milissegundos por quadro; a placa e o processador trabalham ao mesmo tempo, e 60 quadros por segundo dão 16,6 a cada um. É o melhor de duas rodadas: com outros programas usando o PC, some até 1 ms.

| Na cena | mil triângulos | placa | processador |
|---|---|---|---|
| praça vazia: chão, 60 árvores, mato | 107 | 5,0 | 0,6 |
| 50 / 150 / 300 / 600 personagens de 4 mil triângulos | 180 / 324 / 542 / 976 | 5,3 / 6,1 / 5,9 / 6,4 | 0,9 / 1,3 / 1,6 / 2,7 |
| 50 / 150 / 300 / 600 personagens de 15 mil triângulos | 290 / 656 / 1204 / 2301 | 5,4 / 6,1 / 7,0 / 8,1 | 0,9 / 1,0 / 1,6 / 3,0 |
| 500 / 2000 corpos parados | 140 / 238 | 5,2 / 6,3 | 0,9 / 2,3 |
| 50 / 200 lâmpadas de 5 u, de noite | 107 / 107 | 5,8 / 5,7 | 0,9 / 0,9 |
| 1000 / 5000 partículas de 0,5 u vistas do alto | 107 / 107 | 5,5 / 6,9 | 0,9 / 1,2 |
| mundo `aberto`, centro parado / andando a 14 u/s | 1277 / 1095 | 7,8 / 7,5 | 3,4 / 2,7 |

- **Tetos:** qualquer linha acima cabe em 10 ms, até 600 personagens com a malha mais pesada; longe, a malha simplifica sozinha.
- **Mundos da seção 3**, em ms de placa: `maquete` 7,9; `aberto` 7,8; `neve` 6,6; `de_cima` 6,3; `mar` 6,1; `tempestade` e `primeira_pessoa` 5,8; `masmorra` 5,7; `de_lado` 5,5; `deserto` 5,1; com facho, `farol` 7,9, `palco` 7,3 e `lanterna` 7,0. Com o `centro` andando, a sombra dá um passo a cada 1/16 de `area`, e esse quadro custa de 1 a 1,5 a mais.
- **Conta fixa:** uns 5 ms de placa, que crescem com os pontos da tela. Falta tempo? Baixe `escala` antes de cortar modelo. O `desfoque`, que `em_volta` liga, custa pouco mais de 1 ms.
- **Partícula** custa pela área: 5000 de 0,5 u vistas do alto somam perto de 2 ms; cada uma que enche a tela, 0,35. 2000 figuras de 100 pontos na `Tela`, sem mundo 3D, levam 4,6 ms.
- **Facho:** a conta está na seção Fachos.
- **`mt.relogio.ms`** diz quanto custou cada passe, um quadro sim, outro não; `mt.contagem`, quantos triângulos e desenhos.

## 10. Armadilhas
1. **Duas cópias do projeto com o mesmo `target-dir`** misturam compilações: o cargo compara datas, e copiar arquivo conserva a data. Dê a cada jogo a sua pasta em `.cargo/config.toml`.
2. **Shader é lido do disco** no perfil de desenvolvimento: edite `crates/motor/src/shaders` e rode de novo, sem compilar. No `--release` ele vai dentro do programa.
3. **Terreno não faz sombra do sol**, só recebe. Morro que precisa de sombra é corpo.
4. **`perto: 0.05` gasta a precisão do fundo.** Use só em primeira pessoa; nas outras câmeras, 1.
5. **Água aparece dentro de casco aberto.** Feche o barco com um convés. O rumo das ondas é fixo e não segue o vento.
6. **Folha de mato com a normal toda para cima** vira mancha chapada: misture metade da normal dela (`capim`, em `mundos.rs`).
7. **Fase de modelos com vários andares:** marca e fumaça tomam `piso` por chão e somem abaixo dele. Ponha `piso` no andar do jogador.
