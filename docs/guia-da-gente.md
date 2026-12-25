# Guia da gente

Personagem aqui é código: `forja::esqueleto` tem os ossos, `gente` esculpe a malha já presa a eles e `gestos` calcula a pose de cada instante. A mesma pose serve em qualquer corpo: brinquedo de 2,5 cabeças de altura, adulto de 7, monstro, bicho de quatro patas. 1 u = um adulto, y sobe, a frente é +Z e a **esquerda dele é +X**.

## 1. O esqueleto
São 28 ossos, todos com os eixos do modelo em repouso. Girar em X positivo inclina para a frente o que está acima do osso e joga para trás o que pende dele; Y positivo vira para a esquerda dele; Z negativo tomba para a esquerda dele. Em repouso ele está de pé, com os braços abertos a 35° do corpo, os olhos abertos e a boca escancarada: quem fecha a boca é o gesto.

| Osso | Pai | Para que serve |
|---|---|---|
| `Raiz` | | o chão entre os pés; pulo, nado e cambalhota mexem nela |
| `Quadril`, `Barriga`, `Peito`, `Cabeca` | em fila, a partir da `Raiz` | tronco; a cabeça gira no pescoço |
| `Topo1`, `Topo2`, `Topo3` | em fila, a partir da `Cabeca` | corrente solta: rabo de cavalo, crista, pluma, ponta de capuz, antena |
| `Queixo`, `Boca` | `Cabeca` | barba ou trança; a boca abre por escala: 1 = escancarada, Y 0,05 = fechada |
| `PalpebraE/D`, `SobrancelhaE/D` | `Cabeca` | pálpebra gira em X: 0 = aberta, 95 = fechada |
| `BracoE/D`, `AntebracoE/D`, `MaoE/D` | em fila, a partir do `Peito` | ombro, cotovelo e punho |
| `CoxaE/D`, `CanelaE/D`, `PeE/D` | em fila, a partir do `Quadril` | coxa, joelho e tornozelo |
| `Solto` | `Peito` | capa, cachecol, colar; no bicho, o rabo |
| `Item` | `MaoD` | o que vai na mão: pegada na origem, cabo em +Y, fio em +Z |

`Medidas` guarda o tamanho das partes, e `medidas.repouso()` põe os ossos no lugar. `Medidas::de_cabecas(cabecas, altura)` já acerta a proporção; troque depois o que for diferente: `Medidas { ombro: 0.2, ..m }`. Com 1 u de altura, do brinquedo de 2,5 cabeças ao adulto de 7: `perna` (chão ao quadril) vai de 0,18 a 0,50; `tronco` (até o pescoço), de 0,42 a 0,36; `cabeca`, de 0,40 a 0,14; `ombro` e `quadril` (meias larguras), de 0,20 a 0,11 e de 0,10 a 0,05; `braco` (até o punho), de 0,37 a 0,34; `pe` (altura do tornozelo; o tamanho vem junto), de 0,037 a 0,045. E três vetores: `topo`, da raiz à ponta da corrente; `solto`, a raiz da peça solta; `olho`, o esquerdo, os dois contados do pescoço.

## 2. Personagem novo
**Pela ficha.** Copie de `elenco()`, em `crates/gente/src/lib.rs`, a linha mais parecida e mude. Diferencie pela silhueta, nesta ordem: `cabecas`, `altura`, `porte`, `barriga`, `saia`, `cima`, `chapeu`. Cor vem por último.
```rust
use {forja::{esqueleto::*, prelude::*}, gente::{bancada::*, bicho::*, boneco::Boneco, *}, gestos::*}; // serve a todos os exemplos daqui
let mago = Aparencia {
    idade: 72.0, altura: 1.02, cabecas: 5.2, pelo: cor::hex(0xE8E2D6), barba: Barba::Longa,
    camisa: (Mat::Feltro, cor::hex(0x7A7560)), calca: (Mat::Feltro, cor::hex(0x6E6A54)), saia: 0.95,
    cima: Cima::Capa, cima_pano: (Mat::Feltro, cor::hex(0x3E5A46)), chapeu: Chapeu::Capuz, ..Default::default()
};
let (malha, rep) = (pessoa(&mago), mago.medidas().repouso());
```
Para encher a rua, `Aparencia::sortear(semente)`: gente comum de 6 a 84 anos, sempre a mesma para a mesma semente.

