//! O que acontece no jogo, sem saber de janela nem de placa de vídeo.

use std::time::Duration;

use glam::{DVec3, Mat4};
use winit::keyboard::KeyCode;

use crate::{
    ajustes::Ajustes,
    animacao::Animacao,
    camera::Camera,
    comandos::Comandos,
    corpo::Corpo,
    dia::Dia,
    enquadramento::{Enquadramento, Recuo, medir_espaco},
    mundo::Mundo,
    pisada::{Compasso, Pisada},
    postura::Gestos,
    relogio::Relogio,
    terreno,
    vulto::{self, Vulto},
};

/// Mais perto que isto, em blocos, a câmera de fora veria o corpo por dentro.
const PERTO_DEMAIS: f64 = 0.6;

pub struct Partida {
    pub mundo: Mundo,
    pub dia: Dia,
    camera: Camera,
    comandos: Comandos,
    relogio: Relogio,
    corpo: Corpo,
    /// Onde o corpo estava no passo anterior.
    antes: Corpo,
    animacao: Animacao,
    gestos: Gestos,
    enquadramento: Enquadramento,
    recuo: Recuo,
    compasso: Compasso,
    pisadas: Vec<Pisada>,
}

/// De onde e como o jogador vê o mundo em um quadro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Olhar {
    /// De onde se vê. Na câmera de fora, não é onde ficam os olhos do corpo.
    pub olhos: DVec3,
    pub vulto: Vulto,
    camera: Camera,
    campo_de_visao: f32,
}

impl Olhar {
    /// Recebe a largura da imagem dividida pela altura.
    pub fn calcular_visao(&self, proporcao: f32) -> Mat4 {
        self.camera.calcular_visao(self.campo_de_visao, proporcao)
    }

    /// Quantos blocos um lugar está à direita dos olhos. À esquerda, dá menos que zero.
    pub fn medir_lado(&self, lugar: DVec3) -> f64 {
        let (seno, cosseno) = self.camera.direcao().sin_cos();
        (lugar - self.olhos).dot(DVec3::new(cosseno, 0.0, seno))
    }
}

impl Partida {
    pub fn comecar() -> Self {
        let corpo = Corpo::nascer(DVec3::ZERO);
        Self {
            mundo: terreno::montar(),
            dia: Dia::default(),
            camera: Camera::default(),
            comandos: Comandos::default(),
            relogio: Relogio::default(),
            antes: corpo.clone(),
            corpo,
            animacao: Animacao::default(),
            gestos: Gestos::default(),
            enquadramento: Enquadramento::default(),
            recuo: Recuo::default(),
            compasso: Compasso::default(),
            pisadas: Vec::new(),
        }
    }

    /// A câmera gira na hora, mesmo com o corpo no meio de um passo.
    pub fn girar(&mut self, mouse: (f64, f64), graus_por_unidade: f64) {
        self.camera.girar(mouse, graus_por_unidade);
    }

    pub fn enquadramento(&self) -> Enquadramento {
        self.enquadramento
    }

    /// Passa dos olhos para trás, de trás para a frente e volta.
    pub fn trocar_enquadramento(&mut self) {
        self.enquadramento = self.enquadramento.trocar();
        self.recuo = Recuo::default();
    }

    pub fn mudar_tecla(&mut self, tecla: KeyCode, apertou: bool) {
        self.comandos.mudar(tecla, apertou);
    }

    /// Sem isto, uma tecla solta fora da janela ficaria apertada para sempre.
    pub fn soltar_teclas(&mut self) {
        self.comandos = Comandos::default();
    }

