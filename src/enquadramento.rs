//! De onde a câmera olha o jogador: dos olhos dele, de trás ou de frente.

use glam::DVec3;

use crate::mundo::Mundo;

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

/// Quanto a câmera fica longe de qualquer bloco. Mais perto, o canto da tela mostraria o lado de
/// dentro dele. Precisa ser menor que a folga entre os olhos e o teto, que é de 0,18.
const FOLGA: f64 = 0.17;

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

/// Até onde a câmera pode se afastar dos olhos antes de encostar em um bloco. O rumo precisa
/// ter tamanho 1.
pub fn medir_espaco(mundo: &Mundo, olhos: DVec3, rumo: DVec3) -> f64 {
    let fim = olhos + rumo * DISTANCIA;
    let blocos = mundo.achar_blocos(olhos.min(fim) - FOLGA, olhos.max(fim) + FOLGA);
    blocos
        .into_iter()
        .filter_map(|bloco| {
            let menor = bloco.as_dvec3() - FOLGA;
            bater(olhos, rumo, menor, menor + 1.0 + 2.0 * FOLGA)
        })
        .fold(DISTANCIA, f64::min)
}

/// A que distância uma linha entra em uma caixa. Devolve `None` quando ela passa ao lado ou a
/// caixa fica para trás.
fn bater(inicio: DVec3, rumo: DVec3, menor: DVec3, maior: DVec3) -> Option<f64> {
    let (mut entra, mut sai) = (0.0_f64, f64::INFINITY);
    for eixo in 0..3 {
        if rumo[eixo].abs() < 1e-9 {
            if inicio[eixo] <= menor[eixo] || inicio[eixo] >= maior[eixo] {
                return None;
            }
            continue;
        }
        let uma = (menor[eixo] - inicio[eixo]) / rumo[eixo];
        let outra = (maior[eixo] - inicio[eixo]) / rumo[eixo];
        entra = entra.max(uma.min(outra));
        sai = sai.min(uma.max(outra));
    }
    (entra < sai).then_some(entra)
}

#[cfg(test)]
mod testes {
    use glam::IVec3;

    use super::*;
    use crate::{mundo::Bloco, terreno};

    const OLHOS: DVec3 = DVec3::new(0.5, 1.62, 0.5);

    #[test]
    fn em_campo_aberto_a_camera_fica_na_distancia_inteira() {
        let mundo = Mundo::plano();
        assert_eq!(medir_espaco(&mundo, OLHOS, DVec3::Z), DISTANCIA);
    }

    #[test]
    fn a_camera_para_antes_da_parede_e_do_chao() {
        let mut mundo = Mundo::plano();
        let (menor, maior) = (IVec3::new(-3, 0, 2), IVec3::new(4, 4, 3));
        mundo.encher(menor, maior, Some(Bloco::Pedra));
        let espaco = medir_espaco(&mundo, OLHOS, DVec3::Z);
        assert!((espaco - (1.5 - FOLGA)).abs() < 1e-9, "{espaco}");
        let espaco = medir_espaco(&mundo, OLHOS, DVec3::NEG_Y);
        assert!((espaco - (1.62 - FOLGA)).abs() < 1e-9, "{espaco}");
    }

    #[test]
    fn no_terreno_a_camera_nunca_entra_em_um_bloco() {
        let mundo = terreno::montar();
        // Os lugares onde dá para ficar em pé, um a cada poucos blocos.
        for lugar in 0..3000 {
            let (x, z) = (lugar % 60, lugar / 60);
            let olhos = DVec3::new(f64::from(x) * 1.3 - 40.2, 1.62, f64::from(z) * 1.3 - 45.2);
            let bloco = olhos.floor().as_ivec3();
            if mundo.tem_bloco(bloco) || mundo.tem_bloco(bloco - IVec3::Y) {
                continue;
            }
            for volta in 0..24 {
                let (seno, cosseno) = (f64::from(volta) * 0.7).sin_cos();
                let altura = f64::from(volta % 5) * 0.4 - 0.8;
                let rumo = DVec3::new(seno, altura, cosseno).normalize();
                let camera = olhos + rumo * medir_espaco(&mundo, olhos, rumo);
                assert!(
                    !mundo.tem_bloco(camera.floor().as_ivec3()),
                    "de {olhos} para {rumo}"
                );
            }
        }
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
