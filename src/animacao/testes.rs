use glam::{DVec3, IVec3};

use super::*;
use crate::{
    comandos::Pedido,
    mundo::{Bloco, Mundo},
    relogio::PASSO,
};

const CHEIO: Intensidade = Intensidade {
    balanco: 1.0,
    pouso: 1.0,
    corrida: 1.0,
};
/// Quantos passos o corpo dá em 50 ms.
const PASSOS: u32 = 10;

/// Anda por 50 ms.
fn andar(corpo: &mut Corpo, animacao: &mut Animacao, mundo: &Mundo, pedido: Pedido) -> Efeito {
    for _ in 0..PASSOS {
        corpo.andar(pedido, 0.0, mundo);
        animacao.pousar(corpo.queda);
        animacao.avancar(corpo, PASSO.as_secs_f64());
    }
    animacao.calcular(corpo.andado, CHEIO)
}

fn correr() -> Pedido {
    Pedido {
        frente: 1.0,
        correr: true,
        ..Pedido::default()
    }
}

fn tamanho_do_balanco(efeito: Efeito) -> f64 {
    efeito.lado.abs() + efeito.altura.abs()
}

#[test]
fn encostado_na_parede_ou_parado_o_balanco_some() {
    let mut mundo = Mundo::plano();
    let (menor, maior) = (IVec3::new(-3, 0, -9), IVec3::new(3, 3, -8));
    mundo.encher(menor, maior, Some(Bloco::Pedra));
    for solta in [false, true] {
        let (mut corpo, mut animacao) = (Corpo::nascer(DVec3::ZERO), Animacao::default());
        let mut maior: f64 = 0.0;
        for _ in 0..25 {
            let efeito = andar(&mut corpo, &mut animacao, &mundo, correr());
            maior = maior.max(tamanho_do_balanco(efeito));
        }
        assert!(maior > 0.02, "andando, o balanço chegou só a {maior}");
        let pedido = if solta { Pedido::default() } else { correr() };
        for _ in 0..30 {
            andar(&mut corpo, &mut animacao, &mundo, pedido);
        }
        let efeito = andar(&mut corpo, &mut animacao, &mundo, pedido);
        assert!(tamanho_do_balanco(efeito) < 1e-4);
    }
}

/// Solta o corpo de uma altura e devolve o quanto a câmera cedeu e como terminou.
fn cair(altura: f64) -> (f64, f64) {
    let mundo = Mundo::plano();
    let mut corpo = Corpo::nascer(DVec3::new(0.0, altura, 0.0));
    let mut animacao = Animacao::default();
    let mut fundo: f64 = 0.0;
    while corpo.queda == 0.0 {
        corpo.andar(Pedido::default(), 0.0, &mundo);
    }
    animacao.pousar(corpo.queda);
    for _ in 0..1000 {
        animacao.avancar(&corpo, 0.001);
        fundo = fundo.min(animacao.calcular(corpo.andado, CHEIO).altura);
    }
    (-fundo, animacao.calcular(corpo.andado, CHEIO).altura)
}

#[test]
fn a_camera_cede_mais_em_queda_alta_e_volta() {
    let quedas = [1.25, 3.0, 10.0, 100.0].map(cair);
    for par in quedas.windows(2) {
        assert!(par[0].0 < par[1].0);
    }
    assert!(quedas[0].0 > 0.03);
    assert!(quedas[3].0 <= CEDE_NO_MAXIMO + 1e-9);
    assert!(quedas.iter().all(|(_, fim)| fim.abs() < 1e-4));
}

#[test]
fn a_visao_abre_na_corrida_e_volta_sem_tranco() {
    let mundo = Mundo::plano();
    let (mut corpo, mut animacao) = (Corpo::nascer(DVec3::ZERO), Animacao::default());
    let mut aberturas = vec![1.0];
    for passo in 0..80 {
        let pedido = if passo < 40 {
            correr()
        } else {
            Pedido::default()
        };
        for _ in 0..PASSOS {
            corpo.andar(pedido, 0.0, &mundo);
            animacao.avancar(&corpo, PASSO.as_secs_f64());
            aberturas.push(animacao.calcular(corpo.andado, CHEIO).abertura);
        }
    }
    assert!((aberturas[400] - (1.0 + ABERTURA)).abs() < 1e-3);
    assert!((aberturas[800] - 1.0).abs() < 1e-3);
    // A arrancada é macia: a velocidade da abertura também não pode dar um salto.
    let mudancas: Vec<_> = aberturas.windows(2).map(|par| par[1] - par[0]).collect();
    assert!(
        mudancas
            .windows(2)
            .all(|par| (par[1] - par[0]).abs() < 0.001)
    );
}

