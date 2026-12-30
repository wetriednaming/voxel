//! O terreno com sombra nas quinas, sombra do sol e cor. Cada parte liga e desliga sozinha.

mod ar;
mod pecas;
mod silhueta;
mod sombras;

use std::{rc::Rc, slice};

use ash::vk;
use glam::{DVec3, Mat4, Vec3, Vec4Swizzles};

use super::{
    cadeia::imagem_inteira,
    envio::enviar_e_esperar,
    memoria::Tampao,
    placa::Placa,
    receita::{self, QUEM_LE_OS_DADOS},
    recursos::{self, Recurso},
    terreno::Terreno,
    texturas::Texturas,
};
use crate::{
    Resultado,
    dia::{Iluminacao, TROCAS},
    partes::Partes,
    vulto::{CAIXAS, Vulto},
};
use ar::Ar;
pub use ar::COLUNAS as COLUNAS_DO_AR;
use pecas::{FORMATO_DOS_MAPAS, Passada, criar_formato, criar_mapas, criar_quadro, criar_reserva};
use silhueta::{ALCANCE_DO_CORPO, CaixaNoPapel, projetar};
pub use sombras::LADO_DO_MAPA;
use sombras::{CAMADAS, Lugar, MAPAS, MINUTOS, Sombra};

/// A cor do céu sem as cores do dia, em valores lineares.
pub const CEU: [f32; 4] = [0.27, 0.50, 0.74, 1.0];

/// Cada face tem dois triângulos.
const PONTOS_DA_FACE: u32 = 6;

macro_rules! abrir_shaders {
    ($($numero:literal)*) => {
        [$(include_bytes!(concat!(env!("OUT_DIR"), "/luz-", $numero, ".spv"))),*]
    };
}

/// Um para cada combinação de partes, no lugar que `Partes::numero` diz.
const SHADERS: [&[u8]; Partes::COMBINACOES] =
    abrir_shaders!("0" "1" "2" "3" "4" "5" "6" "7" "8" "9" "10" "11" "12" "13" "14" "15");

/// O que o shader recebe a cada desenho. A ordem é a mesma de `luz.wgsl`.
#[repr(C)]
#[derive(Clone, Copy)]
struct Dados {
    visao: [f32; 16],
    ceu: [f32; 4],
    bloco: [i32; 4],
    sobra: [f32; 4],
}

// O Vulkan só garante 128 bytes por desenho. Um campo a mais falharia em algumas placas.
const _: () = assert!(size_of::<Dados>() <= 128);

