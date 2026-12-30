//! O corpo do jogador. As distâncias são em blocos, e as velocidades, em blocos por
//! passo. Os números são os do Minecraft 1.8, reunidos em
//! `docs/pesquisa/camera-e-movimento.md`.

use glam::DVec3;

use crate::{
    colisao::{mover, segurar_na_borda},
    comandos::Pedido,
    mundo::Mundo,
    relogio::PASSO,
};

pub const OLHOS_EM_PE: f64 = 1.62;
const OLHOS_AGACHADO: f64 = 1.54;

const FORCA_NO_CHAO: f64 = 0.1;
const FORCA_NO_AR: f64 = 0.02;
const GANHO_DA_CORRIDA: f64 = 1.3;
const GANHO_AGACHADO: f64 = 0.3;
/// Uma tecla só empurra um pouco menos que duas na diagonal.
const FORCA_DE_UMA_TECLA: f64 = 0.98;

/// Quanto da velocidade sobra para o passo seguinte.
const EMBALO_NO_CHAO: f64 = 0.546;
const EMBALO_NO_AR: f64 = 0.91;
const EMBALO_NA_QUEDA: f64 = 0.98;
/// Abaixo disto, o corpo para de vez.
const PARADO: f64 = 0.005;

const PULO: f64 = 0.42;
const EMPURRAO_DO_PULO_CORRENDO: f64 = 0.2;
const GRAVIDADE: f64 = 0.08;

/// Em passos.
const ESPERA_ENTRE_PULOS: u32 = 10;
const TEMPO_DO_TOQUE_DUPLO: u32 = 7;

#[derive(Clone, Debug)]
pub struct Corpo {
    pub pes: DVec3,
    pub altura_dos_olhos: f64,
    /// Quantos blocos já andou com os pés no chão. O ar e a parede não contam.
    pub andado: f64,
    /// A velocidade com que chegou ao chão neste passo. Fora do pouso, é zero.
    pub queda: f64,
    /// Onde os pés estavam ao tocar o chão no último pouso. No mesmo passo, o corpo ainda
    /// anda de lado, e pode até sair de cima do bloco que o parou.
    pub toque_do_pouso: DVec3,
    velocidade: DVec3,
    esta_no_chao: bool,
    esta_correndo: bool,
    bateu_de_lado: bool,
    espera_do_pulo: u32,
    espera_do_toque: u32,
    /// Quanto saiu do lugar no último passo, em blocos.
    passo: DVec3,
}

impl Corpo {
    pub fn nascer(pes: DVec3) -> Self {
        Self {
            pes,
            altura_dos_olhos: OLHOS_EM_PE,
            andado: 0.0,
            queda: 0.0,
            toque_do_pouso: pes,
            velocidade: DVec3::ZERO,
            esta_no_chao: false,
            esta_correndo: false,
            bateu_de_lado: false,
            espera_do_pulo: 0,
            espera_do_toque: 0,
            passo: DVec3::ZERO,
        }
    }

    pub fn esta_no_chao(&self) -> bool {
        self.esta_no_chao
    }

    pub fn esta_correndo(&self) -> bool {
        self.esta_correndo
    }

    pub fn esta_agachado(&self) -> bool {
        self.altura_dos_olhos < OLHOS_EM_PE
    }

    /// O quanto andou de lado no último passo, em blocos por segundo.
    pub fn medir_velocidade(&self) -> f64 {
        let deslocamento = self.medir_deslocamento();
        deslocamento.x.hypot(deslocamento.z)
    }

    /// Quanto saiu do lugar no último passo, em blocos por segundo. Quem empurra uma parede não
    /// sai do lugar.
    pub fn medir_deslocamento(&self) -> DVec3 {
        self.passo / PASSO.as_secs_f64()
    }

    /// Avança um passo. A direção é a da câmera, em radianos.
    pub fn andar(&mut self, pedido: Pedido, direcao: f64, mundo: &Mundo) {
        self.parar_o_que_e_quase_nada();
        self.decidir_a_corrida(pedido);
        let embalo = if self.esta_no_chao {
            EMBALO_NO_CHAO
        } else {
            EMBALO_NO_AR
        };
        let empurrao = self.calcular_empurrao(pedido, direcao);
        self.pular_se_pediu(pedido, direcao);
        self.velocidade += empurrao;

        let caminho = if pedido.agachar {
            segurar_na_borda(mundo, self.pes, self.velocidade)
        } else {
            self.velocidade
        };
        let andado = mover(mundo, self.pes, caminho);
        self.pes += andado;
        self.sentir_a_batida(caminho, andado);

        self.velocidade.y = (self.velocidade.y - GRAVIDADE) * EMBALO_NA_QUEDA;
        self.velocidade.x *= embalo;
        self.velocidade.z *= embalo;
        self.altura_dos_olhos = if pedido.agachar {
            OLHOS_AGACHADO
        } else {
            OLHOS_EM_PE
        };
    }

