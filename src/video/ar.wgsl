// Mede quanto o ar brilha, dos olhos até cada distância e para todos os lados.
//
// Toda sombra é reta e aponta para longe do sol. Vistas daqui, as bordas de todos os fachos se
// encontram nele. Por isso as direções são contadas em volta do sol, e não da câmera: girar a
// câmera não muda nada nesta conta, e o facho não treme.

@group(1) @binding(5) var ar: texture_storage_3d<r16float, write>;

// Cada grupo cuida de um plano que passa pelos olhos e pelo sol, e cada linha, de uma direção
// dentro dele, do sol até o lado oposto. `ar.rs` repete os três números.
const COLUNAS = 512u;
const LINHAS = 64u;
const FATIAS = 128u;
// Em quantos lugares cada plano lê a sombra, dos olhos até `ALCANCE`.
const LEITURAS = 192u;

// A névoa fica mais fina com a altura. A cada tantos blocos, sobra um terço dela.
const ALTURA_DA_NEVOA = 40.0;
// A poeira só aparece perto dos olhos, e a cada tantos blocos sobra um terço dela.
const ALCANCE_DA_POEIRA = 20.0;
// Quanto da poeira ainda aparece onde não há sombra nenhuma em volta.
const POEIRA_NO_ABERTO = 0.01;

// Quanto a névoa na sombra recebe da névoa acesa em volta.
const NEVOA_NA_SOMBRA = 0.75;

// Em quantas distâncias cada plano olha a sombra que há em volta, e a quantos blocos.
const RONDAS = 48u;
const EM_VOLTA = 2.5;
// A névoa recebe luz de mais longe: de fora da sombra de uma copa inteira.
const LONGE_EM_VOLTA = 7.0;

// Acima de que altura há luz, na direção do sol e a partir dos olhos. Cada leitura olha quatro
// lugares vizinhos, para a borda do facho sair lisa.
var<workgroup> alturas: array<array<vec4<f32>, MINUTOS>, LEITURAS>;

// O mesmo em volta de cada ronda, à mesma altura do chão: oito lugares perto e quatro longe.
const VOLTAS = 3;
var<workgroup> em_volta: array<array<vec4<f32>, VOLTAS * MINUTOS>, RONDAS>;

// Os quatro lugares ficam desencontrados nos dois sentidos. Em fila, um facho fino pegaria ora
// uma leitura a mais, ora uma a menos, e sairia listrado.
const DE_LADO = vec4(-0.75, -0.25, 0.25, 0.75);
const DE_LONGE = vec4(0.125, -0.375, 0.375, -0.125);

// Para que lado fica uma coluna. Desfaz a conta de `achar_na_volta`, em `luz.wgsl`.
fn achar_lado(coluna: f32) -> vec3<f32> {
    let volta = fract(coluna / f32(COLUNAS)) * 4.0 - 1.0;
    let y = 1.0 - abs(volta - 1.0);
    let x = (1.0 - abs(y)) * select(-1.0, 1.0, volta < 1.0);
    return normalize(x * sol.lado.xyz + y * sol.cima.xyz);
}

// Para que lado os quatro lugares ficam no papel de um minuto, e quanto cada um se aproxima do
// sol.
struct Vizinhos {
    lado: vec4<f32>,
    cima: vec4<f32>,
    fundo: vec4<f32>,
}

fn achar_vizinhos(coluna: f32, minuto: i32) -> Vizinhos {
    let lados = mat4x3<f32>(
        achar_lado(coluna + DE_LADO.x),
        achar_lado(coluna + DE_LADO.y),
        achar_lado(coluna + DE_LADO.z),
        achar_lado(coluna + DE_LADO.w),
    );
    return Vizinhos(
        sol.sombras[minuto].lado.xyz * lados,
        sol.sombras[minuto].cima.xyz * lados,
        sol.sombras[minuto].direcao.xyz * lados,
    );
}

