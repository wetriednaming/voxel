use std::rc::Rc;

use ash::vk;

use super::{placa::Placa, recursos};
use crate::Resultado;

/// Grava comandos, manda para a placa e espera ela terminar. Só serve para preparar o
/// jogo, porque esperar no meio de um quadro travaria a câmera.
pub fn enviar_e_esperar(
    placa: &Rc<Placa>,
    gravar: impl FnOnce(vk::CommandBuffer),
) -> Resultado<()> {
    let reserva = recursos::criar_reserva(placa)?;
    let pedido = vk::CommandBufferAllocateInfo::default()
        .command_pool(reserva.alca)
        .level(vk::CommandBufferLevel::PRIMARY)
        .command_buffer_count(1);
    let inicio =
        vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
    let api = &placa.api;
    // SAFETY: a reserva acabou de ser criada, e só esta função usa os comandos dela.
    unsafe {
        let comandos = api.allocate_command_buffers(&pedido)?[0];
        api.begin_command_buffer(comandos, &inicio)?;
        gravar(comandos);
        api.end_command_buffer(comandos)?;
        let lista = [vk::CommandBufferSubmitInfo::default().command_buffer(comandos)];
        let envio = vk::SubmitInfo2::default().command_buffer_infos(&lista);
        api.queue_submit2(placa.fila, &[envio], vk::Fence::null())?;
    }
    placa.esperar_parar()?;
    Ok(())
}