#[repr(C)]
#[derive(Clone, Copy)]
struct Sol {
    volta: [f32; 16],
    direcao: [f32; 4],
    lado: [f32; 4],
    cima: [f32; 4],
    bordas: [[f32; 4]; 4],
    ar: [f32; 4],
    vento: [f32; 4],
    cor: [f32; 4],
    sombra_em_cima: [f32; 4],
    sombra_embaixo: [f32; 4],
    horizonte: [f32; 4],
    zenite: [f32; 4],
    sombras: [Sombra; MINUTOS],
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

/// O que cada quadro da fila tem só para ele, porque a placa ainda pode estar lendo o do
/// outro.
struct PorQuadro {
    conjunto: vk::DescriptorSet,
    sol: Tampao,
}

/// A ordem dos campos é a ordem de destruir.
pub struct Luz {
    pub formato: vk::Format,
    receitas: Vec<Recurso<vk::Pipeline>>,
    /// Sem os fachos e com eles.
    do_ceu: [Recurso<vk::Pipeline>; 2],
    /// Com as folhas inteiras e com frestas entre elas.
    da_sombra: [Recurso<vk::Pipeline>; 2],
    do_ar: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    _reserva: Recurso<vk::DescriptorPool>,
    _formato_do_conjunto: Recurso<vk::DescriptorSetLayout>,
    _comparador: Recurso<vk::Sampler>,
    vistas: Vec<Recurso<vk::ImageView>>,
    _vista_de_todos: Recurso<vk::ImageView>,
    mapas: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
    ar: Ar,
    quadros: Vec<PorQuadro>,
    /// O que cada camada mostra desde a última vez que foi desenhada.
    guardados: [Option<Lugar>; CAMADAS],
    /// As camadas que este quadro precisa desenhar.
    faltam: Vec<usize>,
    texturas: vk::DescriptorSet,
    placa: Rc<Placa>,
}

impl Luz {
    /// Só serve para desenhar em imagens do formato pedido, com até `quadros` na fila. As
    /// texturas precisam durar mais que a luz.
    pub fn criar(
        placa: &Rc<Placa>,
        formato: vk::Format,
        texturas: &Texturas,
        quadros: usize,
    ) -> Resultado<Self> {
        let (mapas, memoria) = criar_mapas(placa)?;
        let vista = |tipo, primeira, quantas| {
            recursos::criar_vista(
                placa,
                &vk::ImageViewCreateInfo::default()
                    .image(mapas.alca)
                    .view_type(tipo)
                    .format(FORMATO_DOS_MAPAS)
                    .subresource_range(
                        imagem_inteira(vk::ImageAspectFlags::DEPTH)
                            .base_array_layer(primeira)
                            .layer_count(quantas),
                    ),
            )
        };
        let vista_de_todos = vista(vk::ImageViewType::TYPE_2D_ARRAY, 0, CAMADAS as u32)?;
        let vistas = (0..CAMADAS as u32)
            .map(|camada| vista(vk::ImageViewType::TYPE_2D, camada, 1))
            .collect::<Resultado<Vec<_>>>()?;
        let comparador = recursos::criar_leitor(
            placa,
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .compare_enable(true)
                .compare_op(vk::CompareOp::LESS_OR_EQUAL),
        )?;
        let ar = Ar::criar(placa)?;
        let formato_do_conjunto = criar_formato(placa)?;
        let reserva = criar_reserva(placa, quadros as u32)?;
        let quadros = (0..quadros)
            .map(|_| {
                criar_quadro(
                    placa,
                    (&formato_do_conjunto, &reserva),
                    (vista_de_todos.alca, comparador.alca),
                    &ar,
                )
            })
            .collect::<Resultado<_>>()?;
        let conjuntos = [texturas.formato_do_conjunto.alca, formato_do_conjunto.alca];
        let faixas = [vk::PushConstantRange::default()
            .stage_flags(QUEM_LE_OS_DADOS)
            .size(size_of::<Dados>() as u32)];
        let entrada = recursos::criar_entrada(
            placa,
            &vk::PipelineLayoutCreateInfo::default()
                .set_layouts(&conjuntos)
                .push_constant_ranges(&faixas),
        )?;
        let montar =
            |shader, passada| pecas::montar_receita(placa, entrada.alca, formato, shader, passada);
        let luz = Self {
            formato,
            receitas: SHADERS
                .iter()
                .map(|shader| montar(shader, Passada::Blocos))
                .collect::<Resultado<_>>()?,
            do_ceu: [
                montar(SHADERS[0], Passada::Ceu)?,
                montar(SHADERS[Partes::TODAS.numero()], Passada::Ceu)?,
            ],
            da_sombra: [
                montar(SHADERS[0], Passada::Sombra)?,
                montar(SHADERS[0], Passada::Folhagem)?,
            ],
            do_ar: receita::montar_conta(placa, entrada.alca, ar::SHADER, c"medir_ar")?,
            entrada,
            _reserva: reserva,
            _formato_do_conjunto: formato_do_conjunto,
            _comparador: comparador,
            vistas,
            _vista_de_todos: vista_de_todos,
            mapas,
            _memoria: memoria,
            ar,
            quadros,
            guardados: [None; CAMADAS],
            faltam: Vec::with_capacity(CAMADAS),
            texturas: texturas.conjunto,
            placa: Rc::clone(placa),
        };
        // Com uma parte desligada, ninguém desenha os mapas nem mede o ar, mas o shader ainda os
        // cita.
        enviar_e_esperar(placa, luz, |comandos, luz| {
            // SAFETY: os comandos estão sendo gravados, e ninguém usa as imagens ainda.
            unsafe {
                luz.mudar_mapas(comandos, 0..CAMADAS, Uso::Desenhar);
                luz.mudar_mapas(comandos, 0..CAMADAS, Uso::Ler);
                luz.mudar_ar(comandos, ar::Uso::Medir);
                luz.mudar_ar(comandos, ar::Uso::Ler);
            }
        })
    }

