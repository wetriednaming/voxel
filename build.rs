//! Traduz os shaders para a placa de vídeo. Um erro neles para a compilação, e não
//! o jogo aberto, e ninguém precisa do Vulkan SDK para compilar.

use std::{env, error::Error, fs, path::Path};

use naga::{
    back::spv,
    front::wgsl,
    valid::{Capabilities, ValidationFlags, Validator},
};

const SHADERS: [&str; 1] = ["blocos"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    for nome in SHADERS {
        traduzir(nome)?;
    }
    Ok(())
}

fn traduzir(nome: &str) -> Result<(), Box<dyn Error>> {
    let origem = format!("src/video/{nome}.wgsl");
    println!("cargo::rerun-if-changed={origem}");
    let texto = fs::read_to_string(&origem)?;
    let modulo =
        wgsl::parse_str(&texto).map_err(|erro| erro.emit_to_string_with_path(&texto, &origem))?;
    let analise = Validator::new(ValidationFlags::all(), Capabilities::IMMEDIATES)
        .validate(&modulo)
        .map_err(|erro| erro.emit_to_string_with_path(&texto, &origem))?;
    let opcoes = spv::Options {
        lang_version: (1, 6),
        // A câmera já entrega o Y da tela no sentido do Vulkan.
        flags: spv::WriterFlags::empty(),
        ..spv::Options::default()
    };
    let palavras = spv::write_vec(&modulo, &analise, &opcoes, None)?;
    let bytes: Vec<u8> = palavras.iter().flat_map(|p| p.to_ne_bytes()).collect();
    let destino = Path::new(&env::var("OUT_DIR")?).join(format!("{nome}.spv"));
    fs::write(destino, bytes)?;
    Ok(())
}
