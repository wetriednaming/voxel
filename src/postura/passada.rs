//! O caminho que um pé faz em um ciclo das pernas.

use std::f64::consts::PI;

use glam::FloatExt;

/// Um jeito de andar. As distâncias são em blocos.
#[derive(Clone, Copy, Debug)]
pub struct Marcha {
    /// Que parte do ciclo o pé passa no chão, de 0 a 1.
    pub no_chao: f64,
    /// Até onde o pé vai à frente do quadril e atrás dele.
    pub a_frente: f64,
    pub atras: f64,
    /// Quanto o pé sobe na volta.
    pub sobe: f64,
    /// Quanto o calcanhar levanta ao sair do chão, em radianos.
    pub empurra: f64,
    /// Quanto o quadril desce quando um pé apoia.
    pub desce: f64,
    /// Quanto o braço vai para cada lado, em radianos.
    pub braco: f64,
    pub cotovelo: f64,
    /// Quanto o tronco pende para a frente e gira a cada passo, em radianos.
    pub tronco: f64,
    pub torcao: f64,
}

pub const ANDANDO: Marcha = Marcha {
    no_chao: 0.35,
    a_frente: 0.34,
    atras: 0.44,
    sobe: 0.16,
    empurra: 0.75,
    desce: 0.065,
    braco: 0.55,
    cotovelo: 0.3,
    tronco: 0.05,
    torcao: 0.11,
};

pub const CORRENDO: Marcha = Marcha {
    no_chao: 0.27,
    a_frente: 0.38,
    atras: 0.54,
    sobe: 0.3,
    empurra: 0.95,
    desce: 0.12,
    braco: 0.85,
    cotovelo: 1.35,
    tronco: 0.24,
    torcao: 0.16,
};

pub const AGACHADO: Marcha = Marcha {
    no_chao: 0.6,
    a_frente: 0.24,
    atras: 0.24,
    sobe: 0.08,
    empurra: 0.35,
    desce: 0.02,
    braco: 0.16,
    cotovelo: 0.5,
    tronco: 0.42,
    torcao: 0.06,
};

/// Quanto a ponta do pé sobe para o calcanhar chegar primeiro ao chão, em radianos.
const PONTA_NA_CHEGADA: f64 = 0.3;

impl Marcha {
    pub fn misturar(&self, outra: &Self, quanto: f64) -> Self {
        let entre = |ler: fn(&Self) -> f64| ler(self).lerp(ler(outra), quanto);
        Self {
            no_chao: entre(|m| m.no_chao),
            a_frente: entre(|m| m.a_frente),
            atras: entre(|m| m.atras),
            sobe: entre(|m| m.sobe),
            empurra: entre(|m| m.empurra),
            desce: entre(|m| m.desce),
            braco: entre(|m| m.braco),
            cotovelo: entre(|m| m.cotovelo),
            tronco: entre(|m| m.tronco),
            torcao: entre(|m| m.torcao),
        }
    }

    /// Onde o pé está em uma parte do ciclo, de 0 a 1. Em zero, ele acaba de tocar o chão.
    pub fn achar_pe(&self, ciclo: f64) -> Passo {
        let caminho = self.a_frente + self.atras;
        if ciclo < self.no_chao {
            let parte = ciclo / self.no_chao;
            let chegando = 1.0 - suavizar(parte / 0.25);
            let saindo = suavizar((parte - 0.5) / 0.5);
            return Passo {
                a_frente: self.a_frente - caminho * parte,
                altura: 0.0,
                ponta: PONTA_NA_CHEGADA * chegando - self.empurra * saindo,
            };
        }
        let no_ar = 1.0 - self.no_chao;
        let parte = (ciclo - self.no_chao) / no_ar;
        // O pé sai e chega quase na velocidade do chão. Sem isso, ele para no ar e só depois anda.
        let embalo = -0.7 * caminho * no_ar / self.no_chao;
        Passo {
            a_frente: -self.atras
                + caminho * suavizar(parte)
                + embalo * parte * (1.0 - parte) * (1.0 - 2.0 * parte),
            // Sobe mais depressa do que desce.
            altura: self.sobe * (PI * parte.powf(0.8)).sin().powi(2),
            ponta: (-self.empurra).lerp(PONTA_NA_CHEGADA, suavizar(parte)),
        }
    }
}

/// Onde um pé está, na direção em que o corpo anda.
#[derive(Clone, Copy, Debug, Default)]
pub struct Passo {
    pub a_frente: f64,
    pub altura: f64,
    pub ponta: f64,
}

/// Vai de 0 a 1 e começa e termina devagar.
pub fn suavizar(parte: f64) -> f64 {
    let parte = parte.clamp(0.0, 1.0);
    parte * parte * (3.0 - 2.0 * parte)
}
