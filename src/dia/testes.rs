use super::*;

#[test]
fn a_luz_vem_sempre_de_cima() {
    for minuto in 0..24 * 60 {
        let luz = Dia::em(f64::from(minuto) / 60.0).iluminar();
        assert!(luz.direcao.y >= 0.0 && luz.direcao.is_normalized());
    }
}

#[test]
fn a_luz_nao_muda_de_repente_em_nenhuma_hora() {
    let mut antes = Dia::em(0.0).iluminar();
    for segundo in 1..=24 * 3600 {
        let agora = Dia::em(f64::from(segundo) / 3600.0 % 24.0).iluminar();
        for (era, ficou) in [
            (antes.sol, agora.sol),
            (antes.sombra_em_cima, agora.sombra_em_cima),
            (antes.horizonte, agora.horizonte),
            (antes.zenite, agora.zenite),
        ] {
            assert!(era.distance(ficou) < 0.002, "no segundo {segundo}");
        }
        for (era, ficou, limite) in [
            (antes.forca, agora.forca, 0.002),
            (antes.ar, agora.ar, 0.00002),
        ] {
            assert!((era - ficou).abs() < limite, "no segundo {segundo}");
        }
        antes = agora;
    }
}

#[test]
fn a_sombra_passa_de_um_minuto_para_o_outro_sem_pular() {
    for segundo in 0..24 * 3600 {
        let sombras = Dia::em(f64::from(segundo) / 3600.0).iluminar().sombras;
        let agora = (segundo / 60) as usize;
        assert!((sombras[0].peso + sombras[1].peso - 1.0).abs() < 1e-6);
        assert_eq!(sombras[agora % 2].minuto as usize, agora);
        assert_eq!(sombras[(agora + 1) % 2].minuto as usize, (agora + 1) % 1440);
        // Quem sai e quem entra não aparecem na hora da troca.
        let esperado = f64::from(segundo % 60) / 60.0;
        assert!((f64::from(sombras[(agora + 1) % 2].peso) - esperado).abs() < 1e-5);
    }
}

#[test]
fn com_o_dia_parado_em_um_momento_so_uma_sombra_aparece() {
    for (hora, nome) in MOMENTOS {
        let sombras = Dia::em(hora).iluminar().sombras;
        let quantas = sombras.iter().filter(|sombra| sombra.peso > 0.0).count();
        assert_eq!(quantas, 1, "{nome}");
    }
}

/// Já aconteceu: o vento trocava a sombra seis vezes por segundo, e o ar piscava.
#[test]
fn com_o_sol_parado_o_vento_nao_muda_a_sombra() {
    let ver = |dia: &Dia| {
        let sombras = dia.iluminar().sombras;
        sombras.map(|sombra| (sombra.minuto, sombra.peso))
    };
    for hora in [9.0, 9.225, 17.2] {
        let mut dia = Dia::em(hora);
        let antes = ver(&dia);
        for _ in 0..600 {
            dia.avancar(Duration::from_millis(4));
            assert_eq!(ver(&dia), antes);
        }
    }
}

#[test]
fn a_troca_do_sol_pela_lua_acontece_no_escuro() {
    for hora in [6.0, 18.0] {
        let luz = Dia::em(hora).iluminar();
        assert!(luz.sol.length() < 1e-3 && luz.forca < 1e-3);
    }
}

#[test]
fn pular_passa_por_todos_os_momentos_e_volta() {
    let mut dia = Dia::default();
    let nomes: Vec<_> = (0..5)
        .map(|_| {
            dia.pular();
            dia.descrever()
        })
        .collect();
    assert_eq!(
        nomes,
        ["meio-dia", "entardecer", "noite", "amanhecer", "manhã"]
    );
}

#[test]
fn o_dia_so_passa_depois_de_ligado_e_da_a_volta() {
    let mut dia = Dia::default();
    dia.avancar(Duration::from_secs(60));
    assert_eq!(dia.hora, 9.0);
    dia.andar_ou_parar();
    dia.avancar(Duration::from_secs_f64(DURACAO));
    assert!((dia.hora - 9.0).abs() < 1e-9);
    dia.avancar(Duration::from_secs(10));
    assert_eq!(dia.descrever(), "10:00");
}
