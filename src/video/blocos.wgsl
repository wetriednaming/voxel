// Desenha as faces dos blocos. Cada face é um retângulo de dois triângulos.
// Tudo é medido a partir dos olhos, para não perder precisão longe do zero.

struct Dados {
    visao: mat4x4<f32>,
    ceu: vec4<f32>,
    // O bloco onde os olhos estão. O quarto número é a primeira textura do estilo.
    bloco: vec4<i32>,
    // Onde os olhos estão dentro desse bloco.
    sobra: vec4<f32>,
}

var<immediate> dados: Dados;

@group(0) @binding(0) var texturas: texture_2d_array<f32>;
@group(0) @binding(1) var leitor: sampler;

struct Face {
    @builtin(vertex_index) indice: u32,
    @location(0) canto: vec3<i32>,
    @location(1) tamanho: vec2<i32>,
    // A direção e a textura.
    @location(2) tipo: vec2<u32>,
}

struct Ponto {
    @builtin(position) tela: vec4<f32>,
    @location(0) dos_olhos: vec3<f32>,
    // O lugar na textura, que se repete a cada bloco.
    @location(1) lugar: vec2<f32>,
    @location(2) @interpolate(flat) textura: i32,
    @location(3) @interpolate(flat) luz: f32,
}

// Nada é desenhado mais longe que isto, em blocos. É onde a neblina esconde tudo.
const ALCANCE = 160;
const COMECO_DA_NEBLINA = 24.0;

// Quantos pixels a textura tem de lado.
const LADO = 16.0;

// Cada bit diz o lado de um dos seis cantos dos dois triângulos da face.
const LADOS_EM_U = 50u;
const LADOS_EM_V = 44u;

@vertex
fn posicionar(face: Face) -> Ponto {
    let eixo = face.tipo.x / 2u;
    var canto = face.canto;
    canto[(eixo + 1u) % 3u] += i32((LADOS_EM_U >> face.indice) & 1u) * face.tamanho.x;
    canto[(eixo + 2u) % 3u] += i32((LADOS_EM_V >> face.indice) & 1u) * face.tamanho.y;

    // O chão de fora vai muito além do que se vê. Cortar em blocos inteiros mantém a
    // textura no lugar e a precisão perto dos olhos.
    var blocos = canto - dados.bloco.xyz;
    blocos.x = clamp(blocos.x, -ALCANCE, ALCANCE);
    blocos.z = clamp(blocos.z, -ALCANCE, ALCANCE);
    let dos_olhos = vec3<f32>(blocos) - dados.sobra.xyz;

    // Nas faces de lado, o alto da textura fica para cima.
    var lugar = vec2<f32>(blocos.xz);
    if eixo == 0u {
        lugar = vec2<f32>(vec2(blocos.z, -blocos.y));
    } else if eixo == 2u {
        lugar = vec2<f32>(vec2(blocos.x, -blocos.y));
    }

    // Sem luz de verdade ainda, cada direção tem um tom, para as quinas aparecerem.
    var luz = 0.62;
    if face.tipo.x == 3u {
        luz = 1.0;
    } else if face.tipo.x == 2u {
        luz = 0.45;
    } else if eixo == 0u {
        luz = 0.8;
    }
    let textura = dados.bloco.w + i32(face.tipo.y);
    return Ponto(dados.visao * vec4(dos_olhos, 1.0), dos_olhos, lugar, textura, luz);
}

// De perto, cada pixel da textura tem uma cor só, e a mistura com o vizinho ocupa
// apenas um pixel da tela. Sem ela, a borda serrilharia. Com ela na textura inteira,
// tudo borraria.
fn ler_textura(lugar: vec2<f32>, textura: i32) -> vec3<f32> {
    let de_lado = dpdx(lugar);
    let de_cima = dpdy(lugar);
    let pixel = lugar * LADO;
    let largura = clamp((abs(de_lado) + abs(de_cima)) * LADO, vec2(0.0001), vec2(1.0));
    let borda = floor(pixel + 0.5);
    let nitido = borda + clamp((pixel - borda) / largura, vec2(-0.5), vec2(0.5));
    return textureSampleGrad(texturas, leitor, nitido / LADO, textura, de_lado, de_cima).rgb;
}

@fragment
fn pintar(ponto: Ponto) -> @location(0) vec4<f32> {
    let cor = ler_textura(ponto.lugar, ponto.textura) * ponto.luz;
    let distancia = length(ponto.dos_olhos.xz);
    let neblina = smoothstep(COMECO_DA_NEBLINA, f32(ALCANCE), distancia);
    return vec4(mix(cor, dados.ceu.rgb, neblina), 1.0);
}
