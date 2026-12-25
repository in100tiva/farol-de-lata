# Guia da Forja

Como fazer um modelo 3D do jogo só com código. Vale para gente e para agente.

## O mundo

- **Escala:** 1 u = a altura de um adulto do jogo, até o alto da cabeça, sem chapéu. Tudo se mede por ele: uma porta tem
  1,25 u, um banco 0,3, uma mesa 0,45, um barril 0,55, um barco a remo 2,5, uma casa pequena de 3 a 5.
- **Eixos:** Y é para cima. A frente da peça olha para +Z. A base fica em y = 0 e a peça fica centrada em x = z = 0.
- **Câmera:** está no `desenho.md`. Dela sai a conta que decide todo detalhe: quantos pixels tem 1 u na distância do jogo?
  Detalhe com menos de 2 pixels não existe, só cintila. De cima, telhado e topo aparecem mais que a fachada; de lado, o
  contrário; em primeira pessoa, a quina da mesa a meio metro vale mais que a casa ao fundo.

## O que toda peça boa tem, em qualquer estilo

1. **Silhueta.** Se a sombra preta não diz o que é, nenhum detalhe salva. Exagere a parte que dá nome à coisa: a boca do
   bule, a proa do barco, a mira da arma.
2. **Três tamanhos de forma.** Um volume grande que manda, dois ou três médios que o cortam, alguns pequenos que dão escala.
   Tudo do mesmo tamanho vira papa.
3. **Até 5 materiais, em 70 / 20 / 10.** Um manda, um acompanha, o resto é tempero.
4. **Uma história.** Quem usou isso, o que quebrou, como remendou? De 3 a 6 detalhes escolhidos valem mais que 30 iguais.
5. **Contato de verdade.** Uma peça atravessa um pouco a vizinha (0,02 a 0,05 u). Nada flutua, nada encosta só por um fio.
6. **Área de descanso.** Superfície calma ao lado da trabalhada. O olho precisa saber para onde ir.

## O estilo deste jogo

Está em "Cara própria", no `desenho.md`. Aqui é como ele vira número. Use uma linha da tabela como partida e ajuste; misturar duas
costuma dar cara própria mais depressa do que inventar do zero.

| Jeito | Quina (bisel) | Torto | Material e cor | Detalhe que fala |
|---|---|---|---|---|
| Feito à mão, maquete | 0,03 a 0,08 u, tudo redondo | `tremer(0.012, 1.5, s)`, giro de 2° a 4°, tamanho ±5% | feltro, barro, madeira, couro; cor terrosa com um acento vivo | costura de 0,14 u, remendo, prego torto |
| Gasto, abandonado | 0,01 a 0,03, com lascas (`cavar` no barro) | reto, mas cedido: `dobrar` 1° a 3° para um lado só | metal, ferrugem, madeira velha, tinta descascada; cor dessaturada | escorrido abaixo do parafuso, peça que falta |
| Brinquedo, liso | 0,08 a 0,15, bem gordo | nada torto; encaixe exato | barro, louça, cera; 5 cores cheias, sem sujeira | emenda do molde, rebaixo, adesivo |
| Facetado, papel dobrado | 0; `normais(0.0)` | vértice deslocado, face inteira de uma cor | papel, barro; cor por face com `tingir` | dobra, recorte, sombra dura |
| Sóbrio, realista miúdo | 0,005 a 0,02 | quase nada | pedra, metal, linho; valor antes de cor | proporção certa e desgaste onde a mão pega |
| Gráfico, ilustrado | varia, mas a linha é limpa | curva exagerada na silhueta | duas ou três cores por peça, contraste alto | forma de recorte, sem textura miúda |

Três coisas que mudam mais a cara do que qualquer peça: a **luz** (`Clima`), a **paleta** (`cor.rs`) e o **exagero da proporção**.
Decida as três antes da primeira peça.

## Ciclo de trabalho

