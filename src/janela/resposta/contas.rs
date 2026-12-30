//! As contas da medição, sem saber de janela nem de placa de vídeo.

use std::{collections::VecDeque, time::Instant};

/// O caminho de um toque, do pedido ao Windows até a imagem na tela.
#[derive(Clone, Copy)]
pub struct Toque {
    pub pediu: Instant,
    pub recebeu: Instant,
    /// O começo do quadro que mostra o giro.
    pub comecou: Instant,
    pub enviou: Instant,
    /// Vazio enquanto a tela não diz a hora, e às vezes ela nunca diz.
    pub chegou: Option<Instant>,
}

impl Toque {
    /// Em milissegundos: até o jogo receber, até o quadro começar e até ele ser enviado.
    pub fn medir_trechos(&self) -> [f64; 3] {
        [
            em_milissegundos(self.pediu, self.recebeu),
            em_milissegundos(self.recebeu, self.comecou),
            em_milissegundos(self.comecou, self.enviou),
        ]
    }

    /// Em milissegundos, do envio até a tela.
    pub fn medir_ate_a_tela(&self) -> Option<f64> {
        Some(em_milissegundos(self.enviou, self.chegou?))
    }

    /// O que o jogo cronometra sozinho, sem depender da tela.
    pub fn medir_ate_enviar(&self) -> f64 {
        em_milissegundos(self.pediu, self.enviou)
    }

    pub fn medir_total(&self) -> Option<f64> {
        Some(em_milissegundos(self.pediu, self.chegou?))
    }
}

/// Em milissegundos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resumo {
    pub mediana: f64,
    pub p99: f64,
    pub p999: f64,
    pub maior: f64,
}

/// Devolve `None` quando não há nenhum valor.
pub fn resumir(mut valores: Vec<f64>) -> Option<Resumo> {
    valores.sort_by(f64::total_cmp);
    let maior = *valores.last()?;
    let achar = |parte: f64| valores[((valores.len() - 1) as f64 * parte).round() as usize];
    Some(Resumo {
        mediana: achar(0.5),
        p99: achar(0.99),
        p999: achar(0.999),
        maior,
    })
}

pub fn medir_intervalos(horas: &[Instant]) -> Vec<f64> {
    horas
        .windows(2)
        .map(|par| em_milissegundos(par[0], par[1]))
        .collect()
}

/// Uma placa que erra a hora de muitos quadros também erra a dos que parecem certos. Nesse
/// caso, só vale o que o jogo cronometrou sozinho.
pub fn a_hora_da_tela_vale(chegadas: usize, impossiveis: usize) -> bool {
    chegadas > 0 && impossiveis * 10 <= chegadas
}

/// Um quadro que foi para a tela.
pub struct Envio {
    pub quadro: u64,
    pub enviou: Instant,
    /// Vazio fora da coleta.
    pub rodada: Option<usize>,
}

/// Quando cada quadro foi enviado, para conferir a hora em que ele apareceu.
#[derive(Default)]
pub struct Envios(VecDeque<Envio>);

impl Envios {
    pub fn guardar(&mut self, envio: Envio) {
        self.0.push_back(envio);
    }

    /// Devolve a rodada do quadro e a hora dele, vazia quando ela não pode estar certa. A
    /// rodada vem do envio, porque uma hora errada também apontaria para a rodada errada.
    ///
    /// Às vezes a placa repete, em um quadro novo, a hora do último que apareceu. Nenhum
    /// quadro aparece antes de ser enviado, e é assim que a repetição é descoberta. Os
    /// quadros precisam vir em ordem.
    pub fn conferir(
        &mut self,
        quadro: u64,
        quando: Option<Instant>,
    ) -> (Option<usize>, Option<Instant>) {
        while let Some(envio) = self.0.pop_front_if(|envio| envio.quadro <= quadro) {
            if envio.quadro == quadro {
                return (envio.rodada, quando.filter(|hora| *hora >= envio.enviou));
            }
        }
        // Um quadro que ninguém enviou conta como erro da rodada em que a leitura está.
        (self.0.front().and_then(|envio| envio.rodada), None)
    }
}

/// Quantos quadros demoraram mais do que uma imagem fica na tela.
pub fn contar_acima(quadros: &[f64], atualizacao: f64) -> usize {
    quadros
        .iter()
        .filter(|quadro| **quadro > atualizacao)
        .count()
}

/// Quantas atualizações da tela repetiram a imagem anterior.
pub fn contar_repetidas(intervalos: &[f64], atualizacao: f64) -> u64 {
    intervalos
        .iter()
        .map(|intervalo| ((intervalo / atualizacao).round() as u64).saturating_sub(1))
        .sum()
}

/// Quantas trocas de imagem caíram fora do compasso da tela. Se forem muitas, a placa não
/// está dizendo a hora da tela, e a medição não vale.
pub fn contar_fora_do_compasso(intervalos: &[f64], atualizacao: f64) -> usize {
    intervalos
        .iter()
        .filter(|intervalo| {
            let vezes = *intervalo / atualizacao;
            vezes < 0.5 || (vezes - vezes.round()).abs() > 0.1
        })
        .count()
}

fn em_milissegundos(de: Instant, ate: Instant) -> f64 {
    ate.saturating_duration_since(de).as_secs_f64() * 1e3
}

