use std::{io::Cursor, mem::offset_of, rc::Rc, slice};

use ash::{util::read_spv, vk};
use glam::Mat4;

use super::{
    Cena,
    placa::Placa,
    profundidade,
    recursos::{self, Recurso},
    texturas::Texturas,
};
use crate::{Resultado, malha::Retangulo, texturas::TEXTURAS};

/// A cor do céu, em valores lineares.
pub const CEU: [f32; 4] = [0.27, 0.50, 0.74, 1.0];

/// Cada face tem dois triângulos.
const PONTOS_DA_FACE: u32 = 6;

const SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/blocos.spv"));

/// O que o shader recebe a cada quadro. A ordem é a mesma de `blocos.wgsl`.
#[repr(C)]
struct Dados {
    visao: [f32; 16],
    ceu: [f32; 4],
    bloco: [i32; 4],
    sobra: [f32; 4],
}

// O Vulkan só garante 128 bytes por desenho. Um campo a mais falharia em algumas placas.
const _: () = assert!(size_of::<Dados>() <= 128);

/// O jeito de desenhar as faces do terreno.
pub struct Blocos {
    pub formato: vk::Format,
    receita: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    placa: Rc<Placa>,
}

impl Blocos {
    /// Só serve para desenhar em imagens do formato pedido.
    pub fn criar(placa: &Rc<Placa>, formato: vk::Format, texturas: &Texturas) -> Resultado<Self> {
        let conjuntos = [texturas.formato_do_conjunto.alca];
        let faixas = [vk::PushConstantRange::default()
            .stage_flags(quem_le_os_dados())
            .size(size_of::<Dados>() as u32)];
        let descricao = vk::PipelineLayoutCreateInfo::default()
            .set_layouts(&conjuntos)
            .push_constant_ranges(&faixas);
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
        cena: &Cena<'_>,
    ) {
        let api = &self.placa.api;
        let area = vk::Viewport::default()
            .width(tamanho.width as f32)
            .height(tamanho.height as f32)
            .max_depth(1.0);
        let bloco = cena.olhos.floor();
        let primeira = (cena.estilo * TEXTURAS.len()) as i32;
        let dados = Dados {
            visao: visao.to_cols_array(),
            ceu: CEU,
            bloco: bloco.as_ivec3().extend(primeira).to_array(),
            sobra: (cena.olhos - bloco).as_vec3().extend(0.0).to_array(),
        };
        // SAFETY: quem chama garante que os comandos estão no meio de um desenho. `Dados`
        // só tem números de 32 bits, sem espaço vazio entre eles. As texturas e as faces
        // vivem até a placa parar.
        unsafe {
            api.cmd_bind_pipeline(comandos, vk::PipelineBindPoint::GRAPHICS, self.receita.alca);
            api.cmd_set_viewport(comandos, 0, &[area]);
            api.cmd_set_scissor(comandos, 0, &[tamanho.into()]);
            api.cmd_bind_descriptor_sets(
                comandos,
                vk::PipelineBindPoint::GRAPHICS,
                self.entrada.alca,
                0,
                &[cena.texturas.conjunto],
                &[],
            );
            let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
            api.cmd_push_constants(comandos, self.entrada.alca, quem_le_os_dados(), 0, bytes);
            api.cmd_bind_vertex_buffers(comandos, 0, &[cena.terreno.faces.alca.alca], &[0]);
            api.cmd_draw(comandos, PONTOS_DA_FACE, cena.terreno.quantas, 0, 0);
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
    // A placa lê um retângulo por face, e o shader calcula os cantos dele.
    let leitura = [vk::VertexInputBindingDescription::default()
        .stride(size_of::<Retangulo>() as u32)
        .input_rate(vk::VertexInputRate::INSTANCE)];
    let campos = [
        (vk::Format::R32G32B32_SINT, offset_of!(Retangulo, canto)),
        (vk::Format::R32G32_SINT, offset_of!(Retangulo, tamanho)),
        (vk::Format::R32G32_UINT, offset_of!(Retangulo, direcao)),
    ];
    let mut lugar = 0;
    let campos = campos.map(|(formato, inicio)| {
        let campo = vk::VertexInputAttributeDescription::default()
            .location(lugar)
            .format(formato)
            .offset(inicio as u32);
        lugar += 1;
        campo
    });
    let cantos = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&leitura)
        .vertex_attribute_descriptions(&campos);
    let montagem = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let area = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let preenchimento = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
    let amostras = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    // Mais perto é maior, como a câmera calcula.
    let distancia = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(true)
        .depth_compare_op(vk::CompareOp::GREATER);
    let canais = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let mistura = vk::PipelineColorBlendStateCreateInfo::default().attachments(&canais);
    let muda_na_hora = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dinamico = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&muda_na_hora);
    let formatos = [formato];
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
        .depth_stencil_state(&distancia)
        .color_blend_state(&mistura)
        .dynamic_state(&dinamico)
        .layout(entrada)
        .push_next(&mut destino);
    recursos::criar_receita(placa, &descricao)
}
