//! De onde a câmera olha o jogador: dos olhos dele, de trás ou de frente.

use glam::DVec3;

use crate::{caixa::Caixa, mundo::Mundo};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Enquadramento {
    #[default]
    DosOlhos,
    DeTras,
    DeFrente,
}

impl Enquadramento {
    pub fn trocar(self) -> Self {
        match self {
            Self::DosOlhos => Self::DeTras,
            Self::DeTras => Self::DeFrente,
            Self::DeFrente => Self::DosOlhos,
        }
    }

    pub fn descrever(self) -> &'static str {
        match self {
            Self::DosOlhos => "dos olhos",
            Self::DeTras => "de trás",
            Self::DeFrente => "de frente",
        }
    }
}

/// Dos olhos até a câmera de fora, em blocos.
const DISTANCIA: f64 = 4.0;

/// Quanto sobra entre a câmera e qualquer bloco, além do espaço cego dela. Com a visão mais
/// aberta, os dois juntos ainda cabem entre os olhos e o teto, que fica a 0,18.
const FOLGA: f64 = 0.06;

/// Com que pressa a câmera volta para longe depois que a parede sai de trás dela.
const VOLTA: f64 = 9.0;

/// A que distância dos olhos a câmera de fora está, em blocos.
pub struct Recuo(f64);

impl Default for Recuo {
    fn default() -> Self {
        Self(DISTANCIA)
    }
}

impl Recuo {
    /// A parede empurra a câmera na hora, para ela nunca entrar no bloco. A volta é aos poucos:
    /// passar por um poste não pode dar dois trancos.
    pub fn avancar(&mut self, livre: f64, segundos: f64) {
        let resto = (-VOLTA * segundos).exp();
        self.0 = (DISTANCIA + (self.0 - DISTANCIA) * resto).min(livre);
    }

    /// Entre dois quadros, o mouse pode levar a câmera para outro lugar.
    pub fn medir(&self, livre: f64) -> f64 {
        self.0.min(livre)
    }
}

/// Até onde a câmera pode se afastar dos olhos antes de encostar em um bloco. O `cego` é o espaço
/// cego dela, medido a partir dela. O rumo precisa ter tamanho 1.
pub fn medir_espaco(mundo: &Mundo, olhos: DVec3, rumo: DVec3, cego: &Caixa) -> f64 {
    let cego = cego.mover(olhos);
    let fim = cego.centro + rumo * DISTANCIA;
    let alcance = DVec3::new(
        cego.medir_alcance(DVec3::X),
        cego.medir_alcance(DVec3::Y),
        cego.medir_alcance(DVec3::Z),
    ) + FOLGA;
    let blocos = mundo.achar_blocos(
        cego.centro.min(fim) - alcance,
        cego.centro.max(fim) + alcance,
    );
    blocos
        .into_iter()
        .filter_map(|bloco| {
            let bloco = Caixa::reta(bloco.as_dvec3() + 0.5, DVec3::splat(0.5 + FOLGA));
            cego.andar_ate(rumo, &bloco)
        })
        .fold(DISTANCIA, f64::min)
}

#[cfg(test)]
mod testes {
    use glam::{IVec3, Vec3};

    use super::*;
    use crate::{camera::Camera, mundo::Bloco, terreno};

    const OLHOS: DVec3 = DVec3::new(0.5, 1.62, 0.5);
    /// Quase sem tamanho, para as contas de um ponto.
    const PONTO: Caixa = Caixa {
        centro: DVec3::ZERO,
        meios: [
            DVec3::new(1e-9, 0.0, 0.0),
            DVec3::new(0.0, 1e-9, 0.0),
            DVec3::new(0.0, 0.0, 1e-9),
        ],
    };

    #[test]
    fn em_campo_aberto_a_camera_fica_na_distancia_inteira() {
        let mundo = Mundo::plano();
        assert_eq!(medir_espaco(&mundo, OLHOS, DVec3::Z, &PONTO), DISTANCIA);
    }

