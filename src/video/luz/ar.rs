//! A luz que aparece no ar. A placa mede quanto do ar pega sol em volta dos olhos, e o desenho
//! só consulta o resultado.

use std::rc::Rc;

use ash::vk;
use glam::{DVec3, Vec3};

use super::{Luz, Vista, sol::achar_bordas, sombras::achar_eixos};
use crate::{
    Resultado,
    video::{
        cadeia::imagem_inteira,
        memoria,
        placa::Placa,
        recursos::{self, Recurso},
    },
};

pub const SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ar.spv"));

/// Quantos planos passam pelos olhos e pelo sol. O shader mede um em cada grupo.
pub const COLUNAS: u32 = 512;
/// Quantas direções cada plano tem, do sol até o lado oposto.
const LINHAS: u32 = 64;
/// Em quantas distâncias a conta é guardada. `ar.wgsl` repete os três números.
const FATIAS: u32 = 128;

const FORMATO: vk::Format = vk::Format::R16_SFLOAT;

/// O máximo que a poeira brilha.
pub const POEIRA: f32 = 0.125;

/// De quantos em quantos blocos o desenho do vento se repete, e para onde ele sopra, em blocos por
/// segundo.
const VOLTA_DO_VENTO: f64 = 64.0;
const SOPRO: DVec3 = DVec3::new(0.22, 0.05, 0.13);

/// Longe do zero, um `f32` não guardaria o lugar exato. Por isso a volta é dada aqui.
pub fn achar_no_vento(olhos: DVec3, segundos: f64) -> [f32; 4] {
    // Duas horas depois, um pulo no desenho é melhor que um vento aos trancos.
    let segundos = segundos.rem_euclid(7200.0);
    (olhos - SOPRO * segundos)
        .rem_euclid(DVec3::splat(VOLTA_DO_VENTO))
        .as_vec3()
        .extend(segundos as f32)
        .to_array()
}

/// O que foi medido no quadro. A ordem dos campos é a ordem de destruir.
pub struct Ar {
    pub leitor: Recurso<vk::Sampler>,
    pub vista: Recurso<vk::ImageView>,
    imagem: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
}

impl Ar {
    pub fn criar(placa: &Rc<Placa>) -> Resultado<Self> {
        let descricao = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_3D)
            .format(FORMATO)
            .extent(vk::Extent3D {
                width: COLUNAS,
                height: LINHAS,
                depth: FATIAS,
            })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::STORAGE | vk::ImageUsageFlags::SAMPLED);
        let (imagem, memoria) = memoria::criar_imagem(placa, &descricao)?;
        let vista = recursos::criar_vista(
            placa,
            &vk::ImageViewCreateInfo::default()
                .image(imagem.alca)
                .view_type(vk::ImageViewType::TYPE_3D)
                .format(FORMATO)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR)),
        )?;
        // Os planos dão a volta no sol, e o último é vizinho do primeiro.
        let leitor = recursos::criar_leitor(
            placa,
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE),
        )?;
        Ok(Self {
            leitor,
            vista,
            imagem,
            _memoria: memoria,
        })
    }
}

impl Luz {
    /// Precisa ser chamada depois de `desenhar_mapas` e antes do começo do desenho.
    pub unsafe fn medir_ar(&self, comandos: vk::CommandBuffer, quadro: usize, vista: &Vista) {
        if !vista.partes.mostra_fachos() {
            return;
        }
        let api = &self.placa.api;
        let conta = vk::PipelineBindPoint::COMPUTE;
        // SAFETY: vale a garantia de quem chama.
        unsafe {
            self.mudar_ar(comandos, Uso::Medir);
            api.cmd_bind_pipeline(comandos, conta, self.do_ar.alca);
            api.cmd_bind_descriptor_sets(
                comandos,
                conta,
                self.entrada.alca,
                1,
                &[self.quadros[quadro].conjunto],
                &[],
            );
            let (primeira, quantas) = achar_colunas(vista);
            api.cmd_dispatch_base(comandos, primeira, 0, 0, quantas, 1, 1);
            self.mudar_ar(comandos, Uso::Ler);
        }
    }

