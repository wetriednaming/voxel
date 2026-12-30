//! O que faz a câmera parecer um corpo andando. Nada daqui volta para o corpo: a
//! mira, a velocidade e o pulo são os mesmos com tudo no zero.

use std::f64::consts::{E, TAU};

use crate::corpo::Corpo;

/// Um passo de cada pé, em blocos. Andando, dá pouco mais de dois pés no chão por
/// segundo. Mais curta que isso, a câmera treme em vez de balançar.
const PASSADA: f64 = 4.0;

/// Quanto andou, em blocos, quando o primeiro pé apoia, e quanto anda até o outro. É onde
/// a câmera chega ao ponto mais baixo do balanço, para o som e a imagem baterem juntos.
const PRIMEIRO_APOIO: f64 = PASSADA * 3.0 / 8.0;
const ENTRE_APOIOS: f64 = PASSADA / 2.0;

/// Quanto a cabeça sobe e desce, e vai para os lados, em blocos. O Arthur escolheu
/// jogando: com pouco mais da metade disso, a sensação de movimento some. Para não
/// enjoar, a imagem não inclina e o pé não dá tranco ao bater no chão.
const ALTURA_DO_BALANCO: f64 = 0.0385;
const LARGURA_DO_BALANCO: f64 = 0.035;

/// A velocidade de quem anda, em blocos por segundo. Nela, o balanço está em 100%.
const ANDANDO: f64 = 4.317;
const MOLA_DO_BALANCO: f64 = 12.0;

/// Quanto a câmera cede para cada bloco por segundo da queda, e o máximo, em blocos.
const CEDE_POR_VELOCIDADE: f64 = 0.005;
const CEDE_NO_MAXIMO: f64 = 0.2;
const MOLA_DO_POUSO: f64 = 12.0;

/// Quanto a perna de quem anda gira para a frente, em radianos. Só a sombra mostra.
const GIRO_DA_PERNA: f64 = 0.6;

/// Quanto a visão abre na corrida.
const ABERTURA: f64 = 0.06;
const MOLA_DA_ABERTURA: f64 = 12.0;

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
    /// O giro da perna direita para a frente, em radianos. A câmera não usa.
    pub perna: f64,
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
        let forca = self.forca.valor * quanto.balanco;
        Efeito {
            lado: forca * LARGURA_DO_BALANCO * ciclo.sin(),
            altura: forca * ALTURA_DO_BALANCO * (2.0 * ciclo).sin()
                - (self.pouso.valor * quanto.pouso).min(CEDE_NO_MAXIMO),
            perna: self.forca.valor * GIRO_DA_PERNA * ciclo.sin(),
            abertura: 1.0 + ABERTURA * self.corrida.valor * quanto.corrida,
        }
    }
}

/// Quantas vezes um pé já apoiou no chão, para quem andou esta distância.
pub fn contar_apoios(andado: f64) -> u64 {
    ((andado - PRIMEIRO_APOIO) / ENTRE_APOIOS + 1.0) as u64
}

/// Quanto o corpo andou até um apoio. O primeiro é o 1.
pub fn medir_apoio(apoio: u64) -> f64 {
    PRIMEIRO_APOIO + ENTRE_APOIOS * (apoio as f64 - 1.0)
}

#[cfg(test)]
mod testes;
