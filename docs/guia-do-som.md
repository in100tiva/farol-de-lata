# Guia do som

Todo som nasce de código, em `crates/som`: efeito, fala, lugar e música, sem um arquivo de áudio. E ninguém precisa ouvir para julgar: `exportar` mede cada som, acusa defeito e desenha o retrato dele, sem tocar nada.

## 1. Do pedido à caixa de som
```
tocar, falar ──────────────────────► fila (anel que não trava) ─┐
manter, ambiente, musica, volumes ─► painel (alvos atômicos) ───┼─► mesa (fio de áudio) ─► limitador ─► aparelho
banco: 3 fios no fundo sintetizam tudo, uma vez só ─────────────┘   blocos de 4 ms, sem alocar
```
`Som::abrir()` volta na hora com um `Option<Som>`; em `None`, o jogo segue mudo. Modo invisível (foto, robô, teste) não chama `abrir`. O que ainda não ficou pronto não toca: num PC de 6 núcleos, os efeitos levam meio segundo, a música pedida 1 s, e tudo de 2 a 3 s e 103 MB.

| Para | Chame | Detalhe |
|---|---|---|
| som curto | `som.tocar(Efeito::Golpe, 0.9, pan, 1.0)` | volume até 2, lado de -1 a 1, tom 1 = normal; sorteia a variante, nunca a mesma duas vezes seguidas |
| som que não para | `som.manter(0, Efeito::Motor, 0.6, pan, giro)` | vagas de 0 a 7; pode ser a cada quadro; volume 0 solta a vaga |
| fala inventada | `som.falar(voz, Humor::Feliz, 6, 1.0, pan)` | `Voz { tom, aspereza, velocidade, nasal }` é o timbre do personagem: tom 0.6 velho, 1.8 criança; 6 sílabas dão um segundo |
| lugar | `som.ambiente(Ambiente { mar: 0.7, vento: 0.2, ..Default::default() })` | cada camada de 0 a 1; anda sozinha até o alvo |
| música | `som.musica(Some(Musica::noite(0)))` | troca em 3 s; `None` cala. De `noite(0)` a `noite(3)` entra um músico por vez, sem recomeçar |
| ouvir por trás de algo | `som.abafar(1.0)` | 0 é claro, 1 é debaixo da asa da mariposa |
| botões do jogador | `som.volumes(geral, musica, efeitos, vozes)` | de 0 a 1, na escala do ouvido |

Tirando os botões do jogador, todo volume daqui é força linear: metade do número tira só 6 dB. Para soar com metade do volume, multiplique por 0,32, que são 10. Quanto soa uma camada do lugar: a `média` dela no laudo mais 20·log10(força).

Distância é com o jogo: volume menor e lado certo. Todo som seco já ganha a mesma sala curta na mesa.

## 2. O ciclo
```
cargo run -q -p som --example exportar                     lista o que já existe: olhe antes de criar
cargo run -q -p som --example exportar -- Golpe mar Noite  laudo no terminal; WAV e PNG em <target>/sons
    ... -- todos (uns 2 min) | partitura Noite | pesos Noite | solo Noite Flauta | banda Piano | vivo | medir
cargo test -q -p som --lib
```
Escreva numa frase o que acontece; exporte; conserte toda linha com `!`; abra o PNG e procure a frase nele; repita até uma rodada não mudar nada.

## 3. Um efeito novo
Nome na lista `Efeito` (`lib.rs`) e receita em `desenhar` (`efeitos.rs`). Só se o padrão não servir, no mesmo arquivo: `variantes` (4; de 8 a 10 no que toca toda hora), `volume` (-22,5 LUFS), `afinado` (se tem nota) e `laco` (se não para: a receita fecha a volta com `t.fecha(seg)`, como `Motor`). Para apagar um, tire da lista: o compilador mostra onde ele era usado. Comece copiando a receita mais parecida: pancada, `Dano`; metal, `Bloqueio`; passagem, `Golpe`; estouro, `Explosao`; nota, `Moeda`; magia, `Feitico`; bicho, `Relincho`; motor, `Motor`.

