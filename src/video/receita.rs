use std::{ffi::CStr, io::Cursor, rc::Rc};

use ash::{util::read_spv, vk};

use super::{
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

/// As etapas do shader que recebem os dados de cada desenho.
pub const QUEM_LE_OS_DADOS: vk::ShaderStageFlags = vk::ShaderStageFlags::from_raw(
    vk::ShaderStageFlags::VERTEX.as_raw() | vk::ShaderStageFlags::FRAGMENT.as_raw(),
);

/// O que muda de um jeito de desenhar para outro.
pub struct Pedido<'a> {
    /// O da imagem pintada. Sem ele, o desenho só grava a distância, e ninguém pinta.
    pub formato: Option<vk::Format>,
    pub formato_da_distancia: vk::Format,
    pub entrada: vk::PipelineLayout,
    /// Traduzido de WGSL na compilação.
    pub shader: &'a [u8],
    /// O nome da função que põe os cantos no lugar e da que pinta.
    pub vertice: &'a CStr,
    pub fragmento: &'a CStr,
    pub leitura: &'a [vk::VertexInputBindingDescription],
    pub campos: &'a [vk::VertexInputAttributeDescription],
    /// O lado das faces que a placa nem desenha.
    pub corte: vk::CullModeFlags,
    pub distancia: vk::PipelineDepthStencilStateCreateInfo<'a>,
    pub mistura: vk::PipelineColorBlendAttachmentState,
}

/// Uma conta que a placa faz sem desenhar nada.
pub fn montar_conta(
    placa: &Rc<Placa>,
    entrada: vk::PipelineLayout,
    shader: &[u8],
    nome: &CStr,
) -> Resultado<Recurso<vk::Pipeline>> {
    let codigo = read_spv(&mut Cursor::new(shader))?;
    let shader = recursos::criar_shader(placa, &codigo)?;
    let etapa = vk::PipelineShaderStageCreateInfo::default()
        .stage(vk::ShaderStageFlags::COMPUTE)
        .module(shader.alca)
        .name(nome);
    let descricao = vk::ComputePipelineCreateInfo::default()
        // Deixa a conta começar em um grupo que não é o primeiro.
        .flags(vk::PipelineCreateFlags::DISPATCH_BASE)
        .stage(etapa)
        .layout(entrada);
    recursos::criar_receita_de_conta(placa, &descricao)
}

pub fn montar(placa: &Rc<Placa>, pedido: &Pedido<'_>) -> Resultado<Recurso<vk::Pipeline>> {
    let codigo = read_spv(&mut Cursor::new(pedido.shader))?;
    let shader = recursos::criar_shader(placa, &codigo)?;
    let etapa = |quando, nome| {
        vk::PipelineShaderStageCreateInfo::default()
            .stage(quando)
            .module(shader.alca)
            .name(nome)
    };
    let etapas = [
        etapa(vk::ShaderStageFlags::VERTEX, pedido.vertice),
        etapa(vk::ShaderStageFlags::FRAGMENT, pedido.fragmento),
    ];
    // Quem só guarda a distância pode não ter o que calcular em cada pixel.
    let etapas = &etapas[..if pedido.fragmento.is_empty() { 1 } else { 2 }];
    let cantos = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(pedido.leitura)
        .vertex_attribute_descriptions(pedido.campos);
    let montagem = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let area = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let preenchimento = vk::PipelineRasterizationStateCreateInfo::default()
        .cull_mode(pedido.corte)
        .line_width(1.0);
    let amostras = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let canais = [pedido.mistura];
    let formatos = pedido.formato.as_slice();
    let mistura =
        vk::PipelineColorBlendStateCreateInfo::default().attachments(&canais[..formatos.len()]);
    let muda_na_hora = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dinamico = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&muda_na_hora);
    let mut destino = vk::PipelineRenderingCreateInfo::default()
        .color_attachment_formats(formatos)
        .depth_attachment_format(pedido.formato_da_distancia);
    let descricao = vk::GraphicsPipelineCreateInfo::default()
        .stages(etapas)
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
