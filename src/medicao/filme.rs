//! Filma o corpo se mexendo em um chão liso, para olhar a animação quadro a quadro. Quem anda é a
//! partida de verdade, com as teclas apertadas na hora marcada.

use std::{path::Path, time::Duration};

use glam::DVec3;
use winit::{event_loop::ActiveEventLoop, keyboard::KeyCode};

use super::{Cena, SO_CONFERE, criar_bancada, imagens::guardar_foto};
use crate::{
    Resultado,
    ajustes::Ajustes,
    camera::Camera,
    dia::Dia,
    malha,
    mundo::Mundo,
    partes::Partes,
    partida::Partida,
    video::medicao::{Bancada, Vista},
};

const LADO: u32 = 540;
/// Quadros por segundo de jogo.
const RITMO: u32 = 30;
/// Do corpo até a câmera, em blocos.
const LONGE: f64 = 4.2;
const MEIO_DO_CORPO: f64 = 0.95;

const DE_LADO: f64 = -90.0;
const DE_TRAS: f64 = -20.0;
const DE_FRENTE: f64 = 160.0;

struct Tomada {
    nome: &'static str,
    /// Cada tecla, quando ela desce e quando ela sobe, em segundos.
    teclas: &'static [(KeyCode, f64, f64)],
    /// Para onde a câmera olha, em graus, a partir da frente do corpo.
    giro: f64,
    /// Quando o filme começa e quando termina, em segundos.
    trecho: [f64; 2],
}

const FIM: f64 = 99.0;
const FRENTE: (KeyCode, f64, f64) = (KeyCode::KeyW, 0.5, FIM);
const CORRE: (KeyCode, f64, f64) = (KeyCode::ControlLeft, 0.5, FIM);
const AGACHA: (KeyCode, f64, f64) = (KeyCode::ShiftLeft, 0.4, FIM);

const fn filmar_andando(
    nome: &'static str,
    teclas: &'static [(KeyCode, f64, f64)],
    giro: f64,
) -> Tomada {
    Tomada {
        nome,
        teclas,
        giro,
        trecho: [1.5, 3.5],
    }
}

const TOMADAS: [Tomada; 14] = [
    Tomada {
        nome: "parado",
        teclas: &[],
        giro: DE_FRENTE,
        trecho: [0.5, 4.1],
    },
    filmar_andando("andando", &[FRENTE], DE_LADO),
    filmar_andando("andando-de-tras", &[FRENTE], DE_TRAS),
    filmar_andando("andando-de-frente", &[FRENTE], DE_FRENTE),
    filmar_andando("correndo", &[FRENTE, CORRE], DE_LADO),
    filmar_andando("correndo-de-tras", &[FRENTE, CORRE], DE_TRAS),
    filmar_andando("para-tras", &[(KeyCode::KeyS, 0.5, FIM)], DE_LADO),
    filmar_andando("para-o-lado", &[(KeyCode::KeyD, 0.5, FIM)], DE_FRENTE),
    filmar_andando("agachado", &[FRENTE, AGACHA], DE_LADO),
    Tomada {
        nome: "agachado-parado",
        teclas: &[AGACHA],
        giro: DE_LADO,
        trecho: [0.3, 1.5],
    },
    Tomada {
        nome: "pulo-parado",
        teclas: &[(KeyCode::Space, 0.5, 0.6)],
        giro: DE_LADO,
        trecho: [0.4, 1.9],
    },
    Tomada {
        nome: "pulo-correndo",
        teclas: &[FRENTE, CORRE, (KeyCode::Space, 1.5, FIM)],
        giro: DE_LADO,
        trecho: [1.3, 3.3],
    },
    Tomada {
        nome: "arrancada-e-freio",
        teclas: &[(KeyCode::KeyW, 0.5, 2.0), (KeyCode::ControlLeft, 0.5, 2.0)],
        giro: DE_LADO,
        trecho: [0.3, 2.8],
    },
    Tomada {
        nome: "troca-de-lado",
        teclas: &[(KeyCode::KeyA, 0.5, 1.5), (KeyCode::KeyD, 1.5, FIM)],
        giro: DE_FRENTE,
        trecho: [1.0, 2.5],
    },
];

pub fn filmar(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    bancada.mudar_tamanho(LADO, LADO)?;
    let cena = Cena::montar(&mut bancada, &malha::montar(&Mundo::plano()))?;
    for tomada in &TOMADAS {
        filmar_tomada(&mut bancada, &cena, pasta, tomada)?;
    }
    Ok(())
}

fn filmar_tomada(
    bancada: &mut Bancada,
    cena: &Cena,
    pasta: &Path,
    tomada: &Tomada,
) -> Resultado<()> {
    let mut partida = Partida::comecar();
    partida.mundo = Mundo::plano();
    let quadro_em = |segundos: f64| (segundos * f64::from(RITMO)).round() as u32;
    let [comeco, fim] = tomada.trecho.map(quadro_em);
    // Na conferência, quatro fotos espalhadas bastam para pegar o gesto. As primeiras do filme vêm
    // antes de a tecla descer.
    let salto = if SO_CONFERE {
        (fim - comeco).div_ceil(4)
    } else {
        1
    };
    for quadro in 0..fim {
        for (tecla, desce, sobe) in tomada.teclas {
            let apertada = (quadro_em(*desce)..quadro_em(*sobe)).contains(&quadro);
            partida.mudar_tecla(*tecla, apertada);
        }
        partida.avancar(Duration::from_secs(1) / RITMO);
        if quadro >= comeco && (quadro - comeco).is_multiple_of(salto) {
            bancada.desenhar(&cena.faces, &ver_o_corpo(&partida, tomada.giro))?;
            let nome = format!("{}-{:03}.png", tomada.nome, quadro - comeco);
            guardar_foto(&pasta.join(nome), (LADO, LADO), &bancada.fotografar()?)?;
        }
    }
    Ok(())
}

/// A câmera acompanha o corpo sem subir com ele, para o pulo e o balanço aparecerem.
fn ver_o_corpo(partida: &Partida, giro: f64) -> Vista {
    let mut camera = Camera::default();
    camera.girar((giro, 6.0), 1.0);
    let mut vulto = partida.olhar(&Ajustes::default()).vulto;
    vulto.aparece = true;
    let meio = partida.achar_pes().with_y(MEIO_DO_CORPO);
    let olhos: DVec3 = meio - camera.medir_frente() * LONGE;
    Vista {
        olhos,
        visao: camera.calcular_visao(0.72, 1.0),
        iluminacao: Dia::em(9.0).iluminar(),
        vulto: Some(vulto),
        partes: Partes::TODAS,
    }
}
