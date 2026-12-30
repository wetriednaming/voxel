use std::{rc::Rc, slice};

use ash::vk;

use super::{
    placa::Placa,
    profundidade,
    receita::{self, Pedido, QUEM_LE_OS_DADOS},
    recursos::{self, Recurso},
};
use crate::{
    Resultado,
    painel::{COLUNAS, Linha},
};

const PONTOS_DA_LINHA: u32 = 6;

/// Um pixel de letra a cada tantos pixels de altura da janela.
const ALTURA_POR_ESCALA: u32 = 360;

const SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/painel.spv"));

/// O que o shader recebe a cada linha. A ordem é a mesma de `painel.wgsl`.
#[repr(C)]
struct Dados {
    letras: [u32; COLUNAS],
    tela: [f32; 2],
    linha: u32,
    escala: u32,
}

// O Vulkan só garante 128 bytes por desenho.
const _: () = assert!(size_of::<Dados>() <= 128);

/// O jeito de desenhar texto por cima do mundo.
pub struct Painel {
    receita: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    placa: Rc<Placa>,
}

impl Painel {
    /// Só serve para desenhar em imagens do formato pedido.
    pub fn criar(placa: &Rc<Placa>, formato: vk::Format) -> Resultado<Self> {
        let faixas = [vk::PushConstantRange::default()
            .stage_flags(QUEM_LE_OS_DADOS)
            .size(size_of::<Dados>() as u32)];
        let descricao = vk::PipelineLayoutCreateInfo::default().push_constant_ranges(&faixas);
        let entrada = recursos::criar_entrada(placa, &descricao)?;
        let receita = receita::montar(
            placa,
            &Pedido {
                formato: Some(formato),
                formato_da_distancia: profundidade::FORMATO,
                entrada: entrada.alca,
                shader: SHADER,
                vertice: c"posicionar",
                fragmento: c"pintar",
                leitura: &[],
                campos: &[],
                // Fica por cima de tudo, então a distância não importa.
                corte: vk::CullModeFlags::NONE,
                distancia: vk::PipelineDepthStencilStateCreateInfo::default(),
                mistura: misturar_pela_opacidade(),
            },
        )?;
        Ok(Self {
            receita,
            entrada,
            placa: Rc::clone(placa),
        })
    }

    /// Precisa ser chamada depois do desenho dos blocos, que já escolhe a área da tela.
    pub unsafe fn desenhar(
        &self,
        comandos: vk::CommandBuffer,
        tamanho: vk::Extent2D,
        linhas: &[Linha],
    ) {
        let api = &self.placa.api;
        // SAFETY: quem chama garante que os comandos estão no meio de um desenho. `Dados`
        // só tem números de 32 bits, sem espaço vazio entre eles.
        unsafe {
            api.cmd_bind_pipeline(comandos, vk::PipelineBindPoint::GRAPHICS, self.receita.alca);
            for (linha, letras) in (0..).zip(linhas) {
                let dados = Dados {
                    letras: *letras,
                    tela: [tamanho.width as f32, tamanho.height as f32],
                    linha,
                    escala: (tamanho.height / ALTURA_POR_ESCALA).max(1),
                };
                let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
                api.cmd_push_constants(comandos, self.entrada.alca, QUEM_LE_OS_DADOS, 0, bytes);
                api.cmd_draw(comandos, PONTOS_DA_LINHA, 1, 0, 0);
            }
        }
    }
}

fn misturar_pela_opacidade() -> vk::PipelineColorBlendAttachmentState {
    vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ZERO)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE)
        .alpha_blend_op(vk::BlendOp::ADD)
        .color_write_mask(vk::ColorComponentFlags::RGBA)
}
