//! O corpo como a placa de vídeo o recebe: as caixas dele e a sombra de cada uma, vista do sol. Uma caixa projetada em um papel tem sempre três pares de lados
//! paralelos, e o shader só precisa saber onde cada par fica.

use glam::{DVec2, DVec3};

use super::sombras::achar_eixos;
use crate::{
    caixa::Caixa,
    vulto::{CAIXAS, Vulto},
};

/// Até onde o corpo inteiro e a borda macia da sombra dele cabem em volta do meio, em blocos.
const ALCANCE_DO_CORPO: f32 = 1.7;

/// A ordem é a mesma de `Caixa`, em `sol.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CaixaNoPapel {
    centro: [f32; 4],
    lados: [[f32; 4]; 3],
}

/// A ordem é a mesma de `CaixaNoMundo`, em `sol.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CaixaNoMundo {
    centro: [f32; 4],
    meios: [[f32; 4]; 3],
    /// A da frente e a dos outros lados.
    cores: [[f32; 4]; 2],
}

/// Tudo o que os shaders sabem do corpo. A ordem é a mesma do fim de `Sol`, em `sol.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Silhueta {
    volta: [f32; 4],
    no_papel: [CaixaNoPapel; CAIXAS],
    no_mundo: [CaixaNoMundo; CAIXAS],
}

/// Um boneco de teste, só para ler o movimento, em valores lineares. O cabelo mostra para que
/// lado a cabeça olha.
const PELE: [f32; 4] = [0.52, 0.34, 0.23, 1.0];
const CABELO: [f32; 4] = [0.07, 0.04, 0.03, 1.0];
const CAMISA: [f32; 4] = [0.05, 0.16, 0.22, 1.0];
const CALCA: [f32; 4] = [0.13, 0.12, 0.13, 1.0];
const SAPATO: [f32; 4] = [0.30, 0.16, 0.07, 1.0];
/// Na ordem de `Vulto::caixas`.
const CORES: [[[f32; 4]; 2]; CAIXAS] = [
    [PELE, CABELO],
    [CAMISA; 2],
    [CAMISA; 2],
    [PELE; 2],
    [CALCA; 2],
    [CALCA; 2],
    [SAPATO; 2],
    [CAMISA; 2],
    [PELE; 2],
    [CALCA; 2],
    [CALCA; 2],
    [SAPATO; 2],
];

impl Silhueta {
    pub fn montar(vulto: &Vulto, olhos: DVec3, sol: DVec3) -> Self {
        let (lado, cima) = achar_eixos(sol);
        let meio = vulto.meio - olhos;
        let no_papel = vulto.caixas.map(|caixa| projetar(&caixa, olhos, sol));
        let mais_alta = no_papel
            .iter()
            .fold(f32::MIN, |maior, caixa| maior.max(caixa.centro[2]));
        let mut cores = CORES.iter();
        Self {
            volta: [
                meio.dot(lado) as f32,
                meio.dot(cima) as f32,
                mais_alta,
                ALCANCE_DO_CORPO,
            ],
            no_papel,
            no_mundo: vulto.caixas.map(|caixa| CaixaNoMundo {
                centro: (caixa.centro - olhos).as_vec3().extend(0.0).to_array(),
                // O quarto número poupa uma divisão em cada pixel do corpo.
                meios: caixa.meios.map(|meio| {
                    meio.as_vec3()
                        .extend(1.0 / meio.length_squared() as f32)
                        .to_array()
                }),
                cores: *cores.next().expect("há duas cores para cada caixa"),
            }),
        }
    }
}

fn projetar(caixa: &Caixa, olhos: DVec3, sol: DVec3) -> CaixaNoPapel {
    let (lado, cima) = achar_eixos(sol);
    let no_papel = |ponto: DVec3| DVec2::new(ponto.dot(lado), ponto.dot(cima));
    let centro = caixa.centro - olhos;
    let meios = caixa.meios.map(no_papel);
    // Um lado que aponta bem para o sol vira um ponto, e não tem para onde olhar. Nesse caso os
    // outros dois já dizem tudo.
    let para_onde = |meio: DVec2| meio.perp().try_normalize().filter(|_| meio.length() > 1e-4);
    let algum = meios.into_iter().find_map(para_onde).unwrap_or(DVec2::X);
    CaixaNoPapel {
        centro: no_papel(centro)
            .extend(centro.dot(sol))
            .as_vec3()
            .extend(0.0)
            .to_array(),
        lados: meios.map(|meio| {
            let normal = para_onde(meio).unwrap_or(algum);
            let distancia: f64 = meios.iter().map(|outro| outro.dot(normal).abs()).sum();
            normal.extend(distancia).as_vec3().extend(0.0).to_array()
        }),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::vulto::{self, Braco, Giro, Postura};

    fn esta_dentro(caixa: &CaixaNoPapel, ponto: DVec2) -> bool {
        let centro = DVec2::new(caixa.centro[0].into(), caixa.centro[1].into());
        caixa.lados.iter().all(|[x, y, distancia, _]| {
            let normal = DVec2::new((*x).into(), (*y).into());
            (ponto - centro).dot(normal).abs() <= f64::from(*distancia) + 1e-5
        })
    }

    #[test]
    fn a_sombra_do_corpo_cobre_todo_canto_dele_e_nada_longe() {
        for (grau, altura) in (0..360)
            .step_by(7)
            .flat_map(|g| [0.05, 0.4, 0.85].map(|a| (g, a)))
        {
            let (seno, cosseno) = f64::from(grau).to_radians().sin_cos();
            let sol = DVec3::new(seno, altura, cosseno).normalize();
            let olhos = DVec3::new(4.0, 1.62, -9.0);
            let (lado, cima) = achar_eixos(sol);
            let postura = Postura {
                cabeca: Giro {
                    para_a_frente: 1.2,
                    ..Giro::default()
                },
                bracos: [Braco {
                    para_fora: 1.6,
                    ..Braco::default()
                }; 2],
                ..vulto::ficar_em_pe()
            };
            let corpo = vulto::montar(olhos - DVec3::Y * 1.62, 1.1, &postura);
            let meio = corpo.meio - olhos;
            let meio = DVec2::new(meio.dot(lado), meio.dot(cima));
            for caixa in corpo.caixas {
                let papel = projetar(&caixa, olhos, sol);
                for canto in 0..8 {
                    let sinal = |eixo: usize| if canto >> eixo & 1 == 1 { 1.0 } else { -1.0 };
                    let ponto = caixa.centro - olhos
                        + (0..3).map(|e| caixa.meios[e] * sinal(e)).sum::<DVec3>();
                    let ponto = DVec2::new(ponto.dot(lado), ponto.dot(cima));
                    assert!(esta_dentro(&papel, ponto), "sol a {grau} graus");
                    assert!(ponto.distance(meio) < f64::from(ALCANCE_DO_CORPO) - 0.2);
                }
                assert!(!esta_dentro(&papel, DVec2::new(2.5, 0.0)));
            }
        }
    }
}