1. Escreva, em comentário curto no topo do módulo, a ficha da peça: medidas, materiais, três detalhes que contam história.
2. Faça os volumes grandes, sem detalhe. Fotografe. Acerte silhueta e proporção com o boneco de 1 u que aparece ao lado.
3. Junte o detalhe médio e o pequeno. Fotografe a cada etapa.
4. Olhe a foto como quem procura erro. Corrija. Repita pelo menos três vezes.
5. Só pare quando a inspeção não acusar nada e a peça estiver no nível que você aceitaria pagar.

```powershell
cargo run -q -p pecas --example ver_pecas                 # lista os nomes
cargo run -q -p pecas --example ver_pecas -- banco        # prancha: frente, costas, câmera do jogo, noite
cargo run -q -p pecas --example ver_pecas -- banco --perto 0.5,0.4,0.2 --dist 5 --giro 20 --inclina 12 --hora 16
cargo run -q -p pecas --example ver_pecas -- todos        # uma prancha pequena por modelo
```

As fotos saem na pasta de compilação, em `fotos\<nome>.png` (o endereço aparece no terminal). Opções: `--giro` (graus em volta),
`--inclina`, `--dist`, `--hora` (0 a 24; de noite as luzes acendem), `--girar` (graus das partes móveis), `--fov`, `--sem-regua`,
`--prefixo`.

## Contrato do modelo

```rust
use forja::prelude::*;

pub const CATALOGO: &[(&str, fn() -> Modelo)] = &[("mesa", mesa)];

/// Mesa redonda de um pé só. 1,2 u de largura, 0,6 de altura.
pub fn mesa() -> Modelo {
    let pe = cilindro(0.28, 0.55, 0.04, 20).pintar(Mat::Madeira, cor::MADEIRA);
    let tampo = cilindro(0.6, 0.10, 0.04, 28).mover(0.0, 0.52, 0.0).pintar(Mat::Madeira, cor::MADEIRA_CLARA);
    Modelo::novo("mesa", juntar([pe, tampo]).tremer(0.012, 1.5, 7))
        .ponto("posto1", vec3(0.0, 0.0, 1.0), 180.0) // onde a pessoa fica, e para onde olha
        .ocupa(0.0, 0.0, 0.65) // chão ocupado: círculo x, z, raio
        .acabar(0.25, 0.9) // sempre o último passo: refina e assa a sombra de contato
}
```

- `parte(nome, malha, pivô, eixo)`: peça que se mexe. A malha é feita em volta da origem; o pivô diz onde ela entra.
- `luz(ponto, cor, raio, força, tremula)`: só acende quando o jogo manda. Lampião: raio 6, força 3. Janela: raio 3, força 1,5.
  O que brilha (vidro, chama, tela) usa `.brilhar(1.0)`.
- `ponto(nome, posição, giro)`: os nomes vêm da encomenda. Giro 0 olha para +Z, 90 olha para +X.
- `acabar(aresta, raio)`: `aresta` é o maior triângulo (0,2 a 0,4), `raio` é o alcance da sombra de contato (0,6 a 1,5). No
  estilo facetado, use uma aresta grande, para não quebrar as faces.
- Triângulos na versão cheia: peça principal até 60 mil, construção até 35 mil, móvel até 8 mil, miudeza até 2 mil. As versões
  simples, para longe, saem sozinhas. O que aparece às centenas na tela cabe em 2 mil.

## Ferramentas

**Formas** (`formas.rs`): `caixa(x,y,z,bisel)`, `cilindro(r,h,bisel,lados)`, `cone`, `esfera(r,n)`, `elipsoide(rx,ry,rz,n)`,
`capsula(a,b,r,lados)`, `disco(r,lados)`, `rosca(r,g,nr,ng)`, `tubo(&pontos, |t| raio, lados, Ponta)`, `torno(&perfil, lados, vivo)`,
`chapa(&contorno, &furos, esp, bisel)`, `superficie(nu, nv, |u,v| ponto)`, `folha(comp,larg,dobra,queda,nu)`. Linhas: `curva`,
`reamostrar`, `pendurada`, `circulo`, `contorno`, `arredondar`. `olhar(normal, cima)` devolve o giro que põe uma peça do plano XY de
frente para `normal`.