    /// Guarda o que este quadro precisa saber da luz. A placa já precisa ter terminado o uso
    /// anterior do mesmo quadro.
    pub fn preparar(&mut self, quadro: usize, vista: &Vista) -> Resultado<()> {
        let mut sol = calcular_sol(vista);
        self.faltam.clear();
        for (minuto, pedido) in vista.iluminacao.sombras.iter().enumerate() {
            let (sombra, lugares) =
                sombras::calcular(vista.olhos, pedido, vista.partes.mostra_fachos());
            sol.sombras[minuto] = sombra;
            // Uma sombra que ainda não aparece pode esperar a vez dela.
            if !vista.partes.sombra || pedido.peso == 0.0 {
                continue;
            }
            for (mapa, lugar) in lugares.into_iter().enumerate() {
                let camada = minuto * lugares.len() + mapa;
                if self.guardados[camada] != Some(lugar) {
                    self.guardados[camada] = Some(lugar);
                    self.faltam.push(camada);
                }
            }
        }
        // SAFETY: `Sol` só tem números de 32 bits, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts((&raw const sol).cast(), size_of::<Sol>()) };
        self.quadros[quadro].sol.escrever(&self.placa, bytes)
    }

    /// Faz o próximo quadro desenhar todos os mapas de novo.
    pub fn esquecer_os_mapas(&mut self) {
        self.guardados = [None; CAMADAS];
    }

