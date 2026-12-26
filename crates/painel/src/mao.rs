//! Uma mão de mentira na frente da interface: aponta, clica e anda com as setas, sem janela e sem jogo em volta.
//! Cada prova daqui já foi um defeito que o robô não via, porque ele nunca erra o clique nem aperta duas vezes.
use super::*;
use crate::pecas::{ident, numero};
use glam::Vec2;
use motor::Gpu;
use tela::{Rato, Ret};

const DT: f32 = 1.0 / 60.0;
const LISO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

struct Mao {
    t: Tela,
    p: Painel,
    op: Opcoes,
    px: Vec2,
    janela: (u32, u32),
    gravado: Option<Resumo>,
    /// A partida como ficou de manhã. Levar uma peça mexe nela, como no jogo.
    depois: Option<Partida>,
    _gpu: Gpu,
}

impl Mao {
    fn nova() -> Mao {
        let gpu = Gpu::sem_janela().expect("placa de vídeo");
        let liso = gpu.textura_lista("liso", 1, LISO, &[vec![vec![255; 4]]]);
        Mao {
            t: Tela::nova(&gpu, [&liso; 2], LISO),
            p: Painel::default(),
            op: Opcoes::default(),
            px: Vec2::splat(-500.0),
            janela: (1920, 1080),
            gravado: Some(Resumo { noite: 3, lanternas: 14 }),
            depois: None,
            _gpu: gpu,
        }
    }
    /// Um quadro da noite ou, sem mundo, do título.
    fn quadro(&mut self, r: Rato, m: Option<&Mundo>) -> Vec<Pedido> {
        self.t.comecar(self.janela.0, self.janela.1, self.op.tamanho, DT, Rato { p: self.px, ..r });
        let ped = match m {
            Some(m) => self.p.jogo(&mut self.t, &Vista { m, partida: self.depois.as_ref().unwrap_or(&m.partida), foto: false }, &self.op),
            None => self.p.titulo(&mut self.t, self.gravado, &self.op),
        };
        for p in &ped {
            match p {
                Pedido::Opcoes(o) => self.op = o.clone(),
                Pedido::Comprar(q) => assert!(self.depois.as_mut().expect("há uma partida").comprar(*q), "o jogo recusou a peça"),
                _ => {}
            }
        }
        ped
    }
    fn espera(&mut self, segundos: f32, m: Option<&Mundo>) -> Vec<Pedido> {
        (0..(segundos / DT) as u32).flat_map(|_| self.quadro(Rato::default(), m)).collect()
    }
    fn clica(&mut self, m: Option<&Mundo>) -> Vec<Pedido> {
        let mut v = self.quadro(Rato { apertou: true, segura: true, ..Default::default() }, m);
        v.extend(self.quadro(Rato { segura: true, ..Default::default() }, m));
        v.extend(self.quadro(Rato { soltou: true, ..Default::default() }, m));
        v
    }
    fn seta(&mut self, d: Vec2, m: Option<&Mundo>) {
        self.quadro(Rato { anda: d, ..Default::default() }, m);
    }
    fn enter(&mut self, m: Option<&Mundo>) -> Vec<Pedido> {
        self.quadro(Rato { confirma: true, ..Default::default() }, m)
    }
    fn aponta(&mut self, rotulo: &str) {
        self.px = onde(&mut self.t, rotulo).unwrap_or_else(|| panic!("não há {rotulo} na tela")) * self.t.k;
    }
    /// Abre a manhã desta noite do zero, com o céu já clareado.
    fn amanhece(&mut self, (m, depois): &(Mundo, Partida)) {
        (self.p, self.depois) = (Painel { fim: CLAREIA, frota: self.p.frota, ..Painel::default() }, Some(depois.clone()));
        self.espera(1.6, Some(m));
        assert_eq!(self.p.aberto, Aberto::Manha);
    }
}

fn acabado() -> Mundo {
    let mut m = Mundo::novo(Partida::nova(3));
    m.fim = Some(true);
    m
}
/// Uma noite que acabou assim, e a partida da manhã seguinte.
fn noite(partida: Partida, salvos: u32, perdidos: u32) -> (Mundo, Partida) {
    let mut m = Mundo::novo(partida);
    (m.salvos, m.perdidos, m.fim) = (salvos, perdidos, Some(perdidos <= m.folga()));
    let depois = m.amanhecer();
    (m, depois)
}
fn so_sons(v: &[Pedido]) -> bool {
    v.iter().all(|p| matches!(p, Pedido::Som(_)))
}