#[test]
fn os_efeitos_sao_os_mesmos_com_o_jogo_rapido_e_com_o_jogo_pesado() {
    let mundo = Mundo::plano();
    let mut corpo = Corpo::nascer(DVec3::ZERO);
    for _ in 0..20 * PASSOS {
        corpo.andar(correr(), 0.0, &mundo);
    }
    let (mut rapido, mut pesado) = (Animacao::default(), Animacao::default());
    rapido.pousar(12.0);
    pesado.pousar(12.0);
    for _ in 0..100 {
        rapido.avancar(&corpo, 0.001);
    }
    pesado.avancar(&corpo, 0.1);
    let (rapido, pesado) = (
        rapido.calcular(corpo.andado, CHEIO),
        pesado.calcular(corpo.andado, CHEIO),
    );
    assert!((rapido.lado - pesado.lado).abs() < 1e-9);
    assert!((rapido.altura - pesado.altura).abs() < 1e-9);
    assert!((rapido.abertura - pesado.abertura).abs() < 1e-9);
}

#[test]
fn a_cabeca_desce_duas_vezes_e_vai_para_os_lados_uma_vez_por_passada() {
    let animacao = Animacao {
        forca: Mola {
            valor: 1.0,
            velocidade: 0.0,
        },
        ..Animacao::default()
    };
    let efeitos: Vec<_> = (0..=1000)
        .map(|parte| animacao.calcular(PASSADA * f64::from(parte) / 1000.0, CHEIO))
        .collect();
    let contar = |medir: fn(&Efeito) -> f64| {
        let fundos = |trio: &&[Efeito]| {
            medir(&trio[0]) > medir(&trio[1]) && medir(&trio[1]) <= medir(&trio[2])
        };
        efeitos.windows(3).filter(fundos).count()
    };
    assert_eq!(contar(|efeito| efeito.altura), 2);
    assert_eq!(contar(|efeito| efeito.lado), 1);
    // Sobe e desce no mesmo ritmo, sem tranco quando o pé bate no chão.
    let descendo = efeitos
        .windows(2)
        .filter(|par| par[1].altura < par[0].altura);
    assert!((descendo.count() as i32 - 500).abs() <= 2);
}

#[test]
fn o_pe_apoia_quando_a_camera_esta_mais_baixa() {
    let animacao = Animacao {
        forca: Mola {
            valor: 1.0,
            velocidade: 0.0,
        },
        ..Animacao::default()
    };
    let medir = |andado: f64| animacao.calcular(andado, CHEIO);
    for apoio in 1..=6 {
        let andado = medir_apoio(apoio);
        assert_eq!(contar_apoios(andado), apoio);
        assert_eq!(contar_apoios(andado - 1e-9), apoio - 1);
        assert!((medir(andado).altura + ALTURA_DO_BALANCO).abs() < 1e-9);
        // Nos ímpares, quem apoia é o pé direito.
        let ciclo = medir_ciclo(andado);
        assert!((ciclo - if apoio % 2 == 1 { 0.0 } else { 0.5 }).abs() < 1e-9);
    }
}

/// Na primeira versão, a cabeça passava de 2 blocos por segundo na corrida, e enjoava.
#[test]
fn nem_na_corrida_a_cabeca_se_mexe_rapido() {
    const CORRENDO: f64 = 5.612;
    let animacao = Animacao {
        forca: Mola {
            valor: CORRENDO / ANDANDO,
            velocidade: 0.0,
        },
        ..Animacao::default()
    };
    let trecho = PASSADA / 1000.0;
    for parte in 0..1000 {
        let andado = trecho * f64::from(parte);
        let antes = animacao.calcular(andado, CHEIO);
        let depois = animacao.calcular(andado + trecho, CHEIO);
        let caminho = (depois.lado - antes.lado).hypot(depois.altura - antes.altura);
        assert!(caminho / trecho * CORRENDO < 1.0);
    }
}

#[test]
fn no_ar_o_balanco_some_e_a_distancia_nao_conta() {
    let mundo = Mundo::plano();
    let (mut corpo, mut animacao) = (Corpo::nascer(DVec3::ZERO), Animacao::default());
    for _ in 0..25 {
        andar(&mut corpo, &mut animacao, &mundo, correr());
    }
    // No meio da passada, o balanço para o lado está no máximo.
    let medir = |animacao: &Animacao| animacao.calcular(PASSADA / 4.0, CHEIO).lado;
    assert!(medir(&animacao) > 0.02);

    let andado = corpo.andado;
    let pulo = Pedido {
        pular: true,
        ..correr()
    };
    for _ in 0..10 {
        andar(&mut corpo, &mut animacao, &mundo, pulo);
    }
    assert!(!corpo.esta_no_chao() && corpo.medir_velocidade() > 5.0);
    assert!(medir(&animacao) < 1e-3);
    assert_eq!(corpo.andado, andado);
}