// As leituras ficam mais juntas perto dos olhos, onde um bloco ocupa mais da tela.
fn ler_alturas(vizinhos: Vizinhos, leitura: u32, minuto: i32) -> vec4<f32> {
    let parte = max(f32(leitura) + DE_LONGE, vec4(0.0)) / f32(LEITURAS - 1u);
    let longe = parte * parte * f32(ALCANCE);
    return ler_mapas(vizinhos.lado * longe, vizinhos.cima * longe, vizinhos.fundo * longe, minuto);
}

// Cada volta é um quadrado de quatro lugares, torto em relação aos outros.
fn ler_em_volta(lado: vec3<f32>, ronda: u32, minuto: i32, a: vec2<f32>) -> vec4<f32> {
    let parte = f32(ronda) / f32(RONDAS - 1u);
    let no_plano = lado * parte * parte * f32(ALCANCE);
    let sombra = sol.sombras[minuto];
    let passos_x = vec4(a.x, -a.y, -a.x, a.y);
    let passos_z = vec4(a.y, a.x, -a.y, -a.x);
    let para = mat4x3<f32>(
        no_plano + vec3(passos_x.x, 0.0, passos_z.x),
        no_plano + vec3(passos_x.y, 0.0, passos_z.y),
        no_plano + vec3(passos_x.z, 0.0, passos_z.z),
        no_plano + vec3(passos_x.w, 0.0, passos_z.w),
    );
    return ler_mapas(
        sombra.lado.xyz * para,
        sombra.cima.xyz * para,
        sombra.direcao.xyz * para,
        minuto,
    );
}

fn ler_mapas(x: vec4<f32>, y: vec4<f32>, sobe: vec4<f32>, minuto: i32) -> vec4<f32> {
    let maior = max(abs(x), abs(y));
    let borda = max(max(maior.x, maior.y), max(maior.z, maior.w));
    for (var mapa = 0; mapa < MAPAS; mapa += 1) {
        let medidas = sol.sombras[minuto].mapas[mapa];
        if borda * medidas.z <= ALCANCE_DO_MAPA {
            let camada = minuto * MAPAS + mapa;
            let meio = f32(textureDimensions(mapas).x) * 0.5;
            let u = vec4<i32>(((x + medidas.x) * medidas.z + 1.0) * meio);
            let v = vec4<i32>(((y + medidas.y) * medidas.z + 1.0) * meio);
            let fundo = vec4(
                textureLoad(mapas, vec2(u.x, v.x), camada, 0),
                textureLoad(mapas, vec2(u.y, v.y), camada, 0),
                textureLoad(mapas, vec2(u.z, v.z), camada, 0),
                textureLoad(mapas, vec2(u.w, v.w), camada, 0),
            );
            return (0.5 - fundo) * FUNDO_DO_MAPA - medidas.w - sobe;
        }
    }
    return vec4(-FUNDO_DO_MAPA);
}

// Quanto do sol chega a um ponto do plano, de 0 a 1. `lugar` conta em leituras.
fn medir_luz(lugar: f32, altura: f32) -> f32 {
    let antes = min(u32(lugar), LEITURAS - 2u);
    let parte = lugar - f32(antes);
    var soma = 0.0;
    for (var minuto = 0; minuto < MINUTOS; minuto += 1) {
        let peso = sol.sombras[minuto].direcao.w;
        if peso > 0.0 {
            let perto = dot(step(alturas[antes][minuto], vec4(altura)), vec4(0.25));
            let depois = dot(step(alturas[antes + 1u][minuto], vec4(altura)), vec4(0.25));
            soma += peso * mix(perto, depois, parte);
        }
    }
    return soma;
}

// Que parte do que há perto e longe em volta de um ponto está na sombra, de 0 a 1. `lugar` conta
// em rondas.
fn medir_sombra_em_volta(lugar: f32, altura: f32) -> vec2<f32> {
    let antes = min(u32(lugar), RONDAS - 2u);
    let parte = lugar - f32(antes);
    var soma = vec2(0.0);
    for (var minuto = 0; minuto < MINUTOS; minuto += 1) {
        let peso = sol.sombras[minuto].direcao.w;
        if peso > 0.0 {
            for (var volta = 0; volta < VOLTAS; volta += 1) {
                let qual = minuto * VOLTAS + volta;
                let perto = em_volta[antes][qual] - altura;
                let depois = em_volta[antes + 1u][qual] - altura;
                let sombra = mix(
                    clamp(perto, vec4(0.0), vec4(1.0)),
                    clamp(depois, vec4(0.0), vec4(1.0)),
                    parte,
                );
                soma += peso
                    * dot(sombra, vec4(0.25))
                    * select(vec2(0.5, 0.0), vec2(0.0, 1.0), volta == VOLTAS - 1);
            }
        }
    }
    return soma;
}

