//! Tudo o que fala com a placa de vídeo. O resto do jogo só conhece o `Video`.

mod blocos;
mod cadeia;
mod envio;
mod instancia;
mod luz;
pub mod medicao;
mod memoria;
mod painel;
mod placa;
mod profundidade;
mod quadro;
mod receita;
mod recursos;
mod superficie;
mod terreno;
mod texturas;
mod validacao;

use std::{mem, rc::Rc, sync::Arc};

use ash::vk;
use glam::{DVec3, Mat4};
use winit::{raw_window_handle::HasDisplayHandle, window::Window};

use crate::{
    Resultado, dia::Iluminacao, malha::Retangulo, painel::Linha, partes::Partes,
    quinas::FaceComQuinas,
};
use blocos::Blocos;
use cadeia::Cadeia;
use instancia::Instancia;
use luz::{Luz, Vista};
use painel::Painel;
use placa::{Placa, pode_destruir};
use quadro::Quadro;
use superficie::Superficie;
use terreno::Terreno;
use texturas::Texturas;

pub use validacao::contar_erros_de_validacao;

/// Cada quadro a mais na fila atrasa a resposta do mouse. Com dois, o processador
/// prepara um quadro enquanto a placa desenha o outro.
const QUADROS_NA_FILA: usize = 2;

/// O que aparece em um quadro.
struct Cena<'a> {
    olhos: DVec3,
    terreno: &'a Terreno,
    texturas: &'a Texturas,
}

pub struct Video {
    quadros: Vec<Quadro>,
    atual: usize,
    cadeia: Option<Cadeia>,
    blocos: Option<Blocos>,
    luz: Option<Luz>,
    painel: Option<Painel>,
    /// Sem nenhuma parte da luz.
    terreno: Option<Terreno>,
    terreno_com_quinas: Option<Terreno>,
    texturas: Option<Texturas>,
    precisa_refazer: bool,
    placa: Rc<Placa>,
    superficie: Rc<Superficie>,
    janela: Arc<Window>,
}

impl Video {
    /// As faces são as do mundo inteiro, e ficam guardadas na placa.
    pub fn criar(
        janela: Arc<Window>,
        faces: &[Retangulo],
        com_quinas: &[FaceComQuinas],
    ) -> Resultado<Self> {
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
            blocos: None,
            luz: None,
            painel: None,
            terreno: Some(Terreno::criar(&placa, faces)?),
            terreno_com_quinas: Some(Terreno::criar(&placa, com_quinas)?),
            texturas: Some(Texturas::criar(&placa)?),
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

    /// Espera a placa ter lugar para mais um quadro. Esperar antes de ler o mouse, e
    /// não depois, faz o quadro sair com o giro mais novo.
    pub fn esperar_a_vez(&self) -> Resultado<()> {
        self.quadros[self.atual].esperar()
    }

    /// Desenha um quadro. Não faz nada enquanto a janela está minimizada.
    ///
    /// `linhas` é o texto por cima do mundo, e pode vir vazio. `calcular_visao` recebe a
    /// largura da imagem dividida pela altura.
    pub fn desenhar(
        &mut self,
        olhos: DVec3,
        (iluminacao, partes): (Iluminacao, Partes),
        linhas: &[Linha],
        calcular_visao: impl FnOnce(f32) -> Mat4,
    ) -> Resultado<()> {
        if self.precisa_refazer {
            self.refazer_cadeia()?;
        }
        if self.precisa_refazer {
            return Ok(());
        }
        let (Some(cadeia), Some(blocos), Some(luz), Some(painel)) =
            (&self.cadeia, &self.blocos, &self.luz, &self.painel)
        else {
            return Ok(());
        };
        let (Some(terreno), Some(com_quinas), Some(texturas)) =
            (&self.terreno, &self.terreno_com_quinas, &self.texturas)
        else {
            return Ok(());
        };
        let cena = Cena {
            olhos,
            terreno,
            texturas,
        };
        let quadro = &self.quadros[self.atual];
        quadro.esperar()?;
        let Some(imagem) = cadeia.pedir_imagem(quadro.imagem_pronta.alca)? else {
            self.precisa_refazer = true;
            return Ok(());
        };
        let tamanho = cadeia.tamanho;
        let visao = calcular_visao(tamanho.width as f32 / tamanho.height as f32);
        let vista = Vista {
            olhos,
            visao,
            iluminacao,
            partes,
        };
        let atual = self.atual;
        // O quadro já esperou, então a placa não lê mais o que este guardou da última vez.
        luz.preparar(atual, &vista)?;
        let desenhar_mapas = |comandos| {
            if partes.sombra {
                // SAFETY: `enviar` chama isto com os comandos sendo gravados, antes do desenho.
                unsafe { luz.desenhar_mapas(comandos, atual, &vista, com_quinas, |_| {}) };
            }
        };
        quadro.enviar(cadeia, imagem, desenhar_mapas, |comandos| {
            // SAFETY: `enviar` chama isto no meio do desenho.
            unsafe {
                if partes.tem_alguma() {
                    luz.desenhar(comandos, atual, tamanho, &vista, com_quinas);
                } else {
                    blocos.desenhar(comandos, tamanho, visao, &cena);
                }
                if !linhas.is_empty() {
                    painel.desenhar(comandos, tamanho, linhas);
                }
            }
        })?;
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
        if let Some(nova) = nova {
            // O formato pode mudar quando a janela vai para outra tela.
            if self.blocos.as_ref().map(|blocos| blocos.formato) != Some(nova.formato)
                && let Some(texturas) = &self.texturas
            {
                self.blocos = Some(Blocos::criar(&self.placa, nova.formato, texturas)?);
                self.luz = Some(Luz::criar(
                    &self.placa,
                    nova.formato,
                    texturas,
                    QUADROS_NA_FILA,
                )?);
                self.painel = Some(Painel::criar(&self.placa, nova.formato)?);
            }
            self.cadeia = Some(nova);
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
            mem::forget(self.blocos.take());
            mem::forget(self.luz.take());
            mem::forget(self.painel.take());
            mem::forget(self.terreno.take());
            mem::forget(self.terreno_com_quinas.take());
            mem::forget(self.texturas.take());
        }
    }
}
