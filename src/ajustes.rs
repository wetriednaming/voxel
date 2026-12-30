//! O que o jogador escolhe. Os valores voltam ao padrão quando o jogo abre.

use std::ops::RangeInclusive;

use winit::keyboard::KeyCode;

use crate::{animacao::Intensidade, partes::Partes};

const SENSIBILIDADES: RangeInclusive<i32> = 0..=200;
const CAMPOS_DE_VISAO: RangeInclusive<i32> = 30..=110;

/// Os efeitos da câmera vão de 0% a 200%, de 50 em 50, e voltam ao zero.
const PASSO_DO_EFEITO: i32 = 50;
const EFEITO_MAXIMO: i32 = 200;

/// O som vai de 0% a 100%, de 25 em 25.
const PASSO_DO_VOLUME: i32 = 25;

/// Tudo em porcentagem, menos o campo de visão.
pub struct Ajustes {
    /// Na mesma escala do Minecraft.
    sensibilidade: i32,
    /// Na vertical, em graus.
    campo_de_visao: i32,
    balanco: i32,
    pouso: i32,
    corrida: i32,
    volume: i32,
    mostra_fps: bool,
    partes: Partes,
}

/// O Arthur escolheu jogando.
impl Default for Ajustes {
    fn default() -> Self {
        Self {
            sensibilidade: 57,
            campo_de_visao: 70,
            balanco: 100,
            pouso: 150,
            corrida: 200,
            volume: 100,
            mostra_fps: false,
            partes: Partes::TODAS,
        }
    }
}

impl Ajustes {
    /// Devolve `false` quando a tecla não muda nenhum ajuste.
    pub fn apertar(&mut self, tecla: KeyCode) -> bool {
        match tecla {
            KeyCode::ArrowLeft => somar(&mut self.sensibilidade, -1, SENSIBILIDADES),
            KeyCode::ArrowRight => somar(&mut self.sensibilidade, 1, SENSIBILIDADES),
            KeyCode::ArrowDown => somar(&mut self.campo_de_visao, -1, CAMPOS_DE_VISAO),
            KeyCode::ArrowUp => somar(&mut self.campo_de_visao, 1, CAMPOS_DE_VISAO),
            KeyCode::Digit1 => avancar_efeito(&mut self.balanco),
            KeyCode::Digit2 => avancar_efeito(&mut self.pouso),
            KeyCode::Digit3 => avancar_efeito(&mut self.corrida),
            KeyCode::Digit4 => self.partes.quinas = !self.partes.quinas,
            KeyCode::Digit5 => self.partes.sombra = !self.partes.sombra,
            KeyCode::Digit6 => self.partes.cor = !self.partes.cor,
            KeyCode::Digit7 => self.partes.fachos = !self.partes.fachos,
            KeyCode::Digit0 => {
                self.volume = (self.volume + PASSO_DO_VOLUME) % (100 + PASSO_DO_VOLUME);
            }
            KeyCode::F3 => self.mostra_fps = !self.mostra_fps,
            _ => return false,
        }
        true
    }

