use std::rc::Rc;

use ash::vk;

use super::{
    cadeia::{Imagem, imagem_inteira},
    placa::Placa,
};
use crate::Resultado;

/// A cor do céu, em valores lineares.
const CEU: [f32; 4] = [0.27, 0.50, 0.74, 1.0];

/// O que um quadro precisa para ser preparado enquanto outro ainda é desenhado.
pub struct Quadro {
    pub imagem_pronta: vk::Semaphore,
    terminou: vk::Fence,
    comandos: vk::CommandBuffer,
    reserva: vk::CommandPool,
    placa: Rc<Placa>,
}

impl Quadro {
    pub fn criar(placa: &Rc<Placa>) -> Resultado<Self> {
        let descricao = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::TRANSIENT)
            .queue_family_index(placa.familia);
        // Já nasce liberada, porque o primeiro quadro não tem o que esperar.
        let liberada = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        // SAFETY: a placa fica guardada junto com tudo o que é criado aqui.
        unsafe {
            let reserva = placa.api.create_command_pool(&descricao, None)?;
            let pedido = vk::CommandBufferAllocateInfo::default()
                .command_pool(reserva)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1);
            Ok(Self {
                imagem_pronta: placa
                    .api
                    .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?,
                terminou: placa.api.create_fence(&liberada, None)?,
                comandos: placa.api.allocate_command_buffers(&pedido)?[0],
                reserva,
                placa: Rc::clone(placa),
            })
        }
    }

    /// Espera a placa terminar a última vez que este quadro foi usado.
    pub fn esperar(&self) -> Resultado<()> {
        // SAFETY: a cerca pertence a este quadro.
        unsafe {
            self.placa
                .api
                .wait_for_fences(&[self.terminou], true, u64::MAX)
        }
        .map_err(Into::into)
    }

    /// Só pode ser chamada depois de `esperar`.
    pub fn enviar(&self, imagem: &Imagem, tamanho: vk::Extent2D) -> Resultado<()> {
        self.gravar(imagem, tamanho)?;
        let comandos = [vk::CommandBufferSubmitInfo::default().command_buffer(self.comandos)];
        let espera = [vk::SemaphoreSubmitInfo::default()
            .semaphore(self.imagem_pronta)
            .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];
        let avisa = [vk::SemaphoreSubmitInfo::default()
            .semaphore(imagem.desenho_pronto)
            .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)];
        let envio = vk::SubmitInfo2::default()
            .wait_semaphore_infos(&espera)
            .command_buffer_infos(&comandos)
            .signal_semaphore_infos(&avisa);
        // SAFETY: os comandos acabaram de ser gravados, e a cerca está livre.
        unsafe {
            self.placa.api.reset_fences(&[self.terminou])?;
            self.placa
                .api
                .queue_submit2(self.placa.fila, &[envio], self.terminou)?;
        }
        Ok(())
    }

    fn gravar(&self, imagem: &Imagem, tamanho: vk::Extent2D) -> Resultado<()> {
        let api = &self.placa.api;
        let inicio = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let fundo = [vk::RenderingAttachmentInfo::default()
            .image_view(imagem.vista)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(vk::ClearValue {
                color: vk::ClearColorValue { float32: CEU },
            })];
        let desenho = vk::RenderingInfo::default()
            .render_area(tamanho.into())
            .layer_count(1)
            .color_attachments(&fundo);
        // SAFETY: a placa já terminou o uso anterior destes comandos.
        unsafe {
            api.reset_command_pool(self.reserva, vk::CommandPoolResetFlags::empty())?;
            api.begin_command_buffer(self.comandos, &inicio)?;
            self.mudar_uso(imagem.alca, Uso::Desenhar);
            api.cmd_begin_rendering(self.comandos, &desenho);
            api.cmd_end_rendering(self.comandos);
            self.mudar_uso(imagem.alca, Uso::Mostrar);
            api.end_command_buffer(self.comandos)?;
        }
        Ok(())
    }

    /// Precisa ser chamada entre o começo e o fim da gravação dos comandos.
    unsafe fn mudar_uso(&self, imagem: vk::Image, uso: Uso) {
        let saida = vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT;
        let escrita = vk::AccessFlags2::COLOR_ATTACHMENT_WRITE;
        let barreira = vk::ImageMemoryBarrier2::default()
            .image(imagem)
            .subresource_range(imagem_inteira())
            .src_stage_mask(saida)
            .dst_stage_mask(saida);
        let barreira = match uso {
            Uso::Desenhar => barreira
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .dst_access_mask(escrita),
            Uso::Mostrar => barreira
                .old_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::PRESENT_SRC_KHR)
                .src_access_mask(escrita),
        };
        let barreiras = [barreira];
        let pedido = vk::DependencyInfo::default().image_memory_barriers(&barreiras);
        // SAFETY: quem chama garante que os comandos estão sendo gravados.
        unsafe { self.placa.api.cmd_pipeline_barrier2(self.comandos, &pedido) };
    }
}

#[derive(Clone, Copy)]
enum Uso {
    Desenhar,
    Mostrar,
}

impl Drop for Quadro {
    fn drop(&mut self) {
        // SAFETY: o `Video` espera a placa parar antes de largar os quadros.
        unsafe {
            self.placa.api.destroy_semaphore(self.imagem_pronta, None);
            self.placa.api.destroy_fence(self.terminou, None);
            self.placa.api.destroy_command_pool(self.reserva, None);
        }
    }
}
