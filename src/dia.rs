//! A hora do dia, e a direção e a cor da luz em cada uma.

use std::time::Duration;

use glam::{DVec3, Vec3};

/// Um dia inteiro passa neste tempo. É rápido de propósito, para dar para ver a sombra andar.
const DURACAO: f64 = 240.0;

const MINUTOS_DO_DIA: u32 = 24 * 60;

/// Quantas vezes por segundo uma sombra nova começa a aparecer no lugar da mais velha. É o ritmo
/// dos minutos com o sol andando, e com ele parado as folhas continuam se mexendo.
pub const TROCAS: f64 = MINUTOS_DO_DIA as f64 / DURACAO;

/// O sol passa um pouco ao sul, e não bem em cima da cabeça, para o meio-dia ter sombra.
const INCLINACAO: f64 = 31.0;

/// As horas em que a tecla para, e o nome de cada uma.
pub const MOMENTOS: [(f64, &str); 5] = [
    (6.6, "amanhecer"),
    (9.0, "manhã"),
    (12.0, "meio-dia"),
    (17.2, "entardecer"),
    (0.0, "noite"),
];

/// Abaixo desta altura, o sol e a lua se apagam aos poucos. A troca de um pelo outro
/// acontece com os dois apagados, e ninguém vê a sombra pular.
const ALTURA_CHEIA: f32 = 0.12;

/// As cores de uma altura do sol, em luz linear.
#[derive(Clone, Copy, Debug)]
struct Cores {
    /// O seno do ângulo do sol com o horizonte.
    altura: f32,
    sol: Vec3,
    sombra_em_cima: Vec3,
    sombra_embaixo: Vec3,
    horizonte: Vec3,
    zenite: Vec3,
    /// Quanto cada bloco de ar iluminado brilha, para quem olha na direção do sol.
    ar: f32,
}

const CORES: [Cores; 5] = [
    Cores {
        altura: -0.22,
        sol: Vec3::new(0.075, 0.11, 0.19),
        sombra_em_cima: Vec3::new(0.050, 0.070, 0.125),
        sombra_embaixo: Vec3::new(0.026, 0.032, 0.055),
        horizonte: Vec3::new(0.022, 0.040, 0.090),
        zenite: Vec3::new(0.004, 0.009, 0.032),
        ar: 0.0006,
    },
    Cores {
        altura: 0.0,
        sol: Vec3::new(1.10, 0.46, 0.17),
        sombra_em_cima: Vec3::new(0.21, 0.22, 0.33),
        sombra_embaixo: Vec3::new(0.12, 0.11, 0.13),
        horizonte: Vec3::new(0.74, 0.40, 0.27),
        zenite: Vec3::new(0.09, 0.15, 0.35),
        ar: 0.005,
    },
    Cores {
        altura: 0.25,
        sol: Vec3::new(1.45, 0.92, 0.48),
        sombra_em_cima: Vec3::new(0.30, 0.34, 0.46),
        sombra_embaixo: Vec3::new(0.19, 0.17, 0.16),
        horizonte: Vec3::new(0.66, 0.63, 0.62),
        zenite: Vec3::new(0.11, 0.25, 0.54),
        ar: 0.0028,
    },
    Cores {
        altura: 0.606,
        sol: Vec3::new(1.30, 1.06, 0.74),
        sombra_em_cima: Vec3::new(0.33, 0.40, 0.52),
        sombra_embaixo: Vec3::new(0.21, 0.20, 0.18),
        horizonte: Vec3::new(0.56, 0.68, 0.78),
        zenite: Vec3::new(0.10, 0.27, 0.60),
        ar: 0.0006,
    },
    Cores {
        altura: 0.857,
        sol: Vec3::new(1.04, 0.94, 0.78),
        sombra_em_cima: Vec3::new(0.36, 0.42, 0.51),
        sombra_embaixo: Vec3::new(0.23, 0.22, 0.20),
        horizonte: Vec3::new(0.55, 0.70, 0.83),
        zenite: Vec3::new(0.09, 0.28, 0.64),
        ar: 0.0003,
    },
];

/// A sombra parada em um minuto do dia, contado desde a meia-noite.
#[derive(Clone, Copy, Debug)]
pub struct SombraDoMinuto {
    pub minuto: u32,
    pub direcao: DVec3,
    /// Quanto dela aparece agora, de 0 a 1.
    pub peso: f32,
    /// Em que ponto do vento as folhas dela estão. Conta em trocas.
    pub vento: u32,
}

