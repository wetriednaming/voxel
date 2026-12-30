//! O que cada controle promete, com o corpo de verdade. Os tempos são em milissegundos.

use glam::{DVec3, IVec3};

use super::*;
use crate::{
    colisao::esta_dentro_de_um_bloco,
    comandos::Pedido,
    corpo::{Corpo, OLHOS_EM_PE},
    mundo::{Bloco, Mundo},
    terreno,
};

const CURTOS: [Controle; 2] = [Controle::Pronto, Controle::Firme];
const NORTE: f64 = 0.0;

const NADA: Pedido = Pedido {
    lado: 0.0,
    frente: 0.0,
    toques_na_frente: 0,
    pular: false,
    correr: false,
    agachar: false,
};
const FRENTE: Pedido = Pedido {
    frente: 1.0,
    ..NADA
};
const CORRER: Pedido = Pedido {
    correr: true,
    ..FRENTE
};
const AGACHAR: Pedido = Pedido {
    agachar: true,
    ..FRENTE
};
const PULAR: Pedido = Pedido {
    pular: true,
    ..NADA
};

fn nascer(controle: Controle, mundo: &Mundo, pes: DVec3) -> Corpo {
    let mut corpo = Corpo::nascer(pes);
    corpo.controle = controle;
    jogar(&mut corpo, NADA, NORTE, mundo, 100);
    assert!(corpo.esta_no_chao());
    corpo
}

/// Segura as teclas por um tempo e devolve o corpo em cada passo.
fn jogar(
    corpo: &mut Corpo,
    pedido: Pedido,
    direcao: f64,
    mundo: &Mundo,
    tempo: u128,
) -> Vec<Corpo> {
    (0..tempo / corpo.controle.passo().as_millis())
        .map(|_| {
            corpo.andar(pedido, direcao, mundo);
            corpo.clone()
        })
        .collect()
}

/// O mundo de teste acaba 72 blocos ao norte, e o corpo precisa parar antes.
fn medir_velocidade(controle: Controle, pedido: Pedido, tempo: u128) -> f64 {
    let mundo = Mundo::plano();
    let mut corpo = nascer(controle, &mundo, DVec3::Z * 20.0);
    jogar(&mut corpo, pedido, NORTE, &mundo, 4000);
    let inicio = corpo.pes.z;
    jogar(&mut corpo, pedido, NORTE, &mundo, tempo);
    (inicio - corpo.pes.z) / (tempo as f64 / 1000.0)
}

#[test]
fn as_velocidades_nao_mudam_com_o_controle() {
    for controle in CURTOS {
        for (pedido, esperada) in [(FRENTE, 4.317), (CORRER, 5.612), (AGACHAR, 1.3)] {
            let velocidade = medir_velocidade(controle, pedido, 5000);
            assert!((velocidade - esperada).abs() < 0.01, "deu {velocidade}");
        }
        let correr_pulando = Pedido {
            pular: true,
            ..CORRER
        };
        let velocidade = medir_velocidade(controle, correr_pulando, 5700);
        println!("correr pulando: {velocidade}");
        assert!((velocidade - 7.127).abs() < 0.2, "deu {velocidade}");
    }
}

#[test]
fn so_o_firme_encurta_a_parada() {
    let mundo = Mundo::plano();
    let deslizar = |controle| {
        let mut corpo = nascer(controle, &mundo, DVec3::ZERO);
        jogar(&mut corpo, FRENTE, NORTE, &mundo, 2000);
        let solta = corpo.pes.z;
        jogar(&mut corpo, NADA, NORTE, &mundo, 2000);
        solta - corpo.pes.z
    };
    let [minecraft, pronto, firme] =
        [Controle::Minecraft, Controle::Pronto, Controle::Firme].map(deslizar);
    assert!((minecraft - pronto).abs() < 0.01, "{minecraft} e {pronto}");
    assert!(firme < 0.85 * pronto, "{firme} e {pronto}");
}

/// Pula, pede outro pulo um pouco antes do chão e diz quantas vezes saiu dele.
fn contar_pulos(controle: Controle, antes_do_chao: u128) -> usize {
    let mundo = Mundo::plano();
    let mut corpo = nascer(controle, &mundo, DVec3::ZERO);
    let mut caminho = jogar(&mut corpo, PULAR, NORTE, &mundo, 20);
    let no_ar = 565 - 20 - antes_do_chao;
    caminho.extend(jogar(&mut corpo, NADA, NORTE, &mundo, no_ar));
    assert!(!corpo.esta_no_chao());
    caminho.extend(jogar(&mut corpo, PULAR, NORTE, &mundo, 20));
    caminho.extend(jogar(&mut corpo, NADA, NORTE, &mundo, 3000));
    1 + caminho
        .windows(2)
        .filter(|par| par[0].esta_no_chao() && !par[1].esta_no_chao())
        .count()
}

#[test]
fn o_pulo_pedido_logo_antes_do_chao_vale_uma_vez() {
    for controle in CURTOS {
        for (antes_do_chao, pulos) in [(30, 2), (60, 2), (90, 2), (150, 1), (300, 1)] {
            let contados = contar_pulos(controle, antes_do_chao);
            assert_eq!(contados, pulos, "a {antes_do_chao} ms do chão");
        }
    }
}