**Opção nova na ficha** (cabelo, chapéu, roupa). Uma variante no enum de `aparencia.rs`; o compilador cobra o ramo em `pelo.rs`, `chapeu.rs` ou `roupa.rs`. Se a peça balança, ponha o `topo` dela em `Aparencia::medidas`: o osso tem de estar onde a peça está.

**Montado com as partes.** Quem não cabe na ficha junta as peças que ela usa, como fazem `robo.rs` e `monstro.rs`. O menor exemplo, com os três jeitos de prender:
```rust
fn astronauta() -> (Malha, Repouso) {
    let mut b = Boneco::novo(&Aparencia { cabecas: 3.6, porte: 1.15, barriga: 0.3, ..Default::default() });
    b.m.topo = vec3(0.10, 0.70, -0.05) * b.h; // a antena é mais alta que a corrente da ficha
    b.r = b.m.repouso();
    let (l, h, branco, laranja) = (b.l, b.h, cor::hex(0xE9E6DD), cor::hex(0xD9702C));
    let mut m = corpo::tronco(&b).pintar(Mat::Feltro, branco);
    let pano = Pano::novo(&m);
    m.somar(corpo::calca(&b).pintar(Mat::Feltro, branco));
    for s in [1.0, -1.0] {
        m.somar(corpo::manga(&b, s).pintar(Mat::Feltro, branco)).somar(corpo::mao(&b, s, 1.1, 0.0).pintar(Mat::Feltro, laranja));
        m.somar(corpo::bota(&b, s, (Mat::Feltro, laranja), 0.5 * b.m.perna));
    }
    // Rígido, num osso só: o capacete na cabeça, a mochila no peito.
    let visor = elipsoide(0.46 * h, 0.35 * h, 0.30 * h, 9).mover(0.0, 0.0, 0.36 * h).pintar(Mat::Louca, cor::hex(0x1B2A3A));
    m.somar(esfera(0.60 * h, 10).pintar(Mat::Louca, branco).com(visor).mover_v(b.rosto(0.0, 0.5, 0.0)).osso(Osso::Cabeca as u8));
    m.somar(caixa(1.4 * l, 0.8 * b.m.tronco, 0.7 * l, 0.045).mover(0.0, b.tronco_y(0.55), -1.05 * l).pintar(Mat::Louca, branco * 0.8).osso(Osso::Peito as u8));
    // Costurado: herda os ossos do pano e dobra com ele.
    m.somar(manto(&pano, 8, 3, 0.10 * l, |u, v| (mistura(-40.0, 40.0, u), b.tronco_y(mistura(0.45, 0.72, v)))).pintar(Mat::Louca, laranja));
    // Solto: preso à corrente do topo, balança nas molas.
    let (raiz, fila) = (b.em(Osso::Topo1), [Osso::Topo1, Osso::Topo2, Osso::Topo3]);
    let antena = tubo(&reamostrar(&[raiz, raiz + b.m.topo], 8), |_| 0.025 * h, 6, Ponta::Redonda).pintar(Mat::Metal, branco);
    m.somar(prender(antena, &b.r, &fila, 0.1 * h));
    (assar(m), b.r)
}
```
- **Réguas:** `b.l` é a meia largura do ombro e `b.h`, a altura da cabeça. Medida por elas, a peça serve em outro corpo. `b.tronco_y(q)` vai de 0 no quadril a 1 no pescoço; `b.rosto(x, y, z)` conta do pescoço, em cabeças; `lado` 1 é a esquerda.
- **Bancada** (`bancada.rs`, com uma explicação curta em cada): `lapidar` esculpe e enxuga `Barro`; `Pano::em_volta(graus, y)` acha a superfície, 0 na frente e 90 à esquerda; `manto` põe pano por cima; `fita` e `mecha` fazem correia e cabelo; `rolico`, dedo e chifre; `pender`, capa; `assar`, uma vez só, no fim.
- **Confira:** ponha no `CATALOGO` e fotografe (seção 8). `cargo test -p gente` cobra malha sã, menos de 12 mil triângulos e sola no chão.

