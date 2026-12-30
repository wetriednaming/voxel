//! Mexe o mouse pelo sistema, como se fosse uma mão, e guarda a hora de cada toque.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use crate::Resultado;

/// Quanto o mouse anda em cada toque. Na sensibilidade padrão, a câmera gira 6 graus.
pub const DISTANCIA: i32 = 40;

const MENOR_ESPERA: f64 = 0.025;
const ESPERA_A_MAIS: f64 = 0.030;
/// A parte quebrada do número de ouro. Somada a cada vez, espalha os toques por todos os
/// momentos da atualização da tela, sem repetir um ritmo.
const ESPALHA: f64 = 0.618_033_988_749_895;

/// O mouse só anda enquanto a permissão está ligada. Solto na área de trabalho, ele
/// atrapalharia quem está usando o computador.
pub struct Toques {
    pub pedidos: Receiver<Instant>,
    permissao: Arc<AtomicBool>,
    acabou: Arc<AtomicBool>,
    linha: Option<JoinHandle<()>>,
}

impl Toques {
    pub fn preparar() -> Resultado<Self> {
        if !cfg!(windows) {
            return Err("esta medição mexe o mouse pelo Windows e só roda nele".into());
        }
        let (envio, pedidos) = mpsc::channel();
        let permissao = Arc::new(AtomicBool::new(false));
        let acabou = Arc::new(AtomicBool::new(false));
        let (pode, fim) = (Arc::clone(&permissao), Arc::clone(&acabou));
        let linha = thread::Builder::new()
            .name("toques".into())
            .spawn(move || {
                for espera in (1..).map(escolher_espera) {
                    thread::sleep(espera);
                    if fim.load(Ordering::Relaxed) {
                        return;
                    }
                    if pode.load(Ordering::Relaxed) {
                        // A hora sai antes do toque, ou o jogo poderia receber o toque sem ela.
                        if envio.send(Instant::now()).is_err() {
                            return;
                        }
                        mexer();
                    }
                }
            })?;
        Ok(Self {
            pedidos,
            permissao,
            acabou,
            linha: Some(linha),
        })
    }

    pub fn permitir(&self, pode: bool) {
        self.permissao.store(pode, Ordering::Relaxed);
    }
}

impl Drop for Toques {
    fn drop(&mut self) {
        self.permitir(false);
        self.acabou.store(true, Ordering::Relaxed);
        if let Some(linha) = self.linha.take()
            && linha.join().is_err()
        {
            eprintln!("A linha que mexe o mouse parou antes da hora. Rode a medição de novo.");
        }
    }
}

fn escolher_espera(toque: u32) -> Duration {
    let sorte = (f64::from(toque) * ESPALHA).fract();
    Duration::from_secs_f64(MENOR_ESPERA + ESPERA_A_MAIS * sorte)
}

/// Um toque que o sistema recusa nunca chega ao jogo, e o ensaio conta quantos faltaram.
#[cfg(windows)]
fn mexer() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput,
    };
    let toque = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: DISTANCIA,
                dy: 0,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    // SAFETY: a lista tem um item só, com o tamanho informado.
    unsafe { SendInput(1, &raw const toque, size_of::<INPUT>() as i32) };
}

#[cfg(not(windows))]
fn mexer() {}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_toques_caem_em_todos_os_momentos_da_atualizacao_da_tela() {
        let tela = 1.0 / 239.0;
        let mut quando = 0.0;
        let mut partes = [0; 10];
        for toque in 1..=1000 {
            quando += escolher_espera(toque).as_secs_f64();
            partes[((quando / tela).fract() * 10.0) as usize] += 1;
        }
        assert!(partes.iter().all(|vezes| *vezes > 60), "{partes:?}");
    }
}
