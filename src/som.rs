//! Leva os sons ao aparelho. Sem aparelho, o jogo continua mudo e tenta de novo.

mod gravacoes;
mod mistura;
mod passos;

use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel},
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

/// Quantos sons podem esperar o aparelho pedir mais. Ele pede a cada centésimo de segundo.
const ESPERA: usize = 32;

pub struct Som {
    passos: Passos,
    toques: Sender<Toque>,
}

impl Som {
    /// O aparelho fica em uma linha só dele. Abrir um demora, e o quadro não pode esperar.
    pub fn abrir() -> io::Result<Self> {
        let (toques, pedidos) = channel();
        thread::Builder::new()
            .name("som".into())
            .spawn(move || cuidar_do_aparelho(&pedidos))?;
        Ok(Self {
            passos: Passos::default(),
            toques,
        })
    }

    /// Recebe quantos blocos o pé está à direita dos olhos.
    pub fn pisar(&mut self, pisada: &Pisada, lado: f64, volume: f32) {
        let toque = self.passos.escolher(pisada, lado, volume);
        if self.toques.send(toque).is_err() {
            eprintln!("A linha do som parou, e este passo ficou mudo.");
        }
    }
}

struct Saida {
    aparelho: DeviceId,
    toques: SyncSender<Toque>,
    parou: Arc<AtomicBool>,
    /// O som para quando ela some.
    _corrente: Stream,
}

/// Só termina quando o jogo fecha.
fn cuidar_do_aparelho(pedidos: &Receiver<Toque>) {
    let sons = Arc::new(gravacoes::abrir());
    let mut saida = None;
    let mut ultimo_erro = String::new();
    let mut conferir_em = Instant::now();
    loop {
        if Instant::now() >= conferir_em {
            match conferir(saida.take(), &sons) {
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
        match pedidos.recv_timeout(conferir_em.saturating_duration_since(Instant::now())) {
            Ok(toque) => {
                if let Some(saida) = &saida {
                    // Só enche se o aparelho parou, e a próxima conferência cuida disso.
                    let _ = saida.toques.try_send(toque);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Fica com a saída que já está aberta, ou abre outra se ela parou ou se a pessoa trocou de
/// aparelho.
fn conferir(saida: Option<Saida>, sons: &Arc<Vec<Vec<i16>>>) -> Result<Saida, cpal::Error> {
    let aparelho = cpal::default_host()
        .default_output_device()
        .ok_or(ErrorKind::DeviceNotAvailable)?;
    let escolhido = aparelho.id()?;
    match saida {
        Some(saida) if saida.aparelho == escolhido && !saida.parou.load(Ordering::Relaxed) => {
            Ok(saida)
        }
        _ => abrir_saida(&aparelho, escolhido, Arc::clone(sons)),
    }
}

fn abrir_saida(
    aparelho: &Device,
    escolhido: DeviceId,
    sons: Arc<Vec<Vec<i16>>>,
) -> Result<Saida, cpal::Error> {
    let formato = aparelho.default_output_config()?.config();
    let canais = usize::from(formato.channels);
    let mut mistura = Mistura::nova(gravacoes::TAXA, formato.sample_rate);
    let (toques, chegada) = sync_channel(ESPERA);
    let parou = Arc::new(AtomicBool::new(false));
    let avisar = Arc::clone(&parou);
    let corrente = aparelho.build_output_stream(
        formato,
        move |saida: &mut [f32], _: &cpal::OutputCallbackInfo| {
            while let Ok(toque) = chegada.try_recv() {
                mistura.comecar(toque);
            }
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
        aparelho: escolhido,
        toques,
        parou,
        _corrente: corrente,
    })
}
