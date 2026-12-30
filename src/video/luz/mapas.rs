//! O desenho dos mapas de sombra, vistos do sol.

use ash::vk;

use super::{LADO_DO_MAPA, Luz, Terreno, Vista, imagem_inteira};

#[derive(Clone, Copy)]
pub enum Uso {
    Desenhar,
    Ler,
}

impl Luz {
    /// Precisa ser chamada depois de `preparar`, com os comandos sendo gravados e antes do
    /// começo do desenho.
    pub unsafe fn desenhar_mapas(
        &self,
        comandos: vk::CommandBuffer,
        quadro: usize,
        vista: &Vista,
        faces: &Terreno,
    ) {
        if self.faltam.is_empty() {
            return;
        }
        let tamanho = vk::Extent2D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
        };
        let faltam = || self.faltam.iter().copied();
        // SAFETY: vale a garantia de quem chama.
        unsafe { self.mudar_mapas(comandos, faltam(), Uso::Desenhar) };
        for camada in faltam() {
            let longe = vk::RenderingAttachmentInfo::default()
                .image_view(self.vistas[camada].alca)
                .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                });
            let desenho = vk::RenderingInfo::default()
                .render_area(tamanho.into())
                .layer_count(1)
                .depth_attachment(&longe);
            // SAFETY: vale a garantia de quem chama.
            unsafe {
                self.placa.api.cmd_begin_rendering(comandos, &desenho);
                self.ligar(
                    comandos,
                    self.da_sombra[usize::from(vista.partes.mostra_fachos())].alca,
                    quadro,
                    tamanho,
                    vista,
                    camada,
                );
                self.ligar_faces(comandos, faces);
                // A sombra é vista do sol. A ordem a partir dos olhos não ajuda aqui.
                self.placa
                    .api
                    .cmd_draw(comandos, super::PONTOS_DA_FACE, faces.quantas, 0, 0);
                self.placa.api.cmd_end_rendering(comandos);
            }
        }
        // SAFETY: vale a garantia de quem chama.
        unsafe { self.mudar_mapas(comandos, faltam(), Uso::Ler) };
    }

    pub(super) unsafe fn mudar_mapas(
        &self,
        comandos: vk::CommandBuffer,
        camadas: impl Iterator<Item = usize>,
        uso: Uso,
    ) {
        let teste = vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS
            | vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS;
        let grava = vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE;
        // Quem lê os mapas é a pintura e a conta do ar.
        let leitura =
            vk::PipelineStageFlags2::FRAGMENT_SHADER | vk::PipelineStageFlags2::COMPUTE_SHADER;
        let barreira = match uso {
            // O que estava na camada não é aproveitado. A espera é pelo quadro anterior, que
            // ainda pode estar lendo.
            Uso::Desenhar => vk::ImageMemoryBarrier2::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .src_stage_mask(leitura)
                .dst_stage_mask(teste)
                .dst_access_mask(grava | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ),
            Uso::Ler => vk::ImageMemoryBarrier2::default()
                .old_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_stage_mask(teste)
                .src_access_mask(grava)
                .dst_stage_mask(leitura)
                .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ),
        }
        .image(self.mapas.alca);
        let profundidade = imagem_inteira(vk::ImageAspectFlags::DEPTH);
        let barreiras: Vec<_> = camadas
            .map(|camada| barreira.subresource_range(profundidade.base_array_layer(camada as u32)))
            .collect();
        let pedido = vk::DependencyInfo::default().image_memory_barriers(&barreiras);
        // SAFETY: vale a garantia de `desenhar_mapas`.
        unsafe { self.placa.api.cmd_pipeline_barrier2(comandos, &pedido) };
    }
}