/// O cargueiro que ninguém iluminou não pode sair na parede da manhã como pesqueiro.
#[test]
fn quem_a_luz_nunca_tocou_tambem_tem_a_figura_dele() {
    let mut a = Mao::nova();
    let mut m = Mundo::novo(Partida { noite: 4, ..Partida::nova(3) });
    while m.barcos.is_empty() {
        m.passar(DT);
    }
    a.quadro(Rato::default(), Some(&m));
    assert_eq!(a.p.tipos[&m.barcos[0].id], Tipo::Cargueiro);
}

#[test]
fn quem_clica_duas_vezes_em_novo_jogo_nao_perde_o_guardado() {
    let mut a = Mao::nova();
    a.espera(0.5, None);
    a.aponta("Novo jogo");
    a.espera(0.1, None);
    let mut v = a.clica(None);
    v.extend(a.espera(0.1, None));
    v.extend(a.clica(None));
    assert!(!v.contains(&Pedido::Novo), "o segundo clique passou pela pergunta");
    // Lida a pergunta, o botão vale.
    a.espera(0.6, None);
    a.aponta("Começar outro");
    a.espera(0.1, None);
    assert!(a.clica(None).contains(&Pedido::Novo));

    // O mesmo com o teclado: a seta acende Continuar, a outra desce para Novo jogo.
    let mut a = Mao::nova();
    a.espera(0.5, None);
    (0..2).for_each(|_| a.seta(Vec2::Y, None));
    assert!(a.t.em_foco(id("Novo jogo")));
    let mut v = a.enter(None);
    v.extend(a.espera(0.1, None));
    v.extend(a.enter(None));
    assert!(!v.contains(&Pedido::Novo), "Enter, Enter passou pela pergunta");
    // E o Enter de quem já leu fica com o jogo guardado: a ação principal da pergunta é voltar.
    a.espera(0.6, None);
    assert!(so_sons(&a.enter(None)) && !a.p.novo);
}

#[test]
fn quem_vem_dando_manivela_nao_leva_peca_nem_pula_a_manha() {
    let mut a = Mao::nova();
    let (rica, fim) = (noite(Partida { noite: 4, lanternas: 90, ..Partida::nova(3) }, 15, 1), noite(Partida { noite: 23, ..Partida::nova(3) }, 40, 2));
    a.amanhece(&rica);
    let nomes: Vec<String> = rica.1.bancada().iter().map(|q| format!("{q:?}")).chain(["Próxima noite", "Ir para o título"].map(String::from)).collect();
    for (caso, nome) in nomes.iter().map(|n| (&rica, n)).chain([(&fim, &nomes[4])]) {
        a.amanhece(caso);
        a.aponta(nome);
        // A mesma manhã outra vez, com a mão já em cima do botão e clicando sem parar.
        a.p = Painel { fim: CLAREIA, ..Painel::default() };
        let mut v = vec![];
        while v.len() < 9 && a.p.entrou < 0.7 {
            v.extend(a.clica(Some(&caso.0)).into_iter().filter(|p| !matches!(p, Pedido::Som(_))));
        }
        assert!(v.is_empty(), "o clique da noite caiu em {nome}: {v:?}");
        a.espera(0.4, Some(&caso.0));
        assert!(!so_sons(&a.clica(Some(&caso.0))), "{nome} não obedece depois de assentar");
    }
}

