//! Envia pedaços de terreno à placa no meio do jogo, sem esperar por ela. Só a medição usa,
//! enquanto o jogo não carrega terreno de verdade.

use std::{mem, rc::Rc, slice};

use ash::vk;

use super::{
    memoria::Tampao,
    placa::{Placa, pode_destruir},
    recursos::{self, Recurso},
};
use crate::{Resultado, malha::Retangulo};

/// Quantos pedaços podem estar a caminho da placa ao mesmo tempo.
const VAGAS: usize = 8;

pub struct Carga {
    vagas: Vec<Vaga>,
    proxima: usize,
    placa: Rc<Placa>,
}

struct Vaga {
    origem: Tampao,
    destino: Tampao,
    terminou: Recurso<vk::Fence>,
    comandos: vk::CommandBuffer,
    reserva: Recurso<vk::CommandPool>,
    cabem: usize,
}

impl Vaga {
    fn criar(placa: &Rc<Placa>, cabem: usize) -> Resultado<Self> {
        let bytes = cabem * size_of::<Retangulo>();
        let reserva = recursos::criar_reserva(placa)?;
        let pedido = vk::CommandBufferAllocateInfo::default()
            .command_pool(reserva.alca)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        // SAFETY: a reserva acabou de ser criada nesta placa.
        let comandos = unsafe { placa.api.allocate_command_buffers(&pedido)?[0] };
        Ok(Self {
            origem: Tampao::criar(
                placa,
                bytes,
                vk::BufferUsageFlags::TRANSFER_SRC,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?,
            destino: Tampao::criar(
                placa,
                bytes,
                vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::VERTEX_BUFFER,
                vk::MemoryPropertyFlags::DEVICE_LOCAL,
            )?,
            terminou: recursos::criar_cerca(placa)?,
            comandos,
            reserva,
            cabem,
        })
    }
}

impl Carga {
    /// `cabem` é o número de faces do maior pedaço.
    pub fn criar(placa: &Rc<Placa>, cabem: usize) -> Resultado<Self> {
        Ok(Self {
            vagas: (0..VAGAS)
                .map(|_| Vaga::criar(placa, cabem))
                .collect::<Resultado<_>>()?,
            proxima: 0,
            placa: Rc::clone(placa),
        })
    }

    /// Devolve `false` quando a placa ainda não terminou os pedaços anteriores. Nesse caso,
    /// nada foi enviado.
    pub fn enviar(&mut self, faces: &[Retangulo]) -> Resultado<bool> {
        let vaga = &self.vagas[self.proxima];
        let api = &self.placa.api;
        // SAFETY: a cerca pertence a esta vaga.
        if !unsafe { api.get_fence_status(vaga.terminou.alca)? } {
            return Ok(false);
        }
        if faces.is_empty() || faces.len() > vaga.cabem {
            return Err("um pedaço de terreno não cabe na vaga dele".into());
        }
        // SAFETY: `Retangulo` só tem números inteiros, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts(faces.as_ptr().cast(), size_of_val(faces)) };
        vaga.origem.escrever(&self.placa, bytes)?;
        let tudo = [vk::BufferCopy::default().size(bytes.len() as u64)];
        let inicio = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let lista = [vk::CommandBufferSubmitInfo::default().command_buffer(vaga.comandos)];
        let envio = vk::SubmitInfo2::default().command_buffer_infos(&lista);
        // SAFETY: a cerca abriu, então a placa não usa mais nada desta vaga.
        unsafe {
            api.reset_command_pool(vaga.reserva.alca, vk::CommandPoolResetFlags::empty())?;
            api.begin_command_buffer(vaga.comandos, &inicio)?;
            api.cmd_copy_buffer(
                vaga.comandos,
                vaga.origem.alca.alca,
                vaga.destino.alca.alca,
                &tudo,
            );
            api.end_command_buffer(vaga.comandos)?;
            api.reset_fences(&[vaga.terminou.alca])?;
            api.queue_submit2(self.placa.fila, &[envio], vaga.terminou.alca)?;
        }
        self.proxima = (self.proxima + 1) % VAGAS;
        Ok(true)
    }
}

impl Drop for Carga {
    fn drop(&mut self) {
        if !pode_destruir(self.placa.esperar_parar()) {
            eprintln!("A placa de vídeo não terminou de receber o terreno da medição.");
            mem::forget(mem::take(&mut self.vagas));
        }
    }
}
