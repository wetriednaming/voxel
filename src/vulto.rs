//! O corpo do jogador em caixas. Recebe uma postura e devolve onde cada caixa fica no mundo.
//!
//! Em volta do corpo, X vai para a direita dele, Y para cima e Z para trás.

use glam::{DMat3, DVec2, DVec3};

/// Uma caixa em qualquer posição. Os três meios lados vão do centro até o meio de uma face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa {
    pub centro: DVec3,
    pub meios: [DVec3; 3],
}

pub const CAIXAS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vulto {
    /// A cabeça, o tronco e, da direita e da esquerda, o braço, o antebraço, a coxa, a canela
    /// e o pé.
    pub caixas: [Caixa; CAIXAS],
    /// O meio do corpo.
    pub meio: DVec3,
    /// Só a câmera de fora vê o corpo. A sombra dele existe sempre.
    pub aparece: bool,
}

/// Para onde uma parte pende, em radianos.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Giro {
    pub para_a_frente: f64,
    pub para_a_direita: f64,
    /// Em volta dela mesma, para a direita.
    pub volta: f64,
}

/// Os ângulos são em radianos, a partir do braço esticado para baixo.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Braco {
    pub para_a_frente: f64,
    pub para_fora: f64,
    pub cotovelo: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pe {
    /// Onde a sola fica embaixo do tornozelo, a partir do ponto entre os pés.
    pub sola: DVec3,
    /// Quanto a ponta sobe. Abaixo de zero, quem sobe é o calcanhar.
    pub ponta: f64,
}

/// Como o corpo está, sem dizer em que lugar do mundo. O joelho se dobra sozinho para o pé
/// chegar aonde foi pedido.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Postura {
    /// Quanto o quadril saiu do lugar dele, em blocos.
    pub quadril: DVec3,
    /// Para onde as pernas apontam, para a direita da frente do corpo.
    pub volta_do_quadril: f64,
    pub tronco: Giro,
    pub cabeca: Giro,
    /// O da direita e o da esquerda.
    pub bracos: [Braco; 2],
    pub pes: [Pe; 2],
}

/// Da direita e da esquerda.
pub const LADOS: [f64; 2] = [1.0, -1.0];

/// Do chão ao quadril e do quadril ao pescoço, em blocos.
const PERNA: f64 = 0.72;
const TRONCO: f64 = 0.68;
const LADO_DA_CABECA: f64 = 0.44;
/// Do pescoço até onde a cabeça gira. No pescoço, olhar para baixo a jogaria longe do corpo.
const NUCA: f64 = 0.12;
/// Largura e fundo.
const DO_TRONCO: DVec2 = DVec2::new(0.46, 0.24);

/// Do alto do tronco até o ombro, que é onde o braço gira.
const OMBRO: f64 = 0.09;
const BRACO: f64 = 0.25;
const ANTEBRACO: f64 = 0.32;
/// A parte de baixo é um pouco mais fina. Do mesmo tamanho, as duas faces disputariam o mesmo
/// lugar na dobra e piscariam.
const DO_BRACO: DVec2 = DVec2::new(0.18, 0.2);
const DO_ANTEBRACO: DVec2 = DVec2::new(0.17, 0.19);

/// Do meio do corpo ao meio de cada perna.
pub const MEIO_DA_PERNA: f64 = 0.11;
const COXA: f64 = 0.32;
const CANELA: f64 = 0.3;
const TORNOZELO: f64 = PERNA - COXA - CANELA;
const DA_COXA: DVec2 = DVec2::new(0.21, 0.22);
const DA_CANELA: DVec2 = DVec2::new(0.2, 0.21);
const DO_PE: DVec2 = DVec2::new(0.21, 0.3);
/// Do tornozelo ao calcanhar e à ponta do pé, em blocos para trás.
const CALCANHAR: f64 = 0.105;
const PONTA_DO_PE: f64 = CALCANHAR - DO_PE.y;
/// Quanto o tronco entra na cabeça e a canela no pé, para nenhuma dobra abrir uma fresta.
const EMENDA_DO_PESCOCO: f64 = 0.015;
const EMENDA_DO_PE: f64 = 0.03;

