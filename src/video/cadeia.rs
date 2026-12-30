use std::{cell::Cell, mem, rc::Rc};

use ash::{khr, vk};

use super::{
    chegada::{self, Chegada, Numero, PedidoDeHora, PedidosDeHora, RelogioDaTela},
    placa::{Placa, pode_destruir},
    profundidade::Profundidade,
    recursos::{self, Recurso},
    superficie::Superficie,
};
use crate::Resultado;

/// Quanto esperar a tela largar uma cadeia antiga, em nanossegundos. É muito mais
/// do que ela precisa. Passado esse tempo, a cadeia é abandonada, e não destruída.
const ESPERA_MAXIMA: u64 = 2_000_000_000;

pub struct Imagem {
    pub alca: vk::Image,
    pub vista: Recurso<vk::ImageView>,
    /// Um por imagem, e não por quadro: a tela pode segurar a imagem por mais
    /// tempo que o quadro que a desenhou.
    pub desenho_pronto: Recurso<vk::Semaphore>,
    /// Abre quando a tela larga o semáforo e a cadeia. Esperar a placa parar não
    /// garante isso, porque mostrar a imagem não conta como trabalho dela.
    apresentou: Recurso<vk::Fence>,
    /// Sem isto, a cerca de uma imagem que nunca chegou à tela seria esperada à toa.
    foi_para_a_tela: Cell<bool>,
}

/// As imagens que se revezam na janela. É refeita sempre que o tamanho muda.
pub struct Cadeia {
    pub imagens: Vec<Imagem>,
    pub profundidade: Profundidade,
    pub tamanho: vk::Extent2D,
    pub formato: vk::Format,
    /// Só existe na medição.
    relogio: Option<RelogioDaTela>,
    alca: vk::SwapchainKHR,
    api: khr::swapchain::Device,
    placa: Rc<Placa>,
    superficie: Rc<Superficie>,
}