    pub(super) unsafe fn mudar_ar(&self, comandos: vk::CommandBuffer, uso: Uso) {
        let conta = vk::PipelineStageFlags2::COMPUTE_SHADER;
        let pintura = vk::PipelineStageFlags2::FRAGMENT_SHADER;
        let barreira = match uso {
            // Nada do quadro anterior é aproveitado. A espera é por ele, que ainda pode estar
            // lendo.
            Uso::Medir => vk::ImageMemoryBarrier2::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::GENERAL)
                .src_stage_mask(pintura)
                .dst_stage_mask(conta)
                .dst_access_mask(vk::AccessFlags2::SHADER_STORAGE_WRITE),
            Uso::Ler => vk::ImageMemoryBarrier2::default()
                .old_layout(vk::ImageLayout::GENERAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_stage_mask(conta)
                .src_access_mask(vk::AccessFlags2::SHADER_STORAGE_WRITE)
                .dst_stage_mask(pintura)
                .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ),
        };
        let barreiras = [barreira
            .image(self.ar.imagem.alca)
            .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR))];
        let pedido = vk::DependencyInfo::default().image_memory_barriers(&barreiras);
        // SAFETY: vale a garantia de quem chama.
        unsafe { self.placa.api.cmd_pipeline_barrier2(comandos, &pedido) };
    }
}

/// Quais planos em volta do sol aparecem na tela: o primeiro e quantos. A conta pode passar do
/// último, porque eles dão a volta.
fn achar_colunas(vista: &Vista) -> (u32, u32) {
    let sol = vista.iluminacao.direcao;
    let (lado, cima) = achar_eixos(sol);
    let bordas = achar_bordas(vista.visao);
    let aparece = |direcao: DVec3| {
        let direcao = direcao.as_vec3();
        bordas
            .iter()
            .all(|[x, y, z, _]| Vec3::new(*x, *y, *z).dot(direcao) >= 0.0)
    };
    // Com o sol na tela, ou o lado oposto a ele, todos os planos aparecem.
    if aparece(sol) || aparece(-sol) {
        return (0, COLUNAS);
    }
    let volta = vista.visao.inverse();
    let voltas = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(x, y)| {
        let canto = volta.project_point3(Vec3::new(x, y, 0.5)).as_dvec3();
        achar_na_volta(canto.dot(lado), canto.dot(cima))
    });
    // Os cantos ficam todos a menos de meia volta uns dos outros.
    let desvios = voltas.map(|volta| (volta - voltas[0] + 0.5).rem_euclid(1.0) - 0.5);
    let [menor, maior] = [
        desvios.into_iter().fold(0.0, f64::min),
        desvios.into_iter().fold(0.0, f64::max),
    ]
    .map(|desvio| (voltas[0] + desvio) * f64::from(COLUNAS));
    // Uma coluna de folga de cada lado, porque a leitura mistura as vizinhas.
    let primeira = (menor - 1.5).floor();
    let quantas = ((maior + 1.5).ceil() - primeira).min(f64::from(COLUNAS));
    (
        primeira.rem_euclid(f64::from(COLUNAS)) as u32,
        quantas as u32,
    )
}

/// A mesma conta de `luz.wgsl`: em que ponto da volta em torno do sol uma direção cai, de 0 a 1.
fn achar_na_volta(x: f64, y: f64) -> f64 {
    let parte = y / (x.abs() + y.abs()).max(1e-6);
    (if x >= 0.0 { parte } else { 2.0 - parte } + 1.0) / 4.0
}

#[derive(Clone, Copy)]
pub enum Uso {
    Medir,
    Ler,
}

#[cfg(test)]
mod testes {
    use std::f64::consts::TAU;

    use super::*;
    use crate::{camera::Camera, dia::Dia, partes::Partes};

