//! O embalo do corpo em passos de qualquer tamanho. Os números do Minecraft valem para passos de
//! 50 ms. A conta daqui passa exatamente pelos mesmos lugares a cada 50 ms, e o que muda é só
//! quantas vezes o corpo ouve o jogador no caminho.

use std::time::Duration;

/// O passo do Minecraft. As velocidades do corpo são em blocos a cada passo destes.
pub const PASSO_DA_TABELA: Duration = Duration::from_millis(50);

/// Para onde a velocidade vai quando nada muda, e em que ritmo.
#[derive(Clone, Copy, Debug)]
pub struct Embalo {
    /// Quanto da velocidade sobra depois de 50 ms.
    sobra: f64,
    /// O caminho em 50 ms de quem já está na velocidade cheia.
    cheia: f64,
    /// O valor que a velocidade guardada tem nesse ritmo.
    alvo: f64,
}

impl Embalo {
    /// O empurrão entra antes de andar, e o atrito, depois.
    pub fn empurrar(empurrao: f64, sobra: f64) -> Self {
        let cheia = empurrao / (1.0 - sobra);
        Self {
            sobra,
            cheia,
            alvo: cheia * sobra,
        }
    }

    /// A gravidade só entra depois de andar.
    pub fn cair(gravidade: f64, sobra: f64) -> Self {
        let cheia = -gravidade * sobra / (1.0 - sobra);
        Self {
            sobra,
            cheia,
            alvo: cheia,
        }
    }

    /// Recebe a velocidade e o tamanho do passo. Devolve o caminho dele, em blocos, e a
    /// velocidade que fica para o próximo.
    pub fn andar(&self, velocidade: f64, passo: Duration) -> (f64, f64) {
        let parte = passo.as_secs_f64() / PASSO_DA_TABELA.as_secs_f64();
        let resto = self.sobra.powf(parte);
        let falta = velocidade - self.alvo;
        let caminho = self.cheia * parte + falta * (1.0 - resto) / (1.0 - self.sobra);
        (caminho, self.alvo + falta * resto)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Anda um segundo e devolve onde estava a cada 50 ms.
    fn percorrer(embalo: Embalo, velocidade: f64, partes: u32) -> Vec<f64> {
        let (mut lugar, mut velocidade) = (0.0, velocidade);
        let mut lugares = Vec::new();
        for parte in 1..=20 * partes {
            let (caminho, nova) = embalo.andar(velocidade, PASSO_DA_TABELA / partes);
            lugar += caminho;
            velocidade = nova;
            if parte % partes == 0 {
                lugares.push(lugar);
            }
        }
        lugares
    }

    #[test]
    fn um_passo_inteiro_e_a_conta_do_minecraft() {
        let (caminho, velocidade) = Embalo::empurrar(0.1, 0.546).andar(0.2, PASSO_DA_TABELA);
        assert!((caminho - 0.3).abs() < 1e-12 && (velocidade - 0.3 * 0.546).abs() < 1e-12);
        let (caminho, velocidade) = Embalo::cair(0.08, 0.98).andar(0.42, PASSO_DA_TABELA);
        assert!((caminho - 0.42).abs() < 1e-12);
        assert!((velocidade - (0.42 - 0.08) * 0.98).abs() < 1e-12);
    }

    #[test]
    fn o_passo_curto_passa_pelos_mesmos_lugares() {
        for (embalo, velocidade) in [
            (Embalo::empurrar(0.1, 0.546), 0.0),
            (Embalo::empurrar(0.0, 0.546), 0.2),
            (Embalo::empurrar(0.02, 0.91), 0.3),
            (Embalo::cair(0.08, 0.98), 0.42),
        ] {
            let inteiros = percorrer(embalo, velocidade, 1);
            for partes in [2, 10, 50] {
                let curtos = percorrer(embalo, velocidade, partes);
                for (inteiro, curto) in inteiros.iter().zip(curtos) {
                    assert!((inteiro - curto).abs() < 1e-9);
                }
            }
        }
    }
}
