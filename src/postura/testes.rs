use glam::IVec3;

use super::*;
use crate::{
    animacao::medir_apoio,
    caixa::Caixa,
    comandos::Pedido,
    corpo::OLHOS_EM_PE,
    mundo::{Bloco, Mundo},
    relogio::PASSO,
    vulto::{Vulto, montar},
};

/// Quantos passos o corpo dá em 50 ms, e quantos quadros há em cada um.
const PASSOS: u32 = 10;
const QUADROS: u32 = 2;

const PARADO: Pedido = Pedido {
    lado: 0.0,
    frente: 0.0,
    toques_na_frente: 0,
    pular: false,
    correr: false,
    agachar: false,
};
const ANDAR: Pedido = Pedido {
    frente: 1.0,
    ..PARADO
};
const CORRER: Pedido = Pedido {
    correr: true,
    ..ANDAR
};
const AGACHAR: Pedido = Pedido {
    agachar: true,
    ..ANDAR
};

/// Um corpo virado para o norte, com os gestos dele.
struct Cena {
    mundo: Mundo,
    corpo: Corpo,
    gestos: Gestos,
}

impl Cena {
    fn montar() -> Self {
        let mut cena = Self {
            mundo: Mundo::plano(),
            corpo: Corpo::nascer(DVec3::ZERO),
            gestos: Gestos::default(),
        };
        cena.jogar(PARADO, 10);
        cena
    }

    /// O tempo é em partes de 50 ms. Devolve o corpo de cada quadro, como se os pés estivessem sempre no zero.
    fn jogar(&mut self, pedido: Pedido, partes: u32) -> Vec<Vulto> {
        let mut vultos = Vec::new();
        for _ in 0..partes * PASSOS {
            let antes = self.corpo.clone();
            self.gestos.pousar(antes.queda);
            self.corpo.andar(pedido, 0.0, &self.mundo);
            for quadro in 1..=QUADROS {
                self.gestos.avancar(&self.corpo, medir_quadro());
                let fracao = f64::from(quadro) / f64::from(QUADROS);
                let andado = antes.andado.lerp(self.corpo.andado, fracao);
                let postura = self.gestos.posar(andado, 0.0, 0.0);
                vultos.push(montar(DVec3::ZERO, 0.0, &postura));
            }
        }
        vultos
    }

    /// A pose para uma distância andada, no ritmo em que o corpo está.
    fn posar_em(&self, andado: f64) -> Vulto {
        montar(DVec3::ZERO, 0.0, &self.gestos.posar(andado, 0.0, 0.0))
    }
}

/// Em segundos.
fn medir_quadro() -> f64 {
    PASSO.as_secs_f64() / f64::from(QUADROS)
}

fn medir_fundo(caixa: &Caixa) -> f64 {
    caixa.centro.y - caixa.meios.iter().map(|meio| meio.y.abs()).sum::<f64>()
}

/// Onde os pés ficam em `Vulto::caixas`, o da direita e o da esquerda.
const PES: [usize; 2] = [6, 11];
const ANTEBRACOS: [usize; 2] = [3, 8];

#[test]
fn o_pe_que_apoia_esta_na_frente_e_no_chao_no_instante_do_som() {
    for pedido in [ANDAR, CORRER, AGACHAR] {
        let mut cena = Cena::montar();
        cena.jogar(pedido, 40);
        for apoio in 1..=6 {
            let vulto = cena.posar_em(medir_apoio(apoio));
            // Nos ímpares, quem apoia é o direito.
            let [este, outro] = if apoio % 2 == 1 {
                PES
            } else {
                [PES[1], PES[0]]
            };
            let [este, outro] = [este, outro].map(|qual| vulto.caixas[qual]);
            assert!(medir_fundo(&este).abs() < 0.05, "{}", medir_fundo(&este));
            assert!(este.centro.z < -0.15 && este.centro.z < outro.centro.z);
        }
    }
}

#[test]
fn os_pes_nao_entram_no_chao_nem_ficam_os_dois_longe_dele_por_muito_tempo() {
    for pedido in [
        PARADO,
        ANDAR,
        CORRER,
        AGACHAR,
        Pedido {
            frente: -1.0,
            ..PARADO
        },
        Pedido {
            lado: 1.0,
            ..PARADO
        },
    ] {
        let mut cena = Cena::montar();
        let mut voando = 0;
        for vulto in cena.jogar(pedido, 60) {
            let fundo = PES
                .map(|pe| medir_fundo(&vulto.caixas[pe]))
                .into_iter()
                .fold(f64::MAX, f64::min);
            assert!(fundo > -0.01, "o pé entrou {fundo} no chão");
            voando = if fundo > 0.05 { voando + 1 } else { 0 };
            // Quase 0,2 s.
            assert!(voando < 75, "os dois pés ficaram no ar");
        }
    }
}

