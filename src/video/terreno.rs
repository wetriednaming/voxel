use std::{rc::Rc, slice};

use ash::vk;

use super::{envio::enviar_e_esperar, memoria::Tampao, placa::Placa};
use crate::Resultado;

/// As faces do mundo, guardadas na placa de vídeo.
pub struct Terreno {
    pub faces: Tampao,
    pub quantas: u32,
}

impl Terreno {
    /// `T` é `Retangulo` ou, na medição da luz, `FaceComQuinas`.
    pub fn criar<T: Copy>(placa: &Rc<Placa>, faces: &[T]) -> Resultado<Self> {
        // SAFETY: os dois tipos só têm números de 32 bits, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts(faces.as_ptr().cast(), size_of_val(faces)) };
        let origem = Tampao::criar_com(placa, bytes)?;
        let destino = Tampao::criar(
            placa,
            bytes.len(),
            vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::VERTEX_BUFFER,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )?;
        enviar_e_esperar(placa, |comandos| {
            let tudo = [vk::BufferCopy::default().size(bytes.len() as u64)];
            // SAFETY: os dois lados têm o mesmo tamanho. Esperar a placa parar, logo
            // depois, garante que a cópia termina antes do primeiro desenho.
            unsafe {
                placa
                    .api
                    .cmd_copy_buffer(comandos, origem.alca.alca, destino.alca.alca, &tudo);
            }
        })?;
        Ok(Self {
            faces: destino,
            quantas: faces.len() as u32,
        })
    }
}
