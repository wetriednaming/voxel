//! Compara o corpo com a tabela de `docs/pesquisa/camera-e-movimento.md`.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use glam::IVec3;

use super::*;
use crate::{colisao::esta_dentro_de_um_bloco, mundo::Caixa, pista};

const NORTE: f64 = 0.0;
const PASSOS_POR_SEGUNDO: f64 = 20.0;

const FRENTE: Pedido = Pedido {
    lado: 0.0,
    frente: 1.0,
    pular: false,
    correr: false,
    agachar: false,
};
const CORRER: Pedido = Pedido {
    correr: true,
    ..FRENTE
};
const AGACHAR: Pedido = Pedido {
    agachar: true,
    ..FRENTE
};
const NADA: Pedido = Pedido {
    frente: 0.0,
    ..FRENTE
};

fn montar(caixas: &[([i32; 3], [i32; 3])]) -> Mundo {
    let caixas = caixas
        .iter()
        .map(|(menor, maior)| Caixa {
            menor: IVec3::from_array(*menor),
            maior: IVec3::from_array(*maior),
        })
        .collect();
    Mundo { caixas }
}

/// Um corpo que já pousou.
fn nascer(mundo: &Mundo, x: f64, y: f64, z: f64) -> Corpo {
    let mut corpo = Corpo::nascer(DVec3::new(x, y, z));
    repetir(&mut corpo, NADA, NORTE, mundo, 2);
    assert!(corpo.esta_no_chao);
    corpo
}

fn repetir(corpo: &mut Corpo, pedido: Pedido, direcao: f64, mundo: &Mundo, passos: u32) {
    for _ in 0..passos {
        corpo.andar(pedido, direcao, mundo);
    }
}

fn medir_velocidade(pedido: Pedido, passos: u32) -> f64 {
    let mundo = montar(&[]);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    repetir(&mut corpo, pedido, NORTE, &mundo, 120);
    let inicio = corpo.pes;
    repetir(&mut corpo, pedido, NORTE, &mundo, passos);
    let andado = corpo.pes - inicio;
    andado.x.hypot(andado.z) / f64::from(passos) * PASSOS_POR_SEGUNDO
}

fn assegurar_perto(valor: f64, esperado: f64, folga: f64) {
    assert!(
        (valor - esperado).abs() <= folga,
        "deu {valor}, e o esperado era {esperado}"
    );
}

#[test]
fn as_velocidades_sao_as_da_tabela() {
    assegurar_perto(medir_velocidade(FRENTE, 100), 4.317, 0.001);
    assegurar_perto(medir_velocidade(CORRER, 100), 5.612, 0.001);
    assegurar_perto(medir_velocidade(AGACHAR, 100), 1.3, 0.01);
    let correr_pulando = Pedido {
        pular: true,
        ..CORRER
    };
    // Um pulo dura 12 passos, então 120 passos são dez pulos inteiros.
    assegurar_perto(medir_velocidade(correr_pulando, 120), 7.127, 0.01);
}

#[test]
fn andar_na_diagonal_nao_passa_da_forca_de_duas_teclas() {
    let diagonal = Pedido {
        lado: 1.0,
        ..FRENTE
    };
    assegurar_perto(medir_velocidade(diagonal, 100), 4.317 / 0.98, 0.001);
}

#[test]
fn o_pulo_sobe_e_dura_como_na_tabela() {
    let mundo = montar(&[]);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    let pular = Pedido {
        pular: true,
        ..NADA
    };
    corpo.andar(pular, NORTE, &mundo);
    let (mut topo, mut passos) = (corpo.pes.y, 1);
    while !corpo.esta_no_chao {
        corpo.andar(NADA, NORTE, &mundo);
        topo = topo.max(corpo.pes.y);
        passos += 1;
    }
    assegurar_perto(topo, 1.249, 0.001);
    assert_eq!((passos, corpo.pes.y), (12, 0.0));
}

#[test]
fn segurar_o_pulo_embaixo_de_um_teto_repete_a_cada_meio_segundo() {
    let mundo = montar(&[([-1, 2, -1], [1, 3, 1])]);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    let pular = Pedido {
        pular: true,
        ..NADA
    };
    let mut pulos = Vec::new();
    for passo in 0..41 {
        let estava_no_chao = corpo.esta_no_chao;
        corpo.andar(pular, NORTE, &mundo);
        if estava_no_chao && corpo.pes.y > 0.0 {
            pulos.push(passo);
        }
    }
    assert_eq!(pulos, [0, 10, 20, 30, 40]);
}

#[test]
fn a_arrancada_e_o_freio_sao_os_da_pesquisa() {
    let mundo = montar(&[]);
    for (pedido, freio) in [(FRENTE, 0.25), (CORRER, 0.33)] {
        let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
        let mut passos = Vec::new();
        for _ in 0..60 {
            let antes = corpo.pes.z;
            corpo.andar(pedido, NORTE, &mundo);
            passos.push(antes - corpo.pes.z);
        }
        let cheia = passos[59];
        assegurar_perto(passos[0] / cheia, 0.45, 0.01);
        assert!(passos[3] / cheia > 0.9);
        let solta = corpo.pes.z;
        repetir(&mut corpo, NADA, NORTE, &mundo, 20);
        assegurar_perto(solta - corpo.pes.z, freio, 0.015);
    }
}

