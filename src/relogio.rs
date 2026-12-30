use std::time::Duration;

/// O corpo anda 20 vezes por segundo, como no Minecraft. Os números dele valem só
/// neste ritmo.
pub const PASSO: Duration = Duration::from_millis(50);

/// Depois de uma travada, o jogo não corre para recuperar mais que isto.
const ATRASO_MAXIMO: Duration = Duration::from_millis(250);

/// Um pedaço do tempo de um quadro, que nunca atravessa um passo.
pub struct Trecho {
    pub tempo: Duration,
    /// Quanto do passo já passou no fim deste trecho, de 0 a 1.
    pub fracao: f64,
    /// O corpo dá um passo no fim deste trecho.
    pub termina_em_passo: bool,
}

/// Transforma o tempo dos quadros, que varia, em passos sempre iguais.
#[derive(Default)]
pub struct Relogio {
    sobra: Duration,
}

impl Relogio {
    /// Corta o tempo do quadro em cada passo do corpo. Assim, a animação muda no
    /// instante certo, mesmo em um quadro longo.
    pub fn avancar(&mut self, tempo: Duration) -> Vec<Trecho> {
        let mut falta = tempo.min(ATRASO_MAXIMO);
        let mut trechos = Vec::new();
        while !falta.is_zero() {
            let tempo = falta.min(PASSO - self.sobra);
            falta -= tempo;
            self.sobra += tempo;
            let termina_em_passo = self.sobra == PASSO;
            let fracao = self.medir_fracao();
            if termina_em_passo {
                self.sobra = Duration::ZERO;
            }
            trechos.push(Trecho {
                tempo,
                fracao,
                termina_em_passo,
            });
        }
        trechos
    }

    /// Quanto já passou do próximo passo, de 0 a 1.
    pub fn medir_fracao(&self) -> f64 {
        self.sobra.as_secs_f64() / PASSO.as_secs_f64()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn contar_passos(quadro: Duration, quadros: u32) -> usize {
        let mut relogio = Relogio::default();
        (0..quadros)
            .flat_map(|_| relogio.avancar(quadro))
            .filter(|trecho| trecho.termina_em_passo)
            .count()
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
        let trechos: Vec<_> = relogio
            .avancar(Duration::from_millis(60))
            .iter()
            .map(|trecho| (trecho.tempo.as_millis(), trecho.termina_em_passo))
            .collect();
        assert_eq!(trechos, [(50, true), (10, false)]);
        assert!((relogio.medir_fracao() - 0.2).abs() < 1e-9);
    }
}
