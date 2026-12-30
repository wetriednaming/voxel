//! Onde fica cada mapa de sombra, e quando ele precisa ser desenhado de novo.

use glam::DVec3;

use crate::dia::{SombraDoMinuto, achar_eixo_da_volta};

/// Um perto dos olhos, com a sombra mais nítida, e dois que alcançam mais longe.
pub const MAPAS: usize = 3;
/// Os mapas do minuto de agora e os do próximo.
pub const MINUTOS: usize = 2;
pub const CAMADAS: usize = MAPAS * MINUTOS;
/// Quantos pixels cada mapa tem de lado.
pub const LADO_DO_MAPA: u32 = 2048;

/// Até onde cada mapa vai, em blocos, para cada lado do centro dele. Eles não dependem de
/// para onde a câmera olha.
const RAIOS: [f64; MAPAS] = [12.0, 45.0, 160.0];

/// O mapa fica parado no mundo e pula tantos pixels de uma vez quando os olhos se afastam.
/// Pular um número inteiro de pixels mantém a borda da sombra no lugar, e pular pouco evita
/// desenhar o mapa de novo a cada quadro. `luz.wgsl` conta com metade deste pulo.
const PULO: f64 = 64.0;
/// O mesmo, na direção do sol, em blocos.
const PULO_DO_FUNDO: f64 = 64.0;

/// O que o shader sabe de um dos minutos. A ordem é a mesma de `luz.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Sombra {
    /// O quarto número é o quanto este minuto conta agora, de 0 a 1.
    direcao: [f32; 4],
    lado: [f32; 4],
    cima: [f32; 4],
    /// O que falta do centro do mapa até os olhos, nos eixos acima, e um sobre o raio.
    mapas: [[f32; 4]; MAPAS],
}

/// O que muda o desenho de um mapa. Com o mesmo lugar, o mapa de antes ainda serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lugar {
    minuto: u32,
    centro: [i64; 3],
}

/// Os dois eixos de um papel virado para o sol. O primeiro é a linha em torno da qual o sol gira.
/// Se ele partisse do chão, o papel rodaria depressa perto do meio-dia, e os fachos tremeriam.
pub fn achar_eixos(direcao: DVec3) -> (DVec3, DVec3) {
    let lado = achar_eixo_da_volta()
        .reject_from_normalized(direcao)
        .normalize();
    (lado, direcao.cross(lado))
}

pub fn calcular(olhos: DVec3, minuto: &SombraDoMinuto) -> (Sombra, [Lugar; MAPAS]) {
    let (lado, cima) = achar_eixos(minuto.direcao);
    let eixos = [lado, cima, minuto.direcao];
    let centros = RAIOS.map(|raio| {
        let pixel = 2.0 * raio / f64::from(LADO_DO_MAPA);
        let pulos = [pixel * PULO, pixel * PULO, PULO_DO_FUNDO];
        [0, 1, 2].map(|eixo| {
            let lugar = olhos.dot(eixos[eixo]);
            let centro = (lugar / pulos[eixo]).round();
            (centro as i64, (lugar - centro * pulos[eixo]) as f32)
        })
    });
    let guardar = |eixo: DVec3, quarto: f32| eixo.as_vec3().extend(quarto).to_array();
    let sombra = Sombra {
        direcao: guardar(minuto.direcao, minuto.peso),
        lado: guardar(lado, 0.0),
        cima: guardar(cima, 0.0),
        mapas: [0, 1, 2].map(|mapa| {
            let [x, y, fundo] = centros[mapa].map(|(_, falta)| falta);
            [x, y, (1.0 / RAIOS[mapa]) as f32, fundo]
        }),
    };
    let lugares = centros.map(|centro| Lugar {
        minuto: minuto.minuto,
        centro: centro.map(|(pulo, _)| pulo),
    });
    (sombra, lugares)
}

#[cfg(test)]
mod testes {
    use ash::vk;
    use glam::{DVec2, Vec4, Vec4Swizzles};

    use super::*;
    use crate::{
        dia::Dia,
        video::luz::pecas::{Passada, escolher_corte},
    };

    fn em(olhos: DVec3) -> (Sombra, [Lugar; MAPAS]) {
        let minuto = SombraDoMinuto {
            minuto: 540,
            direcao: DVec3::new(0.7, 0.6, 0.39).normalize(),
            peso: 1.0,
        };
        calcular(olhos, &minuto)
    }

