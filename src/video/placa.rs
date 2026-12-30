use std::{ffi::CStr, mem, process, rc::Rc};

use ash::{ext, khr, vk};

use super::{
    chegada,
    instancia::{Instancia, VERSAO_DO_VULKAN, tem_extensao},
    luz::COLUNAS_DO_AR,
    superficie::Superficie,
};
use crate::Resultado;

/// A placa de vídeo escolhida e a fila por onde os quadros são enviados.
pub struct Placa {
    pub fisica: vk::PhysicalDevice,
    pub familia: u32,
    pub fila: vk::Queue,
    pub api: ash::Device,
    /// Sem isto, a cadeia antiga é destruída logo depois que a placa para. Quase
    /// sempre basta, mas o Vulkan não garante.
    pub avisa_quando_apresentou: bool,
    /// Só fica ligado na medição.
    pub mede_a_chegada: bool,
    /// Quantas amostras a placa tira de uma textura vista de lado, se ela souber.
    pub amostras_de_lado: Option<f32>,
    pub instancia: Rc<Instancia>,
}

impl Placa {
    /// Escolhe a melhor placa que serve. Falha quando nenhuma tem Vulkan 1.3, ou quando
    /// `mede_a_chegada` é pedido e a escolhida não sabe dizer quando a imagem apareceu.
    pub fn escolher(
        instancia: &Rc<Instancia>,
        superficie: &Superficie,
        mede_a_chegada: bool,
    ) -> Resultado<Self> {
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
        if mede_a_chegada && !pode_medir_a_chegada(instancia, fisica)? {
            return Err("esta placa de vídeo não diz quando a imagem chegou à tela".into());
        }
        Self::ligar(instancia, fisica, familia, mede_a_chegada)
    }

    fn ligar(
        instancia: &Rc<Instancia>,
        fisica: vk::PhysicalDevice,
        familia: u32,
        mede_a_chegada: bool,
    ) -> Resultado<Self> {
        let filas = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(familia)
            .queue_priorities(&[1.0])];
        let avisa_quando_apresentou = pode_avisar(instancia, fisica)?;
        let mut extensoes = vec![khr::swapchain::NAME.as_ptr()];
        let mut recursos = vk::PhysicalDeviceVulkan13Features::default()
            .dynamic_rendering(true)
            .synchronization2(true);
        let mut aviso = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default()
            .swapchain_maintenance1(true);
        if avisa_quando_apresentou {
            extensoes.push(ext::swapchain_maintenance1::NAME.as_ptr());
        }
        let mut numera = chegada::PodeNumerar::nova(true);
        let mut espera = chegada::PodeDizerAHora::nova(true);
        if mede_a_chegada {
            extensoes.extend(chegada::EXTENSOES.map(CStr::as_ptr));
        }
        let amostras_de_lado = medir_amostras_de_lado(instancia, fisica);
        let comuns = vk::PhysicalDeviceFeatures::default()
            .sampler_anisotropy(amostras_de_lado.is_some())
            .shader_storage_image_extended_formats(true);
        let mut pedido = vk::DeviceCreateInfo::default()
            .enabled_features(&comuns)
            .queue_create_infos(&filas)
            .enabled_extension_names(&extensoes)
            .push_next(&mut recursos);
        if avisa_quando_apresentou {
            pedido = pedido.push_next(&mut aviso);
        }
        if mede_a_chegada {
            pedido = pedido.push_next(&mut numera).push_next(&mut espera);
        }
        // SAFETY: os recursos pedidos foram conferidos em `tem_o_necessario`.
        let api = unsafe { instancia.api.create_device(fisica, &pedido, None)? };
        // SAFETY: a fila 0 desta família foi pedida logo acima.
        let fila = unsafe { api.get_device_queue(familia, 0) };
        Ok(Self {
            fisica,
            familia,
            fila,
            api,
            avisa_quando_apresentou,
            mede_a_chegada,
            amostras_de_lado,
            instancia: Rc::clone(instancia),
        })
    }

    pub fn esperar_parar(&self) -> Result<(), vk::Result> {
        // SAFETY: só uma linha de execução usa a placa.
        unsafe { self.api.device_wait_idle() }
    }
}

