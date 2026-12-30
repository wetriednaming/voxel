use std::rc::Rc;

use ash::vk;

use super::{
    envio::enviar_e_esperar,
    memoria::{self, Tampao},
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::{
    Resultado,
    texturas::{LADO, NIVEIS, TEXTURAS, montar_niveis},
};

/// Os números guardados são sRGB, e a placa já entrega a luz.
const FORMATO: vk::Format = vk::Format::R8G8B8A8_SRGB;
const CAMADAS: u32 = TEXTURAS.len() as u32;

/// Todas as texturas em uma imagem só, uma por camada, para trocar de textura sem
/// trocar de desenho. A ordem dos campos é a ordem de destruir.
pub struct Texturas {
    /// O que o shader recebe: a imagem e o jeito de ler.
    pub conjunto: vk::DescriptorSet,
    pub formato_do_conjunto: Recurso<vk::DescriptorSetLayout>,
    _reserva: Recurso<vk::DescriptorPool>,
    _leitor: Recurso<vk::Sampler>,
    _vista: Recurso<vk::ImageView>,
    _imagem: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
}

impl Texturas {
    pub fn criar(placa: &Rc<Placa>) -> Resultado<Self> {
        let descricao = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(FORMATO)
            .extent(medir_nivel(0))
            .mip_levels(NIVEIS as u32)
            .array_layers(CAMADAS)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST);
        let (imagem, memoria) = copiar_pixels(placa, memoria::criar_imagem(placa, &descricao)?)?;
        let vista = recursos::criar_vista(
            placa,
            &vk::ImageViewCreateInfo::default()
                .image(imagem.alca)
                .view_type(vk::ImageViewType::TYPE_2D_ARRAY)
                .format(FORMATO)
                .subresource_range(imagem_toda()),
        )?;
        let leitor = criar_leitor(placa)?;
        let formato_do_conjunto = criar_formato_do_conjunto(placa)?;
        let reserva = criar_reserva(placa)?;
        let formatos = [formato_do_conjunto.alca];
        let pedido = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(reserva.alca)
            .set_layouts(&formatos);
        // SAFETY: a reserva tem lugar para um conjunto deste formato.
        let conjunto = unsafe { placa.api.allocate_descriptor_sets(&pedido)?[0] };
        ligar(placa, conjunto, vista.alca, leitor.alca);
        Ok(Self {
            conjunto,
            formato_do_conjunto,
            _reserva: reserva,
            _leitor: leitor,
            _vista: vista,
            _imagem: imagem,
            _memoria: memoria,
        })
    }
}

type ImagemComMemoria = (Recurso<vk::Image>, Recurso<vk::DeviceMemory>);

fn copiar_pixels(placa: &Rc<Placa>, destino: ImagemComMemoria) -> Resultado<ImagemComMemoria> {
    let imagem = destino.0.alca;
    let niveis = montar_niveis();
    let origem = Tampao::criar_com(placa, &niveis.concat())?;
    let mut inicio = 0;
    let copias: Vec<_> = (0..)
        .zip(&niveis)
        .map(|(nivel, pixels)| {
            let copia = vk::BufferImageCopy::default()
                .buffer_offset(inicio)
                .image_subresource(
                    vk::ImageSubresourceLayers::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .mip_level(nivel)
                        .layer_count(CAMADAS),
                )
                .image_extent(medir_nivel(nivel));
            inicio += pixels.len() as u64;
            copia
        })
        .collect();
    let receber = vk::ImageMemoryBarrier2::default()
        .image(imagem)
        .subresource_range(imagem_toda())
        .dst_stage_mask(vk::PipelineStageFlags2::COPY)
        .dst_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL);
    let ler = vk::ImageMemoryBarrier2::default()
        .image(imagem)
        .subresource_range(imagem_toda())
        .src_stage_mask(vk::PipelineStageFlags2::COPY)
        .src_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::FRAGMENT_SHADER)
        .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ)
        .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    let em_uso = (origem, destino);
    let (_, destino) = enviar_e_esperar(placa, em_uso, |comandos, (origem, _)| {
        let (antes, depois) = ([receber], [ler]);
        let api = &placa.api;
        // SAFETY: os comandos estão sendo gravados, e a origem tem todos os níveis.
        unsafe {
            api.cmd_pipeline_barrier2(
                comandos,
                &vk::DependencyInfo::default().image_memory_barriers(&antes),
            );
            api.cmd_copy_buffer_to_image(
                comandos,
                origem.alca.alca,
                imagem,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &copias,
            );
            api.cmd_pipeline_barrier2(
                comandos,
                &vk::DependencyInfo::default().image_memory_barriers(&depois),
            );
        }
    })?;
    Ok(destino)
}