#[test]
fn clique_duplo_na_etiqueta_leva_uma_peca_e_para_ai() {
    let mut a = Mao::nova();
    let rica = noite(Partida { noite: 4, lanternas: 90, ..Partida::nova(3) }, 15, 1);
    let m = Some(&rica.0);
    let conta = |v: &[Pedido]| (v.iter().filter(|p| matches!(p, Pedido::Comprar(_))).count(), v.iter().any(|p| matches!(p, Pedido::Noite | Pedido::IrAoTitulo)));
    for q in rica.1.bancada() {
        a.amanhece(&rica);
        a.aponta(&format!("{q:?}"));
        a.espera(0.1, m);
        let v: Vec<Pedido> = (0..4).flat_map(|_| [a.clica(m), a.espera(0.05, m)].concat()).collect();
        assert_eq!(conta(&v), (1, false), "{q:?}: {v:?}");
        assert!(a.p.comprada == Some(q) && a.depois.as_ref().is_some_and(|p| p.nivel(q) == 1));
    }
    // Com o teclado: subir até uma etiqueta e apertar Enter duas vezes.
    a.amanhece(&rica);
    (0..2).for_each(|_| a.seta(Vec2::NEG_Y, m));
    let v = [a.enter(m), a.espera(0.1, m), a.enter(m)].concat();
    assert_eq!(conta(&v), (1, false), "{v:?}");
    // A etiqueta sumiu com o foco nela: o Enter seguinte é o do botão principal.
    a.espera(0.5, m);
    assert!(a.enter(m).contains(&Pedido::Noite));
}

#[test]
fn mouse_e_teclado_nao_brigam() {
    let (mut a, m) = (Mao::nova(), Mundo::novo(Partida::nova(3)));
    a.p.pausa();
    a.espera(0.5, Some(&m));
    a.aponta("Opções");
    a.espera(0.3, Some(&m));
    a.seta(Vec2::Y, Some(&m));
    // Um botão aceso por vez: dois brigando chiam a cada quadro.
    assert!(!a.espera(1.0, Some(&m)).contains(&Pedido::Som(Efeito::Passar)), "o botão do mouse e o do teclado brigam");
    // O mouse, mesmo devagar, toma a vez de volta.
    for _ in 0..12 {
        a.px.x += 0.5;
        a.espera(DT, Some(&m));
    }
    assert!(!["Voltar ao jogo", "Opções", "Ir para o título", "Sair do jogo"].iter().any(|s| a.t.em_foco(id(s))));
}

#[test]
fn uma_peca_acesa_por_vez_na_bancada() {
    let mut a = Mao::nova();
    let rica = noite(Partida { noite: 4, lanternas: 90, ..Partida::nova(3) }, 15, 1);
    let (m, nomes) = (Some(&rica.0), rica.1.bancada().into_iter().map(|q| format!("{q:?}")).collect::<Vec<_>>());
    a.amanhece(&rica);
    a.aponta(&nomes[0]);
    a.espera(0.4, m);
    let acesas = |a: &mut Mao| nomes.iter().filter(|n| a.t.mola(ident(n, 700), 0.0, 0.0) > 0.5).cloned().collect::<Vec<_>>();
    assert_eq!(acesas(&mut a), nomes[..1]);
    // O mouse fica parado em cima da primeira e as setas sobem até outra: a luz vai com quem mexeu por último.
    (0..2).for_each(|_| a.seta(Vec2::NEG_Y, m));
    a.espera(0.4, m);
    let foco = nomes.iter().find(|n| a.t.em_foco(ident(n, 0))).expect("a seta acendeu uma etiqueta").clone();
    assert!(foco != nomes[0] && acesas(&mut a) == [foco]);
}

#[test]
fn foco_do_teclado_nao_atravessa_a_partida() {
    let (mut a, m) = (Mao::nova(), Mundo::novo(Partida::nova(3)));
    a.p.pausa();
    a.espera(0.5, Some(&m));
    (0..5).for_each(|_| a.seta(Vec2::Y, Some(&m)));
    assert!(a.t.em_foco(id("Sair do jogo")));
    a.p.voltar();
    a.espera(1.0, Some(&m));
    a.p.pausa();
    a.espera(0.5, Some(&m));
    let v = a.enter(Some(&m));
    assert!(!v.contains(&Pedido::Sair) && !a.p.parado(), "o Enter tinha que voltar ao jogo: {v:?}");
}