#[test]
fn o_braco_vai_com_a_perna_do_outro_lado() {
    for pedido in [ANDAR, CORRER] {
        let mut cena = Cena::montar();
        cena.jogar(pedido, 40);
        for (apoio, da_frente) in [(1, 1), (2, 0)] {
            let caixas = cena.posar_em(medir_apoio(apoio)).caixas;
            let maos = ANTEBRACOS.map(|mao| caixas[mao].centro.z);
            assert!(maos[da_frente] < maos[1 - da_frente] - 0.15, "{maos:?}");
        }
    }
}

#[test]
fn parado_o_corpo_respira_sem_tirar_os_pes_do_lugar() {
    let mut cena = Cena::montar();
    let vultos = cena.jogar(PARADO, 80);
    let variar = |qual: usize| {
        let alturas = vultos.iter().map(|vulto| vulto.caixas[qual].centro.y);
        alturas.clone().fold(f64::MIN, f64::max) - alturas.fold(f64::MAX, f64::min)
    };
    assert!(variar(0) > 0.008, "a cabeça só subiu {}", variar(0));
    assert!(PES.iter().all(|pe| variar(*pe) < 1e-6));
}

#[test]
fn empurrar_a_parede_nao_anda_no_lugar() {
    let mut cena = Cena::montar();
    let (menor, maior) = (IVec3::new(-3, 0, -3), IVec3::new(3, 3, -2));
    cena.mundo.encher(menor, maior, Some(Bloco::Pedra));
    cena.jogar(CORRER, 60);
    let vultos = cena.jogar(CORRER, 20);
    for pe in PES {
        let primeiro = vultos[0].caixas[pe].centro;
        assert!(
            vultos
                .iter()
                .all(|vulto| vulto.caixas[pe].centro.distance(primeiro) < 1e-3)
        );
    }
}

/// Troca de movimento a toda hora, até no ar, e olha a maior mudança de um quadro para o outro.
#[test]
fn um_movimento_passa_para_o_outro_sem_salto() {
    let pular = |pedido| Pedido {
        pular: true,
        ..pedido
    };
    let de_costas = Pedido {
        frente: -1.0,
        ..PARADO
    };
    let de_lado = |lado| Pedido { lado, ..PARADO };
    let roteiro = [
        (ANDAR, 17),
        (CORRER, 23),
        (pular(CORRER), 40),
        (AGACHAR, 21),
        (PARADO, 9),
        (de_costas, 19),
        (de_lado(1.0), 13),
        (de_lado(-1.0), 14),
        (pular(PARADO), 30),
        (pular(AGACHAR), 25),
        (CORRER, 13),
        (PARADO, 20),
    ];
    let mut cena = Cena::montar();
    let vultos: Vec<_> = roteiro
        .into_iter()
        .flat_map(|(pedido, passos)| cena.jogar(pedido, passos))
        .collect();
    let quadro = medir_quadro();
    for (numero, par) in vultos.windows(2).enumerate() {
        let juntas = par[0].caixas.iter().zip(&par[1].caixas);
        for (qual, (antes, depois)) in juntas.enumerate() {
            let velocidade = antes.centro.distance(depois.centro) / quadro;
            assert!(
                velocidade < 12.0,
                "no quadro {numero}, a caixa {qual} foi a {velocidade} blocos por segundo"
            );
            // A direção também: uma perna não pode virar de um quadro para o outro.
            let virou = antes.meios[1].angle_between(depois.meios[1]);
            assert!(
                virou < 0.2,
                "no quadro {numero}, a caixa {qual} virou {virou}"
            );
        }
    }
}

#[test]
fn no_pouso_o_quadril_desce_mais_na_queda_alta_e_volta() {
    let descer = |queda: f64| {
        let mut cena = Cena::montar();
        let em_pe = cena.jogar(PARADO, 1)[0].caixas[1].centro.y;
        cena.gestos.pousar(queda);
        let vultos = cena.jogar(PARADO, 40);
        let alturas = vultos.iter().map(|vulto| vulto.caixas[1].centro.y);
        assert!((vultos.last().unwrap().caixas[1].centro.y - em_pe).abs() < 0.02);
        em_pe - alturas.fold(f64::MAX, f64::min)
    };
    let (pulo, queda) = (descer(8.0), descer(20.0));
    assert!(pulo > 0.08 && queda > pulo + 0.1, "{pulo} e {queda}");
    assert!(descer(100.0) < 0.5);
}

/// Em primeira pessoa, só a sombra aparece, e ela precisa parecer a de quem está ali.
#[test]
fn parado_ou_agachado_os_olhos_ficam_dentro_da_cabeca() {
    for (pedido, altura) in [(PARADO, OLHOS_EM_PE), (AGACHAR, 1.54)] {
        let parado = Pedido {
            frente: 0.0,
            ..pedido
        };
        let mut cena = Cena::montar();
        cena.jogar(parado, 30);
        for inclinacao in [-1.5, 0.0, 1.5] {
            let postura = cena.gestos.posar(0.0, 0.0, inclinacao);
            let cabeca = montar(DVec3::ZERO, 0.0, &postura).caixas[0];
            let olhos = DVec3::Y * altura - cabeca.centro;
            assert!(olhos.length() < 0.4, "{inclinacao}: {olhos}");
        }
    }
}