// O tamanho do desenho do vento, em blocos. As ondas abaixo cabem nele um número certo de vezes.
const VOLTA_DO_VENTO = 64.0;

// Quanto o ar é mais cheio ou mais vazio que o normal em um ponto, de -1 a 1. As ondas empurram
// umas às outras, e o desenho nunca volta igual.
fn soprar(dos_olhos: vec3<f32>) -> f32 {
    let lugar = (sol.vento.xyz + dos_olhos) * (6.2831853 / VOLTA_DO_VENTO);
    let tempo = sol.vento.w;
    let torto = sin(dot(lugar, vec3(-3.0, 7.0, 4.0)) + 0.37 * tempo);
    let larga = sin(dot(lugar, vec3(6.0, 5.0, -7.0)) + 1.4 * torto - 0.23 * tempo);
    let media = sin(dot(lugar, vec3(-13.0, 11.0, 12.0)) + 1.6 * larga + 0.41 * tempo);
    let fina = sin(dot(lugar, vec3(27.0, 19.0, 24.0)) + 1.8 * media - 0.62 * tempo);
    return 0.4 * larga + 0.35 * media + 0.25 * fina;
}

// O ar espalha a luz quase toda para a frente. A névoa brilha olhando para o sol, e pouco de
// costas para ele. A poeira brilha quase igual de qualquer lado.
fn espalhar(para_o_sol: f32) -> vec2<f32> {
    let parte = 0.25 / (1.25 - para_o_sol);
    let para_a_frente = parte * sqrt(parte);
    return vec2(para_a_frente, 0.45 + 0.1 * para_a_frente);
}

// Só vale a pena medir o que a câmera vê, com uma linha e uma coluna de folga. As linhas ficam
// mais largas longe do sol, então a folga é a distância até a próxima.
fn aparece(direcao: vec3<f32>, metade: f32) -> bool {
    let passo = 1.0 / f32(LINHAS - 1u);
    let proxima = min(metade + passo, 1.0);
    let uma_linha = 2.0 * (asin(proxima) - asin(proxima - passo));
    let uma_coluna = 8.0 / f32(COLUNAS);
    let dentro = vec4(
        dot(direcao, sol.bordas[0].xyz),
        dot(direcao, sol.bordas[1].xyz),
        dot(direcao, sol.bordas[2].xyz),
        dot(direcao, sol.bordas[3].xyz),
    );
    return all(dentro > vec4(-uma_linha - uma_coluna));
}

