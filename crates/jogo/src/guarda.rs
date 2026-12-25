//! O que fica em disco: a pasta do jogo, a partida, as opções e o que já foi esculpido.
use crate::sistema::{PROGRAMA, avisar, pasta_do_jogador};
use painel::{Opcoes, Resumo};
use simula::Partida;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread::JoinHandle;

/// `dados` ao lado do programa ou, se ali não der para gravar, na pasta do usuário.
pub fn pasta() -> &'static Path {
    static P: OnceLock<PathBuf> = OnceLock::new();
    P.get_or_init(|| {
        if cfg!(test) {
            // Teste nunca encosta na pasta de verdade.
            let p = std::env::temp_dir().join(format!("{PROGRAMA}-teste-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&p);
            return p;
        }
        let serve = |p: &Path| {
            let teste = p.join(".teste");
            let ok = std::fs::create_dir_all(p).is_ok() && std::fs::write(&teste, b"ok").is_ok();
            let _ = std::fs::remove_file(teste);
            ok
        };
        let ao_lado = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("dados")));
        let onde: Vec<PathBuf> = ao_lado.into_iter().chain(pasta_do_jogador()).chain([std::env::temp_dir().join(PROGRAMA)]).collect();
        let p = onde.iter().find(|p| serve(p)).unwrap_or(&onde[onde.len() - 1]).clone();
        trazer(&onde, &p);
        p
    })
}
/// Quando a permissão muda (outro lugar, administrador), a pasta escolhida muda junto, e a partida vai atrás dela. Só não passa por
/// cima de outra partida: pode ser de outra pessoa.
fn trazer(onde: &[PathBuf], p: &Path) {
    let quando = |d: &Path| std::fs::metadata(d.join(PARTIDA)).and_then(|m| m.modified()).ok();
    let qual = |d: &Path| std::fs::read_to_string(d.join(PARTIDA)).ok().and_then(|t| Partida::abrir(&t).ok()).map(|p| p.semente);
    let Some(de) = onde.iter().max_by_key(|d| quando(d)).filter(|d| quando(d) > quando(p)) else { return };
    if quando(p).is_some() && qual(de) != qual(p) {
        return;
    }
    for nome in [PARTIDA, ONTEM, OPCOES] {
        if let Ok(d) = std::fs::read(de.join(nome)) {
            let _ = motor::texturas::gravar(&p.join(nome), &d);
        }
    }
}

fn gravar(nome: &str, texto: &str) -> std::io::Result<()> {
    motor::texturas::gravar(&pasta().join(nome), texto.as_bytes())
}

/// Só uma cópia do jogo por pasta: duas gravariam a mesma partida, uma por cima da outra. O sistema solta a
/// trava sozinho quando o programa acaba. `None` = já há outra aberta.
pub fn trancar() -> Option<Option<File>> {
    let f = File::options().create(true).write(true).truncate(false).open(pasta().join(".aberto")).ok();
    match f.as_ref().map(File::try_lock) {
        Some(Err(std::fs::TryLockError::WouldBlock)) => None,
        _ => Some(f),
    }
}

const PARTIDA: &str = "partida.json";
/// A partida do amanhecer anterior, para o dia em que a de hoje não abrir.
const ONTEM: &str = "partida-ontem.json";
const OPCOES: &str = "opcoes.json";

/// Grava em outro fio, porque o disco pode demorar. `amanheceu` guarda antes a de ontem.
pub fn gravar_partida(p: &Partida, amanheceu: bool) -> JoinHandle<Result<(), String>> {
    let texto = p.salvar();
    std::thread::spawn(move || {
        // Só a que abre vira a de ontem: uma estragada passaria por cima da única boa.
        if amanheceu && std::fs::read_to_string(pasta().join(PARTIDA)).is_ok_and(|t| Partida::abrir(&t).is_ok()) {
            let _ = std::fs::copy(pasta().join(PARTIDA), pasta().join(ONTEM));
        }
        // O sistema põe um "(os error 5)" no fim da frase, que não diz nada a quem joga.
        gravar(PARTIDA, &texto).map_err(|e| e.to_string().split(" (os error").next().unwrap_or_default().to_string())
    })
}
/// `None` se não há partida; `Err` se nem a de hoje nem a de ontem abrem. O `bool` diz se a que abriu é a de ontem.
pub fn abrir_partida() -> Option<Result<(Partida, bool), String>> {
    let mut erro = None;
    for nome in [PARTIDA, ONTEM] {
        let Ok(t) = std::fs::read(pasta().join(nome)) else { continue };
        match Partida::abrir(&String::from_utf8_lossy(&t)) {
            Ok(p) => return Some(Ok((p, nome == ONTEM))),
            Err(e) => erro = erro.or(Some(Err(e))),
        }
    }
    erro
}
/// Jogo novo não apaga o antigo: ele e a cópia de ontem ficam guardados com outro nome.
pub fn aposentar_partida() {
    for nome in [ONTEM, PARTIDA] {
        if let Some(livre) = (1..).map(|k| pasta().join(format!("partida-anterior-{k}.json"))).find(|p| !p.exists()) {
            let _ = std::fs::rename(pasta().join(nome), livre);
        }
    }
}
/// O que o título mostra da partida guardada. Se nenhuma cópia abre, o jogador fica sabendo.
pub fn resumo() -> Option<Resumo> {
    match abrir_partida()? {
        Ok((p, _)) => Some(Resumo::de(&p)),
        Err(e) => {
            avisar(&format!("O jogo guardado não abriu: {e}.\n\nO arquivo continua em {}. Começar um jogo novo não apaga ele.", pasta().join(PARTIDA).display()));
            None
        }
    }
}