#[cfg(test)]
mod testes {
    use std::time::Duration;

    use super::*;

    fn horas(milissegundos: &[f64]) -> Vec<Instant> {
        let comeco = Instant::now();
        milissegundos
            .iter()
            .map(|ms| comeco + Duration::from_secs_f64(ms / 1e3))
            .collect()
    }

    #[test]
    fn os_trechos_somam_o_caminho_inteiro() {
        let [pediu, recebeu, comecou, enviou, chegou] =
            horas(&[0.0, 0.5, 0.75, 1.0, 5.0])[..].try_into().unwrap();
        let toque = Toque {
            pediu,
            recebeu,
            comecou,
            enviou,
            chegou: Some(chegou),
        };
        let ate_enviar: f64 = toque.medir_trechos().iter().sum();
        assert!((ate_enviar - toque.medir_ate_enviar()).abs() < 1e-6);
        let soma = ate_enviar + toque.medir_ate_a_tela().unwrap();
        assert!((soma - toque.medir_total().unwrap()).abs() < 1e-6);
        assert!((soma - 5.0).abs() < 1e-3);
    }

    #[test]
    fn um_quadro_lento_em_mil_aparece_no_maior_e_nao_na_mediana() {
        let mut valores = vec![1.0; 999];
        valores.push(50.0);
        let resumo = resumir(valores).unwrap();
        assert_eq!((resumo.mediana, resumo.p99, resumo.maior), (1.0, 1.0, 50.0));
        assert_eq!(resumir(Vec::new()), None);
    }

    #[test]
    fn uma_imagem_que_fica_na_tela_conta_como_repetida() {
        // Entre 4,2 e 12,6 cabia mais uma imagem.
        let trocas = medir_intervalos(&horas(&[0.0, 4.2, 12.6]));
        assert_eq!(contar_repetidas(&trocas, 4.2), 1);
        assert_eq!(contar_fora_do_compasso(&trocas, 4.2), 0);
    }

    #[test]
    fn a_tela_que_erra_muito_nao_vale_nem_quando_parece_certa() {
        // Os números de duas rodadas de verdade, em cada jeito de a placa mostrar a janela.
        assert!(a_hora_da_tela_vale(979, 20));
        assert!(!a_hora_da_tela_vale(85, 154));
        assert!(!a_hora_da_tela_vale(0, 0));
    }

    #[test]
    fn nenhum_quadro_aparece_antes_de_ser_enviado() {
        let horas = horas(&[0.0, 1.0, 5.0, 6.0]);
        let mut envios = Envios::default();
        for (quadro, enviou) in [(1, 0), (2, 1), (3, 3)] {
            envios.guardar(Envio {
                quadro,
                enviou: horas[enviou],
                rodada: Some(0),
            });
        }
        // O quadro 1 foi trocado antes de aparecer, e o 3 repetiu a hora do 2.
        let certa = Some(horas[2]);
        assert_eq!(envios.conferir(2, certa), (Some(0), certa));
        assert_eq!(envios.conferir(3, certa), (Some(0), None));
    }

    /// Já aconteceu: as horas erradas caíam no aquecimento, ninguém as contava, e uma rodada
    /// com 20 erros em 21 passava por boa.
    #[test]
    fn a_hora_errada_conta_na_rodada_em_que_o_quadro_foi_enviado() {
        let horas = horas(&[0.0, 1000.0, 1100.0]);
        let mut envios = Envios::default();
        for quadro in 1..=21 {
            envios.guardar(Envio {
                quadro,
                enviou: horas[1],
                rodada: Some(3),
            });
        }
        let respostas: Vec<_> = (1..=21)
            .map(|quadro| envios.conferir(quadro, Some(horas[if quadro < 21 { 0 } else { 2 }])))
            .collect();
        assert!(respostas.iter().all(|(rodada, _)| *rodada == Some(3)));
        let certas = respostas.iter().filter(|(_, hora)| hora.is_some()).count();
        assert_eq!(certas, 1);
        assert!(!a_hora_da_tela_vale(certas, respostas.len() - certas));
    }

    #[test]
    fn uma_resposta_sem_hora_ou_de_um_quadro_desconhecido_e_erro() {
        let agora = Instant::now();
        let mut envios = Envios::default();
        for quadro in [2, 4] {
            envios.guardar(Envio {
                quadro,
                enviou: agora,
                rodada: Some(1),
            });
        }
        assert_eq!(envios.conferir(2, None), (Some(1), None));
        assert_eq!(envios.conferir(3, Some(agora)), (Some(1), None));
        assert_eq!(envios.conferir(4, Some(agora)), (Some(1), Some(agora)));
    }

    #[test]
    fn so_conta_o_quadro_que_passou_do_tempo_da_tela() {
        assert_eq!(contar_acima(&[0.2, 4.1, 4.2, 9.6], 4.167), 2);
    }

    /// Já aconteceu: a placa avisava quando terminava o quadro, e não quando ele aparecia.
    #[test]
    fn uma_hora_que_nao_e_a_da_tela_sai_do_compasso() {
        let trocas = [4.17, 2.677, 3.046, 0.01, 8.33];
        assert_eq!(contar_fora_do_compasso(&trocas, 4.167), 3);
    }
}