    #[test]
    fn andar_pouco_aproveita_os_mapas() {
        let refeitos = (0..240)
            .map(|passo| em(DVec3::new(0.0, 1.62, f64::from(passo) * 0.018)).1)
            .collect::<Vec<_>>()
            .windows(2)
            .flat_map(|dois| (0..MAPAS).filter(|mapa| dois[0][*mapa] != dois[1][*mapa]))
            .count();
        // Em um segundo andando, o mapa de perto pula poucas vezes, e os de longe, quase nunca.
        assert!((1..=14).contains(&refeitos), "{refeitos}");
    }

    #[test]
    fn um_ponto_do_mundo_nao_muda_de_pixel_enquanto_o_mapa_nao_pula() {
        let ponto = DVec3::new(3.0, 0.0, -2.0);
        let achar = |olhos: DVec3| {
            let (sombra, lugares) = em(olhos);
            let (lado, _) = achar_eixos(DVec3::new(0.7, 0.6, 0.39).normalize());
            let falta = f64::from(sombra.mapas[0][0]);
            (lugares[0].centro[0], (ponto - olhos).dot(lado) + falta)
        };
        let (centro, antes) = achar(DVec3::new(0.01, 1.62, 0.01));
        let (mesmo, depois) = achar(DVec3::new(0.05, 1.70, -0.03));
        assert_eq!(centro, mesmo);
        assert!((antes - depois).abs() < 1e-6);
    }

    /// Já aconteceu: perto do meio-dia o papel rodava, e o facho da gruta tremia.
    #[test]
    fn o_papel_do_sol_nao_roda_durante_o_dia() {
        for minuto in 0..24 * 60 {
            let sol = Dia::em(f64::from(minuto) / 60.0).iluminar().direcao;
            let (lado, cima) = achar_eixos(sol);
            assert!(lado.distance(achar_eixo_da_volta()) < 1e-9);
            assert!(lado.cross(cima).distance(sol) < 1e-9);
        }
    }

    #[test]
    fn os_olhos_nunca_passam_de_meio_pulo_do_centro() {
        for passo in 0..500 {
            let (sombra, _) = em(DVec3::new(f64::from(passo) * 0.37, 9.0, -50.0));
            for mapa in sombra.mapas {
                let limite = (PULO / f64::from(LADO_DO_MAPA)) as f32 + 1e-5;
                assert!(mapa[0].abs() * mapa[2] <= limite && mapa[1].abs() * mapa[2] <= limite);
                assert!(mapa[3].abs() <= 32.0);
            }
        }
    }

    /// Os cantos do primeiro triângulo de uma face, na ordem de `achar_bits`, em `luz.wgsl`.
    fn achar_triangulo(face: usize) -> [DVec3; 3] {
        [0, 1, 2].map(|indice| {
            let mut bits = [(50 >> indice) & 1, (44 >> indice) & 1];
            if face.is_multiple_of(2) {
                bits.reverse();
            }
            let mut canto = DVec3::ZERO;
            canto[face / 2] = (face % 2) as f64;
            canto[(face / 2 + 1) % 3] = f64::from(bits[0]);
            canto[(face / 2 + 2) % 3] = f64::from(bits[1]);
            canto
        })
    }

    #[test]
    fn o_mapa_guarda_as_faces_que_olham_para_o_sol() {
        let (sombra, _) = em(DVec3::ZERO);
        let [lado, cima, direcao] = [sombra.lado, sombra.cima, sombra.direcao]
            .map(|eixo| Vec4::from_array(eixo).xyz().as_dvec3());
        for face in 0..6 {
            let [a, b, c] =
                achar_triangulo(face).map(|canto| DVec2::new(canto.dot(lado), canto.dot(cima)));
            // Na conta do Vulkan, a altura da imagem cresce para baixo.
            let a_placa_ve_de_frente = (b - a).perp_dot(c - a) < 0.0;
            let pulada = if a_placa_ve_de_frente {
                vk::CullModeFlags::FRONT
            } else {
                vk::CullModeFlags::BACK
            };
            let olha_para_o_sol = (direcao[face / 2] > 0.0) == (face % 2 == 1);
            assert_eq!(
                escolher_corte(Passada::Sombra) != pulada,
                olha_para_o_sol,
                "face {face}"
            );
        }
    }
}
