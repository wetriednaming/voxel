use std::{io::Cursor, rc::Rc, slice};

use ash::{util::read_spv, vk};
use glam::{DVec3, Mat4, Vec3};

use super::{
    Cena,
    placa::Placa,
    profundidade,
    recursos::{self, Recurso},
};
use crate::Resultado;

/// A cor do céu, em valores lineares.
pub const CEU: [f32; 4] = [0.27, 0.50, 0.74, 1.0];

/// Até onde o chão é desenhado, em blocos. É onde a neblina o esconde.
const ALCANCE_DO_CHAO: f64 = 160.0;

/// Cada caixa tem seis faces de dois triângulos.
const PONTOS_DA_CAIXA: u32 = 36;

const SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/blocos.spv"));

/// O que o shader recebe a cada quadro. A ordem é a mesma de `blocos.wgsl`.
#[repr(C)]
struct Dados {
    visao: [f32; 16],
    ceu: [f32; 4],
    olhos: [f32; 4],
    canto: [f32; 4],
    tamanho: [f32; 4],
}

// O Vulkan só garante 128 bytes por desenho. Um campo a mais falharia em algumas placas.
const _: () = assert!(size_of::<Dados>() <= 128);

/// Desenha o chão e as caixas da pista, até o terreno existir.
pub struct Blocos {
    pub formato: vk::Format,
    receita: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    placa: Rc<Placa>,
}

impl Blocos {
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
        cena: &Cena<'_>,
    ) {
        let api = &self.placa.api;
        let area = vk::Viewport::default()
            .width(tamanho.width as f32)
            .height(tamanho.height as f32)
            .max_depth(1.0);
        // SAFETY: quem chama garante que os comandos estão no meio de um desenho.
        unsafe {
            api.cmd_bind_pipeline(comandos, vk::PipelineBindPoint::GRAPHICS, self.receita.alca);
            api.cmd_set_viewport(comandos, 0, &[area]);
            api.cmd_set_scissor(comandos, 0, &[tamanho.into()]);
        }
        let desenhar_caixa = |canto: DVec3, tamanho: DVec3, tom: f32| {
            let dados = Dados {
                visao: visao.to_cols_array(),
                ceu: CEU,
                olhos: juntar(cena.olhos.rem_euclid(DVec3::splat(2.0)), 0.0),
                canto: juntar(canto - cena.olhos, tom),
                tamanho: juntar(tamanho, 0.0),
            };
            // SAFETY: `Dados` só tem números de 32 bits, sem espaço vazio entre eles.
            // A receita acabou de ser ligada a estes comandos.
            unsafe {
                let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
                api.cmd_push_constants(comandos, self.entrada.alca, quem_le_os_dados(), 0, bytes);
                api.cmd_draw(comandos, PONTOS_DA_CAIXA, 1, 0, 0);
            }
        };
        // O chão não tem fim: ele acompanha o jogador, e só o xadrez fica no lugar.
        let meio = DVec3::new(ALCANCE_DO_CHAO, 1.0, ALCANCE_DO_CHAO);
        let abaixo = DVec3::new(cena.olhos.x, 0.0, cena.olhos.z);
        desenhar_caixa(abaixo - meio, meio * DVec3::new(2.0, 1.0, 2.0), 0.0);
        for caixa in cena.caixas {
            let tamanho = caixa.maior - caixa.menor;
            desenhar_caixa(caixa.menor.as_dvec3(), tamanho.as_dvec3(), 1.0);
        }
    }
}

/// O quarto número completa o grupo de quatro que o shader espera.
fn juntar(ponto: DVec3, quarto: f32) -> [f32; 4] {
    let Vec3 { x, y, z } = ponto.as_vec3();
    [x, y, z, quarto]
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
    // Os cantos são calculados no shader.
    let cantos = vk::PipelineVertexInputStateCreateInfo::default();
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
