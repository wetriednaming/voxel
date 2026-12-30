// O mesmo desenho de `blocos.wgsl`, com as partes da luz que a medição liga e desliga.
// `build.rs` troca as chaves abaixo e faz um shader para cada combinação.

const TEM_QUINAS = false;
const TEM_SOMBRA = false;
const SOMBRA_EM_PIXELS = false;
const TEM_COR = false;

struct Dados {
    visao: mat4x4<f32>,
    ceu: vec4<f32>,
    // O bloco onde os olhos estão. O quarto número é o mapa de sombra em desenho.
    bloco: vec4<i32>,
    // Onde os olhos estão dentro desse bloco.
    sobra: vec4<f32>,
}

const MAPAS = 3;

struct Sol {
    // Leva um ponto da tela de volta para uma direção no mundo.
    volta: mat4x4<f32>,
    // Para onde fica o sol, e os dois eixos do papel em que ele desenha as sombras.
    direcao: vec4<f32>,
    lado: vec4<f32>,
    cima: vec4<f32>,
    // De cada mapa: o desvio do centro, um sobre o raio e o tamanho do pixel, em blocos.
    mapas: array<vec4<f32>, MAPAS>,
}

var<immediate> dados: Dados;

@group(0) @binding(0) var texturas: texture_2d_array<f32>;
@group(0) @binding(1) var leitor: sampler;
@group(1) @binding(0) var<uniform> sol: Sol;
@group(1) @binding(1) var mapas: texture_depth_2d_array;
@group(1) @binding(2) var comparador: sampler_comparison;

struct Face {
    @builtin(vertex_index) indice: u32,
    @location(0) canto: vec3<i32>,
    @location(1) tamanho: vec2<i32>,
    // A direção, a textura e a luz dos quatro cantos.
    @location(2) tipo: vec3<u32>,
}

struct Ponto {
    @builtin(position) tela: vec4<f32>,
    @location(0) dos_olhos: vec3<f32>,
    @location(1) lugar: vec2<f32>,
    @location(2) @interpolate(flat) textura: i32,
    @location(3) @interpolate(flat) direcao: u32,
    @location(4) @interpolate(flat) quinas: vec4<f32>,
    // Onde o ponto está dentro da face, de 0 a 1.
    @location(5) na_face: vec2<f32>,
}

const ALCANCE = 160;
const COMECO_DA_NEBLINA = 24.0;
const LADO = 16.0;
const LADOS_EM_U = 50u;
const LADOS_EM_V = 44u;

// Do lugar mais perto do sol ao mais longe, em blocos.
const FUNDO_DO_MAPA = 512.0;
// Quanto da luz sobra na sombra quando a cor está desligada.
const LUZ_NA_SOMBRA = 0.5;

const COR_DO_SOL = vec3(1.30, 1.06, 0.74);
const COR_DA_SOMBRA_EM_CIMA = vec3(0.33, 0.40, 0.52);
const COR_DA_SOMBRA_EMBAIXO = vec3(0.21, 0.20, 0.18);
const CEU_NO_HORIZONTE = vec3(0.56, 0.68, 0.78);
const CEU_NO_ALTO = vec3(0.10, 0.27, 0.60);

fn achar_bits(indice: u32) -> vec2<u32> {
    return vec2((LADOS_EM_U >> indice) & 1u, (LADOS_EM_V >> indice) & 1u);
}

fn achar_blocos(face: Face) -> vec3<i32> {
    let eixo = face.tipo.x / 2u;
    let bits = vec2<i32>(achar_bits(face.indice));
    var canto = face.canto;
    canto[(eixo + 1u) % 3u] += bits.x * face.tamanho.x;
    canto[(eixo + 2u) % 3u] += bits.y * face.tamanho.y;
    var blocos = canto - dados.bloco.xyz;
    blocos.x = clamp(blocos.x, -ALCANCE, ALCANCE);
    blocos.z = clamp(blocos.z, -ALCANCE, ALCANCE);
    return blocos;
}

