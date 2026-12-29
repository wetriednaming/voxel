use glam::{DVec3, IVec3};

/// Uma pilha de blocos inteiros, do canto menor até o maior, sem incluir o maior.
#[derive(Clone, Copy, Debug)]
pub struct Caixa {
    pub menor: IVec3,
    pub maior: IVec3,
}

/// O chão ocupa tudo abaixo de zero e não tem fim. O resto são as caixas.
pub struct Mundo {
    pub caixas: Vec<Caixa>,
}

impl Mundo {
    pub fn tem_bloco(&self, bloco: IVec3) -> bool {
        bloco.y < 0
            || self
                .caixas
                .iter()
                .any(|caixa| bloco.cmpge(caixa.menor).all() && bloco.cmplt(caixa.maior).all())
    }

    /// Os blocos que encostam em uma região, pelo canto menor de cada um.
    pub fn achar_blocos(&self, menor: DVec3, maior: DVec3) -> Vec<IVec3> {
        let (de, ate) = (menor.floor().as_ivec3(), maior.floor().as_ivec3());
        let mut blocos = Vec::new();
        for x in de.x..=ate.x {
            for y in de.y..=ate.y {
                for z in de.z..=ate.z {
                    let bloco = IVec3::new(x, y, z);
                    if self.tem_bloco(bloco) {
                        blocos.push(bloco);
                    }
                }
            }
        }
        blocos
    }
}
