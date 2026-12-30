use std::rc::Rc;

use ash::vk;

use super::{
    cadeia::imagem_inteira,
    envio::enviar_e_esperar,
    memoria::{self, Tampao},
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

const FORMATO: vk::Format = vk::Format::R8_UNORM;

/// Quanto cada lugar do mundo é fechado, guardado na placa de vídeo. A ordem dos campos é a ordem
/// de destruir.
pub struct Abrigo {
    pub leitor: Recurso<vk::Sampler>,
    pub vista: Recurso<vk::ImageView>,
    _imagem: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
}

impl Abrigo {
    pub fn criar(placa: &Rc<Placa>, abrigo: &crate::abrigo::Abrigo) -> Resultado<Self> {
        let [width, height, depth] = abrigo.tamanho;
        let tamanho = vk::Extent3D {
            width,
            height,
            depth,
        };
        let descricao = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_3D)
            .format(FORMATO)
            .extent(tamanho)
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST);
        let (imagem, memoria) = memoria::criar_imagem(placa, &descricao)?;
        let origem = Tampao::criar_com(placa, &abrigo.lugares)?;
        let em_uso = (origem, imagem, memoria);
        let (_, imagem, memoria) = enviar_e_esperar(placa, em_uso, |comandos, em_uso| {
            // SAFETY: os comandos estão sendo gravados, e a origem tem todos os lugares.
            unsafe { copiar(placa, comandos, em_uso.0.alca.alca, em_uso.1.alca, tamanho) };
        })?;
        let vista = recursos::criar_vista(
            placa,
            &vk::ImageViewCreateInfo::default()
                .image(imagem.alca)
                .view_type(vk::ImageViewType::TYPE_3D)
                .format(FORMATO)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR)),
        )?;
        // Fora da área guardada, a leitura dá zero, que é aberto.
        let borda = vk::SamplerAddressMode::CLAMP_TO_BORDER;
        let leitor = recursos::criar_leitor(
            placa,
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .address_mode_u(borda)
                .address_mode_v(borda)
                .address_mode_w(borda)
                .border_color(vk::BorderColor::FLOAT_TRANSPARENT_BLACK),
        )?;
        Ok(Self {
            leitor,
            vista,
            _imagem: imagem,
            _memoria: memoria,
        })
    }
}

unsafe fn copiar(
    placa: &Placa,
    comandos: vk::CommandBuffer,
    origem: vk::Buffer,
    imagem: vk::Image,
    tamanho: vk::Extent3D,
) {
    let mudar = vk::ImageMemoryBarrier2::default()
        .image(imagem)
        .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR));
    let receber = [mudar
        .dst_stage_mask(vk::PipelineStageFlags2::COPY)
        .dst_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)];
    let ler = [mudar
        .src_stage_mask(vk::PipelineStageFlags2::COPY)
        .src_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::COMPUTE_SHADER)
        .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ)
        .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let copia = [vk::BufferImageCopy::default()
        .image_subresource(
            vk::ImageSubresourceLayers::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .layer_count(1),
        )
        .image_extent(tamanho)];
    let api = &placa.api;
    // SAFETY: vale a garantia de quem chama.
    unsafe {
        api.cmd_pipeline_barrier2(
            comandos,
            &vk::DependencyInfo::default().image_memory_barriers(&receber),
        );
        api.cmd_copy_buffer_to_image(
            comandos,
            origem,
            imagem,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &copia,
        );
        api.cmd_pipeline_barrier2(
            comandos,
            &vk::DependencyInfo::default().image_memory_barriers(&ler),
        );
    }
}
