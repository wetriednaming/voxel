//! Diz quanto cada canto de uma face está apertado entre outros blocos.

use glam::IVec3;

use crate::{malha::Retangulo, mundo::Mundo};

/// Uma face e a luz dos quatro cantos dela. A ordem dos campos é a que `luz.wgsl` lê.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FaceComQuinas {
    pub face: Retangulo,
    /// Dois bits por canto, de 0, o mais escuro, a 3, o aberto. O canto é `u + 2 * v`.
    pub quinas: u32,
}

const TODAS_ABERTAS: u32 = 0xFF;

pub fn medir(mundo: &Mundo, faces: &[Retangulo]) -> Vec<FaceComQuinas> {
    let medir = |face: &Retangulo| FaceComQuinas {
        face: *face,
        quinas: medir_face(mundo, face),
    };
    faces.iter().map(medir).collect()
}

fn medir_face(mundo: &Mundo, face: &Retangulo) -> u32 {
    // O chão de fora é um retângulo enorme e liso, sem nada encostado.
    if face.tamanho != [1, 1] {
        return TODAS_ABERTAS;
    }
    let eixo = (face.direcao / 2) as usize;
    let mut na_frente = IVec3::from_array(face.canto);
    if face.direcao.is_multiple_of(2) {
        na_frente[eixo] -= 1;
    }
    let (u, v) = (IVec3::AXES[(eixo + 1) % 3], IVec3::AXES[(eixo + 2) % 3]);
    (0..4).fold(0, |quinas, canto| {
        let para = |lado: IVec3, vai: bool| if vai { lado } else { -lado };
        let (u, v) = (para(u, canto & 1 == 1), para(v, canto & 2 == 2));
        let tapa = |lugar| u32::from(mundo.tem_bloco(lugar));
        let (de_u, de_v) = (tapa(na_frente + u), tapa(na_frente + v));
        // Com os dois lados tapados, o bloco da ponta nem aparece.
        let aberto = if de_u + de_v == 2 {
            0
        } else {
            3 - de_u - de_v - tapa(na_frente + u + v)
        };
        quinas | aberto << (2 * canto)
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{malha, mundo::Bloco};

    /// A luz dos quatro cantos do topo do chão em zero.
    fn ler_o_chao(mundo: &Mundo) -> [u32; 4] {
        let faces = malha::montar(mundo);
        let medidas = medir(mundo, &faces);
        let chao = medidas
            .iter()
            .find(|medida| medida.face.canto == [0, 0, 0] && medida.face.direcao == 3)
            .unwrap();
        [0, 1, 2, 3].map(|canto| chao.quinas >> (2 * canto) & 3)
    }

    fn por(mundo: &mut Mundo, x: i32, z: i32) {
        let lugar = IVec3::new(x, 0, z);
        mundo.encher(lugar, lugar + IVec3::ONE, Some(Bloco::Pedra));
    }

    #[test]
    fn chao_aberto_nao_escurece() {
        assert_eq!(ler_o_chao(&Mundo::plano()), [3; 4]);
    }

    #[test]
    fn so_escurece_o_canto_perto_do_bloco() {
        // No topo, u é o Z e v é o X.
        let mut mundo = Mundo::plano();
        por(&mut mundo, 1, 0);
        assert_eq!(ler_o_chao(&mundo), [3, 3, 2, 2]);
        por(&mut mundo, 0, 1);
        assert_eq!(ler_o_chao(&mundo), [3, 2, 2, 0]);
    }

    #[test]
    fn o_bloco_da_ponta_escurece_so_um_canto() {
        let mut mundo = Mundo::plano();
        por(&mut mundo, -1, -1);
        assert_eq!(ler_o_chao(&mundo), [2, 3, 3, 3]);
    }
}
