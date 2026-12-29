//! Liga as camadas que avisam quando o Vulkan é usado errado. Só entra na versão
//! de desenvolvimento, porque deixa cada quadro mais lento.

use std::{
    ffi::{CStr, c_void},
    sync::atomic::{AtomicU32, Ordering},
};

use ash::{ext, vk};

use crate::Resultado;

pub const CAMADA: &CStr = c"VK_LAYER_KHRONOS_validation";

static ERROS: AtomicU32 = AtomicU32::new(0);

pub fn contar_erros_de_validacao() -> u32 {
    ERROS.load(Ordering::Relaxed)
}

/// Avisa na saída de erro quando falta o Vulkan SDK, em vez de seguir calada.
pub fn pode_ligar(entrada: &ash::Entry) -> Resultado<bool> {
    if !cfg!(debug_assertions) {
        return Ok(false);
    }
    // SAFETY: a chamada só lê a lista de camadas do sistema.
    let camadas = unsafe { entrada.enumerate_instance_layer_properties()? };
    let tem_camada = camadas
        .iter()
        .any(|camada| camada.layer_name_as_c_str() == Ok(CAMADA));
    if !tem_camada {
        eprintln!("A validação do Vulkan está desligada. Instale o Vulkan SDK para ligar.");
    }
    Ok(tem_camada)
}

/// As mensagens gerais ficam de fora: elas falam das camadas que outros programas
/// instalaram no computador, e não do jogo.
pub fn descrever_mensageiro() -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
    vk::DebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(
            vk::DebugUtilsMessageSeverityFlagsEXT::ERROR
                | vk::DebugUtilsMessageSeverityFlagsEXT::WARNING,
        )
        .message_type(
            vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
        )
        .pfn_user_callback(Some(receber_mensagem))
}

pub struct Mensageiro {
    api: ext::debug_utils::Instance,
    alca: vk::DebugUtilsMessengerEXT,
}

impl Mensageiro {
    pub fn criar(entrada: &ash::Entry, instancia: &ash::Instance) -> Resultado<Self> {
        let api = ext::debug_utils::Instance::new(entrada, instancia);
        // SAFETY: a extensão foi ligada junto com a instância, que ainda existe.
        let alca = unsafe { api.create_debug_utils_messenger(&descrever_mensageiro(), None)? };
        Ok(Self { api, alca })
    }
}

impl Drop for Mensageiro {
    fn drop(&mut self) {
        // SAFETY: a instância só é destruída depois do mensageiro.
        unsafe { self.api.destroy_debug_utils_messenger(self.alca, None) };
    }
}

unsafe extern "system" fn receber_mensagem(
    gravidade: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    dados: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    _: *mut c_void,
) -> vk::Bool32 {
    let eh_erro = gravidade.contains(vk::DebugUtilsMessageSeverityFlagsEXT::ERROR);
    if eh_erro {
        ERROS.fetch_add(1, Ordering::Relaxed);
    }
    // SAFETY: o Vulkan garante que os dados valem durante a chamada.
    let texto = unsafe { dados.as_ref().and_then(|dados| dados.message_as_c_str()) };
    let nome = if eh_erro { "erro" } else { "aviso" };
    eprintln!(
        "[Vulkan, {nome}] {}",
        texto.unwrap_or(c"").to_string_lossy()
    );
    vk::FALSE
}