impl Drop for Placa {
    fn drop(&mut self) {
        // SAFETY: quem usa a placa guarda um `Rc` dela, então já saiu.
        unsafe { self.api.destroy_device(None) };
    }
}

/// Diz se dá para destruir o que foi esperado. Uma placa perdida não usa mais nada,
/// mas qualquer outro erro quer dizer que ela ainda pode estar usando.
pub fn pode_destruir(espera: Result<(), vk::Result>) -> bool {
    matches!(espera, Ok(()) | Err(vk::Result::ERROR_DEVICE_LOST))
}

/// Devolve o que a placa usava, se ela parou. Perder a memória é melhor do que destruir algo
/// que ela ainda lê.
pub fn devolver_se_parou<T>(espera: Result<(), vk::Result>, em_uso: T) -> Result<T, vk::Result> {
    if !pode_destruir(espera) {
        mem::forget(em_uso);
        return Err(espera.err().unwrap_or(vk::Result::ERROR_UNKNOWN));
    }
    espera.map(|()| em_uso)
}

/// Só volta quando a placa parou, para que o erro de uma espera não deixe quem chamou destruir
/// o que ela ainda lê. Se a segunda espera também falha, fecha o programa: sair sem destruir
/// nada é o único jeito seguro.
pub fn parar_ou_sair(
    espera: Result<(), vk::Result>,
    esperar_de_novo: impl FnOnce() -> Result<(), vk::Result>,
) {
    if !pode_destruir(espera) && !pode_destruir(esperar_de_novo()) {
        eprintln!("A placa de vídeo não terminou a medição.");
        process::exit(1);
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

/// Procura uma família de filas que desenhe, faça contas e também mostre na janela.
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
        let usos = vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE;
        if mostra && familia.queue_flags.contains(usos) {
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
    let mostra_na_janela = tem_extensao(&extensoes, khr::swapchain::NAME);
    let mut novos = vk::PhysicalDeviceVulkan13Features::default();
    let mut recursos = vk::PhysicalDeviceFeatures2::default().push_next(&mut novos);
    // SAFETY: a placa tem Vulkan 1.3, então conhece as duas estruturas.
    unsafe {
        instancia
            .api
            .get_physical_device_features2(fisica, &mut recursos)
    };
    let mede_o_ar = recursos.features.shader_storage_image_extended_formats == vk::TRUE
        && dados.limits.max_image_dimension3_d >= COLUNAS_DO_AR;
    Ok(mostra_na_janela
        && mede_o_ar
        && novos.dynamic_rendering == vk::TRUE
        && novos.synchronization2 == vk::TRUE)
}

/// Acima de 16 amostras, a diferença não aparece.
fn medir_amostras_de_lado(instancia: &Instancia, fisica: vk::PhysicalDevice) -> Option<f32> {
    // SAFETY: a placa veio da lista desta mesma instância.
    let (recursos, dados) = unsafe {
        (
            instancia.api.get_physical_device_features(fisica),
            instancia.api.get_physical_device_properties(fisica),
        )
    };
    let limite = dados.limits.max_sampler_anisotropy;
    (recursos.sampler_anisotropy == vk::TRUE).then_some(limite.min(16.0))
}

fn pode_avisar(instancia: &Instancia, fisica: vk::PhysicalDevice) -> Resultado<bool> {
    // SAFETY: a placa veio da lista desta mesma instância.
    let extensoes = unsafe {
        instancia
            .api
            .enumerate_device_extension_properties(fisica)?
    };
    if !instancia.avisa_quando_apresentou
        || !tem_extensao(&extensoes, ext::swapchain_maintenance1::NAME)
    {
        return Ok(false);
    }
    let mut aviso = vk::PhysicalDeviceSwapchainMaintenance1FeaturesEXT::default();
    let mut recursos = vk::PhysicalDeviceFeatures2::default().push_next(&mut aviso);
    // SAFETY: a placa tem a extensão, então conhece a estrutura.
    unsafe {
        instancia
            .api
            .get_physical_device_features2(fisica, &mut recursos)
    };
    Ok(aviso.swapchain_maintenance1 == vk::TRUE)
}

fn pode_medir_a_chegada(instancia: &Instancia, fisica: vk::PhysicalDevice) -> Resultado<bool> {
    // SAFETY: a placa veio da lista desta mesma instância.
    let extensoes = unsafe {
        instancia
            .api
            .enumerate_device_extension_properties(fisica)?
    };
    let tem_todas = chegada::EXTENSOES
        .iter()
        .all(|nome| tem_extensao(&extensoes, nome));
    Ok(tem_todas && chegada::pode_medir(instancia, fisica))
}

#[cfg(test)]
mod testes {
    use std::{env, process::Command};

    use super::*;

    #[test]
    fn nao_destroi_o_que_a_placa_ainda_pode_usar() {
        assert!(pode_destruir(Ok(())));
        assert!(pode_destruir(Err(vk::Result::ERROR_DEVICE_LOST)));
        assert!(!pode_destruir(Err(vk::Result::TIMEOUT)));
        assert!(!pode_destruir(Err(vk::Result::ERROR_OUT_OF_HOST_MEMORY)));
    }

    #[test]
    fn a_espera_que_falha_larga_sem_destruir() {
        let casos = [
            (Ok(()), 1),
            (Err(vk::Result::ERROR_DEVICE_LOST), 1),
            (Err(vk::Result::ERROR_OUT_OF_HOST_MEMORY), 2),
        ];
        for (espera, vivos) in casos {
            let recurso = Rc::new(());
            let devolvido = devolver_se_parou(espera, Rc::clone(&recurso));
            assert_eq!(devolvido.is_ok(), espera.is_ok());
            drop(devolvido);
            assert_eq!(Rc::strong_count(&recurso), vivos, "{espera:?}");
        }
    }

    const FALHA: Result<(), vk::Result> = Err(vk::Result::ERROR_OUT_OF_HOST_MEMORY);
    const SEGUNDA_ESPERA: &str = "SEGUNDA_ESPERA";
    const CAIU: &str = "as faces foram destruídas";

    /// No lugar das faces do terreno, que quem chama a bancada guarda.
    struct Faces;

    impl Drop for Faces {
        fn drop(&mut self) {
            println!("{CAIU}");
        }
    }

    /// Roda dentro de outro processo, porque pode fechar o programa.
    #[test]
    #[ignore = "é a outra metade de `a_medicao_so_larga_as_faces_com_a_placa_parada`"]
    fn duas_esperas_em_outro_processo() {
        let segunda = env::var(SEGUNDA_ESPERA).expect("só roda pelo outro teste");
        let _faces = Faces;
        parar_ou_sair(FALHA, || if segunda == "para" { Ok(()) } else { FALHA });
    }

    #[test]
    fn a_medicao_so_larga_as_faces_com_a_placa_parada() {
        for (segunda, para) in [("para", true), ("falha", false)] {
            let saida = Command::new(env::current_exe().unwrap())
                .args(["duas_esperas_em_outro_processo", "--ignored", "--nocapture"])
                .env(SEGUNDA_ESPERA, segunda)
                .output()
                .unwrap();
            let texto = String::from_utf8_lossy(&saida.stdout);
            assert_eq!(texto.contains(CAIU), para, "{segunda}: {texto}");
            assert_eq!(saida.status.success(), para, "{segunda}");
        }
    }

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
