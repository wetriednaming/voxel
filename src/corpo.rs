//! O corpo do jogador. As distâncias são em blocos, e as velocidades, em blocos a cada 50 ms.
//! Os números são os do Minecraft 1.8, reunidos em `docs/pesquisa/camera-e-movimento.md`.

use std::time::Duration;

use glam::DVec3;

use crate::{
    colisao::{mover, segurar_na_borda},
    comandos::Pedido,
    controle::{Controle, EMBALO_NO_CHAO},
    embalo::{Embalo, PASSO_DA_TABELA},
    mola::Mola,
    mundo::Mundo,
};

pub const OLHOS_EM_PE: f64 = 1.62;
const OLHOS_AGACHADO: f64 = 1.54;

const FORCA_NO_CHAO: f64 = 0.1;
const FORCA_NO_AR: f64 = 0.02;
const GANHO_DA_CORRIDA: f64 = 1.3;
const GANHO_AGACHADO: f64 = 0.3;
/// Uma tecla só empurra um pouco menos que duas na diagonal.
const FORCA_DE_UMA_TECLA: f64 = 0.98;

/// Quanto da velocidade sobra depois de 50 ms.
const EMBALO_NO_AR: f64 = 0.91;
const EMBALO_NA_QUEDA: f64 = 0.98;
/// Abaixo disto, o corpo para de vez.
const PARADO: f64 = 0.005;

const PULO: f64 = 0.42;
const EMPURRAO_DO_PULO_CORRENDO: f64 = 0.2;
const GRAVIDADE: f64 = 0.08;
/// A velocidade de quem está apoiado. O corpo sempre empurra um pouco o chão, e é assim que
/// percebe quando ele acaba.
const APOIADO: f64 = -GRAVIDADE * EMBALO_NA_QUEDA;

const ESPERA_ENTRE_PULOS: Duration = Duration::from_millis(500);
const TEMPO_DO_TOQUE_DUPLO: Duration = Duration::from_millis(350);
/// Por quanto tempo o atrito do chão ainda vale depois do pulo. É o passo do Minecraft em que o
/// corpo pula. Sem isto, correr pulando ficaria bem mais rápido.
const SAIDA_DO_CHAO: Duration = PASSO_DA_TABELA;

#[derive(Clone, Debug)]
pub struct Corpo {
    pub pes: DVec3,
    pub controle: Controle,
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
    esta_agachado: bool,
    /// Uma parede parou o corpo no último passo. Raspar nela pode não contar.
    bateu_na_parede: bool,
    /// Quanto os olhos estão abaixo do lugar deles em pé, em blocos.
    descida: Mola,
    pulava: bool,
    espera_do_pulo: Duration,
    espera_do_toque: Duration,
    /// Quanto falta para esquecer um pulo pedido no ar.
    pulo_lembrado: Duration,
    saida_do_chao: Duration,
    /// Quanto saiu do lugar no último passo, em blocos.
    passo: DVec3,
}