/// O que ilumina o mundo em um instante. À noite, o sol daqui é a lua.
#[derive(Clone, Copy, Debug)]
pub struct Iluminacao {
    pub direcao: DVec3,
    /// Quanto o sol ou a lua está aceso, de 0 a 1. Já faz parte da cor em `sol`.
    pub forca: f32,
    pub sol: Vec3,
    pub sombra_em_cima: Vec3,
    pub sombra_embaixo: Vec3,
    pub horizonte: Vec3,
    pub zenite: Vec3,
    /// Quanto cada bloco de ar iluminado brilha, para quem olha na direção do sol.
    pub ar: f32,
    /// Há quantos segundos o vento sopra.
    pub vento: f64,
    /// A de um minuto par e a de um ímpar, que se misturam. Uma sombra que girasse a cada
    /// quadro tremeria, porque a borda dela é feita de pixels.
    pub sombras: [SombraDoMinuto; 2],
}

/// Começa parado, às nove da manhã.
pub struct Dia {
    hora: f64,
    anda: bool,
    vento: f64,
    sombras: [SombraDoMinuto; 2],
}

impl Default for Dia {
    fn default() -> Self {
        Self::em(9.0)
    }
}

impl Dia {
    /// Parado em uma hora, de 0 a 24.
    pub fn em(hora: f64) -> Self {
        // Como se o vento soprasse desde a meia-noite, com o sol andando.
        let vento = hora * 60.0 / TROCAS;
        Self {
            hora,
            anda: false,
            vento,
            sombras: achar_sombras(hora),
        }
    }

    pub fn esta_andando(&self) -> bool {
        self.anda
    }

    pub fn avancar(&mut self, tempo: Duration) {
        let segundos = tempo.as_secs_f64();
        self.vento += segundos;
        if self.anda {
            self.hora = (self.hora + segundos * 24.0 / DURACAO).rem_euclid(24.0);
        }
        self.trocar_as_sombras(segundos * TROCAS);
    }

    /// Uma sombra só muda de desenho quando ninguém a vê. Por isso nada pula quando o sol
    /// começa a andar ou para.
    fn trocar_as_sombras(&mut self, trocas: f64) {
        // Depois de uma pausa longa, bastam as duas últimas.
        let mut falta = if trocas > 2.0 {
            2.0 + trocas.fract()
        } else {
            trocas
        } as f32;
        while falta > 0.0 {
            let chega = usize::from(self.sombras[1].vento > self.sombras[0].vento);
            if self.sombras[chega].peso == 0.0 {
                // Ela foi montada antes, e o sol pode ter parado ou voltado a andar.
                let vento = self.sombras[chega].vento;
                self.sombras[chega] = montar_sombra(self.achar_proximo_minuto(), 0.0, vento);
            }
            let anda = falta.min(1.0 - self.sombras[chega].peso);
            self.sombras[chega].peso += anda;
            falta -= anda;
            if self.sombras[chega].peso >= 1.0 - 1e-6 {
                let (veio, sai) = (self.sombras[chega].vento, 1 - chega);
                self.sombras[chega].peso = 1.0;
                self.sombras[sai] = montar_sombra(self.achar_proximo_minuto(), 0.0, veio + 1);
            } else {
                self.sombras[1 - chega].peso = 1.0 - self.sombras[chega].peso;
            }
        }
    }

    fn achar_proximo_minuto(&self) -> f64 {
        let agora = (self.hora * 60.0).round();
        if self.anda { agora + 1.0 } else { agora }
    }

    pub fn andar_ou_parar(&mut self) {
        self.anda = !self.anda;
    }

    /// Vai para o momento seguinte e fica nele.
    pub fn pular(&mut self) {
        self.anda = false;
        let depois = |hora: f64| (hora - self.hora - 0.01).rem_euclid(24.0);
        let perto = MOMENTOS
            .iter()
            .min_by(|(a, _), (b, _)| depois(*a).total_cmp(&depois(*b)));
        if let Some((hora, _)) = perto {
            self.hora = *hora;
            self.sombras = achar_sombras(*hora);
        }
    }

    pub fn descrever(&self) -> String {
        let minutos = (self.hora * 60.0) as u32;
        let relogio = format!("{:02}:{:02}", minutos / 60, minutos % 60);
        if self.anda {
            return relogio;
        }
        MOMENTOS
            .iter()
            .find(|(hora, _)| *hora == self.hora)
            .map_or(relogio, |(_, nome)| (*nome).to_owned())
    }

