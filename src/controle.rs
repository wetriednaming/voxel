//! As três respostas do corpo que dá para comparar jogando. Todas têm as velocidades e o pulo
//! do Minecraft.

use std::time::Duration;

use crate::embalo::PASSO_DA_TABELA;

const PASSO_CURTO: Duration = Duration::from_millis(5);

/// Quanto da velocidade sobra depois de 50 ms no chão.
pub const EMBALO_NO_CHAO: f64 = 0.546;
/// Com ele, o corpo desliza o mesmo que com um freio constante de 80 ms, o mais curto que
/// Sensação E1 propõe comparar. O embalo do Minecraft equivale a 120 ms.
const EMBALO_DO_FREIO_FIRME: f64 = 0.444;

/// Chega a 90% da descida em 86 ms, sem tranco no começo.
const MOLA_DE_AGACHAR: f64 = 45.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Controle {
    /// O corpo ouve o jogador a cada 50 ms.
    #[default]
    Minecraft,
    /// O mesmo peso, ouvindo a cada 5 ms.
    Pronto,
    /// Como o pronto, com a parada mais curta.
    Firme,
}

impl Controle {
    pub fn trocar(self) -> Self {
        match self {
            Self::Minecraft => Self::Pronto,
            Self::Pronto => Self::Firme,
            Self::Firme => Self::Minecraft,
        }
    }

    pub fn descrever(self) -> &'static str {
        match self {
            Self::Minecraft => "Minecraft",
            Self::Pronto => "pronto",
            Self::Firme => "firme",
        }
    }

    /// De quanto em quanto tempo o corpo ouve o jogador e anda.
    pub fn passo(self) -> Duration {
        match self {
            Self::Minecraft => PASSO_DA_TABELA,
            Self::Pronto | Self::Firme => PASSO_CURTO,
        }
    }

    /// O embalo no chão de quem soltou as teclas.
    pub fn embalo_da_parada(self) -> f64 {
        match self {
            Self::Minecraft | Self::Pronto => EMBALO_NO_CHAO,
            Self::Firme => EMBALO_DO_FREIO_FIRME,
        }
    }

    /// Por quanto tempo um pulo pedido no ar ainda vale ao tocar o chão.
    pub fn memoria_do_pulo(self) -> Duration {
        match self {
            Self::Minecraft => Duration::ZERO,
            Self::Pronto | Self::Firme => Duration::from_millis(100),
        }
    }

    /// Quanto o corpo precisa estar virado para a parede para ela parar a corrida: 0 é raspar, e
    /// 1 é bater de frente. Com metade, são 30 graus.
    pub fn batida_que_para(self) -> f64 {
        match self {
            Self::Minecraft => 0.0,
            Self::Pronto | Self::Firme => 0.5,
        }
    }

    /// A força da mola que baixa os olhos. Sem ela, eles descem inteiros em um passo.
    pub fn mola_de_agachar(self) -> Option<f64> {
        match self {
            Self::Minecraft => None,
            Self::Pronto | Self::Firme => Some(MOLA_DE_AGACHAR),
        }
    }
}

#[cfg(test)]
mod testes;
