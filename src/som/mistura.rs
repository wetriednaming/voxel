//! Soma os sons que estão tocando. Roda na linha do aparelho de som, que não pode esperar: aqui
//! não se pede memória, não se lê arquivo e não se tranca nada.

use std::f32::consts::{FRAC_PI_4, TAU};

/// Um passo dura menos de meio segundo, e por isso mais do que isto nunca toca junto.
const VOZES: usize = 16;

/// Um som para tocar uma vez.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toque {
    /// O lugar dele na lista de gravações.
    pub som: usize,
    pub volume: f32,
    /// De -1, só na esquerda, a 1, só na direita.
    pub lado: f32,
    /// Em 1, soa como na gravação. Mais que isso, sai mais agudo e mais curto.
    pub tom: f32,
    /// Em hertz. O que é mais agudo que isto sai abafado.
    pub corte: f32,
}

struct Voz {
    som: usize,
    /// Em amostras da gravação, que tem outro ritmo que o do aparelho.
    lugar: f64,
    passo: f64,
    volumes: [f32; 2],
    /// Quanto cada amostra puxa o som abafado, de 0 a 1.
    abertura: f32,
    abafado: f32,
}

pub struct Mistura {
    vozes: Vec<Voz>,
    /// Amostras por segundo da gravação divididas pelas do aparelho.
    ritmo: f64,
    taxa: f32,
}

impl Mistura {
    pub fn nova(taxa_da_gravacao: u32, taxa_do_aparelho: u32) -> Self {
        Self {
            vozes: Vec::with_capacity(VOZES),
            ritmo: f64::from(taxa_da_gravacao) / f64::from(taxa_do_aparelho),
            taxa: taxa_do_aparelho as f32,
        }
    }