#[test]
fn foco_do_teclado_nao_passa_de_uma_tela_para_outra() {
    let (mut a, m) = (Mao::nova(), Mundo::novo(Partida::nova(3)));
    a.p.pausa();
    a.espera(0.5, Some(&m));
    (0..2).for_each(|_| a.seta(Vec2::Y, Some(&m)));
    assert!(a.t.em_foco(id("Opções")));
    // Enter, Enter: abre as opções e não fecha elas.
    a.enter(Some(&m));
    a.enter(Some(&m));
    assert_eq!(a.p.aberto, Aberto::Opcoes { da_pausa: true });
    a.espera(0.5, Some(&m));
    assert!(a.t.alcancavel().iter().all(|x| !a.t.em_foco(x.0)), "as opções abriram com um botão já aceso");
    a.enter(Some(&m));
    a.espera(0.5, Some(&m));
    // De volta à pausa o Enter é o do principal, e não o do botão de antes.
    assert!(a.p.aberto == Aberto::Pausa && !a.t.em_foco(id("Opções")));
    a.enter(Some(&m));
    assert_eq!(a.p.aberto, Aberto::Nada);

    // No título, idem: fechar as opções não aperta Continuar.
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    let v = [a.enter(None), a.espera(0.05, None), a.enter(None)].concat();
    assert!(a.p.aberto == Aberto::Nada && so_sons(&v), "{v:?}");
}

#[test]
fn setas_passam_por_todas_as_opcoes() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    let fileiras: [&[u64]; 8] = [
        &[id("Pronto")],
        &[id("Relâmpago suave")],
        &[id("Tela cheia")],
        &[0, 1, 2, 3].map(|k| ident("Tamanho da interface", k)),
        &[0, 1, 2].map(|k| ident("Qualidade da imagem", k)),
        &[id("Efeitos")],
        &[id("Música")],
        &[id("Volume geral")],
    ];
    let em = |a: &Mao, k: usize| fileiras[k].iter().any(|i| a.t.em_foco(*i));
    a.seta(Vec2::NEG_Y, None);
    for k in 0..fileiras.len() {
        assert!(em(&a, k), "subindo, pulou a fileira {k}");
        // Para os lados não se sai da fileira.
        a.seta(Vec2::X, None);
        a.seta(Vec2::NEG_X, None);
        assert!(em(&a, k), "para os lados, saiu da fileira {k}");
        a.seta(Vec2::NEG_Y, None);
    }
    for k in (0..fileiras.len()).rev() {
        assert!(em(&a, k), "descendo, pulou a fileira {k}");
        a.seta(Vec2::Y, None);
    }
}

#[test]
fn setas_mexem_na_regua_e_enter_vira_a_chave() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    (0..2).for_each(|_| a.seta(Vec2::NEG_Y, None));
    assert!(a.t.em_foco(id("Relâmpago suave")) && !a.op.relampago_suave);
    a.enter(None);
    assert!(a.op.relampago_suave);
    (0..6).for_each(|_| a.seta(Vec2::NEG_Y, None));
    assert!(a.t.em_foco(id("Volume geral")));
    (0..3).for_each(|_| a.seta(Vec2::NEG_X, None));
    assert!((a.op.volumes[0] - 0.85).abs() < 1e-4, "três passos de cinco: {:?}", a.op.volumes);
    a.seta(Vec2::X, None);
    assert!((a.op.volumes[0] - 0.90).abs() < 1e-4);
}

#[test]
fn a_manha_espera_a_fila_de_avisos() {
    let (mut a, m) = (Mao::nova(), acabado());
    a.p.avisar("Mande sair de novo para fechar sem guardar.", 0);
    a.espera(CLAREIA + 0.5, Some(&m));
    assert_eq!(a.p.aberto, Aberto::Nada, "atrás da manhã ninguém leria");
    a.espera(1.0, Some(&m));
    assert!(a.p.aberto == Aberto::Manha && a.p.avisos.is_empty(), "o aviso de ontem sairia na noite seguinte");
}

#[test]
fn o_aviso_de_perigo_fica_na_tela_ate_dar_para_ler() {
    let (mut a, rica) = (Mao::nova(), noite(Partida { noite: 4, lanternas: 90, ..Partida::nova(3) }, 15, 1));
    let m = Some(&rica.0);
    // Segundos que ele passa sem painel na frente. Dado logo que a noite acaba, no meio do céu clareando e com a manhã aberta.
    for quando in [0.05, 1.5, CLAREIA - 0.1, CLAREIA + 3.0] {
        (a.p, a.depois) = (Painel::default(), Some(rica.1.clone()));
        a.espera(quando, m);
        a.p.avisar("O jogo não foi salvo: Espaço insuficiente no disco.", 2);
        let (mut lido, mut depois) = (0.0, 0.0);
        for _ in 0..(16.0 / DT) as u32 {
            a.quadro(Rato::default(), m);
            if a.p.aberto == Aberto::Nada && !a.p.avisos.is_empty() {
                lido += DT;
            } else if a.p.aberto == Aberto::Nada && a.p.fim > CLAREIA {
                depois += DT;
            }
        }
        assert!(lido > 4.8 && depois < 0.1, "dado em {quando:.2} s, ficou {lido:.1} s na tela, e a manhã demorou mais {depois:.1} s");
    }
}

