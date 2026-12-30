//! O que o `ash` ainda não traz da `VK_EXT_present_timing` e da `VK_KHR_present_id2`. Os
//! campos seguem o `vulkan_core.h`, na mesma ordem.

use std::{
    ffi::{CStr, c_void},
    ptr,
};

use ash::{prelude::VkResult, vk};

pub const NOME: &CStr = c"VK_EXT_present_timing";
pub const NOME_DA_NUMERACAO: &CStr = c"VK_KHR_present_id2";

/// Liga a hora e o número de cada quadro na cadeia.
pub const DA_CADEIA: vk::SwapchainCreateFlagsKHR =
    vk::SwapchainCreateFlagsKHR::from_raw(0x200 | 0x40);

/// O primeiro pixel do quadro sai para o monitor.
pub const PRIMEIRO_PIXEL: u32 = 0x4;

const fn tipo(numero: i32) -> vk::StructureType {
    vk::StructureType::from_raw(numero)
}

#[repr(C)]
pub struct PodeDizerAHora {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    pub diz_a_hora: vk::Bool32,
    em_hora_marcada: vk::Bool32,
    depois_de_um_tempo: vk::Bool32,
}

impl PodeDizerAHora {
    pub fn nova(diz_a_hora: bool) -> Self {
        Self {
            s_type: tipo(1_000_208_000),
            p_next: ptr::null_mut(),
            diz_a_hora: diz_a_hora.into(),
            em_hora_marcada: vk::FALSE,
            depois_de_um_tempo: vk::FALSE,
        }
    }
}

// SAFETY: a especificação deixa pôr esta estrutura nos dois pedidos.
unsafe impl vk::ExtendsDeviceCreateInfo for PodeDizerAHora {}
// SAFETY: idem.
unsafe impl vk::ExtendsPhysicalDeviceFeatures2 for PodeDizerAHora {}

#[repr(C)]
pub struct PodeNumerar {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    pub numera: vk::Bool32,
}

impl PodeNumerar {
    pub fn nova(numera: bool) -> Self {
        Self {
            s_type: tipo(1_000_479_002),
            p_next: ptr::null_mut(),
            numera: numera.into(),
        }
    }
}

// SAFETY: a especificação deixa pôr esta estrutura nos dois pedidos.
unsafe impl vk::ExtendsDeviceCreateInfo for PodeNumerar {}
// SAFETY: idem.
unsafe impl vk::ExtendsPhysicalDeviceFeatures2 for PodeNumerar {}

/// O que a janela sabe dizer.
#[repr(C)]
pub struct HorasDaJanela {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    pub diz_a_hora: vk::Bool32,
    em_hora_marcada: vk::Bool32,
    depois_de_um_tempo: vk::Bool32,
    pub momentos: u32,
}

impl Default for HorasDaJanela {
    fn default() -> Self {
        Self {
            s_type: tipo(1_000_208_008),
            p_next: ptr::null_mut(),
            diz_a_hora: vk::FALSE,
            em_hora_marcada: vk::FALSE,
            depois_de_um_tempo: vk::FALSE,
            momentos: 0,
        }
    }
}

// SAFETY: a especificação deixa pôr esta estrutura neste pedido.
unsafe impl vk::ExtendsSurfaceCapabilities2KHR for HorasDaJanela {}

/// Diz se os quadros desta janela podem levar número. A placa saber numerar não basta.
#[repr(C)]
pub struct NumerosDaJanela {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    pub numera: vk::Bool32,
}

impl Default for NumerosDaJanela {
    fn default() -> Self {
        Self {
            s_type: tipo(1_000_479_000),
            p_next: ptr::null_mut(),
            numera: vk::FALSE,
        }
    }
}

// SAFETY: a especificação deixa pôr esta estrutura neste pedido.
unsafe impl vk::ExtendsSurfaceCapabilities2KHR for NumerosDaJanela {}

/// O número do quadro. Vale enquanto `numeros` existir.
#[repr(C)]
pub struct Numero {
    s_type: vk::StructureType,
    p_next: *const c_void,
    cadeias: u32,
    numeros: *const u64,
}

impl Numero {
    pub fn novo(numeros: &[u64; 1]) -> Self {
        Self {
            s_type: tipo(1_000_479_001),
            p_next: ptr::null(),
            cadeias: 1,
            numeros: numeros.as_ptr(),
        }
    }
}

// SAFETY: a especificação deixa pôr esta estrutura neste pedido.
unsafe impl vk::ExtendsPresentInfoKHR for Numero {}

