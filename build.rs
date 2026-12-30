//! Traduz os shaders e abre as texturas para a placa de vídeo. Um erro neles para a compilação, e não
//! o jogo aberto, e ninguém precisa do Vulkan SDK para compilar.

use std::{env, error::Error, fs, io::BufReader, path::Path};

use naga::{
    back::spv,
    front::wgsl,
    valid::{Capabilities, ValidationFlags, Validator},
};

include!("src/texturas/lista.rs");
include!("src/partes/quantas.rs");

const PAINEL: &str = "src/video/painel.wgsl";
const LUZ: &str = "src/video/luz.wgsl";
const AR: &str = "src/video/ar.wgsl";
/// O que os dois de cima têm em comum.
const SOL: &str = "src/video/sol.wgsl";

/// As partes de `luz.wgsl`. A ordem é a dos bits do número de cada variante.
const CHAVES: [&str; PARTES] = ["TEM_QUINAS", "TEM_SOMBRA", "TEM_COR", "TEM_FACHOS"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    for shader in [PAINEL, LUZ, AR, SOL] {
        println!("cargo::rerun-if-changed={shader}");
    }
    traduzir(&fs::read_to_string(PAINEL)?, PAINEL, "painel")?;
    let sol = fs::read_to_string(SOL)?;
    traduzir(&(fs::read_to_string(AR)? + &sol), AR, "ar")?;
    traduzir_variantes(&(fs::read_to_string(LUZ)? + &sol))?;
    juntar_texturas()
}

/// Guarda os pixels de todas as texturas em um arquivo só, na ordem da lista. Assim o
/// jogo não precisa saber abrir PNG.
fn juntar_texturas() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=src/texturas/lista.rs");
    let mut pixels = Vec::new();
    for textura in TEXTURAS {
        let origem = format!("texturas/{textura}.png");
        println!("cargo::rerun-if-changed={origem}");
        pixels.extend(abrir_textura(&origem).map_err(|erro| format!("{origem}: {erro}"))?);
    }
    fs::write(
        Path::new(&env::var("OUT_DIR")?).join("texturas.bin"),
        pixels,
    )?;
    Ok(())
}

/// Devolve vermelho, verde, azul e opacidade de cada pixel.
fn abrir_textura(origem: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut leitura = png::Decoder::new(BufReader::new(fs::File::open(origem)?));
    leitura.set_transformations(png::Transformations::normalize_to_color8());
    let mut leitura = leitura.read_info()?;
    let tamanho = leitura
        .output_buffer_size()
        .ok_or("a imagem é grande demais")?;
    let mut pixels = vec![0; tamanho];
    let quadro = leitura.next_frame(&mut pixels)?;
    if (quadro.width, quadro.height, quadro.color_type) != (16, 16, png::ColorType::Rgb) {
        return Err("a textura precisa ter 16 × 16 pixels coloridos, sem transparência".into());
    }
    Ok(pixels
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|[vermelho, verde, azul]| [*vermelho, *verde, *azul, 255])
        .collect())
}

fn traduzir_variantes(texto: &str) -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=src/partes/quantas.rs");
    for numero in 0..1 << PARTES {
        let mut variante = texto.to_owned();
        for (parte, chave) in CHAVES.iter().enumerate() {
            let liga = numero >> parte & 1 == 1;
            let desligada = format!("const {chave} = false;");
            if !variante.contains(&desligada) {
                return Err(format!("{LUZ} não tem a linha `{desligada}`").into());
            }
            variante = variante.replace(&desligada, &format!("const {chave} = {liga};"));
        }
        traduzir(&variante, LUZ, &format!("luz-{numero}"))?;
    }
    Ok(())
}

fn traduzir(texto: &str, origem: &str, nome: &str) -> Result<(), Box<dyn Error>> {
    let modulo =
        wgsl::parse_str(texto).map_err(|erro| erro.emit_to_string_with_path(texto, origem))?;
    let analise = Validator::new(ValidationFlags::all(), Capabilities::IMMEDIATES)
        .validate(&modulo)
        .map_err(|erro| erro.emit_to_string_with_path(texto, origem))?;
    let opcoes = spv::Options {
        lang_version: (1, 6),
        // A câmera já entrega o Y da tela no sentido do Vulkan.
        flags: spv::WriterFlags::empty(),
        // Todo laço daqui tem fim, e nenhum lê a memória do grupo antes de escrever nela.
        force_loop_bounding: false,
        zero_initialize_workgroup_memory: spv::ZeroInitializeWorkgroupMemoryMode::None,
        ..spv::Options::default()
    };
    let palavras = spv::write_vec(&modulo, &analise, &opcoes, None)?;
    let bytes: Vec<u8> = palavras.iter().flat_map(|p| p.to_ne_bytes()).collect();
    let destino = Path::new(&env::var("OUT_DIR")?).join(format!("{nome}.spv"));
    fs::write(destino, bytes)?;
    Ok(())
}
