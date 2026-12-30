//! Mede se o jogo está rápido e se está liso.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// O 0,1% low só faz sentido com cerca de mil quadros. A 100 por segundo, são 10 segundos.
const MEMORIA: u64 = Duration::from_secs(10).as_nanos() as u64;

/// Mais rápido que isto, ninguém consegue ler os números.
const ENTRE_LEITURAS: u64 = Duration::from_millis(500).as_nanos() as u64;

/// Cada vez que o tempo dobra, ele passa por 64 faixas. O erro de um tempo fica abaixo de 2%.
/// O número mostrado ainda é arredondado, e em ritmos baixos isso pode somar mais um.
const FAIXAS_POR_DOBRO: u64 = 64;
/// Chega a 17 segundos. Um quadro mais lento que isso cai na última faixa.
const FAIXAS: usize = 1920;

/// Em quadros por segundo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leitura {
    pub atual: u32,
    pub media: u32,
    /// O ritmo dos quadros mais lentos: um em cada cem e um em cada mil.
    pub um_por_cento: u32,
    pub um_por_mil: u32,
}

/// Quadros com quase o mesmo tempo. Os tempos são em nanossegundos.
#[derive(Clone, Copy, Default)]
struct Faixa {
    quadros: u64,
    tempo: u64,
}

impl Faixa {
    fn em_quadros_por_segundo(self) -> u32 {
        if self.tempo == 0 {
            return 0;
        }
        (self.quadros as f64 * 1e9 / self.tempo as f64).round() as u32
    }
}

/// Guarda os quadros em faixas, em vez de pôr todos em ordem a cada leitura. A 5 mil
/// quadros por segundo seriam 50 mil números, e ordenar isso causaria a travada que o
/// contador existe para mostrar.
pub struct Contador {
    tempos: VecDeque<u64>,
    faixas: Vec<Faixa>,
    total: Faixa,
    desde_a_leitura: Faixa,
    leitura: Leitura,
    /// O começo do último quadro desenhado. Fica vazio na abertura e depois de uma pausa.
    ultimo: Option<Instant>,
}

impl Default for Contador {
    fn default() -> Self {
        Self {
            tempos: VecDeque::new(),
            faixas: vec![Faixa::default(); FAIXAS],
            total: Faixa::default(),
            desde_a_leitura: Faixa::default(),
            leitura: Leitura::default(),
            ultimo: None,
        }
    }
}

impl Contador {
    /// Recebe o começo de cada quadro que chegou a ser desenhado. Uma tentativa sem imagem não
    /// entra, e o tempo dela aparece no quadro seguinte, que é como o jogador vê. Devolve
    /// `true` quando a leitura muda.
    pub fn marcar(&mut self, comeco: Instant) -> bool {
        let anterior = self.ultimo.replace(comeco);
        anterior.is_some_and(|anterior| self.contar(comeco - anterior))
    }

    fn contar(&mut self, tempo: Duration) -> bool {
        let tempo = u64::try_from(tempo.as_nanos()).unwrap_or(u64::MAX).max(1);
        self.guardar(tempo);
        self.desde_a_leitura.quadros += 1;
        self.desde_a_leitura.tempo += tempo;
        if self.desde_a_leitura.tempo < ENTRE_LEITURAS {
            return false;
        }
        self.leitura = Leitura {
            atual: self.desde_a_leitura.em_quadros_por_segundo(),
            media: self.total.em_quadros_por_segundo(),
            um_por_cento: self.medir_os_mais_lentos(100),
            um_por_mil: self.medir_os_mais_lentos(1000),
        };
        self.desde_a_leitura = Faixa::default();
        true
    }

    /// O tempo até o próximo quadro não conta. Serve para quando o jogo parou de desenhar de
    /// propósito, como na janela minimizada.
    pub fn pausar(&mut self) {
        self.ultimo = None;
    }

    pub fn ler(&self) -> Leitura {
        self.leitura
    }

    fn guardar(&mut self, tempo: u64) {
        self.tempos.push_back(tempo);
        for soma in [&mut self.faixas[achar_faixa(tempo)], &mut self.total] {
            soma.quadros += 1;
            soma.tempo += tempo;
        }
        while self.total.tempo > MEMORIA && self.tempos.len() > 1 {
            let Some(velho) = self.tempos.pop_front() else {
                return;
            };
            for soma in [&mut self.faixas[achar_faixa(velho)], &mut self.total] {
                soma.quadros -= 1;
                soma.tempo -= velho;
            }
        }
    }