#[test]
fn dois_toques_para_a_frente_comecam_a_correr() {
    let mundo = montar(&[]);
    for (espera, corre) in [(5, true), (8, false)] {
        let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
        corpo.andar(FRENTE, NORTE, &mundo);
        repetir(&mut corpo, NADA, NORTE, &mundo, espera);
        corpo.andar(FRENTE, NORTE, &mundo);
        assert_eq!(corpo.esta_correndo, corre, "com {espera} passos de espera");
    }
}

#[test]
fn encostado_na_parede_o_corpo_nao_treme() {
    let mundo = montar(&[([-3, 0, -4], [3, 3, -3])]);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    repetir(&mut corpo, CORRER, NORTE, &mundo, 40);
    let parado = corpo.pes;
    assegurar_perto(parado.z, -2.7, 1e-9);
    for _ in 0..100 {
        corpo.andar(CORRER, NORTE, &mundo);
        assert_eq!(corpo.pes, parado);
    }
}

#[test]
fn raspar_em_uma_parede_de_blocos_nao_enrosca() {
    // Blocos separados, para haver uma emenda a cada um.
    let blocos: Vec<_> = (-60..0).map(|z| ([1, 0, z], [2, 3, z + 1])).collect();
    let mundo = montar(&blocos);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    // Na diagonal, contra a parede do leste.
    repetir(&mut corpo, FRENTE, FRAC_PI_4, &mundo, 40);
    let mut antes = corpo.pes.z;
    corpo.andar(FRENTE, FRAC_PI_4, &mundo);
    let passo = antes - corpo.pes.z;
    assert!(passo > 0.1);
    for _ in 0..150 {
        antes = corpo.pes.z;
        corpo.andar(FRENTE, FRAC_PI_4, &mundo);
        assegurar_perto(antes - corpo.pes.z, passo, 1e-9);
        assegurar_perto(corpo.pes.x, 0.7, 1e-6);
    }
}

#[test]
fn agachado_ele_nao_cai_da_borda() {
    let mundo = montar(&[([-1, 0, -1], [1, 3, 1])]);
    for oitavo in 0..8 {
        let mut corpo = nascer(&mundo, 0.0, 3.0, 0.0);
        let direcao = f64::from(oitavo) * FRAC_PI_4;
        repetir(&mut corpo, AGACHAR, direcao, &mundo, 200);
        assert_eq!(corpo.pes.y, 3.0);
        let longe = corpo.pes.x.abs().max(corpo.pes.z.abs());
        assert!(longe > 1.29, "parou antes da borda, em {longe}");
        // Levantar não pode empurrar o corpo para fora.
        repetir(&mut corpo, NADA, direcao, &mundo, 40);
        assert_eq!(corpo.pes.y, 3.0);
    }
}

#[test]
fn sem_agachar_ele_cai_da_borda() {
    let mundo = montar(&[([-1, 0, -1], [1, 3, 1])]);
    let mut corpo = nascer(&mundo, 0.0, 3.0, 0.0);
    repetir(&mut corpo, FRENTE, NORTE, &mundo, 40);
    assert_eq!(corpo.pes.y, 0.0);
}

#[test]
fn uma_queda_alta_nao_atravessa_o_chao() {
    let mundo = montar(&[([-1, 0, -1], [1, 1, 1])]);
    let mut corpo = Corpo::nascer(DVec3::new(0.0, 300.0, 0.0));
    repetir(&mut corpo, NADA, NORTE, &mundo, 400);
    assert_eq!(corpo.pes.y, 1.0);
}

/// Anda ao acaso pela pista. A semente fixa repete sempre o mesmo caminho.
#[test]
fn o_corpo_nunca_entra_em_um_bloco() {
    let mundo = pista::montar();
    let mut sorte: u64 = 20261229;
    let mut sortear = |ate: u64| {
        sorte = sorte
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (sorte >> 33) % ate
    };
    for volta in 0..60 {
        let inicio = DVec3::new(sortear(24) as f64 - 10.0, 4.0, -(sortear(30) as f64));
        let mut corpo = Corpo::nascer(inicio);
        for _ in 0..60 {
            let pedido = Pedido {
                lado: sortear(3) as f64 - 1.0,
                frente: sortear(3) as f64 - 1.0,
                pular: sortear(2) == 0,
                correr: sortear(2) == 0,
                agachar: sortear(4) == 0,
            };
            let direcao = sortear(4) as f64 * FRAC_PI_2 + sortear(90) as f64 / 90.0;
            for _ in 0..sortear(15) {
                corpo.andar(pedido, direcao, &mundo);
                assert!(
                    !esta_dentro_de_um_bloco(&mundo, corpo.pes),
                    "volta {volta}, em {}",
                    corpo.pes
                );
            }
        }
    }
}
