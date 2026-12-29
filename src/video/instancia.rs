use std::ffi::CStr;

use ash::{ext, khr, vk};
use winit::raw_window_handle::RawDisplayHandle;

use super::validacao::{self, Mensageiro};
use crate::Resultado;

pub const VERSAO_DO_VULKAN: u32 = vk::API_VERSION_1_3;

/// A ligação com o Vulkan. Precisa ser a última coisa destruída.
pub struct Instancia {
    mensageiro: Option<Mensageiro>,
    pub api: ash::Instance,
    pub entrada: ash::Entry,
    /// O sistema sabe avisar quando a tela larga uma imagem.
    pub avisa_quando_apresentou: bool,
}

impl Instancia {
    pub fn criar(tela: RawDisplayHandle) -> Resultado<Self> {
        // SAFETY: carrega a biblioteca do Vulkan que vem com o driver.
        let entrada = unsafe { ash::Entry::load() }.map_err(|erro| {
            format!("o Vulkan não foi encontrado. Atualize o driver da placa de vídeo ({erro})")
        })?;
        // SAFETY: a chamada só lê a versão instalada.
        let versao = unsafe { entrada.try_enumerate_instance_version()? };
        if versao.unwrap_or(vk::API_VERSION_1_0) < VERSAO_DO_VULKAN {
            return Err(
                "o Vulkan 1.3 não está disponível. Atualize o driver da placa de vídeo".into(),
            );
        }

        let valida = validacao::pode_ligar(&entrada)?;
        let mut extensoes = ash_window::enumerate_required_extensions(tela)?.to_vec();
        // SAFETY: a chamada só lê a lista de extensões do sistema.
        let disponiveis = unsafe { entrada.enumerate_instance_extension_properties(None)? };
        let do_aviso = [
            khr::get_surface_capabilities2::NAME,
            ext::surface_maintenance1::NAME,
        ];
        let avisa_quando_apresentou = do_aviso.iter().all(|nome| tem_extensao(&disponiveis, nome));
        if avisa_quando_apresentou {
            extensoes.extend(do_aviso.map(CStr::as_ptr));
        }
        let mut camadas = Vec::new();
        if valida {
            extensoes.push(ext::debug_utils::NAME.as_ptr());
            extensoes.push(ext::layer_settings::NAME.as_ptr());
            camadas.push(validacao::CAMADA.as_ptr());
        }

        let aplicacao = vk::ApplicationInfo::default()
            .application_name(c"Voxel")
            .api_version(VERSAO_DO_VULKAN);
        let ligado = vk::TRUE;
        let ajustes = [vk::LayerSettingEXT {
            p_layer_name: validacao::CAMADA.as_ptr(),
            p_setting_name: c"validate_sync".as_ptr(),
            ty: vk::LayerSettingTypeEXT::BOOL32,
            value_count: 1,
            p_values: (&raw const ligado).cast(),
            ..Default::default()
        }];
        let mut ajustes = vk::LayerSettingsCreateInfoEXT::default().settings(&ajustes);
        let mut mensageiro = validacao::descrever_mensageiro();
        let mut pedido = vk::InstanceCreateInfo::default()
            .application_info(&aplicacao)
            .enabled_extension_names(&extensoes)
            .enabled_layer_names(&camadas);
        if valida {
            pedido = pedido.push_next(&mut ajustes).push_next(&mut mensageiro);
        }
        // SAFETY: tudo o que o pedido aponta vive até o fim desta função.
        let api = unsafe { entrada.create_instance(&pedido, None)? };
        let mut instancia = Self {
            mensageiro: None,
            api,
            entrada,
            avisa_quando_apresentou,
        };
        if valida {
            instancia.mensageiro = Some(Mensageiro::criar(&instancia.entrada, &instancia.api)?);
        }
        Ok(instancia)
    }
}

pub fn tem_extensao(lista: &[vk::ExtensionProperties], nome: &CStr) -> bool {
    lista
        .iter()
        .any(|extensao| extensao.extension_name_as_c_str() == Ok(nome))
}

impl Drop for Instancia {
    fn drop(&mut self) {
        self.mensageiro = None;
        // SAFETY: quem depende da instância guarda um `Rc` dela, então já saiu.
        unsafe { self.api.destroy_instance(None) };
    }
}
