//! O que acontece no jogo, sem saber de janela nem de placa de vídeo.

use std::time::Duration;

use glam::{DVec3, Mat4};
use winit::keyboard::KeyCode;

use crate::{
    ajustes::Ajustes,
    animacao::Animacao,
    camera::Camera,
    comandos::Comandos,
    controle::Controle,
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

/// Mais perto que isto do corpo, em blocos, a câmera de fora não o mostra. Ele taparia a tela.
const PERTO_DEMAIS: f64 = 0.1;

/// Quantos segundos a câmera precisa ficar livre para o corpo voltar. Andando, a perna entra e
/// sai da frente dela, e sem esta espera o corpo piscaria a cada passo.
const ESPERA_DO_CORPO: f64 = 0.5;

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
    /// Quantos segundos faltam para a câmera de fora mostrar o corpo.
    escondido: f64,
    /// A largura da janela dividida pela altura.
    proporcao: f32,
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
        Self::comecar_com(Controle::Pronto)
    }

    pub fn comecar_com(controle: Controle) -> Self {
        let mut corpo = Corpo::nascer(DVec3::ZERO);
        corpo.controle = controle;
        Self {
            mundo: terreno::montar(),
            dia: Dia::default(),
            camera: Camera::default(),
            comandos: Comandos::default(),
            relogio: Relogio::novo(controle.passo()),
            antes: corpo.clone(),
            corpo,
            animacao: Animacao::default(),
            gestos: Gestos::default(),
            enquadramento: Enquadramento::default(),
            recuo: Recuo::default(),
            escondido: 0.0,
            proporcao: 16.0 / 9.0,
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
        self.escondido = 0.0;
    }

    pub fn controle(&self) -> Controle {
        self.corpo.controle
    }

    pub fn trocar_controle(&mut self) {
        self.corpo.controle = self.corpo.controle.trocar();
        self.antes = self.corpo.clone();
        self.relogio = Relogio::novo(self.corpo.controle.passo());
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
    }

    /// Põe a câmera de fora no lugar dela. Vem depois de [`Self::avancar`], uma vez por quadro. A
    /// proporção é a largura da janela dividida pela altura.
    pub fn enquadrar(&mut self, ajustes: &Ajustes, proporcao: f32, tempo: Duration) {
        self.proporcao = proporcao;
        if self.enquadramento != Enquadramento::DosOlhos {
            let (campo, segundos) = (self.medir_campo(ajustes), tempo.as_secs_f64());
            self.recuo.avancar(self.medir_livre(campo), segundos);
            self.escondido = if self.encosta_no_corpo(&self.montar_corpo(), campo) {
                ESPERA_DO_CORPO
            } else {
                (self.escondido - segundos).max(0.0)
            };
        }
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
        let controle = self.corpo.controle;
        self.corpo = Corpo::nascer(pes);
        self.corpo.controle = controle;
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

    fn medir_livre(&self, campo_de_visao: f32) -> f64 {
        let (camera, para_tras) = self.achar_camera();
        let cego = camera.medir_espaco_cego(campo_de_visao, self.proporcao);
        medir_espaco(&self.mundo, self.achar_olhos(), para_tras, &cego)
    }

    fn medir_andado(&self) -> f64 {
        let fracao = self.relogio.medir_fracao();
        self.antes.andado + (self.corpo.andado - self.antes.andado) * fracao
    }

    /// O campo de visão com o efeito da corrida, em radianos.
    fn medir_campo(&self, ajustes: &Ajustes) -> f32 {
        let efeito = self
            .animacao
            .calcular(self.medir_andado(), ajustes.intensidade());
        ajustes.campo_em_radianos() * efeito.abertura as f32
    }

    fn montar_corpo(&self) -> Vulto {
        let direcao = self.camera.direcao();
        let postura = self
            .gestos
            .posar(self.medir_andado(), direcao, self.camera.inclinacao());
        vulto::montar(self.achar_pes(), direcao, &postura)
    }

    /// Dos olhos até a câmera de fora. Ela segue reta, para não enjoar: quem balança é o corpo.
    fn medir_recuo(&self, campo_de_visao: f32) -> DVec3 {
        self.achar_camera().1 * self.recuo.medir(self.medir_livre(campo_de_visao))
    }

    /// Se a câmera de fora encosta no corpo e o veria por dentro.
    fn encosta_no_corpo(&self, vulto: &Vulto, campo_de_visao: f32) -> bool {
        let lugar = self.achar_olhos() + self.medir_recuo(campo_de_visao);
        let cego = self
            .achar_camera()
            .0
            .medir_espaco_cego(campo_de_visao, self.proporcao)
            .mover(lugar)
            .engordar(PERTO_DEMAIS);
        vulto.caixas.iter().any(|caixa| caixa.encosta_em(&cego))
    }

    pub fn olhar(&self, ajustes: &Ajustes) -> Olhar {
        let campo_de_visao = self.medir_campo(ajustes);
        let mut vulto = self.montar_corpo();
        let desvio = if self.enquadramento == Enquadramento::DosOlhos {
            let efeito = self
                .animacao
                .calcular(self.medir_andado(), ajustes.intensidade());
            let (seno, cosseno) = self.camera.direcao().sin_cos();
            DVec3::new(cosseno * efeito.lado, efeito.altura, seno * efeito.lado)
        } else {
            vulto.aparece = self.escondido <= 0.0 && !self.encosta_no_corpo(&vulto, campo_de_visao);
            self.medir_recuo(campo_de_visao)
        };
        Olhar {
            olhos: self.achar_olhos() + desvio,
            vulto,
            camera: self.achar_camera().0,
            campo_de_visao,
        }
    }
}

fn achar_olhos_do_corpo(corpo: &Corpo) -> DVec3 {
    corpo.pes + DVec3::Y * corpo.medir_altura_dos_olhos()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{caixa::Caixa, embalo::PASSO_DA_TABELA as PASSO};

    const QUADRO: Duration = Duration::from_millis(5);
    const LARGA: f32 = 16.0 / 9.0;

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

    /// Quantos milissegundos depois da tecla os olhos saem do lugar.
    fn esperar_a_resposta(controle: Controle, tecla: KeyCode, espera: u64) -> u64 {
        let milissegundo = Duration::from_millis(1);
        let mut partida = Partida::comecar_com(controle);
        for _ in 0..200 + espera {
            partida.avancar(milissegundo);
        }
        let olhos = partida.achar_olhos();
        partida.mudar_tecla(tecla, true);
        (1..)
            .find(|_| {
                partida.avancar(milissegundo);
                (partida.achar_olhos() - olhos).length() > 1e-6
            })
            .unwrap()
    }

    #[test]
    fn com_o_passo_curto_o_corpo_responde_na_hora() {
        for tecla in [KeyCode::KeyW, KeyCode::Space, KeyCode::ShiftLeft] {
            let demora = |controle| {
                (0..50)
                    .map(move |espera| esperar_a_resposta(controle, tecla, espera))
                    .max()
            };
            assert!(demora(Controle::Pronto) <= Some(6));
            assert!(demora(Controle::Firme) <= Some(6));
            assert_eq!(demora(Controle::Minecraft), Some(51));
        }
    }

    #[test]
    fn trocar_o_controle_no_meio_do_passo_nao_tira_o_corpo_do_lugar() {
        let mut partida = Partida::comecar();
        partida.mudar_tecla(KeyCode::KeyW, true);
        for quadro in 0..600 {
            let antes = partida.achar_olhos().z;
            if quadro % 77 == 0 {
                partida.trocar_controle();
            }
            partida.avancar(Duration::from_millis(1));
            let andou = antes - partida.achar_olhos().z;
            // O salto máximo é o resto de um passo de 50 ms.
            assert!((-1e-9..0.25).contains(&andou), "andou {andou}");
        }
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
        let mut partida = Partida::comecar_com(Controle::Minecraft);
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
                partida.enquadrar(&ajustes, LARGA, QUADRO);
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

    /// Os pontos do canto e do meio da imagem, no lugar mais perto que aparece.
    fn achar_borda(olhar: &Olhar, proporcao: f32) -> Vec<DVec3> {
        let volta = olhar.calcular_visao(proporcao).inverse();
        let lado = |n: i32| (n % 5 - 2) as f32 / 2.0;
        (0..25)
            .map(|n| {
                let ponto = volta.project_point3(glam::Vec3::new(lado(n), lado(n / 5), 1.0));
                olhar.olhos + ponto.as_dvec3()
            })
            .collect()
    }

    /// Já aconteceu: com a visão aberta e perto de um barranco, um canto da imagem entrava na
    /// terra e mostrava o céu.
    #[test]
    fn com_a_visao_mais_aberta_o_canto_da_imagem_nao_entra_no_barranco() {
        let mut ajustes = Ajustes::default();
        for _ in 0..200 {
            ajustes.apertar(KeyCode::ArrowUp);
        }
        while ajustes.intensidade().corrida < 2.0 {
            ajustes.apertar(KeyCode::Digit3);
        }
        // Na janela muito larga, a imagem já começava dentro da parede, mesmo dos olhos.
        for (proporcao, trocas, giro) in [
            (LARGA, 1, (-25.0, -75.0)),
            (2.0 * LARGA, 1, (-25.0, -75.0)),
            (2.0 * LARGA, 0, (0.0, 0.0)),
            (2.0 * LARGA, 1, (0.0, 0.0)),
            (2.0 * LARGA, 2, (0.0, 0.0)),
        ] {
            let mut partida = Partida::comecar();
            partida.levar(DVec3::new(13.695, 0.0, -9.0));
            for _ in 0..trocas {
                partida.trocar_enquadramento();
            }
            partida.mudar_tecla(KeyCode::KeyW, true);
            partida.mudar_tecla(KeyCode::ControlLeft, true);
            for quadro in 0..300 {
                if quadro == 240 {
                    partida.girar(giro, 1.0);
                }
                partida.avancar(QUADRO);
                partida.enquadrar(&ajustes, proporcao, QUADRO);
                for ponto in achar_borda(&partida.olhar(&ajustes), proporcao) {
                    assert!(
                        !partida.mundo.tem_bloco(ponto.floor().as_ivec3()),
                        "no quadro {quadro}, com {proporcao}, a imagem corta o bloco em {ponto}"
                    );
                }
            }
        }
    }

    /// Já aconteceu: olhando para cima, a câmera ficava dentro da canela. De frente, na corrida
    /// contra a escada, ela entrava no tronco.
    #[test]
    fn a_camera_nunca_mostra_o_corpo_por_dentro() {
        let ajustes = Ajustes::default();
        let de_lado = &[KeyCode::KeyD][..];
        let correndo = &[KeyCode::KeyW, KeyCode::ControlLeft][..];
        for (trocas, altura, teclas) in [
            (1, -87.0, de_lado),
            (2, 87.0, de_lado),
            (2, 72.0, correndo),
            (1, -60.0, correndo),
        ] {
            let mut partida = Partida::comecar();
            for _ in 0..trocas {
                partida.trocar_enquadramento();
            }
            partida.girar((0.0, altura), 1.0);
            for quadro in 0..600 {
                for tecla in teclas {
                    partida.mudar_tecla(*tecla, quadro >= 200);
                }
                partida.avancar(QUADRO);
                partida.enquadrar(&ajustes, LARGA, QUADRO);
                let olhar = partida.olhar(&ajustes);
                for ponto in achar_borda(&olhar, LARGA) {
                    let ponto = Caixa::reta(ponto, DVec3::splat(1e-6));
                    let corta = olhar
                        .vulto
                        .caixas
                        .iter()
                        .any(|caixa| caixa.encosta_em(&ponto));
                    assert!(!(corta && olhar.vulto.aparece), "no quadro {quadro}");
                }
            }
        }
    }

    #[test]
    fn olhando_para_cima_o_corpo_nao_pisca() {
        for altura in [-89.0, -80.0, -75.0, -70.0, -60.0] {
            let mut partida = Partida::comecar();
            partida.trocar_enquadramento();
            partida.girar((180.0, altura), 1.0);
            partida.mudar_tecla(KeyCode::KeyW, true);
            let mut aparece = Vec::new();
            for _ in 0..800 {
                partida.avancar(QUADRO);
                partida.enquadrar(&Ajustes::default(), LARGA, QUADRO);
                aparece.push(partida.olhar(&Ajustes::default()).vulto.aparece);
            }
            let trocas = aparece.windows(2).filter(|par| par[0] != par[1]).count();
            assert!(
                trocas <= 2,
                "a {altura} graus, o corpo piscou {trocas} vezes"
            );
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
