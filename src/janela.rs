mod resposta;

use std::{sync::Arc, time::Instant};

use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

use crate::{
    Resultado, abrigo,
    ajustes::Ajustes,
    contador::{Contador, Leitura},
    malha,
    mouse::Mouse,
    painel::{self, Linha},
    partida::Partida,
    som::Som,
    video::Video,
};

pub use resposta::medir_resposta;

/// Abre a janela e só devolve quando ela fecha.
pub fn abrir() -> Resultado<()> {
    let ciclo = EventLoop::new()?;
    let mut jogo = Jogo::montar(false)?;
    ciclo.run_app(&mut jogo)?;
    jogo.falha.map_or(Ok(()), Err)
}

struct Jogo {
    /// Só fica ligado na medição.
    mede_a_chegada: bool,
    video: Option<Video>,
    janela: Option<Arc<Window>>,
    mouse: Mouse,
    ajustes: Ajustes,
    partida: Partida,
    som: Som,
    ultimo_quadro: Instant,
    contador: Contador,
    texto_do_contador: [Linha; 4],
    falha: Option<Box<dyn std::error::Error>>,
}

impl Jogo {
    fn montar(mede_a_chegada: bool) -> Resultado<Self> {
        Ok(Self {
            mede_a_chegada,
            video: None,
            janela: None,
            mouse: Mouse::default(),
            ajustes: Ajustes::default(),
            partida: Partida::comecar(),
            som: Som::abrir()?,
            ultimo_quadro: Instant::now(),
            contador: Contador::default(),
            texto_do_contador: painel::escrever(Leitura::default()),
            falha: None,
        })
    }

    fn preparar(&mut self, ciclo: &ActiveEventLoop) -> Resultado<()> {
        let atributos = Window::default_attributes()
            .with_title("Voxel")
            .with_inner_size(LogicalSize::new(1280, 720));
        let janela = Arc::new(ciclo.create_window(atributos)?);
        let faces = malha::montar(&self.partida.mundo);
        self.video = Some(Video::criar(
            Arc::clone(&janela),
            &faces,
            &abrigo::medir(&self.partida.mundo),
            self.mede_a_chegada,
        )?);
        self.janela = Some(janela);
        Ok(())
    }

    fn desenhar(&mut self) -> Resultado<()> {
        let (Some(video), Some(janela)) = (&mut self.video, &self.janela) else {
            return Ok(());
        };
        let agora = Instant::now();
        let tempo = agora - self.ultimo_quadro;
        self.ultimo_quadro = agora;
        self.partida.avancar(tempo);
        self.partida
            .enquadrar(&self.ajustes, medir_proporcao(janela.inner_size()), tempo);
        let olhar = self.partida.olhar(&self.ajustes);
        for pisada in self.partida.pisadas() {
            let lado = olhar.medir_lado(pisada.lugar);
            self.som.pisar(pisada, lado, self.ajustes.volume());
        }
        let luz = (
            self.partida.dia.iluminar(),
            Some(olhar.vulto),
            self.ajustes.partes(),
        );
        let linhas: &[Linha] = if self.ajustes.mostra_fps() {
            &self.texto_do_contador
        } else {
            &[]
        };
        let desenhou = video.desenhar(olhar.olhos, luz, linhas, |proporcao| {
            olhar.calcular_visao(proporcao)
        })?;
        // Conta mesmo escondido, para os números já estarem prontos quando aparecerem.
        if desenhou && self.contador.marcar(agora) {
            self.texto_do_contador = painel::escrever(self.contador.ler());
            // A hora no título acompanha o sol, no mesmo ritmo do contador.
            if let Some(janela) = &self.janela
                && self.partida.dia.esta_andando()
            {
                self.mudar_titulo(janela);
            }
        }
        Ok(())
    }

    fn apertar(&mut self, tecla: KeyCode, janela: &Window) {
        match tecla {
            KeyCode::Escape => self.mouse.soltar(janela),
            KeyCode::Digit8 => self.partida.dia.pular(),
            KeyCode::Digit9 => self.partida.dia.andar_ou_parar(),
            KeyCode::KeyF => self.partida.trocar_enquadramento(),
            KeyCode::KeyC => self.partida.trocar_controle(),
            _ if !self.ajustes.apertar(tecla) => return,
            _ => {}
        }
        self.mudar_titulo(janela);
    }

    fn acompanhar_a_janela(&mut self, janela: &Window) {
        if self.mouse.esta_preso() {
            self.mouse.acompanhar(janela);
            self.mudar_titulo(janela);
        }
    }