## 3. No jogo
O miolo, para um personagem de espada (`Cena` e `Corpo` são do `motor`; `Affine3A`, do `glam`; `replace`, de `std::mem`). A versão completa, com mistura entre gestos e corpo esculpido em outro fio, é `crates/jogo/src/atores.rs`.
```rust
fn quadro(&mut self, cena: &mut Cena, m: Affine3A, andado: f32, dt: f32) -> bool {
    let (g, antes) = (self.gesto, self.t);
    self.t = if passo(g) > 0.0 { andado / passo(g) * duracao(g) } else { antes + dt };
    if (self.t * 12.0) as u32 != (antes * 12.0) as u32 {
        self.limpa = pose(g, self.t, &self.rep, &self.ator);
    }
    let mut p = self.limpa.clone();
    seguir(&mut p, &self.rep, &mut self.molas, dt, m);
    let (m_ant, ossos_ant) = (replace(&mut self.m, m), replace(&mut self.ossos, p.matrizes(&self.rep)));
    cena.corpos.push(Corpo { ant: m_ant, ossos: Some((cena.ossos.len() as u32, N as u32)), ..Corpo::novo(self.malha, m) });
    cena.ossos.extend(self.ossos.iter().chain(&ossos_ant)); // os de agora e, logo depois, os do quadro anterior
    cena.corpos.push(Corpo::novo(self.espada, m * p.mundo(&self.rep)[Osso::Item as usize]));
    bateu(g, &self.ator, antes, self.t) // o pé pousou ou o golpe pegou neste quadro
}
```
1. A pose muda 12 vezes por segundo; molas, lugar e câmera andam em todo quadro. `seguir` recebe sempre uma cópia da pose limpa.
2. Quem anda segue o chão percorrido, não o relógio: o pé não escorrega em velocidade nenhuma.
3. Troca de gesto: três poses de mistura, `antes.misturar(&p, k)`. Pancada (`Ferido`, `Tombo`) entra de uma vez.
4. O contato depende do corpo. `Interagir` toca a 0,58 u de altura no adulto comum, 0,39 no menino e 0,87 no monstro. Pergunte à pose da batida: `p.ponto(&rep, Osso::MaoD, palma(&rep, Osso::MaoD))`.
5. Cada um com a sua `Molas` e o seu `Ator`, com `velho()` e `peso()` da ficha: de `fase` diferente, dois vizinhos não se mexem iguais. Escudo vai no `MaoE`, em `palma(&rep, Osso::MaoE)`, virado para +Z.

## 4. Os gestos
Segundos e u, no boneco de 1 u; `ver_gestos -- tabela` tira estes números do código. Quem anda pousa o outro pé meia volta depois. As ferramentas têm 1 u: copie as de `faz_de_conta`, em `ver_gestos.rs`, e o contato sai certo.

