use glam::{DVec3, IVec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bloco {
    Grama,
    Terra,
    Pedra,
    Areia,
    Tronco,
    Folha,
    Tabua,
    Pedregulho,
}

/// Os cantos da área que tem blocos guardados, sem incluir o maior. Fora dela, o chão
/// de grama continua sem fim, sempre abaixo de zero.
pub const MENOR: IVec3 = IVec3::new(-48, -4, -72);
pub const MAIOR: IVec3 = IVec3::new(48, 28, 24);

pub struct Mundo {
    blocos: Vec<Option<Bloco>>,
}

impl Mundo {
    /// Só o chão, sem nada em cima.
    pub fn plano() -> Self {
        let tamanho = MAIOR - MENOR;
        let quantos = tamanho.x * tamanho.y * tamanho.z;
        let mut mundo = Self {
            blocos: vec![None; quantos as usize],
        };
        let chao = |y| IVec3::new(MAIOR.x, y, MAIOR.z);
        mundo.encher(MENOR, chao(0), Some(Bloco::Terra));
        mundo.encher(chao(-1).with_x(MENOR.x).with_z(MENOR.z), chao(0), GRAMADO);
        mundo
    }

    pub fn achar(&self, lugar: IVec3) -> Option<Bloco> {
        match achar_indice(lugar) {
            Some(indice) => self.blocos[indice],
            None if lugar.y < 0 => GRAMADO,
            None => None,
        }
    }

    pub fn tem_bloco(&self, lugar: IVec3) -> bool {
        self.achar(lugar).is_some()
    }

    /// Troca tudo entre os dois cantos, sem incluir o maior. Sem bloco, cava. O que cai
    /// fora da área não muda.
    pub fn encher(&mut self, menor: IVec3, maior: IVec3, bloco: Option<Bloco>) {
        for x in menor.x..maior.x {
            for y in menor.y..maior.y {
                for z in menor.z..maior.z {
                    if let Some(indice) = achar_indice(IVec3::new(x, y, z)) {
                        self.blocos[indice] = bloco;
                    }
                }
            }
        }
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

const GRAMADO: Option<Bloco> = Some(Bloco::Grama);

fn achar_indice(lugar: IVec3) -> Option<usize> {
    let esta_dentro = lugar.cmpge(MENOR).all() && lugar.cmplt(MAIOR).all();
    let (perto, tamanho) = (lugar - MENOR, MAIOR - MENOR);
    esta_dentro.then(|| ((perto.x * tamanho.z + perto.z) * tamanho.y + perto.y) as usize)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_chao_continua_igual_fora_da_area() {
        let mundo = Mundo::plano();
        for x in [MENOR.x - 1, MENOR.x, 0, MAIOR.x - 1, MAIOR.x, 1_000_000] {
            assert_eq!(mundo.achar(IVec3::new(x, -1, 0)), Some(Bloco::Grama));
            assert_eq!(mundo.achar(IVec3::new(x, 0, 0)), None);
        }
    }

    #[test]
    fn encher_e_cavar_so_mudam_o_que_foi_pedido() {
        let mut mundo = Mundo::plano();
        let (menor, maior) = (IVec3::new(-2, 0, -2), IVec3::new(1, 2, 1));
        mundo.encher(menor, maior, Some(Bloco::Pedra));
        assert_eq!(mundo.achar(menor), Some(Bloco::Pedra));
        assert_eq!(mundo.achar(maior - IVec3::ONE), Some(Bloco::Pedra));
        assert_eq!(mundo.achar(maior), None);
        mundo.encher(menor, maior, None);
        assert_eq!(mundo.achar(menor), None);
        // Encher além da área não pode derrubar o jogo nem dar a volta.
        mundo.encher(MAIOR, MAIOR + IVec3::ONE, Some(Bloco::Pedra));
        assert_eq!(mundo.achar(MAIOR), None);
    }
}
