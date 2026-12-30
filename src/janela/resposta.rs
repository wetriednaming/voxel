//! Mede quanto o giro da câmera demora para aparecer, no jogo de verdade e com a janela à
//! vista, dentro de uma janela e em tela cheia. A medição mexe o mouse sozinha. Roda com
//! `cargo run --release -- responder PASTA`, e com `responder-tela` para saber também quando
//! cada quadro saiu para o monitor.

mod contas;
mod pedacos;
mod relatorio;
mod rodadas;
mod toques;

use std::{
    collections::VecDeque,
    fs, mem,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, WindowId},
};

use super::{Jogo, esta_visivel};
use crate::{
    Resultado,
    malha::Retangulo,
    mundo::Mundo,
    terreno,
    video::{Carga, Chegada},
};
use contas::{Envio, Envios, Toque};
use pedacos::Pedacos;
use rodadas::{Rodada, planejar};
use toques::Toques;

/// Com a validação ligada, a medição só procura erros, e pouco tempo basta.
const SO_CONFERE: bool = cfg!(debug_assertions);
const COLETA: Duration = Duration::from_secs(if SO_CONFERE { 1 } else { 4 });
/// Os primeiros quadros de cada rodada pegam a placa e o processador ainda acordando.
const AQUECIMENTO: Duration = Duration::from_secs(1);
/// O mouse para, e os últimos toques e quadros da rodada têm este tempo para chegar.
const DESCANSO: Duration = Duration::from_millis(100);
/// Quanto esperar alguém clicar na janela, se o Windows não a puser na frente.
const PACIENCIA: Duration = Duration::from_secs(120);

/// Perguntar à tela a cada quadro deixaria o jogo mais lento do que ele é.
const ENTRE_LEITURAS: Duration = Duration::from_millis(5);

/// Um toque que o jogo já recebeu e a tela ainda não mostrou.
struct Caminho {
    rodada: usize,
    quadro: u64,
    toque: Toque,
}

struct Ensaio {
    carga: Option<Carga>,
    pedacos: Option<Pedacos>,
    /// Um pedaço que ainda não achou vaga na placa.
    sobra: Option<Vec<Retangulo>>,
    mundo: Arc<Mundo>,
    toques: Toques,
    /// Quando cada toque foi pedido e quando chegou ao jogo.
    recebidos: Vec<(Instant, Instant)>,
    caminhos: VecDeque<Caminho>,
    envios: Envios,
    rodadas: Vec<Rodada>,
    atual: usize,
    /// Vazio até o mouse ficar preso no jogo.
    comeco: Option<Instant>,
    abertura: Instant,
    ultima_leitura: Instant,
    /// Quantas vezes outro mouse mexeu na câmera durante a medição.
    alheios: usize,
    /// Acorda a janela minimizada, que senão só fecharia no próximo aviso do sistema.
    despertador: EventLoopProxy<()>,
    jogo: Jogo,
}

/// `mede_a_chegada` guarda também a hora em que cada quadro saiu para o monitor. Só que isso
/// muda o jogo: na placa em que foi testado, criar as imagens com essa opção já segura o ritmo.
pub fn medir_resposta(pasta: &str, mede_a_chegada: bool) -> Resultado<()> {
    fs::create_dir_all(pasta)?;
    let ciclo = EventLoop::new()?;
    let mut ensaio = Ensaio {
        carga: None,
        pedacos: None,
        sobra: None,
        mundo: Arc::new(terreno::montar()),
        toques: Toques::preparar()?,
        recebidos: Vec::new(),
        caminhos: VecDeque::new(),
        envios: Envios::default(),
        rodadas: planejar(),
        atual: 0,
        comeco: None,
        abertura: Instant::now(),
        ultima_leitura: Instant::now(),
        alheios: 0,
        despertador: ciclo.create_proxy(),
        jogo: Jogo::montar(mede_a_chegada)?,
    };
    println!("A medição vai mexer o mouse sozinha. Clique na janela se ela não começar.");
    ciclo.run_app(&mut ensaio)?;
    if let Some(falha) = ensaio.jogo.falha.take() {
        return Err(falha);
    }
    if ensaio.atual < ensaio.rodadas.len() {
        return Err("a janela foi fechada antes de a medição acabar".into());
    }
    ensaio.guardar_os_sem_hora();
    let atualizacao = ensaio.medir_atualizacao()?;
    relatorio::gravar(Path::new(pasta), &ensaio.rodadas, atualizacao)?;
    println!(
        "{} toques sem a hora da tela e {} de outro mouse.",
        ensaio.caminhos.len(),
        ensaio.alheios
    );
    Ok(())
}

impl Ensaio {
    /// Em milissegundos, quanto dura cada imagem na tela.
    fn medir_atualizacao(&self) -> Resultado<f64> {
        let janela = self.jogo.janela.as_ref();
        let ritmo = janela
            .and_then(|janela| janela.current_monitor())
            .and_then(|tela| tela.refresh_rate_millihertz())
            .ok_or("o sistema não disse o ritmo da tela")?;
        Ok(1e6 / f64::from(ritmo))
    }

