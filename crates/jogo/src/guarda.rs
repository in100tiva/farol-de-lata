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
        if onde.last() == Some(&p) {
            // Só sobrou a pasta temporária, que o sistema esvazia.
            avisar("O jogo não consegue gravar na pasta dele: o disco pode estar cheio ou protegido. O que você jogar agora pode se perder quando o jogo fechar.\n\nSe você já tinha um jogo guardado nessa pasta, ele continua lá e volta quando der para gravar ali.");
        }
        p
    })
}
/// Quando a permissão muda (outro lugar, administrador), a pasta escolhida muda junto, e a partida vai atrás dela. Só não passa por
/// cima de outra partida: pode ser de outra pessoa.
fn trazer(onde: &[PathBuf], p: &Path) {
    let quando = |d: &Path| std::fs::metadata(d.join(PARTIDA)).and_then(|m| m.modified()).ok();
    // Se a de hoje sumiu ou estragou, a de ontem diz de quem é a pasta e quanto se jogou.
    let que = |d: &Path| qual(&d.join(PARTIDA)).or_else(|| qual(&d.join(ONTEM)));
    let serve = |d: &&PathBuf| match que(p) {
        // Só a mesma partida, e se lá se jogou mais. A data engana (relógio errado, duas cópias abertas) e só serve de desempate. Pasta
        // sem a de hoje fica de fora: a de ontem dela viria de novo a cada abertura.
        Some(a) => quando(d).and(que(d)).is_some_and(|b| b.0 == a.0 && (b.1, quando(d)) > (a.1, quando(p))),
        // Nada daqui abre, e não se sabe de quem era: entra uma que abra, se for mais nova. Pasta vazia, na falta de outra, recebe até
        // a estragada, para o jogo avisar.
        None => quando(d) > quando(p) && (quando(p).is_none() && !p.join(ONTEM).exists() || que(d).is_some()),
    };
    // Uma volta para cada outra pasta. Entra a mais nova das que servem e abrem e, se a que sobrou tem mais jogo, entra por cima. Quando nada
    // daqui abria, é a primeira volta que diz de quem é a partida.
    for _ in 1..onde.len() {
        let Some(de) = onde.iter().filter(serve).max_by_key(|d| (que(d).is_some(), quando(d))) else { return };
        let copia = |nome: &str| std::fs::read(de.join(nome)).and_then(|d| motor::texturas::gravar(&p.join(nome), &d)).is_ok();
        // O daqui que não pode sumir sai com outro nome. Se não sai, nada vem por cima, nem quando ele se solta agora e se vê que tem mais jogo.
        let livre = |nome: &str| livra(&p.join(nome), que(de).map(|b| b.0)).is_ok_and(|la| la <= que(de));
        let vem = |nome: &str| std::fs::read(de.join(nome)).is_ok() && livre(nome) && copia(nome);
        // A que abre vem primeiro. Se ela não couber, mais nada vem: sozinha, a estragada tomaria o lugar da boa daqui.
        let [uma, outra] = if qual(&de.join(PARTIDA)).is_none() && que(de).is_some() { [ONTEM, PARTIDA] } else { [PARTIDA, ONTEM] };
        if vem(uma) {
            vem(outra);
            // Só a de ontem veio: a de hoje daqui, menos jogada, ficaria na frente dela.
            if que(p) < que(de) {
                let _ = aposentar(&p.join(PARTIDA));
            }
            copia(OPCOES);
        }
    }
}
/// Que partida é e quanto se jogou dela: a noite e as derrotas nela só andam para a frente. A peça da manhã não conta: quem refez a mesma
/// noite perderia as lanternas de agora para as de antes.
type Conta = (u64, (usize, u32));
/// Aqui nada pode entrar em pânico: o aviso de erro pede a pasta, que ainda está sendo escolhida, e o jogo travaria.
fn qual(arq: &Path) -> Option<Conta> {
    Partida::abrir(&ler(arq).ok()??).ok().map(|p| conta(&p))
}
fn conta(p: &Partida) -> Conta {
    (p.semente, (p.noite, p.derrotas))
}

