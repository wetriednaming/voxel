//! Leva os sons ao aparelho. Sem aparelho, o jogo continua mudo e tenta de novo.

mod gravacoes;
mod mistura;
mod passos;

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

use cpal::{
    Device, DeviceId, ErrorKind, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use crate::pisada::Pisada;
use mistura::{Mistura, Toque};
use passos::Passos;

/// Ligar um fone ou desligar a caixa não avisa o jogo no Windows. Por isso ele olha.
const ENTRE_CONFERENCIAS: Duration = Duration::from_secs(1);

/// Quantos sons podem esperar em cada fila. O aparelho pede mais a cada centésimo de segundo.
const ESPERA: usize = 32;

/// Um passo que espera mais do que isto não toca. Abrir um aparelho pode demorar, e o som
/// atrasado já não combina com o que está na tela.
const VALIDADE: Duration = Duration::from_millis(100);

pub struct Som {
    passos: Passos,
    pedidos: SyncSender<Pedido>,
}

/// Um som e o instante em que o pé tocou o chão.
#[derive(Clone, Copy)]
struct Pedido {
    toque: Toque,
    nasceu: Instant,
}

impl Pedido {
    fn esta_vencido(&self) -> bool {
        self.nasceu.elapsed() > VALIDADE
    }
}

impl Som {
    /// O aparelho fica em uma linha só dele. Abrir um demora, e o quadro não pode esperar.
    pub fn abrir() -> io::Result<Self> {
        let (pedidos, chegada) = sync_channel(ESPERA);
        thread::Builder::new().name("som".into()).spawn(move || {
            let sons = Arc::new(gravacoes::abrir());
            cuidar_do_aparelho(&chegada, |saida| conferir(saida, &sons));
        })?;
        Ok(Self {
            passos: Passos::default(),
            pedidos,
        })
    }

    /// Recebe quantos blocos o pé está à direita dos olhos.
    pub fn pisar(&mut self, pisada: &Pisada, lado: f64, volume: f32) {
        let pedido = Pedido {
            toque: self.passos.escolher(pisada, lado, volume),
            nasceu: Instant::now(),
        };
        match self.pedidos.try_send(pedido) {
            // A fila só enche com o aparelho demorando a abrir. O passo venceria de todo jeito.
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => {
                eprintln!("A linha do som parou, e este passo ficou mudo.");
            }
        }
    }
}

/// Por onde um passo chega ao aparelho. Nos testes, não há aparelho.
struct Saida<A> {
    pedidos: SyncSender<Pedido>,
    aparelho: A,
}

struct Aberto {
    id: DeviceId,
    parou: Arc<AtomicBool>,
    /// O som para quando ela some.
    _corrente: Stream,
}

/// Recebe como conferir a saída, que devolve a mesma ou outra. Só termina quando o jogo fecha.
fn cuidar_do_aparelho<A>(
    chegada: &Receiver<Pedido>,
    mut conferir: impl FnMut(Option<Saida<A>>) -> Result<Saida<A>, cpal::Error>,
) {
    let mut saida = None;
    let mut ultimo_erro = String::new();
    let mut conferir_em = Instant::now();
    loop {
        if Instant::now() >= conferir_em {
            match conferir(saida.take()) {
                Ok(aberta) => {
                    saida = Some(aberta);
                    ultimo_erro.clear();
                }
                // Sem aparelho, o mesmo erro volta a cada segundo. Basta escrever um.
                Err(erro) if erro.to_string() != ultimo_erro => {
                    eprintln!("O jogo está sem som: {erro}. Ele tenta de novo sozinho.");
                    ultimo_erro = erro.to_string();
                }
                Err(_) => {}
            }
            conferir_em = Instant::now() + ENTRE_CONFERENCIAS;
        }
        match chegada.recv_timeout(conferir_em.saturating_duration_since(Instant::now())) {
            Ok(pedido) if pedido.esta_vencido() => {}
            Ok(pedido) => {
                if let Some(saida) = &saida {
                    // Só enche se o aparelho parou, e a próxima conferência cuida disso.
                    let _ = saida.pedidos.try_send(pedido);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Fica com a saída que já está aberta, ou abre outra se ela parou ou se a pessoa trocou de
/// aparelho.
fn conferir(
    saida: Option<Saida<Aberto>>,
    sons: &Arc<Vec<Vec<i16>>>,
) -> Result<Saida<Aberto>, cpal::Error> {
    let aparelho = cpal::default_host()
        .default_output_device()
        .ok_or(ErrorKind::DeviceNotAvailable)?;
    let escolhido = aparelho.id()?;
    match saida {
        Some(saida)
            if saida.aparelho.id == escolhido && !saida.aparelho.parou.load(Ordering::Relaxed) =>
        {
            Ok(saida)
        }
        _ => abrir_saida(&aparelho, escolhido, Arc::clone(sons)),
    }
}

fn abrir_saida(
    aparelho: &Device,
    escolhido: DeviceId,
    sons: Arc<Vec<Vec<i16>>>,
) -> Result<Saida<Aberto>, cpal::Error> {
    let formato = aparelho.default_output_config()?.config();
    let canais = usize::from(formato.channels);
    let mut mistura = Mistura::nova(gravacoes::TAXA, formato.sample_rate);
    let (pedidos, chegada) = sync_channel(ESPERA);
    let parou = Arc::new(AtomicBool::new(false));
    let avisar = Arc::clone(&parou);
    let corrente = aparelho.build_output_stream(
        formato,
        move |saida: &mut [f32], _: &cpal::OutputCallbackInfo| {
            comecar_os_novos(&chegada, &mut mistura);
            mistura.preencher(saida, canais, &sons);
        },
        move |erro| {
            eprintln!("O aparelho de som avisou: {erro}.");
            // Estes não param o som. Os outros pedem uma saída nova.
            let continua = [
                ErrorKind::Xrun,
                ErrorKind::DeviceChanged,
                ErrorKind::RealtimeDenied,
            ];
            if !continua.contains(&erro.kind()) {
                avisar.store(true, Ordering::Relaxed);
            }
        },
        None,
    )?;
    corrente.play()?;
    Ok(Saida {
        pedidos,
        aparelho: Aberto {
            id: escolhido,
            parou,
            _corrente: corrente,
        },
    })
}

/// Um aparelho que travou sem avisar também volta sem tocar o que passou.
fn comecar_os_novos(chegada: &Receiver<Pedido>, mistura: &mut Mistura) {
    while let Ok(pedido) = chegada.try_recv() {
        if !pedido.esta_vencido() {
            mistura.comecar(pedido.toque);
        }
    }
}

#[cfg(test)]
mod testes;
