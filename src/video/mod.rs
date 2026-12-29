//! Tudo o que fala com a placa de vídeo. O resto do jogo só conhece o `Video`.

mod cadeia;
mod instancia;
mod placa;
mod quadro;
mod recursos;
mod superficie;
mod validacao;

use std::{mem, rc::Rc, sync::Arc};

use ash::vk;
use winit::{raw_window_handle::HasDisplayHandle, window::Window};

use crate::Resultado;
use cadeia::Cadeia;
use instancia::Instancia;
use placa::{Placa, pode_destruir};
use quadro::Quadro;
use superficie::Superficie;

pub use validacao::contar_erros_de_validacao;

/// Cada quadro a mais na fila atrasa a resposta do mouse. Com dois, o processador
/// prepara um quadro enquanto a placa desenha o outro.
const QUADROS_NA_FILA: usize = 2;

pub struct Video {
    quadros: Vec<Quadro>,
    atual: usize,
    cadeia: Option<Cadeia>,
    precisa_refazer: bool,
    placa: Rc<Placa>,
    superficie: Rc<Superficie>,
    janela: Arc<Window>,
}

impl Video {
    pub fn criar(janela: Arc<Window>) -> Resultado<Self> {
        let instancia = Rc::new(Instancia::criar(janela.display_handle()?.as_raw())?);
        let superficie = Rc::new(Superficie::criar(&instancia, Arc::clone(&janela))?);
        let placa = Rc::new(Placa::escolher(&instancia, &superficie)?);
        let quadros = (0..QUADROS_NA_FILA)
            .map(|_| Quadro::criar(&placa))
            .collect::<Resultado<_>>()?;
        Ok(Self {
            quadros,
            atual: 0,
            cadeia: None,
            precisa_refazer: true,
            placa,
            superficie,
            janela,
        })
    }

    /// As imagens são refeitas no próximo desenho, e não a cada aviso, porque
    /// arrastar a borda da janela manda muitos avisos seguidos.
    pub fn mudar_tamanho(&mut self) {
        self.precisa_refazer = true;
    }

    /// Desenha um quadro. Não faz nada enquanto a janela está minimizada.
    pub fn desenhar(&mut self) -> Resultado<()> {
        if self.precisa_refazer {
            self.refazer_cadeia()?;
        }
        if self.precisa_refazer {
            return Ok(());
        }
        let Some(cadeia) = &self.cadeia else {
            return Ok(());
        };
        let quadro = &self.quadros[self.atual];
        quadro.esperar()?;
        let Some(imagem) = cadeia.pedir_imagem(quadro.imagem_pronta.alca)? else {
            self.precisa_refazer = true;
            return Ok(());
        };
        quadro.enviar(&cadeia.imagens[imagem as usize], cadeia.tamanho)?;
        self.precisa_refazer = !cadeia.mostrar(imagem)?;
        self.atual = (self.atual + 1) % self.quadros.len();
        Ok(())
    }

    fn refazer_cadeia(&mut self) -> Resultado<()> {
        self.placa.esperar_parar()?;
        let janela = self.janela.inner_size();
        let pedido = vk::Extent2D {
            width: janela.width,
            height: janela.height,
        };
        let nova = Cadeia::criar(&self.placa, &self.superficie, pedido, self.cadeia.as_ref())?;
        self.precisa_refazer = nova.is_none();
        // Minimizada, a janela continua presa à cadeia atual. Ela só pode sair
        // depois que a nova tomar o lugar dela, ou a janela não aceita outra.
        if nova.is_some() {
            self.cadeia = nova;
        }
        Ok(())
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        // Nada pode ser destruído enquanto a placa ainda usa.
        if !pode_destruir(self.placa.esperar_parar()) {
            eprintln!("A placa de vídeo não terminou o trabalho antes de o jogo fechar.");
            mem::forget(mem::take(&mut self.quadros));
            mem::forget(self.cadeia.take());
        }
    }
}
