//! Diz quanto cada canto de uma face está apertado entre outros blocos.

use glam::IVec3;

use crate::mundo::Mundo;

/// Os quatro cantos de uma face sem nada encostado.
pub const ABERTAS: u8 = 0xFF;

/// Dois bits por canto, de 0, o mais escuro, a 3, o aberto. O canto é `u + 2 * v`, nos dois
/// eixos que vêm depois do eixo da face. `na_frente` é o lugar vazio para onde ela olha.
pub fn medir(mundo: &Mundo, na_frente: IVec3, eixo: usize) -> u8 {
    let (u, v) = (IVec3::AXES[(eixo + 1) % 3], IVec3::AXES[(eixo + 2) % 3]);
    (0..4).fold(0, |quinas, canto| {
        let para = |lado: IVec3, vai: bool| if vai { lado } else { -lado };
        let (u, v) = (para(u, canto & 1 == 1), para(v, canto & 2 == 2));
        let tapa = |lugar| u8::from(mundo.tem_bloco(lugar));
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
    use crate::mundo::Bloco;

    /// A luz dos quatro cantos do topo do chão em zero. No topo, u é o Z e v é o X.
    fn ler_o_chao(mundo: &Mundo) -> [u8; 4] {
        let quinas = medir(mundo, IVec3::ZERO, 1);
        [0, 1, 2, 3].map(|canto| quinas >> (2 * canto) & 3)
    }

    fn por(mundo: &mut Mundo, x: i32, z: i32) {
        let lugar = IVec3::new(x, 0, z);
        mundo.encher(lugar, lugar + IVec3::ONE, Some(Bloco::Pedra));
    }

    #[test]
    fn chao_aberto_nao_escurece() {
        assert_eq!(medir(&Mundo::plano(), IVec3::ZERO, 1), ABERTAS);
    }

    #[test]
    fn so_escurece_o_canto_perto_do_bloco() {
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