    /// Onde a hora da tela não vale, o caminho até o envio ainda vale.
    fn guardar_os_sem_hora(&mut self) {
        let rodadas = &mut self.rodadas;
        self.caminhos.retain(|caminho| {
            let rodada = &mut rodadas[caminho.rodada];
            let vale = rodada.a_hora_da_tela_vale();
            if !vale {
                rodada.toques.push(caminho.toque);
            }
            vale
        });
    }

    /// A rodada que está valendo. Fora da coleta, nada é guardado.
    fn achar_coleta(&self, agora: Instant) -> Option<usize> {
        let passou = agora.saturating_duration_since(self.comeco?);
        let coleta = passou >= AQUECIMENTO && passou < AQUECIMENTO + COLETA;
        (coleta && self.atual < self.rodadas.len()).then_some(self.atual)
    }

    fn esta_descansando(&self) -> bool {
        self.comeco
            .is_some_and(|comeco| comeco.elapsed() >= AQUECIMENTO + COLETA)
    }

    fn comecar_rodada(&mut self) -> Resultado<()> {
        self.pedacos = None;
        self.sobra = None;
        self.comeco = Some(Instant::now());
        let (Some(rodada), Some(janela)) = (self.rodadas.get(self.atual), &self.jogo.janela) else {
            return Ok(());
        };
        let cheia = rodada.tela == "tela cheia";
        if janela.fullscreen().is_some() != cheia {
            janela.set_fullscreen(cheia.then_some(Fullscreen::Borderless(None)));
        }
        if rodada.ritmo.1 != Some(0.0) {
            self.pedacos = Some(Pedacos::montar(&self.mundo, rodada.ritmo.1)?);
        }
        Ok(())
    }

    /// O mouse só pode andar sozinho com a janela à vista e o mouse preso nela.
    fn pode_mexer(&self) -> bool {
        let janela = self.jogo.janela.as_ref();
        self.jogo.falha.is_none()
            && self.atual < self.rodadas.len()
            && self.jogo.mouse.esta_preso()
            && janela.is_some_and(|janela| esta_visivel(janela.inner_size()))
    }

    /// Precisa rodar a cada evento da janela. Minimizada, ela não desenha mais, e esperar o
    /// próximo quadro deixaria o mouse andando na área de trabalho.
    fn vigiar_o_mouse(&mut self) -> Resultado<()> {
        let pode = self.pode_mexer();
        self.toques.permitir(pode && !self.esta_descansando());
        if !pode && self.comeco.is_some() && self.atual < self.rodadas.len() {
            return Err("outra janela tomou o mouse no meio da medição. Rode de novo".into());
        }
        self.toques.conferir()
    }

    /// Devolve `true` quando a última rodada acabou.
    fn acompanhar(&mut self) -> Resultado<bool> {
        self.vigiar_o_mouse()?;
        let Some(comeco) = self.comeco else {
            if self.pode_mexer() {
                self.comecar_rodada()?;
            } else if self.abertura.elapsed() > PACIENCIA {
                return Err("ninguém clicou na janela para a medição começar".into());
            }
            return Ok(false);
        };
        if comeco.elapsed() < AQUECIMENTO + COLETA + DESCANSO {
            return Ok(false);
        }
        self.toques.conferir_respostas()?;
        self.atual += 1;
        self.comecar_rodada()?;
        Ok(self.atual == self.rodadas.len())
    }

    /// Envia o que a outra linha já montou, como um jogo que carrega terreno faria.
    fn enviar_pedacos(&mut self) -> Resultado<()> {
        let coleta = self.achar_coleta(Instant::now());
        let (Some(pedacos), Some(carga)) = (&self.pedacos, &mut self.carga) else {
            return Ok(());
        };
        loop {
            let proximo = match self.sobra.take() {
                Some(faces) => Some(faces),
                None => pedacos.pegar()?,
            };
            let Some(faces) = proximo else {
                return Ok(());
            };
            if !carga.enviar(&faces)? {
                self.sobra = Some(faces);
                return Ok(());
            }
            if let Some(rodada) = coleta {
                let rodada = &mut self.rodadas[rodada];
                rodada.pedacos += 1;
                rodada.bytes += size_of_val(faces.as_slice());
            }
        }
    }

    fn numero_do_quadro(&self) -> u64 {
        let video = self.jogo.video.as_ref();
        video.map_or(0, |video| video.numero_do_quadro())
    }