#[repr(C)]
pub struct PedidoDeHora {
    s_type: vk::StructureType,
    p_next: *const c_void,
    jeito: u32,
    hora_marcada: u64,
    relogio: u64,
    momentos: u32,
    momento_da_hora_marcada: u32,
}

impl PedidoDeHora {
    pub fn novo(relogio: u64) -> Self {
        Self {
            s_type: tipo(1_000_208_004),
            p_next: ptr::null(),
            jeito: 0,
            hora_marcada: 0,
            relogio,
            momentos: PRIMEIRO_PIXEL,
            momento_da_hora_marcada: 0,
        }
    }
}

/// Um pedido por cadeia. Vale enquanto `pedidos` existir.
#[repr(C)]
pub struct PedidosDeHora {
    s_type: vk::StructureType,
    p_next: *const c_void,
    cadeias: u32,
    pedidos: *const PedidoDeHora,
}

impl PedidosDeHora {
    pub fn novo(pedidos: &[PedidoDeHora; 1]) -> Self {
        Self {
            s_type: tipo(1_000_208_003),
            p_next: ptr::null(),
            cadeias: 1,
            pedidos: pedidos.as_ptr(),
        }
    }
}

// SAFETY: a especificação deixa pôr esta estrutura neste pedido.
unsafe impl vk::ExtendsPresentInfoKHR for PedidosDeHora {}

#[repr(C)]
struct Relogios {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    quantos: u32,
    tipos: *mut vk::TimeDomainKHR,
    numeros: *mut u64,
}

#[repr(C)]
struct AcertoDoRelogio {
    s_type: vk::StructureType,
    p_next: *const c_void,
    cadeia: vk::SwapchainKHR,
    momento: u32,
    relogio: u64,
}

#[repr(C)]
struct PerguntaDasHoras {
    s_type: vk::StructureType,
    p_next: *const c_void,
    jeito: u32,
    cadeia: vk::SwapchainKHR,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct HoraDoMomento {
    momento: u32,
    hora: u64,
}

#[repr(C)]
struct HoraDoQuadro {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    numero: u64,
    hora_marcada: u64,
    quantos: u32,
    momentos: *mut HoraDoMomento,
    tipo_do_relogio: vk::TimeDomainKHR,
    relogio: u64,
    esta_completa: vk::Bool32,
}

#[repr(C)]
struct HorasDosQuadros {
    s_type: vk::StructureType,
    p_next: *mut c_void,
    mudancas: u64,
    mudancas_dos_relogios: u64,
    quantos: u32,
    quadros: *mut HoraDoQuadro,
}

/// O tipo e o número de um relógio da tela.
pub type Relogio = (vk::TimeDomainKHR, u64);

/// O que a placa respondeu sobre um quadro.
pub struct Resposta {
    pub quadro: u64,
    /// Zero quando o quadro foi trocado por outro antes de aparecer.
    pub hora: u64,
    /// O relógio em que a hora foi contada.
    pub relogio: Relogio,
}

type MudarFila = unsafe extern "system" fn(vk::Device, vk::SwapchainKHR, u32) -> vk::Result;
type LerRelogios =
    unsafe extern "system" fn(vk::Device, vk::SwapchainKHR, *mut Relogios, *mut u64) -> vk::Result;
type LerHoras = unsafe extern "system" fn(
    vk::Device,
    *const PerguntaDasHoras,
    *mut HorasDosQuadros,
) -> vk::Result;

/// As funções da extensão.
pub struct Funcoes {
    placa: vk::Device,
    mudar_fila: MudarFila,
    ler_relogios: LerRelogios,
    ler_horas: LerHoras,
}

/// Quantas respostas cabem em uma leitura.
const RESPOSTAS: usize = 256;

impl Funcoes {
    /// Devolve `None` quando a placa foi ligada sem a extensão.
    pub fn achar(instancia: &ash::Instance, placa: &ash::Device) -> Option<Self> {
        let achar = |nome: &CStr| {
            // SAFETY: a placa saiu desta instância, e o nome termina em zero.
            unsafe { instancia.get_device_proc_addr(placa.handle(), nome.as_ptr()) }
        };
        let fila = achar(c"vkSetSwapchainPresentTimingQueueSizeEXT")?;
        let relogios = achar(c"vkGetSwapchainTimeDomainPropertiesEXT")?;
        let horas = achar(c"vkGetPastPresentationTimingEXT")?;
        // SAFETY: cada tipo repete a assinatura que o `vulkan_core.h` dá para o nome.
        unsafe {
            Some(Self {
                placa: placa.handle(),
                mudar_fila: std::mem::transmute::<unsafe extern "system" fn(), MudarFila>(fila),
                ler_relogios: std::mem::transmute::<unsafe extern "system" fn(), LerRelogios>(
                    relogios,
                ),
                ler_horas: std::mem::transmute::<unsafe extern "system" fn(), LerHoras>(horas),
            })
        }
    }