Exemplo rodado, um vidro que quebra. A frase: "a pedra bate, a placa estala inteira, e os cacos caem, juntos no começo e ralos no fim". Cada camada responde a uma pergunta. **Ataque** (até 20 ms): o que encostou em quê? **Corpo** (até 150 ms): de que é feito, e de que tamanho? **Rabo**: o que sobra?
```rust
        Vidro => {
            // O baque em quem levou, a placa que estala inteira, e os cacos: juntos no começo, ralos no fim.
            t.bate(0.0, 1.2, &[(210.0 * k, 0.9, 0.05), (640.0 * k, 0.8, 0.03)]);
            t.sopra(0.0, 0.10, |x| (6500.0 * k, 0.6, (-x / 0.018).exp()));
            let mut x = 0.0;
            while x < 0.8 {
                let (f, v) = (t.d.entre(2400.0, 7200.0) * k, t.d.entre(0.1, 0.5) * (1.0 - x));
                t.bate(x, 0.2, &[(f, v, 0.10), (f * 1.47, 0.6 * v, 0.06), (f * 2.09, 0.3 * v, 0.03)]);
                x += 0.006 * (1.0 + 5.0 * x) * 12f32.powf(t.d.f());
            }
        }
```
A primeira versão não tinha o baque e andava com `x += 0.05`. O laudo mostrou os dois erros: corpo 0% e meio 1% (som sem peso), e ataques em `0.05 0.09 0.15 0.19 0.25` (passo igual soa a metralhadora). Nesta, corpo e meio aparecem, os ataques se espalham e as variantes diferem 9 dB.

`k` vai de 0,9 a 1,13 conforme a variante e multiplica todo hertz: é o tamanho do objeto. Som comprido (`Onda`, `Rugido`, `Moinho`) muda também de desenho, com `[..][v % 3]`. Os pincéis, de `tela.rs`: o primeiro número é quando o gesto começa, `|x|` recebe os segundos dele, e `vol` só compara uma camada com a outra:
```rust
t.bate(x, ms, &[(hz, vol, seg)])            // pancada: 0.3 ms é duro, 4 ms é mole; `seg` é quanto cada modo dura
t.ressoa(x, &golpe, &modos)                 // o mesmo sem sorteio: nota certa (`Moeda`), lâmina tocada pelo ar (`Golpe`)
t.sopra(x, dur, |x| (hz, q, vol))           // ar numa faixa que anda: passagem, chiado, tecido
t.estronda(x, dur, |x| (hz, vol))           // massa de ar abaixo de um corte: explosão, onda, trovão
t.canta(x, dur, |x| (hz, vol))              // corpo macio cuja nota anda: pulo, queda, elástico
t.boca(x, dur, cabeca, |x| Boca { .. })     // garganta: 1 é adulto, 1.5 bicho miúdo, 0.6 fera
t.graos(x, dur, n, (de, ate), vol)          // folha, terra, papel: `n` grãos, mais juntos no meio
t.nota(x, Inst::Kalimba, midi, dur, forca)  // um músico da banda: prêmio e aviso
t.amassa(ganho); t.ecoa(t60, vol);          // engrossar e lugar grande: só pegam o que já está na tela
```
O material está nos modos (hertz, segundos). Madeira: `f, 2.4f, 4.6f, 7.3f`, de 0,08 a 0,014. Metal: de 380 a 5000 sem razão inteira, de 0,1 a 0,45. Pedra: de 330 a 3300, de 0,03 a 0,01. Carne e chão: de 80 a 220, de 0,05 a 0,12. As peças miúdas (`curva`, `degrau`, `mistura`, `golpe`, `bolha`, `Filtro`, `Polo`) estão em `base.rs`.