    #[test]
    fn a_camera_para_antes_da_parede_e_do_chao() {
        let mut mundo = Mundo::plano();
        let (menor, maior) = (IVec3::new(-3, 0, 2), IVec3::new(4, 4, 3));
        mundo.encher(menor, maior, Some(Bloco::Pedra));
        let espaco = medir_espaco(&mundo, OLHOS, DVec3::Z, &PONTO);
        assert!((espaco - (1.5 - FOLGA)).abs() < 1e-6, "{espaco}");
        let espaco = medir_espaco(&mundo, OLHOS, DVec3::NEG_Y, &PONTO);
        assert!((espaco - (1.62 - FOLGA)).abs() < 1e-6, "{espaco}");
    }

    #[test]
    fn no_terreno_a_camera_nunca_entra_em_um_bloco() {
        let mundo = terreno::montar();
        // Os lugares onde o corpo cabe em pé, um a cada poucos blocos.
        for lugar in 0..3000 {
            let (x, z) = (lugar % 60, lugar / 60);
            let olhos = DVec3::new(f64::from(x) * 1.3 - 40.2, 1.62, f64::from(z) * 1.3 - 45.2);
            let folga = DVec3::new(0.3, 0.0, 0.3);
            let (pes, teto) = (olhos - DVec3::Y * 1.61, olhos + DVec3::Y * 0.17);
            if !mundo.achar_blocos(pes - folga, teto + folga).is_empty() {
                continue;
            }
            for volta in 0..24 {
                let mut camera = Camera::default();
                camera.girar(
                    (f64::from(volta) * 0.7, f64::from(volta % 9) * 0.35 - 1.4),
                    GRAUS,
                );
                // Do campo de visão mais fechado ao mais aberto, que é o de 110° correndo.
                let campo = [0.52, 1.22, 2.15][volta as usize % 3];
                let proporcao = [16.0 / 9.0, 32.0 / 9.0][volta as usize % 2];
                let cego = camera.medir_espaco_cego(campo, proporcao);
                let rumo = -camera.medir_frente();
                let lugar = olhos + rumo * medir_espaco(&mundo, olhos, rumo, &cego);
                for ponto in achar_borda(&camera, campo, proporcao) {
                    let ponto = lugar + ponto;
                    assert!(
                        !mundo.tem_bloco(ponto.floor().as_ivec3()),
                        "de {olhos} para {rumo}, a imagem corta o bloco em {ponto}"
                    );
                }
            }
        }
    }

    /// Faz o mouse contar em radianos.
    const GRAUS: f64 = 180.0 / std::f64::consts::PI;

    /// Uma grade de pontos no lugar mais perto que aparece na imagem, tirada da conta que
    /// desenha o jogo.
    fn achar_borda(camera: &Camera, campo: f32, proporcao: f32) -> Vec<DVec3> {
        let volta = camera.calcular_visao(campo, proporcao).inverse();
        let lado = |n: i32| (n % 5 - 2) as f32 / 2.0;
        (0..25)
            .map(|n| {
                volta
                    .project_point3(Vec3::new(lado(n), lado(n / 5), 1.0))
                    .as_dvec3()
            })
            .collect()
    }

    #[test]
    fn a_parede_empurra_na_hora_e_a_volta_e_aos_poucos() {
        let mut recuo = Recuo::default();
        recuo.avancar(1.0, 0.004);
        assert_eq!(recuo.medir(DISTANCIA), 1.0);
        recuo.avancar(DISTANCIA, 0.004);
        assert!(recuo.medir(DISTANCIA) < 1.2);
        recuo.avancar(DISTANCIA, 2.0);
        assert!((recuo.medir(DISTANCIA) - DISTANCIA).abs() < 1e-6);
        assert_eq!(recuo.medir(0.5), 0.5);
    }
}
