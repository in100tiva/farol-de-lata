//! Fotos sem janela: `-- <nome>`, `-- todos` ou `-- gramado` (o mato miúdo semeado como no jogo).
fn main() {
    if std::env::args().nth(1).as_deref() == Some("gramado") {
        vitrine::gramado("pecas", &pecas::MIUDO.iter().map(|(n, f, d)| (*n, f(), *d)).collect::<Vec<_>>(), 10.0);
    } else {
        vitrine::rodar(pecas::CATALOGO);
    }
}
