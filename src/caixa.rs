//! Uma caixa virada para qualquer lado, e quando ela encosta em outra.

use glam::DVec3;

/// Os `meios` vão do centro até três faces vizinhas, e um é perpendicular ao outro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa {
    pub centro: DVec3,
    pub meios: [DVec3; 3],
}

impl Caixa {
    /// Uma caixa reta, sem giro. O `meio` é a metade do tamanho dela.
    pub fn reta(centro: DVec3, meio: DVec3) -> Self {
        Self {
            centro,
            meios: [DVec3::X * meio.x, DVec3::Y * meio.y, DVec3::Z * meio.z],
        }
    }

    pub fn mover(self, desvio: DVec3) -> Self {
        Self {
            centro: self.centro + desvio,
            ..self
        }
    }

    /// Aumenta cada lado nesta distância.
    pub fn engordar(self, quanto: f64) -> Self {
        Self {
            meios: self.meios.map(|meio| meio + meio.normalize() * quanto),
            ..self
        }
    }

    pub fn encosta_em(&self, outra: &Self) -> bool {
        self.andar_ate(DVec3::ZERO, outra).is_some()
    }

    /// Quanto esta caixa anda no rumo, sem girar, até encostar na outra. Devolve zero se as duas
    /// já se encostam e `None` se elas nunca se encontram.
    ///
    /// Duas caixas estão separadas quando, vistas de algum lado, sobra um vão entre elas. Basta
    /// olhar pelas faces das duas e pelos cruzamentos das arestas.
    pub fn andar_ate(&self, rumo: DVec3, outra: &Self) -> Option<f64> {
        let caminho = outra.centro - self.centro;
        let cruzados = self.meios.into_iter().flat_map(|meu| {
            outra
                .meios
                .map(|dela| meu.normalize().cross(dela.normalize()))
        });
        let (mut entra, mut sai) = (0.0_f64, f64::INFINITY);
        for lado in self.meios.into_iter().chain(outra.meios).chain(cruzados) {
            // Arestas paralelas não criam um lado novo.
            let Some(lado) = lado.try_normalize().filter(|_| lado.length() > 1e-6) else {
                continue;
            };
            let alcance = self.medir_alcance(lado) + outra.medir_alcance(lado);
            let (longe, ritmo) = (caminho.dot(lado), rumo.dot(lado));
            if ritmo.abs() < 1e-9 {
                if longe.abs() >= alcance {
                    return None;
                }
                continue;
            }
            let (uma, outra) = ((longe - alcance) / ritmo, (longe + alcance) / ritmo);
            entra = entra.max(uma.min(outra));
            sai = sai.min(uma.max(outra));
        }
        (entra < sai).then_some(entra)
    }

    /// Do centro até a ponta mais distante, visto de um lado de tamanho 1.
    pub fn medir_alcance(&self, lado: DVec3) -> f64 {
        self.meios.iter().map(|meio| meio.dot(lado).abs()).sum()
    }
}

#[cfg(test)]
mod testes {
    use glam::DQuat;

    use super::*;

    const CUBO: Caixa = Caixa {
        centro: DVec3::ZERO,
        meios: [DVec3::X, DVec3::Y, DVec3::Z],
    };

    #[test]
    fn a_caixa_anda_ate_a_face_da_outra() {
        let longe = CUBO.mover(DVec3::X * 5.0);
        assert_eq!(CUBO.andar_ate(DVec3::X, &longe), Some(3.0));
        assert_eq!(CUBO.andar_ate(DVec3::NEG_X, &longe), None);
        assert_eq!(CUBO.andar_ate(DVec3::Y, &longe), None);
        assert_eq!(CUBO.andar_ate(DVec3::X, &CUBO.mover(DVec3::X)), Some(0.0));
    }

    #[test]
    fn uma_quina_virada_encosta_antes_da_face() {
        let virada = Caixa {
            meios: CUBO
                .meios
                .map(|meio| DQuat::from_rotation_y(0.25 * std::f64::consts::PI) * meio),
            ..CUBO
        };
        let anda = virada
            .andar_ate(DVec3::X, &CUBO.mover(DVec3::X * 5.0))
            .unwrap();
        assert!((anda - (4.0 - 2.0_f64.sqrt())).abs() < 1e-9, "{anda}");
    }

    /// Compara com muitos pontos espalhados dentro de uma das caixas.
    #[test]
    fn quem_tem_um_ponto_dentro_da_outra_encosta_nela() {
        let mut encostaram = 0;
        for caso in 0..600 {
            let conta = |fator: f64| (f64::from(caso) * fator).fract() * 2.0 - 1.0;
            let giro = DQuat::from_euler(
                glam::EulerRot::XYZ,
                conta(0.618) * 3.0,
                conta(0.414) * 3.0,
                conta(0.732) * 3.0,
            );
            let outra = Caixa {
                centro: DVec3::new(conta(0.271), conta(0.577), conta(0.302)) * 2.5,
                meios: [DVec3::X * 0.3, DVec3::Y * 1.2, DVec3::Z * 0.7].map(|meio| giro * meio),
            };
            let tem_ponto = (0..11 * 11 * 11).any(|n| {
                let passo = |n: i32| f64::from(n % 11) / 5.0 - 1.0;
                let ponto = outra.centro
                    + outra.meios[0] * passo(n)
                    + outra.meios[1] * passo(n / 11)
                    + outra.meios[2] * passo(n / 121);
                ponto.abs().max_element() < 1.0
            });
            assert!(!tem_ponto || CUBO.encosta_em(&outra), "caso {caso}");
            // Com folga para o que cai entre os pontos, o contrário também vale.
            let menor = CUBO.engordar(-0.2);
            assert!(tem_ponto || !menor.encosta_em(&outra), "caso {caso}");
            encostaram += usize::from(tem_ponto);
        }
        assert!((100..500).contains(&encostaram), "{encostaram}");
    }
}
