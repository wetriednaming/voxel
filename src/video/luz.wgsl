// Desenha os blocos e o céu, com as partes da luz que ligam e desligam.
// `build.rs` troca as chaves abaixo e faz um shader para cada combinação.

const TEM_QUINAS = false;
const TEM_SOMBRA = false;
const TEM_COR = false;

struct Dados {
    visao: mat4x4<f32>,
    ceu: vec4<f32>,
    // O bloco onde os olhos estão. O quarto número é a camada de sombra em desenho.
    bloco: vec4<i32>,
    // Onde os olhos estão dentro desse bloco.
    sobra: vec4<f32>,
}

const MAPAS = 3;
const MINUTOS = 2;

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
    cor: vec4<f32>,
    // A luz que chega na sombra, no topo e no fundo dos blocos.
    sombra_em_cima: vec4<f32>,
    sombra_embaixo: vec4<f32>,
    horizonte: vec4<f32>,
    zenite: vec4<f32>,
    sombras: array<Sombra, MINUTOS>,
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

const ALCANCE = 160;
const COMECO_DA_NEBLINA = 24.0;
const LADO = 16.0;
const LADOS_EM_U = 50u;
const LADOS_EM_V = 44u;

// Do lugar mais perto do sol ao mais longe, em blocos.
const FUNDO_DO_MAPA = 512.0;
// Até que parte do mapa a sombra vale. O resto é o que ele pode estar fora do lugar, que é
// metade de `PULO`, em `sombras.rs`, e a borda que os vizinhos leem.
const ALCANCE_DO_MAPA = 0.96;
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

fn achar_no_papel(dos_olhos: vec3<f32>, minuto: i32) -> vec2<f32> {
    let lado = sol.sombras[minuto].lado.xyz;
    let cima = sol.sombras[minuto].cima.xyz;
    return vec2(dot(dos_olhos, lado), dot(dos_olhos, cima));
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

// Quanto do sol chega ao ponto na sombra de um minuto, de 0 a 1.
fn medir_minuto(dos_olhos: vec3<f32>, normal: vec3<f32>, minuto: i32) -> f32 {
    let papel = abs(achar_no_papel(dos_olhos, minuto));
    let longe = max(papel.x, papel.y);
    let pixel = 1.0 / vec2<f32>(textureDimensions(mapas));
    for (var mapa = 0; mapa < MAPAS; mapa += 1) {
        let um_sobre_o_raio = sol.sombras[minuto].mapas[mapa].z;
        // A troca de mapa segue os olhos, e não o centro do mapa, que anda aos pulos.
        if longe * um_sobre_o_raio <= ALCANCE_DO_MAPA {
            // Sair um pouco da face impede que ela faça sombra nela mesma. Ir um pouco para o
            // sol impede que ela faça sombra no canto com a face vizinha.
            let largura = 2.0 * pixel.x / um_sobre_o_raio;
            let sair = (normal * 2.5 + sol.sombras[minuto].direcao.xyz) * largura;
            let lugar = achar_no_mapa(dos_olhos + sair, minuto, mapa);
            return ler_borda(lugar.xy * 0.5 + 0.5, minuto * MAPAS + mapa, lugar.z);
        }
    }
    return 1.0;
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
    let pintura = mix(cor, ceu, neblina);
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
    return vec4(acomodar_brilho(calcular_ceu(direcao) + sol.cor.rgb * BRILHO_DO_DISCO * disco), 1.0);
}
