use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

use crate::{Resultado, video::Video};

/// Abre a janela e só devolve quando ela fecha.
pub fn abrir() -> Resultado<()> {
    let ciclo = EventLoop::new()?;
    let mut jogo = Jogo::default();
    ciclo.run_app(&mut jogo)?;
    jogo.falha.map_or(Ok(()), Err)
}

#[derive(Default)]
struct Jogo {
    video: Option<Video>,
    janela: Option<Arc<Window>>,
    falha: Option<Box<dyn std::error::Error>>,
}

impl Jogo {
    fn preparar(&mut self, ciclo: &ActiveEventLoop) -> Resultado<()> {
        let atributos = Window::default_attributes()
            .with_title("Voxel")
            .with_inner_size(LogicalSize::new(1280, 720));
        let janela = Arc::new(ciclo.create_window(atributos)?);
        self.video = Some(Video::criar(Arc::clone(&janela))?);
        self.janela = Some(janela);
        Ok(())
    }

    fn fechar_se_falhou(&mut self, ciclo: &ActiveEventLoop, resultado: Resultado<()>) {
        if let Err(erro) = resultado {
            self.falha = Some(erro);
            ciclo.exit();
        }
    }
}

impl ApplicationHandler for Jogo {
    fn resumed(&mut self, ciclo: &ActiveEventLoop) {
        if self.janela.is_none() {
            let resultado = self.preparar(ciclo);
            self.fechar_se_falhou(ciclo, resultado);
        }
    }

    fn window_event(&mut self, ciclo: &ActiveEventLoop, _: WindowId, evento: WindowEvent) {
        let Some(video) = &mut self.video else { return };
        match evento {
            WindowEvent::CloseRequested => ciclo.exit(),
            WindowEvent::Resized(tamanho) => {
                video.mudar_tamanho();
                ciclo.set_control_flow(escolher_ritmo(tamanho));
            }
            WindowEvent::RedrawRequested => {
                let resultado = video.desenhar();
                self.fechar_se_falhou(ciclo, resultado);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(janela) = &self.janela
            && esta_visivel(janela.inner_size())
        {
            janela.request_redraw();
        }
    }
}

/// No Windows, a janela minimizada tem tamanho zero.
fn esta_visivel(tamanho: PhysicalSize<u32>) -> bool {
    tamanho.width > 0 && tamanho.height > 0
}

fn escolher_ritmo(tamanho: PhysicalSize<u32>) -> ControlFlow {
    if esta_visivel(tamanho) {
        ControlFlow::Poll
    } else {
        ControlFlow::Wait
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn janela_minimizada_nao_gasta_o_processador() {
        assert_eq!(escolher_ritmo(PhysicalSize::new(0, 0)), ControlFlow::Wait);
        assert_eq!(
            escolher_ritmo(PhysicalSize::new(1280, 720)),
            ControlFlow::Poll
        );
    }
}
