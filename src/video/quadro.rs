use std::rc::Rc;

use ash::vk;
use glam::Mat4;

use super::{
    cadeia::{Imagem, imagem_inteira},
    chao::Chao,
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

/// A cor do céu, em valores lineares.
const CEU: [f32; 4] = [0.27, 0.50, 0.74, 1.0];

/// O que um quadro precisa para ser preparado enquanto outro ainda é desenhado.
pub struct Quadro {
    pub imagem_pronta: Recurso<vk::Semaphore>,
    terminou: Recurso<vk::Fence>,
    comandos: vk::CommandBuffer,
    reserva: Recurso<vk::CommandPool>,
    placa: Rc<Placa>,
}

impl Quadro {
    pub fn criar(placa: &Rc<Placa>) -> Resultado<Self> {
        let imagem_pronta = recursos::criar_semaforo(placa)?;
        let terminou = recursos::criar_cerca(placa)?;
        let reserva = recursos::criar_reserva(placa)?;
        let pedido = vk::CommandBufferAllocateInfo::default()
            .command_pool(reserva.alca)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        // SAFETY: a reserva acabou de ser criada nesta placa.
        let comandos = unsafe { placa.api.allocate_command_buffers(&pedido)?[0] };
        Ok(Self {
            imagem_pronta,
            terminou,
            comandos,
            reserva,
            placa: Rc::clone(placa),
        })
    }

    /// Espera a placa terminar a última vez que este quadro foi usado.
    pub fn esperar(&self) -> Resultado<()> {
        // SAFETY: a cerca pertence a este quadro.
        unsafe {
            self.placa
                .api
                .wait_for_fences(&[self.terminou.alca], true, u64::MAX)
        }
        .map_err(Into::into)
    }

    /// Só pode ser chamada depois de `esperar`.
    pub fn enviar(
        &self,
        imagem: &Imagem,
        tamanho: vk::Extent2D,
        chao: &Chao,
        visao: Mat4,
    ) -> Resultado<()> {
        self.gravar(imagem, tamanho, chao, visao)?;
        let comandos = [vk::CommandBufferSubmitInfo::default().command_buffer(self.comandos)];
        let espera = [vk::SemaphoreSubmitInfo::default()
            .semaphore(self.imagem_pronta.alca)
            .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];
        let avisa = [vk::SemaphoreSubmitInfo::default()
            .semaphore(imagem.desenho_pronto.alca)
            .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)];
        let envio = vk::SubmitInfo2::default()
            .wait_semaphore_infos(&espera)
            .command_buffer_infos(&comandos)
            .signal_semaphore_infos(&avisa);
        // SAFETY: os comandos acabaram de ser gravados, e a cerca está livre.
        unsafe {
            self.placa.api.reset_fences(&[self.terminou.alca])?;
            self.placa
                .api
                .queue_submit2(self.placa.fila, &[envio], self.terminou.alca)?;
        }
        Ok(())
    }

    fn gravar(
        &self,
        imagem: &Imagem,
        tamanho: vk::Extent2D,
        chao: &Chao,
        visao: Mat4,
    ) -> Resultado<()> {
        let api = &self.placa.api;
        let inicio = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let fundo = [vk::RenderingAttachmentInfo::default()
            .image_view(imagem.vista.alca)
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
            api.reset_command_pool(self.reserva.alca, vk::CommandPoolResetFlags::empty())?;
            api.begin_command_buffer(self.comandos, &inicio)?;
            self.mudar_uso(imagem.alca, Uso::Desenhar);
            api.cmd_begin_rendering(self.comandos, &desenho);
            chao.desenhar(self.comandos, tamanho, visao, CEU);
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
