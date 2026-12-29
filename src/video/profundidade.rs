use std::rc::Rc;

use ash::vk;

use super::{
    cadeia::imagem_inteira,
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
        let imagem = recursos::criar_imagem(placa, &descricao)?;
        // SAFETY: a imagem acabou de ser criada nesta placa.
        let pedido = unsafe { placa.api.get_image_memory_requirements(imagem.alca) };
        // SAFETY: a placa existe durante toda a função.
        let tipos = unsafe {
            placa
                .instancia
                .api
                .get_physical_device_memory_properties(placa.fisica)
        };
        let tipo = escolher_memoria(&tipos, pedido.memory_type_bits)
            .ok_or("a placa de vídeo não tem memória para a imagem. Atualize o driver")?;
        let memoria = recursos::reservar_memoria(
            placa,
            &vk::MemoryAllocateInfo::default()
                .allocation_size(pedido.size)
                .memory_type_index(tipo),
        )?;
        // SAFETY: a memória tem o tamanho e o tipo que a imagem pediu.
        unsafe {
            placa.api.bind_image_memory(imagem.alca, memoria.alca, 0)?;
        }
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

/// Procura uma memória da própria placa entre as que a imagem aceita.
fn escolher_memoria(tipos: &vk::PhysicalDeviceMemoryProperties, aceitas: u32) -> Option<u32> {
    (0..)
        .zip(tipos.memory_types_as_slice())
        .find_map(|(indice, tipo)| {
            let serve = aceitas & (1 << indice) != 0
                && tipo
                    .property_flags
                    .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL);
            serve.then_some(indice)
        })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escolhe_uma_memoria_da_placa_que_a_imagem_aceita() {
        let mut tipos = vk::PhysicalDeviceMemoryProperties {
            memory_type_count: 3,
            ..Default::default()
        };
        tipos.memory_types[0].property_flags = vk::MemoryPropertyFlags::DEVICE_LOCAL;
        tipos.memory_types[1].property_flags = vk::MemoryPropertyFlags::HOST_VISIBLE;
        tipos.memory_types[2].property_flags = vk::MemoryPropertyFlags::DEVICE_LOCAL;
        assert_eq!(escolher_memoria(&tipos, 0b110), Some(2));
        assert_eq!(escolher_memoria(&tipos, 0b010), None);
    }
}
