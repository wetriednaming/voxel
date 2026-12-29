use std::{rc::Rc, sync::Arc};

use ash::{khr, vk};
use winit::{
    raw_window_handle::{HasDisplayHandle, HasWindowHandle},
    window::Window,
};

use super::instancia::Instancia;
use crate::Resultado;

/// O pedaço da janela em que o Vulkan desenha.
pub struct Superficie {
    pub alca: vk::SurfaceKHR,
    pub api: khr::surface::Instance,
    _instancia: Rc<Instancia>,
    // A janela precisa durar mais que a superfície.
    _janela: Arc<Window>,
}

impl Superficie {
    pub fn criar(instancia: &Rc<Instancia>, janela: Arc<Window>) -> Resultado<Self> {
        // SAFETY: a janela e a instância ficam guardadas junto com a superfície.
        let alca = unsafe {
            ash_window::create_surface(
                &instancia.entrada,
                &instancia.api,
                janela.display_handle()?.as_raw(),
                janela.window_handle()?.as_raw(),
                None,
            )?
        };
        Ok(Self {
            alca,
            api: khr::surface::Instance::new(&instancia.entrada, &instancia.api),
            _instancia: Rc::clone(instancia),
            _janela: janela,
        })
    }
}

impl Drop for Superficie {
    fn drop(&mut self) {
        // SAFETY: a cadeia de imagens guarda um `Rc` da superfície, então já saiu.
        unsafe { self.api.destroy_surface(self.alca, None) };
    }
}
