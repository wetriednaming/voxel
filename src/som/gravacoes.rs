//! Os sons que vão dentro do jogo. Ficam todos na memória desde o começo, para nenhum passo
//! esperar o disco.

include!("lista.rs");

/// Quantas amostras cada segundo tem.
pub const TAXA: u32 = 48_000;

/// Antes de cada som vem quantas amostras ele tem.
const JUNTOS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sons.bin"));

/// Todos os sons, na ordem de `CONJUNTOS`.
pub fn abrir() -> Vec<Vec<i16>> {
    let mut sons = Vec::new();
    let mut resto = JUNTOS;
    while let Some((tamanho, depois)) = resto.split_first_chunk() {
        let (som, depois) = depois.split_at(u32::from_le_bytes(*tamanho) as usize * 2);
        let (amostras, _) = som.as_chunks();
        sons.push(amostras.iter().map(|&a| i16::from_le_bytes(a)).collect());
        resto = depois;
    }
    sons
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todo_som_da_lista_esta_no_jogo() {
        let quantos: usize = CONJUNTOS.iter().map(|(_, versoes)| versoes).sum();
        assert_eq!(abrir().len(), quantos);
    }

    #[test]
    fn o_som_comeca_junto_com_o_pe_e_termina_sem_estalo() {
        for (numero, som) in abrir().iter().enumerate() {
            let segundos = som.len() as f64 / f64::from(TAXA);
            assert!((0.2..0.5).contains(&segundos), "som {numero}: {segundos} s");
            let pico = |parte: &[i16]| parte.iter().map(|a| a.unsigned_abs()).max().unwrap();
            // Um décimo do pico já se ouve. Ele chega em até 30 ms.
            assert!(pico(&som[..1440]) > pico(som) / 10, "som {numero}");
            assert!(pico(&som[som.len() - 48..]) < 100, "som {numero}");
        }
    }
}
