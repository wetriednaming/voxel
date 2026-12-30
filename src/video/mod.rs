//! Tudo o que fala com a placa de vídeo. O resto do jogo só conhece o `Video`.

mod abrigo;
mod cadeia;
mod carga;
mod chegada;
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
    Resultado, dia::Iluminacao, malha::Retangulo, painel::Linha, partes::Partes, vulto::Vulto,
};
use abrigo::Abrigo;
use cadeia::Cadeia;
use instancia::Instancia;
use luz::{Luz, Vista};
use painel::Painel;
use placa::{Placa, pode_destruir};
use quadro::Quadro;
use superficie::Superficie;
use terreno::Terreno;
use texturas::Texturas;

pub use carga::Carga;
pub use chegada::Chegada;
pub use validacao::contar_erros_de_validacao;

/// Cada quadro a mais na fila atrasa a resposta do mouse. Com dois, o processador
/// prepara um quadro enquanto a placa desenha o outro.
const QUADROS_NA_FILA: usize = 2;

pub struct Video {
    quadros: Vec<Quadro>,
    atual: usize,
    cadeia: Option<Cadeia>,
    luz: Option<Luz>,
    painel: Option<Painel>,
    terreno: Option<Terreno>,
    abrigo: Option<Abrigo>,
    texturas: Option<Texturas>,
    precisa_refazer: bool,
    /// A imagem que a tela já entregou e que ainda não foi desenhada.
    imagem_pedida: Option<u32>,
    /// Quantos quadros já foram para a tela.
    enviados: u64,
    placa: Rc<Placa>,
    superficie: Rc<Superficie>,
    janela: Arc<Window>,
}

impl Video {
    /// As faces são as do mundo inteiro, e ficam guardadas na placa. Com
    /// `mede_a_chegada`, `ler_chegadas` diz quando cada quadro apareceu na tela.
    pub fn criar(
        janela: Arc<Window>,
        faces: &[Retangulo],
        abrigo: &crate::abrigo::Abrigo,
        mede_a_chegada: bool,
    ) -> Resultado<Self> {
        let instancia = Rc::new(Instancia::criar(janela.display_handle()?.as_raw())?);
        let superficie = Rc::new(Superficie::criar(&instancia, Arc::clone(&janela))?);
        let placa = Rc::new(Placa::escolher(&instancia, &superficie, mede_a_chegada)?);
        let quadros = (0..QUADROS_NA_FILA)
            .map(|_| Quadro::criar(&placa))
            .collect::<Resultado<_>>()?;
        Ok(Self {
            quadros,
            atual: 0,
            cadeia: None,
            luz: None,
            painel: None,
            terreno: Some(Terreno::criar(&placa, faces)?),
            abrigo: Some(Abrigo::criar(&placa, abrigo)?),
            texturas: Some(Texturas::criar(&placa)?),
            precisa_refazer: true,
            imagem_pedida: None,
            enviados: 0,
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

    /// O número do último quadro que foi para a tela. Zero quer dizer nenhum.
    pub fn numero_do_quadro(&self) -> u64 {
        self.enviados
    }

    pub fn ler_chegadas(&self) -> Resultado<Vec<Chegada>> {
        self.cadeia
            .as_ref()
            .map_or(Ok(Vec::new()), Cadeia::ler_chegadas)
    }

    pub fn preparar_carga(&self, cabem: usize) -> Resultado<Carga> {
        Carga::criar(&self.placa, cabem)
    }

    /// Espera a placa ter lugar para mais um quadro e a tela entregar uma imagem. Esperar
    /// antes de ler o mouse, e não depois, faz o quadro sair com o giro mais novo.
    pub fn esperar_a_vez(&mut self) -> Resultado<()> {
        // A imagem pedida é usada mesmo que a janela tenha mudado. Refazer as imagens com ela
        // na mão deixaria aberto o aviso de `imagem_pronta`, que o próximo pedido usa.
        if self.imagem_pedida.is_some() {
            return Ok(());
        }
        if self.precisa_refazer {
            self.refazer_cadeia()?;
        }
        if self.precisa_refazer {
            return Ok(());
        }
        if let Some(cadeia) = &self.cadeia {
            let quadro = &self.quadros[self.atual];
            quadro.esperar()?;
            self.imagem_pedida = cadeia.pedir_imagem(quadro.imagem_pronta.alca)?;
            self.precisa_refazer = self.imagem_pedida.is_none();
        }
        Ok(())
    }

    /// Desenha um quadro e devolve `true`. Devolve `false` quando não há onde desenhar, como
    /// na janela minimizada ou quando as imagens dela precisam ser refeitas.
    ///
    /// `linhas` é o texto por cima do mundo, e pode vir vazio. `calcular_visao` recebe a
    /// largura da imagem dividida pela altura.
    pub fn desenhar(
        &mut self,
        olhos: DVec3,
        (iluminacao, vulto, partes): (Iluminacao, Option<Vulto>, Partes),
        linhas: &[Linha],
        calcular_visao: impl FnOnce(f32) -> Mat4,
    ) -> Resultado<bool> {
        // O sistema também pede desenhos por conta própria, sem que ninguém tenha esperado.
        self.esperar_a_vez()?;
        let Some(imagem) = self.imagem_pedida.take() else {
            return Ok(false);
        };
        let (Some(cadeia), Some(luz), Some(painel), Some(terreno)) =
            (&self.cadeia, &mut self.luz, &self.painel, &self.terreno)
        else {
            return Ok(false);
        };
        let quadro = &self.quadros[self.atual];
        let tamanho = cadeia.tamanho;
        let visao = calcular_visao(tamanho.width as f32 / tamanho.height as f32);
        let vista = Vista {
            olhos,
            visao,
            iluminacao,
            vulto,
            partes,
        };
        let atual = self.atual;
        // O quadro já esperou, então a placa não lê mais o que este guardou da última vez.
        luz.preparar(atual, &vista)?;
        let preparar_a_luz = |comandos| {
            // SAFETY: `enviar` chama isto com os comandos sendo gravados, antes do desenho.
            unsafe {
                luz.desenhar_mapas(comandos, atual, &vista, terreno);
                luz.medir_ar(comandos, atual, &vista);
            }
        };
        quadro.enviar(cadeia, imagem, preparar_a_luz, |comandos| {
            // SAFETY: `enviar` chama isto no meio do desenho.
            unsafe {
                luz.desenhar(comandos, atual, tamanho, &vista, terreno);
                if !linhas.is_empty() {
                    painel.desenhar(comandos, tamanho, linhas);
                }
            }
        })?;
        self.enviados += 1;
        // A janela pode ter mudado depois do pedido, e esse aviso não pode se perder.
        self.precisa_refazer |= !cadeia.mostrar(imagem, self.enviados)?;
        self.atual = (self.atual + 1) % self.quadros.len();
        Ok(true)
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
            if self.luz.as_ref().map(|luz| luz.formato) != Some(nova.formato)
                && let (Some(texturas), Some(abrigo)) = (&self.texturas, &self.abrigo)
            {
                self.luz = Some(Luz::criar(
                    &self.placa,
                    nova.formato,
                    (texturas, abrigo),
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
            mem::forget(self.luz.take());
            mem::forget(self.painel.take());
            mem::forget(self.terreno.take());
            mem::forget(self.texturas.take());
            mem::forget(self.abrigo.take());
        }
    }
}