**Barro** (`barro.rs`): escultura que funde volumes. `esfera`, `elipsoide`, `toco`, `caixa`, `rosca`, `pastilha`, `tubo`, `livre`;
cada um aceita `.fundir(k)`, `.cavar()`, `.cor(c)`, `.graus(x,y,z)`, `.osso(o)`. Depois `pinta(centro, raio, cor, força)`,
`amassar(amp, freq, semente)` e `esculpir(célula)`. Use para rosto, bicho, rocha, raiz, tudo que não tem emenda. Se passar do
orçamento, `simplificar(alvo, erro)`.

**Detalhes** (`detalhe.rs`): `tabua`, `tora`, `galho`, `escada`, `telha`, `escamas`, `pedra`, `cogumelo`, `janela`, `porta`, `prego`,
`botao`, `engrenagem`, `corda`, `amarracao`, `laco`, `fivela`, `ponto`, `costura`, `remendo`, `espalhar`, `musgo_em`. Quase todos já
saem tortos, no jeito feito à mão. Para grudar remendo ou costura em parede curva:
`peca.grudar_em(&Arvore::nova(&parede), direção, alcance, folga)`.

**Estampa** (`estampa.rs`): desenho impresso, como tinta em lata: olho e boca, letra, número, faixa, janela de brinquedo.
`carimbar(fino, desenho, tinta)` recorta o desenho na própria malha, sem flutuar nem piscar; `cinta(medida, de, até, tinta)` faz a faixa
reta; `enxugar(0.002)` tira os triângulos que sobram. Desenho é a distância até a beira, negativa dentro: `roda`, `quadro`, `risco` e
`forma`, somados com `min` e tirados com `a.max(-b)`. Peça estampada não leva `acabar`: assada depois da tinta, a sombra a mancha.

```rust
use forja::estampa::{forma, risco, roda};
// Placa com seta. `max(-v.n.z)` deixa a tinta só na face da frente.
let seta = [vec2(-0.40, -0.06), vec2(0.12, -0.06), vec2(0.12, -0.17), vec2(0.42, 0.0), vec2(0.12, 0.17), vec2(0.12, 0.06), vec2(-0.40, 0.06)];
let placa = caixa(1.2, 0.5, 0.06, 0.015).pintar(Mat::Lata, cor::hex(0xE8DCC0)).refinar(0.15).assar_ao(0.9, 0.95, false);
let placa = placa.carimbar(0.04, |v| forma(v.p.truncate(), &seta).max(-v.n.z), |v| v.cor = cor::hex(0xC23B2E)).enxugar(0.002);
```

**Malha** (`malha.rs`): `com`, `juntar`, `mover`, `girar_x/y/z` (graus), `escalar`, `espelhada_x`, `repetir_em_volta`, `apontar_y`,
`pintar(material, cor)`, `tingir(|v| fator)`, `cada(|v| …)`, `tremer(amp, freq, semente)`, `deformar`, `dobrar`, `torcer`, `afinar`,
`refinar`, `dois_lados`, `normais(graus)`, `brilhar`, `vento`, `triplanar`, `escala_uv`, `trocar_uv`.

**Sorte com semente:** `Dado::novo(7)`; `d.f()` 0 a 1, `d.mm(x)` de −x a x, `d.entre(a, b)`, `d.escolhe(&lista)`, `d.chance(p)`.

## Materiais e cores

O material dá a estrutura e a cor da peça multiplica por cima. São 48, na lista de `material.rs`. Veja antes de escolher:

```powershell
cargo run -q -p forja --example materiais                  # uma folha por grupo: parede e bola de 1 u
cargo run -q -p forja --example materiais -- chao parede   # só estes grupos
cargo run -q -p forja --example materiais -- Tijolo Gelo   # um ladrilho de cada, de perto
```

A paleta fica em `cor.rs`. **Troque-a pela do jogo antes de esculpir**: é o jeito mais barato de o jogo não parecer outro. Avulsa,
`cor::hex(0xRRGGBB)`; para variar, `cor::variar(c, &mut dado, 0.1)`.

**Por mundo.** A cor ao lado do nome foi escolhida na luz daquele mundo: parta dela. A luz do jogo clareia e satura, então peça um
tom mais fechado e mais cinza do que o que quer ver. O sinal é o lado do veio: `→` corre ao longo de U, `↓` escorre ou aponta para
U = 0, `≡` são fileiras deitadas, uma acima da outra conforme U sobe. Sem sinal, não tem lado.

| Mundo | Chão | Parede e construção | Peça, roupa e bicho |
|---|---|---|---|
| **Mar** | Areia ≡ `D8BC8C` seca, `B89C70` molhada; Lodo `7A6A54` maré baixa | Rocha `7F7A70` costão; MadeiraPintada → `2F6E6B` casco; MadeiraVelha → `8C8071` píer; Chapa ≡ `8A3B30` navio | Lona `EFE6D2` vela; Escama ↓ `4E8C86` peixe; Osso → `E8D8C4` concha, coral; Corda → `C4AE86` |
| **Masmorra** | Laje ≡ `7F7A72`; Terra `6E5340` | Pedra `8F8676` bloco solto; Tijolo ≡ `8A6A5C`; Rocha `77716A` caverna | Ferrugem `8F4A28` grade, corrente; Osso → `D8CBB0`; Cera ↓ `EAD9B0` vela; Escama ↓ `5E6B48` lagarto; MadeiraVelha → `7A6C5C` porta |
| **Cidade** | Asfalto `625F59` rua; Laje ≡ `8F8A80` calçada | Tijolo ≡ `A85C40`; Reboco ↓ `D8C9A8`; Azulejo `4C8C93` fachada, metrô | Vidro → `F2C98A` janela, neon; Chapa ≡ `6F8A96` ônibus, caçamba; Jeans → `46658A`; Papel `E2D5B6` cartaz |
| **Neve** | Neve `E9EEF4`, `B9C3D2` pisada; Gelo `8CC4DC` lago | Rocha `6F7480` encosta; Madeira → `8A6040` cabana; Gelo `8CC4DC` bloco, pingente | Pelo ↓ `D8D0C0` urso, gola; Trico → `B5342B` cachecol; Feltro `3C628C` casaco; Couro `8A5230` bota |
| **Deserto** | Areia ≡ `D8B07A` duna; Terra `C79A66` pedregulho | Rocha `B07850` cânion; Reboco ↓ `DCC096` adobe; Pedra `B8A27C` ruína | Lona `C4623A` tenda; Osso → `E6DAC0`; Escama ↓ `A88450` lagarto; Palha ≡ `BE9150` cesto; Linho `E2D2B0` túnica |
| **Casa** | Madeira → `A9794C`, uma `caixa` por tábua; Azulejo `D9D3C4` cozinha | Barro `E2D3B4` parede lisa; Papel `B9C2A6` papel de parede; MadeiraPintada → `D9D2C0` porta, rodapé | Linho `C4AE86` cortina; Feltro `B5342B` almofada; Trico → `C98F2B` manta; Louca `D9BE95`; Vidro → `FFD98A` abajur |
| **Oficina** | Laje ≡ `8A8880` cimento; Chapa ≡ `5E6468` passarela | Tijolo ≡ `9A6048`; MadeiraVelha → `8C8071` tapume; Chapa ≡ `5F7A6A` máquina | Metal → `B58B3E` latão, `8C8A86` ferro; Ferrugem `8F4A28`; Lata `C23B2E` brinquedo, placa; Couro `8A5230` avental, correia |
| **Mata** | Terra `7E654C` trilha; Folhico `785334`; Relva `555C2D`; Lodo `625645` | Pedra `8E8A82`; Casca → `5E4A38`; Corte `C9A06C` topo de tora | Musgo `6C8A35`; Folha `5C8A3C`; Cogumelo `B03A24`; Pelo ↓ `A8703C` raposa; Barba → `E6DFD0` barba, crina |
| **Espaço** | Areia ≡ `8E8C88` pó de lua; Rocha `6A6660` asteroide | Chapa ≡ `B8BEC2` casco, corredor; Liso `D8DADC` painel | Lona `DAD6CC` traje; Vidro → `7FD8F0` visor, luz; Lata `E2DCCB` foguete de brinquedo; Metal → `A9AAA5` |
| **Comida** | Azulejo `E6E0D2` balcão; Linho `E6D8BC` toalha | Madeira → `C9A06C` tábua; Palha ≡ `BE9150` cesta | Pao `C98A48` pão, torta; Cera ↓ `E0AE48` queijo; Barro `4C3220` chocolate; Folha `6FA03C` verdura; Louca `E6DCC8` prato; Vidro → `6FA88C` garrafa, `7FD8F0` copo |

