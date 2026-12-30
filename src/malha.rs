//! Transforma os blocos nas faces que a placa de vídeo desenha.

use glam::IVec3;

use crate::{
    mundo::{Bloco, MAIOR, MENOR, Mundo},
    quinas,
    texturas::{self, Face},
};

/// Um retângulo na borda de um ou mais blocos. A ordem dos campos é a que `luz.wgsl` lê.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retangulo {
    pub canto: [i32; 3],
    /// Nos dois eixos que vêm depois do eixo da face, na ordem X, Y, Z, X.
    pub tamanho: [i32; 2],
    /// Duas direções por eixo: primeiro contra ele, depois a favor.
    pub direcao: u8,
    /// A luz dos quatro cantos, como `quinas::medir` devolve.
    pub quinas: u8,
    pub textura: u16,
}

// O mundo tem uma destas por face, e a placa recebe os bytes como estão, sem espaço vazio.
const _: () = assert!(size_of::<Retangulo>() == 24);

const ABAIXO: u8 = 2;
const ACIMA: u8 = 3;

/// O chão de fora da área. Só o pedaço perto do jogador chega a ser desenhado.
const LONGE: i32 = 1 << 29;

pub fn montar(mundo: &Mundo) -> Vec<Retangulo> {
    let mut faces = montar_chao_de_fora().to_vec();
    faces.extend(montar_trecho(mundo, MENOR, MAIOR));
    faces
}

/// Só as faces dos blocos entre os dois cantos, sem incluir o maior.
pub fn montar_trecho(mundo: &Mundo, menor: IVec3, maior: IVec3) -> Vec<Retangulo> {
    let mut faces = Vec::new();
    for x in menor.x..maior.x {
        for y in menor.y..maior.y {
            for z in menor.z..maior.z {
                let lugar = IVec3::new(x, y, z);
                if let Some(bloco) = mundo.achar(lugar) {
                    faces.extend(
                        (0..6)
                            .filter(|direcao| !mundo.tem_bloco(lugar + apontar(*direcao)))
                            .map(|direcao| montar_face(mundo, bloco, lugar, direcao)),
                    );
                }
            }
        }
    }
    faces
}

fn apontar(direcao: u8) -> IVec3 {
    let mut lado = IVec3::ZERO;
    lado[(direcao / 2) as usize] = if direcao % 2 == 1 { 1 } else { -1 };
    lado
}

fn montar_face(mundo: &Mundo, bloco: Bloco, lugar: IVec3, direcao: u8) -> Retangulo {
    let face = match direcao {
        ABAIXO => Face::Fundo,
        ACIMA => Face::Topo,
        _ => Face::Lado,
    };
    Retangulo {
        canto: (lugar + apontar(direcao).max(IVec3::ZERO)).to_array(),
        tamanho: [1, 1],
        direcao,
        quinas: quinas::medir(mundo, lugar + apontar(direcao), (direcao / 2) as usize),
        textura: texturas::escolher(bloco, face),
    }
}

/// Quatro retângulos em volta da área, para o chão dela poder ter buracos. Eles entram um
/// bloco nela. Só encostar deixaria furos de um pixel na emenda: a borda deles é uma linha
/// só, a da área tem um canto por bloco, e a placa arredonda as duas de jeitos diferentes.
fn montar_chao_de_fora() -> [Retangulo; 4] {
    [
        ([-LONGE, -LONGE], [LONGE, MENOR.z + 1]),
        ([-LONGE, MAIOR.z - 1], [LONGE, LONGE]),
        ([-LONGE, MENOR.z], [MENOR.x + 1, MAIOR.z]),
        ([MAIOR.x - 1, MENOR.z], [LONGE, MAIOR.z]),
    ]
    .map(|([x, z], [ate_x, ate_z])| Retangulo {
        canto: [x, 0, z],
        tamanho: [ate_z - z, ate_x - x],
        direcao: ACIMA,
        quinas: quinas::ABERTAS,
        textura: texturas::escolher(Bloco::Grama, Face::Topo),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    const FORA: usize = 4;

    #[test]
    fn um_bloco_solto_tem_seis_faces_e_dois_juntos_tem_dez() {
        let area = MAIOR - MENOR;
        let chao = (area.x * area.z) as usize;
        let mut mundo = Mundo::plano();
        assert_eq!(montar(&mundo).len(), FORA + chao);
        let lugar = IVec3::new(0, 5, 0);
        mundo.encher(lugar, lugar + IVec3::ONE, Some(Bloco::Pedra));
        assert_eq!(montar(&mundo).len(), FORA + chao + 6);
        mundo.encher(lugar, lugar + IVec3::new(2, 1, 1), Some(Bloco::Pedra));
        assert_eq!(montar(&mundo).len(), FORA + chao + 10);
    }

    #[test]
    fn cada_face_fica_na_borda_do_bloco() {
        let lugar = IVec3::new(3, 5, -7);
        let mundo = Mundo::plano();
        let cantos = (0..6).map(|direcao| montar_face(&mundo, Bloco::Tronco, lugar, direcao).canto);
        let esperados = [
            [3, 5, -7],
            [4, 5, -7],
            [3, 5, -7],
            [3, 6, -7],
            [3, 5, -7],
            [3, 5, -6],
        ];
        assert!(cantos.eq(esperados));
    }

    #[test]
    fn o_chao_de_fora_entra_so_um_bloco_na_area() {
        let esta_coberto = |x: i32, z: i32| {
            montar_chao_de_fora().iter().any(|face| {
                let ([de_x, _, de_z], [fundo, largura]) = (face.canto, face.tamanho);
                (de_x..de_x + largura).contains(&x) && (de_z..de_z + fundo).contains(&z)
            })
        };
        for x in MENOR.x - 2..MAIOR.x + 2 {
            for z in MENOR.z - 2..MAIOR.z + 2 {
                let no_meio = (MENOR.x + 1..MAIOR.x - 1).contains(&x)
                    && (MENOR.z + 1..MAIOR.z - 1).contains(&z);
                assert_eq!(esta_coberto(x, z), !no_meio, "em {x}, {z}");
            }
        }
    }

    /// O chão de fora passa por baixo dela, e taparia um buraco.
    #[test]
    fn a_beira_do_terreno_e_lisa() {
        let mundo = crate::terreno::montar();
        for x in MENOR.x..MAIOR.x {
            for z in MENOR.z..MAIOR.z {
                if x > MENOR.x && x < MAIOR.x - 1 && z > MENOR.z && z < MAIOR.z - 1 {
                    continue;
                }
                assert!(mundo.tem_bloco(IVec3::new(x, -1, z)));
                assert!(!mundo.tem_bloco(IVec3::new(x, 0, z)), "em {x}, {z}");
            }
        }
    }
}
