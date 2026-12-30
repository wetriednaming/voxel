//! A sombra do corpo, vista do sol. Uma caixa projetada em um papel tem sempre três pares de lados
//! paralelos, e o shader só precisa saber onde cada par fica.

use glam::{DVec2, DVec3};

use super::sombras::achar_eixos;
use crate::vulto::Caixa;

/// Até onde o corpo inteiro cabe em volta dos olhos, em blocos.
pub const ALCANCE_DO_CORPO: f32 = 2.2;

/// A ordem é a mesma de `Caixa`, em `sol.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CaixaNoPapel {
    centro: [f32; 4],
    lados: [[f32; 4]; 3],
}

pub fn projetar(caixa: &Caixa, olhos: DVec3, sol: DVec3) -> CaixaNoPapel {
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
    use crate::vulto::{self, Pose};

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
            let corpo = vulto::montar(&Pose {
                pes: olhos - DVec3::Y * 1.62,
                altura_dos_olhos: 1.62,
                direcao: 1.1,
                inclinacao: -1.2,
                balanco: 0.8,
            });
            for caixa in corpo {
                let papel = projetar(&caixa, olhos, sol);
                for canto in 0..8 {
                    let sinal = |eixo: usize| if canto >> eixo & 1 == 1 { 1.0 } else { -1.0 };
                    let ponto = caixa.centro - olhos
                        + (0..3).map(|e| caixa.meios[e] * sinal(e)).sum::<DVec3>();
                    let ponto = DVec2::new(ponto.dot(lado), ponto.dot(cima));
                    assert!(esta_dentro(&papel, ponto), "sol a {grau} graus");
                    assert!(ponto.length() < f64::from(ALCANCE_DO_CORPO) - 0.1);
                }
                assert!(!esta_dentro(&papel, DVec2::new(2.5, 0.0)));
            }
        }
    }
}
