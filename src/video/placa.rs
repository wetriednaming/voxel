use std::rc::Rc;

use ash::{khr, vk};

use super::{
    instancia::{Instancia, VERSAO_DO_VULKAN},
    superficie::Superficie,
};
use crate::Resultado;

/// A placa de vídeo escolhida e a fila por onde os quadros são enviados.
pub struct Placa {
    pub fisica: vk::PhysicalDevice,
    pub familia: u32,
    pub fila: vk::Queue,
    pub api: ash::Device,
    pub instancia: Rc<Instancia>,
}

impl Placa {
    /// Escolhe a melhor placa que serve. Falha quando nenhuma tem Vulkan 1.3.
    pub fn escolher(instancia: &Rc<Instancia>, superficie: &Superficie) -> Resultado<Self> {
        let mut melhor = None;
        // SAFETY: a instância existe durante toda a função.
        for fisica in unsafe { instancia.api.enumerate_physical_devices()? } {
            if let Some(familia) = achar_familia(instancia, superficie, fisica)?
                && tem_o_necessario(instancia, fisica)?
            {
                // SAFETY: a placa veio da lista desta mesma instância.
                let dados = unsafe { instancia.api.get_physical_device_properties(fisica) };
                let pontos = pontuar(dados.device_type);
                if melhor.is_none_or(|(maior, _, _)| pontos > maior) {
                    melhor = Some((pontos, fisica, familia));
                }
            }
        }
        let (_, fisica, familia) = melhor.ok_or(
            "nenhuma placa de vídeo tem o Vulkan 1.3. Atualize o driver ou use outro computador",
        )?;
        Self::ligar(instancia, fisica, familia)
    }

    fn ligar(
        instancia: &Rc<Instancia>,
        fisica: vk::PhysicalDevice,
        familia: u32,
    ) -> Resultado<Self> {
        let filas = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(familia)
            .queue_priorities(&[1.0])];
        let extensoes = [khr::swapchain::NAME.as_ptr()];
        let mut recursos = vk::PhysicalDeviceVulkan13Features::default()
            .dynamic_rendering(true)
            .synchronization2(true);
        let pedido = vk::DeviceCreateInfo::default()
            .queue_create_infos(&filas)
            .enabled_extension_names(&extensoes)
            .push_next(&mut recursos);
        // SAFETY: os recursos pedidos foram conferidos em `tem_o_necessario`.
        let api = unsafe { instancia.api.create_device(fisica, &pedido, None)? };
        // SAFETY: a fila 0 desta família foi pedida logo acima.
        let fila = unsafe { api.get_device_queue(familia, 0) };
        Ok(Self {
            fisica,
            familia,
            fila,
            api,
            instancia: Rc::clone(instancia),
        })
    }

    pub fn esperar_parar(&self) -> Resultado<()> {
        // SAFETY: só uma linha de execução usa a placa.
        unsafe { self.api.device_wait_idle() }.map_err(Into::into)
    }
}

impl Drop for Placa {
    fn drop(&mut self) {
        // SAFETY: quem usa a placa guarda um `Rc` dela, então já saiu.
        unsafe { self.api.destroy_device(None) };
    }
}

fn pontuar(tipo: vk::PhysicalDeviceType) -> u32 {
    match tipo {
        vk::PhysicalDeviceType::DISCRETE_GPU => 3,
        vk::PhysicalDeviceType::INTEGRATED_GPU => 2,
        vk::PhysicalDeviceType::VIRTUAL_GPU => 1,
        _ => 0,
    }
}

/// Procura uma família de filas que desenhe e também mostre na janela.
fn achar_familia(
    instancia: &Instancia,
    superficie: &Superficie,
    fisica: vk::PhysicalDevice,
) -> Resultado<Option<u32>> {
    // SAFETY: a placa veio da lista desta mesma instância.
    let familias = unsafe {
        instancia
            .api
            .get_physical_device_queue_family_properties(fisica)
    };
    for (indice, familia) in (0..).zip(&familias) {
        // SAFETY: o índice vem da lista de famílias desta placa.
        let mostra = unsafe {
            superficie
                .api
                .get_physical_device_surface_support(fisica, indice, superficie.alca)?
        };
        if mostra && familia.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
            return Ok(Some(indice));
        }
    }
    Ok(None)
}

fn tem_o_necessario(instancia: &Instancia, fisica: vk::PhysicalDevice) -> Resultado<bool> {
    // SAFETY: a placa veio da lista desta mesma instância.
    let dados = unsafe { instancia.api.get_physical_device_properties(fisica) };
    if dados.api_version < VERSAO_DO_VULKAN {
        return Ok(false);
    }
    // SAFETY: a mesma placa, só para leitura.
    let extensoes = unsafe {
        instancia
            .api
            .enumerate_device_extension_properties(fisica)?
    };
    let mostra_na_janela = extensoes
        .iter()
        .any(|extensao| extensao.extension_name_as_c_str() == Ok(khr::swapchain::NAME));
    let mut novos = vk::PhysicalDeviceVulkan13Features::default();
    let mut recursos = vk::PhysicalDeviceFeatures2::default().push_next(&mut novos);
    // SAFETY: a placa tem Vulkan 1.3, então conhece as duas estruturas.
    unsafe {
        instancia
            .api
            .get_physical_device_features2(fisica, &mut recursos)
    };
    Ok(mostra_na_janela
        && novos.dynamic_rendering == vk::TRUE
        && novos.synchronization2 == vk::TRUE)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn placa_dedicada_ganha_da_integrada() {
        assert!(
            pontuar(vk::PhysicalDeviceType::DISCRETE_GPU)
                > pontuar(vk::PhysicalDeviceType::INTEGRATED_GPU)
        );
        assert!(
            pontuar(vk::PhysicalDeviceType::INTEGRATED_GPU) > pontuar(vk::PhysicalDeviceType::CPU)
        );
    }
}