#[test]
fn a_peca_obedece_onde_ela_acende() {
    let (mut a, rica) = (Mao::nova(), noite(Partida { noite: 4, lanternas: 90, ..Partida::nova(3) }, 15, 1));
    let m = Some(&rica.0);
    for q in rica.1.bancada() {
        // Do meio da etiqueta para cima: a frase, o nome, o desenho.
        for alto in [0.0, 60.0, 140.0, 200.0, 260.0] {
            a.px = Vec2::splat(-500.0);
            a.amanhece(&rica);
            a.aponta(&format!("{q:?}"));
            a.px.y -= alto * a.t.k;
            a.espera(0.3, m);
            assert!(a.t.mola(ident(&format!("{q:?}"), 700), 0.0, 0.0) > 0.9, "{q:?} não acende {alto} pontos acima da etiqueta");
            assert!(a.clica(m).contains(&Pedido::Comprar(q)), "{q:?} acende {alto} pontos acima da etiqueta e não obedece");
        }
    }
}

#[test]
fn toque_que_aperta_e_solta_no_mesmo_quadro_move_a_regua() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    for (k, nome) in ["Volume geral", "Música", "Efeitos"].into_iter().enumerate() {
        a.aponta(nome);
        a.quadro(Rato { apertou: true, soltou: true, ..Default::default() }, None);
        assert!((a.op.volumes[k] - 0.5).abs() < 0.03, "{nome}: {:?}", a.op.volumes);
    }
    // O mouse ficou no meio de "Efeitos". O Enter com o foco em "Música" não leva o pino dela para lá.
    a.px = Vec2::splat(-500.0);
    a.espera(0.1, None);
    a.op.volumes = [0.2; 3];
    (0..7).for_each(|_| a.seta(Vec2::NEG_Y, None));
    assert!(a.t.em_foco(id("Música")));
    a.enter(None);
    assert_eq!(a.op.volumes, [0.2; 3]);
}

#[test]
fn clique_duplo_no_tamanho_da_interface_fica_no_que_se_pediu() {
    let mut a = Mao::nova();
    let tamanhos = [("P", 0.85), ("M", 1.0), ("G", 1.2), ("GG", 1.4)];
    for janela in [(1280, 720), (1920, 1080), (3440, 1440)] {
        for (de, (nome, para)) in tamanhos.iter().flat_map(|de| tamanhos.map(|para| (de.1, para))).filter(|x| x.0 != x.1.1) {
            for demora in [0.05, 0.25, 0.45] {
                (a.janela, a.op.tamanho, a.px) = (janela, de, Vec2::splat(-500.0));
                a.p = Painel { aberto: Aberto::Opcoes { da_pausa: false }, ..Painel::default() };
                a.espera(0.6, None);
                a.aponta(nome);
                a.clica(None);
                a.espera(demora, None);
                a.clica(None);
                a.espera(0.5, None);
                assert_eq!(a.op.tamanho, para, "de {de} para {nome} em {janela:?}, com {demora} s entre os cliques");
            }
        }
    }
    // Com o teclado o foco fica no botão: quem está comparando os tamanhos não recomeça do pé da tela.
    a.px = Vec2::splat(-500.0);
    a.espera(0.5, None);
    (0..4).for_each(|_| a.seta(Vec2::NEG_Y, None));
    let foco = (0..4).find(|k| a.t.em_foco(ident("Tamanho da interface", *k))).expect("a seta chegou à linha dos tamanhos");
    a.enter(None);
    a.espera(0.1, None);
    assert!(a.t.em_foco(ident("Tamanho da interface", foco)) && a.op.tamanho == tamanhos[foco as usize].1);
}

