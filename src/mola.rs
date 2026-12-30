use std::f64::consts::E;

/// Vai até um alvo sem passar dele, e começa e termina devagar. Quanto maior a força,
/// mais rápido ela chega.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mola {
    pub valor: f64,
    /// Quanto o valor muda por segundo.
    pub velocidade: f64,
}

impl Mola {
    /// É a solução exata: o mesmo tempo dá o mesmo resultado em um quadro ou em muitos.
    pub fn avancar(&mut self, alvo: f64, forca: f64, segundos: f64) {
        let falta = self.valor - alvo;
        let impulso = self.velocidade + forca * falta;
        let resto = (-forca * segundos).exp();
        self.velocidade = (self.velocidade - forca * impulso * segundos) * resto;
        self.valor = alvo + (falta + impulso * segundos) * resto;
    }

    /// Dá um tranco que leva a mola parada exatamente até `fundo` antes de ela voltar.
    pub fn empurrar(&mut self, fundo: f64, forca: f64) {
        self.velocidade += fundo * forca * E;
    }
}