impl Corpo {
    pub fn nascer(pes: DVec3) -> Self {
        Self {
            pes,
            controle: Controle::default(),
            andado: 0.0,
            queda: 0.0,
            toque_do_pouso: pes,
            velocidade: DVec3::Y * APOIADO,
            esta_no_chao: false,
            esta_correndo: false,
            esta_agachado: false,
            bateu_na_parede: false,
            descida: Mola::default(),
            pulava: false,
            espera_do_pulo: Duration::ZERO,
            espera_do_toque: Duration::ZERO,
            pulo_lembrado: Duration::ZERO,
            saida_do_chao: Duration::ZERO,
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
        self.esta_agachado
    }

    pub fn medir_altura_dos_olhos(&self) -> f64 {
        OLHOS_EM_PE - self.descida.valor
    }

    /// O quanto andou de lado no último passo, em blocos por segundo.
    pub fn medir_velocidade(&self) -> f64 {
        let deslocamento = self.medir_deslocamento();
        deslocamento.x.hypot(deslocamento.z)
    }

    /// Quanto saiu do lugar no último passo, em blocos por segundo. Quem empurra uma parede não
    /// sai do lugar.
    pub fn medir_deslocamento(&self) -> DVec3 {
        self.passo / self.controle.passo().as_secs_f64()
    }

    /// Avança um passo. A direção é a da câmera, em radianos.
    pub fn andar(&mut self, pedido: Pedido, direcao: f64, mundo: &Mundo) {
        self.decidir_a_corrida(pedido);
        self.pular_se_pediu(pedido, direcao);
        let empurrao = self.calcular_empurrao(pedido, direcao);
        if empurrao == DVec3::ZERO {
            self.parar_o_que_e_quase_nada();
        }
        let (inteiro, velocidade) = self.calcular_caminho(empurrao);
        self.saida_do_chao = self.saida_do_chao.saturating_sub(self.controle.passo());

        let caminho = if pedido.agachar {
            segurar_na_borda(mundo, self.pes, inteiro)
        } else {
            inteiro
        };
        let andado = mover(mundo, self.pes, caminho);
        self.pes += andado;
        // O lado que a parede ou a borda segurou perde a velocidade inteira. O pouco que ainda
        // andou na borda bastaria para o corpo cair depois de levantar.
        self.velocidade = DVec3::select(inteiro.cmpne(andado), DVec3::ZERO, velocidade);
        self.sentir_a_batida(caminho, andado, empurrao);
        self.mover_os_olhos(pedido.agachar);
    }

    /// Só vale para quem soltou as teclas: no passo curto, a arrancada também começa quase em
    /// nada. A altura fica de fora, porque no topo do pulo ela passa por zero e continua.
    fn parar_o_que_e_quase_nada(&mut self) {
        for lado in [&mut self.velocidade.x, &mut self.velocidade.z] {
            if lado.abs() < PARADO {
                *lado = 0.0;
            }
        }
    }

    /// Corre com a tecla própria ou com dois toques para a frente.
    fn decidir_a_corrida(&mut self, pedido: Pedido) {
        let vai_para_a_frente = pedido.frente > 0.0;
        let mut tocou_duas_vezes = false;
        self.espera_do_toque = self.espera_do_toque.saturating_sub(self.controle.passo());
        if vai_para_a_frente && pedido.toques_na_frente > 0 && self.esta_no_chao {
            // Os dois toques podem cair no mesmo passo.
            tocou_duas_vezes = !self.espera_do_toque.is_zero() || pedido.toques_na_frente > 1;
            self.espera_do_toque = TEMPO_DO_TOQUE_DUPLO;
        }
        self.esta_correndo = (self.esta_correndo || pedido.correr || tocou_duas_vezes)
            && vai_para_a_frente
            && !pedido.agachar
            && !self.bateu_na_parede;
    }

    fn sente_o_chao(&self) -> bool {
        self.esta_no_chao || !self.saida_do_chao.is_zero()
    }

    fn calcular_empurrao(&self, pedido: Pedido, direcao: f64) -> DVec3 {
        let forca = if self.sente_o_chao() {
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

    /// O caminho deste passo em um mundo sem blocos, e a velocidade que fica para o próximo.
    fn calcular_caminho(&self, empurrao: DVec3) -> (DVec3, DVec3) {
        let sobra = if !self.sente_o_chao() {
            EMBALO_NO_AR
        } else if empurrao == DVec3::ZERO {
            self.controle.embalo_da_parada()
        } else {
            EMBALO_NO_CHAO
        };
        let passo = self.controle.passo();
        let x = Embalo::empurrar(empurrao.x, sobra).andar(self.velocidade.x, passo);
        let y = Embalo::cair(GRAVIDADE, EMBALO_NA_QUEDA).andar(self.velocidade.y, passo);
        let z = Embalo::empurrar(empurrao.z, sobra).andar(self.velocidade.z, passo);
        (DVec3::new(x.0, y.0, z.0), DVec3::new(x.1, y.1, z.1))
    }

    fn pular_se_pediu(&mut self, pedido: Pedido, direcao: f64) {
        let passo = self.controle.passo();
        self.espera_do_pulo = self.espera_do_pulo.saturating_sub(passo);
        self.pulo_lembrado = self.pulo_lembrado.saturating_sub(passo);
        if !pedido.pular {
            self.espera_do_pulo = Duration::ZERO;
        } else if !self.pulava {
            self.pulo_lembrado = self.controle.memoria_do_pulo();
        }
        self.pulava = pedido.pular;
        let quer_pular = pedido.pular || !self.pulo_lembrado.is_zero();
        if quer_pular && self.esta_no_chao && self.espera_do_pulo.is_zero() {
            self.velocidade.y = PULO;
            self.espera_do_pulo = ESPERA_ENTRE_PULOS;
            self.pulo_lembrado = Duration::ZERO;
            self.saida_do_chao = SAIDA_DO_CHAO;
            if self.esta_correndo {
                let (seno, cosseno) = direcao.sin_cos();
                self.velocidade += DVec3::new(seno, 0.0, -cosseno) * EMPURRAO_DO_PULO_CORRENDO;
            }
        }
    }

    fn sentir_a_batida(&mut self, caminho: DVec3, andado: DVec3, empurrao: DVec3) {
        let bateu = caminho.cmpne(andado);
        let estava_no_chao = self.esta_no_chao;
        self.esta_no_chao = bateu.y && caminho.y < 0.0;
        self.passo = andado;
        self.queda = 0.0;
        if bateu.y {
            self.velocidade.y = APOIADO;
        }
        if self.esta_no_chao {
            self.andado += andado.x.hypot(andado.z);
            // Quem nasce com os pés no chão só se apoia: não caiu de lugar nenhum.
            if !estava_no_chao && andado.y < 0.0 {
                self.queda = -caminho.y / self.controle.passo().as_secs_f64();
                // A colisão resolve a altura antes dos lados.
                self.toque_do_pouso = self.pes - andado.with_y(0.0);
            }
        }
        let rumo = empurrao.normalize_or_zero();
        let limite = self.controle.batida_que_para();
        self.bateu_na_parede =
            (bateu.x && rumo.x.abs() >= limite) || (bateu.z && rumo.z.abs() >= limite);
    }

    /// O corpo agacha na hora. Só os olhos podem levar um instante para descer.
    fn mover_os_olhos(&mut self, agachar: bool) {
        self.esta_agachado = agachar;
        let alvo = if agachar {
            OLHOS_EM_PE - OLHOS_AGACHADO
        } else {
            0.0
        };
        match self.controle.mola_de_agachar() {
            Some(forca) => {
                let segundos = self.controle.passo().as_secs_f64();
                self.descida.avancar(alvo, forca, segundos);
            }
            None => {
                self.descida = Mola {
                    valor: alvo,
                    velocidade: 0.0,
                }
            }
        }
    }
}

#[cfg(test)]
mod testes;