## 4. Uma camada de ambiente
Nome em `camadas!` (`lib.rs`) e uma `pub fn` de mesmo nome em `ambiente.rs`. É um laço de 12 a 31 s, e tudo nele dá voltas inteiras: ruído entra por `l.ruido`, que funde o fim no começo; ondulação, só `rajada(x, fase)` ou ciclos inteiros; acontecimento, por `l.cola`, que passa do fim para o começo. Exemplo rodado, dentro de um trem:
```rust
pub fn trem() -> Vec<i16> {
    let mut l = Laco::novo(16.0, 14);
    // O trilho ronca, o ar assobia na fresta em ondas que dão voltas inteiras, e a parede come o agudo.
    let (mut trilho, mut fresta, mut parede) = (Filtro::novo(110.0, 0.7, FS), Filtro::novo(900.0, 2.0, FS), Polo::novo(800.0, FS));
    l.ruido(|r, x| parede.baixa(trilho.faixa(r) * 0.4 + fresta.faixa(r) * 0.12 * rajada(x, 0.6)));
    // As rodas na emenda dos trilhos: sempre o mesmo desenho, dez vezes por volta.
    for vez in 0..10 {
        for (t, v) in [(0.0, 1.0), (0.13, 0.7), (0.62, 0.9), (0.75, 0.6)] {
            let mut s = vec![0.0; (0.2 * FS) as usize];
            let g = golpe(2.5, 0.4, &mut l.d, FS);
            ressoar(&mut s, &g, &[(74.0, 0.35, 0.10), (182.0, 0.4, 0.07), (530.0, 0.5, 0.05), (1450.0, 0.12, 0.02)], FS);
            l.cola(vez as f32 * 1.6 + t, &s, 1.4 * v);
        }
    }
    l.fechar(-28.0)
}
```
Três rodadas. Na 1ª, sem a `parede`, o retrato era uma nuvem sem linha vertical: o chiado cobria as rodas. Na 2ª, `! some em caixa pequena: perde 11 dB`: só havia modo grave, e o de 530 Hz subiu de 0,2 para 0,5. Na 3ª, -7,6 dB, emenda 0,49, nenhum `!`.

Para o que vem de longe: `l.efeito(t, Efeito::Trovao, variante, corte, vol)`, `l.fala(t, corte, vol)` e `l.longe(t60, eco)`, que ecoa o que já está no laço (o que é perto entra depois). A mesa toca o laço em dois pontos, um para cada ouvido: acontecimento único (buzina, sino) se ouve duas vezes por volta.