    fn desenhar(&mut self, desenho: impl FnOnce(&mut Jogo)) -> Resultado<()> {
        let comecou = Instant::now();
        let anterior = self.numero_do_quadro();
        self.enviar_pedacos()?;
        desenho(&mut self.jogo);
        let enviou = Instant::now();
        let quadro = self.numero_do_quadro();
        if quadro == anterior {
            return Ok(());
        }
        let rodada = self.achar_coleta(comecou);
        if self.jogo.mede_a_chegada {
            self.envios.guardar(Envio {
                quadro,
                enviou,
                rodada,
            });
        }
        if let Some(rodada) = rodada {
            self.rodadas[rodada].quadros.push(comecou);
        }
        for (pediu, recebeu) in mem::take(&mut self.recebidos) {
            if let Some(rodada) = self.achar_coleta(pediu) {
                let toque = Toque {
                    pediu,
                    recebeu,
                    comecou,
                    enviou,
                    chegou: enviou,
                };
                self.caminhos.push_back(Caminho {
                    rodada,
                    quadro,
                    toque,
                });
            }
        }
        Ok(())
    }

    fn recolher_chegadas(&mut self) -> Resultado<()> {
        let Some(video) = &self.jogo.video else {
            return Ok(());
        };
        if self.ultima_leitura.elapsed() < ENTRE_LEITURAS {
            return Ok(());
        }
        self.ultima_leitura = Instant::now();
        for Chegada { quadro, quando } in video.ler_chegadas()? {
            let (rodada, quando) = self.envios.conferir(quadro, quando);
            let Some(quando) = quando else {
                if let Some(rodada) = rodada {
                    self.rodadas[rodada].impossiveis += 1;
                }
                continue;
            };
            if let Some(rodada) = rodada {
                self.rodadas[rodada].chegadas.push(quando);
            }
            while let Some(caminho) = self.caminhos.pop_front_if(|c| c.quadro <= quadro) {
                self.rodadas[caminho.rodada].toques.push(Toque {
                    chegou: quando,
                    ..caminho.toque
                });
            }
        }
        Ok(())
    }

    /// Guarda só a primeira falha, que é a causa das outras.
    fn fechar_se_falhou(&mut self, ciclo: &ActiveEventLoop, resultado: Resultado<()>) {
        if resultado.is_ok() || self.jogo.falha.is_some() {
            return;
        }
        self.toques.permitir(false);
        self.jogo.fechar_se_falhou(ciclo, resultado);
        // Só dá erro se a janela já fechou, e aí não há quem acordar.
        let _ = self.despertador.send_event(());
    }
}

impl ApplicationHandler for Ensaio {
    fn resumed(&mut self, ciclo: &ActiveEventLoop) {
        self.jogo.resumed(ciclo);
        if let (None, Some(video)) = (&self.carga, &self.jogo.video) {
            match video.preparar_carga(pedacos::achar_maior(&self.mundo)) {
                Ok(carga) => self.carga = Some(carga),
                Err(erro) => self.fechar_se_falhou(ciclo, Err(erro)),
            }
        }
        if let Some(janela) = &self.jogo.janela {
            janela.focus_window();
        }
    }

    fn window_event(&mut self, ciclo: &ActiveEventLoop, janela: WindowId, evento: WindowEvent) {
        // O que a pessoa digita não pode andar com o corpo. Só o Esc vale, e cancela tudo.
        if let WindowEvent::KeyboardInput { event, .. } = &evento {
            if event.physical_key == PhysicalKey::Code(KeyCode::Escape) {
                let cancelou = Err("a medição foi cancelada com o Esc".into());
                self.fechar_se_falhou(ciclo, cancelou);
            }
            return;
        }
        if !matches!(evento, WindowEvent::RedrawRequested) {
            self.jogo.window_event(ciclo, janela, evento);
            if ciclo.exiting() {
                self.toques.permitir(false);
                return;
            }
            let resultado = self.vigiar_o_mouse();
            self.fechar_se_falhou(ciclo, resultado);
            return;
        }
        let resultado = self.desenhar(|jogo| jogo.window_event(ciclo, janela, evento));
        self.fechar_se_falhou(ciclo, resultado);
        let resultado = self.recolher_chegadas();
        self.fechar_se_falhou(ciclo, resultado);
        match self.acompanhar() {
            Ok(true) => {
                self.toques.permitir(false);
                ciclo.exit();
            }
            Ok(false) => {}
            Err(erro) => self.fechar_se_falhou(ciclo, Err(erro)),
        }
    }

    fn device_event(&mut self, ciclo: &ActiveEventLoop, aparelho: DeviceId, evento: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = &evento
            && self.jogo.mouse.esta_preso()
        {
            let recebeu = Instant::now();
            match self.toques.achar_pedido(*delta) {
                Ok(Some(pediu)) => self.recebidos.push((pediu, recebeu)),
                Ok(None) => self.alheios += 1,
                Err(erro) => self.fechar_se_falhou(ciclo, Err(erro)),
            }
        }
        self.jogo.device_event(ciclo, aparelho, evento);
    }

    fn about_to_wait(&mut self, ciclo: &ActiveEventLoop) {
        self.jogo.about_to_wait(ciclo);
    }
}
