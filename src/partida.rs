//! O que acontece no jogo, sem saber de janela nem de placa de vídeo.

use std::time::Duration;

use glam::{DVec3, Mat4};
use winit::keyboard::KeyCode;

use crate::{
    camera::Camera, comandos::Comandos, corpo::Corpo, mundo::Mundo, pista, relogio::Relogio,
};

pub struct Partida {
    pub mundo: Mundo,
    camera: Camera,
    comandos: Comandos,
    relogio: Relogio,
    corpo: Corpo,
    /// Onde o corpo estava no passo anterior.
    antes: Corpo,
}

impl Partida {
    pub fn comecar() -> Self {
        let corpo = Corpo::nascer(DVec3::ZERO);
        Self {
            mundo: pista::montar(),
            camera: Camera::default(),
            comandos: Comandos::default(),
            relogio: Relogio::default(),
            antes: corpo.clone(),
            corpo,
        }
    }

    /// A câmera gira na hora, mesmo com o corpo no meio de um passo.
    pub fn girar(&mut self, mouse: (f64, f64), graus_por_unidade: f64) {
        self.camera.girar(mouse, graus_por_unidade);
    }

    pub fn mudar_tecla(&mut self, tecla: KeyCode, apertou: bool) {
        self.comandos.mudar(tecla, apertou);
    }

    /// Sem isto, uma tecla solta fora da janela ficaria apertada para sempre.
    pub fn soltar_teclas(&mut self) {
        self.comandos = Comandos::default();
    }

    pub fn avancar(&mut self, tempo: Duration) {
        for _ in 0..self.relogio.avancar(tempo) {
            self.antes = self.corpo.clone();
            let pedido = self.comandos.ler();
            self.corpo.andar(pedido, self.camera.direcao(), &self.mundo);
        }
    }

    /// Os olhos ficam entre o passo anterior e o atual. Desenhar só nos passos faria o
    /// mundo tremer.
    pub fn achar_olhos(&self) -> DVec3 {
        let fracao = self.relogio.medir_fracao();
        achar_olhos_do_corpo(&self.antes).lerp(achar_olhos_do_corpo(&self.corpo), fracao)
    }

    pub fn calcular_visao(&self, campo_de_visao: f32, proporcao: f32) -> Mat4 {
        self.camera.calcular_visao(campo_de_visao, proporcao)
    }
}

fn achar_olhos_do_corpo(corpo: &Corpo) -> DVec3 {
    corpo.pes + DVec3::Y * corpo.altura_dos_olhos
}

#[cfg(test)]
mod testes {
    use super::*;

    const QUADRO: Duration = Duration::from_millis(5);

    #[test]
    fn o_desenho_anda_um_pouco_a_cada_quadro() {
        let mut partida = Partida::comecar();
        partida.mudar_tecla(KeyCode::KeyW, true);
        partida.avancar(Duration::from_millis(250));
        partida.avancar(Duration::from_millis(250));
        let mut antes = partida.achar_olhos().z;
        for _ in 0..40 {
            partida.avancar(QUADRO);
            let agora = partida.achar_olhos().z;
            // A 4,317 blocos por segundo, são 0,0216 por quadro de 5 ms.
            assert!((antes - agora - 0.0216).abs() < 0.0005);
            antes = agora;
        }
    }

    #[test]
    fn a_camera_gira_livre_enquanto_o_corpo_freia() {
        let mut partida = Partida::comecar();
        partida.mudar_tecla(KeyCode::KeyW, true);
        partida.avancar(Duration::from_millis(250));
        partida.avancar(Duration::from_millis(250));
        partida.soltar_teclas();
        let (visao, olhos) = (partida.calcular_visao(1.2, 1.0), partida.achar_olhos());
        partida.girar((600.0, 0.0), 0.15);
        assert_ne!(partida.calcular_visao(1.2, 1.0), visao);
        assert_eq!(partida.achar_olhos(), olhos);
        partida.avancar(Duration::from_millis(250));
        let freada = partida.achar_olhos() - olhos;
        // O corpo ainda desliza para o norte, embora a câmera já olhe para o leste.
        assert!(freada.z < -0.1 && freada.x.abs() < 1e-9);
    }

    /// Toca o W duas vezes e devolve a velocidade antes da escada, em blocos por segundo.
    fn tocar_duas_vezes(espera: u64, solta: u64) -> f64 {
        let mut partida = Partida::comecar();
        let avancar = |partida: &mut Partida, tempo: u64| {
            for _ in 0..tempo {
                partida.avancar(Duration::from_millis(1));
            }
        };
        avancar(&mut partida, espera);
        partida.mudar_tecla(KeyCode::KeyW, true);
        avancar(&mut partida, 60);
        partida.mudar_tecla(KeyCode::KeyW, false);
        avancar(&mut partida, solta);
        partida.mudar_tecla(KeyCode::KeyW, true);
        avancar(&mut partida, 700);
        let antes = partida.achar_olhos().z;
        avancar(&mut partida, 200);
        (antes - partida.achar_olhos().z) / 0.2
    }

    #[test]
    fn dois_toques_correm_em_qualquer_momento_do_passo() {
        for espera in 100..150 {
            for solta in [1, 10, 30, 80] {
                let velocidade = tocar_duas_vezes(espera, solta);
                assert!(
                    (velocidade - 5.612).abs() < 0.01,
                    "com {espera} ms parado e {solta} ms solta, andou a {velocidade}"
                );
            }
        }
        // Devagar demais, são dois começos de caminhada.
        assert!((tocar_duas_vezes(100, 600) - 4.317).abs() < 0.01);
    }

    #[test]
    fn soltar_as_teclas_para_o_corpo() {
        let mut partida = Partida::comecar();
        partida.mudar_tecla(KeyCode::KeyW, true);
        partida.soltar_teclas();
        partida.avancar(Duration::from_millis(250));
        assert_eq!(partida.achar_olhos().z, 0.0);
    }
}
