// Caixas de blocos em xadrez, com um quadrado por bloco. As cores são provisórias.
// Tudo chega medido a partir dos olhos, para não perder precisão longe do zero.

struct Dados {
    visao: mat4x4<f32>,
    ceu: vec4<f32>,
    // Onde os olhos estão no xadrez, que se repete a cada dois blocos.
    olhos: vec4<f32>,
    // O canto menor da caixa. O quarto número é 0 no chão e 1 nos blocos.
    canto: vec4<f32>,
    tamanho: vec4<f32>,
}

var<immediate> dados: Dados;

struct Ponto {
    @builtin(position) tela: vec4<f32>,
    @location(0) dos_olhos: vec3<f32>,
    @location(1) @interpolate(flat) eixo: u32,
    @location(2) @interpolate(flat) luz: f32,
    // 0 ou 1: em qual cor o xadrez da face começa.
    @location(3) @interpolate(flat) comeco: f32,
}

const FIM_DA_NEBLINA = 160.0;
const COMECO_DA_NEBLINA = 24.0;
const CHAO_CLARO = vec3<f32>(0.42, 0.45, 0.42);
const CHAO_ESCURO = vec3<f32>(0.25, 0.28, 0.26);
const BLOCO_CLARO = vec3<f32>(0.62, 0.36, 0.26);
const BLOCO_ESCURO = vec3<f32>(0.46, 0.24, 0.17);

// Cada bit diz o lado de um dos seis cantos dos dois triângulos da face.
const LADOS_EM_U = 50u;
const LADOS_EM_V = 44u;

@vertex
fn posicionar(@builtin(vertex_index) indice: u32) -> Ponto {
    let face = indice / 6u;
    let canto = indice % 6u;
    let eixo = face / 2u;
    let lado = f32(face % 2u);
    var parte: vec3<f32>;
    parte[eixo] = lado;
    parte[(eixo + 1u) % 3u] = f32((LADOS_EM_U >> canto) & 1u);
    parte[(eixo + 2u) % 3u] = f32((LADOS_EM_V >> canto) & 1u);
    let dos_olhos = dados.canto.xyz + parte * dados.tamanho.xyz;

    // A face fica entre dois blocos. Meio bloco para dentro cai no bloco dela.
    let camada = floor(dos_olhos[eixo] + dados.olhos[eixo] + 0.5 - lado);
    let comeco = camada - 2.0 * floor(camada * 0.5);

    // Sem luz de verdade ainda, cada direção tem um tom, para as quinas aparecerem.
    var luz = 0.62;
    if eixo == 1u {
        luz = mix(0.45, 1.0, lado);
    } else if eixo == 0u {
        luz = 0.8;
    }
    return Ponto(dados.visao * vec4(dos_olhos, 1.0), dos_olhos, eixo, luz, comeco);
}

// A média do xadrez dentro do pixel. Olhar só o centro dele faria o chão distante
// cintilar a cada giro da câmera.
fn misturar_xadrez(face: vec2<f32>, largura: vec2<f32>) -> f32 {
    let antes = abs(fract((face - 0.5 * largura) * 0.5) - 0.5);
    let depois = abs(fract((face + 0.5 * largura) * 0.5) - 0.5);
    let faixas = 2.0 * (antes - depois) / largura;
    return 0.5 - 0.5 * faixas.x * faixas.y;
}

@fragment
fn pintar(ponto: Ponto) -> @location(0) vec4<f32> {
    let lugar = ponto.dos_olhos + dados.olhos.xyz;
    let largura = max(fwidth(lugar), vec3(0.0001));
    var xadrez: f32;
    if ponto.eixo == 0u {
        xadrez = misturar_xadrez(lugar.yz, largura.yz);
    } else if ponto.eixo == 1u {
        xadrez = misturar_xadrez(lugar.xz, largura.xz);
    } else {
        xadrez = misturar_xadrez(lugar.xy, largura.xy);
    }
    xadrez = abs(xadrez - ponto.comeco);

    let chao = mix(CHAO_ESCURO, CHAO_CLARO, xadrez);
    let bloco = mix(BLOCO_ESCURO, BLOCO_CLARO, xadrez);
    let cor = mix(chao, bloco, dados.canto.w) * ponto.luz;
    let distancia = length(ponto.dos_olhos.xz);
    let neblina = smoothstep(COMECO_DA_NEBLINA, FIM_DA_NEBLINA, distancia);
    return vec4(mix(cor, dados.ceu.rgb, neblina), 1.0);
}
