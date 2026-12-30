use std::{io::Cursor, rc::Rc};

use ash::{util::read_spv, vk};

use super::{
    placa::Placa,
    profundidade,
    recursos::{self, Recurso},
};
use crate::Resultado;

/// As etapas do shader que recebem os dados de cada desenho.
pub const QUEM_LE_OS_DADOS: vk::ShaderStageFlags = vk::ShaderStageFlags::from_raw(
    vk::ShaderStageFlags::VERTEX.as_raw() | vk::ShaderStageFlags::FRAGMENT.as_raw(),
);

/// O que muda de um jeito de desenhar para outro.
pub struct Pedido<'a> {
    pub formato: vk::Format,
    pub entrada: vk::PipelineLayout,
    /// Traduzido de WGSL na compilação, com as funções `posicionar` e `pintar`.
    pub shader: &'a [u8],
    pub leitura: &'a [vk::VertexInputBindingDescription],
    pub campos: &'a [vk::VertexInputAttributeDescription],
    pub distancia: vk::PipelineDepthStencilStateCreateInfo<'a>,
    pub mistura: vk::PipelineColorBlendAttachmentState,
}

pub fn montar(placa: &Rc<Placa>, pedido: &Pedido<'_>) -> Resultado<Recurso<vk::Pipeline>> {
    let codigo = read_spv(&mut Cursor::new(pedido.shader))?;
    let shader = recursos::criar_shader(placa, &codigo)?;
    let etapas = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(shader.alca)
            .name(c"posicionar"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(shader.alca)
            .name(c"pintar"),
    ];
    let cantos = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(pedido.leitura)
        .vertex_attribute_descriptions(pedido.campos);
    let montagem = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let area = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let preenchimento = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
    let amostras = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let canais = [pedido.mistura];
    let mistura = vk::PipelineColorBlendStateCreateInfo::default().attachments(&canais);
    let muda_na_hora = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dinamico = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&muda_na_hora);
    let formatos = [pedido.formato];
    let mut destino = vk::PipelineRenderingCreateInfo::default()
        .color_attachment_formats(&formatos)
        .depth_attachment_format(profundidade::FORMATO);
    let descricao = vk::GraphicsPipelineCreateInfo::default()
        .stages(&etapas)
        .vertex_input_state(&cantos)
        .input_assembly_state(&montagem)
        .viewport_state(&area)
        .rasterization_state(&preenchimento)
        .multisample_state(&amostras)
        .depth_stencil_state(&pedido.distancia)
        .color_blend_state(&mistura)
        .dynamic_state(&dinamico)
        .layout(pedido.entrada)
        .push_next(&mut destino);
    recursos::criar_receita(placa, &descricao)
}
