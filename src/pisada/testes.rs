use std::time::Duration;

use glam::IVec3;
use winit::keyboard::KeyCode;

use super::*;
use crate::{comandos::Pedido, partida::Partida};

const FRENTE: KeyCode = KeyCode::KeyW;
const CORRER: KeyCode = KeyCode::ControlLeft;
const AGACHAR: KeyCode = KeyCode::ShiftLeft;
const PULAR: KeyCode = KeyCode::Space;

/// Um corpo parado no chão de grama, já apoiado.
fn comecar(mundo: Mundo) -> Partida {
    let mut partida = Partida::comecar();
    partida.mundo = mundo;
    assert_eq!(jogar(&mut partida, 500, 10), [], "nascer não é pisar");
    partida
}

/// Avança em quadros do mesmo tamanho e junta as pisadas. Os tempos são em milissegundos.
fn jogar(partida: &mut Partida, tempo: u64, quadro: u64) -> Vec<Pisada> {
    (0..tempo / quadro)
        .flat_map(|_| {
            partida.avancar(Duration::from_millis(quadro));
            partida.pisadas().to_vec()
        })
        .collect()
}

fn apertar(partida: &mut Partida, teclas: &[KeyCode]) {
    for tecla in teclas {
        partida.mudar_tecla(*tecla, true);
    }
}

fn andar(mundo: Mundo, teclas: &[KeyCode], tempo: u64) -> Vec<Pisada> {
    let mut partida = comecar(mundo);
    apertar(&mut partida, teclas);
    jogar(&mut partida, tempo, 10)
}

fn pousou(pisada: &Pisada) -> bool {
    matches!(pisada.jeito, Jeito::Pousando(_))
}

#[test]
fn as_pisadas_sao_as_mesmas_em_qualquer_fps() {
    let jogar_em = |quadro: u64| {
        let mut partida = comecar(Mundo::plano());
        apertar(&mut partida, &[FRENTE, CORRER]);
        let mut pisadas = jogar(&mut partida, 2000, quadro);
        partida.mudar_tecla(PULAR, true);
        pisadas.extend(jogar(&mut partida, 2000, quadro));
        partida.mudar_tecla(PULAR, false);
        pisadas.extend(jogar(&mut partida, 2000, quadro));
        pisadas
    };
    let certas = jogar_em(1);
    assert!(certas.iter().any(pousou) && !certas.iter().all(pousou));
    for quadro in [4, 10, 50, 100, 250] {
        assert_eq!(jogar_em(quadro), certas, "com quadros de {quadro} ms");
    }
}

#[test]
fn os_pes_se_alternam_a_cada_dois_blocos() {
    let pisadas = andar(Mundo::plano(), &[FRENTE], 6000);
    assert!(pisadas.len() >= 12, "só {} pisadas", pisadas.len());
    for par in pisadas.windows(2) {
        assert!((par[0].lugar.z - par[1].lugar.z - 2.0).abs() < 1e-9);
        assert!((par[0].lugar.x + par[1].lugar.x).abs() < 1e-9);
    }
    assert!(pisadas[0].lugar.x > 0.0, "o primeiro é o direito");
}

#[test]
fn cada_pe_sente_o_proprio_bloco() {
    let mut mundo = Mundo::plano();
    let (menor, maior) = (IVec3::new(-3, -1, -30), IVec3::new(0, 0, 3));
    mundo.encher(menor, maior, Some(Bloco::Tabua));
    let blocos: Vec<_> = andar(mundo, &[FRENTE], 4000)
        .iter()
        .map(|pisada| pisada.bloco)
        .collect();
    assert_eq!(blocos[..4], [Bloco::Grama, Bloco::Tabua].repeat(2));
}

#[test]
fn empurrar_a_parede_nao_faz_som() {
    let mut mundo = Mundo::plano();
    let (menor, maior) = (IVec3::new(-3, 0, -6), IVec3::new(3, 3, -5));
    mundo.encher(menor, maior, Some(Bloco::Pedra));
    let mut partida = comecar(mundo);
    apertar(&mut partida, &[FRENTE]);
    assert_eq!(jogar(&mut partida, 3000, 10).len(), 2);
    assert_eq!(jogar(&mut partida, 3000, 10), []);
}

#[test]
fn o_jeito_acompanha_correr_e_agachar() {
    for (teclas, jeito) in [
        (&[FRENTE][..], Jeito::Andando),
        (&[FRENTE, CORRER], Jeito::Correndo),
        (&[FRENTE, AGACHAR], Jeito::Agachado),
    ] {
        let pisadas = andar(Mundo::plano(), teclas, 5000);
        assert!(!pisadas.is_empty());
        assert!(pisadas.iter().all(|pisada| pisada.jeito == jeito));
    }
}