@vertex
fn posicionar(face: Face) -> Ponto {
    let eixo = face.tipo.x / 2u;
    let blocos = achar_blocos(face);
    let dos_olhos = vec3<f32>(blocos) - dados.sobra.xyz;
    var lugar = vec2<f32>(blocos.xz);
    if eixo == 0u {
        lugar = vec2<f32>(vec2(blocos.z, -blocos.y));
    } else if eixo == 2u {
        lugar = vec2<f32>(vec2(blocos.x, -blocos.y));
    }
    let abertos = (vec4(face.tipo.z) >> vec4(0u, 2u, 4u, 6u)) & vec4(3u);
    return Ponto(
        dados.visao * vec4(dos_olhos, 1.0),
        dos_olhos,
        lugar,
        i32(face.tipo.y),
        face.tipo.x,
        vec4<f32>(abertos) / 3.0,
        vec2<f32>(achar_bits(face.indice)),
    );
}

// Onde um ponto cai no papel do sol, de -1 a 1, e a distância dele até o sol, de 0 a 1.
fn achar_no_mapa(dos_olhos: vec3<f32>, mapa: i32) -> vec3<f32> {
    let medidas = sol.mapas[mapa];
    let papel = vec2(dot(dos_olhos, sol.lado.xyz), dot(dos_olhos, sol.cima.xyz)) + medidas.xy;
    return vec3(papel * medidas.z, 0.5 - dot(dos_olhos, sol.direcao.xyz) / FUNDO_DO_MAPA);
}

@vertex
fn posicionar_sombra(face: Face) -> @builtin(position) vec4<f32> {
    let dos_olhos = vec3<f32>(achar_blocos(face)) - dados.sobra.xyz;
    return vec4(achar_no_mapa(dos_olhos, dados.bloco.w), 1.0);
}

fn ler_textura(lugar: vec2<f32>, textura: i32) -> vec3<f32> {
    let de_lado = dpdx(lugar);
    let de_cima = dpdy(lugar);
    let pixel = lugar * LADO;
    let largura = clamp((abs(de_lado) + abs(de_cima)) * LADO, vec2(0.0001), vec2(1.0));
    let borda = floor(pixel + 0.5);
    let nitido = borda + clamp((pixel - borda) / largura, vec2(-0.5), vec2(0.5));
    return textureSampleGrad(texturas, leitor, nitido / LADO, textura, de_lado, de_cima).rgb;
}

fn achar_normal(direcao: u32) -> vec3<f32> {
    var normal = vec3(0.0);
    normal[direcao / 2u] = f32(direcao % 2u) * 2.0 - 1.0;
    return normal;
}

// Leva o ponto para o meio do pixel da textura em que ele está. A sombra passa a mudar
// de pixel em pixel, junto com o desenho do bloco.
fn prender_no_pixel(dos_olhos: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    let no_bloco = dos_olhos + dados.sobra.xyz;
    let preso = (floor(no_bloco * LADO) + 0.5) / LADO;
    return mix(preso, no_bloco, abs(normal)) - dados.sobra.xyz;
}

// Quanto do sol chega ao ponto, de 0 a 1.
fn medir_sol(dos_olhos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if dot(normal, sol.direcao.xyz) <= 0.0 {
        return 0.0;
    }
    for (var mapa = 0; mapa < MAPAS; mapa += 1) {
        let borda = abs(achar_no_mapa(dos_olhos, mapa).xy);
        if max(borda.x, borda.y) > 0.99 {
            continue;
        }
        var ponto = dos_olhos;
        // No mapa de longe, o pixel do bloco é menor que o do mapa e não aparece.
        if SOMBRA_EM_PIXELS && mapa < MAPAS - 1 {
            ponto = prender_no_pixel(ponto, normal);
        }
        // Sair um pouco da face impede que ela faça sombra nela mesma.
        let lugar = achar_no_mapa(ponto + normal * sol.mapas[mapa].w * 2.5, mapa);
        let centro = lugar.xy * 0.5 + 0.5;
        let pixel = 1.0 / vec2<f32>(textureDimensions(mapas));
        var soma = 0.0;
        for (var y = -1; y <= 1; y += 1) {
            for (var x = -1; x <= 1; x += 1) {
                let vizinho = centro + vec2(f32(x), f32(y)) * pixel;
                soma += textureSampleCompareLevel(mapas, comparador, vizinho, mapa, lugar.z);
            }
        }
        return soma / 9.0;
    }
    return 1.0;
}