Falta só Pele (`cor::PELE` e vizinhas), que serve em todos. Corte e Folha ocupam a UV de 0 a 1: são para `disco` e `folha`.

**O lado do veio** quem decide é a forma. Em `tubo`, `capsula`, `cilindro` e `torno`, U corre ao comprido; na `caixa`, no lado
maior; com `.triplanar()`, para cima na parede e em x no chão. Saiu do lado errado, `.trocar_uv()`.

- **Tábua, cabo, corda** (`→`): as formas já saem certas, sem `.triplanar()`.
- **Bicho** (`↓`): faça o `tubo` do rabo para a cabeça e do pé para a coxa, e a escama cai para trás. Esfera pede `.triplanar()`.
- **Parede** (`≡`): sempre `.triplanar()`; na `caixa` crua mais larga que alta o tijolo fica em pé. O desenho começa na origem do
  modelo, então módulos vizinhos emendam se a largura for múltipla do ladrilho: Tijolo 1,6 u, Azulejo e Laje 2,0, Chapa 2,4,
  Rocha 3,0, Reboco 3,2. Entre módulos, bisel de 0,002.
- **Bola e coluna** de Azulejo, Tijolo, Laje ou Chapa: `torno` ou `cilindro`, sem `.triplanar()`, e as fileiras dão a volta.
- **Vidro e gelo** só parecem o que são quando se vê através: cada peça num `Corpo` só dela, com `opacidade` de 0,45 a 0,6 em
  garrafa e copo, 0,75 em gelo. Opaco, vidro vira plástico; gelo ainda passa, de longe. Vidraça na parede é o contrário: opaca e
  escura de dia.
- **Chão do terreno**: a `Camada` aceita qualquer material (Gelo dá um lago). Os de `de_chao()` ainda se encaixam um no outro pela
  altura: Terra, Folhico, Relva, Lodo, Areia, Neve, Rocha, Laje, Asfalto e Azulejo.
  Piso de dentro de casa sai melhor como modelo: `caixa(6.0, 0.3, 6.0, 0.02).pintar(Mat::Azulejo, cor::hex(0xD9D3C4)).triplanar()`.

O que marca um lugar só (buraco, remendo, ferrugem, quina gasta) é da peça: na textura, apareceria de novo a cada ladrilho.

