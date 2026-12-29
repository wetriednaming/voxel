use winit::{
    dpi::PhysicalPosition,
    error::ExternalError,
    window::{CursorGrabMode, Window},
};

/// O que o mouse precisa da janela.
pub trait Area {
    /// Diz se um clique no centro da janela cairia no jogo.
    fn pode_prender(&self) -> bool;
    /// A trava segura o mouse onde ele está. Fora da janela, o clique seguinte cairia
    /// em outro programa, e por isso ele vai antes para o centro.
    fn travar_no_centro(&self) -> Result<(), ExternalError>;
    fn destravar(&self) -> Result<(), ExternalError>;
}

impl Area for Window {
    fn pode_prender(&self) -> bool {
        let tamanho = self.inner_size();
        self.has_focus() && tamanho.width > 0 && tamanho.height > 0
    }

    fn travar_no_centro(&self) -> Result<(), ExternalError> {
        let tamanho = self.inner_size();
        self.set_cursor_position(PhysicalPosition::new(tamanho.width / 2, tamanho.height / 2))?;
        self.set_cursor_grab(CursorGrabMode::Locked)
            .or_else(|_| self.set_cursor_grab(CursorGrabMode::Confined))?;
        self.set_cursor_visible(false);
        Ok(())
    }

    fn destravar(&self) -> Result<(), ExternalError> {
        self.set_cursor_visible(true);
        self.set_cursor_grab(CursorGrabMode::None)
    }
}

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
    pub fn prender_na_abertura(&mut self, janela: &impl Area) {
        if !self.ja_foi_preso {
            self.prender(janela);
        }
    }

    pub fn prender(&mut self, janela: &impl Area) {
        if self.esta_preso {
            return;
        }
        if let Err(erro) = janela.travar_no_centro() {
            eprintln!(
                "O mouse não ficou preso na janela: {erro}. Clique nela para tentar de novo."
            );
            return;
        }
        self.esta_preso = true;
        self.ja_foi_preso = true;
    }

    /// A trava fica em um ponto da tela, e não da janela. Precisa ser chamada sempre
    /// que a janela muda de lugar ou de tamanho, ou o mouse sobra do lado de fora.
    pub fn acompanhar(&mut self, janela: &impl Area) {
        if !self.esta_preso {
            return;
        }
        self.soltar(janela);
        if janela.pode_prender() {
            self.prender(janela);
        }
    }

    pub fn soltar(&mut self, janela: &impl Area) {
        if !self.esta_preso {
            return;
        }
        self.esta_preso = false;
        if let Err(erro) = janela.destravar() {
            eprintln!("O mouse não se soltou da janela: {erro}. Troque de janela com Alt+Tab.");
        }
    }

    pub fn esta_preso(&self) -> bool {
        self.esta_preso
    }
}

#[cfg(test)]
mod testes {
    use std::cell::Cell;

    use super::*;

    /// Uma janela de mentira, com o centro e a trava em pontos da tela.
    struct Janela {
        centro: Cell<i32>,
        trava: Cell<Option<i32>>,
        pode_prender: Cell<bool>,
        falha: Cell<bool>,
    }

    impl Area for Janela {
        fn pode_prender(&self) -> bool {
            self.pode_prender.get()
        }

        fn travar_no_centro(&self) -> Result<(), ExternalError> {
            if self.falha.get() {
                return Err(ExternalError::Ignored);
            }
            self.trava.set(Some(self.centro.get()));
            Ok(())
        }

        fn destravar(&self) -> Result<(), ExternalError> {
            self.trava.set(None);
            Ok(())
        }
    }

    fn prender_no_ponto(centro: i32) -> (Mouse, Janela) {
        let janela = Janela {
            centro: Cell::new(centro),
            trava: Cell::new(None),
            pode_prender: Cell::new(true),
            falha: Cell::new(false),
        };
        let mut mouse = Mouse::default();
        mouse.prender(&janela);
        (mouse, janela)
    }

    #[test]
    fn a_trava_vai_junto_quando_a_janela_muda() {
        let (mut mouse, janela) = prender_no_ponto(912);
        janela.centro.set(232);
        mouse.acompanhar(&janela);
        assert_eq!((mouse.esta_preso(), janela.trava.get()), (true, Some(232)));
    }

    #[test]
    fn mudar_a_janela_nao_prende_o_mouse_solto() {
        let (mut mouse, janela) = prender_no_ponto(912);
        mouse.soltar(&janela);
        mouse.acompanhar(&janela);
        assert_eq!((mouse.esta_preso(), janela.trava.get()), (false, None));
    }

    #[test]
    fn a_janela_sem_foco_ou_minimizada_solta_o_mouse() {
        let (mut mouse, janela) = prender_no_ponto(912);
        janela.pode_prender.set(false);
        mouse.acompanhar(&janela);
        assert_eq!((mouse.esta_preso(), janela.trava.get()), (false, None));
    }

    #[test]
    fn a_trava_que_falha_deixa_o_mouse_livre() {
        let (mut mouse, janela) = prender_no_ponto(912);
        janela.falha.set(true);
        mouse.acompanhar(&janela);
        assert_eq!((mouse.esta_preso(), janela.trava.get()), (false, None));
    }
}
