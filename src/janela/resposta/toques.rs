//! Mexe o mouse pelo sistema, como se fosse uma mão, e guarda a hora de cada toque.

use std::{
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use crate::Resultado;

/// Quanto o mouse anda em cada toque. Na sensibilidade padrão, a câmera gira de 6 a 7 graus.
/// Cada toque anda uma distância diferente do vizinho, e por ela o jogo sabe qual chegou.
const DISTANCIAS: std::ops::Range<i32> = 40..48;

const MENOR_ESPERA: f64 = 0.025;
const ESPERA_A_MAIS: f64 = 0.030;
/// A parte quebrada do número de ouro. Somada a cada vez, espalha os toques por todos os
/// momentos da atualização da tela, sem repetir um ritmo.
const ESPALHA: f64 = 0.618_033_988_749_895;

struct Pedido {
    quando: Instant,
    distancia: i32,
}

/// O mouse só anda enquanto a permissão está ligada. Solto na área de trabalho, ele
/// atrapalharia quem está usando o computador.
pub struct Toques {
    pedidos: Receiver<Pedido>,
    /// Trancada durante o toque, para nenhum sair depois que a permissão acaba.
    permissao: Arc<Mutex<bool>>,
    recusou: Arc<AtomicBool>,
    acabou: Arc<AtomicBool>,
    linha: Option<JoinHandle<()>>,
}

impl Toques {
    pub fn preparar() -> Resultado<Self> {
        if !cfg!(windows) {
            return Err("esta medição mexe o mouse pelo Windows e só roda nele".into());
        }
        Self::preparar_com(mexer)
    }

    /// `mexer` recebe a distância e devolve `false` quando o sistema recusa o toque.
    fn preparar_com(mut mexer: impl FnMut(i32) -> bool + Send + 'static) -> Resultado<Self> {
        let (envio, pedidos) = mpsc::channel();
        let permissao = Arc::new(Mutex::new(false));
        let recusou = Arc::new(AtomicBool::new(false));
        let acabou = Arc::new(AtomicBool::new(false));
        let (pode, fim) = (Arc::clone(&permissao), Arc::clone(&acabou));
        let recusado = Arc::clone(&recusou);
        let linha = thread::Builder::new()
            .name("toques".into())
            .spawn(move || {
                for toque in 1.. {
                    thread::sleep(escolher_espera(toque));
                    if fim.load(Ordering::Relaxed) {
                        return;
                    }
                    let pode = pode.lock().unwrap_or_else(PoisonError::into_inner);
                    if *pode {
                        let distancia = escolher_distancia(toque);
                        let quando = Instant::now();
                        // A hora sai antes do toque, ou o jogo poderia receber o toque sem ela.
                        if envio.send(Pedido { quando, distancia }).is_err() {
                            return;
                        }
                        if !mexer(distancia) {
                            recusado.store(true, Ordering::Relaxed);
                            return;
                        }
                    }
                }
            })?;
        Ok(Self {
            pedidos,
            permissao,
            recusou,
            acabou,
            linha: Some(linha),
        })
    }

    /// Depois que isto volta com `false`, nenhum toque sai mais.
    pub fn permitir(&self, pode: bool) {
        *self
            .permissao
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = pode;
    }

    /// Falha se o sistema recusou algum toque.
    pub fn conferir(&self) -> Resultado<()> {
        if self.recusou.load(Ordering::Relaxed) {
            return Err("o Windows recusou um movimento do mouse. Rode de novo".into());
        }
        Ok(())
    }

    /// Quando o movimento que chegou foi pedido. Devolve `None` se ele veio de outro mouse, e
    /// falha se um toque se perdeu, porque os seguintes ficariam com a hora errada. As
    /// distâncias se repetem, e uma perda que caia bem na repetição passa por aqui. Quem a
    /// encontra é [`Self::conferir_respostas`].
    pub fn achar_pedido(&self, (lado, altura): (f64, f64)) -> Resultado<Option<Instant>> {
        let nosso = altura == 0.0 && DISTANCIAS.map(f64::from).any(|distancia| distancia == lado);
        if !nosso {
            return Ok(None);
        }
        match self.pedidos.try_recv() {
            Ok(pedido) if f64::from(pedido.distancia) == lado => Ok(Some(pedido.quando)),
            _ => Err("um movimento do mouse se perdeu no caminho. Rode de novo".into()),
        }
    }

    /// Falha se algum toque nunca chegou ao jogo. Só vale com o mouse parado há um tempo, ou um
    /// toque ainda no caminho contaria como perdido.
    pub fn conferir_respostas(&self) -> Resultado<()> {
        match self.pedidos.try_iter().count() {
            0 => Ok(()),
            perdidos => Err(format!(
                "{perdidos} movimentos do mouse não chegaram ao jogo, e as horas não valem. \
                 Rode de novo"
            )
            .into()),
        }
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

fn escolher_distancia(toque: u32) -> i32 {
    DISTANCIAS.start + (toque % DISTANCIAS.len() as u32) as i32
}

#[cfg(windows)]
fn mexer(distancia: i32) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput,
    };
    let toque = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: distancia,
                dy: 0,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    // SAFETY: a lista tem um item só, com o tamanho informado.
    unsafe { SendInput(1, &raw const toque, size_of::<INPUT>() as i32) == 1 }
}

#[cfg(not(windows))]
fn mexer(_: i32) -> bool {
    false
}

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

    /// Já aconteceu: a permissão só era revista no quadro seguinte, e com a janela minimizada
    /// o mouse da pessoa continuava andando.
    #[test]
    fn sem_permissao_nenhum_toque_sai() {
        let (avisa, saiu) = mpsc::channel();
        let toques = Toques::preparar_com(move |_| avisa.send(()).is_ok()).unwrap();
        toques.permitir(true);
        saiu.recv_timeout(Duration::from_secs(5)).unwrap();
        toques.permitir(false);
        while saiu.try_recv().is_ok() {}
        assert!(saiu.recv_timeout(Duration::from_millis(200)).is_err());
    }

    #[test]
    fn um_toque_recusado_para_a_medicao() {
        let toques = Toques::preparar_com(|_| false).unwrap();
        assert!(toques.conferir().is_ok());
        toques.permitir(true);
        toques.pedidos.recv_timeout(Duration::from_secs(5)).unwrap();
        // A linha acaba logo depois de anotar a recusa.
        assert!(toques.pedidos.recv_timeout(Duration::from_secs(5)).is_err());
        assert!(toques.conferir().is_err());
    }

    /// Pede os toques, para o mouse e entrega ao jogo só os que não se perderam.
    fn perder(total: usize, perdidos: std::ops::Range<usize>) -> Toques {
        let (avisa, saiu) = mpsc::channel();
        let toques = Toques::preparar_com(move |distancia| avisa.send(distancia).is_ok()).unwrap();
        toques.permitir(true);
        let mut distancias: Vec<i32> = (0..total)
            .map(|_| saiu.recv_timeout(Duration::from_secs(5)).unwrap())
            .collect();
        toques.permitir(false);
        // Mais um pode ter saído antes de a permissão acabar.
        distancias.extend(saiu.try_iter());
        for (numero, distancia) in distancias.into_iter().enumerate() {
            if !perdidos.contains(&numero) {
                let pedido = toques.achar_pedido((f64::from(distancia), 0.0)).unwrap();
                assert!(pedido.is_some());
            }
        }
        toques
    }

    #[test]
    fn sem_perda_a_medicao_vale() {
        assert!(perder(12, 0..0).conferir_respostas().is_ok());
    }

    /// Já aconteceu: com oito perdidos, a distância do nono é igual à do primeiro, e a fila
    /// seguia atrasada até o fim sem ninguém notar.
    #[test]
    fn uma_volta_inteira_de_toques_perdidos_e_descoberta() {
        assert!(
            perder(20, 4..4 + DISTANCIAS.len())
                .conferir_respostas()
                .is_err()
        );
    }

    #[test]
    fn os_ultimos_toques_perdidos_sao_descobertos() {
        assert!(perder(6, 4..usize::MAX).conferir_respostas().is_err());
    }

    #[test]
    fn nenhuma_resposta_e_descoberta() {
        assert!(perder(3, 0..usize::MAX).conferir_respostas().is_err());
    }

    #[test]
    fn um_toque_perdido_nao_empresta_a_hora_ao_seguinte() {
        let (avisa, saiu) = mpsc::channel();
        let toques = Toques::preparar_com(move |distancia| avisa.send(distancia).is_ok()).unwrap();
        toques.permitir(true);
        let [primeiro, _, terceiro] =
            [(); 3].map(|()| f64::from(saiu.recv_timeout(Duration::from_secs(5)).unwrap()));
        assert!(toques.achar_pedido((-3.0, 1.0)).unwrap().is_none());
        assert!(toques.achar_pedido((primeiro, 0.0)).unwrap().is_some());
        // O segundo nunca chegou ao jogo.
        assert!(toques.achar_pedido((terceiro, 0.0)).is_err());
    }
}