```rust
// Garrafa: um corpo só dela, meio transparente.
cena.corpos.push(Corpo { opacidade: 0.5, ..Corpo::novo(garrafa, lugar) });
// Vidraça, feita de Vidro `F2C98A` com `.brilhar(1.0)`: vão escuro de dia, acesa de noite.
let (aceso, tinta) = if noite { (1.0, Vec3::ONE) } else { (0.0, vec3(0.06, 0.14, 0.34)) };
cena.corpos.push(Corpo { aceso, tinta, ..Corpo::novo(vidraca, lugar) });
// Reboco caído: a parede é de tijolo, e a pele, uma chapa furada na frente dela.
let tijolo = caixa(3.0, 2.4, 0.16, 0.01).pintar(Mat::Tijolo, cor::hex(0xA85C40));
let furo = contorno(48, |a| 0.45 + 0.25 * fbm3(vec3(a.cos(), a.sin(), 0.0) * 2.0, 3, 4)).iter().map(|p| *p * vec2(1.4, 1.0) - vec2(0.6, 0.3)).collect();
let pele = chapa(&[vec2(-1.5, -1.2), vec2(1.5, -1.2), vec2(1.5, 1.2), vec2(-1.5, 1.2)], &[furo], 0.05, 0.012).mover(0.0, 0.0, 0.09);
let parede = tijolo.com(pele.pintar(Mat::Reboco, cor::hex(0xD8C9A8))).triplanar();
// Remendo de rua: placa mais escura, quase rente ao asfalto.
let beira = arredondar(&[vec2(-0.7, -0.4), vec2(0.6, -0.5), vec2(0.75, 0.35), vec2(-0.6, 0.45)], 0.12, 4, true);
let remendo = chapa(&beira, &[], 0.03, 0.01).girar_x(-90.0).pintar(Mat::Asfalto, cor::hex(0x4A4845)).triplanar();
// Ferrugem que sobe do chão: `refinar` dá pontos à malha, e cada ponto escolhe o seu material. De longe a beira esfuma.
// O passo cresce com a peça: 0,1 para 2,4 u, 0,4 para um casco de 12 u.
let casco = caixa(2.4, 1.2, 1.2, 0.03).mover(0.0, 0.6, 0.0).refinar(0.1).pintar(Mat::Chapa, cor::hex(0x6F8A96)).triplanar().cada(|v| {
    if degrau(0.9, 0.0, v.p.y) * (0.5 + fbm3(v.p * 1.6, 4, 3)) > 0.4 { (v.mat, v.cor) = (Mat::Ferrugem, cor::hex(0x8F4A28)) }
});
// Lata com a quina gasta até o metal.
let caixote = caixa(0.8, 0.8, 0.8, 0.05).pintar(Mat::Lata, cor::hex(0xC23B2E)).triplanar();
let caixote = caixote.cada(|v| if v.n.abs().max_element() < 0.9 { (v.mat, v.cor) = (Mat::Metal, cor::hex(0xB9B4A6)) });
// Pão: base clara, topo assado e o corte quase branco, que é onde a massa afunda.
let (meio, raio) = (vec3(0.0, 0.10, 0.0), vec3(0.30, 0.13, 0.13));
let mut b = Barro::novo();
b.elipsoide(meio, raio);
for x in [-0.15, 0.0, 0.15] {
    b.toco(vec3(x - 0.05, 0.235, 0.09), vec3(x + 0.05, 0.235, -0.09), 0.038, 0.038).cavar().fundir(0.012);
}
let pao = b.esculpir(0.008).pintar(Mat::Pao, cor::hex(0xC98A48)).triplanar().tingir(|v| {
    let casca = vec3(1.18, 1.26, 1.30).lerp(vec3(0.80, 0.62, 0.46), degrau(0.04, 0.20, v.p.y));
    casca.lerp(vec3(1.35, 1.65, 2.0), degrau(0.04, 0.12, 1.0 - ((v.p - meio) / raio).length()))
});
// Neon: acende quando o `Corpo` tem `aceso`.
let neon = tubo(&curva(&pontos, 48), |_| 0.035, 10, Ponta::Redonda).pintar(Mat::Vidro, cor::hex(0xFF3E7A)).brilhar(1.0);
// Chapado ou facetado: Liso não tem estrutura nenhuma, e cada face leva um tom.
let copa = cone(0.6, 1.2, 6).normais(0.0).pintar(Mat::Liso, cor::hex(0x5E8F4E)).tingir(|v| Vec3::splat(0.8 + 0.4 * v.n.x));
```