impl Cadeia {
    /// Devolve `None` quando a janela está minimizada e não há onde desenhar.
    pub fn criar(
        placa: &Rc<Placa>,
        superficie: &Rc<Superficie>,
        pedido: vk::Extent2D,
        antiga: Option<&Self>,
    ) -> Resultado<Option<Self>> {
        let (tela, onde) = (&superficie.api, superficie.alca);
        // SAFETY: a placa e a superfície existem durante toda a função.
        let (limites, formatos, modos) = unsafe {
            (
                tela.get_physical_device_surface_capabilities(placa.fisica, onde)?,
                tela.get_physical_device_surface_formats(placa.fisica, onde)?,
                tela.get_physical_device_surface_present_modes(placa.fisica, onde)?,
            )
        };
        let tamanho = calcular_tamanho(&limites, pedido);
        if tamanho.width == 0 || tamanho.height == 0 {
            return Ok(None);
        }
        let formato = escolher_formato(&formatos)
            .ok_or("a placa de vídeo não informou nenhum formato de imagem. Atualize o driver")?;
        if placa.mede_a_chegada {
            chegada::conferir_a_janela(placa, superficie)?;
        }
        let descricao = vk::SwapchainCreateInfoKHR::default()
            .surface(onde)
            .min_image_count(contar_imagens(&limites))
            .image_format(formato.format)
            .image_color_space(formato.color_space)
            .image_extent(tamanho)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(limites.current_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(escolher_modo(&modos))
            .clipped(true)
            .flags(if placa.mede_a_chegada {
                chegada::DA_CADEIA
            } else {
                vk::SwapchainCreateFlagsKHR::empty()
            })
            .old_swapchain(antiga.map_or(vk::SwapchainKHR::null(), |antiga| antiga.alca));
        let profundidade = Profundidade::criar(placa, tamanho)?;
        let api = khr::swapchain::Device::new(&placa.instancia.api, &placa.api);
        // SAFETY: os valores saíram dos limites que a própria superfície informou.
        let alca = unsafe { api.create_swapchain(&descricao, None)? };
        let mut cadeia = Self {
            imagens: Vec::new(),
            profundidade,
            tamanho,
            formato: formato.format,
            relogio: None,
            alca,
            api,
            placa: Rc::clone(placa),
            superficie: Rc::clone(superficie),
        };
        cadeia.preparar_imagens()?;
        if placa.mede_a_chegada {
            cadeia.relogio = Some(RelogioDaTela::criar(placa, alca)?);
        }
        Ok(Some(cadeia))
    }

    fn preparar_imagens(&mut self) -> Resultado<()> {
        // SAFETY: a cadeia acabou de ser criada nesta placa.
        for alca in unsafe { self.api.get_swapchain_images(self.alca)? } {
            let descricao = vk::ImageViewCreateInfo::default()
                .image(alca)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(self.formato)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR));
            self.imagens.push(Imagem {
                alca,
                vista: recursos::criar_vista(&self.placa, &descricao)?,
                desenho_pronto: recursos::criar_semaforo(&self.placa)?,
                apresentou: recursos::criar_cerca(&self.placa)?,
                foi_para_a_tela: Cell::new(false),
            });
        }
        Ok(())
    }

    /// Os quadros que apareceram na tela desde a última leitura.
    pub fn ler_chegadas(&self) -> Resultado<Vec<Chegada>> {
        self.relogio
            .as_ref()
            .map_or(Ok(Vec::new()), RelogioDaTela::ler)
    }

    /// Devolve `None` quando a janela mudou e a cadeia precisa ser refeita.
    pub fn pedir_imagem(&self, aviso: vk::Semaphore) -> Resultado<Option<u32>> {
        // SAFETY: o quadro anterior que usou este aviso já terminou.
        let resposta = unsafe {
            self.api
                .acquire_next_image(self.alca, u64::MAX, aviso, vk::Fence::null())
        };
        match resposta {
            Ok((imagem, _)) => Ok(Some(imagem)),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok(None),
            Err(erro) => Err(erro.into()),
        }
    }

    /// Devolve `false` quando a cadeia não combina mais com a janela. `numero` precisa crescer
    /// a cada quadro.
    pub fn mostrar(&self, indice: u32, numero: u64) -> Resultado<bool> {
        let imagem = &self.imagens[indice as usize];
        let avisos = [imagem.desenho_pronto.alca];
        let cercas = [imagem.apresentou.alca];
        let (cadeias, indices) = ([self.alca], [indice]);
        let mut aviso_da_tela = vk::SwapchainPresentFenceInfoEXT::default().fences(&cercas);
        let numeros = [numero];
        let mut numerado = Numero::novo(&numeros);
        let relogio = self.relogio.as_ref();
        let horas = [PedidoDeHora::novo(relogio.map_or(0, RelogioDaTela::numero))];
        let mut com_hora = PedidosDeHora::novo(&horas);
        let mut pedido = vk::PresentInfoKHR::default()
            .wait_semaphores(&avisos)
            .swapchains(&cadeias)
            .image_indices(&indices);
        if self.placa.avisa_quando_apresentou {
            // SAFETY: a imagem foi pedida de novo, então a apresentação anterior
            // dela já acabou e a cerca abre logo.
            unsafe {
                self.placa.api.wait_for_fences(&cercas, true, u64::MAX)?;
                self.placa.api.reset_fences(&cercas)?;
            }
            imagem.foi_para_a_tela.set(false);
            pedido = pedido.push_next(&mut aviso_da_tela);
        }
        if self.relogio.is_some() {
            pedido = pedido.push_next(&mut numerado).push_next(&mut com_hora);
        }
        // SAFETY: a imagem foi pedida e desenhada neste mesmo quadro.
        let resposta = unsafe { self.api.queue_present(self.placa.fila, &pedido) };
        // Só a falta de memória impede o pedido de entrar na fila. Nos outros erros
        // ele entra, e a cerca ainda abre.
        let entrou_na_fila = !matches!(
            resposta,
            Err(vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)
        );
        imagem
            .foi_para_a_tela
            .set(entrou_na_fila && self.placa.avisa_quando_apresentou);
        match resposta {
            Ok(esta_diferente) => Ok(!esta_diferente),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok(false),
            Err(erro) => Err(erro.into()),
        }
    }
}

impl Cadeia {
    /// Espera a tela largar as imagens que foram mesmo mandadas para ela.
    fn esperar_a_tela(&self) -> Result<(), vk::Result> {
        let cercas: Vec<_> = self
            .imagens
            .iter()
            .filter(|imagem| imagem.foi_para_a_tela.get())
            .map(|imagem| imagem.apresentou.alca)
            .collect();
        if cercas.is_empty() {
            return Ok(());
        }
        // SAFETY: as cercas pertencem às imagens desta cadeia.
        unsafe { self.placa.api.wait_for_fences(&cercas, true, ESPERA_MAXIMA) }
    }
}

