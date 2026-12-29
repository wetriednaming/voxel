//! Objetos do Vulkan que se destroem sozinhos. Assim, quando uma criação falha no
//! meio, o que já foi criado não fica vivo.

use std::rc::Rc;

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