    fn parar_o_que_e_quase_nada(&mut self) {
        for eixo in 0..3 {
            if self.velocidade[eixo].abs() < PARADO {
                self.velocidade[eixo] = 0.0;
            }
        }
    }

    /// Corre com a tecla própria ou com dois toques para a frente.
    fn decidir_a_corrida(&mut self, pedido: Pedido) {
        let vai_para_a_frente = pedido.frente > 0.0;
        let mut tocou_duas_vezes = false;
        self.espera_do_toque = self.espera_do_toque.saturating_sub(1);
        if vai_para_a_frente && pedido.toques_na_frente > 0 && self.esta_no_chao {
            // Os dois toques podem cair no mesmo passo.
            tocou_duas_vezes = self.espera_do_toque > 0 || pedido.toques_na_frente > 1;
            self.espera_do_toque = TEMPO_DO_TOQUE_DUPLO;
        }
        self.esta_correndo = (self.esta_correndo || pedido.correr || tocou_duas_vezes)
            && vai_para_a_frente
            && !pedido.agachar
            && !self.bateu_de_lado;
    }

    fn calcular_empurrao(&self, pedido: Pedido, direcao: f64) -> DVec3 {
        let forca = if self.esta_no_chao {
            FORCA_NO_CHAO
        } else {
            FORCA_NO_AR
        };
        let ganho = if self.esta_correndo {
            GANHO_DA_CORRIDA
        } else {
            1.0
        };
        let teclas = if pedido.agachar { GANHO_AGACHADO } else { 1.0 } * FORCA_DE_UMA_TECLA;
        let (lado, frente) = (pedido.lado * teclas, pedido.frente * teclas);
        // Andar na diagonal não pode ser andar mais rápido.
        let sobra = lado.hypot(frente).max(1.0);
        let (seno, cosseno) = direcao.sin_cos();
        DVec3::new(
            lado * cosseno + frente * seno,
            0.0,
            lado * seno - frente * cosseno,
        ) * (forca * ganho / sobra)
    }

    fn pular_se_pediu(&mut self, pedido: Pedido, direcao: f64) {
        self.espera_do_pulo = self.espera_do_pulo.saturating_sub(1);
        if !pedido.pular {
            self.espera_do_pulo = 0;
        } else if self.esta_no_chao && self.espera_do_pulo == 0 {
            self.velocidade.y = PULO;
            self.espera_do_pulo = ESPERA_ENTRE_PULOS;
            if self.esta_correndo {
                let (seno, cosseno) = direcao.sin_cos();
                self.velocidade += DVec3::new(seno, 0.0, -cosseno) * EMPURRAO_DO_PULO_CORRENDO;
            }
        }
    }

    fn sentir_a_batida(&mut self, caminho: DVec3, andado: DVec3) {
        let bateu = caminho.cmpne(andado);
        let estava_no_chao = self.esta_no_chao;
        self.esta_no_chao = bateu.y && caminho.y < 0.0;
        self.passo = andado;
        self.queda = 0.0;
        if self.esta_no_chao {
            self.andado += andado.x.hypot(andado.z);
            // Quem nasce com os pés no chão só se apoia: não caiu de lugar nenhum.
            if !estava_no_chao && andado.y < 0.0 {
                self.queda = -caminho.y / PASSO.as_secs_f64();
                // A colisão resolve a altura antes dos lados.
                self.toque_do_pouso = self.pes - andado.with_y(0.0);
            }
        }
        self.bateu_de_lado = bateu.x || bateu.z;
        // O lado que a borda segurou perde a velocidade inteira. O pouco que ainda andou
        // bastaria para o corpo cair depois de levantar.
        let segurou = self.velocidade.cmpne(caminho);
        self.velocidade = DVec3::select(segurou, DVec3::ZERO, andado);
    }
}

#[cfg(test)]
mod testes;
