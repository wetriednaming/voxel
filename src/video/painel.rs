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
/// Uma linha inteira, com a margem dos dois lados, em pixels de letra. Acompanha as medidas
/// de `painel.wgsl`.
const LARGURA_DA_LINHA: u32 = COLUNAS as u32 * 6 + 3 + 2 * 4;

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
                    escala: escolher_escala(tamanho),
                };
                let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
                api.cmd_push_constants(comandos, self.entrada.alca, QUEM_LE_OS_DADOS, 0, bytes);
                api.cmd_draw(comandos, PONTOS_DA_LINHA, 1, 0, 0);
            }
        }
    }
}

/// A letra cresce com a janela, mas nunca a ponto de cortar os números.
fn escolher_escala(tamanho: vk::Extent2D) -> u32 {
    let pela_altura = tamanho.height / ALTURA_POR_ESCALA;
    pela_altura.min(tamanho.width / LARGURA_DA_LINHA).max(1)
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_numeros_cabem_na_janela_estreita() {
        let escolher = |width, height| escolher_escala(vk::Extent2D { width, height });
        assert_eq!(escolher(1280, 720), 2);
        assert_eq!(escolher(1920, 1080), 3);
        assert_eq!(escolher(192, 767), 1);
        for largura in LARGURA_DA_LINHA..2000 {
            assert!(escolher(largura, 2000) * LARGURA_DA_LINHA <= largura);
        }
    }
}
