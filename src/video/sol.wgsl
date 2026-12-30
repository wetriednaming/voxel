// O que o desenho dos blocos e a conta do ar sabem do sol e dos mapas de sombra.
// `build.rs` põe este arquivo no fim de cada um dos dois, para um erro apontar a linha certa.

const MAPAS = 3;
// As caixas do corpo do jogador.
const CAIXAS = 12;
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

// Uma caixa do corpo, vista do sol.
struct Caixa {
    // Onde o centro cai no papel, e a altura dele na direção do sol.
    centro: vec4<f32>,
    // A sombra de uma caixa tem até seis lados, dois a dois iguais. Para onde cada par aponta e
    // a que distância do centro ele fica.
    lados: array<vec4<f32>, 3>,
}

// A mesma caixa no mundo, a partir dos olhos.
struct CaixaNoMundo {
    centro: vec4<f32>,
    // Do centro até o meio de três faces. O quarto número é um sobre o quadrado do tamanho.
    meios: array<vec4<f32>, 3>,
    cor_da_frente: vec4<f32>,
    cor_dos_lados: vec4<f32>,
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
    // Onde os olhos estão no desenho do vento, que se repete, e há quantos segundos ele sopra.
    vento: vec4<f32>,
    // Onde os olhos estão em `abrigo`, em blocos.
    no_abrigo: vec4<f32>,
    cor: vec4<f32>,
    // A luz que chega na sombra, no topo e no fundo dos blocos.
    sombra_em_cima: vec4<f32>,
    sombra_embaixo: vec4<f32>,
    horizonte: vec4<f32>,
    zenite: vec4<f32>,
    sombras: array<Sombra, MINUTOS>,
    // Onde o meio do corpo cai no papel, a caixa mais perto do sol e até onde o corpo faz sombra em
    // volta do meio. Sem corpo, é zero.
    volta_do_corpo: vec4<f32>,
    corpo: array<Caixa, CAIXAS>,
    caixas: array<CaixaNoMundo, CAIXAS>,
}

@group(1) @binding(0) var<uniform> sol: Sol;
@group(1) @binding(1) var mapas: texture_depth_2d_array;

fn achar_no_papel(dos_olhos: vec3<f32>, minuto: i32) -> vec2<f32> {
    let lado = sol.sombras[minuto].lado.xyz;
    let cima = sol.sombras[minuto].cima.xyz;
    return vec2(dot(dos_olhos, lado), dot(dos_olhos, cima));
}

// Quanto do sol o corpo do jogador tapa em um ponto do papel do sol de agora, de 0 a 1. O corpo
// anda a cada quadro, e por isso não entra nos mapas: a sombra dele sai de uma conta.
fn tapar_com_o_corpo(papel: vec2<f32>, altura: f32) -> f32 {
    let do_meio = papel - sol.volta_do_corpo.xy;
    let alcance = sol.volta_do_corpo.w;
    if altura >= sol.volta_do_corpo.z || dot(do_meio, do_meio) >= alcance * alcance {
        return 0.0;
    }
    var tapado = 0.0;
    for (var qual = 0; qual < CAIXAS; qual += 1) {
        let do_centro = papel - sol.corpo[qual].centro.xy;
        let desce = sol.corpo[qual].centro.z - altura;
        if desce > 0.0 {
            let sobra = max(
                abs(dot(do_centro, sol.corpo[qual].lados[0].xy)) - sol.corpo[qual].lados[0].z,
                max(
                    abs(dot(do_centro, sol.corpo[qual].lados[1].xy)) - sol.corpo[qual].lados[1].z,
                    abs(dot(do_centro, sol.corpo[qual].lados[2].xy)) - sol.corpo[qual].lados[2].z,
                ),
            );
            // Quanto mais longe a sombra cai, mais macia é a borda.
            let borda = 0.02 + 0.012 * desce;
            // Na emenda de duas caixas, cada uma tapa metade. Somar fecha a linha entre elas.
            tapado += 1.0 - smoothstep(-borda, borda, sobra);
        }
    }
    return min(tapado, 1.0);
}
