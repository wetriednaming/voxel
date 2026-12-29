use std::{io::Cursor, rc::Rc, slice};

use ash::{util::read_spv, vk};
use glam::Mat4;

use super::{
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

const SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/chao.spv"));

/// O que o shader recebe a cada quadro. A ordem é a mesma de `chao.wgsl`.
#[repr(C)]
struct Dados {
    visao: [f32; 16],
    ceu: [f32; 4],
}

/// O chão simples em que o jogador fica até o terreno existir.
pub struct Chao {
    pub formato: vk::Format,
    receita: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    placa: Rc<Placa>,
}

impl Chao {
    /// Só serve para desenhar em imagens do formato pedido.
    pub fn criar(placa: &Rc<Placa>, formato: vk::Format) -> Resultado<Self> {
        let faixas = [vk::PushConstantRange::default()
            .stage_flags(quem_le_os_dados())
            .size(size_of::<Dados>() as u32)];
        let descricao = vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&faixas);
        let entrada = recursos::criar_entrada(placa, &descricao)?;
        let codigo = read_spv(&mut Cursor::new(SHADER))?;
        let shader = recursos::criar_shader(placa, &codigo)?;
        let receita = criar_receita(placa, formato, entrada.alca, shader.alca)?;
        Ok(Self {
            formato,
            receita,
            entrada,
            placa: Rc::clone(placa),
        })
    }

    /// Precisa ser chamada entre o começo e o fim do desenho.
    pub unsafe fn desenhar(
        &self,
        comandos: vk::CommandBuffer,
        tamanho: vk::Extent2D,
        visao: Mat4,
        ceu: [f32; 4],
    ) {
        let api = &self.placa.api;
        let dados = Dados {
            visao: visao.to_cols_array(),
            ceu,
        };
        let area = vk::Viewport::default()
            .width(tamanho.width as f32)
            .height(tamanho.height as f32)
            .max_depth(1.0);
        // SAFETY: `Dados` só tem números de 32 bits, sem espaço vazio entre eles.
        // Quem chama garante que os comandos estão no meio de um desenho.
        unsafe {
            let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
            api.cmd_bind_pipeline(comandos, vk::PipelineBindPoint::GRAPHICS, self.receita.alca);
            api.cmd_set_viewport(comandos, 0, &[area]);
            api.cmd_set_scissor(comandos, 0, &[tamanho.into()]);
            api.cmd_push_constants(comandos, self.entrada.alca, quem_le_os_dados(), 0, bytes);
            api.cmd_draw(comandos, 4, 1, 0, 0);
        }
    }
}

fn quem_le_os_dados() -> vk::ShaderStageFlags {
    vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT
}

fn criar_receita(
    placa: &Rc<Placa>,
    formato: vk::Format,
    entrada: vk::PipelineLayout,
    shader: vk::ShaderModule,
) -> Resultado<Recurso<vk::Pipeline>> {
    let etapas = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(shader)
            .name(c"posicionar"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(shader)
            .name(c"pintar"),
    ];
    // Os quatro cantos são calculados no shader.
    let cantos = vk::PipelineVertexInputStateCreateInfo::default();
    let montagem = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_STRIP);
    let area = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let preenchimento = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
    let amostras = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let canais = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let mistura = vk::PipelineColorBlendStateCreateInfo::default().attachments(&canais);
    let muda_na_hora = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dinamico = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&muda_na_hora);
    let formatos = [formato];
    let mut destino =
        vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formatos);
    let descricao = vk::GraphicsPipelineCreateInfo::default()
        .stages(&etapas)
        .vertex_input_state(&cantos)
        .input_assembly_state(&montagem)
        .viewport_state(&area)
        .rasterization_state(&preenchimento)
        .multisample_state(&amostras)
        .color_blend_state(&mistura)
        .dynamic_state(&dinamico)
        .layout(entrada)
        .push_next(&mut destino);
    recursos::criar_receita(placa, &descricao)
}
