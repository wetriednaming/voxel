//! O que cada rodada da medição testa e o que ela juntou.

use std::time::Instant;

use super::{
    SO_CONFERE,
    contas::{self, Toque},
};

const VOLTAS: usize = if SO_CONFERE { 1 } else { 2 };

/// O nome e quantos pedaços de terreno chegam por segundo. Sem número, chegam sem parar.
pub type Ritmo = (&'static str, Option<f64>);

pub const RITMOS: [Ritmo; 3] = [
    ("parado", Some(0.0)),
    // Voar a 60 blocos por segundo vendo 512 blocos, pela conta do relatório de engenharia.
    ("voo", Some(480.0)),
    ("sem parar", None),
];

pub const TELAS: [&str; 2] = ["janela", "tela cheia"];

/// Tudo o que uma rodada juntou.
pub struct Rodada {
    pub tela: &'static str,
    pub ritmo: Ritmo,
    pub toques: Vec<Toque>,
    pub quadros: Vec<Instant>,
    pub chegadas: Vec<Instant>,
    /// Horas da tela que não podiam estar certas, e ficaram de fora.
    pub impossiveis: usize,
    pub pedacos: usize,
    pub bytes: usize,
}

impl Rodada {
    pub fn a_hora_da_tela_vale(&self) -> bool {
        contas::a_hora_da_tela_vale(self.chegadas.len(), self.impossiveis)
    }
}

/// As voltas pares vão na ordem contrária, para o computador esquentar igual em todas.
pub fn planejar() -> Vec<Rodada> {
    (0..VOLTAS)
        .flat_map(|volta| {
            let mut rodadas: Vec<_> = TELAS
                .into_iter()
                .flat_map(|tela| RITMOS.map(|ritmo| (tela, ritmo)))
                .collect();
            if volta % 2 == 1 {
                rodadas.reverse();
            }
            rodadas
        })
        .map(|(tela, ritmo)| Rodada {
            tela,
            ritmo,
            toques: Vec::new(),
            quadros: Vec::new(),
            chegadas: Vec::new(),
            impossiveis: 0,
            pedacos: 0,
            bytes: 0,
        })
        .collect()
}
