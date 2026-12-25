//! Catálogo das peças prontas da Forja, para conferir uma a uma.
use forja::prelude::*;
use std::f32::consts::TAU;

fn m(nome: &'static str, malha: Malha) -> Modelo {
    Modelo::novo(nome, malha).acabar(0.25, 0.8)
}

fn main() {
    vitrine::rodar(&[
        ("tabua", || m("tabua", tabua(2.4, 0.5, 0.09, cor::MADEIRA, 3).mover(0.0, 0.05, 0.0).com(tabua(2.2, 0.4, 0.09, cor::MADEIRA_CINZA, 5).girar_y(35.0).mover(0.0, 0.15, 0.2)))),
        ("tora", || m("tora", tora(vec3(-1.2, 0.3, 0.0), vec3(1.2, 0.3, 0.1), 0.3, 4).com(tora(vec3(-1.0, 0.28, 0.6), vec3(1.0, 0.28, 0.55), 0.26, 9)))),
        ("remendo", || m("remendo", remendo(1.0, 0.8, Mat::Linho, cor::LINHO, cor::LINHA, 1).mover(0.0, 0.5, 0.0))),
        ("corda", || m("corda", corda(&pendurada(vec3(-1.0, 1.0, 0.0), vec3(1.0, 1.0, 0.0), 0.6, 20), 0.06, cor::LINHO))),
        ("botao", || m("botao", botao(0.6, 4, cor::PETROLEO).mover(0.0, 0.6, 0.0))),
        ("engrenagem", || m("engrenagem", engrenagem(0.8, 12, 0.14, cor::LATAO).mover(0.0, 0.8, 0.0))),
        ("escada", || m("escada", escada(2.4, 0.7, 6, 6).girar_x(-14.0))),
        ("telhado", || {
            let f = |u: f32, v: f32| {
                let a = -u * TAU;
                vec3(a.cos() * (0.1 + v * 1.4), 1.9 - v * 1.1 - v * v * 0.2, a.sin() * (0.1 + v * 1.4))
            };
            m("telhado", escamas(f, 6, 0.36, &[cor::FERRUGEM, cor::PANO_MOSTARDA], 7, |c, s| telha(0.40, 0.52, 0.05, Mat::Barro, c, s)))
        }),
        ("pedra", || m("pedra", pedra(vec3(1.4, 0.9, 1.1), 8).com(pedra(vec3(0.6, 0.4, 0.5), 3).mover(0.9, 0.0, 0.6)))),
        ("cogumelo", || m("cogumelo", cogumelo(1.4, 0.7, 0.7, cor::TELHA, true, 9).com(cogumelo(0.8, 0.35, 0.2, cor::CREME, false, 2).mover(0.7, 0.0, 0.5)))),
        ("janela", || m("janela", janela(0.6, cor::MADEIRA_CLARA, 10).mover(0.0, 0.8, 0.0)).luz(vec3(0.0, 0.8, 0.5), cor::LUZ_QUENTE, 4.0, 2.0, 0.0)),
        ("porta", || m("porta", porta(1.1, 1.8, cor::PETROLEO, cor::MADEIRA, 11))),
        ("folha", || m("folha", folha(2.0, 0.9, 0.3, 40.0, 10).pintar(Mat::Folha, cor::FOLHA).dois_lados().mover(0.0, 0.8, 0.0))),
    ]);
}
