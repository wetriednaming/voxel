//! Escolhe o som de cada pisada: o material, a versão e a força.

use super::{gravacoes::CONJUNTOS, mistura::Toque};
use crate::{
    mundo::Bloco,
    pisada::{Jeito, Pisada},
};

/// Um passo nunca sai igual ao outro. O tom muda até 4%, e o volume, até 12%.
const FOLGA_DO_TOM: f32 = 0.04;
const FOLGA_DO_VOLUME: f32 = 0.12;

/// Quem agacha pisa de leve: o som sai baixo e sem o estalo da sola.
const VOLUME_AGACHADO: f32 = 0.2;
const CORTE_AGACHADO: f32 = 1800.0;

/// Em blocos por segundo. Uma queda de uns dez blocos já tem o som mais forte.
const QUEDA_FORTE: f64 = 20.0;

/// O pé fica a um palmo do meio do corpo, e na conta exata os dois lados soariam iguais. O
/// aumento deixa os pés se alternarem de leve.
const ABERTURA: f64 = 2.0;

pub struct Passos {
    sorte: u64,
    conjuntos: [Conjunto; CONJUNTOS.len()],
}

/// As versões de um som saem todas antes de alguma voltar.
#[derive(Clone, Copy)]
struct Conjunto {
    /// Um bit para cada versão que ainda não saiu.
    faltam: u32,
    ultima: Option<usize>,
}

impl Default for Passos {
    fn default() -> Self {
        Self {
            sorte: 20_261_230,
            conjuntos: [Conjunto {
                faltam: 0,
                ultima: None,
            }; CONJUNTOS.len()],
        }
    }
}

impl Passos {
    /// Recebe quantos blocos o pé está à direita dos olhos.
    pub fn escolher(&mut self, pisada: &Pisada, lado: f64, volume: f32) -> Toque {
        let conjunto = achar_conjunto(pisada.bloco, pisada.jeito);
        let (forca, corte) = medir_forca(pisada.jeito);
        Toque {
            som: contar_antes(conjunto) + self.sortear_versao(conjunto),
            volume: volume * forca * self.variar(FOLGA_DO_VOLUME),
            lado: (lado * ABERTURA) as f32,
            tom: self.variar(FOLGA_DO_TOM),
            corte,
        }
    }

    fn sortear_versao(&mut self, conjunto: usize) -> usize {
        let quantas = CONJUNTOS[conjunto].1;
        let Conjunto { mut faltam, ultima } = self.conjuntos[conjunto];
        if faltam == 0 {
            faltam = (1 << quantas) - 1;
        }
        // Na volta seguinte, a primeira não pode ser a que acabou de sair.
        let servem = |versao: &usize| faltam >> versao & 1 == 1 && Some(*versao) != ultima;
        let opcoes = (0..quantas).filter(servem).count();
        let sorteada = self.sortear(opcoes);
        let versao = (0..quantas)
            .filter(servem)
            .nth(sorteada)
            .expect("todo conjunto tem duas versões ou mais");
        self.conjuntos[conjunto] = Conjunto {
            faltam: faltam & !(1 << versao),
            ultima: Some(versao),
        };
        versao
    }

    /// Devolve um número de 0 até antes de `ate`.
    fn sortear(&mut self, ate: usize) -> usize {
        self.sorte = self
            .sorte
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.sorte >> 33) as usize % ate
    }

    fn variar(&mut self, folga: f32) -> f32 {
        1.0 + folga * (self.sortear(2001) as f32 / 1000.0 - 1.0)
    }
}

fn achar_conjunto(bloco: Bloco, jeito: Jeito) -> usize {
    let material = match bloco {
        Bloco::Grama => 0,
        Bloco::Terra => 3,
        Bloco::Pedra | Bloco::Pedregulho => 6,
        Bloco::Areia => 9,
        Bloco::Tronco | Bloco::Tabua => 12,
        // Folha não tem gravação de correr nem de pousar. Só a força muda.
        Bloco::Folha => return 15,
    };
    material
        + match jeito {
            Jeito::Andando | Jeito::Agachado => 0,
            Jeito::Correndo => 1,
            Jeito::Pousando(_) => 2,
        }
}

fn contar_antes(conjunto: usize) -> usize {
    CONJUNTOS[..conjunto]
        .iter()
        .map(|(_, versoes)| versoes)
        .sum()
}