    pub fn mudar_fila(&self, cadeia: vk::SwapchainKHR, quantos: u32) -> VkResult<()> {
        // SAFETY: a cadeia foi criada com `DA_CADEIA` nesta placa.
        unsafe { (self.mudar_fila)(self.placa, cadeia, quantos) }.result()
    }

    /// Os relógios que a cadeia entende.
    pub fn ler_relogios(&self, cadeia: vk::SwapchainKHR) -> VkResult<Vec<Relogio>> {
        let mut tipos = [vk::TimeDomainKHR::DEVICE; 16];
        let mut numeros = [0; 16];
        let mut relogios = Relogios {
            s_type: tipo(1_000_208_002),
            p_next: ptr::null_mut(),
            quantos: tipos.len() as u32,
            tipos: tipos.as_mut_ptr(),
            numeros: numeros.as_mut_ptr(),
        };
        // SAFETY: as duas listas têm o tamanho informado.
        unsafe { (self.ler_relogios)(self.placa, cadeia, &raw mut relogios, ptr::null_mut()) }
            .result()?;
        let quantos = relogios.quantos as usize;
        Ok(tipos.into_iter().zip(numeros).take(quantos).collect())
    }

    pub fn ler_horas(&self, cadeia: vk::SwapchainKHR) -> VkResult<Vec<Resposta>> {
        let mut momentos = [HoraDoMomento::default(); RESPOSTAS];
        let mut quadros: Vec<_> = momentos
            .iter_mut()
            .map(|momento| HoraDoQuadro {
                s_type: tipo(1_000_208_007),
                p_next: ptr::null_mut(),
                numero: 0,
                hora_marcada: 0,
                quantos: 1,
                momentos: ptr::from_mut(momento),
                tipo_do_relogio: vk::TimeDomainKHR::DEVICE,
                relogio: 0,
                esta_completa: vk::FALSE,
            })
            .collect();
        let pergunta = PerguntaDasHoras {
            s_type: tipo(1_000_208_005),
            p_next: ptr::null(),
            jeito: 0,
            cadeia,
        };
        let mut horas = HorasDosQuadros {
            s_type: tipo(1_000_208_006),
            p_next: ptr::null_mut(),
            mudancas: 0,
            mudancas_dos_relogios: 0,
            quantos: quadros.len() as u32,
            quadros: quadros.as_mut_ptr(),
        };
        // SAFETY: cada quadro aponta para um momento só dele, que vive até o fim da função.
        match unsafe { (self.ler_horas)(self.placa, &raw const pergunta, &raw mut horas) } {
            // Incompleto quer dizer que sobrou resposta para a próxima leitura.
            vk::Result::SUCCESS | vk::Result::INCOMPLETE => {}
            erro => return Err(erro),
        }
        let quantos = horas.quantos as usize;
        Ok(quadros
            .iter()
            .take(quantos)
            .map(|quadro| {
                let momento = if quadro.quantos == 0 {
                    HoraDoMomento::default()
                } else {
                    // SAFETY: a placa escreveu neste momento, que ainda existe.
                    unsafe { *quadro.momentos }
                };
                Resposta {
                    quadro: quadro.numero,
                    hora: momento.hora,
                    relogio: (quadro.tipo_do_relogio, quadro.relogio),
                }
            })
            .collect())
    }
}

/// Que horas são agora em um relógio da tela. A placa responde zero quando não sabe.
pub fn acertar(
    api: &ash::khr::calibrated_timestamps::Device,
    cadeia: vk::SwapchainKHR,
    (tipo_do_relogio, relogio): Relogio,
) -> VkResult<u64> {
    let da_cadeia = AcertoDoRelogio {
        s_type: tipo(1_000_208_009),
        p_next: ptr::null(),
        cadeia,
        momento: PRIMEIRO_PIXEL,
        relogio,
    };
    let mut pergunta = vk::CalibratedTimestampInfoKHR::default().time_domain(tipo_do_relogio);
    pergunta.p_next = (&raw const da_cadeia).cast();
    // SAFETY: a cadeia existe, e a estrutura dela vive até o fim da função.
    let (horas, _) = unsafe { api.get_calibrated_timestamps(&[pergunta])? };
    Ok(horas[0])
}