#[test]
fn clicar_depressa_em_vizinhos_vale_os_dois() {
    let mut a = Mao::nova();
    a.p.abrir(Aberto::Opcoes { da_pausa: false });
    a.espera(0.5, None);
    let antes = a.op.clone();
    for nome in ["Tela cheia", "Relâmpago suave", "Relâmpago suave"] {
        a.aponta(nome);
        a.clica(None);
    }
    assert!(a.op.tela_cheia != antes.tela_cheia && a.op.relampago_suave == antes.relampago_suave);
}

#[test]
fn clique_duplo_lento_em_opcoes_nao_mexe_em_nada() {
    let (mut a, m) = (Mao::nova(), Mundo::novo(Partida::nova(3)));
    for (janela, tamanho) in [((1920, 1080), 1.0), ((1280, 720), 1.4)] {
        // As réguas nascem debaixo do botão da pausa, do lado direito dele.
        for (lado, demora) in [-110.0, 0.0, 110.0].into_iter().flat_map(|x| [0.05, 0.25, 0.45].map(|d| (x, d))) {
            (a.janela, a.op, a.px) = (janela, Opcoes { tamanho, ..Opcoes::default() }, Vec2::splat(-500.0));
            a.p = Painel { aberto: Aberto::Pausa, ..Painel::default() };
            a.espera(0.6, Some(&m));
            a.aponta("Opções");
            a.px.x += lado * a.t.k;
            a.clica(Some(&m));
            a.espera(demora, Some(&m));
            let v = a.clica(Some(&m));
            assert!(a.p.aberto == Aberto::Opcoes { da_pausa: true } && so_sons(&v), "{lado} pontos do meio, {demora} s entre os cliques: {v:?}");
        }
    }
}

#[test]
fn segundo_clique_de_quem_fechou_o_painel_nao_e_do_mundo() {
    let (mut a, m) = (Mao::nova(), Mundo::novo(Partida::nova(3)));
    let aperta = Rato { apertou: true, segura: true, ..Default::default() };
    a.p.pausa();
    a.espera(0.5, Some(&m));
    a.aponta("Voltar ao jogo");
    a.espera(0.1, Some(&m));
    a.clica(Some(&m));
    a.espera(0.15, Some(&m));
    a.quadro(aperta, Some(&m));
    assert!(!a.p.parado() && !a.t.livre, "o segundo clique mexeu no que estava atrás da pausa");
    a.quadro(Rato { soltou: true, ..Default::default() }, Some(&m));
    a.espera(0.6, Some(&m));
    a.quadro(aperta, Some(&m));
    assert!(a.t.livre, "o clique seguinte é do mundo");
}

/// Quem dá manivela clicando e aperta Espaço vê a pausa nascer debaixo da mão. O clique que vinha na série não pode sair do jogo, nem se
/// o Espaço entrou com o botão do mouse ainda embaixo.
#[test]
fn clique_dado_no_mar_nao_aperta_a_pausa_que_abriu_embaixo() {
    let (mut a, m) = (Mao::nova(), Mundo::novo(Partida::nova(3)));
    let segura = Rato { segura: true, ..Default::default() };
    for (nome, preso) in ["Voltar ao jogo", "Opções", "Ir para o título", "Sair do jogo"].into_iter().flat_map(|n| [(n, false), (n, true)]) {
        a.p = Painel { aberto: Aberto::Pausa, ..Painel::default() };
        a.espera(0.6, Some(&m));
        a.aponta(nome);
        a.p = Painel::default();
        a.espera(0.6, Some(&m));
        if preso {
            a.quadro(Rato { apertou: true, ..segura }, Some(&m));
            (0..24).for_each(|_| drop(a.quadro(segura, Some(&m))));
            a.p.pausa();
            a.quadro(segura, Some(&m));
            a.quadro(Rato { soltou: true, ..Default::default() }, Some(&m));
        } else {
            a.clica(Some(&m));
            a.p.pausa();
        }
        a.espera(0.25, Some(&m));
        let v = a.clica(Some(&m));
        assert!(a.p.aberto == Aberto::Pausa && so_sons(&v), "o clique da manivela caiu em {nome} (botão preso: {preso}): {v:?}");
        a.espera(0.4, Some(&m));
        let v = a.clica(Some(&m));
        assert!(a.p.aberto != Aberto::Pausa || !so_sons(&v), "{nome} não obedece a quem já viu a pausa");
    }
}

