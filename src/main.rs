mod ajustes;
mod animacao;
mod camera;
mod colisao;
mod comandos;
mod contador;
mod corpo;
mod janela;
mod malha;
mod mouse;
mod mundo;
mod painel;
mod partida;
mod relogio;
mod terreno;
mod texturas;
mod video;

use std::{error::Error, process::ExitCode};

pub type Resultado<T> = Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    if let Err(erro) = janela::abrir() {
        eprintln!("O jogo fechou porque {erro}.");
        return ExitCode::FAILURE;
    }
    // Um erro de validação costuma aparecer só na placa de outra pessoa.
    // Fechar com falha impede que ele passe sem ninguém ver.
    let erros = video::contar_erros_de_validacao();
    if erros > 0 {
        eprintln!("A validação do Vulkan encontrou {erros} erros. Eles estão nas linhas acima.");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
