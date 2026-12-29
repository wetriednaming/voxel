use std::rc::Rc;

use ash::{khr, vk};

use super::{placa::Placa, superficie::Superficie};
use crate::Resultado;

pub struct Imagem {
    pub alca: vk::Image,
    pub vista: vk::ImageView,
    /// Um por imagem, e não por quadro: a tela pode segurar a imagem por mais
    /// tempo que o quadro que a desenhou.
    pub desenho_pronto: vk::Semaphore,
}

/// As imagens que se revezam na janela. É refeita sempre que o tamanho muda.
pub struct Cadeia {
    pub imagens: Vec<Imagem>,
    pub tamanho: vk::Extent2D,
    alca: vk::SwapchainKHR,
    api: khr::swapchain::Device,
    placa: Rc<Placa>,
    _superficie: Rc<Superficie>,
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
            .old_swapchain(antiga.map_or(vk::SwapchainKHR::null(), |antiga| antiga.alca));
        let api = khr::swapchain::Device::new(&placa.instancia.api, &placa.api);
        // SAFETY: os valores saíram dos limites que a própria superfície informou.
        let alca = unsafe { api.create_swapchain(&descricao, None)? };
        let mut cadeia = Self {
            imagens: Vec::new(),
            tamanho,
            alca,
            api,
            placa: Rc::clone(placa),
            _superficie: Rc::clone(superficie),
        };
        cadeia.preparar_imagens(formato.format)?;
        Ok(Some(cadeia))
    }

    fn preparar_imagens(&mut self, formato: vk::Format) -> Resultado<()> {
        // SAFETY: a cadeia acabou de ser criada nesta placa.
        for alca in unsafe { self.api.get_swapchain_images(self.alca)? } {
            let descricao = vk::ImageViewCreateInfo::default()
                .image(alca)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(formato)
                .subresource_range(imagem_inteira());
            // SAFETY: a imagem pertence a esta cadeia e tem este formato.
            let vista = unsafe { self.placa.api.create_image_view(&descricao, None)? };
            // SAFETY: a placa existe enquanto a cadeia existir.
            let desenho_pronto = unsafe {
                self.placa
                    .api
                    .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?
            };
            self.imagens.push(Imagem {
                alca,
                vista,
                desenho_pronto,
            });
        }
        Ok(())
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

    /// Devolve `false` quando a cadeia não combina mais com a janela.
    pub fn mostrar(&self, imagem: u32) -> Resultado<bool> {
        let avisos = [self.imagens[imagem as usize].desenho_pronto];
        let (cadeias, indices) = ([self.alca], [imagem]);
        let pedido = vk::PresentInfoKHR::default()
            .wait_semaphores(&avisos)
            .swapchains(&cadeias)
            .image_indices(&indices);
        // SAFETY: a imagem foi pedida e desenhada neste mesmo quadro.
        match unsafe { self.api.queue_present(self.placa.fila, &pedido) } {
            Ok(esta_diferente) => Ok(!esta_diferente),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok(false),
            Err(erro) => Err(erro.into()),
        }
    }
}

impl Drop for Cadeia {
    fn drop(&mut self) {
        // SAFETY: o `Video` espera a placa parar antes de largar uma cadeia.
        unsafe {
            for imagem in &self.imagens {
                self.placa.api.destroy_image_view(imagem.vista, None);
                self.placa
                    .api
                    .destroy_semaphore(imagem.desenho_pronto, None);
            }
            self.api.destroy_swapchain(self.alca, None);
        }
    }
}

pub fn imagem_inteira() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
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