/// Recebe o ponto entre os pés e a direção do corpo, em radianos, para a direita do norte.
pub fn montar(pes: DVec3, direcao: f64, postura: &Postura) -> Vulto {
    let corpo = girar_para_a_direita(direcao);
    let quadril = DVec3::Y * PERNA + postura.quadril;
    let tronco = girar(postura.tronco);
    let pescoco = quadril + tronco.y_axis * TRONCO;
    let cabeca = girar(postura.cabeca);
    let [direita, esquerda] = [0, 1].map(|qual| {
        let lado = LADOS[qual];
        let ombro = DVec3::new(lado * (DO_TRONCO.x + DO_BRACO.x) / 2.0, TRONCO - OMBRO, 0.0);
        let [braco, antebraco] =
            montar_braco(quadril + tronco * ombro, tronco, lado, postura.bracos[qual]);
        let pernas = girar_para_a_direita(postura.volta_do_quadril);
        let articulacao = quadril + pernas.x_axis * (lado * MEIO_DA_PERNA);
        let [coxa, canela, pe] =
            montar_perna(articulacao, tronco.y_axis, pernas, postura.pes[qual]);
        [braco, antebraco, coxa, canela, pe]
    });
    let caixas = [
        fazer_caixa(
            pescoco + DVec3::Y * NUCA + cabeca.y_axis * (LADO_DA_CABECA / 2.0 - NUCA),
            cabeca,
            DVec3::splat(LADO_DA_CABECA),
        ),
        fazer_caixa(
            quadril + tronco.y_axis * ((TRONCO + EMENDA_DO_PESCOCO) / 2.0),
            tronco,
            DVec3::new(DO_TRONCO.x, TRONCO + EMENDA_DO_PESCOCO, DO_TRONCO.y),
        ),
        direita[0],
        direita[1],
        direita[2],
        direita[3],
        direita[4],
        esquerda[0],
        esquerda[1],
        esquerda[2],
        esquerda[3],
        esquerda[4],
    ];
    Vulto {
        caixas: caixas.map(|caixa| Caixa {
            centro: pes + corpo * caixa.centro,
            meios: caixa.meios.map(|meio| corpo * meio),
        }),
        meio: pes + corpo * (quadril + DVec3::Y * 0.2),
        aparece: false,
    }
}

fn girar_para_a_direita(quanto: f64) -> DMat3 {
    DMat3::from_rotation_y(-quanto)
}

fn girar(giro: Giro) -> DMat3 {
    girar_para_a_direita(giro.volta)
        * DMat3::from_rotation_x(-giro.para_a_frente)
        * DMat3::from_rotation_z(-giro.para_a_direita)
}

fn montar_braco(ombro: DVec3, tronco: DMat3, lado: f64, braco: Braco) -> [Caixa; 2] {
    let em_cima = tronco
        * DMat3::from_rotation_z(lado * braco.para_fora)
        * DMat3::from_rotation_x(braco.para_a_frente);
    let embaixo = em_cima * DMat3::from_rotation_x(braco.cotovelo);
    let cotovelo = ombro - em_cima.y_axis * BRACO;
    let mao = cotovelo - embaixo.y_axis * ANTEBRACO;
    let lateral = em_cima.x_axis;
    [
        fazer_osso(
            [ombro, cotovelo],
            lateral,
            DO_BRACO,
            [OMBRO, medir_emenda(DO_BRACO, braco.cotovelo)],
        ),
        fazer_osso(
            [cotovelo, mao],
            lateral,
            DO_ANTEBRACO,
            [medir_emenda(DO_ANTEBRACO, braco.cotovelo), 0.0],
        ),
    ]
}

