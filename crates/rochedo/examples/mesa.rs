//! A mesa do artesão: as mesmas fotos da vitrine com lâmpadas claras em volta, que devolvem a cor que a noite tira.
//! `-- <modelo>` como em `ver_rochedo`. `conjunto` é tudo no lugar em que o jogo põe, com o varal cheio e só as luzes de lá;
//! `conjunto_claro`, o mesmo na luz da mesa, com dez lanternas.
use forja::prelude::*;

fn acha(nome: &str) -> Modelo {
    let receita = rochedo::CATALOGO.iter().find(|r| r.0 == nome).expect("não está no catálogo");
    (receita.1)()
}
/// Quatro lâmpadas brancas, longe o bastante para só mostrar a cor.
fn na_mesa(m: Modelo) -> Modelo {
    let (a, b) = m.montada(0.0).limites();
    let (meio, raio) = ((a + b) * 0.5, (b - a).length() * 0.5 + 1.0);
    [45.0f32, 135.0, 225.0, 315.0].iter().fold(m, |m, g| {
        let p = meio + vec3(g.to_radians().sin(), 0.5, g.to_radians().cos()) * raio * 1.4;
        m.luz(p, vec3(1.0, 0.95, 0.88), raio * 4.0, 0.9 * raio * raio, 0.0)
    })
}
fn clara<const K: usize>() -> Modelo {
    na_mesa((rochedo::CATALOGO[K].1)())
}

/// Os números são os de `jogo/src/cenario.rs`.
fn conjunto(lanternas: usize) -> Modelo {
    let (farol, base, relogio, homem) = (acha("farol"), acha("rochedo"), acha("relogio"), acha("faroleiro"));
    let rumo = |g: f32| vec3(g.to_radians().sin(), 0.0, g.to_radians().cos());
    let manivela = farol.pontos.iter().find(|p| p.nome == "manivela").unwrap();
    let mut m = farol.montada(0.0).com(base.malha);
    m.somar(relogio.montada(-150.0).escalar_t(1.5).mover_v(rumo(-28.0) * 2.25 + Vec3::Y * 0.95));
    m.somar(homem.montada(0.0).girar_y(manivela.giro).mover_v(manivela.p));
    let tampas = ["lanterna", "lanterna2", "lanterna3"].map(acha);
    let varal: Vec<Ponto> = base.pontos.into_iter().take(lanternas).collect();
    for (k, p) in varal.iter().enumerate() {
        m.somar(tampas[k % 3].malha.clone().escalar_t(1.9).girar_z(4.0 * (k as f32 * 1.9).sin()).mover_v(p.p));
    }
    let quente = vec3(1.0, 0.70, 0.40);
    let c = farol.luzes.iter().fold(Modelo::novo("conjunto", m), |c, l| c.luz(l.p, l.cor, l.raio, l.forca, 0.0));
    let c = varal.iter().fold(c, |c, p| c.luz(p.p - Vec3::Y * 0.27, cor::LUZ_QUENTE, 2.2, 0.8, 0.0));
    [45.0, 135.0, 225.0, 315.0].iter().fold(c, |c, g| c.luz(rumo(*g) * 4.2 + Vec3::Y * 1.6, quente, 3.7 + 0.25 * lanternas as f32, 0.35 + 0.09 * lanternas as f32, 0.0))
}

fn main() {
    let todas: [fn() -> Modelo; 14] = [clara::<0>, clara::<1>, clara::<2>, clara::<3>, clara::<4>, clara::<5>, clara::<6>, clara::<7>, clara::<8>, clara::<9>, clara::<10>, clara::<11>, clara::<12>, clara::<13>];
    let mut mesa: Vec<rochedo::Receita> = rochedo::CATALOGO.iter().zip(todas).map(|(c, f)| (c.0, f)).collect();
    mesa.extend([("conjunto", (|| conjunto(30)) as fn() -> Modelo), ("conjunto_claro", || na_mesa(conjunto(10)))]);
    vitrine::rodar(&mesa);
}