fn medir_quina(quinas: vec4<f32>, na_face: vec2<f32>) -> f32 {
    let de_u = mix(quinas.xz, quinas.yw, na_face.x);
    return mix(0.42, 1.0, mix(de_u.x, de_u.y, na_face.y));
}

fn calcular_ceu(direcao: vec3<f32>) -> vec3<f32> {
    let altura = 1.0 - exp(-3.5 * max(direcao.y, 0.0));
    let perto = max(dot(direcao, sol.direcao.xyz), 0.0);
    return mix(CEU_NO_HORIZONTE, CEU_NO_ALTO, altura) + COR_DO_SOL * 0.16 * pow(perto, 6.0);
}

@fragment
fn pintar(ponto: Ponto) -> @location(0) vec4<f32> {
    let normal = achar_normal(ponto.direcao);
    var quina = 1.0;
    if TEM_QUINAS {
        quina = medir_quina(ponto.quinas, ponto.na_face);
    }
    var do_sol = 1.0;
    if TEM_SOMBRA {
        do_sol = medir_sol(ponto.dos_olhos, normal);
    }

    var luz: vec3<f32>;
    if TEM_COR {
        let de_frente = max(dot(normal, sol.direcao.xyz), 0.0);
        let do_ceu = mix(COR_DA_SOMBRA_EMBAIXO, COR_DA_SOMBRA_EM_CIMA, normal.y * 0.5 + 0.5);
        // A quina tira a luz do céu inteira, e só metade da do sol, que vem de um lado só.
        luz = do_ceu * quina + COR_DO_SOL * de_frente * do_sol * mix(1.0, quina, 0.5);
    } else {
        var tom = 0.62;
        if ponto.direcao == 3u {
            tom = 1.0;
        } else if ponto.direcao == 2u {
            tom = 0.45;
        } else if ponto.direcao < 2u {
            tom = 0.8;
        }
        luz = vec3(tom * quina * mix(LUZ_NA_SOMBRA, 1.0, do_sol));
    }

    var ceu = dados.ceu.rgb;
    if TEM_COR {
        ceu = calcular_ceu(normalize(ponto.dos_olhos));
    }
    let cor = ler_textura(ponto.lugar, ponto.textura) * luz;
    let neblina = smoothstep(COMECO_DA_NEBLINA, f32(ALCANCE), length(ponto.dos_olhos.xz));
    return vec4(mix(cor, ceu, neblina), 1.0);
}

struct PontoDoCeu {
    @builtin(position) tela: vec4<f32>,
    @location(0) direcao: vec3<f32>,
}

// Um triângulo que cobre a tela, na distância zero, que é o infinito.
@vertex
fn posicionar_ceu(@builtin(vertex_index) indice: u32) -> PontoDoCeu {
    let canto = vec2(f32(indice & 1u), f32(indice >> 1u)) * 4.0 - 1.0;
    // Qualquer distância serve, porque só a direção importa.
    let longe = sol.volta * vec4(canto, 0.5, 1.0);
    return PontoDoCeu(vec4(canto, 0.0, 1.0), longe.xyz / longe.w);
}

@fragment
fn pintar_ceu(ponto: PontoDoCeu) -> @location(0) vec4<f32> {
    let direcao = normalize(ponto.direcao);
    let disco = smoothstep(0.9990, 0.9994, dot(direcao, sol.direcao.xyz));
    return vec4(calcular_ceu(direcao) + COR_DO_SOL * disco, 1.0);
}
