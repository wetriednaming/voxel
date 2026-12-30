//! Objetos do Vulkan que se destroem sozinhos. Assim, quando uma criação falha no
//! meio, o que já foi criado não fica vivo.

use std::{rc::Rc, slice};

use ash::vk;

use super::placa::Placa;
use crate::Resultado;

pub struct Recurso<T: Copy> {
    pub alca: T,
    destruir: unsafe fn(&ash::Device, T),
    placa: Rc<Placa>,
}

impl<T: Copy> Recurso<T> {
    fn guardar(placa: &Rc<Placa>, alca: T, destruir: unsafe fn(&ash::Device, T)) -> Self {
        Self {
            alca,
            destruir,
            placa: Rc::clone(placa),
        }
    }
}

impl<T: Copy> Drop for Recurso<T> {
    fn drop(&mut self) {
        // SAFETY: quem larga um recurso espera antes a placa parar de usar.
        unsafe { (self.destruir)(&self.placa.api, self.alca) };
    }
}

pub fn criar_semaforo(placa: &Rc<Placa>) -> Resultado<Recurso<vk::Semaphore>> {
    let descricao = vk::SemaphoreCreateInfo::default();
    // SAFETY: a placa fica guardada junto com o semáforo.
    let alca = unsafe { placa.api.create_semaphore(&descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_semaphore(alca, None) }
    }))
}

/// Já nasce liberada, porque o primeiro uso não tem o que esperar.
pub fn criar_cerca(placa: &Rc<Placa>) -> Resultado<Recurso<vk::Fence>> {
    let descricao = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
    // SAFETY: a placa fica guardada junto com a cerca.
    let alca = unsafe { placa.api.create_fence(&descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_fence(alca, None) }
    }))
}

pub fn criar_vista(
    placa: &Rc<Placa>,
    descricao: &vk::ImageViewCreateInfo<'_>,
) -> Resultado<Recurso<vk::ImageView>> {
    // SAFETY: a placa fica guardada junto com a vista.
    let alca = unsafe { placa.api.create_image_view(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_image_view(alca, None) }
    }))
}

/// Destruir a reserva também devolve os comandos que saíram dela.
pub fn criar_reserva(placa: &Rc<Placa>) -> Resultado<Recurso<vk::CommandPool>> {
    let descricao = vk::CommandPoolCreateInfo::default()
        .flags(vk::CommandPoolCreateFlags::TRANSIENT)
        .queue_family_index(placa.familia);
    // SAFETY: a placa fica guardada junto com a reserva.
    let alca = unsafe { placa.api.create_command_pool(&descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_command_pool(alca, None) }
    }))
}

pub fn criar_entrada(
    placa: &Rc<Placa>,
    descricao: &vk::PipelineLayoutCreateInfo<'_>,
) -> Resultado<Recurso<vk::PipelineLayout>> {
    // SAFETY: a placa fica guardada junto com a entrada.
    let alca = unsafe { placa.api.create_pipeline_layout(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_pipeline_layout(alca, None) }
    }))
}

pub fn criar_shader(placa: &Rc<Placa>, codigo: &[u32]) -> Resultado<Recurso<vk::ShaderModule>> {
    let descricao = vk::ShaderModuleCreateInfo::default().code(codigo);
    // SAFETY: o código foi conferido na compilação do jogo.
    let alca = unsafe { placa.api.create_shader_module(&descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_shader_module(alca, None) }
    }))
}

pub fn criar_receita(
    placa: &Rc<Placa>,
    descricao: &vk::GraphicsPipelineCreateInfo<'_>,
) -> Resultado<Recurso<vk::Pipeline>> {
    // SAFETY: a placa fica guardada junto com a receita.
    let resposta = unsafe {
        placa.api.create_graphics_pipelines(
            vk::PipelineCache::null(),
            slice::from_ref(descricao),
            None,
        )
    };
    let receitas = resposta.map_err(|(_, erro)| erro)?;
    Ok(Recurso::guardar(placa, receitas[0], |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_pipeline(alca, None) }
    }))
}

pub fn criar_receita_de_conta(
    placa: &Rc<Placa>,
    descricao: &vk::ComputePipelineCreateInfo<'_>,
) -> Resultado<Recurso<vk::Pipeline>> {
    // SAFETY: a placa fica guardada junto com a receita.
    let resposta = unsafe {
        placa.api.create_compute_pipelines(
            vk::PipelineCache::null(),
            slice::from_ref(descricao),
            None,
        )
    };
    let receitas = resposta.map_err(|(_, erro)| erro)?;
    Ok(Recurso::guardar(placa, receitas[0], |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_pipeline(alca, None) }
    }))
}

pub fn criar_imagem(
    placa: &Rc<Placa>,
    descricao: &vk::ImageCreateInfo<'_>,
) -> Resultado<Recurso<vk::Image>> {
    // SAFETY: a placa fica guardada junto com a imagem.
    let alca = unsafe { placa.api.create_image(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_image(alca, None) }
    }))
}

pub fn reservar_memoria(
    placa: &Rc<Placa>,
    descricao: &vk::MemoryAllocateInfo<'_>,
) -> Resultado<Recurso<vk::DeviceMemory>> {
    // SAFETY: a placa fica guardada junto com a memória.
    let alca = unsafe { placa.api.allocate_memory(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.free_memory(alca, None) }
    }))
}

pub fn criar_tampao(
    placa: &Rc<Placa>,
    descricao: &vk::BufferCreateInfo<'_>,
) -> Resultado<Recurso<vk::Buffer>> {
    // SAFETY: a placa fica guardada junto com o tampão.
    let alca = unsafe { placa.api.create_buffer(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_buffer(alca, None) }
    }))
}

pub fn criar_leitor(
    placa: &Rc<Placa>,
    descricao: &vk::SamplerCreateInfo<'_>,
) -> Resultado<Recurso<vk::Sampler>> {
    // SAFETY: a placa fica guardada junto com o leitor.
    let alca = unsafe { placa.api.create_sampler(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_sampler(alca, None) }
    }))
}

pub fn criar_formato_do_conjunto(
    placa: &Rc<Placa>,
    descricao: &vk::DescriptorSetLayoutCreateInfo<'_>,
) -> Resultado<Recurso<vk::DescriptorSetLayout>> {
    // SAFETY: a placa fica guardada junto com o formato.
    let alca = unsafe { placa.api.create_descriptor_set_layout(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_descriptor_set_layout(alca, None) }
    }))
}

/// Destruir a reserva também devolve os conjuntos que saíram dela.
pub fn criar_reserva_de_conjuntos(
    placa: &Rc<Placa>,
    descricao: &vk::DescriptorPoolCreateInfo<'_>,
) -> Resultado<Recurso<vk::DescriptorPool>> {
    // SAFETY: a placa fica guardada junto com a reserva.
    let alca = unsafe { placa.api.create_descriptor_pool(descricao, None)? };
    Ok(Recurso::guardar(placa, alca, |api, alca| {
        // SAFETY: vale a garantia de `Recurso::drop`.
        unsafe { api.destroy_descriptor_pool(alca, None) }
    }))
}