#[test]
fn seta_para_o_lado_chega_a_quem_divide_so_um_pedaco_da_altura() {
    let mut a = Mao::nova();
    // Uma fita no alto de um livro e o X no canto dele, quase todo abaixo dela.
    for anda in [Vec2::ZERO, Vec2::X, Vec2::X] {
        a.t.comecar(1920, 1080, 1.0, DT, Rato { p: a.px, anda, ..Default::default() });
        a.t.toque(1, ret(600.0, 100.0, 160.0, 54.0), true);
        a.t.toque(2, ret(790.0, 139.0, 46.0, 46.0), true);
    }
    assert!(a.t.em_foco(2));
}

#[test]
fn o_numero_mostrado_chega_ao_de_verdade() {
    let mut a = Mao::nova();
    for (de, ate) in [(0, 9999), (9999, 9949), (50, 0), (3, 4)] {
        a.t.soltar_mola(id("prova"), de as f32);
        let mut antes = de;
        for _ in 0..120 {
            a.quadro(Rato::default(), None);
            let n = numero(&mut a.t, id("prova"), ate).0;
            assert!((antes.min(ate)..=antes.max(ate)).contains(&n), "de {de} a {ate} passou por {n}");
            antes = n;
        }
        assert_eq!(numero(&mut a.t, id("prova"), ate), (ate, 0.0), "de {de} a {ate}");
    }
}

/// Anda com as setas por todos os caminhos e confere que elas acendem tudo que o mouse alcança.
fn setas_alcancam(a: &mut Mao, m: Option<&Mundo>, tela: &str) {
    let todos: Vec<u64> = a.t.alcancavel().iter().map(|x| x.0).collect();
    let mut achados = vec![];
    let mut fila = vec![vec![Vec2::Y]];
    while let Some(caminho) = fila.pop() {
        // O mouse que se mexe tira o foco: cada caminho sai do começo.
        a.px.x = -1100.0 - a.px.x;
        a.quadro(Rato::default(), m);
        caminho.iter().for_each(|d| a.seta(*d, m));
        let aqui = todos.iter().copied().find(|i| a.t.em_foco(*i)).unwrap_or_else(|| panic!("{tela}: a seta não acendeu nada"));
        if !achados.contains(&aqui) {
            achados.push(aqui);
            fila.extend([Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|d| [&caminho[..], &[d]].concat()));
        }
    }
    assert_eq!(achados.len(), todos.len(), "{tela}: as setas só chegam a {} de {}", achados.len(), todos.len());
}

/// Nada sai da janela nem cai em cima do que não é dele: letra com letra, letra com beira de botão, botão com botão.
fn cabe_tudo(a: &Mao, tela: &str) {
    let cruza = |a: &Ret, b: &Ret| a.x < b.dir() && b.x < a.dir() && a.y < b.baixo() && b.y < a.baixo();
    let dentro = |a: &Ret, b: &Ret| a.x >= b.x && a.y >= b.y && a.dir() <= b.dir() && a.baixo() <= b.baixo();
    // A segunda chapa do título sai de propósito por baixo da primeira. O ponto a menos é a beira macia do glifo.
    let letras: Vec<Ret> = a.t.pintado().filter(|p| p.2 && p.1[3] > 0.1 && p.1 != estilo::VERMELHA).map(|p| p.0.dentro(1.0)).collect();
    let botoes: Vec<Ret> = a.t.alcancavel().iter().map(|x| x.1).collect();
    let janela = ret(0.0, 0.0, a.t.w, a.t.h);
    for (k, l) in letras.iter().enumerate() {
        assert!(dentro(l, &janela), "{tela}: letra fora da janela em {l:?}");
        // A vizinha da mesma palavra não conta: o gancho do "f" passa por cima dela.
        assert!(letras.iter().skip(k + 2).all(|o| !cruza(l, o)), "{tela}: letra em cima de letra em {l:?}");
        assert!(botoes.iter().all(|b| !cruza(l, b) || dentro(l, b)), "{tela}: letra atravessa a beira de um botão em {l:?}");
    }
    for (k, b) in botoes.iter().enumerate() {
        assert!(dentro(b, &janela), "{tela}: botão fora da janela em {b:?}");
        assert!(botoes[k + 1..].iter().all(|o| !cruza(b, o)), "{tela}: botão em cima de botão em {b:?}");
    }
}