impl Drop for Cadeia {
    fn drop(&mut self) {
        let espera = self.esperar_a_tela();
        if !pode_destruir(espera) {
            eprintln!(
                "A tela não largou as imagens antigas a tempo. Elas ficam até o jogo fechar."
            );
            // Destruir o que a tela ainda usa pode derrubar o jogo. Sem dono, tudo
            // isto e a placa continuam vivos, e o sistema recolhe no fim.
            mem::forget(mem::take(&mut self.imagens));
            mem::forget(Rc::clone(&self.placa));
            mem::forget(Rc::clone(&self.superficie));
            return;
        }
        // As vistas saem antes da cadeia, que é a dona das imagens.
        self.imagens.clear();
        // SAFETY: a placa parou, e a tela já largou as imagens.
        unsafe { self.api.destroy_swapchain(self.alca, None) };
    }
}

pub fn imagem_inteira(parte: vk::ImageAspectFlags) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(parte)
        .level_count(1)
        .layer_count(1)
}

fn escolher_formato(formatos: &[vk::SurfaceFormatKHR]) -> Option<vk::SurfaceFormatKHR> {
    let ideal = |formato: &&vk::SurfaceFormatKHR| {
        formato.format == vk::Format::B8G8R8A8_SRGB
            && formato.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
    };
    formatos.iter().find(ideal).or(formatos.first()).copied()
}

/// `MAILBOX` troca a imagem que espera pela mais nova, então o giro aparece antes
/// e sem rasgo. `FIFO` é o único que toda placa tem.
fn escolher_modo(modos: &[vk::PresentModeKHR]) -> vk::PresentModeKHR {
    if modos.contains(&vk::PresentModeKHR::MAILBOX) {
        vk::PresentModeKHR::MAILBOX
    } else {
        vk::PresentModeKHR::FIFO
    }
}

fn contar_imagens(limites: &vk::SurfaceCapabilitiesKHR) -> u32 {
    let desejo = limites.min_image_count + 1;
    // Zero quer dizer que não há máximo.
    if limites.max_image_count == 0 {
        desejo
    } else {
        desejo.min(limites.max_image_count)
    }
}

fn calcular_tamanho(limites: &vk::SurfaceCapabilitiesKHR, pedido: vk::Extent2D) -> vk::Extent2D {
    // O maior número possível quer dizer que quem escolhe é o jogo.
    if limites.current_extent.width != u32::MAX {
        return limites.current_extent;
    }
    let (menor, maior) = (limites.min_image_extent, limites.max_image_extent);
    vk::Extent2D {
        width: pedido.width.clamp(menor.width, maior.width),
        height: pedido.height.clamp(menor.height, maior.height),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tamanho(width: u32, height: u32) -> vk::Extent2D {
        vk::Extent2D { width, height }
    }

    #[test]
    fn usa_o_tamanho_que_a_janela_informa() {
        let limites = vk::SurfaceCapabilitiesKHR::default().current_extent(tamanho(800, 600));
        assert_eq!(calcular_tamanho(&limites, tamanho(1, 1)), tamanho(800, 600));
    }

    #[test]
    fn respeita_os_limites_quando_o_jogo_escolhe_o_tamanho() {
        let limites = vk::SurfaceCapabilitiesKHR::default()
            .current_extent(tamanho(u32::MAX, u32::MAX))
            .min_image_extent(tamanho(100, 100))
            .max_image_extent(tamanho(4000, 2000));
        assert_eq!(
            calcular_tamanho(&limites, tamanho(5000, 50)),
            tamanho(4000, 100)
        );
    }

    #[test]
    fn nao_pede_mais_imagens_que_o_maximo() {
        let limites = vk::SurfaceCapabilitiesKHR::default().min_image_count(2);
        assert_eq!(contar_imagens(&limites), 3);
        assert_eq!(contar_imagens(&limites.max_image_count(2)), 2);
    }

    #[test]
    fn prefere_o_modo_que_mostra_a_imagem_mais_nova() {
        let (fifo, mailbox) = (vk::PresentModeKHR::FIFO, vk::PresentModeKHR::MAILBOX);
        assert_eq!(escolher_modo(&[fifo, mailbox]), mailbox);
        assert_eq!(escolher_modo(&[fifo]), fifo);
    }

    #[test]
    fn aceita_o_primeiro_formato_quando_falta_o_ideal() {
        let outro = vk::SurfaceFormatKHR::default().format(vk::Format::R8G8B8A8_UNORM);
        let ideal = vk::SurfaceFormatKHR::default().format(vk::Format::B8G8R8A8_SRGB);
        assert_eq!(escolher_formato(&[outro, ideal]), Some(ideal));
        assert_eq!(escolher_formato(&[outro]), Some(outro));
        assert_eq!(escolher_formato(&[]), None);
    }
}
