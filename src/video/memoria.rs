use std::{ptr, rc::Rc};

use ash::vk;

use super::{
    placa::Placa,
    recursos::{self, Recurso},
};
use crate::Resultado;

/// Reserva memória para um pedido, com as qualidades que o uso exige.
pub fn reservar(
    placa: &Rc<Placa>,
    pedido: vk::MemoryRequirements,
    qualidades: vk::MemoryPropertyFlags,
) -> Resultado<Recurso<vk::DeviceMemory>> {
    // SAFETY: a placa existe durante toda a função.
    let tipos = unsafe {
        placa
            .instancia
            .api
            .get_physical_device_memory_properties(placa.fisica)
    };
    let tipo = escolher(&tipos, pedido.memory_type_bits, qualidades)
        .ok_or("a placa de vídeo não tem a memória que o jogo precisa. Atualize o driver")?;
    recursos::reservar_memoria(
        placa,
        &vk::MemoryAllocateInfo::default()
            .allocation_size(pedido.size)
            .memory_type_index(tipo),
    )
}

/// Cria uma imagem que só a placa lê e escreve.
pub fn criar_imagem(
    placa: &Rc<Placa>,
    descricao: &vk::ImageCreateInfo<'_>,
) -> Resultado<(Recurso<vk::Image>, Recurso<vk::DeviceMemory>)> {
    let imagem = recursos::criar_imagem(placa, descricao)?;
    // SAFETY: a imagem acabou de ser criada nesta placa.
    let pedido = unsafe { placa.api.get_image_memory_requirements(imagem.alca) };
    let memoria = reservar(placa, pedido, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    // SAFETY: a memória tem o tamanho e o tipo que a imagem pediu.
    unsafe {
        placa.api.bind_image_memory(imagem.alca, memoria.alca, 0)?;
    }
    Ok((imagem, memoria))
}

/// Uma fileira de bytes na memória. A ordem dos campos é a ordem de destruir.
pub struct Tampao {
    pub alca: Recurso<vk::Buffer>,
    memoria: Recurso<vk::DeviceMemory>,
}

impl Tampao {
    pub fn criar(
        placa: &Rc<Placa>,
        tamanho: usize,
        uso: vk::BufferUsageFlags,
        qualidades: vk::MemoryPropertyFlags,
    ) -> Resultado<Self> {
        let descricao = vk::BufferCreateInfo::default()
            .size(tamanho as u64)
            .usage(uso);
        let alca = recursos::criar_tampao(placa, &descricao)?;
        // SAFETY: o tampão acabou de ser criado nesta placa.
        let pedido = unsafe { placa.api.get_buffer_memory_requirements(alca.alca) };
        let memoria = reservar(placa, pedido, qualidades)?;
        // SAFETY: a memória tem o tamanho e o tipo que o tampão pediu.
        unsafe {
            placa.api.bind_buffer_memory(alca.alca, memoria.alca, 0)?;
        }
        Ok(Self { alca, memoria })
    }

    /// Guarda os bytes em um lugar de onde a placa consegue copiar.
    pub fn criar_com(placa: &Rc<Placa>, bytes: &[u8]) -> Resultado<Self> {
        let tampao = Self::criar(
            placa,
            bytes.len(),
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let memoria = tampao.memoria.alca;
        // SAFETY: a memória é visível ao processador, tem pelo menos este tamanho e
        // ninguém mais a usa ainda.
        unsafe {
            let destino = placa.api.map_memory(
                memoria,
                0,
                bytes.len() as u64,
                vk::MemoryMapFlags::empty(),
            )?;
            ptr::copy_nonoverlapping(bytes.as_ptr(), destino.cast(), bytes.len());
            placa.api.unmap_memory(memoria);
        }
        Ok(tampao)
    }
}

impl Tampao {
    /// Só serve para um tampão que o processador enxerga e que a placa não está usando.
    pub fn escrever(&self, placa: &Placa, bytes: &[u8]) -> Resultado<()> {
        // SAFETY: vale a garantia desta função, e quem chama não passa do tamanho.
        unsafe {
            let destino = self.abrir(placa, bytes.len())?;
            ptr::copy_nonoverlapping(bytes.as_ptr(), destino, bytes.len());
            placa.api.unmap_memory(self.memoria.alca);
        }
        Ok(())
    }

    /// Vale a mesma condição de `escrever`.
    pub fn ler(&self, placa: &Placa, tamanho: usize) -> Resultado<Vec<u8>> {
        let mut bytes = vec![0; tamanho];
        // SAFETY: vale a garantia desta função, e quem chama não passa do tamanho.
        unsafe {
            let origem = self.abrir(placa, tamanho)?;
            ptr::copy_nonoverlapping(origem, bytes.as_mut_ptr(), tamanho);
            placa.api.unmap_memory(self.memoria.alca);
        }
        Ok(bytes)
    }

    unsafe fn abrir(&self, placa: &Placa, tamanho: usize) -> Resultado<*mut u8> {
        let nada = vk::MemoryMapFlags::empty();
        // SAFETY: vale a garantia de quem chama.
        let lugar = unsafe {
            placa
                .api
                .map_memory(self.memoria.alca, 0, tamanho as u64, nada)?
        };
        Ok(lugar.cast())
    }
}

/// Procura a primeira memória que o pedido aceita e que tem todas as qualidades.
fn escolher(
    tipos: &vk::PhysicalDeviceMemoryProperties,
    aceitas: u32,
    qualidades: vk::MemoryPropertyFlags,
) -> Option<u32> {
    (0..)
        .zip(tipos.memory_types_as_slice())
        .find_map(|(indice, tipo)| {
            let serve = aceitas & (1 << indice) != 0 && tipo.property_flags.contains(qualidades);
            serve.then_some(indice)
        })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escolhe_uma_memoria_aceita_com_as_qualidades_pedidas() {
        let da_placa = vk::MemoryPropertyFlags::DEVICE_LOCAL;
        let visivel = vk::MemoryPropertyFlags::HOST_VISIBLE;
        let mut tipos = vk::PhysicalDeviceMemoryProperties {
            memory_type_count: 3,
            ..Default::default()
        };
        tipos.memory_types[0].property_flags = da_placa;
        tipos.memory_types[1].property_flags = visivel;
        tipos.memory_types[2].property_flags = da_placa;
        assert_eq!(escolher(&tipos, 0b110, da_placa), Some(2));
        assert_eq!(escolher(&tipos, 0b111, visivel), Some(1));
        assert_eq!(escolher(&tipos, 0b010, da_placa), None);
        assert_eq!(escolher(&tipos, 0b111, da_placa | visivel), None);
    }
}