    /// Precisa ser chamada depois de `preparar`, com os comandos sendo gravados e antes do
    /// começo do desenho.
    pub unsafe fn desenhar_mapas(
        &self,
        comandos: vk::CommandBuffer,
        quadro: usize,
        vista: &Vista,
        faces: &Terreno,
    ) {
        if self.faltam.is_empty() {
            return;
        }
        let tamanho = vk::Extent2D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
        };
        let faltam = || self.faltam.iter().copied();
        // SAFETY: vale a garantia de quem chama.
        unsafe { self.mudar_mapas(comandos, faltam(), Uso::Desenhar) };
        for camada in faltam() {
            let longe = vk::RenderingAttachmentInfo::default()
                .image_view(self.vistas[camada].alca)
                .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue {
                        depth: 1.0,
                        stencil: 0,
                    },
                });
            let desenho = vk::RenderingInfo::default()
                .render_area(tamanho.into())
                .layer_count(1)
                .depth_attachment(&longe);
            // SAFETY: vale a garantia de quem chama.
            unsafe {
                self.placa.api.cmd_begin_rendering(comandos, &desenho);
                self.ligar(
                    comandos,
                    self.da_sombra[usize::from(vista.partes.mostra_fachos())].alca,
                    quadro,
                    tamanho,
                    vista,
                    camada,
                );
                self.desenhar_faces(comandos, faces);
                self.placa.api.cmd_end_rendering(comandos);
            }
        }
        // SAFETY: vale a garantia de quem chama.
        unsafe { self.mudar_mapas(comandos, faltam(), Uso::Ler) };
    }

    /// Precisa ser chamada depois de `preparar`, entre o começo e o fim do desenho.
    pub unsafe fn desenhar(
        &self,
        comandos: vk::CommandBuffer,
        quadro: usize,
        tamanho: vk::Extent2D,
        vista: &Vista,
        faces: &Terreno,
    ) {
        let receita = self.receitas[vista.partes.numero()].alca;
        // SAFETY: vale a garantia de quem chama.
        unsafe {
            self.ligar(comandos, receita, quadro, tamanho, vista, 0);
            self.desenhar_faces(comandos, faces);
            // O céu vem por último, para só pintar o que os blocos não taparam.
            if vista.partes.cor {
                let receita = self.do_ceu[usize::from(vista.partes.mostra_fachos())].alca;
                self.ligar(comandos, receita, quadro, tamanho, vista, 0);
                self.placa.api.cmd_draw(comandos, 3, 1, 0, 0);
            }
        }
    }

    unsafe fn ligar(
        &self,
        comandos: vk::CommandBuffer,
        receita: vk::Pipeline,
        quadro: usize,
        tamanho: vk::Extent2D,
        vista: &Vista,
        camada: usize,
    ) {
        let api = &self.placa.api;
        let area = vk::Viewport::default()
            .width(tamanho.width as f32)
            .height(tamanho.height as f32)
            .max_depth(1.0);
        let bloco = vista.olhos.floor();
        let sombra = &vista.iluminacao.sombras[camada / MAPAS];
        let vento = f64::from(sombra.vento) / TROCAS;
        let dados = Dados {
            visao: vista.visao.to_cols_array(),
            ceu: CEU,
            bloco: bloco.as_ivec3().extend(camada as i32).to_array(),
            sobra: (vista.olhos - bloco)
                .as_vec3()
                .extend(vento as f32)
                .to_array(),
        };
        // SAFETY: vale a garantia de `desenhar`. `Dados` só tem números de 32 bits.
        unsafe {
            api.cmd_bind_pipeline(comandos, vk::PipelineBindPoint::GRAPHICS, receita);
            api.cmd_set_viewport(comandos, 0, &[area]);
            api.cmd_set_scissor(comandos, 0, &[tamanho.into()]);
            api.cmd_bind_descriptor_sets(
                comandos,
                vk::PipelineBindPoint::GRAPHICS,
                self.entrada.alca,
                0,
                &[self.texturas, self.quadros[quadro].conjunto],
                &[],
            );
            let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
            api.cmd_push_constants(comandos, self.entrada.alca, QUEM_LE_OS_DADOS, 0, bytes);
        }
    }

    unsafe fn desenhar_faces(&self, comandos: vk::CommandBuffer, faces: &Terreno) {
        let api = &self.placa.api;
        // SAFETY: vale a garantia de `desenhar`.
        unsafe {
            api.cmd_bind_vertex_buffers(comandos, 0, &[faces.faces.alca.alca], &[0]);
            api.cmd_draw(comandos, PONTOS_DA_FACE, faces.quantas, 0, 0);
        }
    }

    unsafe fn mudar_mapas(
        &self,
        comandos: vk::CommandBuffer,
        camadas: impl Iterator<Item = usize>,
        uso: Uso,
    ) {
        let teste = vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS
            | vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS;
        let grava = vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE;
        // Quem lê os mapas é a pintura e a conta do ar.
        let leitura =
            vk::PipelineStageFlags2::FRAGMENT_SHADER | vk::PipelineStageFlags2::COMPUTE_SHADER;
        let barreira = match uso {
            // O que estava na camada não é aproveitado. A espera é pelo quadro anterior, que
            // ainda pode estar lendo.
            Uso::Desenhar => vk::ImageMemoryBarrier2::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .src_stage_mask(leitura)
                .dst_stage_mask(teste)
                .dst_access_mask(grava | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ),
            Uso::Ler => vk::ImageMemoryBarrier2::default()
                .old_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_stage_mask(teste)
                .src_access_mask(grava)
                .dst_stage_mask(leitura)
                .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ),
        }
        .image(self.mapas.alca);
        let profundidade = imagem_inteira(vk::ImageAspectFlags::DEPTH);
        let barreiras: Vec<_> = camadas
            .map(|camada| barreira.subresource_range(profundidade.base_array_layer(camada as u32)))
            .collect();
        let pedido = vk::DependencyInfo::default().image_memory_barriers(&barreiras);
        // SAFETY: vale a garantia de `desenhar_mapas`.
        unsafe { self.placa.api.cmd_pipeline_barrier2(comandos, &pedido) };
    }
}

/// Tudo menos as sombras, que `preparar` calcula.
fn calcular_sol(vista: &Vista) -> Sol {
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
fn achar_bordas(visao: Mat4) -> [[f32; 4]; 4] {
    let [x, y, w] = [0, 1, 3].map(|linha| visao.row(linha).xyz());
    [w + x, w - x, w + y, w - y].map(|borda| borda.normalize().extend(0.0).to_array())
}

#[derive(Clone, Copy)]
enum Uso {
    Desenhar,
    Ler,
}
