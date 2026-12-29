use winit::{
    dpi::PhysicalPosition,
    error::ExternalError,
    window::{CursorGrabMode, Window},
};

/// Diz se o mouse está preso no jogo. Solto, ele não gira a câmera: é isso que
/// evita o tranco na volta, porque o caminho feito fora da janela não conta.
#[derive(Default)]
pub struct Mouse {
    esta_preso: bool,
    ja_foi_preso: bool,
}

impl Mouse {
    /// O jogo abre com o mouse preso. Depois disso, quem prende é o clique, ou não
    /// daria para arrastar a janela pela barra de cima.
    pub fn prender_na_abertura(&mut self, janela: &Window) {
        if !self.ja_foi_preso {
            self.prender(janela);
        }
    }

    pub fn prender(&mut self, janela: &Window) {
        if self.esta_preso {
            return;
        }
        let travado = levar_ao_centro(janela).and_then(|()| {
            janela
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| janela.set_cursor_grab(CursorGrabMode::Confined))
        });
        if let Err(erro) = travado {
            eprintln!(
                "O mouse não ficou preso na janela: {erro}. Clique nela para tentar de novo."
            );
            return;
        }
        janela.set_cursor_visible(false);
        self.esta_preso = true;
        self.ja_foi_preso = true;
    }

    pub fn soltar(&mut self, janela: &Window) {
        if !self.esta_preso {
            return;
        }
        self.esta_preso = false;
        janela.set_cursor_visible(true);
        if let Err(erro) = janela.set_cursor_grab(CursorGrabMode::None) {
            eprintln!("O mouse não se soltou da janela: {erro}. Troque de janela com Alt+Tab.");
        }
    }

    pub fn esta_preso(&self) -> bool {
        self.esta_preso
    }
}

/// A trava segura o mouse onde ele está. Fora da janela, o clique seguinte cairia em
/// outro programa.
fn levar_ao_centro(janela: &Window) -> Result<(), ExternalError> {
    let tamanho = janela.inner_size();
    janela.set_cursor_position(PhysicalPosition::new(tamanho.width / 2, tamanho.height / 2))
}
