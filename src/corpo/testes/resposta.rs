//! O que o nosso corpo faz e o do Minecraft não faz.

use super::*;

const PULAR: Pedido = Pedido {
    pular: true,
    ..NADA
};

/// Pula, pede outro pulo um pouco antes do chão e diz quantas vezes saiu dele.
fn contar_pulos(passos_antes_do_chao: u32) -> usize {
    let mundo = montar(&[]);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    let (toque, volta) = (4, 113);
    let mut estava_no_chao = true;
    let mut pulos = 0;
    for passo in 0..700 {
        let pede = |comeco| (comeco..comeco + toque).contains(&passo);
        let pedido = if pede(0) || pede(volta - passos_antes_do_chao) {
            PULAR
        } else {
            NADA
        };
        corpo.andar(pedido, NORTE, &mundo);
        pulos += usize::from(estava_no_chao && !corpo.esta_no_chao);
        estava_no_chao = corpo.esta_no_chao;
    }
    pulos
}

#[test]
fn o_pulo_pedido_logo_antes_do_chao_vale_uma_vez() {
    for (antes_do_chao, pulos) in [(30, 2), (60, 2), (90, 2), (150, 1), (300, 1)] {
        let contados = contar_pulos(antes_do_chao / PASSO.as_millis() as u32);
        assert_eq!(contados, pulos, "a {antes_do_chao} ms do chão");
    }
}

#[test]
fn raspar_na_parede_nao_para_a_corrida_e_bater_de_frente_para() {
    let mundo = montar(&[([1, 0, -40], [2, 3, 1])]);
    for (graus, corre) in [(1.0_f64, true), (15.0, true), (45.0, false), (90.0, false)] {
        let direcao = graus.to_radians();
        let mut corpo = nascer(&mundo, 0.69, 0.0, 0.0);
        // Começa a correr com um toque e segue só com a tecla da frente.
        repetir(&mut corpo, CORRER, direcao, &mundo, 1);
        repetir(&mut corpo, FRENTE, direcao, &mundo, 40);
        assert_eq!(corpo.esta_correndo, corre, "a {graus} graus");
    }
}

#[test]
fn os_olhos_descem_sem_tranco_e_o_corpo_agacha_na_hora() {
    let mundo = montar(&[]);
    let mut corpo = nascer(&mundo, 0.0, 0.0, 0.0);
    let mut antes = corpo.medir_altura_dos_olhos();
    for _ in 0..6 * PASSOS {
        corpo.andar(AGACHAR, NORTE, &mundo);
        assert!(corpo.esta_agachado);
        let agora = corpo.medir_altura_dos_olhos();
        // Na descida de um passo só, eram 1,6 bloco por segundo.
        let velocidade = (antes - agora) / PASSO.as_secs_f64();
        assert!((0.0..1.4).contains(&velocidade), "desceu a {velocidade}");
        antes = agora;
    }
    assegurar_perto(antes, OLHOS_AGACHADO, 1e-3);
}