    /// A média do quadro mais lento de cada `parte`, e de pelo menos um.
    fn medir_os_mais_lentos(&self, parte: u64) -> u32 {
        let quantos = (self.total.quadros / parte).max(1);
        let mut lentos = Faixa::default();
        for faixa in self.faixas.iter().rev().filter(|faixa| faixa.quadros > 0) {
            let entram = faixa.quadros.min(quantos - lentos.quadros);
            lentos.quadros += entram;
            lentos.tempo += faixa.tempo / faixa.quadros * entram;
            if lentos.quadros == quantos {
                break;
            }
        }
        lentos.em_quadros_por_segundo()
    }
}

/// As faixas crescem junto com o tempo, então a precisão é a mesma em quadros rápidos e
/// em quadros lentos.
fn achar_faixa(tempo: u64) -> usize {
    let dobros = tempo.max(FAIXAS_POR_DOBRO).ilog2() - FAIXAS_POR_DOBRO.ilog2();
    let faixa = u64::from(dobros) * FAIXAS_POR_DOBRO + (tempo >> dobros);
    (faixa as usize).min(FAIXAS - 1)
}

#[cfg(test)]
mod testes {
    use super::*;

    const RAPIDO: Duration = Duration::from_millis(1);

    fn contar(quadros: impl IntoIterator<Item = Duration>) -> Contador {
        let mut contador = Contador::default();
        for tempo in quadros {
            contador.contar(tempo);
        }
        contador
    }

    fn perto(valor: u32, esperado: u32) -> bool {
        valor.abs_diff(esperado) * 50 <= esperado
    }

    #[test]
    fn um_ritmo_constante_da_o_mesmo_numero_em_tudo() {
        for ritmo in [30, 60, 239, 5000] {
            let quadro = Duration::from_secs(1) / ritmo;
            let leitura = contar((0..ritmo * 3).map(|_| quadro)).ler();
            let numeros = [
                leitura.atual,
                leitura.media,
                leitura.um_por_cento,
                leitura.um_por_mil,
            ];
            assert!(
                numeros.iter().all(|numero| perto(*numero, ritmo)),
                "{leitura:?}"
            );
        }
    }

    #[test]
    fn a_travada_aparece_nos_lentos_e_quase_some_na_media() {
        // Em 5 mil quadros, 45 demoram 5 ms e 5 demoram 50 ms.
        let quadros = (0..5000).map(|quadro| match quadro % 1000 {
            0 => Duration::from_millis(50),
            1..=9 => Duration::from_millis(5),
            _ => RAPIDO,
        });
        let leitura = contar(quadros).ler();
        assert!(perto(leitura.um_por_mil, 20), "{leitura:?}");
        // Em cada dez lentos, um de 50 ms e nove de 5 ms levam 95 ms. A última leitura
        // acontece um pouco antes do fim, então a conta não é exata.
        assert!((95..=110).contains(&leitura.um_por_cento), "{leitura:?}");
        assert!(leitura.media > 900, "{leitura:?}");
    }

    #[test]
    fn a_travada_e_esquecida_depois_de_dez_segundos() {
        let mut contador = contar([Duration::from_millis(200)]);
        for _ in 0..5600 {
            contador.contar(RAPIDO);
        }
        // Um quadro de 200 ms e quatro de 1 ms.
        assert!(perto(contador.ler().um_por_mil, 25));
        for _ in 0..6000 {
            contador.contar(RAPIDO);
        }
        assert!(perto(contador.ler().um_por_mil, 1000));
        assert!(contador.total.tempo <= MEMORIA);
        assert_eq!(contador.total.quadros, contador.tempos.len() as u64);
    }

    #[test]
    fn a_abertura_e_a_janela_minimizada_nao_contam() {
        let mut contador = Contador::default();
        let mut agora = Instant::now();
        for pausa in [3, 60] {
            agora += Duration::from_secs(pausa);
            contador.pausar();
            for _ in 0..=1000 {
                contador.marcar(agora);
                agora += RAPIDO;
            }
        }
        assert_eq!(contador.total.quadros, 2000);
        assert_eq!(contador.total.tempo, 2_000_000_000);
    }

    #[test]
    fn uma_tentativa_sem_imagem_nao_vira_quadro() {
        let mut contador = Contador::default();
        let comeco = Instant::now();
        // A imagem do terceiro começo não veio, e ninguém avisou o contador.
        for milissegundos in [0, 1, 3] {
            contador.marcar(comeco + Duration::from_millis(milissegundos));
        }
        assert_eq!(contador.tempos, [1_000_000, 2_000_000]);
    }

    #[test]
    fn a_faixa_nunca_diminui_quando_o_tempo_cresce() {
        let tempos = (0..40).flat_map(|dobro| (0..64).map(move |parte| (64 + parte) << dobro));
        let faixas: Vec<_> = tempos.map(achar_faixa).collect();
        assert!(faixas.is_sorted());
        assert_eq!(faixas.last(), Some(&(FAIXAS - 1)));
        assert_eq!(achar_faixa(1), 1);
        assert_eq!(achar_faixa(u64::MAX), FAIXAS - 1);
    }
}
