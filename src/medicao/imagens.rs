//! O que se mede olhando a imagem, sem cronômetro: as horas do dia, os fachos de luz, o tremor e
//! as viradas da luz.

use std::{fmt::Write as _, fs, io::BufWriter, path::Path, thread, time::Duration};

use winit::event_loop::ActiveEventLoop;

use super::{Cena, LUGARES, Lugar, PASSO, SEM_FACHOS, SO_CONFERE, andar, criar_bancada};
use crate::{
    Resultado,
    dia::{Dia, MOMENTOS},
    malha,
    partes::Partes,
    terreno,
    video::medicao::Bancada,
};

/// Quadros seguidos de cada vez. Com o sol andando, eles passam por mais de um minuto do dia.
const PASSOS: usize = if SO_CONFERE { 3 } else { 40 };

/// Abaixo de tantos níveis em 255, a diferença mal se vê.
const A_VISTA: u8 = 8;

/// O que muda de um quadro para o outro.
struct Movimento {
    nome: &'static str,
    /// Blocos para a frente.
    blocos: f64,
    /// Graus para a direita.
    graus: f64,
    /// Segundos no relógio do jogo. O vento sempre sopra, e o sol só anda se for pedido.
    segundos: f64,
    sol: bool,
}

const NADA: Movimento = Movimento {
    nome: "",
    blocos: 0.0,
    graus: 0.0,
    segundos: 0.0,
    sol: false,
};

const MOVIMENTOS: [Movimento; 4] = [
    Movimento {
        nome: "câmera andando",
        blocos: PASSO,
        ..NADA
    },
    Movimento {
        nome: "sol andando",
        segundos: 1.0 / 60.0,
        sol: true,
        ..NADA
    },
    Movimento {
        nome: "câmera girando",
        graus: 0.5,
        ..NADA
    },
    // O vento muda a luz devagar, e o vaivém dele não caberia em menos de um segundo.
    Movimento {
        nome: "vento soprando",
        segundos: 1.0 / 15.0,
        ..NADA
    },
];

/// Onde os fachos mais aparecem, e a hora. Cada lugar é fotografado com eles e sem eles. O
/// brilho do sol é onde a cor mais passa do limite da tela.
const FACHOS: [(Lugar, f64); 8] = [
    (("sol-manhã", LUGARES[0].1, [116.0, -34.0]), 9.0),
    (("sol-entardecer", LUGARES[0].1, [264.0, -8.0]), 17.2),
    (("sol-noite", LUGARES[0].1, [180.0, -59.0]), 0.0),
    (("árvores-amanhecer", [-2.5, 1.62, 4.5], [95.0, -6.0]), 6.6),
    (
        ("árvores-entardecer", [34.0, 1.62, 4.5], [264.0, -6.0]),
        17.2,
    ),
    (("gruta-meio-dia", LUGARES[4].1, LUGARES[4].2), 12.0),
    (
        ("gruta-entardecer", [-9.8, 1.62, -13.6], [318.0, 0.0]),
        17.2,
    ),
    (("gruta-noite", LUGARES[4].1, LUGARES[4].2), 0.0),
];

/// As horas em que a luz troca de lado. Ao meio-dia e à meia-noite, ela passa de uma parede
/// para a oposta. Às seis e às dezoito, o sol e a lua trocam de lugar.
const VIRADAS: [f64; 4] = [0.0, 6.0, 12.0, 18.0];

pub fn olhar(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    let cena = Cena::montar(&mut bancada, &malha::montar(&terreno::montar()))?;
    fotografar(&mut bancada, &cena, pasta)?;
    medir_tremor(&mut bancada, &cena, &pasta.join("tremor.csv"))?;
    medir_viradas(&mut bancada, &cena, &pasta.join("viradas.csv"))
}

/// Cada momento do dia com tudo ligado, a manhã sem a luz e os fachos ligados e desligados.
fn fotografar(bancada: &mut Bancada, cena: &Cena, pasta: &Path) -> Resultado<()> {
    let mut fotografar = |nome: String, lugar, hora, partes| {
        bancada.desenhar(&cena.faces, &cena.ver_de(lugar, hora, partes))?;
        let arquivo = pasta.join(nome + ".png");
        guardar_foto(&arquivo, (1920, 1080), &bancada.fotografar()?)
    };
    for lugar in LUGARES {
        for (hora, nome) in MOMENTOS {
            fotografar(
                format!("dia-{}-{nome}", lugar.0),
                lugar,
                hora,
                Partes::TODAS,
            )?;
        }
        let nome = format!("dia-{}-sem-luz", lugar.0);
        fotografar(nome, lugar, 9.0, Partes::NENHUMA)?;
    }
    for (lugar, hora) in FACHOS {
        for (rotulo, partes) in [("com", Partes::TODAS), ("sem", SEM_FACHOS)] {
            fotografar(format!("fachos-{}-{rotulo}", lugar.0), lugar, hora, partes)?;
        }
    }
    Ok(())
}

