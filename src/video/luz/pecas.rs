//! O que a luz cria uma vez só: os mapas de sombra, os conjuntos e as receitas.

use std::{io::Cursor, mem::offset_of, rc::Rc};

use ash::{util::read_spv, vk};

use super::{LADO_DO_MAPA, MAPAS, PorQuadro, Sol};
use crate::{
    Resultado,
    malha::Retangulo,
    quinas::FaceComQuinas,
    video::{
        memoria::{self, Tampao},
        placa::Placa,
        profundidade,
        receita::QUEM_LE_OS_DADOS,
        recursos::{self, Recurso},
    },
};

pub fn criar_mapas(
    placa: &Rc<Placa>,
) -> Resultado<(Recurso<vk::Image>, Recurso<vk::DeviceMemory>)> {
    let descricao = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(profundidade::FORMATO)
        .extent(vk::Extent3D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(MAPAS as u32)
        .samples(vk::SampleCountFlags::TYPE_1)
        .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED);
    memoria::criar_imagem(placa, &descricao)
}

/// O sol, os mapas e o jeito de comparar com eles, na ordem do shader.
const TIPOS: [vk::DescriptorType; 3] = [
    vk::DescriptorType::UNIFORM_BUFFER,
    vk::DescriptorType::SAMPLED_IMAGE,
    vk::DescriptorType::SAMPLER,
];

pub fn criar_formato(placa: &Rc<Placa>) -> Resultado<Recurso<vk::DescriptorSetLayout>> {
    let mut lugar = 0;
    let lugares = TIPOS.map(|tipo| {
        let descricao = vk::DescriptorSetLayoutBinding::default()
            .binding(lugar)
            .descriptor_type(tipo)
            .descriptor_count(1)
            .stage_flags(QUEM_LE_OS_DADOS);
        lugar += 1;
        descricao
    });
    recursos::criar_formato_do_conjunto(
        placa,
        &vk::DescriptorSetLayoutCreateInfo::default().bindings(&lugares),
    )
}

pub fn criar_reserva(placa: &Rc<Placa>, quadros: u32) -> Resultado<Recurso<vk::DescriptorPool>> {
    let tamanhos = TIPOS.map(|tipo| {
        vk::DescriptorPoolSize::default()
            .ty(tipo)
            .descriptor_count(quadros)
    });
    recursos::criar_reserva_de_conjuntos(
        placa,
        &vk::DescriptorPoolCreateInfo::default()
            .max_sets(quadros)
            .pool_sizes(&tamanhos),
    )
}