    pub fn avancar(&mut self, tempo: Duration) {
        self.dia.avancar(tempo);
        self.pisadas.clear();
        for trecho in self.relogio.avancar(tempo) {
            let segundos = trecho.tempo.as_secs_f64();
            self.animacao.avancar(&self.corpo, segundos);
            self.gestos.avancar(&self.corpo, segundos);
            self.pisadas.extend(self.compasso.andar(
                [&self.antes, &self.corpo],
                trecho.fracao,
                self.camera.direcao(),
                &self.mundo,
            ));
            if trecho.termina_em_passo {
                self.dar_um_passo();
            }
        }
        let livre = medir_espaco(&self.mundo, self.achar_olhos(), self.achar_camera().1);
        self.recuo.avancar(livre, tempo.as_secs_f64());
    }

    fn dar_um_passo(&mut self) {
        self.antes = self.corpo.clone();
        // O desenho chega agora ao fim do passo anterior, e só agora mostra o pouso.
        self.animacao.pousar(self.antes.queda);
        self.gestos.pousar(self.antes.queda);
        if self.antes.queda > 0.0 {
            self.pisadas
                .extend(self.compasso.pousar(&self.antes, &self.mundo));
        }
        let pedido = self.comandos.ler();
        self.corpo.andar(pedido, self.camera.direcao(), &self.mundo);
    }

    /// Os toques no chão que aconteceram no último quadro.
    pub fn pisadas(&self) -> &[Pisada] {
        &self.pisadas
    }

    #[cfg(test)]
    pub fn levar(&mut self, pes: DVec3) {
        self.corpo = Corpo::nascer(pes);
        self.antes = self.corpo.clone();
    }

    /// Os olhos ficam entre o passo anterior e o atual. Desenhar só nos passos faria o
    /// mundo tremer.
    fn achar_olhos(&self) -> DVec3 {
        let fracao = self.relogio.medir_fracao();
        achar_olhos_do_corpo(&self.antes).lerp(achar_olhos_do_corpo(&self.corpo), fracao)
    }

    pub fn achar_pes(&self) -> DVec3 {
        let fracao = self.relogio.medir_fracao();
        self.antes.pes.lerp(self.corpo.pes, fracao)
    }

    /// A câmera do enquadramento e para que lado dos olhos ela se afasta.
    fn achar_camera(&self) -> (Camera, DVec3) {
        let camera = match self.enquadramento {
            Enquadramento::DosOlhos | Enquadramento::DeTras => self.camera,
            Enquadramento::DeFrente => self.camera.virar(),
        };
        (camera, -camera.medir_frente())
    }

    pub fn olhar(&self, ajustes: &Ajustes) -> Olhar {
        let fracao = self.relogio.medir_fracao();
        let andado = self.antes.andado + (self.corpo.andado - self.antes.andado) * fracao;
        let efeito = self.animacao.calcular(andado, ajustes.intensidade());
        let olhos = self.achar_olhos();
        let (camera, para_tras) = self.achar_camera();
        let direcao = self.camera.direcao();
        let postura = self.gestos.posar(andado, direcao, self.camera.inclinacao());
        let mut vulto = vulto::montar(self.achar_pes(), direcao, &postura);
        let desvio = if self.enquadramento == Enquadramento::DosOlhos {
            let (seno, cosseno) = direcao.sin_cos();
            DVec3::new(cosseno * efeito.lado, efeito.altura, seno * efeito.lado)
        } else {
            // De fora, quem balança é o corpo. A câmera segue reta, para não enjoar.
            let recuo = self
                .recuo
                .medir(medir_espaco(&self.mundo, olhos, para_tras));
            vulto.aparece = recuo > PERTO_DEMAIS;
            para_tras * recuo
        };
        Olhar {
            olhos: olhos + desvio,
            vulto,
            camera,
            campo_de_visao: ajustes.campo_em_radianos() * efeito.abertura as f32,
        }
    }
}