    /// Enquanto não há menu, o título mostra os ajustes e como voltar ao jogo.
    fn mudar_titulo(&self, janela: &Window) {
        let volta = if self.mouse.esta_preso() {
            "Esc solta o mouse"
        } else {
            "clique para jogar"
        };
        janela.set_title(&format!(
            "Voxel: controle {} (C), {} (8 muda, 9 anda), câmera {} (F), {}, {volta}",
            self.partida.controle().descrever(),
            self.partida.dia.descrever(),
            self.partida.enquadramento().descrever(),
            self.ajustes.descrever()
        ));
    }

    fn fechar_se_falhou(&mut self, ciclo: &ActiveEventLoop, resultado: Resultado<()>) {
        if let Err(erro) = resultado {
            self.falha = Some(erro);
            ciclo.exit();
        }
    }
}

impl ApplicationHandler for Jogo {
    fn resumed(&mut self, ciclo: &ActiveEventLoop) {
        if self.janela.is_none() {
            let resultado = self.preparar(ciclo);
            self.fechar_se_falhou(ciclo, resultado);
        }
    }

    fn window_event(&mut self, ciclo: &ActiveEventLoop, _: WindowId, evento: WindowEvent) {
        let (Some(video), Some(janela)) = (&mut self.video, self.janela.clone()) else {
            return;
        };
        let janela = &*janela;
        match evento {
            WindowEvent::CloseRequested => ciclo.exit(),
            WindowEvent::Resized(tamanho) => {
                video.mudar_tamanho();
                self.contador.pausar();
                ciclo.set_control_flow(escolher_ritmo(tamanho));
                self.acompanhar_a_janela(janela);
            }
            WindowEvent::Moved(_) => self.acompanhar_a_janela(janela),
            WindowEvent::RedrawRequested => {
                let resultado = self.desenhar();
                self.fechar_se_falhou(ciclo, resultado);
            }
            WindowEvent::Focused(true) => {
                self.mouse.prender_na_abertura(janela);
                self.mudar_titulo(janela);
            }
            WindowEvent::Focused(false) => {
                self.mouse.soltar(janela);
                self.mudar_titulo(janela);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            } => {
                self.mouse.prender(janela);
                self.mudar_titulo(janela);
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(tecla),
                        state,
                        repeat,
                        ..
                    },
                ..
            } => {
                self.partida.mudar_tecla(tecla, state.is_pressed());
                if state.is_pressed() && (!repeat || Ajustes::aceita_repetir(tecla)) {
                    self.apertar(tecla, janela);
                }
            }
            _ => {}
        }
        if !self.mouse.esta_preso() {
            self.partida.soltar_teclas();
        }
    }

    /// O movimento vem direto do mouse, sem a aceleração do sistema.
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, evento: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = evento
            && self.mouse.esta_preso()
        {
            self.partida.girar(delta, self.ajustes.calcular_ganho());
        }
    }

    fn about_to_wait(&mut self, ciclo: &ActiveEventLoop) {
        let (Some(video), Some(janela)) = (&self.video, &self.janela) else {
            return;
        };
        if esta_visivel(janela.inner_size()) {
            let resultado = video.esperar_a_vez();
            // O sistema entrega o que o mouse andou antes de pedir o desenho.
            janela.request_redraw();
            self.fechar_se_falhou(ciclo, resultado);
        }
    }
}

/// No Windows, a janela minimizada tem tamanho zero.
fn esta_visivel(tamanho: PhysicalSize<u32>) -> bool {
    tamanho.width > 0 && tamanho.height > 0
}

/// A largura dividida pela altura. Minimizada, a janela não tem tamanho, e qualquer número serve.
fn medir_proporcao(tamanho: PhysicalSize<u32>) -> f32 {
    tamanho.width.max(1) as f32 / tamanho.height.max(1) as f32
}

fn escolher_ritmo(tamanho: PhysicalSize<u32>) -> ControlFlow {
    if esta_visivel(tamanho) {
        ControlFlow::Poll
    } else {
        ControlFlow::Wait
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn janela_minimizada_nao_gasta_o_processador() {
        assert_eq!(escolher_ritmo(PhysicalSize::new(0, 0)), ControlFlow::Wait);
        assert_eq!(
            escolher_ritmo(PhysicalSize::new(1280, 720)),
            ControlFlow::Poll
        );
    }
}
