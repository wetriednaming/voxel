//! O que se mede olhando a imagem, sem cronômetro: as horas do dia, o tremor e
//! as viradas da luz.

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

/// Abaixo de tantos níveis em 255, a diferença mal se vê.
const A_VISTA: u8 = 8;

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

/// As horas em que a luz troca de lado. Ao meio-dia e à meia-noite, ela passa de uma parede
/// para a oposta. Às seis e às dezoito, o sol e a lua trocam de lugar.
const VIRADAS: [f64; 4] = [0.0, 6.0, 12.0, 18.0];

pub fn olhar(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    let faces = bancada.guardar(&malha::montar(&terreno::montar()))?;
    fotografar(&mut bancada, &faces, pasta)?;
    medir_tremor(&mut bancada, &faces, &pasta.join("tremor.csv"))?;
    medir_viradas(&mut bancada, &faces, &pasta.join("viradas.csv"))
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

/// Compara a imagem de um segundo do dia antes de cada virada com a de um segundo depois.
/// Nesse tempo o sol quase não anda, e qualquer salto é defeito.
fn medir_viradas(bancada: &mut Bancada, faces: &Terreno, arquivo: &Path) -> Resultado<()> {
    let sem_cor = Partes {
        cor: false,
        ..Partes::TODAS
    };
    let mut linhas = String::from(
        "# mudam em cada milhão de pixels, e a maior mudança, de 0 a 255\nlugar;hora;variante;mudam;maior\n",
    );
    for lugar in LUGARES {
        for hora in VIRADAS {
            for (rotulo, partes) in [("tudo", Partes::TODAS), ("sem cor", sem_cor)] {
                let mut fotografar_em = |segundos: f64| {
                    let hora = (hora + segundos / 3600.0).rem_euclid(24.0);
                    bancada.desenhar(faces, &ver_de(lugar, hora, partes))?;
                    bancada.fotografar()
                };
                let (antes, depois) = (fotografar_em(-1.0)?, fotografar_em(1.0)?);
                let (mudam, maior) = comparar(&antes, &depois);
                writeln!(linhas, "{};{hora};{rotulo};{mudam:.1};{maior}", lugar.0)?;
            }
        }
    }
    fs::write(arquivo, linhas)?;
    Ok(())
}

/// Quantos pixels em cada milhão mudam à vista, e a maior mudança.
fn comparar(antes: &[u8], depois: &[u8]) -> (f64, u8) {
    let (antes, depois) = (antes.as_chunks().0, depois.as_chunks().0);
    let diferencas = || antes.iter().zip(depois).map(|(a, b)| medir_diferenca(a, b));
    let mudam = diferencas().filter(|quanto| *quanto >= A_VISTA).count();
    (
        mudam as f64 * 1e6 / antes.len() as f64,
        diferencas().max().unwrap_or(0),
    )
}

/// A diferença do canal que mais mudou.
fn medir_diferenca(a: &[u8; 3], b: &[u8; 3]) -> u8 {
    let [vermelho, verde, azul] = [0, 1, 2].map(|cor| a[cor].abs_diff(b[cor]));
    vermelho.max(verde).max(azul)
}

/// Quantos pixels mudam de um quadro para o outro, e quantos desses voltam no seguinte. O
/// que passa e segue é movimento, e o que vai e volta é tremor.
fn contar_tremor(fotos: &[Vec<u8>]) -> (f64, f64) {
    let (mut mudam, mut tremem, mut vistos) = (0_u32, 0_u32, 0);
    for tres in fotos.windows(3) {
        let [antes, durante, depois] = [0, 1, 2].map(|foto| tres[foto].as_chunks().0);
        vistos += antes.len();
        for ((antes, durante), depois) in antes.iter().zip(durante).zip(depois) {
            let mudou = medir_diferenca(antes, durante) >= A_VISTA;
            mudam += u32::from(mudou);
            tremem += u32::from(mudou && medir_diferenca(antes, depois) < 4);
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