#[test]
fn cada_tela_cabe_nas_janelas_apertadas_e_as_setas_chegam_a_tudo() {
    let mut a = Mao::nova();
    let cheia = Partida { noite: 23, lanternas: 9961, pecas: [2; 6], derrotas: 1, ..Partida::nova(6) };
    // A maior manhã de cada jeito. As sementes trocam as três peças da bancada de lugar.
    let mut manhas: Vec<(String, (Mundo, Partida))> = (1..=6)
        .flat_map(|s| {
            let p = Partida { semente: s, ..cheia.clone() };
            [("cheia", noite(p.clone(), 31, 14)), ("sem dinheiro", noite(Partida { lanternas: 0, ..p }, 31, 14))].map(|(n, v)| (format!("manhã {n} {s}"), v))
        })
        .collect();
    manhas.push(("manhã de tudo pronto".into(), noite(Partida { pecas: [3; 6], noite: 21, ..cheia.clone() }, 40, 2)));
    manhas.push(("fim".into(), noite(cheia.clone(), 40, 2)));
    let mut reaberta = noite(Partida { noite: 9, comprou: true, ..cheia.clone() }, 0, 0);
    reaberta.1.comprou = true;
    manhas.push(("manhã reaberta com a peça já levada".into(), reaberta));
    manhas.push(("manhã da primeira noite perdida".into(), noite(Partida::nova(3), 2, 2)));

    for (janela, tamanho) in [((1024, 768), 1.4), ((1280, 720), 1.4), ((1920, 1080), 1.4), ((1920, 1080), 1.0), ((2560, 1080), 0.85)] {
        (a.janela, a.op.tamanho, a.depois) = (janela, tamanho, None);
        let confere = |a: &mut Mao, m: Option<&Mundo>, nome: &str| {
            let nome = format!("{nome}, {janela:?} em {tamanho}");
            cabe_tudo(a, &nome);
            if tamanho == 1.4 {
                setas_alcancam(a, m, &nome);
            }
        };
        for (nome, gravado, novo) in [
            ("título", Some(Resumo { noite: 24, lanternas: 9999 }), false),
            ("título sem partida", None, false),
            ("título com jogo vencido", Some(Resumo { noite: 25, lanternas: 9999 }), false),
            ("pergunta", Some(Resumo { noite: 24, lanternas: 9999 }), true),
            ("pergunta de jogo vencido", Some(Resumo { noite: 25, lanternas: 9999 }), true),
        ] {
            (a.p, a.gravado) = (Painel { novo, ..Painel::default() }, gravado);
            a.espera(0.8, None);
            confere(&mut a, None, nome);
        }
        let mut m = Mundo::novo(cheia.clone());
        m.perdidos = 1;
        for (nome, aberto) in [("pausa", Aberto::Pausa), ("opções", Aberto::Opcoes { da_pausa: true })] {
            a.p = Painel { aberto, ..Painel::default() };
            a.espera(0.8, Some(&m));
            confere(&mut a, Some(&m), nome);
        }
        // À noite nada se aperta: só a letra é conferida.
        (a.p, m.manivela) = (Painel::default(), 1.4);
        for s in ["O jogo não foi salvo: Acesso negado. Mova o partida.json para outra pasta.", "A última gravação não abriu. Esta é a anterior. Tente de novo pelo título.", "Mande sair de novo para fechar sem guardar."] {
            a.p.avisar(s, 2);
        }
        a.espera(1.0, Some(&m));
        cabe_tudo(&a, &format!("manivela com três avisos, {janela:?} em {tamanho}"));
        assert!(a.t.pintado().all(|p| p.0.y > a.t.h * 0.5), "à noite a metade de cima é do mar");

        a.p.frota = 9999;
        for (nome, v) in &manhas {
            a.amanhece(v);
            confere(&mut a, Some(&v.0), nome);
            // E com a primeira peça que der para levar já levada.
            if let Some(q) = v.1.bancada().into_iter().find(|q| !v.1.venceu() && v.1.lanternas >= v.1.custo(*q)) {
                a.aponta(&format!("{q:?}"));
                a.espera(0.1, Some(&v.0));
                a.clica(Some(&v.0));
                a.espera(0.6, Some(&v.0));
                confere(&mut a, Some(&v.0), &format!("{nome}, com {q:?} levado"));
                a.px = Vec2::splat(-500.0);
            }
        }
    }
}
