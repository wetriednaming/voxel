//! O que cada rodada da medição testa e o que ela juntou.

use std::{collections::VecDeque, time::Instant};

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
    pub fn montar(tela: &'static str, ritmo: Ritmo) -> Self {
        Self {
            tela,
            ritmo,
            toques: Vec::new(),
            quadros: Vec::new(),
            chegadas: Vec::new(),
            impossiveis: 0,
            pedacos: 0,
            bytes: 0,
        }
    }

    pub fn a_hora_da_tela_vale(&self) -> bool {
        contas::a_hora_da_tela_vale(self.chegadas.len(), self.impossiveis)
    }
}

/// Um toque já guardado na rodada dele, à espera da hora da tela.
struct Espera {
    rodada: usize,
    toque: usize,
    quadro: u64,
}

/// Os toques que a tela ainda não mostrou, na ordem dos quadros.
#[derive(Default)]
pub struct Esperas(VecDeque<Espera>);

impl Esperas {
    /// Guarda o toque já no envio. Se a hora da tela nunca vier, o tempo até o envio não se
    /// perde.
    pub fn guardar(&mut self, rodadas: &mut [Rodada], rodada: usize, quadro: u64, toque: Toque) {
        let toques = &mut rodadas[rodada].toques;
        self.0.push_back(Espera {
            rodada,
            toque: toques.len(),
            quadro,
        });
        toques.push(toque);
    }

    /// Um quadro que aparece mostra também o giro dos anteriores que a tela pulou.
    pub fn marcar_chegada(&mut self, rodadas: &mut [Rodada], quadro: u64, quando: Instant) {
        while let Some(espera) = self.0.pop_front_if(|espera| espera.quadro <= quadro) {
            rodadas[espera.rodada].toques[espera.toque].chegou = Some(quando);
        }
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
        .map(|(tela, ritmo)| Rodada::montar(tela, ritmo))
        .collect()
}
