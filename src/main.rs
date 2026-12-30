mod abrigo;
mod ajustes;
mod animacao;
mod caixa;
mod camera;
mod colisao;
mod comandos;
mod contador;
mod controle;
mod corpo;
mod dia;
mod embalo;
mod enquadramento;
mod janela;
mod malha;
mod medicao;
mod mola;
mod mouse;
mod mundo;
mod painel;
mod partes;
mod partida;
mod pisada;
mod postura;
mod quinas;
mod relogio;
mod som;
mod terreno;
mod texturas;
mod video;
mod vulto;

use std::{error::Error, process::ExitCode};

pub type Resultado<T> = Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    let argumentos: Vec<_> = std::env::args().skip(1).collect();
    let resultado = match argumentos.as_slice() {
        [modo, pasta] if modo == "medir" => medicao::medir(pasta),
        [modo, pasta] if modo == "olhar" => medicao::olhar(pasta),
        [modo, pasta] if modo == "filmar" => medicao::filmar(pasta),
        [modo, pasta] if modo == "controlar" => medicao::medir_controle(pasta),
        [modo, pasta] if modo == "responder" => janela::medir_resposta(pasta, false),
        [modo, pasta] if modo == "responder-tela" => janela::medir_resposta(pasta, true),
        _ => janela::abrir(),
    };
    if let Err(erro) = resultado {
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
