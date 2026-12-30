//! O que o shader precisa saber do sol, do ar e do corpo em cada quadro.

use glam::{DVec3, Mat4, Vec3, Vec4Swizzles};

use super::{
    ar,
    silhueta::{ALCANCE_DO_CORPO, CaixaNoPapel, projetar},
    sombras::{self, MINUTOS, Sombra},
};
use crate::{
    dia::Iluminacao,
    mundo::MENOR,
    partes::Partes,
    vulto::{CAIXAS, Vulto},
};

/// A ordem dos campos é a mesma de `sol.wgsl`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sol {
    volta: [f32; 16],
    direcao: [f32; 4],
    lado: [f32; 4],
    cima: [f32; 4],
    bordas: [[f32; 4]; 4],
    ar: [f32; 4],
    vento: [f32; 4],
    no_abrigo: [f32; 4],
    cor: [f32; 4],
    sombra_em_cima: [f32; 4],
    sombra_embaixo: [f32; 4],
    horizonte: [f32; 4],
    zenite: [f32; 4],
    pub sombras: [Sombra; MINUTOS],
    corpo: [CaixaNoPapel; CAIXAS],
}

/// De onde se olha e o que ilumina, em um quadro.
#[derive(Clone, Copy)]
pub struct Vista {
    pub olhos: DVec3,
    pub visao: Mat4,
    pub iluminacao: Iluminacao,
    /// O corpo do jogador, para fazer sombra.
    pub vulto: Option<Vulto>,
    pub partes: Partes,
}

/// Tudo menos as sombras, que `preparar` calcula.
pub fn calcular_sol(vista: &Vista) -> Sol {
    let luz = &vista.iluminacao;
    let guardar = |valores: Vec3| valores.extend(0.0).to_array();
    let (lado, cima) = sombras::achar_eixos(luz.direcao);
    Sol {
        volta: vista.visao.inverse().to_cols_array(),
        direcao: luz.direcao.as_vec3().extend(luz.forca).to_array(),
        lado: guardar(lado.as_vec3()),
        cima: guardar(cima.as_vec3()),
        bordas: achar_bordas(vista.visao),
        ar: [
            luz.ar,
            ar::POEIRA,
            vista.olhos.y as f32,
            if vista.vulto.is_some() {
                ALCANCE_DO_CORPO
            } else {
                0.0
            },
        ],
        vento: ar::achar_no_vento(vista.olhos, luz.vento),
        no_abrigo: guardar((vista.olhos - MENOR.as_dvec3()).as_vec3()),
        cor: guardar(luz.sol),
        sombra_em_cima: guardar(luz.sombra_em_cima),
        sombra_embaixo: guardar(luz.sombra_embaixo),
        horizonte: guardar(luz.horizonte),
        zenite: guardar(luz.zenite),
        sombras: [Sombra::default(); MINUTOS],
        corpo: vista.vulto.map_or_else(Default::default, |vulto| {
            vulto.map(|caixa| projetar(&caixa, vista.olhos, luz.direcao))
        }),
    }
}

/// Os lados esquerdo, direito, de baixo e de cima do que a câmera vê, apontando para dentro.
pub fn achar_bordas(visao: Mat4) -> [[f32; 4]; 4] {
    let [x, y, w] = [0, 1, 3].map(|linha| visao.row(linha).xyz());
    [w + x, w - x, w + y, w - y].map(|borda| borda.normalize().extend(0.0).to_array())
}
