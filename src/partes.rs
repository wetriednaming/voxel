//! As partes da luz que ligam e desligam sozinhas.

include!("partes/quantas.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partes {
    pub quinas: bool,
    pub sombra: bool,
    /// A borda da sombra segue o pixel da textura. Não faz nada sem a sombra.
    pub em_pixels: bool,
    pub cor: bool,
}

impl Partes {
    pub const COMBINACOES: usize = 1 << PARTES;

    pub const NENHUMA: Self = Self {
        quinas: false,
        sombra: false,
        em_pixels: false,
        cor: false,
    };

    /// O número do shader desta combinação.
    pub fn numero(self) -> usize {
        [self.quinas, self.sombra, self.em_pixels, self.cor]
            .iter()
            .enumerate()
            .map(|(parte, liga)| usize::from(*liga) << parte)
            .sum()
    }

    /// Diz se o desenho muda em alguma coisa.
    pub fn tem_alguma(self) -> bool {
        self.quinas || self.sombra || self.cor
    }
}
