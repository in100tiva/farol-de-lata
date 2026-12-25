//! O programa: abre a janela e junta simulação, modelos, câmera, interface e som. O mapa do código está em
//! `docs/mapa-do-codigo.md`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acervo;
mod atores;
mod camera;
mod cenario;
mod efeitos;
mod entrada;
mod figuras;
mod filme;
mod guarda;
mod icone;
mod janela;
mod jogo;
mod prova;
mod sistema;
mod sons;
mod titulo;

use sistema::avisar;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(r) = prova::rodar(&args) {
        if let Err(e) = r {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    std::panic::set_hook(Box::new(|e| {
        let arq = guarda::pasta().join("erro.txt");
        let _ = std::fs::write(&arq, format!("{e}\n"));
        avisar(&format!("O jogo parou por um defeito. A partida está salva até a última gravação.\n\nO detalhe ficou em {}", arq.display()));
    }));
    let Some(_trava) = guarda::trancar() else { return avisar("O jogo já está aberto. Se não há janela dele, ele ainda está se fechando: espere uns segundos e abra de novo.") };
    if let Err(e) = janela::rodar(None) {
        avisar(&format!("Não deu para abrir o jogo: {e}"));
        std::process::exit(1);
    }
}
