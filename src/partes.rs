//! As partes da luz que ligam e desligam sozinhas.

include!("partes/quantas.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partes {
    pub quinas: bool,
    pub sombra: bool,
    pub cor: bool,
    /// Só aparecem com a sombra e a cor, porque são feitos das duas.
    pub fachos: bool,
}

impl Partes {
    pub const COMBINACOES: usize = 1 << PARTES;

    pub const NENHUMA: Self = Self {
        quinas: false,
        sombra: false,
        cor: false,
        fachos: false,
    };

    pub const TODAS: Self = Self {
        quinas: true,
        sombra: true,
        cor: true,
        fachos: true,
    };

    /// O número do shader desta combinação.
    pub fn numero(self) -> usize {
        [self.quinas, self.sombra, self.cor, self.fachos]
            .iter()
            .enumerate()
            .map(|(parte, liga)| usize::from(*liga) << parte)
            .sum()
    }

    pub fn mostra_fachos(self) -> bool {
        self.fachos && self.sombra && self.cor
    }
}
