//! O que faz a câmera parecer um corpo andando. Nada daqui volta para o corpo: a
//! mira, a velocidade e o pulo são os mesmos com tudo no zero.

use std::f64::consts::{E, TAU};

use crate::corpo::Corpo;

/// Um passo de cada pé, em blocos. Andando, dá quase três pés no chão por segundo.
const PASSADA: f64 = 3.2;

/// Quanto a cabeça sobe e desce, e vai para os lados, em blocos.
const ALTURA_DO_BALANCO: f64 = 0.05;
const LARGURA_DO_BALANCO: f64 = 0.045;
/// Quanto ela inclina para o pé que apoia, em radianos.
const INCLINACAO_DO_BALANCO: f64 = 0.008;
/// Faz a descida ser mais rápida que a subida, como um pé que bate no chão. No zero,
/// o corpo parece flutuar.
const PESO_DO_PE: f64 = 0.45;

/// A velocidade de quem anda, em blocos por segundo. Nela, o balanço está em 100%.
const ANDANDO: f64 = 4.317;
const MOLA_DO_BALANCO: f64 = 22.0;

/// Quanto a câmera cede para cada bloco por segundo da queda, e o máximo, em blocos.
const CEDE_POR_VELOCIDADE: f64 = 0.0085;
const CEDE_NO_MAXIMO: f64 = 0.35;
const MOLA_DO_POUSO: f64 = 18.0;

/// Quanto a visão abre na corrida.
const ABERTURA: f64 = 0.10;
const MOLA_DA_ABERTURA: f64 = 20.0;

/// Quanto de cada efeito aparece. Zero desliga, e 1 é o padrão.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Intensidade {
    pub balanco: f64,
    pub pouso: f64,
    pub corrida: f64,
}

/// O que somar à câmera em um quadro.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Efeito {
    /// Em blocos, para a direita.
    pub lado: f64,
    /// Em blocos, para cima.
    pub altura: f64,
    /// Em radianos. Gira a imagem em volta da mira, que não sai do lugar.
    pub inclinacao: f64,
    /// Multiplica o campo de visão.
    pub abertura: f64,
}

/// Vai até um alvo sem passar dele, e começa e termina devagar. Quanto maior a força,
/// mais rápido ela chega.
#[derive(Default)]
struct Mola {
    valor: f64,
    velocidade: f64,
}

impl Mola {
    /// É a solução exata: o mesmo tempo dá o mesmo resultado em um quadro ou em muitos.
    fn avancar(&mut self, alvo: f64, forca: f64, segundos: f64) {
        let falta = self.valor - alvo;
        let impulso = self.velocidade + forca * falta;
        let resto = (-forca * segundos).exp();
        self.velocidade = (self.velocidade - forca * impulso * segundos) * resto;
        self.valor = alvo + (falta + impulso * segundos) * resto;
    }
}

#[derive(Default)]
pub struct Animacao {
    /// De 0, parado ou no ar, a pouco mais de 1, correndo.
    forca: Mola,
    corrida: Mola,
    /// Quanto a câmera está abaixo do lugar dela, em blocos.
    pouso: Mola,
}

impl Animacao {
    pub fn avancar(&mut self, corpo: &Corpo, segundos: f64) {
        let forca = if corpo.esta_no_chao() {
            corpo.medir_velocidade() / ANDANDO
        } else {
            0.0
        };
        let corrida = f64::from(corpo.esta_correndo());
        self.forca.avancar(forca, MOLA_DO_BALANCO, segundos);
        self.corrida.avancar(corrida, MOLA_DA_ABERTURA, segundos);
        self.pouso.avancar(0.0, MOLA_DO_POUSO, segundos);
    }

    /// Recebe a velocidade da queda, em blocos por segundo.
    pub fn pousar(&mut self, queda: f64) {
        let fundo = (queda * CEDE_POR_VELOCIDADE).min(CEDE_NO_MAXIMO);
        // Com este empurrão, a mola desce exatamente até o fundo antes de voltar.
        self.pouso.velocidade += fundo * MOLA_DO_POUSO * E;
    }

    /// O balanço segue a distância andada, e não o relógio. Por isso, quem empurra uma
    /// parede não anda no lugar.
    pub fn calcular(&self, andado: f64, quanto: Intensidade) -> Efeito {
        let ciclo = andado / PASSADA * TAU;
        let pe = 2.0 * ciclo;
        // Correr não é só andar mais rápido: o balanço cresce mais que a velocidade.
        let forca = self.forca.valor.max(0.0).powf(1.5) * quanto.balanco;
        let sobe = (pe - PESO_DO_PE * pe.sin()).sin();
        Efeito {
            lado: forca * LARGURA_DO_BALANCO * ciclo.sin(),
            altura: forca * ALTURA_DO_BALANCO * sobe
                - (self.pouso.valor * quanto.pouso).min(CEDE_NO_MAXIMO),
            inclinacao: forca * INCLINACAO_DO_BALANCO * ciclo.sin(),
            abertura: 1.0 + ABERTURA * self.corrida.valor * quanto.corrida,
        }
    }
}

#[cfg(test)]
mod testes;