    pub fn comecar(&mut self, toque: Toque) {
        if self.vozes.len() == VOZES {
            self.vozes.remove(0);
        }
        // Com esta curva, o som não fica mais alto nem mais baixo ao mudar de lado.
        let angulo = (toque.lado.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
        self.vozes.push(Voz {
            som: toque.som,
            lugar: 0.0,
            passo: self.ritmo * f64::from(toque.tom),
            volumes: [angulo.cos(), angulo.sin()].map(|lado| lado * toque.volume),
            abertura: 1.0 - (-TAU * toque.corte / self.taxa).exp(),
            abafado: 0.0,
        });
    }

    /// Preenche a saída, que traz um canal ao lado do outro. O que passa de dois fica mudo.
    pub fn preencher(&mut self, saida: &mut [f32], canais: usize, sons: &[Vec<i16>]) {
        saida.fill(0.0);
        self.vozes.retain_mut(|voz| {
            saida
                .chunks_exact_mut(canais)
                .all(|quadro| voz.somar(&sons[voz.som], quadro))
        });
        for amostra in saida {
            *amostra = amostra.clamp(-1.0, 1.0);
        }
    }
}

impl Voz {
    /// Devolve `false` quando o som acaba.
    fn somar(&mut self, som: &[i16], quadro: &mut [f32]) -> bool {
        let inteiro = self.lugar as usize;
        let Some(&[antes, depois]) = som.get(inteiro..).and_then(|resto| resto.first_chunk())
        else {
            return false;
        };
        let (antes, depois) = (f32::from(antes), f32::from(depois));
        let amostra = antes + (depois - antes) * self.lugar.fract() as f32;
        self.lugar += self.passo;
        self.abafado += (amostra / 32768.0 - self.abafado) * self.abertura;
        let [esquerda, direita] = self.volumes.map(|volume| volume * self.abafado);
        match quadro {
            [unico] => *unico += (esquerda + direita) * std::f32::consts::FRAC_1_SQRT_2,
            [um, outro, ..] => {
                *um += esquerda;
                *outro += direita;
            }
            [] => {}
        }
        true
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TOQUE: Toque = Toque {
        som: 0,
        volume: 1.0,
        lado: 0.0,
        tom: 1.0,
        corte: f32::INFINITY,
    };

    fn tocar(toques: &[Toque], som: Vec<i16>, taxa: u32, quadros: usize) -> Vec<f32> {
        let mut mistura = Mistura::nova(48_000, taxa);
        for toque in toques {
            mistura.comecar(*toque);
        }
        let mut saida = vec![9.0; quadros * 2];
        // Em pedaços, como o aparelho pede.
        for pedaco in saida.chunks_mut(64) {
            mistura.preencher(pedaco, 2, std::slice::from_ref(&som));
        }
        saida
    }

    fn medir_forca(saida: &[f32]) -> f32 {
        saida.iter().map(|a| a * a).sum()
    }

    #[test]
    fn sem_som_nenhum_a_saida_fica_muda() {
        assert_eq!(tocar(&[], vec![], 48_000, 100), vec![0.0; 200]);
    }

    #[test]
    fn o_som_dura_o_mesmo_tempo_em_qualquer_aparelho() {
        for taxa in [44_100, 48_000, 96_000, 192_000] {
            let quadros = taxa as usize / 10;
            let saida = tocar(&[TOQUE], vec![10_000; 2400], taxa, quadros);
            let tocados = saida.chunks(2).filter(|quadro| quadro[0] != 0.0).count();
            // 2.400 amostras a 48 kHz são 50 ms.
            assert!((tocados as f64 / f64::from(taxa) - 0.05).abs() < 0.0001);
        }
    }

    #[test]
    fn o_som_vai_para_o_lado_do_pe_sem_mudar_de_forca() {
        let no_lado = |lado| tocar(&[Toque { lado, ..TOQUE }], vec![10_000; 500], 48_000, 400);
        let (meio, direita) = (no_lado(0.0), no_lado(0.5));
        assert!((meio[0] - meio[1]).abs() < 1e-6);
        assert!(direita[1] > direita[0] * 1.5);
        assert!((medir_forca(&direita) / medir_forca(&meio) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn o_corte_abafa_o_agudo_e_deixa_o_grave() {
        let onda = |hertz: f32| -> Vec<i16> {
            (0..4800)
                .map(|i| ((i as f32 * TAU * hertz / 48_000.0).sin() * 10_000.0) as i16)
                .collect()
        };
        let quanto_sobra = |hertz| {
            let abafado = Toque {
                corte: 1000.0,
                ..TOQUE
            };
            let forca = |toque| medir_forca(&tocar(&[toque], onda(hertz), 48_000, 4700));
            forca(abafado) / forca(TOQUE)
        };
        assert!(quanto_sobra(100.0) > 0.95);
        assert!(quanto_sobra(8000.0) < 0.05);
    }

    #[test]
    fn muitos_sons_juntos_nao_estouram_nem_pedem_memoria() {
        let mut mistura = Mistura::nova(48_000, 48_000);
        let reservado = mistura.vozes.capacity();
        for _ in 0..100 {
            mistura.comecar(TOQUE);
        }
        assert_eq!(
            (mistura.vozes.len(), mistura.vozes.capacity()),
            (VOZES, reservado)
        );
        let mut saida = [0.0; 64];
        mistura.preencher(&mut saida, 2, &[vec![i16::MAX; 100]]);
        assert!(saida.iter().all(|amostra| *amostra == 1.0));
    }

    #[test]
    fn um_canal_so_e_oito_canais_tambem_tocam() {
        for canais in [1, 8] {
            let mut mistura = Mistura::nova(48_000, 48_000);
            mistura.comecar(TOQUE);
            let mut saida = vec![0.0; canais * 10];
            mistura.preencher(&mut saida, canais, &[vec![i16::MAX; 100]]);
            assert!(saida[0] > 0.5);
            assert!(canais == 1 || saida[2..canais].iter().all(|amostra| *amostra == 0.0));
        }
    }
}