| Gesto | Dura | Bate | Repete | Na mão | Para que serve |
|---|---|---|---|---|---|
| `Parado` | 8,00 | – | sim | – | joga o peso de uma perna para a outra, olha em volta, coça a barriga |
| `Andar` / `Correr` / `Fugir` | 0,67 / 0,50 / 0,50 | 0,08 | sim | – | passo de 0,80 / 1,20 / 1,20; `Fugir` é pânico, de braços para o alto |
| `Furtivo` / `Carregar` | 1,00 / 0,67 | 0,08 | sim | – | passo de 0,80 / 0,64; na ponta dos pés; carga abraçada, no `Item` |
| `Nadar` / `Boiar` / `Pilotar` | 1,33 / 2,00 / 4,00 | 0,17 / – / – | sim | – | nado de passo 0,90 com a origem na linha d'água; volante ou rédea, com a origem no assento |
| `Escalar` / `Puxar` | 0,33 / 1,33 | 0,08 / 0,67 | sim | – | escada 0,22 à frente, suba `SUBIDA` (1,35 u/s); corda 0,19 à frente, puxada de 0,95 a 0,36 |
| `Pular` / `Rolar` | 1,17 / 0,83 | 0,83 / 0,25 | não | – | deixa o chão em `DECOLA` (0,25 s) e pousa na batida, e quem tem física de pulo zera `pose.t[0].y`; na esquiva, mova o corpo por `rolado(t)`, 1,40 ao todo |
| `Golpear` / `Estocar` | 0,83 | 0,42 | sim | `Espada` | corte que troca de lado a cada volta; ponta para a frente |
| `Bloquear` | 1,00 | 0,50 | não | `Espada` | guarda pronta em 0,29 s e pancada na batida; para segurar a guarda, pare o tempo antes dela |
| `Disparar` / `Conjurar` | 1,67 / 1,50 | 1,08 / 0,92 | sim | `Arco` / `Cajado` | flecha e feitiço saem na batida; o arco fica na mão esquerda, ainda no `Item`; o feitiço serve de mãos vazias |
| `Atirar` / `Interagir` / `Descarregar` | 1,25 / 0,92 / 1,08 | 0,92 / 0,42 / 0,75 | não | – | estilingue fincado no chão; botão, alavanca, baú; a carga sai das mãos em `SOLTA` (0,42 s) e cai na batida |
| `Ferido` / `Assustado` / `Tombo` / `Levantar` | 0,67 / 0,83 / 0,90 / 1,50 | 0,08 / 0,08 / 0,08 / 0,83 | não | – | `Tombo` termina sentado no chão e emenda em `Levantar` |
| `Morrer` / `Despedir` | 1,67 / 5,00 | 1,00 / – | não | – | cai e fica, de costas ou de cara conforme a `fase`; deita sem pressa e fecha os olhos |
| `Cortar` / `Serrar` | 1,50 / 1,00 | 1,08 / 0,08 | sim | `Machado` / `Serrote` | lenha a 0,66 de altura e 0,87 à frente; tora a 0,50 e 0,70 |
| `Construir` / `Fingir` | 0,75 / 1,00 | 0,42 / – | sim | `Martelo` | prego a 0,30 de altura e 0,78 à frente; faz que trabalha |
| `Regar` / `Cavucar` / `Colher` | 3,00 / 1,33 / 2,00 | – / 0,08 / 0,75 | sim | `Regador` / – / – | jorro a 0,80 à frente; cava com as mãos; canteiro de borda a 0,45 de altura e 0,50 à frente, colheita no `Item` |
| `Sentar` / `Comer` / `Mexer` | 3,00 / 2,00 / 2,00 | – / 0,83 / – | sim | – / `Concha` / `Concha` | banco de 0,35 nos dois primeiros; panela a 0,42 de altura e 0,46 à frente |
| `Costurar` / `Vigiar` | 2,00 / 6,00 | 0,25 / – | sim | `Agulha` / `Luneta` | pano na outra mão; mão na testa e depois a luneta |
| `Conversar` / `Admirar` / `Rezar` / `Espiar` / `Esconder` | 4,00 | – | sim | – | fala e ouve; mão no queixo; de joelhos; atrás de um muro de 0,34; encolhido no chão |
| `Comemorar` / `Dancar` / `Acenar` / `Birra` / `Tremer` | 0,75 / 4,00 / 1,00 / 4,00 / 1,00 | 0,50 / 0,50 / – / 3,33 / – | sim | – | a dança bate a cada 0,5 s; a birra, uma vez, com o pé no chão |
| `Pendurado` / `Voar` | 1,33 / 0,50 | – | sim | – | seguro pela ponta do topo, que fica na origem; arremessado |
| `Bocejar` / `Espreguicar` / `Tchau` | 1,40 / 2,00 / 2,00 | 0,42 / 1,50 / – | não | – | `Tchau` é uma reverência |
| `Deitar` / `Dormir` / `Acordar` | 1,20 / 3,50 / 0,60 | 0,50 / 0,33 / 0,42 | não / sim / não | – | emendam nessa ordem, até `Parado` |
| `DormirSentado` / `DormirEmPe` | 6,00 / 4,00 | 4,17 / 1,50 | sim | – / `Enxada` | encostado em algo atrás; abraçado ao cabo da enxada, de cabeça para baixo |