#[test]
fn nenhum_passo_soa_colado_no_pouso() {
    // Pular em vários pontos da passada passa por todos os casos perto do apoio.
    for espera in (0..1000).step_by(50) {
        let mut partida = comecar(Mundo::plano());
        apertar(&mut partida, &[FRENTE]);
        let mut pisadas = jogar(&mut partida, 1000 + espera, 10);
        partida.mudar_tecla(PULAR, true);
        pisadas.extend(jogar(&mut partida, 50, 10));
        partida.mudar_tecla(PULAR, false);
        pisadas.extend(jogar(&mut partida, 2000, 10));
        assert_eq!(pisadas.iter().filter(|pisada| pousou(pisada)).count(), 1);
        let pouso = pisadas.iter().position(pousou).unwrap();
        let distancia = pisadas[pouso].lugar.z - pisadas[pouso + 1].lugar.z;
        assert!(distancia >= 1.0 - 1e-9, "aos {espera} ms, só {distancia}");
    }
}

#[test]
fn a_queda_mais_alta_chega_mais_rapida() {
    let cair = |altura: i32| {
        let mut mundo = Mundo::plano();
        let topo = IVec3::new(1, altura, 2);
        mundo.encher(IVec3::new(-1, 0, -1), topo, Some(Bloco::Pedra));
        let mut partida = Partida::comecar();
        partida.mundo = mundo;
        partida.levar(DVec3::new(0.0, f64::from(altura), 0.0));
        apertar(&mut partida, &[FRENTE]);
        let pisadas = jogar(&mut partida, 3000, 10);
        let pouso = pisadas.iter().find(|pisada| pousou(pisada)).unwrap();
        assert_eq!(pouso.bloco, Bloco::Grama);
        let Jeito::Pousando(queda) = pouso.jeito else {
            unreachable!()
        };
        queda
    };
    let quedas = [1, 3, 8].map(cair);
    assert!(
        quedas[0] > 0.0 && quedas[0] < quedas[1] && quedas[1] < quedas[2],
        "{quedas:?}"
    );
}

#[test]
fn na_beirada_soa_o_bloco_que_segura_o_corpo() {
    let mut mundo = Mundo::plano();
    let coluna = IVec3::new(0, 4, 0);
    mundo.encher(coluna, coluna + IVec3::ONE, Some(Bloco::Tronco));
    // O meio do corpo já passou da borda, e só a ponta dele ainda se apoia.
    let pes = DVec3::new(1.2, 5.0, 0.5);
    assert_eq!(achar_embaixo(&mundo, pes), None);
    assert_eq!(achar_apoio(&mundo, pes), Some(Bloco::Tronco));
    // Com dois blocos embaixo, vale o que segura mais.
    let vizinho = IVec3::new(1, 4, 0);
    mundo.encher(vizinho, vizinho + IVec3::ONE, Some(Bloco::Areia));
    assert_eq!(achar_apoio(&mundo, pes), Some(Bloco::Areia));
    assert_eq!(achar_apoio(&mundo, pes + DVec3::Y * 3.0), None);
}

/// No passo em que o corpo chega ao chão, ele ainda vem pelo ar.
#[test]
fn a_distancia_do_pouso_nao_vira_um_passo() {
    let mundo = Mundo::plano();
    let pedido = Pedido {
        frente: 1.0,
        ..Pedido::default()
    };
    let mut perto_do_apoio = 0;
    // O corpo anda poucos milímetros no passo em que pousa.
    for andado in (0..2000).map(|milimetro| f64::from(milimetro) / 1000.0) {
        let mut agora = Corpo::nascer(DVec3::new(0.0, 1.0, 0.0));
        agora.andado = andado;
        let mut antes = agora.clone();
        while !agora.esta_no_chao() {
            antes = agora.clone();
            agora.andar(pedido, 0.0, &mundo);
        }
        let mut compasso = Compasso {
            contados: contar_apoios(antes.andado),
            calado_ate: 0.0,
        };
        perto_do_apoio += contar_apoios(agora.andado) - compasso.contados;
        assert_eq!(compasso.andar([&antes, &agora], 1.0, 0.0, &mundo), None);
    }
    assert!(perto_do_apoio > 0);
}

/// Na ponta da ponte, o corpo encosta e, no mesmo passo, já sai de cima dela.
#[test]
fn o_pouso_soa_no_bloco_que_parou_a_queda() {
    let mut mundo = Mundo::plano();
    mundo.encher(
        IVec3::new(-1, 2, 0),
        IVec3::new(2, 3, 4),
        Some(Bloco::Tabua),
    );
    let correr = Pedido {
        frente: 1.0,
        correr: true,
        ..Pedido::default()
    };
    let mut ja_sairam = 0;
    for milimetro in 0..1000 {
        let pes = DVec3::new(0.5, 3.5, f64::from(milimetro) / 1000.0 - 0.3);
        let mut corpo = Corpo::nascer(pes);
        while !corpo.esta_no_chao() {
            corpo.andar(correr, 0.0, &mundo);
        }
        if corpo.pes.y == 3.0 {
            let pisada = Compasso::default().pousar(&corpo, &mundo).unwrap();
            assert_eq!(pisada.bloco, Bloco::Tabua, "saindo de {pes}");
            ja_sairam += u32::from(achar_apoio(&mundo, corpo.pes).is_none());
        }
    }
    assert!(ja_sairam > 0);
}
