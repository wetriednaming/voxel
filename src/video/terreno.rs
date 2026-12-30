use std::{rc::Rc, slice};

use ash::vk;

use super::{envio::enviar_e_esperar, memoria::Tampao, placa::Placa};
use crate::{Resultado, malha::Retangulo};

/// As faces do mundo, guardadas na placa de vídeo.
pub struct Terreno {
    pub faces: Tampao,
    pub quantas: u32,
}

impl Terreno {
    pub fn criar(placa: &Rc<Placa>, faces: &[Retangulo]) -> Resultado<Self> {
        // SAFETY: `Retangulo` só tem números de 32 bits, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts(faces.as_ptr().cast(), size_of_val(faces)) };
        let origem = Tampao::criar_com(placa, bytes)?;
        let destino = Tampao::criar(
            placa,
            bytes.len(),
            vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::VERTEX_BUFFER,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )?;
        let (_, faces_na_placa) =
            enviar_e_esperar(placa, (origem, destino), |comandos, (origem, destino)| {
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
            faces: faces_na_placa,
            quantas: faces.len() as u32,
        })
    }
}
