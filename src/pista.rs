//! A pista provisória, para testar o corpo até o terreno existir. O jogador nasce
//! em zero e olha para o norte, onde o Z diminui.

use glam::IVec3;

use crate::mundo::{Caixa, Mundo};

/// Canto menor e tamanho de cada caixa: X, Y e Z.
const CAIXAS: [([i32; 3], [i32; 3]); 24] = [
    // Escada e plataformas, com vãos de 2, 3 e 4 blocos.
    ([-1, 0, -8], [3, 1, 1]),
    ([-1, 0, -9], [3, 2, 1]),
    ([-1, 0, -14], [3, 3, 5]),
    ([-1, 0, -20], [3, 3, 4]),
    ([-1, 0, -27], [3, 3, 4]),
    ([-1, 0, -36], [3, 3, 5]),
    // Corredor de um bloco de largura, com o teto baixo na segunda metade.
    ([-9, 0, -20], [1, 3, 13]),
    ([-7, 0, -20], [1, 3, 13]),
    ([-8, 2, -20], [1, 1, 6]),
    // Colunas, para contornar as quinas.
    ([6, 0, -9], [1, 3, 1]),
    ([8, 0, -9], [1, 3, 1]),
    ([10, 0, -9], [1, 3, 1]),
    ([6, 0, -11], [1, 3, 1]),
    ([8, 0, -11], [1, 3, 1]),
    ([10, 0, -11], [1, 3, 1]),
    ([6, 0, -13], [1, 3, 1]),
    ([8, 0, -13], [1, 3, 1]),
    ([10, 0, -13], [1, 3, 1]),
    // Blocos soltos, para pular de um em um.
    ([7, 0, -18], [1, 1, 1]),
    ([9, 0, -20], [1, 1, 1]),
    ([7, 0, -22], [1, 2, 1]),
    ([9, 0, -25], [1, 2, 1]),
    ([7, 0, -28], [1, 3, 1]),
    // Muro comprido, para correr raspando.
    ([14, 0, -30], [1, 3, 24]),
];

pub fn montar() -> Mundo {
    let caixas = CAIXAS
        .map(|(menor, tamanho)| {
            let menor = IVec3::from_array(menor);
            Caixa {
                menor,
                maior: menor + IVec3::from_array(tamanho),
            }
        })
        .to_vec();
    Mundo { caixas }
}
