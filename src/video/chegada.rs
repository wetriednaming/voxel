//! Diz quando cada quadro apareceu na tela. Só a medição usa: o jogo não precisa saber.

mod extensao;

use std::{
    ffi::CStr,
    time::{Duration, Instant},
};

use ash::{khr, vk};

use super::{instancia::Instancia, placa::Placa, superficie::Superficie};
use crate::Resultado;
pub use extensao::{DA_CADEIA, Numero, PedidoDeHora, PedidosDeHora, PodeDizerAHora, PodeNumerar};
use extensao::{Funcoes, HorasDaJanela, NumerosDaJanela, PRIMEIRO_PIXEL, Relogio};

pub const EXTENSOES: [&CStr; 3] = [
    extensao::NOME,
    extensao::NOME_DA_NUMERACAO,
    khr::calibrated_timestamps::NAME,
];

/// Quantos quadros podem esperar pela resposta da tela. A 5 mil por segundo, é quase um segundo.
const FILA: u32 = 4096;

/// Um quadro trocado por outro mais novo antes de aparecer não tem chegada.
#[derive(Clone, Copy)]
pub struct Chegada {
    pub quadro: u64,
    /// Quando o primeiro pixel saiu para o monitor. Vazio quando a placa respondeu, mas a hora
    /// não pode ser passada para o relógio do jogo.
    pub quando: Option<Instant>,
}

pub fn pode_medir(instancia: &Instancia, fisica: vk::PhysicalDevice) -> bool {
    let mut hora = PodeDizerAHora::nova(false);
    let mut numero = PodeNumerar::nova(false);
    let mut recursos = vk::PhysicalDeviceFeatures2::default()
        .push_next(&mut hora)
        .push_next(&mut numero);
    // SAFETY: quem chama já conferiu que a placa tem as extensões.
    unsafe {
        instancia
            .api
            .get_physical_device_features2(fisica, &mut recursos)
    };
    hora.diz_a_hora == vk::TRUE && numero.numera == vk::TRUE
}

pub struct RelogioDaTela {
    funcoes: Funcoes,
    acerto: khr::calibrated_timestamps::Device,
    cadeia: vk::SwapchainKHR,
    relogio: Relogio,
}

impl RelogioDaTela {
    /// Só pode ser usado enquanto a cadeia existir.
    pub fn criar(placa: &Placa, cadeia: vk::SwapchainKHR) -> Resultado<Self> {
        let instancia = &placa.instancia.api;
        let funcoes = Funcoes::achar(instancia, &placa.api)
            .ok_or("o driver da placa de vídeo não trouxe as funções da medição")?;
        funcoes.mudar_fila(cadeia, FILA)?;
        let relogio = *funcoes
            .ler_relogios(cadeia)?
            .first()
            .ok_or("a tela não informou nenhum relógio")?;
        Ok(Self {
            funcoes,
            acerto: khr::calibrated_timestamps::Device::new(instancia, &placa.api),
            cadeia,
            relogio,
        })
    }

    pub fn numero(&self) -> u64 {
        self.relogio.1
    }

    /// Os quadros que apareceram desde a última leitura.
    pub fn ler(&self) -> Resultado<Vec<Chegada>> {
        let horas = self.funcoes.ler_horas(self.cadeia)?;
        // O relógio da tela é outro. Lido entre duas horas do jogo, ele fica no meio delas.
        let antes = Instant::now();
        let na_tela = extensao::acertar(&self.acerto, self.cadeia, self.relogio)?;
        let no_jogo = antes + antes.elapsed() / 2;
        Ok(horas
            .into_iter()
            .filter(|resposta| resposta.hora != 0)
            .map(|resposta| Chegada {
                quadro: resposta.quadro,
                quando: (resposta.relogio == self.relogio)
                    .then(|| converter(resposta.hora, na_tela, no_jogo))
                    .flatten(),
            })
            .collect())
    }
}

/// `na_tela` e `no_jogo` são o mesmo instante nos dois relógios. Devolve `None` quando
/// `na_tela` é zero, que é como a placa diz que não conseguiu acertar o relógio.
fn converter(hora: u64, na_tela: u64, no_jogo: Instant) -> Option<Instant> {
    if na_tela == 0 {
        return None;
    }
    let distancia = Duration::from_nanos(hora.abs_diff(na_tela));
    if hora > na_tela {
        no_jogo.checked_add(distancia)
    } else {
        no_jogo.checked_sub(distancia)
    }
}

/// Falha quando a janela não aceita a medição, mesmo que a placa aceite. Precisa vir antes de
/// criar a cadeia, que já nasce com `DA_CADEIA`.
pub fn conferir_a_janela(placa: &Placa, superficie: &Superficie) -> Resultado<()> {
    // A pergunta usa uma extensão que a instância só liga junto com este aviso.
    if !placa.instancia.avisa_quando_apresentou {
        return Err("o driver não deixa perguntar o que a janela sabe medir".into());
    }
    let api = khr::get_surface_capabilities2::Instance::new(
        &placa.instancia.entrada,
        &placa.instancia.api,
    );
    let pergunta = vk::PhysicalDeviceSurfaceInfo2KHR::default().surface(superficie.alca);
    let mut horas = HorasDaJanela::default();
    let mut numeros = NumerosDaJanela::default();
    let mut resposta = vk::SurfaceCapabilities2KHR::default()
        .push_next(&mut horas)
        .push_next(&mut numeros);
    // SAFETY: a placa conhece as estruturas, porque tem as extensões que as trazem.
    unsafe {
        api.get_physical_device_surface_capabilities2(placa.fisica, &pergunta, &mut resposta)?;
    }
    if horas.diz_a_hora == vk::FALSE || horas.momentos & PRIMEIRO_PIXEL == 0 {
        return Err("esta janela não diz quando a imagem apareceu na tela".into());
    }
    if numeros.numera == vk::FALSE {
        return Err("esta janela não aceita numerar os quadros".into());
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_hora_da_tela_vira_a_hora_do_jogo_antes_e_depois_do_acerto() {
        let agora = Instant::now() + Duration::from_secs(1);
        let passo = Duration::from_micros(4167);
        assert_eq!(converter(5_000_000, 9_167_000, agora), Some(agora - passo));
        assert_eq!(converter(9_167_000, 5_000_000, agora), Some(agora + passo));
    }

    #[test]
    fn sem_acertar_o_relogio_a_hora_da_tela_nao_vira_hora_do_jogo() {
        assert_eq!(converter(5_000_000, 0, Instant::now()), None);
    }
}
