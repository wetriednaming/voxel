//! O que se mede olhando a imagem, sem cronômetro: as horas do dia e o tremor.

use std::{fmt::Write as _, fs, io::BufWriter, path::Path};

use winit::event_loop::ActiveEventLoop;

use super::{LUGARES, PASSO, PASSO_DO_SOL, SO_CONFERE, criar_bancada, ver_de};
use crate::{
    Resultado,
    dia::MOMENTOS,
    malha,
    partes::Partes,
    terreno,
    video::medicao::{Bancada, Terreno},
};

/// Quadros seguidos de cada vez. Com o sol andando, eles passam por mais de um minuto do dia.
const PASSOS: usize = if SO_CONFERE { 3 } else { 40 };

/// O que muda de um quadro para o outro: blocos para a frente e horas do dia.
const MOVIMENTOS: [(&str, f64, f64); 2] = [
    ("câmera andando", PASSO, 0.0),
    ("sol andando", 0.0, PASSO_DO_SOL),
];

/// Hora, nome e para onde olhar. O brilho do sol é onde a cor mais passa do limite da tela.
const OLHANDO_O_SOL: [(f64, &str, [f64; 2]); 3] = [
    (17.2, "entardecer", [264.0, -8.0]),
    (9.0, "manhã", [116.0, -34.0]),
    (0.0, "noite", [180.0, -59.0]),
];

pub fn olhar(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    let faces = bancada.guardar(&malha::montar(&terreno::montar()))?;
    fotografar(&mut bancada, &faces, pasta)?;
    medir_tremor(&mut bancada, &faces, &pasta.join("tremor.csv"))
}

/// Cada momento do dia com tudo ligado, e a manhã sem a luz.
fn fotografar(bancada: &mut Bancada, faces: &Terreno, pasta: &Path) -> Resultado<()> {
    let sem_luz = (9.0, "sem-luz", Partes::NENHUMA);
    let momentos = MOMENTOS.map(|(hora, nome)| (hora, nome, Partes::TODAS));
    for lugar in LUGARES {
        for (hora, nome, partes) in momentos.into_iter().chain([sem_luz]) {
            bancada.desenhar(faces, &ver_de(lugar, hora, partes))?;
            let arquivo = pasta.join(format!("dia-{}-{nome}.png", lugar.0));
            guardar_foto(&arquivo, (1920, 1080), &bancada.fotografar()?)?;
        }
    }
    for (hora, nome, giro) in OLHANDO_O_SOL {
        let lugar = ("sol", LUGARES[0].1, giro);
        bancada.desenhar(faces, &ver_de(lugar, hora, Partes::TODAS))?;
        let arquivo = pasta.join(format!("sol-{nome}.png"));
        guardar_foto(&arquivo, (1920, 1080), &bancada.fotografar()?)?;
    }
    Ok(())
}

fn guardar_foto(arquivo: &Path, (largura, altura): (u32, u32), pixels: &[u8]) -> Resultado<()> {
    let destino = BufWriter::new(fs::File::create(arquivo)?);
    let mut imagem = png::Encoder::new(destino, largura, altura);
    imagem.set_color(png::ColorType::Rgb);
    imagem.set_depth(png::BitDepth::Eight);
    imagem.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    imagem.write_header()?.write_image_data(pixels)?;
    Ok(())
}

fn medir_tremor(bancada: &mut Bancada, faces: &Terreno, arquivo: &Path) -> Resultado<()> {
    let variantes = [("sem luz", Partes::NENHUMA), ("tudo", Partes::TODAS)];
    let mut linhas = String::from(
        "# em cada milhão de pixels, por quadro\nmovimento;lugar;hora;variante;mudam;tremem;vão e voltam\n",
    );
    for (movimento, blocos, horas) in MOVIMENTOS {
        for lugar in LUGARES {
            for hora in [9.0, 17.2] {
                for (rotulo, partes) in variantes {
                    let mut fotos = Vec::new();
                    for passo in 0..PASSOS {
                        let passo = passo as f64;
                        let mut vista = ver_de(lugar, hora + horas * passo, partes);
                        vista.olhos.z -= blocos * passo;
                        bancada.desenhar(faces, &vista)?;
                        fotos.push(bancada.fotografar()?);
                    }
                    let (mudam, tremem) = contar_tremor(&fotos);
                    let vaivem = contar_vaivem(&fotos);
                    writeln!(
                        linhas,
                        "{movimento};{};{hora};{rotulo};{mudam:.1};{tremem:.1};{vaivem:.1}",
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

/// Quantos pixels clareiam e escurecem de novo ao longo de todas as fotos, mesmo devagar. A
/// soma das mudanças passa de longe do que mudou entre a primeira e a última.
fn contar_vaivem(fotos: &[Vec<u8>]) -> f64 {
    let (primeira, ultima) = (&fotos[0], &fotos[fotos.len() - 1]);
    let verdes = (1..primeira.len()).step_by(3);
    let vistos = verdes.len();
    let quantos = verdes
        .filter(|cor| {
            let caminho: u32 = fotos
                .windows(2)
                .map(|dois| u32::from(dois[0][*cor].abs_diff(dois[1][*cor])))
                .sum();
            caminho - u32::from(primeira[*cor].abs_diff(ultima[*cor])) >= 16
        })
        .count();
    quantos as f64 * 1e6 / vistos as f64
}
