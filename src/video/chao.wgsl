// Um chão xadrez, com um quadrado por bloco, que some na cor do céu.

struct Dados {
    visao: mat4x4<f32>,
    ceu: vec4<f32>,
}

var<immediate> dados: Dados;

struct Ponto {
    @builtin(position) tela: vec4<f32>,
    @location(0) chao: vec2<f32>,
}

const ALCANCE = 160.0;
const COMECO_DA_NEBLINA = 24.0;
const CLARO = vec3<f32>(0.42, 0.45, 0.42);
const ESCURO = vec3<f32>(0.25, 0.28, 0.26);

@vertex
fn posicionar(@builtin(vertex_index) indice: u32) -> Ponto {
    // Cada bit do índice escolhe um lado: 0 e 1 em X, 0 e 2 em Z.
    let canto = vec2(f32(indice & 1u), f32(indice >> 1u)) * 2.0 - 1.0;
    let chao = canto * ALCANCE;
    return Ponto(dados.visao * vec4(chao.x, 0.0, chao.y, 1.0), chao);
}

// A média do xadrez dentro do pixel. Olhar só o centro dele faria o chão distante
// cintilar a cada giro da câmera.
fn misturar_xadrez(chao: vec2<f32>) -> f32 {
    let largura = max(fwidth(chao), vec2(0.0001));
    let antes = abs(fract((chao - 0.5 * largura) * 0.5) - 0.5);
    let depois = abs(fract((chao + 0.5 * largura) * 0.5) - 0.5);
    let faixas = 2.0 * (antes - depois) / largura;
    return 0.5 - 0.5 * faixas.x * faixas.y;
}

@fragment
fn pintar(ponto: Ponto) -> @location(0) vec4<f32> {
    let cor = mix(ESCURO, CLARO, misturar_xadrez(ponto.chao));
    let neblina = smoothstep(COMECO_DA_NEBLINA, ALCANCE, length(ponto.chao));
    return vec4(mix(cor, dados.ceu.rgb, neblina), 1.0);
}