## 5. Uma música
Nome em `Musica` (`lib.rs`); em `musicas.rs`, a função, uma linha em `peca` e uma em `tom`. Escreve-se sempre em sol maior ou mi menor, e `tom` diz quantos semitons acima soa: é por ele que os efeitos afinados acompanham. De 30 s a 3 min (8 MB por minuto). A notação:
```
| separa compassos      espaço divide o compasso em partes iguais      A/B divide a parte ao meio
G4 nota pelo nome       - segura       . silêncio       + juntas       ' curta   ! forte   ? fraca   ~ escorrega
b baixo do acorde       f a quinta     1 2 3 4 vozes    * ^ batidas    x o O toques da percussão
acordes: G Gm Gsus2 Gsus4 Gdim G6 Gm6 G7 Gm7 GM7 G9 GM9 Gm9 Gm7b5 G/B
```
Exemplo rodado, a música de uma loja (com `Musica::Loja => 3.0` em `tom`):
```rust
/// Loja: conversa de balcão. A marimba canta a assinatura, o piano elétrico responde nos buracos.
fn loja() -> Peca {
    let mut p = Peca::nova("Balcão", 4.0, 104.0, tom(Musica::Loja), 3.1);
    p.balanco(1.0, 0.58);
    p.canal(Marimba, -4.0, 0.25, 0.30).canal(Eletrico, -5.0, -0.30, 0.25).canal(Baixo, -2.0, 0.0, 0.05).canal(Ganza, -14.0, 0.40, 0.10).canal(Estalo, -9.0, -0.35, 0.30);
    let a = ("G6 | Em7 | Am7 | D7 | G6 | Em7 | Am7 D7 | G6", "G4 - D5 - | E5 - B4 - | C5/D5 E5 - C5 | A4 - - . | G4 - D5 - | E5 - G5 - | E5 D5/C5 A4 F#4 | G4 - - .");
    let b = ("CM7 | Bm7 | Am7 | G6 | CM7 | Bm7 | Am7 | D7", "E5/G5 - - E5 | D5/F#5 - - D5 | C5/E5 - C5/A4 - | B4 - - . | E5/G5 - - E5 | D5/F#5 - - D5 | C5/B4 A4 C5 E5 | F#5 - A5 -");
    for (acordes, canto) in [a, b] {
        p.parte(acordes);
        p.toca(Marimba, 0.85, canto);
        p.toca(Eletrico, 0.5, ". 1+2+3+4' . . . 1+2+3+4' . 1+2+3+4'");
        p.toca(Baixo, 0.8, "b . . f b . f .");
        p.toca(Ganza, 0.6, "x? x x! x x? x x! x");
        p.toca(Estalo, 0.6, ". x . x");
    }
    p
}
```
A ordem de escrever: oito acordes, o último chamando o primeiro (`D7` pede `G`); a assinatura nos dois primeiros compassos; uma resposta que descansa em nota do acorde; o baixo, com `b` no tempo 1; o acompanhamento nos buracos do canto; a percussão por último. A segunda parte começa em outro acorde (`CM7`) e canta mais agudo.

`canal` é instrumento, dB, lado e quanto vai para a sala; o texto curto se repete até encher a parte. `pesos Loja` disse -26,1 LUFS com volume -3; com 3,1 deu -20,0. A marimba, que canta, ficou 1,3 dB acima do segundo (de 1 a 3 é bom). `partitura Loja` mostra cada compasso como soa, e o teste `toda_peca_esta_bem_escrita` acusa nota solta, grave embolado e nota que o instrumento não alcança.

O que faz um laço não cansar, e está em `noite()`: a cada parte alguém entra ou sai; a melodia cala mais do que canta; nenhuma cadência fecha de vez; no meio, uma parte sem bateria. Cada um na sua região: baixo abaixo do dó 3, acordes do ré 3 ao mi 5, melodia por cima, e quem acompanha responde nos buracos dela.

## 6. A identidade do jogo
Decida antes da primeira nota e escreva no topo de `musicas.rs`. As três peças de exemplo têm bandas diferentes só para mostrar alcance.
1. **Banda**: de 3 a 5 instrumentos, e um deles canta em toda peça. `banda` mede todos e mostra a faixa de cada um.
2. **Escala**: uma família. Em sol e mi, basta trocar uma nota: lídio (sonho, espaço) é dó#, com G e A; mixolídio (estrada, feira) é fá natural, com G e F; menor harmônica (suspense) é ré#, com Em e B7; dórico (noite, medieval) é dó#, com Em e A; frígio (deserto, terror) é fá natural, com Em e F.
3. **Assinatura**: quatro notas com um salto que se reconheça. Mude `ASSINATURA`, e `Vitoria` e `Derrota` mudam junto; nas peças as notas estão no texto, e o teste `a_assinatura_volta_em_toda_peca` diz qual ainda não a canta.
4. **Prêmios**: os efeitos com nota usam `PENTA`, `Kalimba` e `Caixinha` (`efeitos.rs`). Passe para um instrumento da sua banda.

A mesma assinatura muda de sentido: no título, inteira e à vontade no instrumento que canta; no jogo, uma vez, de longe, na parte sem bateria; no perigo, uma nota por compasso nos metais, sobre a descida `Em D C B7`; na vitória, correndo, com a última uma oitava acima; na derrota, uma oitava abaixo, lenta, sobre mi menor.