pub fn criar_quadro(
    placa: &Rc<Placa>,
    (formato, reserva): (
        &Recurso<vk::DescriptorSetLayout>,
        &Recurso<vk::DescriptorPool>,
    ),
    (mapas, comparador): (vk::ImageView, vk::Sampler),
) -> Resultado<PorQuadro> {
    let sol = Tampao::criar(
        placa,
        size_of::<Sol>(),
        vk::BufferUsageFlags::UNIFORM_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    let formatos = [formato.alca];
    let pedido = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(reserva.alca)
        .set_layouts(&formatos);
    // SAFETY: a reserva tem lugar para um conjunto por quadro.
    let conjunto = unsafe { placa.api.allocate_descriptor_sets(&pedido)?[0] };
    let numeros = [vk::DescriptorBufferInfo::default()
        .buffer(sol.alca.alca)
        .range(vk::WHOLE_SIZE)];
    let imagens = [vk::DescriptorImageInfo::default()
        .image_view(mapas)
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let leitores = [vk::DescriptorImageInfo::default().sampler(comparador)];
    let escrever = |lugar: usize| {
        vk::WriteDescriptorSet::default()
            .dst_set(conjunto)
            .dst_binding(lugar as u32)
            .descriptor_type(TIPOS[lugar])
    };
    let escritas = [
        escrever(0).buffer_info(&numeros),
        escrever(1).image_info(&imagens),
        escrever(2).image_info(&leitores),
    ];
    // SAFETY: a placa ainda não usou este conjunto.
    unsafe { placa.api.update_descriptor_sets(&escritas, &[]) };
    Ok(PorQuadro { conjunto, sol })
}

#[derive(Clone, Copy, PartialEq)]
pub enum Passada {
    Blocos,
    Ceu,
    Sombra,
}

pub fn montar_receita(
    placa: &Rc<Placa>,
    entrada: vk::PipelineLayout,
    formato: vk::Format,
    shader: &[u8],
    passada: Passada,
) -> Resultado<Recurso<vk::Pipeline>> {
    let shader = recursos::criar_shader(placa, &read_spv(&mut Cursor::new(shader))?)?;
    let etapa = |quando, nome| {
        vk::PipelineShaderStageCreateInfo::default()
            .stage(quando)
            .module(shader.alca)
            .name(nome)
    };
    let (vertice, fragmento) = (vk::ShaderStageFlags::VERTEX, vk::ShaderStageFlags::FRAGMENT);
    let etapas = match passada {
        Passada::Blocos => vec![etapa(vertice, c"posicionar"), etapa(fragmento, c"pintar")],
        Passada::Ceu => vec![
            etapa(vertice, c"posicionar_ceu"),
            etapa(fragmento, c"pintar_ceu"),
        ],
        Passada::Sombra => vec![etapa(vertice, c"posicionar_sombra")],
    };
    let leitura = [vk::VertexInputBindingDescription::default()
        .stride(size_of::<FaceComQuinas>() as u32)
        .input_rate(vk::VertexInputRate::INSTANCE)];
    let campo = |lugar, formato, inicio: usize| {
        vk::VertexInputAttributeDescription::default()
            .location(lugar)
            .format(formato)
            .offset(inicio as u32)
    };
    let campos = [
        campo(0, vk::Format::R32G32B32_SINT, offset_of!(Retangulo, canto)),
        campo(1, vk::Format::R32G32_SINT, offset_of!(Retangulo, tamanho)),
        // A direção e a textura terminam a face, e as quinas vêm logo depois.
        campo(
            2,
            vk::Format::R32G32B32_UINT,
            offset_of!(Retangulo, direcao),
        ),
    ];
    let mut cantos = vk::PipelineVertexInputStateCreateInfo::default();
    if passada != Passada::Ceu {
        cantos = cantos
            .vertex_binding_descriptions(&leitura)
            .vertex_attribute_descriptions(&campos);
    }
    let montagem = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let area = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let preenchimento = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
    let amostras = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let distancia = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(passada != Passada::Ceu)
        .depth_compare_op(match passada {
            Passada::Blocos => vk::CompareOp::GREATER,
            Passada::Ceu => vk::CompareOp::EQUAL,
            Passada::Sombra => vk::CompareOp::LESS,
        });
    let canais = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let formatos = [formato];
    let mut mistura = vk::PipelineColorBlendStateCreateInfo::default();
    let mut destino =
        vk::PipelineRenderingCreateInfo::default().depth_attachment_format(profundidade::FORMATO);
    if passada != Passada::Sombra {
        mistura = mistura.attachments(&canais);
        destino = destino.color_attachment_formats(&formatos);
    }
    let muda_na_hora = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dinamico = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&muda_na_hora);
    let descricao = vk::GraphicsPipelineCreateInfo::default()
        .stages(&etapas)
        .vertex_input_state(&cantos)
        .input_assembly_state(&montagem)
        .viewport_state(&area)
        .rasterization_state(&preenchimento)
        .multisample_state(&amostras)
        .depth_stencil_state(&distancia)
        .color_blend_state(&mistura)
        .dynamic_state(&dinamico)
        .layout(entrada)
        .push_next(&mut destino);
    recursos::criar_receita(placa, &descricao)
}