fn achar_olhos_do_corpo(corpo: &Corpo) -> DVec3 {
    corpo.pes + DVec3::Y * corpo.altura_dos_olhos
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::relogio::PASSO;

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
        let (camera, olhos) = (partida.camera, partida.achar_olhos());
        partida.girar((600.0, 0.0), 0.15);
        assert_ne!(partida.camera, camera);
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

    /// Corre, pula, cai e gira, e devolve o olhar de cada quadro.
    fn jogar(ajustes: &Ajustes) -> (Vec<Olhar>, Vec<DVec3>) {
        let mut partida = Partida::comecar();
        partida.mudar_tecla(KeyCode::KeyW, true);
        partida.mudar_tecla(KeyCode::ControlLeft, true);
        partida.mudar_tecla(KeyCode::Space, true);
        (0..1200)
            .map(|_| {
                partida.girar((0.5, 0.1), 0.15);
                partida.avancar(QUADRO);
                (partida.olhar(ajustes), partida.corpo.pes)
            })
            .unzip()
    }

    /// Corre, pula e pousa, e devolve o olhar a cada 100 ms de jogo.
    fn jogar_em_quadros(quadro: u64, espera: u64) -> Vec<Olhar> {
        let mut partida = Partida::comecar();
        partida.avancar(Duration::from_millis(espera));
        let mut olhares = Vec::new();
        for decimo in 0..60 {
            partida.mudar_tecla(KeyCode::Space, decimo == 20);
            partida.mudar_tecla(KeyCode::KeyW, (30..40).contains(&decimo));
            partida.mudar_tecla(KeyCode::ControlLeft, (30..40).contains(&decimo));
            for _ in 0..100 / quadro {
                partida.avancar(Duration::from_millis(quadro));
            }
            olhares.push(partida.olhar(&Ajustes::default()));
        }
        olhares
    }

    #[test]
    fn a_camera_e_a_mesma_com_o_jogo_rapido_e_com_o_jogo_pesado() {
        // As esperas põem o pouso no fim, no meio e fora do compasso do quadro longo.
        for espera in [0, 50, 20] {
            let (rapido, pesado) = (jogar_em_quadros(1, espera), jogar_em_quadros(100, espera));
            for (decimo, (rapido, pesado)) in rapido.iter().zip(&pesado).enumerate() {
                let desvio = (rapido.olhos - pesado.olhos).length();
                assert!(desvio < 1e-9, "aos {decimo} décimos, {desvio} de desvio");
                let abertura = (rapido.campo_de_visao - pesado.campo_de_visao).abs();
                assert!(
                    abertura < 1e-6,
                    "aos {decimo} décimos, {abertura} de abertura"
                );
                for (rapido, pesado) in rapido.vulto.caixas.iter().zip(&pesado.vulto.caixas) {
                    let desvio = (rapido.centro - pesado.centro).length();
                    assert!(desvio < 1e-6, "aos {decimo} décimos, {desvio} no corpo");
                }
            }
        }
    }

    #[test]
    fn no_instante_do_pouso_a_camera_ainda_nao_cedeu() {
        let mut partida = Partida::comecar();
        for _ in 0..40 {
            partida.avancar(PASSO);
        }
        partida.mudar_tecla(KeyCode::Space, true);
        partida.avancar(PASSO);
        partida.mudar_tecla(KeyCode::Space, false);
        for _ in 0..10 {
            partida.avancar(PASSO);
        }
        partida.avancar(2 * PASSO);
        assert_eq!(partida.antes.pes.y, 0.0);
        assert!((partida.olhar(&Ajustes::default()).olhos.y - 1.62).abs() < 1e-9);
        partida.avancar(PASSO);
        assert!(partida.olhar(&Ajustes::default()).olhos.y < 1.60);
    }

    #[test]
    fn a_camera_de_fora_mostra_o_corpo_e_nao_muda_o_caminho_dele() {
        let ajustes = Ajustes::default();
        let jogar_de = |trocas: usize| {
            let mut partida = Partida::comecar();
            for _ in 0..trocas {
                partida.trocar_enquadramento();
            }
            partida.mudar_tecla(KeyCode::KeyW, true);
            partida.mudar_tecla(KeyCode::Space, true);
            let mut caminho = Vec::new();
            for quadro in 0..800 {
                partida.girar((0.7, if quadro < 400 { 0.4 } else { -0.5 }), 0.15);
                partida.avancar(QUADRO);
                let olhar = partida.olhar(&ajustes);
                assert!(!partida.mundo.tem_bloco(olhar.olhos.floor().as_ivec3()));
                assert!(trocas > 0 || !olhar.vulto.aparece);
                caminho.push((partida.corpo.pes, olhar.vulto.caixas));
            }
            (caminho, partida)
        };
        let (dos_olhos, _) = jogar_de(0);
        for (trocas, sinal) in [(1, -1.0), (2, 1.0)] {
            let (de_fora, partida) = jogar_de(trocas);
            assert!(de_fora == dos_olhos);
            let olhar = partida.olhar(&ajustes);
            let ate_a_camera = olhar.olhos - partida.achar_olhos();
            assert!(ate_a_camera.dot(partida.camera.medir_frente()) * sinal > 0.0);
        }
    }

    #[test]
    fn nascer_no_chao_nao_e_uma_queda() {
        let mut partida = Partida::comecar();
        for _ in 0..100 {
            partida.avancar(QUADRO);
            let altura = partida.olhar(&Ajustes::default()).olhos.y;
            assert!((altura - 1.62).abs() < 1e-9, "a câmera foi para {altura}");
        }
    }

    #[test]
    fn os_efeitos_nao_mudam_a_mira_nem_o_corpo() {
        let (com, pes_com) = jogar(&Ajustes::default());
        let (sem, pes_sem) = jogar(&Ajustes::sem_efeitos());
        assert_eq!(pes_com, pes_sem);
        assert_ne!(com, sem);
        for (com, sem) in com.iter().zip(&sem) {
            assert_eq!(com.camera, sem.camera);
            // O ponto na mira sem efeito continua no meio da tela com efeito.
            let frente = sem.calcular_visao(1.5).inverse() * glam::Vec4::new(0.0, 0.0, 1.0, 1.0);
            let lugar = com.calcular_visao(1.5) * frente;
            assert!((lugar.x / lugar.w).abs() < 1e-4 && (lugar.y / lugar.w).abs() < 1e-4);
        }
    }

    #[test]
    fn no_zero_a_camera_fica_exatamente_nos_olhos() {
        let ajustes = Ajustes::sem_efeitos();
        let mut partida = Partida::comecar();
        partida.mudar_tecla(KeyCode::KeyW, true);
        partida.mudar_tecla(KeyCode::ControlLeft, true);
        for _ in 0..200 {
            partida.avancar(QUADRO);
            let olhar = partida.olhar(&ajustes);
            assert_eq!(olhar.olhos, partida.achar_olhos());
            assert_eq!(olhar.campo_de_visao, ajustes.campo_em_radianos());
        }
    }

    #[test]
    fn depois_do_pulo_a_camera_cede_e_volta() {
        let mut partida = Partida::comecar();
        let ajustes = Ajustes::default();
        // O corpo nasce sem tocar o chão, e só pula depois de apoiar os pés.
        for _ in 0..240 {
            partida.avancar(QUADRO);
        }
        partida.mudar_tecla(KeyCode::Space, true);
        partida.avancar(QUADRO);
        partida.mudar_tecla(KeyCode::Space, false);
        let mut fundo: f64 = 0.0;
        let mut fim = 0.0;
        for _ in 0..3 * 60 * 4 {
            partida.avancar(QUADRO);
            fim = partida.olhar(&ajustes).olhos.y - partida.achar_olhos().y;
            fundo = fundo.min(fim);
        }
        assert!(fundo < -0.03, "a câmera cedeu só {fundo}");
        assert!(fim.abs() < 1e-4);
    }
}