    pub fn iluminar(&self) -> Iluminacao {
        let sol = achar_sol(self.hora);
        let altura = sol.y as f32;
        let cores = misturar(altura);
        let subiu = (altura.abs() / ALTURA_CHEIA).min(1.0);
        let forca = subiu * subiu * (3.0 - 2.0 * subiu);
        let da_noite = CORES[0].sol;
        Iluminacao {
            direcao: escolher_o_de_cima(sol),
            forca,
            sol: if altura >= 0.0 { cores.sol } else { da_noite } * forca,
            sombra_em_cima: cores.sombra_em_cima,
            sombra_embaixo: cores.sombra_embaixo,
            horizonte: cores.horizonte,
            zenite: cores.zenite,
            ar: cores.ar,
            vento: self.vento,
            sombras: self.sombras,
        }
    }
}

/// A direção do sol, que à noite fica abaixo do chão.
fn achar_sol(hora: f64) -> DVec3 {
    let volta = ((hora - 6.0) * 15.0).to_radians();
    let inclinacao = INCLINACAO.to_radians();
    DVec3::new(
        volta.cos(),
        volta.sin() * inclinacao.cos(),
        volta.sin() * inclinacao.sin(),
    )
}

/// A lua fica sempre do lado oposto ao do sol.
fn escolher_o_de_cima(sol: DVec3) -> DVec3 {
    if sol.y >= 0.0 { sol } else { -sol }
}

fn achar_sombras(hora: f64) -> [SombraDoMinuto; 2] {
    // Uma hora como 17,2 não dá um minuto exato na conta, e a sobra misturaria duas sombras
    // à toa com o sol parado.
    let minutos = (hora * 60.0 * 1e6).round() / 1e6;
    let antes = minutos.floor();
    let parte = (minutos - antes) as f32;
    let montar = |minuto: f64, peso| montar_sombra(minuto, peso, minuto as u32);
    let (agora, depois) = (montar(antes, 1.0 - parte), montar(antes + 1.0, parte));
    if agora.minuto.is_multiple_of(2) {
        [agora, depois]
    } else {
        [depois, agora]
    }
}

fn montar_sombra(minuto: f64, peso: f32, vento: u32) -> SombraDoMinuto {
    SombraDoMinuto {
        minuto: minuto as u32 % MINUTOS_DO_DIA,
        direcao: escolher_o_de_cima(achar_sol(minuto / 60.0)),
        peso,
        vento,
    }
}

