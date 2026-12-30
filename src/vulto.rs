//! O corpo que faz sombra: seis caixas que andam junto com o jogador. A câmera ainda não vê
//! nenhuma delas.

use glam::{DMat3, DVec3};

/// Uma caixa em qualquer posição. Os três meios lados vão do centro até o meio de uma face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa {
    pub centro: DVec3,
    pub meios: [DVec3; 3],
}

pub const CAIXAS: usize = 6;
pub type Vulto = [Caixa; CAIXAS];

/// Como o corpo está em um quadro. Os ângulos são em radianos.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub pes: DVec3,
    pub altura_dos_olhos: f64,
    pub direcao: f64,
    pub inclinacao: f64,
    /// Quanto a perna da direita está para a frente. A outra faz o contrário.
    pub balanco: f64,
}

/// Do pescoço aos olhos e do quadril aos pés, em blocos.
const PESCOCO: f64 = 0.22;
const PERNA: f64 = 0.72;
const LARGURA_DO_TRONCO: f64 = 0.46;

pub fn montar(pose: &Pose) -> Vulto {
    // O norte é para onde a câmera olha sem girar.
    let corpo = DMat3::from_rotation_y(-pose.direcao);
    let pescoco = pose.altura_dos_olhos - PESCOCO;
    let montar = |giro: f64, apoio: DVec3, desce: f64, [x, y, z]: [f64; 3]| {
        let eixos = corpo * DMat3::from_rotation_x(giro);
        Caixa {
            centro: pose.pes + corpo * apoio - eixos * DVec3::Y * desce,
            meios: [
                eixos * DVec3::X * x / 2.0,
                eixos * DVec3::Y * y / 2.0,
                eixos * DVec3::Z * z / 2.0,
            ],
        }
    };
    let tronco = pescoco - PERNA;
    let membro = |lado: f64, para_fora: f64, altura: f64, giro: f64, tamanho: [f64; 3]| {
        let apoio = DVec3::new(lado * para_fora, altura, 0.0);
        montar(giro, apoio, tamanho[1] / 2.0, tamanho)
    };
    let braco = [0.18, 0.66, 0.2];
    let perna = [0.21, PERNA, 0.22];
    let ombro = LARGURA_DO_TRONCO / 2.0 + braco[0] / 2.0;
    [
        montar(pose.inclinacao, DVec3::Y * pescoco, -0.22, [0.44; 3]),
        montar(
            0.0,
            DVec3::Y * pescoco,
            tronco / 2.0,
            [LARGURA_DO_TRONCO, tronco, 0.24],
        ),
        membro(1.0, ombro, pescoco, -pose.balanco, braco),
        membro(-1.0, ombro, pescoco, pose.balanco, braco),
        membro(1.0, perna[0] / 2.0, PERNA, pose.balanco, perna),
        membro(-1.0, perna[0] / 2.0, PERNA, -pose.balanco, perna),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em_pe() -> Pose {
        Pose {
            pes: DVec3::new(3.0, 5.0, -2.0),
            altura_dos_olhos: 1.62,
            direcao: 0.7,
            inclinacao: 0.0,
            balanco: 0.0,
        }
    }

    fn alcance(caixa: &Caixa, eixo: DVec3) -> (f64, f64) {
        let meio = caixa.centro.dot(eixo);
        let sobra: f64 = caixa.meios.iter().map(|lado| lado.dot(eixo).abs()).sum();
        (meio - sobra, meio + sobra)
    }

    #[test]
    fn em_pe_o_corpo_vai_dos_pes_ate_o_alto_da_cabeca() {
        let pose = em_pe();
        let alturas = montar(&pose).map(|caixa| alcance(&caixa, DVec3::Y));
        let embaixo = alturas.iter().fold(f64::MAX, |menor, a| menor.min(a.0));
        let em_cima = alturas.iter().fold(f64::MIN, |maior, a| maior.max(a.1));
        assert!((embaixo - pose.pes.y).abs() < 1e-9);
        assert!((em_cima - pose.pes.y - 1.84).abs() < 1e-9, "{em_cima}");
    }

    #[test]
    fn os_olhos_ficam_dentro_da_cabeca() {
        for inclinacao in [-1.5, 0.0, 1.5] {
            let pose = Pose {
                inclinacao,
                ..em_pe()
            };
            let cabeca = montar(&pose)[0];
            let olhos = pose.pes + DVec3::Y * pose.altura_dos_olhos - cabeca.centro;
            assert!(olhos.length() < 0.5, "{inclinacao}: {olhos}");
        }
    }

    #[test]
    fn a_perna_e_o_braco_do_mesmo_lado_vao_para_lados_contrarios() {
        let frente = DMat3::from_rotation_y(-0.7) * DVec3::NEG_Z;
        let pose = Pose {
            balanco: 0.5,
            ..em_pe()
        };
        let quanto = montar(&pose).map(|caixa| (caixa.centro - pose.pes).dot(frente));
        assert!(quanto[2] * quanto[4] < 0.0 && quanto[4] * quanto[5] < 0.0);
        assert!(quanto[4] > 0.1, "{quanto:?}");
    }
}
