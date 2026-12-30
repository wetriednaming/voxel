// Desenha uma linha do contador: um retângulo escuro com as letras por cima. O desenho
// de cada letra já chega pronto, em bits, então não há textura nem memória para atualizar.

struct Dados {
    // Quatro letras em cada. O naga não aceita uma lista neste tipo de dado.
    letras_1: vec4<u32>,
    letras_2: vec4<u32>,
    letras_3: vec4<u32>,
    letras_4: vec4<u32>,
    // O tamanho da imagem, em pixels.
    tela: vec2<f32>,
    linha: u32,
    // Quantos pixels da tela cada pixel da letra ocupa.
    escala: u32,
}

var<immediate> dados: Dados;

const COLUNAS = 16u;
const MARGEM = 4u;

// Cada letra tem 5 × 6 pixels. O resto é o espaço em volta dela.
const LETRA = vec2<u32>(5u, 6u);
const LUGAR = vec2<u32>(6u, 9u);
const FOLGA = vec2<u32>(2u, 2u);

const LETRA_ACESA = vec4<f32>(1.0, 1.0, 1.0, 1.0);
const FUNDO = vec4<f32>(0.0, 0.0, 0.0, 0.8);

// Cada bit diz o lado de um dos seis cantos dos dois triângulos.
const LADOS_EM_X = 50u;
const LADOS_EM_Y = 44u;

fn achar_comeco() -> vec2<u32> {
    return vec2(MARGEM, MARGEM + dados.linha * LUGAR.y);
}

// Uma lista aqui dentro seria mais curta, mas o naga a grava de um jeito que o Vulkan
// não aceita.
fn achar_quarteto(qual: u32) -> vec4<u32> {
    switch qual {
        case 0u: { return dados.letras_1; }
        case 1u: { return dados.letras_2; }
        case 2u: { return dados.letras_3; }
        default: { return dados.letras_4; }
    }
}

@vertex
fn posicionar(@builtin(vertex_index) indice: u32) -> @builtin(position) vec4<f32> {
    let lado = vec2((LADOS_EM_X >> indice) & 1u, (LADOS_EM_Y >> indice) & 1u);
    let tamanho = vec2(COLUNAS * LUGAR.x + 2u * FOLGA.x - 1u, LUGAR.y);
    let pixel = (achar_comeco() + lado * tamanho) * dados.escala;
    return vec4(vec2<f32>(pixel) / dados.tela * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn pintar(@builtin(position) tela: vec4<f32>) -> @location(0) vec4<f32> {
    let lugar = vec2<u32>(tela.xy) / dados.escala - achar_comeco();
    if any(lugar < FOLGA) {
        return FUNDO;
    }
    let dentro = lugar - FOLGA;
    let coluna = dentro.x / LUGAR.x;
    let pixel = vec2(dentro.x % LUGAR.x, dentro.y);
    if coluna >= COLUNAS || any(pixel >= LETRA) {
        return FUNDO;
    }
    let letra = achar_quarteto(coluna / 4u)[coluna % 4u];
    let aceso = (letra >> (pixel.y * LETRA.x + pixel.x)) & 1u;
    return select(FUNDO, LETRA_ACESA, aceso == 1u);
}