/// Devolve o volume e o corte dos agudos, em hertz.
fn medir_forca(jeito: Jeito) -> (f32, f32) {
    match jeito {
        Jeito::Agachado => (VOLUME_AGACHADO, CORTE_AGACHADO),
        Jeito::Andando => (0.5, f32::INFINITY),
        Jeito::Correndo => (0.75, f32::INFINITY),
        Jeito::Pousando(queda) => (
            (queda / QUEDA_FORTE).sqrt().clamp(0.4, 1.0) as f32,
            f32::INFINITY,
        ),
    }
}

#[cfg(test)]
mod testes {
    use glam::DVec3;

    use super::*;

    const BLOCOS: [Bloco; 8] = [
        Bloco::Grama,
        Bloco::Terra,
        Bloco::Pedra,
        Bloco::Areia,
        Bloco::Tronco,
        Bloco::Folha,
        Bloco::Tabua,
        Bloco::Pedregulho,
    ];
    const JEITOS: [Jeito; 4] = [
        Jeito::Andando,
        Jeito::Correndo,
        Jeito::Agachado,
        Jeito::Pousando(8.0),
    ];

    fn pisar(passos: &mut Passos, bloco: Bloco, jeito: Jeito) -> Toque {
        let lugar = DVec3::ZERO;
        let pisada = Pisada {
            jeito,
            bloco,
            lugar,
        };
        passos.escolher(&pisada, 0.105, 1.0)
    }

    fn nome(bloco: Bloco, jeito: Jeito) -> &'static str {
        CONJUNTOS[achar_conjunto(bloco, jeito)].0
    }

    #[test]
    fn cada_chao_tem_o_proprio_som() {
        let nomes = BLOCOS.map(|bloco| nome(bloco, Jeito::Andando));
        let esperados = [
            "grama-andar",
            "terra-andar",
            "pedra-andar",
            "areia-andar",
            "madeira-andar",
            "folha-andar",
            "madeira-andar",
            "pedra-andar",
        ];
        assert_eq!(nomes, esperados);
    }

    #[test]
    fn correr_e_pousar_usam_outra_gravacao() {
        assert_eq!(nome(Bloco::Terra, Jeito::Correndo), "terra-correr");
        assert_eq!(nome(Bloco::Tabua, Jeito::Pousando(8.0)), "madeira-pousar");
        assert_eq!(nome(Bloco::Areia, Jeito::Agachado), "areia-andar");
    }

    #[test]
    fn o_mesmo_som_nunca_sai_duas_vezes_seguidas() {
        let mut passos = Passos::default();
        for bloco in BLOCOS {
            for jeito in JEITOS {
                let sons: Vec<_> = (0..500)
                    .map(|_| pisar(&mut passos, bloco, jeito).som)
                    .collect();
                assert!(sons.windows(2).all(|par| par[0] != par[1]));
            }
        }
    }

    #[test]
    fn todas_as_versoes_saem_antes_de_alguma_voltar() {
        let mut passos = Passos::default();
        for _ in 0..100 {
            let mut volta: Vec<_> = (0..5)
                .map(|_| pisar(&mut passos, Bloco::Pedra, Jeito::Andando).som)
                .collect();
            volta.sort_unstable();
            // A pedra vem depois dos 14 sons da grama e dos 14 da terra.
            assert_eq!(volta, [28, 29, 30, 31, 32]);
        }
    }

    #[test]
    fn a_forca_cresce_de_agachado_a_uma_queda_alta() {
        let forcas = [
            Jeito::Agachado,
            Jeito::Andando,
            Jeito::Pousando(8.0),
            Jeito::Correndo,
            Jeito::Pousando(20.0),
        ]
        .map(|jeito| medir_forca(jeito).0);
        assert!(
            forcas.is_sorted_by(|menos, mais| menos < mais),
            "{forcas:?}"
        );
        assert!(medir_forca(Jeito::Agachado).1 < medir_forca(Jeito::Andando).1);
    }

    #[test]
    fn com_o_volume_em_zero_o_passo_fica_mudo() {
        let pisada = Pisada {
            jeito: Jeito::Correndo,
            bloco: Bloco::Pedra,
            lugar: DVec3::ZERO,
        };
        assert_eq!(Passos::default().escolher(&pisada, 0.0, 0.0).volume, 0.0);
    }
}