    /// Segurar uma seta continua mudando o número. As outras teclas só valem uma vez, ou
    /// ligariam e desligariam sem parar.
    pub fn aceita_repetir(tecla: KeyCode) -> bool {
        matches!(
            tecla,
            KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::ArrowDown | KeyCode::ArrowUp
        )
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

    pub fn intensidade(&self) -> Intensidade {
        Intensidade {
            balanco: f64::from(self.balanco) / 100.0,
            pouso: f64::from(self.pouso) / 100.0,
            corrida: f64::from(self.corrida) / 100.0,
        }
    }

    /// De 0 a 1. O ouvido quase não nota metade da força. A conta ao quadrado deixa cada
    /// toque na tecla com uma diferença parecida.
    pub fn volume(&self) -> f32 {
        (self.volume as f32 / 100.0).powi(2)
    }

    pub fn partes(&self) -> Partes {
        self.partes
    }

    pub fn mostra_fps(&self) -> bool {
        self.mostra_fps
    }

    pub fn descrever(&self) -> String {
        let ligado = |liga| if liga { "sim" } else { "não" };
        format!(
            "quinas {} (4), sombra {} (5), cor {} (6), fachos {} (7), sensibilidade {}% (← →), visão {}° (↓ ↑), balanço {}% (1), pouso {}% (2), corrida {}% (3), som {}% (0), FPS (F3)",
            ligado(self.partes.quinas),
            ligado(self.partes.sombra),
            ligado(self.partes.cor),
            ligado(self.partes.fachos),
            self.sensibilidade,
            self.campo_de_visao,
            self.balanco,
            self.pouso,
            self.corrida,
            self.volume
        )
    }
}

fn somar(valor: &mut i32, passo: i32, limites: RangeInclusive<i32>) {
    *valor = (*valor + passo).clamp(*limites.start(), *limites.end());
}

fn avancar_efeito(valor: &mut i32) {
    *valor = (*valor + PASSO_DO_EFEITO) % (EFEITO_MAXIMO + PASSO_DO_EFEITO);
}

impl Ajustes {
    /// A câmera fica exatamente nos olhos. Serve para medir o corpo.
    pub fn sem_efeitos() -> Self {
        Self {
            balanco: 0,
            pouso: 0,
            corrida: 0,
            ..Self::default()
        }
    }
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

    fn repetir(ajustes: &mut Ajustes, tecla: KeyCode, vezes: u32) {
        for _ in 0..vezes {
            assert!(ajustes.apertar(tecla));
        }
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
        repetir(&mut ajustes, KeyCode::ArrowRight, 300);
        repetir(&mut ajustes, KeyCode::ArrowUp, 300);
        assert_eq!((ajustes.sensibilidade, ajustes.campo_de_visao), (200, 110));
        repetir(&mut ajustes, KeyCode::ArrowLeft, 300);
        repetir(&mut ajustes, KeyCode::ArrowDown, 300);
        assert_eq!((ajustes.sensibilidade, ajustes.campo_de_visao), (0, 30));
    }

    #[test]
    fn o_fps_comeca_escondido_e_a_mesma_tecla_liga_e_desliga() {
        let mut ajustes = Ajustes::default();
        assert!(!ajustes.mostra_fps());
        for esperado in [true, false] {
            repetir(&mut ajustes, KeyCode::F3, 1);
            assert_eq!(ajustes.mostra_fps(), esperado);
        }
    }

    #[test]
    fn cada_parte_da_luz_liga_e_desliga_sozinha() {
        let mut ajustes = Ajustes::default();
        for tecla in [
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
        ] {
            assert_ne!(ajustes.partes(), Partes::NENHUMA);
            repetir(&mut ajustes, tecla, 1);
        }
        assert_eq!(ajustes.partes(), Partes::NENHUMA);
        repetir(&mut ajustes, KeyCode::Digit5, 1);
        assert_eq!(ajustes.partes().numero(), 2);
    }

    #[test]
    fn cada_efeito_tem_o_proprio_ajuste_ate_zero() {
        let mut ajustes = Ajustes::default();
        repetir(&mut ajustes, KeyCode::Digit1, 3);
        repetir(&mut ajustes, KeyCode::Digit2, 1);
        repetir(&mut ajustes, KeyCode::Digit3, 2);
        let esperado = Intensidade {
            balanco: 0.0,
            pouso: 2.0,
            corrida: 0.5,
        };
        assert_eq!(ajustes.intensidade(), esperado);
        assert!(!ajustes.apertar(KeyCode::KeyW));
    }

    #[test]
    fn o_som_comeca_inteiro_e_a_tecla_passa_por_mudo() {
        let mut ajustes = Ajustes::default();
        assert_eq!(ajustes.volume(), 1.0);
        repetir(&mut ajustes, KeyCode::Digit0, 1);
        assert_eq!(ajustes.volume(), 0.0);
        repetir(&mut ajustes, KeyCode::Digit0, 2);
        assert_eq!(ajustes.volume(), 0.25);
    }

    #[test]
    fn segurar_so_repete_as_setas() {
        assert!(Ajustes::aceita_repetir(KeyCode::ArrowUp));
        assert!(!Ajustes::aceita_repetir(KeyCode::F3));
        assert!(!Ajustes::aceita_repetir(KeyCode::Digit1));
    }
}