## 7. Julgar sem ouvir
| No laudo | Efeito | Camada | Música | Fora disso |
|---|---|---|---|---|
| `real`, pico em dB | até -6 | até -7 | de -4 a -3 | acima de -1 estoura |
| `forte`, LUFS do auge | passo -33, botão -28, prêmio -24, padrão -22,5, tiro -18, explosão -16 | | | quem manda é `volume`, não a receita |
| `média`, LUFS | | de -24 (tempestade) a -36 (grilos) | -20, folga de 1 | acerte em `fechar` ou em `Peca::nova` |
| equilíbrio | `corpo` e `meio` em 0% é som sem peso | | `corpo` 15 a 30%, `meio` 60 a 80% | `corpo` demais embola, `brilho` demais cansa |
| `sem grave` | acima de -8 dB | acima de -8 dB | acima de -4 dB | some em celular e notebook |
| `emenda` | até 1 | até 1 | até 1 | estala a cada volta |
| `lados` | | | de 0,4 a 0,85 | 1 é mono |

No retrato o tempo anda para a direita, o agudo fica em cima e o claro é forte. Linha vertical é pancada; horizontal, coisa que canta; inclinada, nota que anda; nuvem, ruído; cunha que afina para a direita, som que morre como se deve; borda reta à direita, som cortado. Traço laranja é a nota ouvida, risquinho é ataque.

| Defeito | Causa | Conserto |
|---|---|---|
| `! some em caixa pequena` | só há modo abaixo de 200 Hz | outro modo a 2,3 vezes a nota, ou em 500 Hz |
| `! atrasado` (`antes` acima de 50 ms) | `graos` é mais denso no meio, `sino` começa em zero | uma camada com ataque em 0 |
| `! parecidas demais` (menos de 1,5 dB) | só o ruído muda | mudar `k`, a quantidade e o desenho |
| ataques em passo igual | pausa fixa entre os grãos | pausa sorteada na razão: `0.006 * 12f32.powf(t.d.f())` |
| nuvem clara por cima das linhas | chiado demais | `Polo` de 800 a 2000 Hz no ruído, acontecimento mais forte |
| coluna escura no meio do laço | começos sorteados à toa | um começo por fatia da volta, como em `multidao` |
| pico em -6,6 e `forte` abaixo do pedido | pancada curta demais bate no teto | corpo mais comprido, não mais volume |
| `força` igual do começo ao fim da peça | todos tocam sempre | tire a bateria numa parte: `Perigo` cai de -19 para -31 e volta |

O laudo não sabe se o som combina com a cena. No jogo de verdade, `node ferramentas/ouvir.mjs <cena do robô>` filma a cena, sem tocar nada, e diz quantos dB cada acontecimento passa da música e do ambiente: aviso que o jogador precisa perceber pede uns 10. Sem o jogo, `vivo` mistura meio minuto pela mesa; a cena dele está em `examples/exportar/main.rs`. O pico fica em -2 dB.

## 8. Armadilhas
- `tocar` é por acontecimento, não por quadro. Cabem 42 sons e 6 falas ao mesmo tempo. Cinco golpes no mesmo quadro passam limpos; vinte fazem o limitador abaixar tudo, música inclusive, em 6 dB.
- Efeito com nota fora de `afinado` desafina assim que a música não está em sol.
- A semente sai do nome: renomear um efeito sorteia variantes novas. Exporte de novo.
- `manter` só emenda sem costura o que está em `laco`, e a vaga não se solta sozinha: quem morre pede volume 0.
- Músicas que se alternam (`Noite` e `Perigo`) ficam no mesmo `tom`: durante a troca as duas soam juntas.
- Compilado com `opt-level = 0`, tudo leva 20 s para ficar pronto em vez de 3. Mantenha ao menos 1 no `[profile.dev]` do `Cargo.toml` da raiz.