/// As cores entre as duas alturas mais próximas da tabela.
fn misturar(altura: f32) -> Cores {
    let depois = CORES.partition_point(|cores| cores.altura < altura);
    let (Some(baixo), Some(alto)) = (
        depois.checked_sub(1).and_then(|antes| CORES.get(antes)),
        CORES.get(depois),
    ) else {
        return CORES[depois.min(CORES.len() - 1)];
    };
    let parte = (altura - baixo.altura) / (alto.altura - baixo.altura);
    Cores {
        altura,
        sol: baixo.sol.lerp(alto.sol, parte),
        sombra_em_cima: baixo.sombra_em_cima.lerp(alto.sombra_em_cima, parte),
        sombra_embaixo: baixo.sombra_embaixo.lerp(alto.sombra_embaixo, parte),
        horizonte: baixo.horizonte.lerp(alto.horizonte, parte),
        zenite: baixo.zenite.lerp(alto.zenite, parte),
        ar: baixo.ar + (alto.ar - baixo.ar) * parte,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_luz_vem_sempre_de_cima() {
        for minuto in 0..24 * 60 {
            let luz = Dia::em(f64::from(minuto) / 60.0).iluminar();
            assert!(luz.direcao.y >= 0.0 && luz.direcao.is_normalized());
        }
    }

    #[test]
    fn a_luz_nao_muda_de_repente_em_nenhuma_hora() {
        let mut antes = Dia::em(0.0).iluminar();
        for segundo in 1..=24 * 3600 {
            let agora = Dia::em(f64::from(segundo) / 3600.0 % 24.0).iluminar();
            for (era, ficou) in [
                (antes.sol, agora.sol),
                (antes.sombra_em_cima, agora.sombra_em_cima),
                (antes.horizonte, agora.horizonte),
                (antes.zenite, agora.zenite),
            ] {
                assert!(era.distance(ficou) < 0.002, "no segundo {segundo}");
            }
            for (era, ficou, limite) in [
                (antes.forca, agora.forca, 0.002),
                (antes.ar, agora.ar, 0.00002),
            ] {
                assert!((era - ficou).abs() < limite, "no segundo {segundo}");
            }
            antes = agora;
        }
    }

    #[test]
    fn a_sombra_passa_de_um_minuto_para_o_outro_sem_pular() {
        for segundo in 0..24 * 3600 {
            let sombras = Dia::em(f64::from(segundo) / 3600.0).iluminar().sombras;
            let agora = (segundo / 60) as usize;
            assert!((sombras[0].peso + sombras[1].peso - 1.0).abs() < 1e-6);
            assert_eq!(sombras[agora % 2].minuto as usize, agora);
            assert_eq!(sombras[(agora + 1) % 2].minuto as usize, (agora + 1) % 1440);
            // Quem sai e quem entra não aparecem na hora da troca.
            let esperado = f64::from(segundo % 60) / 60.0;
            assert!((f64::from(sombras[(agora + 1) % 2].peso) - esperado).abs() < 1e-5);
        }
    }

    #[test]
    fn com_o_dia_parado_em_um_momento_so_uma_sombra_aparece() {
        for (hora, nome) in MOMENTOS {
            let sombras = Dia::em(hora).iluminar().sombras;
            let quantas = sombras.iter().filter(|sombra| sombra.peso > 0.0).count();
            assert_eq!(quantas, 1, "{nome}");
        }
    }

    #[test]
    fn com_o_sol_parado_so_o_vento_muda_a_sombra() {
        for hora in [9.0, 17.2] {
            let mut dia = Dia::em(hora);
            let de_onde = dia.iluminar().sombras[0].minuto;
            for _ in 0..600 {
                dia.avancar(Duration::from_millis(4));
                for sombra in dia.iluminar().sombras {
                    assert!(sombra.peso == 0.0 || sombra.minuto == de_onde, "{sombra:?}");
                }
            }
        }
    }

    /// O que se vê de uma sombra só pode mudar aos poucos, e o desenho dela, só escondido.
    #[test]
    fn com_o_vento_nenhuma_sombra_muda_a_vista() {
        for quadro in [0.0004, 0.004, 0.1] {
            let mut dia = Dia::em(9.0);
            let mut antes = dia.iluminar().sombras;
            let mut trocas = 0;
            for passo in 0..4000 {
                if passo % 700 == 300 {
                    dia.andar_ou_parar();
                }
                dia.avancar(Duration::from_secs_f64(quadro));
                let agora = dia.iluminar().sombras;
                assert!((agora[0].peso + agora[1].peso - 1.0).abs() < 1e-5);
                let limite = (quadro * TROCAS) as f32 + 1e-5;
                for (era, ficou) in antes.iter().zip(&agora) {
                    if era.vento == ficou.vento {
                        assert!((era.peso - ficou.peso).abs() <= limite);
                    } else {
                        trocas += 1;
                        assert!(era.peso <= limite && ficou.peso <= limite);
                    }
                }
                // Quando o sol e a lua trocam de lugar, a luz vira para o outro lado no escuro.
                let sol = dia.iluminar().direcao;
                let desvio = |s: &SombraDoMinuto| {
                    let angulo = s.direcao.angle_between(sol);
                    angulo.min(std::f64::consts::PI - angulo)
                };
                let maior = agora.iter().map(desvio).fold(0.0, f64::max);
                assert!(maior.to_degrees() < 0.6, "{maior}");
                antes = agora;
            }
            let esperadas = quadro * 4000.0 * TROCAS;
            assert!((f64::from(trocas) - esperadas).abs() <= 2.0, "{trocas}");
        }
    }

    #[test]
    fn a_troca_do_sol_pela_lua_acontece_no_escuro() {
        for hora in [6.0, 18.0] {
            let luz = Dia::em(hora).iluminar();
            assert!(luz.sol.length() < 1e-3 && luz.forca < 1e-3);
        }
    }

    #[test]
    fn pular_passa_por_todos_os_momentos_e_volta() {
        let mut dia = Dia::default();
        let nomes: Vec<_> = (0..5)
            .map(|_| {
                dia.pular();
                dia.descrever()
            })
            .collect();
        assert_eq!(
            nomes,
            ["meio-dia", "entardecer", "noite", "amanhecer", "manhã"]
        );
    }

    #[test]
    fn o_dia_so_passa_depois_de_ligado_e_da_a_volta() {
        let mut dia = Dia::default();
        dia.avancar(Duration::from_secs(60));
        assert_eq!(dia.hora, 9.0);
        dia.andar_ou_parar();
        dia.avancar(Duration::from_secs_f64(DURACAO));
        assert!((dia.hora - 9.0).abs() < 1e-9);
        dia.avancar(Duration::from_secs(10));
        assert_eq!(dia.descrever(), "10:00");
    }
}
