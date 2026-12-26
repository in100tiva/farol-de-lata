//! Acervo: constrói cada modelo uma vez, guarda em disco e entrega pronto por nome.
//!
//! O programa não traz nenhum arquivo de modelo: na primeira abertura ele mesmo esculpe tudo, com um
//! arquivo por crate. Quando o código de um crate muda, só os modelos dele são refeitos.
use forja::prelude::*;
use motor::{Id, Reserva, malhas::Pronta};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Parte {
    pub nome: String,
    #[serde(skip, default = "sem_id")]
    pub id: Id,
    pub pivo: Vec3,
    pub eixo: Vec3,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Luz {
    pub p: Vec3,
    pub cor: Vec3,
    pub raio: f32,
    pub tremula: f32,
}
fn sem_id() -> Id {
    Id(0)
}

/// Um modelo pronto para usar.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Peca {
    pub nome: String,
    #[serde(skip, default = "sem_id")]
    pub id: Id,
    pub partes: Vec<Parte>,
    pub luzes: Vec<Luz>,
    /// Nome, lugar e direção do olhar em graus.
    pub pontos: Vec<(String, Vec3, f32)>,
    pub limites: (Vec3, Vec3),
}

impl Peca {
    pub fn ponto(&self, nome: &str) -> Option<Vec3> {
        self.pontos.iter().find(|p| p.0 == nome).map(|p| p.1)
    }
}

/// Quantas peças já ficaram prontas, para a tela de espera.
#[derive(Default)]
pub struct Progresso {
    pub feitas: AtomicUsize,
    pub total: AtomicUsize,
}

type Receita = (String, Box<dyn Fn() -> Modelo + Send + Sync>);
struct Fonte {
    nome: &'static str,
    chave: &'static str,
    receitas: Vec<Receita>,
}

type Esculpe = fn() -> Modelo;
fn catalogo(c: &'static [(&'static str, Esculpe)]) -> Vec<Receita> {
    c.iter().map(|&(n, f)| (n.to_string(), Box::new(f) as _)).collect()
}
/// Cada crate de modelos entra pelo nome: o `CATALOGO` dele vira peças do acervo.
macro_rules! familias {
    ($($crate_:ident),* $(,)?) => { vec![$(Fonte { nome: stringify!($crate_), chave: env!(concat!("CHAVE_", stringify!($crate_))), receitas: catalogo($crate_::CATALOGO) }),*] };
}

fn fontes() -> Vec<Fonte> {
    let mut v = familias![
        barcos,
        rochedo,
        mariposa,
        // `ferramentas/familia.mjs` põe as próximas famílias aqui.
    ];
    // O que nasce de um texto entra à mão.
    v.push(Fonte { nome: "letreiro", chave: env!("CHAVE_letreiro"), receitas: vec![("letreiro".into(), Box::new(|| letreiro::letreiro(crate::sistema::NOME)))] });
    v
}

/// Constrói um modelo e devolve a ficha e as malhas (a principal e as partes).
fn fabricar(nome: &str, f: &(dyn Fn() -> Modelo + Send + Sync)) -> (Peca, Vec<Pronta>) {
    let m = f();
    let malhas = std::iter::once(&m.malha).chain(m.partes.iter().map(|p| &p.malha)).map(Pronta::de).collect();
    let p = Peca {
        nome: nome.to_string(),
        id: sem_id(),
        partes: m.partes.iter().map(|p| Parte { nome: p.nome.to_string(), id: sem_id(), pivo: p.pivo, eixo: p.eixo.normalize_or(Vec3::Y) }).collect(),
        luzes: m.luzes.iter().map(|l| Luz { p: l.p, cor: l.cor * l.forca, raio: l.raio, tremula: l.tremula }).collect(),
        pontos: m.pontos.iter().map(|p| (p.nome.to_string(), p.p, p.giro)).collect(),
        limites: m.montada(0.0).limites(),
    };
    (p, malhas)
}

fn ler(arq: &Path, quantas: usize) -> Option<Vec<(Peca, Vec<Pronta>)>> {
    let d = std::fs::read(arq).ok()?;
    let (n, resto) = d.split_at_checked(4)?;
    let (json, mut resto) = resto.split_at_checked(u32::from_le_bytes(n.try_into().ok()?) as usize)?;
    let pecas: Vec<Peca> = serde_json::from_slice(json).ok()?;
    let v: Vec<_> = pecas
        .into_iter()
        .map(|p| {
            let malhas: Option<Vec<Pronta>> = (0..=p.partes.len()).map(|_| Pronta::ler(&mut resto)).collect();
            Some((p, malhas?))
        })
        .collect::<Option<_>>()?;
    (v.len() == quantas && resto.is_empty()).then_some(v)
}