fn montar_perna(articulacao: DVec3, tronco: DVec3, pernas: DMat3, pe: Pe) -> [Caixa; 3] {
    let eixos = pernas * DMat3::from_rotation_x(pe.ponta);
    // O pé gira em volta da quina que fica no chão.
    let apoio = DVec3::Z
        * if pe.ponta > 0.0 {
            CALCANHAR
        } else {
            PONTA_DO_PE
        };
    let pedido = pe.sola + pernas * apoio + eixos * (DVec3::Y * TORNOZELO - apoio);
    let caminho = pedido - articulacao;
    let distancia = limitar_a_perna(caminho.length());
    let descida = caminho.normalize();
    let tornozelo = articulacao + descida * distancia;
    let para_a_frente = (-pernas.z_axis).reject_from_normalized(descida).normalize();
    let ao_longo = (COXA.powi(2) - CANELA.powi(2) + distancia.powi(2)) / (2.0 * distancia);
    let para_fora = (COXA.powi(2) - ao_longo.powi(2)).max(0.0).sqrt();
    let joelho = articulacao + descida * ao_longo + para_a_frente * para_fora;
    let lateral = descida.cross(para_a_frente);
    let dobra = (joelho - articulacao).angle_between(tornozelo - joelho);
    let no_quadril = medir_emenda_do_quadril(tronco.angle_between(articulacao - joelho));
    let sola = tornozelo + eixos * DVec3::new(0.0, -TORNOZELO / 2.0, CALCANHAR - DO_PE.y / 2.0);
    [
        fazer_osso(
            [articulacao, joelho],
            lateral,
            DA_COXA,
            [no_quadril, medir_emenda(DA_COXA, dobra)],
        ),
        fazer_osso(
            [joelho, tornozelo],
            lateral,
            DA_CANELA,
            [medir_emenda(DA_CANELA, dobra), EMENDA_DO_PE],
        ),
        fazer_caixa(sola, eixos, DVec3::new(DO_PE.x, TORNOZELO, DO_PE.y)),
    ]
}

/// A perna não estica, e o pé que fica longe demais sai do chão. Quase esticada, um fio a mais no
/// pé já dobra muito o joelho. Chegar ao limite aos poucos impede que ele estale.
fn limitar_a_perna(distancia: f64) -> f64 {
    const INTEIRA: f64 = COXA + CANELA;
    const LIVRE: f64 = INTEIRA * 0.985;
    if distancia < LIVRE {
        return distancia.max(0.1);
    }
    let sobra = INTEIRA - LIVRE;
    LIVRE + sobra * (1.0 - (-(distancia - LIVRE) / sobra).exp()) * 0.99
}

/// Quanto cada lado de uma dobra precisa passar dela para as duas caixas se encontrarem na quina
/// de fora, como na moldura de um quadro. A conta cresce sem fim em uma dobra fechada, e por isso
/// tem um limite.
fn medir_emenda(tamanho: DVec2, dobra: f64) -> f64 {
    tamanho.y / 2.0 * (dobra.abs() / 2.0).min(1.0).tan()
}

/// O fundo do tronco não dobra com a perna, e por isso a coxa sozinha fecha a fresta. Com o joelho
/// no alto, ela para antes de aparecer atrás do tronco.
fn medir_emenda_do_quadril(dobra: f64) -> f64 {
    const SOBRA: f64 = 0.02;
    let ate_as_costas = (DO_TRONCO.y + SOBRA) / 2.0 - DA_COXA.y / 2.0 * dobra.cos();
    medir_emenda(DA_COXA, 2.0 * dobra).min(ate_as_costas / dobra.sin().max(1e-3))
}

/// Uma caixa entre dois pontos, que passa um pouco de cada um.
fn fazer_osso(
    [de, ate]: [DVec3; 2],
    lateral: DVec3,
    tamanho: DVec2,
    [antes, depois]: [f64; 2],
) -> Caixa {
    let em_cima = (de - ate).normalize();
    let (de, ate) = (de + em_cima * antes, ate - em_cima * depois);
    let eixos = DMat3::from_cols(lateral, em_cima, lateral.cross(em_cima));
    fazer_caixa(
        (de + ate) / 2.0,
        eixos,
        DVec3::new(tamanho.x, de.distance(ate), tamanho.y),
    )
}

fn fazer_caixa(centro: DVec3, eixos: DMat3, tamanho: DVec3) -> Caixa {
    Caixa {
        centro,
        meios: [
            eixos.x_axis * tamanho.x / 2.0,
            eixos.y_axis * tamanho.y / 2.0,
            eixos.z_axis * tamanho.z / 2.0,
        ],
    }
}

/// O corpo em pé e parado, com os braços soltos.
#[cfg(test)]
pub fn ficar_em_pe() -> Postura {
    Postura {
        pes: LADOS.map(|lado| Pe {
            sola: DVec3::X * (lado * MEIO_DA_PERNA),
            ponta: 0.0,
        }),
        ..Postura::default()
    }
}

#[cfg(test)]
mod testes;