pub fn guardar_foto(arquivo: &Path, (largura, altura): (u32, u32), pixels: &[u8]) -> Resultado<()> {
    let destino = BufWriter::new(fs::File::create(arquivo)?);
    let mut imagem = png::Encoder::new(destino, largura, altura);
    imagem.set_color(png::ColorType::Rgb);
    imagem.set_depth(png::BitDepth::Eight);
    imagem.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    imagem.write_header()?.write_image_data(pixels)?;
    Ok(())
}

fn medir_tremor(bancada: &mut Bancada, cena: &Cena, arquivo: &Path) -> Resultado<()> {
    let variantes = [("sem fachos", SEM_FACHOS), ("tudo", Partes::TODAS)];
    let mut linhas = String::from(
        "# em cada milhão de pixels, por quadro\nmovimento;lugar;hora;variante;mudam;tremem;vão e voltam\n",
    );
    for movimento in MOVIMENTOS {
        for lugar in LUGARES {
            for hora in [9.0, 17.2] {
                for (rotulo, partes) in variantes {
                    let mut fotos = Vec::new();
                    // Um relógio só para a sequência toda, como no jogo.
                    let mut dia = Dia::em(hora);
                    if movimento.sol {
                        dia.andar_ou_parar();
                    }
                    for passo in 0..PASSOS {
                        let passo = passo as f64;
                        let mut lugar = andar(lugar, movimento.blocos * passo);
                        lugar.2[0] += movimento.graus * passo;
                        let vista = cena.ver_com(lugar, dia.iluminar(), partes);
                        bancada.desenhar(&cena.faces, &vista)?;
                        fotos.push(bancada.fotografar()?);
                        dia.avancar(Duration::from_secs_f64(movimento.segundos));
                    }
                    let (mudam, tremem) = contar_tremor(&fotos);
                    let vaivem = contar_vaivem(&fotos);
                    writeln!(
                        linhas,
                        "{};{};{hora};{rotulo};{mudam:.1};{tremem:.1};{vaivem:.1}",
                        movimento.nome, lugar.0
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
fn medir_viradas(bancada: &mut Bancada, cena: &Cena, arquivo: &Path) -> Resultado<()> {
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
                    // Só o sol muda. O vento fica onde estava.
                    let mut luz = Dia::em(hora).iluminar();
                    luz.vento = 0.0;
                    bancada.desenhar(&cena.faces, &cena.ver_com(lugar, luz, partes))?;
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
    let contar = |tres: &[Vec<u8>]| {
        let [antes, durante, depois] = [0, 1, 2].map(|foto| tres[foto].as_chunks().0);
        let (mut mudam, mut tremem) = (0_u32, 0_u32);
        for ((antes, durante), depois) in antes.iter().zip(durante).zip(depois) {
            let mudou = medir_diferenca(antes, durante) >= A_VISTA;
            mudam += u32::from(mudou);
            tremem += u32::from(mudou && medir_diferenca(antes, depois) < 4);
        }
        (mudam, tremem)
    };
    let contados = dividir(fotos.windows(3), contar);
    let vistos = (contados.len() * fotos[0].len() / 3) as f64;
    let por_milhao = |quantos: u32| f64::from(quantos) * 1e6 / vistos;
    (
        por_milhao(contados.iter().map(|(mudam, _)| mudam).sum()),
        por_milhao(contados.iter().map(|(_, tremem)| tremem).sum()),
    )
}

/// Quantos pixels clareiam e escurecem de novo ao longo de todas as fotos, mesmo devagar. A
/// soma das mudanças passa de longe do que mudou entre a primeira e a última.
fn contar_vaivem(fotos: &[Vec<u8>]) -> f64 {
    let (primeira, ultima) = (&fotos[0], &fotos[fotos.len() - 1]);
    let contar = |pedaco: usize| {
        (pedaco..primeira.len().min(pedaco + PEDACO))
            .skip(1)
            .step_by(3)
            .filter(|cor| {
                let caminho: u32 = fotos
                    .windows(2)
                    .map(|dois| u32::from(dois[0][*cor].abs_diff(dois[1][*cor])))
                    .sum();
                caminho - u32::from(primeira[*cor].abs_diff(ultima[*cor])) >= 16
            })
            .count()
    };
    let quantos: usize = dividir((0..primeira.len()).step_by(PEDACO), contar)
        .iter()
        .sum();
    quantos as f64 * 3e6 / primeira.len() as f64
}

/// Quantos números de uma foto cada núcleo olha por vez. Cabe um número exato de pixels.
const PEDACO: usize = 3 << 17;

/// Faz uma conta por item, cada uma em um núcleo do processador.
fn dividir<Item: Send, Conta: Send>(
    itens: impl Iterator<Item = Item>,
    contar: impl Fn(Item) -> Conta + Copy + Send,
) -> Vec<Conta> {
    thread::scope(|nucleos| {
        let contas: Vec<_> = itens
            .map(|item| nucleos.spawn(move || contar(item)))
            .collect();
        contas
            .into_iter()
            .map(|conta| conta.join().expect("a conta não falha"))
            .collect()
    })
}
