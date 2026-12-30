/// O nome de cada jeito de iluminar e as partes que ele liga, na ordem de `CHAVES`.
/// `build.rs` também lê esta lista, e faz um shader para cada linha.
pub const VARIANTES: [(&str, [bool; 4]); 6] = [
    ("quinas", [true, false, false, false]),
    ("sombra", [false, true, false, false]),
    ("sombra em pixels", [false, true, true, false]),
    ("quinas e sombra", [true, true, true, false]),
    ("cor", [false, false, false, true]),
    ("tudo", [true, true, true, true]),
];
