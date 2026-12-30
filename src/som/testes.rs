use glam::DVec3;

use super::*;
use crate::{mundo::Bloco, pisada::Jeito};

/// O número do som diz qual pedido é.
fn pedir(som: usize, nasceu: Instant) -> Pedido {
    let toque = Toque {
        som,
        volume: 1.0,
        lado: 0.0,
        tom: 1.0,
        corte: f32::INFINITY,
    };
    Pedido { toque, nasceu }
}

fn vencido(som: usize) -> Pedido {
    pedir(som, Instant::now() - 2 * VALIDADE)
}

/// Nunca vence, para o teste não depender da pressa do computador.
fn novo(som: usize) -> Pedido {
    pedir(som, Instant::now() + Duration::from_secs(3600))
}

#[test]
fn o_aparelho_que_demora_a_abrir_volta_em_silencio() {
    let (pedidos, chegada) = sync_channel(ESPERA);
    let (saida, tocados) = sync_channel(ESPERA);
    let mut jogo = Some(pedidos);
    let mut saida = Some(Saida {
        pedidos: saida,
        aparelho: (),
    });
    cuidar_do_aparelho(&chegada, |aberta| {
        // Os três primeiros passos vencem enquanto a saída abre. Depois, o jogo fecha.
        if let Some(jogo) = jogo.take() {
            for pedido in [vencido(0), vencido(1), vencido(2), novo(3)] {
                jogo.send(pedido).unwrap();
            }
        }
        aberta
            .or_else(|| saida.take())
            .ok_or(ErrorKind::DeviceNotAvailable.into())
    });
    let sons: Vec<_> = tocados.try_iter().map(|pedido| pedido.toque.som).collect();
    assert_eq!(sons, [3]);
}

#[test]
fn o_aparelho_que_travou_nao_toca_o_que_passou() {
    let (pedidos, chegada) = sync_channel(ESPERA);
    let mut mistura = Mistura::nova(48_000, 48_000);
    let mut ouvir = || {
        let mut saida = [0.0; 64];
        comecar_os_novos(&chegada, &mut mistura);
        mistura.preencher(&mut saida, 2, &[vec![i16::MAX; 100]]);
        saida.iter().any(|amostra| *amostra != 0.0)
    };
    pedidos.send(vencido(0)).unwrap();
    assert!(!ouvir());
    pedidos.send(novo(0)).unwrap();
    assert!(ouvir());
}

#[test]
fn com_o_aparelho_parado_a_fila_nao_cresce_nem_segura_o_quadro() {
    let (pedidos, chegada) = sync_channel(ESPERA);
    let mut som = Som {
        passos: Passos::default(),
        pedidos,
    };
    let pisada = Pisada {
        jeito: Jeito::Andando,
        bloco: Bloco::Grama,
        lugar: DVec3::ZERO,
    };
    for _ in 0..10 * ESPERA {
        som.pisar(&pisada, 0.0, 1.0);
    }
    assert_eq!(chegada.try_iter().count(), ESPERA);
}
