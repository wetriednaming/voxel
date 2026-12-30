//! O texto do contador. Só é refeito quando a leitura muda, duas vezes por segundo.

use crate::contador::Leitura;

/// Quantas letras cabem em uma linha.
pub const COLUNAS: usize = 16;

/// Uma letra é um desenho de 5 × 6 pixels, com um bit para cada um. O primeiro bit é o do
/// canto de cima, à esquerda, como `painel.wgsl` lê.
pub type Linha = [u32; COLUNAS];

pub fn escrever(leitura: Leitura) -> [Linha; 4] {
    [
        ("FPS", leitura.atual),
        ("Média", leitura.media),
        ("1% low", leitura.um_por_cento),
        ("0,1% low", leitura.um_por_mil),
    ]
    .map(|(nome, numero)| desenhar_linha(&format!("{nome:<10}{numero:>6}")))
}

fn desenhar_linha(texto: &str) -> Linha {
    let mut linha = [0; COLUNAS];
    for (lugar, letra) in linha.iter_mut().zip(texto.chars()) {
        *lugar = desenhar_letra(letra);
    }
    linha
}

/// O que não tem desenho vira espaço.
fn desenhar_letra(letra: char) -> u32 {
    let Some((_, linhas)) = LETRAS.iter().find(|(nome, _)| *nome == letra) else {
        return 0;
    };
    (0..)
        .zip(linhas.iter().flat_map(|linha| linha.bytes()))
        .fold(0, |bits, (lugar, pixel)| {
            bits | (u32::from(pixel == b'#') << lugar)
        })
}

/// Só as letras que o contador usa.
#[rustfmt::skip]
const LETRAS: [(char, [&str; 6]); 23] = [
    ('0', [".###.", "#...#", "#...#", "#...#", "#...#", ".###."]),
    ('1', ["..#..", ".##..", "..#..", "..#..", "..#..", ".###."]),
    ('2', ["####.", "....#", "..##.", ".#...", "#....", "#####"]),
    ('3', ["####.", "....#", "..##.", "....#", "....#", "####."]),
    ('4', ["#..#.", "#..#.", "#..#.", "#####", "...#.", "...#."]),
    ('5', ["#####", "#....", "####.", "....#", "....#", "####."]),
    ('6', [".###.", "#....", "####.", "#...#", "#...#", ".###."]),
    ('7', ["#####", "....#", "...#.", "..#..", "..#..", "..#.."]),
    ('8', [".###.", "#...#", ".###.", "#...#", "#...#", ".###."]),
    ('9', [".###.", "#...#", "#...#", ".####", "....#", ".###."]),
    ('F', ["#####", "#....", "####.", "#....", "#....", "#...."]),
    ('P', ["####.", "#...#", "#...#", "####.", "#....", "#...."]),
    ('S', [".####", "#....", ".###.", "....#", "....#", "####."]),
    ('M', ["#...#", "##.##", "#.#.#", "#...#", "#...#", "#...#"]),
    ('é', ["...##", ".....", ".###.", "#####", "#....", ".###."]),
    ('d', ["....#", "....#", ".####", "#...#", "#...#", ".####"]),
    ('i', ["..#..", ".....", ".##..", "..#..", "..#..", ".###."]),
    ('a', [".....", ".....", ".###.", "#..#.", "#..#.", ".####"]),
    ('l', [".##..", "..#..", "..#..", "..#..", "..#..", ".###."]),
    ('o', [".....", ".....", ".###.", "#...#", "#...#", ".###."]),
    ('w', [".....", ".....", "#...#", "#.#.#", "#.#.#", ".#.#."]),
    ('%', ["#...#", "...#.", "..#..", "..#..", ".#...", "#...#"]),
    (',', [".....", ".....", ".....", ".....", "..#..", ".#..."]),
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todas_as_letras_do_contador_tem_desenho_de_cinco_por_seis() {
        for letra in "FPSMédia1%low0,23456789".chars() {
            assert_ne!(desenhar_letra(letra), 0, "{letra}");
        }
        for (letra, linhas) in LETRAS {
            assert!(linhas.iter().all(|linha| linha.len() == 5), "{letra}");
        }
    }

    #[test]
    fn o_numero_fica_encostado_na_direita() {
        let leitura = Leitura {
            um_por_mil: 12345,
            ..Leitura::default()
        };
        let linha = escrever(leitura)[3];
        assert_eq!(linha[..8], desenhar_linha("0,1% low")[..8]);
        assert_eq!(linha[8..11], [0; 3]);
        assert_eq!(
            linha[11..],
            "12345".chars().map(desenhar_letra).collect::<Vec<_>>()
        );
    }

    #[test]
    fn o_primeiro_bit_e_o_canto_de_cima_a_esquerda() {
        // A vírgula só tem dois pixels, nas duas últimas linhas.
        assert_eq!(desenhar_letra(','), (1 << 22) | (1 << 26));
        assert_eq!(desenhar_letra('F') & 0b11111, 0b11111);
        assert_eq!(desenhar_letra(' '), 0);
    }
}