fn gravar(arq: &Path, v: &[(Peca, Vec<Pronta>)]) -> std::io::Result<()> {
    let json = serde_json::to_vec(&v.iter().map(|x| &x.0).collect::<Vec<_>>())?;
    let mut s = (json.len() as u32).to_le_bytes().to_vec();
    s.extend(json);
    v.iter().flat_map(|x| &x.1).for_each(|m| m.gravar(&mut s));
    motor::texturas::gravar(arq, &s)
}

pub struct Acervo {
    pecas: Vec<Peca>,
    nomes: HashMap<String, usize>,
}

impl Acervo {
    /// Lê do disco o que já foi feito e esculpe o que falta.
    pub fn abrir(pasta: &Path, reserva: &mut Reserva, prog: &Progresso) -> Acervo {
        let _ = std::fs::create_dir_all(pasta);
        let fontes = fontes();
        prog.total.store(fontes.iter().map(|f| f.receitas.len()).sum(), Relaxed);
        let feitas: Vec<Vec<(Peca, Vec<Pronta>)>> = fontes
            .par_iter()
            .map(|f| {
                let arq = pasta.join(format!("{}-{}.bin", f.nome, f.chave));
                if let Some(v) = ler(&arq, f.receitas.len()) {
                    prog.feitas.fetch_add(v.len(), Relaxed);
                    return v;
                }
                let v: Vec<_> = f
                    .receitas
                    .par_iter()
                    .map(|(nome, r)| {
                        let p = fabricar(nome, r);
                        prog.feitas.fetch_add(1, Relaxed);
                        p
                    })
                    .collect();
                // Versões velhas deste crate não servem mais para nada.
                for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
                    if e.file_name().to_string_lossy().starts_with(&format!("{}-", f.nome)) {
                        let _ = std::fs::remove_file(e.path());
                    }
                }
                // Falha ao guardar só custa esculpir de novo na próxima vez. Sem `eprintln!`: o disco cheio que recusa o arquivo recusa também
                // a frase, e ela entraria em pânico.
                let _ = gravar(&arq, &v);
                v
            })
            .collect();
        let mut a = Acervo { pecas: vec![], nomes: HashMap::new() };
        for (mut p, malhas) in feitas.into_iter().flatten() {
            let mut ids = malhas.into_iter().map(|m| reserva.juntar(m));
            p.id = ids.next().unwrap_or(Id(0));
            p.partes.iter_mut().zip(ids).for_each(|(p, id)| p.id = id);
            a.nomes.insert(p.nome.clone(), a.pecas.len());
            a.pecas.push(p);
        }
        a
    }

    pub fn acha(&self, nome: &str) -> Option<&Peca> {
        self.nomes.get(nome).map(|k| &self.pecas[*k])
    }
    /// De quem é uma malha.
    pub fn nome(&self, id: Id) -> &str {
        self.pecas.iter().find(|p| p.id == id || p.partes.iter().any(|x| x.id == id)).map_or("(outra)", |p| &p.nome)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn disco_devolve_pecas_iguais_e_recusa_arquivo_cortado() {
        let f = || Modelo::novo("bola", esfera(0.6, 12).mover(0.0, 0.5, 0.0)).parte("tampa", esfera(0.2, 8), Vec3::Y, Vec3::X).ponto("porta", Vec3::Z, 30.0).ocupa(0.0, 0.0, 0.6);
        let v = vec![fabricar("bola", &f)];
        let arq = std::env::temp_dir().join(format!("acervo-teste-{}.bin", std::process::id()));
        gravar(&arq, &v).unwrap();
        let volta = ler(&arq, 1).unwrap();
        assert_eq!(format!("{:?}", v[0].0), format!("{:?}", volta[0].0));
        assert_eq!(volta[0].1.len(), 2);
        let d = std::fs::read(&arq).unwrap();
        std::fs::write(&arq, &d[..d.len() - 9]).unwrap();
        assert!(ler(&arq, 1).is_none());
        std::fs::remove_file(arq).unwrap();
    }
}
