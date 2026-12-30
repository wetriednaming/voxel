use std::rc::Rc;

use ash::vk;

use super::{
    blocos::CEU,
    cadeia::{Cadeia, imagem_inteira},
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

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

    /// Só pode ser chamada depois de `esperar`. `antes` põe os comandos que vêm antes de
    /// começar a desenhar na janela, e `desenhar`, os do desenho.
    pub fn enviar(
        &self,
        cadeia: &Cadeia,
        indice: u32,
        antes: impl FnOnce(vk::CommandBuffer),
        desenhar: impl FnOnce(vk::CommandBuffer),
    ) -> Resultado<()> {
        self.gravar(cadeia, indice, antes, desenhar)?;
        let imagem = &cadeia.imagens[indice as usize];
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
        cadeia: &Cadeia,
        indice: u32,
        antes: impl FnOnce(vk::CommandBuffer),
        desenhar: impl FnOnce(vk::CommandBuffer),
    ) -> Resultado<()> {
        let api = &self.placa.api;
        let imagem = &cadeia.imagens[indice as usize];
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
        // Zero é o infinito, como a câmera calcula.
        let longe = vk::RenderingAttachmentInfo::default()
            .image_view(cadeia.profundidade.vista.alca)
            .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE);
        let desenho = vk::RenderingInfo::default()
            .render_area(cadeia.tamanho.into())
            .layer_count(1)
            .color_attachments(&fundo)
            .depth_attachment(&longe);
        // SAFETY: a placa já terminou o uso anterior destes comandos.
        unsafe {
            api.reset_command_pool(self.reserva.alca, vk::CommandPoolResetFlags::empty())?;
            api.begin_command_buffer(self.comandos, &inicio)?;
            antes(self.comandos);
            self.mudar_uso(imagem.alca, Uso::Desenhar);
            self.mudar_uso(cadeia.profundidade.imagem.alca, Uso::Medir);
            api.cmd_begin_rendering(self.comandos, &desenho);
            desenhar(self.comandos);
            api.cmd_end_rendering(self.comandos);
            self.mudar_uso(imagem.alca, Uso::Mostrar);
            api.end_command_buffer(self.comandos)?;
        }
        Ok(())
    }

    /// Precisa ser chamada entre o começo e o fim da gravação dos comandos.
    unsafe fn mudar_uso(&self, imagem: vk::Image, uso: Uso) {
        let cor = vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT;
        let escrita = vk::AccessFlags2::COLOR_ATTACHMENT_WRITE;
        let barreira = vk::ImageMemoryBarrier2::default().image(imagem);
        let barreira = match uso {
            Uso::Desenhar => barreira
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR))
                .src_stage_mask(cor)
                .dst_stage_mask(cor)
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .dst_access_mask(escrita),
            Uso::Medir => {
                let teste = vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS
                    | vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS;
                let grava = vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE;
                // Os dois quadros da fila dividem a mesma imagem de profundidade.
                barreira
                    .subresource_range(imagem_inteira(vk::ImageAspectFlags::DEPTH))
                    .src_stage_mask(teste)
                    .src_access_mask(grava)
                    .dst_stage_mask(teste)
                    .dst_access_mask(grava | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ)
                    .old_layout(vk::ImageLayout::UNDEFINED)
                    .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            }
            Uso::Mostrar => barreira
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR))
                .src_stage_mask(cor)
                .dst_stage_mask(cor)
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
    Medir,
    Mostrar,
}