    #[test]
    fn o_vento_se_repete_sem_emenda() {
        let olhos = DVec3::new(-3.0, 1.62, 1e7 + 0.25);
        let longe = achar_no_vento(olhos + DVec3::X * VOLTA_DO_VENTO, 12.0);
        for (aqui, longe) in achar_no_vento(olhos, 12.0).iter().zip(longe) {
            assert!((aqui - longe).abs() < 1e-3);
        }
        let shader = include_str!("../ar.wgsl");
        assert!(shader.contains(&format!("const VOLTA_DO_VENTO = {VOLTA_DO_VENTO:.1};")));
    }

    #[test]
    fn o_shader_divide_o_ar_do_mesmo_jeito() {
        let shader = include_str!("../ar.wgsl");
        for (nome, quantas) in [("COLUNAS", COLUNAS), ("LINHAS", LINHAS), ("FATIAS", FATIAS)] {
            let linha = format!("const {nome} = {quantas}u;");
            assert!(shader.contains(&linha), "{linha}");
        }
    }

    #[test]
    fn a_volta_em_torno_do_sol_nunca_anda_para_tras() {
        let mut antes = achar_na_volta(0.0, -1.0);
        assert_eq!(antes, 0.0);
        for passo in 1..1000 {
            let (seno, cosseno) = (f64::from(passo) / 1000.0 * TAU - TAU / 4.0).sin_cos();
            let agora = achar_na_volta(cosseno, seno);
            // Nenhuma coluna fica mais larga que o dobro de outra.
            let quanto = (agora - antes) * 1000.0;
            assert!((0.78..1.58).contains(&quanto), "no passo {passo}, {quanto}");
            antes = agora;
        }
    }

    /// As colunas que o desenho lê para um ponto da tela, com x e y de -1 a 1.
    fn achar_lidas(vista: &Vista, x: f32, y: f32) -> [u32; 2] {
        let (lado, cima) = achar_eixos(vista.iluminacao.direcao);
        let ponto = vista.visao.inverse().project_point3(Vec3::new(x, y, 0.5));
        let ponto = ponto.as_dvec3();
        let coluna = achar_na_volta(ponto.dot(lado), ponto.dot(cima)) * f64::from(COLUNAS) - 0.5;
        [coluna.floor(), coluna.floor() + 1.0]
            .map(|coluna| coluna.rem_euclid(f64::from(COLUNAS)) as u32)
    }

    #[test]
    fn toda_coluna_que_o_desenho_le_foi_medida() {
        let mut economia = 0;
        for (hora, giro, queda) in (0..24)
            .step_by(3)
            .flat_map(|hora| (0..360).step_by(20).map(move |giro| (hora, giro)))
            .flat_map(|(hora, giro)| (-80..=80).step_by(20).map(move |queda| (hora, giro, queda)))
        {
            let mut camera = Camera::default();
            camera.girar((f64::from(giro), f64::from(queda)), 1.0);
            let vista = Vista {
                olhos: DVec3::ZERO,
                visao: camera.calcular_visao(1.2, 16.0 / 9.0),
                iluminacao: Dia::em(f64::from(hora) + 0.4).iluminar(),
                vulto: None,
                partes: Partes::TODAS,
            };
            let (primeira, quantas) = achar_colunas(&vista);
            economia += COLUNAS - quantas;
            let pontos = (0..=16).map(|parte| parte as f32 / 8.0 - 1.0);
            for (x, y) in pontos
                .clone()
                .flat_map(|x| pontos.clone().map(move |y| (x, y)))
            {
                for coluna in achar_lidas(&vista, x, y) {
                    let desde = (coluna + COLUNAS - primeira) % COLUNAS;
                    assert!(
                        desde < quantas,
                        "às {hora}h, virado para {giro} e {queda}: a coluna {coluna} ficou de fora"
                    );
                }
            }
        }
        assert!(economia > 0);
    }
}
