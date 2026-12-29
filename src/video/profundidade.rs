use std::rc::Rc;

use ash::vk;

use super::{
    cadeia::imagem_inteira,
    memoria,
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

/// Toda placa com Vulkan aceita este formato para a profundidade.
pub const FORMATO: vk::Format = vk::Format::D32_SFLOAT;

/// Guarda a distância do que já foi desenhado em cada pixel, para o que está atrás
/// não aparecer na frente. A ordem dos campos é a ordem de destruir.
pub struct Profundidade {
    pub vista: Recurso<vk::ImageView>,
    pub imagem: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
}

impl Profundidade {
    pub fn criar(placa: &Rc<Placa>, tamanho: vk::Extent2D) -> Resultado<Self> {
        let descricao = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(FORMATO)
            .extent(tamanho.into())
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT);
        let (imagem, memoria) = memoria::criar_imagem(placa, &descricao)?;
        let vista = recursos::criar_vista(
            placa,
            &vk::ImageViewCreateInfo::default()
                .image(imagem.alca)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(FORMATO)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::DEPTH)),
        )?;
        Ok(Self {
            vista,
            imagem,
            _memoria: memoria,
        })
    }
}
