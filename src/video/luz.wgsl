// Desenha os blocos e o céu, com as partes da luz que ligam e desligam.
// `build.rs` troca as chaves abaixo e faz um shader para cada combinação.

const TEM_QUINAS = false;
const TEM_SOMBRA = false;
const TEM_COR = false;
const TEM_FACHOS = false;

struct Dados {
    visao: mat4x4<f32>,
    ceu: vec4<f32>,
    // O bloco onde os olhos estão. O quarto número é a camada de sombra em desenho.
    bloco: vec4<i32>,
    // Onde os olhos estão dentro desse bloco.
    sobra: vec4<f32>,
}

var<immediate> dados: Dados;

@group(0) @binding(0) var texturas: texture_2d_array<f32>;
@group(0) @binding(1) var leitor: sampler;
@group(1) @binding(2) var comparador: sampler_comparison;
@group(1) @binding(3) var ar: texture_3d<f32>;
@group(1) @binding(4) var leitor_do_ar: sampler;

struct Face {
    @builtin(vertex_index) indice: u32,
    @location(0) canto: vec3<i32>,
    @location(1) tamanho: vec2<i32>,
    @location(2) direcao_e_quinas: vec2<u32>,
    @location(3) textura: u32,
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

const LADO = 16.0;
const LADOS_EM_U = 50u;
const LADOS_EM_V = 44u;

// Quanto da luz sobra na sombra quando a cor está desligada.
const LUZ_NA_SOMBRA = 0.5;
// Abaixo deste ângulo com a face, em seno, a luz sem cor some aos poucos.
const LUZ_RASANTE = 0.12;

// A ordem dos cantos se inverte nas faces que olham contra o eixo. Assim, de frente, toda
// face gira para o mesmo lado, e a placa pula as que estão de costas.
fn achar_bits(face: Face) -> vec2<u32> {
    let bits = vec2((LADOS_EM_U >> face.indice) & 1u, (LADOS_EM_V >> face.indice) & 1u);
    return select(bits.yx, bits, face.direcao_e_quinas.x % 2u == 1u);
}

fn achar_blocos(face: Face) -> vec3<i32> {
    let eixo = face.direcao_e_quinas.x / 2u;
    let bits = vec2<i32>(achar_bits(face));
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
    let eixo = face.direcao_e_quinas.x / 2u;
    let blocos = achar_blocos(face);
    let dos_olhos = vec3<f32>(blocos) - dados.sobra.xyz;
    var lugar = vec2<f32>(blocos.xz);
    if eixo == 0u {
        lugar = vec2<f32>(vec2(blocos.z, -blocos.y));
    } else if eixo == 2u {
        lugar = vec2<f32>(vec2(blocos.x, -blocos.y));
    }
    let abertos = (vec4(face.direcao_e_quinas.y) >> vec4(0u, 2u, 4u, 6u)) & vec4(3u);
    return Ponto(
        dados.visao * vec4(dos_olhos, 1.0),
        dos_olhos,
        lugar,
        i32(face.textura),
        face.direcao_e_quinas.x,
        vec4<f32>(abertos) / 3.0,
        vec2<f32>(achar_bits(face)),
    );
}

// Onde um ponto cai no mapa, de -1 a 1, e a distância dele até o sol, de 0 a 1.
fn achar_no_mapa(dos_olhos: vec3<f32>, minuto: i32, mapa: i32) -> vec3<f32> {
    let medidas = sol.sombras[minuto].mapas[mapa];
    let fundo = dot(dos_olhos, sol.sombras[minuto].direcao.xyz) + medidas.w;
    let papel = achar_no_papel(dos_olhos, minuto) + medidas.xy;
    return vec3(papel * medidas.z, 0.5 - fundo / FUNDO_DO_MAPA);
}

@vertex
fn posicionar_sombra(face: Face) -> @builtin(position) vec4<f32> {
    let dos_olhos = vec3<f32>(achar_blocos(face)) - dados.sobra.xyz;
    let camada = dados.bloco.w;
    return vec4(achar_no_mapa(dos_olhos, camada / MAPAS, camada % MAPAS), 1.0);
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

// A média de nove leituras vizinhas, que deixa a borda lisa. A placa já mistura quatro pixels
// em cada leitura, e quatro leituras bem colocadas dão a mesma média.
fn ler_borda(centro: vec2<f32>, camada: i32, fundo: f32) -> f32 {
    let lado = vec2<f32>(textureDimensions(mapas));
    let pixel = centro * lado - 0.5;
    let parte = fract(pixel);
    let peso_antes = 2.0 - parte;
    let peso_depois = 1.0 + parte;
    let antes = (floor(pixel) - 0.5 + 1.0 / peso_antes) / lado;
    let depois = (floor(pixel) + 1.5 + parte / peso_depois) / lado;
    let a = textureSampleCompareLevel(mapas, comparador, antes, camada, fundo);
    let b = textureSampleCompareLevel(mapas, comparador, vec2(depois.x, antes.y), camada, fundo);
    let c = textureSampleCompareLevel(mapas, comparador, vec2(antes.x, depois.y), camada, fundo);
    let d = textureSampleCompareLevel(mapas, comparador, depois, camada, fundo);
    let em_cima = a * peso_antes.x + b * peso_depois.x;
    let embaixo = c * peso_antes.x + d * peso_depois.x;
    return (em_cima * peso_antes.y + embaixo * peso_depois.y) / 9.0;
}

// Que parte do alcance de um mapa fica para trás quando a sombra dele começa a se afastar da face
// como a do seguinte, quando os dois começam a se misturar e quando só sobra o seguinte. Trocar de
// uma vez deixaria um remendo no chão, porque um mapa é bem mais nítido que o outro.
const COMECO_DO_AFASTAMENTO = 0.3;
const COMECO_DA_TROCA = 0.75;
const FIM_DA_TROCA = 0.91;

fn ler_sombra(dos_olhos: vec3<f32>, minuto: i32, mapa: i32) -> f32 {
    let lugar = achar_no_mapa(dos_olhos, minuto, mapa);
    return ler_borda(lugar.xy * 0.5 + 0.5, minuto * MAPAS + mapa, lugar.z);
}

// Quanto do sol chega ao ponto na sombra de um minuto, de 0 a 1.
fn medir_minuto(dos_olhos: vec3<f32>, normal: vec3<f32>, minuto: i32) -> f32 {
    let papel = abs(achar_no_papel(dos_olhos, minuto));
    let longe = max(papel.x, papel.y);
    // A troca de mapa segue os olhos, e não o centro do mapa, que anda aos pulos.
    var mapa = 0;
    while mapa < MAPAS - 1 && longe * sol.sombras[minuto].mapas[mapa].z >= FIM_DA_TROCA {
        mapa += 1;
    }
    let um_sobre_o_raio = sol.sombras[minuto].mapas[mapa].z;
    let parte = longe * um_sobre_o_raio;
    if parte > ALCANCE_DO_MAPA {
        return 1.0;
    }
    // O último mapa não tem para quem passar a vez.
    let seguinte = min(mapa + 1, MAPAS - 1);
    let dois_pixels = 2.0 / f32(textureDimensions(mapas).x);
    let largura = mix(
        dois_pixels / um_sobre_o_raio,
        dois_pixels / sol.sombras[minuto].mapas[seguinte].z,
        smoothstep(COMECO_DO_AFASTAMENTO, COMECO_DA_TROCA, parte),
    );
    // Sair um pouco da face impede que ela faça sombra nela mesma. Quanto mais inclinada a face
    // fica para o sol, mais longe é preciso ir, e ir além disso tiraria a sombra do lugar. Ir um
    // pouco para o sol impede que ela faça sombra no canto com a face vizinha.
    let inclinada = abs(achar_no_papel(normal, minuto));
    let sair = normal * (inclinada.x + inclinada.y + 0.25) + sol.sombras[minuto].direcao.xyz;
    let lugar = dos_olhos + sair * largura;
    let luz = ler_sombra(lugar, minuto, mapa);
    if parte <= COMECO_DA_TROCA || seguinte == mapa {
        return luz;
    }
    let troca = smoothstep(COMECO_DA_TROCA, FIM_DA_TROCA, parte);
    return mix(luz, ler_sombra(lugar, minuto, seguinte), troca);
}

// Quanto do sol chega ao ponto, de 0 a 1.
fn medir_sol(dos_olhos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if dot(normal, sol.direcao.xyz) <= 0.0 {
        return 0.0;
    }
    var soma = 0.0;
    for (var minuto = 0; minuto < MINUTOS; minuto += 1) {
        let peso = sol.sombras[minuto].direcao.w;
        if peso > 0.0 {
            soma += peso * medir_minuto(dos_olhos, normal, minuto);
        }
    }
    if sol.ar.w > 0.0 {
        let papel = vec2(dot(dos_olhos, sol.lado.xyz), dot(dos_olhos, sol.cima.xyz));
        soma *= 1.0 - tapar_com_o_corpo(papel, dot(dos_olhos, sol.direcao.xyz));
    }
    return soma;
}

// O mesmo, para quando a cor está desligada. A cor já enfraquece o sol de lado e perto do
// horizonte. Sem ela, uma parede inteira mudaria de tom no instante em que a luz troca de lado.
fn medir_sol_sem_cor(dos_olhos: vec3<f32>, normal: vec3<f32>) -> f32 {
    let de_frente = smoothstep(0.0, LUZ_RASANTE, dot(normal, sol.direcao.xyz));
    // Com o sol e a lua apagados, não há sombra.
    return mix(1.0, medir_sol(dos_olhos, normal) * de_frente, sol.direcao.w);
}

fn medir_quina(quinas: vec4<f32>, na_face: vec2<f32>) -> f32 {
    let de_u = mix(quinas.xz, quinas.yw, na_face.x);
    return mix(0.42, 1.0, mix(de_u.x, de_u.y, na_face.y));
}

fn calcular_ceu(direcao: vec3<f32>) -> vec3<f32> {
    let altura = 1.0 - exp(-3.5 * max(direcao.y, 0.0));
    let perto = max(dot(direcao, sol.direcao.xyz), 0.0);
    return mix(sol.horizonte.rgb, sol.zenite.rgb, altura) + sol.cor.rgb * 0.16 * pow(perto, 6.0);
}

// Em que ponto da volta em torno do sol uma direção cai, de 0 a 1. Em vez do ângulo, conta o
// caminho em um losango, que sai sem seno nem arco.
fn achar_na_volta(x: f32, y: f32) -> f32 {
    let parte = y / max(abs(x) + abs(y), 1e-6);
    return (select(2.0 - parte, parte, x >= 0.0) + 1.0) * 0.25;
}

// O brilho do ar entre os olhos e um ponto. `ar.wgsl` já fez a conta, em direções contadas em
// volta do sol.
fn calcular_fachos(direcao: vec3<f32>, longe: f32) -> vec3<f32> {
    let volta = achar_na_volta(dot(direcao, sol.lado.xyz), dot(direcao, sol.cima.xyz));
    let metade = sqrt(max(0.5 - 0.5 * dot(direcao, sol.direcao.xyz), 0.0));
    let fatia = sqrt(min(longe / f32(ALCANCE), 1.0));
    // A primeira e a última medida ficam no meio do primeiro e do último lugar.
    let lados = vec2<f32>(textureDimensions(ar).yz);
    let lugar = (vec2(metade, fatia) * (lados - 1.0) + 0.5) / lados;
    let brilho = textureSampleLevel(ar, leitor_do_ar, vec3(volta, lugar), 0.0).r;
    return sol.cor.rgb * brilho;
}

// A luz passa do branco da tela onde o sol bate forte. Até `JOELHO`, a cor fica como está, e
// por isso a noite não escurece. Acima dele, o brilho se aproxima do branco sem chegar, com
// os três tons juntos: cortar cada um no limite mudaria a cor.
const JOELHO = 0.6;

fn acomodar_brilho(cor: vec3<f32>) -> vec3<f32> {
    let pico = max(cor.r, max(cor.g, cor.b));
    if pico <= JOELHO {
        return cor;
    }
    let folga = 1.0 - JOELHO;
    let brilho = 1.0 - folga * folga / (pico - JOELHO + folga);
    // O que brilha demais, como o sol, perde a cor aos poucos.
    let branco = 1.0 - exp(-0.3 * (pico - brilho));
    return mix(cor * brilho / pico, vec3(brilho), branco);
}

@fragment
fn pintar(ponto: Ponto) -> @location(0) vec4<f32> {
    let normal = achar_normal(ponto.direcao);
    var quina = 1.0;
    if TEM_QUINAS {
        quina = medir_quina(ponto.quinas, ponto.na_face);
    }
    var do_sol = 1.0;
    if TEM_SOMBRA && TEM_COR {
        do_sol = medir_sol(ponto.dos_olhos, normal);
    } else if TEM_SOMBRA {
        do_sol = medir_sol_sem_cor(ponto.dos_olhos, normal);
    }

    var luz: vec3<f32>;
    if TEM_COR {
        let de_frente = max(dot(normal, sol.direcao.xyz), 0.0);
        let do_ceu = mix(sol.sombra_embaixo.rgb, sol.sombra_em_cima.rgb, normal.y * 0.5 + 0.5);
        // A quina tira a luz do céu inteira, e só metade da do sol, que vem de um lado só.
        luz = do_ceu * quina + sol.cor.rgb * de_frente * do_sol * mix(1.0, quina, 0.5);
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
    var pintura = mix(cor, ceu, neblina);
    if TEM_FACHOS && TEM_SOMBRA && TEM_COR {
        let longe = length(ponto.dos_olhos);
        pintura += calcular_fachos(ponto.dos_olhos / longe, longe);
    }
    if TEM_COR {
        return vec4(acomodar_brilho(pintura), 1.0);
    }
    return vec4(pintura, 1.0);
}

// O sol brilha muito mais do que a luz que ele deixa no chão.
const BRILHO_DO_DISCO = 6.0;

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
    var cor = calcular_ceu(direcao) + sol.cor.rgb * BRILHO_DO_DISCO * disco;
    if TEM_FACHOS {
        cor += calcular_fachos(direcao, f32(ALCANCE));
    }
    return vec4(acomodar_brilho(cor), 1.0);
}
