//! O que o jogador escolhe. Os valores voltam ao padrão quando o jogo abre.

use std::ops::RangeInclusive;

const SENSIBILIDADES: RangeInclusive<i32> = 0..=200;
const CAMPOS_DE_VISAO: RangeInclusive<i32> = 30..=110;

pub struct Ajustes {
    /// Em porcentagem, na mesma escala do Minecraft.
    sensibilidade: i32,
    /// Na vertical, em graus.
    campo_de_visao: i32,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            sensibilidade: 100,
            campo_de_visao: 70,
        }
    }
}

impl Ajustes {
    pub fn mudar_sensibilidade(&mut self, passo: i32) {
        self.sensibilidade = somar(self.sensibilidade, passo, SENSIBILIDADES);
    }

    pub fn mudar_campo_de_visao(&mut self, passo: i32) {
        self.campo_de_visao = somar(self.campo_de_visao, passo, CAMPOS_DE_VISAO);
    }

    /// Quantos graus a câmera gira a cada unidade que o mouse anda. A curva é a do
    /// Minecraft, para o número que a pessoa já usa lá valer aqui.
    pub fn calcular_ganho(&self) -> f64 {
        let base = f64::from(self.sensibilidade) / 200.0 * 0.6 + 0.2;
        1.2 * base.powi(3)
    }

    pub fn campo_em_radianos(&self) -> f32 {
        (self.campo_de_visao as f32).to_radians()
    }

    pub fn descrever(&self) -> String {
        format!(
            "sensibilidade {}% (← →), campo de visão {}° (↓ ↑)",
            self.sensibilidade, self.campo_de_visao
        )
    }
}

fn somar(valor: i32, passo: i32, limites: RangeInclusive<i32>) -> i32 {
    (valor + passo).clamp(*limites.start(), *limites.end())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ganho_em(sensibilidade: i32) -> f64 {
        Ajustes {
            sensibilidade,
            ..Ajustes::default()
        }
        .calcular_ganho()
    }

    #[test]
    fn a_sensibilidade_gira_o_mesmo_que_no_minecraft() {
        for (sensibilidade, graus) in [(0, 0.0096), (50, 0.05145), (100, 0.15), (200, 0.6144)] {
            assert!((ganho_em(sensibilidade) - graus).abs() < 1e-12);
        }
    }

    #[test]
    fn os_ajustes_param_nos_limites() {
        let mut ajustes = Ajustes::default();
        ajustes.mudar_sensibilidade(1000);
        ajustes.mudar_campo_de_visao(1000);
        assert_eq!((ajustes.sensibilidade, ajustes.campo_de_visao), (200, 110));
        ajustes.mudar_sensibilidade(-1000);
        ajustes.mudar_campo_de_visao(-1000);
        assert_eq!((ajustes.sensibilidade, ajustes.campo_de_visao), (0, 30));
    }
}