#[test]
fn raspar_na_parede_nao_para_a_corrida_e_bater_de_frente_para() {
    let mut mundo = Mundo::plano();
    mundo.encher(
        IVec3::new(1, 0, -40),
        IVec3::new(2, 3, 1),
        Some(Bloco::Pedra),
    );
    let correr = |controle, graus: f64| {
        let mut corpo = nascer(controle, &mundo, DVec3::new(0.69, 0.0, 0.0));
        let direcao = graus.to_radians();
        // Começa a correr com um toque e segue só com a tecla da frente.
        jogar(&mut corpo, CORRER, direcao, &mundo, 50);
        jogar(&mut corpo, FRENTE, direcao, &mundo, 2000);
        corpo.esta_correndo()
    };
    for controle in CURTOS {
        for (graus, corre) in [(1.0, true), (15.0, true), (45.0, false), (90.0, false)] {
            assert_eq!(correr(controle, graus), corre, "a {graus} graus");
        }
    }
    assert!(!correr(Controle::Minecraft, 1.0));
}

#[test]
fn os_olhos_descem_sem_tranco_e_o_corpo_agacha_na_hora() {
    let mundo = Mundo::plano();
    for controle in CURTOS {
        let mut corpo = nascer(controle, &mundo, DVec3::ZERO);
        let caminho = jogar(&mut corpo, AGACHAR, NORTE, &mundo, 300);
        assert!(caminho[0].esta_agachado());
        let alturas: Vec<_> = caminho.iter().map(Corpo::medir_altura_dos_olhos).collect();
        assert!(alturas[0] < OLHOS_EM_PE && alturas[0] > OLHOS_EM_PE - 0.01);
        assert!(alturas.windows(2).all(|par| par[1] < par[0]));
        assert!((alturas[alturas.len() - 1] - 1.54).abs() < 1e-3);
    }
}

#[test]
fn agachado_no_passo_curto_ele_nao_cai_da_borda() {
    let mut mundo = Mundo::plano();
    mundo.encher(
        IVec3::new(-1, 0, -1),
        IVec3::new(1, 3, 1),
        Some(Bloco::Pedra),
    );
    for controle in CURTOS {
        for oitavo in 0..8 {
            let direcao = f64::from(oitavo) * std::f64::consts::FRAC_PI_4;
            let mut corpo = nascer(controle, &mundo, DVec3::Y * 3.0);
            jogar(&mut corpo, AGACHAR, direcao, &mundo, 10_000);
            let longe = corpo.pes.x.abs().max(corpo.pes.z.abs());
            assert!(longe > 1.29, "parou antes da borda, em {longe}");
            jogar(&mut corpo, NADA, direcao, &mundo, 2000);
            assert_eq!(corpo.pes.y, 3.0);
        }
    }
}

/// Pula agachado para fora e para dentro, saindo de vários lugares perto da borda.
#[test]
fn pousar_agachado_na_borda_no_passo_curto_nao_deixa_cair() {
    let mundo = terreno::montar();
    let pular = Pedido {
        pular: true,
        ..FRENTE
    };
    for controle in CURTOS {
        for centesimo in 0..60 {
            let inicio = -12.5 - f64::from(centesimo) / 100.0;
            let mut corpo = nascer(controle, &mundo, DVec3::new(0.0, 3.0, inicio));
            jogar(&mut corpo, pular, NORTE, &mundo, 50);
            while !corpo.esta_no_chao() {
                corpo.andar(AGACHAR, NORTE, &mundo);
            }
            if corpo.pes.y < 3.0 {
                // Passou da borda ainda no ar, e o pulo é livre.
                continue;
            }
            jogar(&mut corpo, AGACHAR, NORTE, &mundo, 1000);
            assert_eq!(corpo.pes.y, 3.0, "caiu saindo de {inicio}");
        }
    }
}

/// Anda ao acaso pelo terreno. A semente fixa repete sempre o mesmo caminho.
#[test]
fn no_passo_curto_o_corpo_nunca_entra_em_um_bloco() {
    let mundo = terreno::montar();
    let mut sorte: u64 = 20261230;
    let mut sortear = |ate: u64| {
        sorte = sorte
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (sorte >> 33) % ate
    };
    for volta in 0..60 {
        let mut corpo = Corpo::nascer(DVec3::new(
            sortear(34) as f64 - 14.0,
            20.0,
            -(sortear(36) as f64),
        ));
        corpo.controle = CURTOS[volta % 2];
        for _ in 0..60 {
            let pedido = Pedido {
                lado: sortear(3) as f64 - 1.0,
                frente: sortear(3) as f64 - 1.0,
                toques_na_frente: 0,
                pular: sortear(2) == 0,
                correr: sortear(2) == 0,
                agachar: sortear(4) == 0,
            };
            let direcao = sortear(360) as f64;
            let tempo = u128::from(sortear(15)) * 50;
            for corpo in jogar(&mut corpo, pedido, direcao.to_radians(), &mundo, tempo) {
                assert!(
                    !esta_dentro_de_um_bloco(&mundo, corpo.pes),
                    "volta {volta}, em {}",
                    corpo.pes
                );
            }
        }
    }
}
