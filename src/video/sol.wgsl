// O que o desenho dos blocos e a conta do ar sabem do sol e dos mapas de sombra.
// `build.rs` põe este arquivo no fim de cada um dos dois, para um erro apontar a linha certa.

const MAPAS = 3;
const MINUTOS = 2;

// Até onde a vista vai, em blocos, e onde a neblina começa.
const ALCANCE = 160;
const COMECO_DA_NEBLINA = 24.0;

// Do lugar mais perto do sol ao mais longe, em blocos.
const FUNDO_DO_MAPA = 512.0;
// Até que parte do mapa a sombra vale. O resto é o que ele pode estar fora do lugar, que é
// metade de `PULO`, em `sombras.rs`, e a borda que os vizinhos leem.
const ALCANCE_DO_MAPA = 0.96;

// A sombra parada em um minuto do dia.
struct Sombra {
    // Para onde fica o sol, e quanto desta sombra aparece agora.
    direcao: vec4<f32>,
    // Os dois eixos do papel em que o sol desenha a sombra.
    lado: vec4<f32>,
    cima: vec4<f32>,
    // De cada mapa: o que falta do centro até os olhos nos dois eixos, um sobre o raio e o
    // que falta na direção do sol. Tudo em blocos.
    mapas: array<vec4<f32>, MAPAS>,
}

struct Sol {
    // Leva um ponto da tela de volta para uma direção no mundo.
    volta: mat4x4<f32>,
    // Para onde fica o sol, e quanto ele está aceso, de 0 a 1.
    direcao: vec4<f32>,
    // Os dois eixos em volta do sol de agora.
    lado: vec4<f32>,
    cima: vec4<f32>,
    // Os quatro lados do que a câmera vê, apontando para dentro.
    bordas: array<vec4<f32>, 4>,
    // Quanto a névoa brilha em cada bloco de luz, o máximo que a poeira brilha e a altura dos
    // olhos no mundo.
    ar: vec4<f32>,
    cor: vec4<f32>,
    // A luz que chega na sombra, no topo e no fundo dos blocos.
    sombra_em_cima: vec4<f32>,
    sombra_embaixo: vec4<f32>,
    horizonte: vec4<f32>,
    zenite: vec4<f32>,
    sombras: array<Sombra, MINUTOS>,
}

@group(1) @binding(0) var<uniform> sol: Sol;
@group(1) @binding(1) var mapas: texture_depth_2d_array;

fn achar_no_papel(dos_olhos: vec3<f32>, minuto: i32) -> vec2<f32> {
    let lado = sol.sombras[minuto].lado.xyz;
    let cima = sol.sombras[minuto].cima.xyz;
    return vec2(dot(dos_olhos, lado), dot(dos_olhos, cima));
}