## 5. Gesto novo
Diga onde estão tronco, mãos e pés em cada pose-chave; a conta que dobra cotovelo e joelho roda por último e serve a qualquer corpo. Um chute, em `crates/gestos/src/luta.rs`:
```rust
/// Chute de peito do pé, na altura da canela: recua a perna direita, gira a bacia e acerta na batida.
pub fn chutar(c: &Instante) -> Jeito {
    let b = Jeito { pe: [pe(0.02, 0.0, 0.04).abre(24.0), pe(0.04, 0.0, -0.08)], testa: vec2(0.0, 14.0), ..base() };
    let arma = Jeito { quadril: vec3(0.03, -0.035, -0.01), quadril_g: vec3(6.0, -16.0, 0.0), peito: vec3(6.0, 20.0, 0.0), mao: [em(Peito, 0.26, 0.02, 0.24), em(Peito, 0.36, -0.08, -0.08)], pe: [b.pe[0], pe(0.05, 0.10, -0.26).ponta(60.0)], ..b };
    let chuta = Jeito { quadril: vec3(0.03, -0.015, 0.05), quadril_g: vec3(-16.0, 18.0, 0.0), peito: vec3(12.0, -24.0, 0.0), mao: [em(Peito, 0.38, 0.00, -0.10), em(Peito, 0.22, 0.00, 0.26)], pe: [b.pe[0], pe(-0.03, 0.24, 0.44).ponta(-30.0)], topo: vec3(-14.0, 0.0, 0.0), boca: vec2(1.0, 0.6), ..b };
    let passa = Jeito { quadril_g: vec3(-20.0, 22.0, 0.0), pe: [b.pe[0], pe(-0.05, 0.32, 0.42).ponta(-40.0)], topo: vec3(10.0, 0.0, 0.0), ..chuta };
    filme(c.q, &[(0.0, Reto, base()), (3.0, Freia, arma), (4.0, Reto, arma), (5.0, Arranca, chuta), (6.0, Freia, passa), (8.5, Macio, b), (c.fim, Macio, parado(&c.no_comeco(Gesto::Parado)))])
}
```
1. Tempo em quadros de 1/12 s: preparo (`Freia`), espera (`Reto`), golpe (`Arranca`) no quadro da batida, sobra e volta (`Macio`). Pares são [esquerda, direita]; em mãos e pés, x positivo é para fora. Os campos de `Jeito` estão explicados em `corpo.rs`.
2. Em `lib.rs`: a variante em `Gesto`, a mesma em `TODOS` (na ordem do enum, tamanho mais 1) e a linha da `ficha`, `Gesto::Chutar => uma_vez(10.0, luta::chutar).bate(5.0).bicho(bicho::atacar),`. Quem repete usa `volta`; ferramenta entra com `.com(Espada)`.
3. `cargo test -p gestos` já o põe à prova em corpos de 2,5 a 7 cabeças. Se sempre há um pé no chão, some-o a `EM_PE`; se acaba de pé, à lista de `passagens_emendam`. Os dois estão em `testes.rs`.

## 6. Molas
`seguir` deixa cabelo, capa, barba e rabo para trás e os traz de volta balançando. A corrente do topo anda como chicote: 4,6 balanços por segundo na raiz, 2,4 na ponta. O ajuste é a tabela `FIOS` de `molas.rs`: balanços, freio e atraso máximo. Salto de mais de 0,7 u num quadro é teleporte e não chicoteia.

