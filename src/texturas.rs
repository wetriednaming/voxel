//! Qual textura vai em cada face, e as versões menores que aparecem de longe.

use crate::mundo::Bloco;

include!("texturas/lista.rs");

/// Quantos pixels cada textura tem de lado.
pub const LADO: usize = 16;
/// De 16 × 16 até 1 × 1.
pub const NIVEIS: usize = 5;

const PIXEL: usize = 4;

/// Todas as texturas em sequência, um estilo depois do outro, em vermelho, verde, azul
/// e opacidade.
const PIXELS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/texturas.bin"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Topo,
    Lado,
    Fundo,
}

/// Devolve o lugar da textura em `TEXTURAS`.
pub fn escolher(bloco: Bloco, face: Face) -> u32 {
    match (bloco, face) {
        (Bloco::Grama, Face::Topo) => 0,
        (Bloco::Grama, Face::Lado) => 1,
        (Bloco::Grama, Face::Fundo) | (Bloco::Terra, _) => 2,
        (Bloco::Pedra, _) => 3,
        (Bloco::Areia, _) => 4,
        (Bloco::Tronco, Face::Lado) => 5,
        (Bloco::Tronco, _) => 6,
        (Bloco::Folha, _) => 7,
        (Bloco::Tabua, _) => 8,
        (Bloco::Pedregulho, _) => 9,
    }
}

/// Um nível de tamanho por vez, do maior para o menor, com todas as texturas em cada um.
/// Sem os níveis menores, o chão distante cintilaria a cada giro da câmera.
pub fn montar_niveis() -> Vec<Vec<u8>> {
    let mut niveis = vec![PIXELS.to_vec()];
    let mut lado = LADO;
    while lado > 1 {
        let maior = &niveis[niveis.len() - 1];
        let menor = maior
            .chunks_exact(lado * lado * PIXEL)
            .flat_map(|textura| encolher(textura, lado))
            .collect();
        niveis.push(menor);
        lado /= 2;
    }
    niveis
}

/// Junta cada quatro pixels em um. A média é da luz, e não do número guardado no
/// arquivo: sem isso, o que está longe escureceria.
fn encolher(textura: &[u8], lado: usize) -> Vec<u8> {
    let mut menor = Vec::with_capacity(textura.len() / 4);
    for y in (0..lado).step_by(2) {
        for x in (0..lado).step_by(2) {
            for canal in 0..PIXEL {
                let luz = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .map(|(dx, dy)| textura[((y + dy) * lado + x + dx) * PIXEL + canal])
                    .map(acender);
                menor.push(apagar(luz.iter().sum::<f64>() / 4.0));
            }
        }
    }
    menor
}

/// Do número do arquivo, em sRGB, para a quantidade de luz.
fn acender(valor: u8) -> f64 {
    let valor = f64::from(valor) / 255.0;
    if valor <= 0.04045 {
        valor / 12.92
    } else {
        ((valor + 0.055) / 1.055).powf(2.4)
    }
}

fn apagar(luz: f64) -> u8 {
    let valor = if luz <= 0.0031308 {
        luz * 12.92
    } else {
        1.055 * luz.powf(1.0 / 2.4) - 0.055
    };
    (valor * 255.0).round() as u8
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_face_recebe_a_textura_com_o_nome_dela() {
        let casos = [
            (Bloco::Grama, Face::Topo, "grama-topo"),
            (Bloco::Grama, Face::Lado, "grama-lado"),
            (Bloco::Grama, Face::Fundo, "terra"),
            (Bloco::Terra, Face::Lado, "terra"),
            (Bloco::Pedra, Face::Topo, "pedra"),
            (Bloco::Areia, Face::Topo, "areia"),
            (Bloco::Tronco, Face::Lado, "tronco-lado"),
            (Bloco::Tronco, Face::Topo, "tronco-topo"),
            (Bloco::Tronco, Face::Fundo, "tronco-topo"),
            (Bloco::Folha, Face::Lado, "folha"),
            (Bloco::Tabua, Face::Topo, "tabua"),
            (Bloco::Pedregulho, Face::Lado, "pedregulho"),
        ];
        for (bloco, face, nome) in casos {
            assert_eq!(TEXTURAS[escolher(bloco, face) as usize], nome);
        }
    }

    #[test]
    fn os_niveis_vao_ate_um_pixel_em_todas_as_texturas() {
        let niveis = montar_niveis();
        assert_eq!(niveis.len(), NIVEIS);
        for (nivel, pixels) in niveis.iter().enumerate() {
            let lado = LADO >> nivel;
            let esperado = lado * lado * PIXEL * ESTILOS.len() * TEXTURAS.len();
            assert_eq!(pixels.len(), esperado);
        }
    }

    #[test]
    fn de_longe_a_textura_nao_escurece() {
        let xadrez = [[0, 0, 0, 255], [255; 4], [255; 4], [0, 0, 0, 255]].concat();
        // Metade da luz é 188 em sRGB, e não 128.
        assert_eq!(encolher(&xadrez, 2), [188, 188, 188, 255]);
        for valor in 0..=255 {
            assert_eq!(apagar(acender(valor)), valor);
        }
    }
}
