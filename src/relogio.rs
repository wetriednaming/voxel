use std::time::Duration;

/// O corpo anda 20 vezes por segundo, como no Minecraft. Os números dele valem só
/// neste ritmo.
pub const PASSO: Duration = Duration::from_millis(50);

/// Depois de uma travada, o jogo não corre para recuperar mais que isto.
const ATRASO_MAXIMO: Duration = Duration::from_millis(250);

/// Transforma o tempo dos quadros, que varia, em passos sempre iguais.
#[derive(Default)]
pub struct Relogio {
    sobra: Duration,
}

impl Relogio {
    /// Devolve quantos passos o corpo deve dar agora.
    pub fn avancar(&mut self, tempo: Duration) -> u32 {
        self.sobra += tempo.min(ATRASO_MAXIMO);
        let mut passos = 0;
        while self.sobra >= PASSO {
            self.sobra -= PASSO;
            passos += 1;
        }
        passos
    }

    /// Quanto já passou do próximo passo, de 0 a 1.
    pub fn medir_fracao(&self) -> f64 {
        self.sobra.as_secs_f64() / PASSO.as_secs_f64()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn contar_passos(quadro: Duration, quadros: u32) -> u32 {
        let mut relogio = Relogio::default();
        (0..quadros).map(|_| relogio.avancar(quadro)).sum()
    }

    #[test]
    fn o_corpo_anda_no_mesmo_ritmo_com_o_jogo_rapido_e_com_o_jogo_pesado() {
        assert_eq!(contar_passos(Duration::from_millis(1), 3000), 60);
        assert_eq!(contar_passos(Duration::from_millis(120), 25), 60);
    }

    #[test]
    fn uma_travada_longa_nao_vira_uma_corrida() {
        assert_eq!(contar_passos(Duration::from_secs(60), 1), 5);
    }

    #[test]
    fn a_fracao_mostra_quanto_falta_para_o_proximo_passo() {
        let mut relogio = Relogio::default();
        assert_eq!(relogio.avancar(Duration::from_millis(60)), 1);
        assert!((relogio.medir_fracao() - 0.2).abs() < 1e-9);
    }
}