/// `None` = primeira vez que o jogo abre.
pub fn opcoes() -> Option<Opcoes> {
    std::fs::read_to_string(pasta().join(OPCOES)).ok().and_then(|t| serde_json::from_str(&t).ok()).map(Opcoes::no_limite)
}
pub fn gravar_opcoes(o: &Opcoes) {
    if let Ok(t) = serde_json::to_string_pretty(o) {
        let _ = gravar(OPCOES, &t);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn partida_estragada_cai_na_de_ontem_e_nada_se_perde() {
        let mut p = Partida::nova(1);
        let noite = || abrir_partida().map(|r| r.map(|(p, ontem)| (p.noite, ontem)).ok());
        assert_eq!(noite(), None);
        for n in [1, 2] {
            p.noite = n;
            gravar_partida(&p, true).join().unwrap().unwrap();
        }
        assert_eq!(noite(), Some(Some((2, false))));
        assert_eq!(resumo(), Some(Resumo { noite: 3, lanternas: 3 }));
        std::fs::write(pasta().join(PARTIDA), "{\"noite\":").unwrap();
        assert_eq!(noite(), Some(Some((1, true))), "abre a de ontem e diz que é ela");
        // Amanhece com a de hoje estragada e o disco recusa a nova: a de ontem, a única que abre, continua lá.
        let trancada = |sim| {
            let hoje = pasta().join(PARTIDA);
            let mut a = std::fs::metadata(&hoje).unwrap().permissions();
            a.set_readonly(sim);
            std::fs::set_permissions(hoje, a).unwrap();
        };
        trancada(true);
        let _ = gravar_partida(&p, true).join();
        trancada(false);
        assert!(matches!(noite(), Some(Some(_))), "não sobrou partida que abra");
        std::fs::write(pasta().join(PARTIDA), "{\"noite\":").unwrap();
        std::fs::write(pasta().join(ONTEM), "").unwrap();
        assert_eq!(noite(), Some(None));
        aposentar_partida();
        assert_eq!(noite(), None);
        assert_eq!(std::fs::read_to_string(pasta().join("partida-anterior-2.json")).unwrap(), "{\"noite\":");
        // Segunda cópia aberta: a trava só solta quando a primeira fecha.
        let trava = trancar();
        assert!(trava.as_ref().is_some_and(Option::is_some) && trancar().is_none());
        drop(trava);
        assert!(trancar().is_some());
        std::fs::remove_dir_all(pasta()).unwrap();
    }

    #[test]
    fn a_partida_vai_atras_da_pasta_e_nao_passa_por_cima_de_outra() {
        let raiz = std::env::temp_dir().join(format!("{PROGRAMA}-teste-pastas-{}", std::process::id()));
        let onde = ["ao-lado", "do-jogador"].map(|n| raiz.join(n));
        onde.iter().for_each(|d| std::fs::create_dir_all(d).unwrap());
        let poe = |k: usize, semente, dia, ha| {
            let p = Partida { noite: dia, ..Partida::nova(semente) };
            let mut f = File::create(onde[k].join(PARTIDA)).unwrap();
            std::io::Write::write_all(&mut f, p.salvar().as_bytes()).unwrap();
            f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(ha)).unwrap();
        };
        let dia = |k: usize| Partida::abrir(&std::fs::read_to_string(onde[k].join(PARTIDA)).unwrap()).unwrap().noite;
        // A pasta ao lado do programa deixou de aceitar gravação.
        poe(0, 7, 5, 60);
        trazer(&onde, &onde[1]);
        assert_eq!(dia(1), 5);
        // Jogou mais, e ela voltou a aceitar.
        poe(1, 7, 9, 30);
        trazer(&onde, &onde[0]);
        assert_eq!(dia(0), 9);
        // A velha não volta por cima da nova, nem a de outra pessoa, por mais nova que seja.
        poe(1, 7, 2, 90);
        trazer(&onde, &onde[0]);
        poe(0, 7, 9, 30);
        poe(1, 8, 3, 0);
        trazer(&onde, &onde[0]);
        assert_eq!(dia(0), 9);
        std::fs::remove_dir_all(raiz).unwrap();
    }
}
