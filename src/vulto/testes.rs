use super::*;

const PES: DVec3 = DVec3::new(3.0, 5.0, -2.0);

pub fn alcance(caixa: &Caixa, eixo: DVec3) -> (f64, f64) {
    let meio = caixa.centro.dot(eixo);
    let sobra: f64 = caixa.meios.iter().map(|lado| lado.dot(eixo).abs()).sum();
    (meio - sobra, meio + sobra)
}

fn esta_dentro(caixa: &Caixa, ponto: DVec3) -> bool {
    caixa
        .meios
        .iter()
        .all(|meio| (ponto - caixa.centro).dot(*meio).abs() <= meio.length_squared() + 1e-9)
}

/// Um passo largo, com o pé no lugar pedido e o outro no chão.
fn dar_um_passo(a_frente: f64, altura: f64) -> Postura {
    let mut postura = ficar_em_pe();
    postura.pes[0].sola += DVec3::new(0.0, altura, -a_frente);
    postura
}

#[test]
fn em_pe_o_corpo_vai_dos_pes_ate_o_alto_da_cabeca() {
    let alturas = montar(PES, 0.7, &ficar_em_pe())
        .caixas
        .map(|caixa| alcance(&caixa, DVec3::Y));
    let embaixo = alturas.iter().fold(f64::MAX, |menor, a| menor.min(a.0));
    let em_cima = alturas.iter().fold(f64::MIN, |maior, a| maior.max(a.1));
    // A perna nunca fica toda esticada, e a sola sobe um fio.
    assert!((embaixo - PES.y).abs() < 0.01);
    assert!((em_cima - PES.y - 1.84).abs() < 1e-9, "{em_cima}");
}

#[test]
fn o_pe_chega_aonde_foi_pedido_e_o_joelho_aponta_para_a_frente() {
    for (a_frente, altura) in [(0.0, 0.2), (0.25, 0.1), (-0.3, 0.2), (0.3, 0.4)] {
        let postura = dar_um_passo(a_frente, altura);
        let [.., coxa, canela, pe] = montar(PES, 0.0, &postura).caixas[..7] else {
            unreachable!()
        };
        let sola = pe.centro - pe.meios[1] - PES;
        assert!((sola.y - altura).abs() < 1e-9);
        let calcanhar = CALCANHAR - DO_PE.y / 2.0;
        assert!((sola.z - calcanhar + a_frente).abs() < 1e-9, "{sola}");
        let joelho = coxa.centro - coxa.meios[1];
        let reta = (PES + DVec3::Y * PERNA).lerp(canela.centro - canela.meios[1], 0.5);
        assert!(joelho.z < reta.z, "o joelho dobrou para trás");
    }
}

/// Já aconteceu: com o joelho no alto, a coxa virava uma tábua de vários blocos.
#[test]
fn nenhuma_dobra_estica_uma_caixa() {
    for a_frente in -8..=8 {
        for altura in 0..=7 {
            let postura = dar_um_passo(f64::from(a_frente) * 0.1, f64::from(altura) * 0.1);
            for caixa in montar(PES, 0.7, &postura).caixas {
                for meio in caixa.meios {
                    let lado = 2.0 * meio.length();
                    assert!(
                        (0.09..0.75).contains(&lado),
                        "{a_frente} e {altura}: {lado}"
                    );
                }
            }
        }
    }
}

#[test]
fn as_partes_continuam_ligadas_em_qualquer_dobra() {
    for dobra in 0..=20 {
        let mut postura = dar_um_passo(0.02 * f64::from(dobra), 0.02 * f64::from(dobra));
        postura.bracos[0].cotovelo = 0.1 * f64::from(dobra);
        postura.tronco.para_a_frente = 0.02 * f64::from(dobra);
        let caixas = montar(PES, 0.7, &postura).caixas;
        let ponta = |caixa: &Caixa, sobra: f64| {
            let descida = caixa.meios[1].normalize();
            caixa.centro - caixa.meios[1] + descida * (sobra - 1e-6)
        };
        // A ponta de cada caixa cai dentro da seguinte.
        let emenda = medir_emenda(DO_BRACO, postura.bracos[0].cotovelo);
        assert!(esta_dentro(&caixas[3], ponta(&caixas[2], emenda)));
        assert!(esta_dentro(&caixas[6], ponta(&caixas[5], 0.0)));
        let quadril = PES + DVec3::Y * (PERNA + 1e-6);
        assert!(esta_dentro(&caixas[1], quadril));
    }
}

/// A placa de vídeo pula as faces de costas. Uma caixa espelhada apareceria pelo avesso.
#[test]
fn nenhuma_caixa_sai_espelhada() {
    let postura = Postura {
        volta_do_quadril: 0.8,
        ..dar_um_passo(0.3, 0.3)
    };
    for caixa in montar(PES, 0.7, &postura).caixas {
        let [x, y, z] = caixa.meios;
        assert!(x.cross(y).dot(z) > 0.0);
        assert!(x.dot(y).abs() < 1e-9 && x.dot(z).abs() < 1e-9);
    }
}
