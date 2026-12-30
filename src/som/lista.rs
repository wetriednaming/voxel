// Usado pelo jogo e pelo `build.rs`. Cada nome é o começo dos arquivos em `sons`, e o número é
// quantas versões ele tem.

pub const CONJUNTOS: [(&str, usize); 16] = [
    ("grama-andar", 5),
    ("grama-correr", 5),
    ("grama-pousar", 4),
    ("terra-andar", 5),
    ("terra-correr", 5),
    ("terra-pousar", 4),
    ("pedra-andar", 5),
    ("pedra-correr", 5),
    ("pedra-pousar", 4),
    ("areia-andar", 5),
    ("areia-correr", 5),
    ("areia-pousar", 4),
    ("madeira-andar", 5),
    ("madeira-correr", 5),
    ("madeira-pousar", 4),
    ("folha-andar", 5),
];