## 7. Quadrúpedes
Mesmo esqueleto e mesmo `Gesto`; quem decide é o corpo. `de_quatro: true` nas `Medidas` deita o tronco, faz dos braços as patas da frente, do `Queixo` a queixada e do `Solto` o rabo, e `pose` percebe pelo repouso. O jogo manda `Andar` ou `Golpear` sem saber quem é, com a mesma duração, passo e batida. Têm versão própria: `Parado`, os que andam (`Correr` vira trote), `Golpear` e `Estocar` (a mordida fecha na batida), `Ferido`, `Morrer`, `Deitar`, `Dormir`, `Acordar` e `Comer`. O resto vira `Parado`, e o `Item` some.
```rust
const RAPOSA: Bicho = Bicho {
    medidas: Medidas { perna: 0.27, tronco: 0.36, ombro: 0.055, quadril: 0.05, braco: 0.22, pe: 0.055, cabeca: 0.18, olho: vec3(0.037, 0.138, 0.16), ..LOBO.medidas },
    pelo: cor::hex(0xC0602A), ventre: cor::hex(0xEFE2CC), iris: cor::hex(0xD9A03A), semente: 6,
};
```
`RAPOSA.malha()` e `RAPOSA.medidas.repouso()` bastam. `Bicho` dá lobo, cachorro, raposa e hiena; urso, gato e cavalo pedem outra `cabeca` e outra `pelagem` em `bicho.rs`.

## 8. Fotografar e julgar
```
cargo run -p gente --example ver_gente -- maga                         prancha com 4 vistas
cargo run -p gente --example ver_gente -- fila sombra sorte            todos juntos; só as silhuetas; 8 sorteados
cargo run -p gente --example ver_gente -- tira cavaleiro golpear       o personagem fazendo o gesto, pose por pose
cargo run -p gestos --example ver_gestos -- golpear --adulto --molas   o gesto no manequim; ou --brinquedo, --crianca, --bicho
```
1. **Silhueta antes de cor:** em `sombra`, cada um tem de ser reconhecido.
2. **Na tira**, a fila da frente é vista de frente e a de trás, de lado. Procure o preparo, o contato na pose da batida, a sobra depois dele, o pé no chão e pano furado. `andar`, `golpear` e `deitar` mostram quase tudo que está mal preso.
3. **Rosto:** `-- maga --perto 0,0.9,0.1 --dist 1.7 --fov 20`. Com `--dist` abaixo de 1,5 a câmera corta o modelo.

## 9. Armadilhas
1. **Sombra assada que fica para trás.** Se o braço em repouso escurecesse o tronco, a mancha ficaria lá quando ele saísse. Por isso `assar` faz um grupo de cada vez: corrente, `Queixo` e `Solto`; braços; o resto. Não chame `assar_ao` no boneco inteiro.
2. **Malha e gesto usam o mesmo `Repouso`.** Mudou `b.m`, refaça `b.r` e guarde esse, senão as juntas abrem.
3. **12 poses por segundo** é o estilo, e o passo se lê até três voltas por segundo: `Andar` até 2,4 u/s, `Correr` até 3,6. O que precisa de mais, como o rastro da espada, chama `pose` nos instantes do meio: `t` aceita qualquer fração.
4. **Triângulos:** o teto é 12 mil. `caixa` de bisel menor que 0,012 u custa 108; menor que 0,05, 300; daí para cima, 972. `botao`, `costura` e `laco` da Forja também pesam.
5. **Pinte antes de enxugar** (`lapidar_tinto`): a simplificação respeita a divisa de cor. **`Linho` é estopa**: em peça pequena parece cesto; pano fino é `Feltro`.
6. **Pano que cai da cintura** usa `corpo::ossos_da_saia` e a mesma grade da saia, senão a coxa fura.
7. **Bico de bota** mais comprido que o de `corpo::bota` afunda na saída do passo. O dela já entra até 5% da altura, como sapato que dobra.
8. **Gigante:** esculpa com 1 a 1,5 u e cresça na matriz `m`. O passo cresce junto: divida `andado` pela escala.