/// O texto do arquivo, ou `None` se não há arquivo. O que está lá e não se deixa ler (outro programa segura, falta permissão, só existe na
/// nuvem) é `Err`: pode ser uma partida boa, e nada passa por cima dela.
fn ler(arq: &Path) -> std::io::Result<Option<String>> {
    match std::fs::read(arq) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        // Um byte estragado não impede de ler: quem diz se a partida abre é `Partida::abrir`.
        t => t.map(|t| Some(String::from_utf8_lossy(&t).into_owned())),
    }
}
/// A frase do sistema, sem o "(os error 5)", que não diz nada a quem joga, e sem o ponto: quem avisa põe o seu.
pub fn frase(e: std::io::Error) -> String {
    e.to_string().split(" (os error").next().unwrap_or_default().trim_end_matches('.').to_string()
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
    let (texto, esta) = (p.salvar(), conta(p));
    std::thread::spawn(move || {
        let [hoje, ontem] = [PARTIDA, ONTEM].map(|nome| pasta().join(nome));
        // Seguiu-se da de ontem, e não se passou de noite desde ela: a de hoje, que não se deixa ler, nem sai do lugar, e abre quando se soltar. A
        // peça comprada nesse meio-tempo vai para a de ontem.
        if ler(&hoje).is_err() && qual(&ontem) == Some(esta) {
            return gravar(ONTEM, &texto).map_err(frase);
        }
        // Arquivo preso se solta sozinho. Sem permissão, não: a pessoa precisa saber o que mover.
        let la = livra(&hoje, Some(esta.0)).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => format!("{}. Mova o {PARTIDA} para outra pasta", frase(e)),
            _ => frase(e),
        })?;
        // Esta mesma, mais adiante: não se deixou ler em "Continuar", e se seguiu da de ontem. Fica ela, e é ela que abre na próxima vez.
        if la.is_some_and(|la| la.1 > esta.1) {
            return Ok(());
        }
        // A de ontem de outra partida sai já: abriria no lugar desta.
        if qual(&ontem).is_some_and(|la| la.0 != esta.0) {
            let _ = aposentar(&ontem);
        }
        // Só a que abre vira a de ontem: uma estragada passaria por cima da única boa.
        if amanheceu && la.is_some() && livra(&ontem, Some(esta.0)).is_ok() {
            let _ = std::fs::copy(&hoje, &ontem);
        }
        gravar(PARTIDA, &texto).map_err(frase)
    })
}
/// `None` se não há partida; `Err` se há e nem a de hoje nem a de ontem abrem. O `bool` diz se a que abriu é a de ontem.
pub fn abrir_partida() -> Option<Result<(Partida, bool), String>> {
    let mut erro = None;
    for nome in [PARTIDA, ONTEM] {
        match ler(&pasta().join(nome)).map_err(frase).and_then(|t| t.map(|t| Partida::abrir(&t)).transpose()) {
            Ok(Some(p)) => return Some(Ok((p, nome == ONTEM))),
            Ok(None) => {}
            Err(e) => erro = erro.or(Some(Err(e))),
        }
    }
    erro
}
/// Jogo novo não apaga o antigo: ele e a cópia de ontem ficam guardados com outro nome.
pub fn aposentar_partida() {
    for nome in [ONTEM, PARTIDA] {
        // Se não deu, quem gravar tenta de novo.
        let _ = aposentar(&pasta().join(nome));
    }
}
/// Deixa `arq` livre para a partida `esta`, e diz quanto se jogou da que já está lá. Outra partida sai com outro nome, em vez de sumir, e
/// também o que não se deixa ler: pode ser outra. Com `Err` ela não saiu, e nada pode passar por cima.
fn livra(arq: &Path, esta: Option<u64>) -> std::io::Result<Option<Conta>> {
    match ler(arq).map(|t| t.and_then(|t| Partida::abrir(&t).ok()).map(|p| conta(&p))) {
        Ok(la) if la.is_none_or(|la| Some(la.0) == esta) => Ok(la),
        _ => aposentar(arq).map(|()| None),
    }
}
fn aposentar(de: &Path) -> std::io::Result<()> {
    let livre = (1..).map(|k| de.with_file_name(format!("partida-anterior-{k}.json"))).find(|p| !p.exists()).unwrap_or_default();
    // Arquivo que outro programa está lendo não troca de nome, mas se deixa copiar.
    std::fs::rename(de, &livre).or_else(|_| std::fs::copy(de, &livre).map(|_| ()))
}
/// O que o título mostra da partida guardada. Se nenhuma cópia abre, o jogador fica sabendo.
pub fn resumo() -> Option<Resumo> {
    match abrir_partida()? {
        Ok((p, _)) => Some(Resumo::de(&p)),
        Err(e) => {
            nao_abriu(&e);
            None
        }
    }
}
/// A caixa que diz por que não há como continuar, e que nada foi apagado.
pub fn nao_abriu(e: &str) {
    avisar(&format!("O jogo guardado não abriu: {e}.\n\nSe outro programa está usando o arquivo, feche o jogo e abra de novo daqui a pouco.\n\nEle continua na pasta {}. Começar um jogo novo não apaga ele: só troca o nome do arquivo para partida-anterior.", pasta().display()));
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
    use simula::Mundo;
    use std::time::{Duration, SystemTime};

    /// Deixa só o sistema mexer no arquivo, ou devolve a permissão da pasta. Assim ele não se lê nem muda de nome, mas o Windows ainda troca
    /// outro por cima, pela permissão da pasta.
    #[cfg(windows)]
    fn negar(arq: &Path, sim: bool) {
        let como: &[&str] = if sim { &["/inheritance:r", "/grant:r", "*S-1-5-18:F"] } else { &["/reset"] };
        assert!(std::process::Command::new("icacls").arg(arq).args(como).output().unwrap().status.success());
    }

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
        // Amanhece com a de hoje estragada e o disco recusa a nova, porque há uma pasta com o nome do arquivo novo: a de ontem, a única que
        // abre, continua lá.
        let muro = pasta().join("partida.json.tmp");
        std::fs::create_dir(&muro).unwrap();
        assert!(gravar_partida(&p, true).join().unwrap().is_err());
        std::fs::remove_dir(&muro).unwrap();
        assert!(matches!(noite(), Some(Some(_))), "não sobrou partida que abra");
        std::fs::write(pasta().join(ONTEM), "").unwrap();
        assert_eq!(noite(), Some(None));
        aposentar_partida();
        assert_eq!(noite(), None);
        assert_eq!(std::fs::read_to_string(pasta().join("partida-anterior-2.json")).unwrap(), "{\"noite\":");
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            gravar_partida(&p, false).join().unwrap().unwrap();
            // Um antivírus lendo o arquivo: os outros também leem, e ninguém troca o nome dele.
            let _preso = File::options().read(true).share_mode(1).open(pasta().join(PARTIDA)).unwrap();
            aposentar_partida();
            assert!(pasta().join("partida-anterior-3.json").exists());
        }
        // Ficou no lugar a mesma partida mais adiante: é ela que continua, com a de ontem dela. Se ficou outra, as duas saem com outro nome.
        // Gravar de novo a de agora não guarda nada.
        let de = |semente, noite| Partida { noite, ..Partida::nova(semente) };
        for (semente, n, abre, ontem) in [(2, 8, 8, false), (2, 12, 12, true), (2, 11, 12, true), (3, 20, 20, false), (3, 20, 20, false)] {
            gravar_partida(&de(semente, n), n == 12).join().unwrap().unwrap();
            assert_eq!((noite(), pasta().join(ONTEM).exists()), (Some(Some((abre, false))), ontem));
        }
        let mut ha: Vec<_> = std::fs::read_dir(pasta()).unwrap().filter_map(|a| qual(&a.unwrap().path())).map(|q| (q.0, q.1.0)).filter(|q| q.0 > 1).collect();
        ha.sort();
        assert_eq!(ha, [(2, 8), (2, 12), (3, 20)]);
        // A mesma noite, refeita a partir da de ontem: vale a de agora, mesmo que a do disco já tivesse a peça da manhã.
        for comprou in [true, false] {
            gravar_partida(&Partida { comprou, ..de(3, 20) }, true).join().unwrap().unwrap();
            assert_eq!(abrir_partida().unwrap().map(|(p, _)| p.comprou), Ok(comprou));
        }
        // Outra partida, com um byte que o disco estragou: ainda abre, e nem por isso some.
        let ainda = |t: &[u8]| std::fs::read_dir(pasta()).unwrap().any(|a| std::fs::read(a.unwrap().path()).is_ok_and(|la| la == t));
        let mut torta = de(4, 3).salvar().into_bytes();
        torta.splice(1..1, *b"\"x\":\"\xff\",");
        std::fs::write(pasta().join(PARTIDA), &torta).unwrap();
        assert_eq!(noite(), Some(Some((3, false))));
        gravar_partida(&de(3, 20), false).join().unwrap().unwrap();
        assert!(ainda(&torta));
        // O que está lá não se deixa ler (aqui, são pastas): o título não diz que não há nada, e a de agora entra sem apagar aquilo.
        for nome in [PARTIDA, ONTEM] {
            let _ = std::fs::remove_file(pasta().join(nome));
            std::fs::create_dir(pasta().join(nome)).unwrap();
        }
        let motivo = abrir_partida().unwrap().unwrap_err();
        assert!(!motivo.is_empty() && !motivo.contains("os error") && !motivo.ends_with('.'), "{motivo:?} não cabe no aviso");
        gravar_partida(&de(3, 19), false).join().unwrap().unwrap();
        assert_eq!((noite(), pasta().join(ONTEM).is_dir()), (Some(Some((19, false))), true));
        // A de ontem só sai quando vai ser trocada, e no amanhecer seguinte há outra.
        gravar_partida(&de(3, 20), true).join().unwrap().unwrap();
        assert_eq!(qual(&pasta().join(ONTEM)), Some(conta(&de(3, 19))));
        // Não se passou de noite desde a de ontem: a de hoje, que não se deixa ler, nem sai do lugar, e a peça comprada vai para a de ontem. Se ela
        // só estragou, dá lugar à de agora.
        let hoje = pasta().join(PARTIDA);
        std::fs::remove_file(&hoje).unwrap();
        std::fs::create_dir(&hoje).unwrap();
        for comprou in [false, true] {
            gravar_partida(&Partida { comprou, ..de(3, 19) }, false).join().unwrap().unwrap();
            assert_eq!(abrir_partida().unwrap().map(|(p, ontem)| (p.comprou, ontem)), Ok((comprou, true)));
        }
        std::fs::remove_dir(&hoje).expect("a que não se leu saiu do lugar");
        std::fs::write(&hoje, "estragada").unwrap();
        gravar_partida(&de(3, 19), false).join().unwrap().unwrap();
        assert_eq!(noite(), Some(Some((19, false))));
        // Ficou no lugar a de ontem de outra pessoa: a de hoje também não passa por cima dela ao amanhecer.
        let dela = de(5, 1).salvar();
        std::fs::write(pasta().join(ONTEM), &dela).unwrap();
        gravar_partida(&de(3, 20), true).join().unwrap().unwrap();
        assert!(ainda(dela.as_bytes()));
        // Outro programa segura uma partida de verdade. Se é a de hoje e ela nem troca de nome, a de agora não começa a gravar.
        #[cfg(windows)]
        for (k, (nome, deixa, gravou)) in [(PARTIDA, 0, false), (PARTIDA, 4, true), (ONTEM, 2, true)].into_iter().enumerate() {
            use std::os::windows::fs::OpenOptionsExt;
            let dela = de(5, 6 + k).salvar();
            std::fs::write(pasta().join(nome), &dela).unwrap();
            let preso = File::options().read(true).share_mode(deixa).open(pasta().join(nome)).unwrap();
            let r = gravar_partida(&de(3, 20), true).join().unwrap();
            drop(preso);
            assert_eq!(r.is_ok(), gravou);
            assert!(ainda(dela.as_bytes()), "a de outra pessoa sumiu");
            assert!(!pasta().join("partida.json.tmp").exists(), "começou a gravar por cima");
        }
        // Sem permissão ela não se solta sozinha: o aviso diz o que mover.
        #[cfg(windows)]
        {
            let (hoje, dela) = (pasta().join(PARTIDA), de(5, 9).salvar());
            std::fs::write(&hoje, &dela).unwrap();
            negar(&hoje, true);
            let r = gravar_partida(&de(3, 20), true).join().unwrap();
            negar(&hoje, false);
            assert!(r.is_err_and(|e| e.ends_with(". Mova o partida.json para outra pasta")) && ainda(dela.as_bytes()));
        }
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
        let onde = ["ao-lado", "do-jogador", "temporaria"].map(|n| raiz.join(n));
        onde.iter().for_each(|d| std::fs::create_dir_all(d).unwrap());
        let de = |semente, noite| Partida { noite, ..Partida::nova(semente) }.salvar();
        // Uma partida com a data de tantos segundos atrás.
        let poe = |k: usize, texto: &str, ha| {
            std::fs::write(onde[k].join(PARTIDA), texto).unwrap();
            File::options().write(true).open(onde[k].join(PARTIDA)).unwrap().set_modified(SystemTime::now() - Duration::from_secs(ha)).unwrap();
        };
        let ler = |k: usize, nome| std::fs::read_to_string(onde[k].join(nome)).unwrap_or_default();
        // O jogo abre gravando nesta pasta: que partida fica nela?
        let abre = |k: usize| {
            trazer(&onde, &onde[k]);
            ler(k, PARTIDA)
        };
        // A pasta ao lado do programa deixou de aceitar gravação, e a outra está vazia: vem a última que se usou.
        poe(0, &de(7, 5), 60);
        poe(2, &de(8, 20), 90);
        assert_eq!(abre(1), de(7, 5));
        // Jogou mais na outra, e a primeira voltou a aceitar.
        poe(1, &de(7, 9), 30);
        assert_eq!(abre(0), de(7, 9));
        // Se duas servem, entra a mais jogada, e não a mais nova. Também na pasta vazia, e já na primeira abertura.
        poe(0, &de(7, 5), 60);
        poe(2, &de(7, 10), 90);
        assert_eq!(abre(0), de(7, 10));
        std::fs::remove_file(onde[0].join(PARTIDA)).unwrap();
        assert_eq!(abre(0), de(7, 10));
        // Daqui em diante há sempre, na terceira, a de outra pessoa: mais jogada e com data de agora.
        poe(2, &de(8, 20), 0);
        // A velha não passa por cima da nova, nem com data de agora: o relógio do computador pode ter voltado.
        for ha in [90, 0] {
            poe(0, &de(7, 9), 30);
            poe(1, &de(7, 2), ha);
            assert_eq!(abre(0), de(7, 9));
        }
        // E a mais jogada entra mesmo com data velha.
        poe(1, &de(7, 11), 90);
        assert_eq!(abre(0), de(7, 11));
        // Se nas duas se jogou o mesmo tanto, valem as opções da última que se usou.
        for (ha, valem) in [(0, "de lá"), (90, "daqui")] {
            std::fs::write(onde[0].join(OPCOES), "daqui").unwrap();
            std::fs::write(onde[1].join(OPCOES), "de lá").unwrap();
            poe(0, &de(7, 11), 30);
            poe(1, &de(7, 11), ha);
            abre(0);
            assert_eq!(ler(0, OPCOES), valem);
        }
        // A daqui estragou: a de ontem diz de quem é, e a boa da outra pasta entra no lugar.
        std::fs::copy(onde[0].join(PARTIDA), onde[0].join(ONTEM)).unwrap();
        poe(0, "", 30);
        poe(1, "outra estragada", 0);
        assert_eq!(abre(0), "");
        poe(1, &de(7, 12), 90);
        assert_eq!(abre(0), de(7, 12));
        // A daqui sumiu: a de ontem é a única boa, e a menos jogada não passa por cima dela.
        std::fs::remove_file(onde[0].join(PARTIDA)).unwrap();
        std::fs::write(onde[1].join(ONTEM), de(7, 1)).unwrap();
        poe(1, &de(7, 2), 0);
        assert_eq!((abre(0), ler(0, ONTEM)), (String::new(), de(7, 11)));
        // Nem a de ontem abre: entra uma que abra, se for mais nova. Senão tudo fica como está, e o jogo avisa.
        std::fs::remove_file(onde[0].join(ONTEM)).unwrap();
        std::fs::remove_file(onde[1].join(ONTEM)).unwrap();
        std::fs::remove_file(onde[2].join(PARTIDA)).unwrap();
        poe(0, "estragada", 30);
        for (texto, ha) in [("outra estragada", 0), (&*de(7, 3), 90)] {
            poe(1, texto, ha);
            assert_eq!(abre(0), "estragada");
        }
        poe(1, &de(7, 3), 0);
        assert_eq!(abre(0), de(7, 3));
        // Pasta vazia recebe a que abre. Se não há, a estragada: sem ela o título só ofereceria jogo novo, sem dizer por quê.
        poe(1, &de(7, 3), 90);
        poe(2, "estragada", 0);
        for fica in [de(7, 3), "estragada".into()] {
            std::fs::remove_file(onde[0].join(PARTIDA)).unwrap();
            assert_eq!(abre(0), fica);
            std::fs::remove_file(onde[1].join(PARTIDA)).unwrap_or_default();
        }
        // Lá só sobrou a de ontem: ela não vem, porque viria de novo a cada abertura.
        std::fs::write(onde[1].join(ONTEM), de(7, 4)).unwrap();
        poe(0, &de(7, 2), 30);
        assert_eq!((abre(0), ler(0, ONTEM)), (de(7, 2), String::new()));
        // Lá a de hoje estragou e a de ontem abre: vêm as duas, haja aqui uma estragada, uma menos jogada ou nada.
        poe(1, "outra estragada", 20);
        for daqui in ["estragada", &*de(7, 2)] {
            poe(0, daqui, 30);
            assert_eq!((abre(0), ler(0, ONTEM)), ("outra estragada".into(), de(7, 4)));
            std::fs::remove_file(onde[0].join(ONTEM)).unwrap();
        }
        std::fs::remove_file(onde[0].join(PARTIDA)).unwrap();
        assert_eq!(abre(0), "outra estragada");
        // Nada mais jogado é coberto pelo que vem, nem a de ontem daqui.
        poe(0, &de(7, 1), 30);
        std::fs::write(onde[0].join(ONTEM), de(7, 6)).unwrap();
        std::fs::write(onde[1].join(ONTEM), de(7, 1)).unwrap();
        assert_eq!((abre(0), ler(0, ONTEM)), (de(7, 1), de(7, 6)));
        std::fs::write(onde[1].join(ONTEM), de(7, 4)).unwrap();
        // A de hoje de lá nem se deixa ler (é uma pasta): vem só a de ontem, e a menos jogada daqui sai da frente dela.
        std::fs::remove_file(onde[0].join(ONTEM)).unwrap();
        std::fs::remove_file(onde[1].join(PARTIDA)).unwrap();
        std::fs::create_dir(onde[1].join(PARTIDA)).unwrap();
        poe(0, &de(7, 2), 30);
        assert_eq!((abre(0), ler(0, ONTEM), ler(0, "partida-anterior-1.json")), (String::new(), de(7, 4), de(7, 2)));
        std::fs::remove_dir(onde[1].join(PARTIDA)).unwrap();
        std::fs::remove_file(onde[0].join("partida-anterior-1.json")).unwrap();
        // O que há aqui não se deixa ler (são pastas) e pode ser uma partida boa. A estragada de lá não entra: o jogo avisa com o que há.
        for k in [0, 1] {
            std::fs::remove_file(onde[k].join(ONTEM)).unwrap();
        }
        for nome in [ONTEM, PARTIDA] {
            std::fs::create_dir(onde[0].join(nome)).unwrap();
            poe(1, "outra estragada", 0);
            abre(0);
            assert!(onde[0].join(ONTEM).is_dir() && !onde[0].join(PARTIDA).is_file());
        }
        // Entra a que abre, e só sai daqui a que dá lugar a ela, com outro nome.
        for (noite, saiu) in [(5, [true, false]), (6, [true, true])] {
            poe(1, &de(7, noite), 0);
            assert_eq!(abre(0), de(7, noite));
            assert_eq!([1, 2].map(|k| onde[0].join(format!("partida-anterior-{k}.json")).is_dir()), saiu);
            std::fs::write(onde[1].join(ONTEM), de(7, 5)).unwrap();
        }
        // A de ontem daqui é de outra pessoa, e se lê: também sai com outro nome.
        std::fs::write(onde[0].join(ONTEM), de(8, 3)).unwrap();
        poe(1, &de(7, 7), 0);
        assert_eq!((abre(0), ler(0, "partida-anterior-3.json")), (de(7, 7), de(8, 3)));
        // A daqui é de outra pessoa, não se lê e nem sai do lugar: nada vem por cima.
        #[cfg(windows)]
        {
            poe(0, &de(8, 12), 30);
            negar(&onde[0].join(PARTIDA), true);
            trazer(&onde, &onde[0]);
            negar(&onde[0].join(PARTIDA), false);
            assert_eq!(ler(0, PARTIDA), de(8, 12));
        }
        // O disco recusa aqui justo a que abre, porque há uma pasta com o nome do arquivo novo: a estragada não vem sozinha por cima da única
        // boa.
        for (recusa, boa) in [(ONTEM, PARTIDA), (PARTIDA, ONTEM)] {
            let [aqui, la] = ["aqui", "la"].map(|n| raiz.join(boa).join(n));
            std::fs::create_dir_all(aqui.join(format!("{recusa}.tmp"))).unwrap();
            std::fs::create_dir_all(&la).unwrap();
            for (arq, texto) in [(aqui.join(boa), de(7, 2)), (la.join(boa), "estragada".into()), (la.join(recusa), de(7, 4))] {
                std::fs::write(arq, texto).unwrap();
            }
            trazer(&[aqui.clone(), la], &aqui);
            assert_eq!(std::fs::read_to_string(aqui.join(boa)).unwrap(), de(7, 2));
        }
        std::fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn quem_jogou_mais_sempre_conta_mais() {
        let arq = std::env::temp_dir().join(format!("{PROGRAMA}-teste-ordem-{}.json", std::process::id()));
        let mut p = Partida { noite: 1, lanternas: 90, ..Partida::nova(7) };
        let mut antes = None;
        // Perde uma noite e ganha a seguinte, três vezes, levando uma peça a cada manhã.
        for passo in 0..6 {
            std::fs::write(&arq, p.salvar()).unwrap();
            let agora = qual(&arq);
            assert!(agora > antes, "{agora:?} não passou de {antes:?}");
            antes = agora;
            assert!(p.comprar(p.bancada()[0]));
            let mut m = Mundo::novo(p);
            m.fim = Some(passo % 2 == 1);
            p = m.amanhecer();
        }
        std::fs::remove_file(arq).unwrap();
    }
}