@compute @workgroup_size(LINHAS)
fn medir_ar(
    @builtin(workgroup_id) grupo: vec3<u32>,
    @builtin(local_invocation_index) linha: u32,
) {
    let coluna = grupo.x % COLUNAS;
    for (var minuto = 0; minuto < MINUTOS; minuto += 1) {
        if sol.sombras[minuto].direcao.w > 0.0 {
            let vizinhos = achar_vizinhos(f32(coluna) + 0.5, minuto);
            for (var leitura = linha; leitura < LEITURAS; leitura += LINHAS) {
                alturas[leitura][minuto] = ler_alturas(vizinhos, leitura, minuto);
            }
            if linha < RONDAS {
                let lado = achar_lado(f32(coluna) + 0.5);
                var voltas = array(
                    vec2(0.92, 0.38) * EM_VOLTA,
                    vec2(0.2, 0.49) * EM_VOLTA,
                    vec2(0.71, 0.71) * LONGE_EM_VOLTA,
                );
                for (var volta = 0; volta < VOLTAS; volta += 1) {
                    let lidas = ler_em_volta(lado, linha, minuto, voltas[volta]);
                    em_volta[linha][minuto * VOLTAS + volta] = lidas;
                }
            }
        }
    }
    workgroupBarrier();

    // O seno da metade do ângulo até o sol. Assim as linhas ficam mais juntas perto dele, onde
    // o ar brilha mais.
    let metade = f32(linha) / f32(LINHAS - 1u);
    let para_o_sol = 1.0 - 2.0 * metade * metade;
    let de_lado = 2.0 * metade * sqrt(1.0 - metade * metade);
    let lado = achar_lado(f32(coluna) + 0.5);
    let direcao = para_o_sol * sol.direcao.xyz + de_lado * lado;
    let papel = vec2(dot(lado, sol.lado.xyz), dot(lado, sol.cima.xyz)) * de_lado;
    if !aparece(direcao, metade) {
        return;
    }

    // Em tapar_com_o_corpo, só uma caixa com o centro mais perto do sol que a amostra
    // pode tapá-la. O limite vale para todas as fatias desta direção.
    var limite = 0.0;
    for (var qual = 0; qual < CAIXAS; qual += 1) {
        limite = max(limite, sol.corpo[qual].centro.z);
    }
    let brilho = espalhar(para_o_sol) * sol.ar.xy;
    let leituras = sqrt(de_lado) * f32(LEITURAS - 1u);
    let rondas = sqrt(de_lado) * f32(RONDAS - 1u);
    var nevoa = 0.0;
    var poeira = 0.0;
    var antes = 0.0;
    var escuro = vec2(0.0);
    var vento = 0.0;
    textureStore(ar, vec3(coluna, linha, 0u), vec4(0.0));
    for (var fatia = 1u; fatia < FATIAS; fatia += 1u) {
        // As distâncias crescem com o quadrado, como as leituras.
        let parte = vec2(f32(fatia) - 0.5, f32(fatia)) / f32(FATIAS - 1u);
        let longe = parte * parte * f32(ALCANCE);
        let sobe = longe.x * para_o_sol;
        var luz = medir_luz(parte.x * leituras, sobe);
        // Onde os blocos já taparam toda a luz, o corpo não muda o resultado.
        if sobe < limite && luz > 0.0 {
            luz *= 1.0 - tapar_com_o_corpo(papel * longe.x, sobe);
        }
        // O que há em volta e o vento mudam devagar, e uma conta serve para duas fatias.
        if fatia % 2u == 1u {
            escuro = medir_sombra_em_volta(parte.y * rondas, longe.y * para_o_sol);
            vento = soprar(direcao * longe.y);
        }
        // Quanto de ar há nesta fatia. O vento junta em uns lugares e tira de outros.
        let ar_da_fatia = (1.0 + 0.75 * vento) * (longe.y - antes);
        // A mesma neblina que tapa os blocos tapa o brilho do ar atrás dela.
        let sobra = 1.0 - smoothstep(COMECO_DA_NEBLINA, f32(ALCANCE), longe.x);
        let altura = max(sol.ar.z + direcao.y * longe.x, 0.0);
        // A névoa acesa clareia a da sombra ao lado. Sem isso, a árvore na frente do sol abre um
        // buraco preto no ar. Onde tudo em volta é sombra, não há quem clareie.
        nevoa += mix(luz, 1.0, NEVOA_NA_SOMBRA * (1.0 - escuro.x * escuro.y))
            * ar_da_fatia
            * sobra
            * exp(-altura / ALTURA_DA_NEVOA);
        // O olho só vê a poeira acesa contra um fundo escuro. Ela conta onde a luz passa no meio
        // da sombra: entre as folhas, por uma porta ou na beira de uma parede.
        poeira += luz
            * ar_da_fatia
            * mix(POEIRA_NO_ABERTO, 1.0, smoothstep(0.25, 1.0, escuro.x))
            * exp(-longe.x / ALCANCE_DA_POEIRA);
        // A poeira chega logo ao limite. Assim o facho fino aparece, e a porta aberta não ofusca.
        let soma = brilho.x * nevoa + brilho.y * (1.0 - exp(-2.0 * poeira));
        textureStore(ar, vec3(coluna, linha, fatia), vec4(soma));
        antes = longe.y;
    }
}