**Quanto custa.** Os 48, em 512 pontos, levam 2 s para calcular, só na primeira vez: ficam em disco (96 MB) e se refazem quando uma
receita muda. Na placa de vídeo são 128 MB; em 256 pontos, 31 MB, e com a câmera a 5 u quase não se nota. O tamanho é o último
número de `com_cache`, em `jogo.rs`. Material novo soma 2,7 MB e uns 40 ms. Cabem 128.

**Material novo** vale a pena quando o mundo pede (coral, couro de dragão, tapete):

1. Em `material.rs`, uma linha no fim do `enum Mat`, a mesma no fim de `MATERIAIS` (e o tamanho da lista) e a ficha: ladrilho em u,
   relevo, penugem, translúcido, metal. Sempre no fim: a ordem é o número da textura. Para ser chão, entre em `de_chao()`;
   de peças em fila (piso, tijolo), em `modular()`.
2. Em `texturas.rs`, a função e o braço dela em `amostrar`. Cor é um fator com média 1; `alt` é a altura do relevo; `rug` vai de 0
   (espelho) a 1 (fosco). Para emendar, use só `nuvem`, `favo` e `listras` no miúdo, `vizinhas` e `empilhadas` em peça solta
   (pedrinha, folha, tufo) e `fileiras` em peça assentada (tijolo, laje, chapa).
3. Cor que a peça não deve pintar (ferrugem, rejunte, metal do risco) entra com `revelar`, em rampa de uns 5 texels.
4. Em `examples/materiais.rs`, o grupo e a cor dele em `mostra`.
5. `cargo test -p forja` diz se emenda e se a cor tem média 1. Depois olhe o ladrilho sozinho, a folha do grupo e uma peça na
   vitrine, de perto e da câmera do jogo.

O que mais saiu errado ao fazer os 46, e o conserto:

- De longe vira estampa: tudo que se conta com o dedo (mancha, remendo, lasca, bloco mais escuro) se repete em fila. Baixe o contraste
  do que é grande e deixe a marca forte para a peça. Julgue numa parede de cinco ladrilhos, a 25 u.
- Rede de polígonos: `favo` cru na cor. Torça com `torcer` e mostre só pedaços da borda.
- Serrilha no relevo: a peça termina em degrau. Desça a beira em rampa até a altura da de baixo.
- Risco que parece verme: curva demais. Quase reto, fino e de pontas que somem.
- Chão escuro quando vai num modelo: ali a altura vale como sombra. Mantenha `alt` perto de 0,8 no plano principal.

## Defeitos que mais aparecem

| Defeito | Causa comum | Conserto |
|---|---|---|
| Peça flutuando | conta de posição sem conferir | `inspecionar` acusa peça solta; `Arvore::acertar` acha a superfície |
| Lado preto ou furado | triângulo do avesso | `virar()` na superfície ou `dois_lados()` em pano e folha |
| Textura esticada | `escalar` muito diferente por eixo | `triplanar()` ou faça a peça já na medida |
| Cara de computador | tudo alinhado, igual e com quina viva | bisel, giro e tamanho sorteados, `tremer` |
| Cara de plástico | uma cor só, sem sujeira | `tingir` pela altura e pela normal; segunda cor nas quinas |
| Chuvisco de longe | detalhe menor que 2 pixels | engrosse ou tire |
| Escura demais | cor de base abaixo de 0x303030 | clareie; a luz do jogo já escurece as frestas |
| Igual ao jogo anterior | paleta e materiais que vieram com a base | volte a "Cara própria" e troque cor, quina e luz |
