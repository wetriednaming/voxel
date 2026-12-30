//! O que se mede olhando a imagem, sem cronômetro: as horas do dia e o tremor.

use std::{fmt::Write as _, fs, path::Path};

use glam::DVec3;
use winit::event_loop::ActiveEventLoop;

use super::{HOJE, LUGARES, Lugar, SO_CONFERE, VARIANTES, criar_bancada, guardar_foto};
use crate::{
    Resultado,
    ajustes::Ajustes,
    camera::Camera,
    dia::{Dia, MOMENTOS},
    malha,
    partes::Partes,
    quinas, terreno,
    video::medicao::{Bancada, Faces, Vista},
};

const TUDO_EM_PIXELS: Partes = VARIANTES[VARIANTES.len() - 1].1;
/// Como o jogo abre.
const TUDO: Partes = Partes {
    em_pixels: false,
    ..TUDO_EM_PIXELS
};

/// Quadros seguidos de cada vez.
const PASSOS: usize = if SO_CONFERE { 3 } else { 20 };

/// O que muda de um quadro para o outro: blocos para a frente, a 4,3 por segundo em 240
/// quadros por segundo, e horas do dia, no ritmo do jogo em 60 quadros por segundo.
const MOVIMENTOS: [(&str, f64, f64); 2] = [
    ("câmera andando", 0.018, 0.0),
    ("sol andando", 0.0, 24.0 / 240.0 / 60.0),
];

pub fn olhar(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let bancada = criar_bancada(ciclo)?;
    let mundo = terreno::montar();
    let faces = malha::montar(&mundo);
    let guardadas = bancada.guardar(&faces, &quinas::medir(&mundo, &faces))?;
    fotografar_o_dia(&bancada, &guardadas, pasta)?;
    medir_tremor(&bancada, &guardadas, &pasta.join("tremor.csv"))
}

fn ver_de((_, olhos, giro): Lugar, dia: &Dia, partes: Partes) -> Vista {
    let mut camera = Camera::default();
    camera.girar((giro[0], giro[1]), 1.0);
    Vista {
        olhos: DVec3::from_array(olhos),
        visao: camera.calcular_visao(Ajustes::default().campo_em_radianos(), 16.0 / 9.0),
        iluminacao: dia.iluminar(),
        partes,
    }
}

/// Uma foto de cada momento do dia, com tudo ligado.
fn fotografar_o_dia(bancada: &Bancada, faces: &Faces, pasta: &Path) -> Resultado<()> {
    for lugar in LUGARES {
        for (hora, nome) in MOMENTOS {
            bancada.desenhar(faces, &ver_de(lugar, &Dia::em(hora), TUDO))?;
            let arquivo = pasta.join(format!("dia-{}-{nome}.png", lugar.0));
            guardar_foto(&arquivo, (1920, 1080), &bancada.fotografar()?)?;
        }
    }
    Ok(())
}

fn medir_tremor(bancada: &Bancada, faces: &Faces, arquivo: &Path) -> Resultado<()> {
    let variantes = [
        ("hoje", HOJE),
        ("tudo", TUDO),
        ("tudo, borda em pixels", TUDO_EM_PIXELS),
    ];
    let mut linhas = String::from(
        "# em cada milhão de pixels, por quadro\nmovimento;lugar;hora;variante;mudam;tremem\n",
    );
    for (movimento, blocos, horas) in MOVIMENTOS {
        for lugar in LUGARES {
            for hora in [9.0, 17.2] {
                for (rotulo, partes) in variantes {
                    let mut fotos = Vec::new();
                    for passo in 0..PASSOS {
                        let passo = passo as f64;
                        let mut vista = ver_de(lugar, &Dia::em(hora + horas * passo), partes);
                        vista.olhos.z -= blocos * passo;
                        bancada.desenhar(faces, &vista)?;
                        fotos.push(bancada.fotografar()?);
                    }
                    let (mudam, tremem) = contar_tremor(&fotos);
                    writeln!(
                        linhas,
                        "{movimento};{};{hora};{rotulo};{mudam:.1};{tremem:.1}",
                        lugar.0
                    )?;
                }
            }
        }
    }
    fs::write(arquivo, linhas)?;
    Ok(())
}

/// Quantos pixels mudam de um quadro para o outro, e quantos desses voltam no seguinte. O
/// que passa e segue é movimento, e o que vai e volta é tremor.
fn contar_tremor(fotos: &[Vec<u8>]) -> (f64, f64) {
    let diferenca = |a: &[u8; 3], b: &[u8; 3]| (0..3).map(|cor| a[cor].abs_diff(b[cor])).max();
    let (mut mudam, mut tremem, mut vistos) = (0_u32, 0_u32, 0);
    for tres in fotos.windows(3) {
        let [antes, durante, depois] = [0, 1, 2].map(|foto| tres[foto].as_chunks().0);
        vistos += antes.len();
        for ((antes, durante), depois) in antes.iter().zip(durante).zip(depois) {
            // Abaixo de 8 níveis em 255, a diferença mal se vê.
            let mudou = diferenca(antes, durante) >= Some(8);
            mudam += u32::from(mudou);
            tremem += u32::from(mudou && diferenca(antes, depois) < Some(4));
        }
    }
    let por_milhao = |quantos| f64::from(quantos) * 1e6 / vistos as f64;
    (por_milhao(mudam), por_milhao(tremem))
}