fn medir_nivel(nivel: u32) -> vk::Extent3D {
    let lado = LADO as u32 >> nivel;
    vk::Extent3D {
        width: lado,
        height: lado,
        depth: 1,
    }
}

fn imagem_toda() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(NIVEIS as u32)
        .layer_count(CAMADAS)
}

/// De perto, quem deixa os pixels nítidos é o shader. O leitor só mistura vizinhos.
fn criar_leitor(placa: &Rc<Placa>) -> Resultado<Recurso<vk::Sampler>> {
    let mut descricao = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
        .address_mode_u(vk::SamplerAddressMode::REPEAT)
        .address_mode_v(vk::SamplerAddressMode::REPEAT)
        .max_lod(vk::LOD_CLAMP_NONE);
    // Sem isto, o chão visto de lado perderia o desenho a poucos blocos dos pés.
    if let Some(amostras) = placa.amostras_de_lado {
        descricao = descricao.anisotropy_enable(true).max_anisotropy(amostras);
    }
    recursos::criar_leitor(placa, &descricao)
}

fn criar_formato_do_conjunto(placa: &Rc<Placa>) -> Resultado<Recurso<vk::DescriptorSetLayout>> {
    let partes = [
        vk::DescriptorType::SAMPLED_IMAGE,
        vk::DescriptorType::SAMPLER,
    ];
    let mut lugar = 0;
    let lugares = partes.map(|tipo| {
        let descricao = vk::DescriptorSetLayoutBinding::default()
            .binding(lugar)
            .descriptor_type(tipo)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT);
        lugar += 1;
        descricao
    });
    recursos::criar_formato_do_conjunto(
        placa,
        &vk::DescriptorSetLayoutCreateInfo::default().bindings(&lugares),
    )
}

fn criar_reserva(placa: &Rc<Placa>) -> Resultado<Recurso<vk::DescriptorPool>> {
    let tamanhos = [
        vk::DescriptorType::SAMPLED_IMAGE,
        vk::DescriptorType::SAMPLER,
    ]
    .map(|tipo| {
        vk::DescriptorPoolSize::default()
            .ty(tipo)
            .descriptor_count(1)
    });
    recursos::criar_reserva_de_conjuntos(
        placa,
        &vk::DescriptorPoolCreateInfo::default()
            .max_sets(1)
            .pool_sizes(&tamanhos),
    )
}

fn ligar(placa: &Placa, conjunto: vk::DescriptorSet, vista: vk::ImageView, leitor: vk::Sampler) {
    let imagem = [vk::DescriptorImageInfo::default()
        .image_view(vista)
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let jeito = [vk::DescriptorImageInfo::default().sampler(leitor)];
    let escritas = [
        vk::WriteDescriptorSet::default()
            .dst_set(conjunto)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .image_info(&imagem),
        vk::WriteDescriptorSet::default()
            .dst_set(conjunto)
            .dst_binding(1)
            .descriptor_type(vk::DescriptorType::SAMPLER)
            .image_info(&jeito),
    ];
    // SAFETY: a placa ainda não usou este conjunto.
    unsafe { placa.api.update_descriptor_sets(&escritas, &[]) };
}
