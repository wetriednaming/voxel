//! Compara o desenho de hoje com cada parte da luz, no terreno de teste. Roda com
//! `cargo run --release -- medir PASTA`, sem mostrar nenhuma janela.

mod quinas;
mod variantes {
    include!("medicao/variantes.rs");
}

use std::{
    fmt::Write as _,
    fs,
    io::BufWriter,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use glam::DVec3;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

use crate::{
    Resultado,
    ajustes::Ajustes,
    camera::Camera,
    malha::{self, Retangulo},
    mundo::{MAIOR, MENOR, Mundo},
    terreno,
    video::medicao::{Bancada, Faces, LADO_DO_MAPA, MAPAS, Pedido, Tempos},
};
pub use quinas::FaceComQuinas;
pub use variantes::VARIANTES;

/// Nome, olhos, e para onde olham, em graus: à direita do norte e para baixo.
const LUGARES: [(&str, [f64; 3], [f64; 2]); 4] = [
    ("nascimento", [0.5, 1.62, 0.5], [0.0, 0.0]),
    ("bosque", [3.5, 1.62, -4.5], [48.0, 4.0]),
    ("ponte", [-6.5, 4.62, -5.5], [28.0, 12.0]),
    ("alto", [-24.0, 17.0, 14.0], [42.0, 22.0]),
];

/// Para onde fica o sol: a sudeste, 37 graus acima do horizonte.
const SOL: DVec3 = DVec3::new(0.6, 0.5, 0.3);

/// A tela do Arthur, com 1920 × 1080, e uma com o quádruplo de pixels.
const TAMANHOS: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

/// O mesmo número de `blocos.wgsl`.
const ALCANCE: i32 = 160;

/// Em cada volta, todas as variantes rodam uma vez. Assim um programa que pese no meio
/// da medição pesa em todas.
const VOLTAS: usize = if SO_CONFERE { 1 } else { 5 };
const QUADROS: usize = if SO_CONFERE { 2 } else { 150 };
/// Os primeiros quadros de cada vez pegam a placa ainda acordando.
const AQUECIMENTO: usize = if SO_CONFERE { 1 } else { 30 };
/// Com a validação ligada, a medição só procura erros: um lugar e poucos quadros bastam.
const SO_CONFERE: bool = cfg!(debug_assertions);

const VEZES_DA_MALHA: usize = if SO_CONFERE { 1 } else { 41 };

pub fn medir(pasta: &str) -> Resultado<()> {
    fs::create_dir_all(pasta)?;
    let ciclo = EventLoop::new()?;
    let mut roteiro = Roteiro {
        pasta: pasta.to_owned(),
        resultado: Ok(()),
    };
    ciclo.run_app(&mut roteiro)?;
    roteiro.resultado
}

struct Roteiro {
    pasta: String,
    resultado: Resultado<()>,
}

impl ApplicationHandler for Roteiro {
    fn resumed(&mut self, ciclo: &ActiveEventLoop) {
        self.resultado = rodar(ciclo, Path::new(&self.pasta));
        ciclo.exit();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

fn rodar(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let atributos = Window::default_attributes().with_visible(false);
    let janela = Arc::new(ciclo.create_window(atributos)?);
    let mut bancada = Bancada::criar(&janela)?;
    let mundo = terreno::montar();
    let faces = malha::montar(&mundo);
    medir_malha(&mundo, &pasta.join("malha.csv"))?;

    let mut linhas = format!(
        "# {}; {MAPAS} mapas de sombra de {LADO_DO_MAPA}; até {ALCANCE} blocos; {} quadros por linha\n\
         terreno;faces;largura;altura;lugar;variante;mapa perto;mapa meio;mapa longe;desenho;\
         total mediana;total p99\n",
        bancada.descrever_placa(),
        VOLTAS * QUADROS,
    );
    for (terreno, repete) in [("teste", false), ("cheio", true)] {
        let quantos = if SO_CONFERE { 1 } else { LUGARES.len() };
        for (nome, olhos, giro) in LUGARES.into_iter().take(quantos) {
            let olhos = DVec3::from_array(olhos);
            let desenhadas = if repete {
                repetir(&faces, olhos)
            } else {
                faces.clone()
            };
            let com_quinas = quinas::medir(&mundo, &faces);
            let com_quinas = if repete {
                repetir_quinas(&com_quinas, olhos)
            } else {
                com_quinas
            };
            let guardadas = bancada.guardar(&desenhadas, &com_quinas)?;
            for (largura, altura) in TAMANHOS {
                bancada.mudar_tamanho(largura, altura)?;
                let mut camera = Camera::default();
                camera.girar((giro[0], giro[1]), 1.0);
                let campo = Ajustes::default().campo_em_radianos();
                let pedir = |variante| Pedido {
                    olhos,
                    visao: camera.calcular_visao(campo, largura as f32 / altura as f32),
                    sol: SOL,
                    variante,
                };
                let variantes = || std::iter::once(None).chain((0..VARIANTES.len()).map(Some));
                let mut medidas = vec![Vec::new(); VARIANTES.len() + 1];
                for _ in 0..VOLTAS {
                    for (variante, medida) in variantes().zip(&mut medidas) {
                        let pedido = pedir(variante);
                        for _ in 0..AQUECIMENTO {
                            bancada.desenhar(&guardadas, &pedido)?;
                        }
                        for _ in 0..QUADROS {
                            medida.push(bancada.desenhar(&guardadas, &pedido)?);
                        }
                    }
                }
                for (variante, medida) in variantes().zip(&medidas) {
                    let rotulo = variante.map_or("hoje", |variante| VARIANTES[variante].0);
                    writeln!(
                        linhas,
                        "{terreno};{};{largura};{altura};{nome};{rotulo};{}",
                        desenhadas.len(),
                        resumir(medida),
                    )?;
                    if altura == TAMANHOS[0].1 {
                        bancada.desenhar(&guardadas, &pedir(variante))?;
                        let arquivo = format!("{terreno}-{nome}-{}.png", rotulo.replace(' ', "-"));
                        guardar_foto(
                            &pasta.join(arquivo),
                            (largura, altura),
                            &bancada.fotografar()?,
                        )?;
                    }
                }
            }
        }
    }
    fs::write(pasta.join("quadros.csv"), linhas)?;
    let quinas = quinas::medir(&mundo, &faces);
    let guardadas = bancada.guardar(&faces, &quinas)?;
    medir_controle(&mut bancada, &guardadas, &pasta.join("controle.csv"))
}

/// Compara os quadros lentos da sombra com os do desenho de hoje em uma imagem enorme, que
/// leva um tempo parecido. Se os dois engasgam igual, a culpa não é da sombra.
fn medir_controle(bancada: &mut Bancada, faces: &Faces, arquivo: &Path) -> Resultado<()> {
    let casos = [
        (None, 3840, 2160),
        (None, 7680, 4320),
        (Some(3), 1920, 1080),
        (Some(3), 3840, 2160),
    ];
    let (_, olhos, giro) = LUGARES[0];
    let mut camera = Camera::default();
    camera.girar((giro[0], giro[1]), 1.0);
    let mut linhas = String::from(
        "# quadro lento: o que passa da mediana mais 0,5 ms\n\
         variante;largura;altura;quadros;mediana;p99;maior;lentos em %;excesso mediano dos lentos\n",
    );
    for (variante, largura, altura) in casos {
        bancada.mudar_tamanho(largura, altura)?;
        let campo = Ajustes::default().campo_em_radianos();
        let pedido = Pedido {
            olhos: DVec3::from_array(olhos),
            visao: camera.calcular_visao(campo, 16.0 / 9.0),
            sol: SOL,
            variante,
        };
        let mut tempos = Vec::new();
        for quadro in 0..QUADROS * 20 {
            let medida = bancada.desenhar(faces, &pedido)?;
            if quadro >= QUADROS {
                tempos.push(somar(&medida));
            }
        }
        tempos.sort_by(f64::total_cmp);
        let achar = |parte: f64| tempos[((tempos.len() - 1) as f64 * parte) as usize];
        let mediana = achar(0.5);
        let lentos = &tempos[tempos.partition_point(|tempo| *tempo <= mediana + 0.5)..];
        let excesso = lentos
            .get(lentos.len() / 2)
            .map_or(0.0, |lento| lento - mediana);
        writeln!(
            linhas,
            "{};{largura};{altura};{};{mediana:.4};{:.4};{:.4};{:.2};{excesso:.4}",
            variante.map_or("hoje", |variante| VARIANTES[variante].0),
            tempos.len(),
            achar(0.99),
            achar(1.0),
            lentos.len() as f64 * 100.0 / tempos.len() as f64,
        )?;
    }
    fs::write(arquivo, linhas)?;
    Ok(())
}

fn somar(tempos: &Tempos) -> f64 {
    tempos.mapas.iter().sum::<f64>() + tempos.desenho
}

/// O terreno de teste repetido até onde a neblina fecha, no lugar do chão liso de fora.
fn repetir(faces: &[Retangulo], olhos: DVec3) -> Vec<Retangulo> {
    let area = MAIOR - MENOR;
    let vezes = -2..=2;
    vezes
        .clone()
        .flat_map(|x| vezes.clone().map(move |z| [x * area.x, z * area.z]))
        .flat_map(|[x, z]| {
            faces
                .iter()
                .filter(|face| face.tamanho == [1, 1])
                .map(move |face| {
                    let [de_x, y, de_z] = face.canto;
                    Retangulo {
                        canto: [de_x + x, y, de_z + z],
                        ..*face
                    }
                })
        })
        .filter(|face| esta_no_alcance(face, olhos))
        .collect()
}

fn repetir_quinas(faces: &[FaceComQuinas], olhos: DVec3) -> Vec<FaceComQuinas> {
    let area = MAIOR - MENOR;
    let mut todas = Vec::new();
    for x in -2..=2 {
        for z in -2..=2 {
            for medida in faces.iter().filter(|medida| medida.face.tamanho == [1, 1]) {
                let mut medida = *medida;
                medida.face.canto[0] += x * area.x;
                medida.face.canto[2] += z * area.z;
                if esta_no_alcance(&medida.face, olhos) {
                    todas.push(medida);
                }
            }
        }
    }
    todas
}

fn esta_no_alcance(face: &Retangulo, olhos: DVec3) -> bool {
    let [x, _, z] = face.canto;
    let (x, z) = (f64::from(x) - olhos.x, f64::from(z) - olhos.z);
    x.hypot(z) < f64::from(ALCANCE)
}

/// O tempo de montar as faces do mundo inteiro, com e sem a luz dos cantos.
fn medir_malha(mundo: &Mundo, arquivo: &Path) -> Resultado<()> {
    let (mut sem, mut com) = (Vec::new(), Vec::new());
    let mut quantas = 0;
    for _ in 0..VEZES_DA_MALHA {
        let inicio = Instant::now();
        let faces = malha::montar(mundo);
        sem.push(inicio.elapsed());
        let medidas = quinas::medir(mundo, &faces);
        com.push(inicio.elapsed());
        quantas = medidas.len();
    }
    let em_ms = |tempos: &mut Vec<Duration>| {
        tempos.sort();
        tempos[tempos.len() / 2].as_secs_f64() * 1e3
    };
    let texto = format!(
        "# mediana de {VEZES_DA_MALHA} vezes, em milissegundos, em um núcleo\n\
         malha;faces;bytes por face;tempo\n\
         hoje;{quantas};{};{:.3}\n\
         com quinas;{quantas};{};{:.3}\n",
        size_of::<Retangulo>(),
        em_ms(&mut sem),
        size_of::<FaceComQuinas>(),
        em_ms(&mut com),
    );
    fs::write(arquivo, texto)?;
    Ok(())
}

/// As medianas de cada passada, e a mediana e o percentil 99 da soma.
fn resumir(tempos: &[Tempos]) -> String {
    let achar = |parte: f64, ler: &dyn Fn(&Tempos) -> f64| {
        let mut valores: Vec<_> = tempos.iter().map(ler).collect();
        valores.sort_by(f64::total_cmp);
        valores[((valores.len() - 1) as f64 * parte) as usize]
    };
    let mut colunas: Vec<_> = (0..MAPAS)
        .map(|mapa| achar(0.5, &|tempos| tempos.mapas[mapa]))
        .collect();
    colunas.push(achar(0.5, &|tempos| tempos.desenho));
    colunas.push(achar(0.5, &somar));
    colunas.push(achar(0.99, &somar));
    let colunas: Vec<_> = colunas.iter().map(|valor| format!("{valor:.4}")).collect();
    colunas.join(";")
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
