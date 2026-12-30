//! O terreno com sombra nas quinas, sombra do sol e cor. Cada parte liga e desliga sozinha.

mod pecas;

use std::{rc::Rc, slice};

use ash::vk;
use glam::{DVec3, Mat4, Vec3};

use super::{
    blocos::CEU,
    cadeia::imagem_inteira,
    envio::enviar_e_esperar,
    memoria::Tampao,
    placa::Placa,
    profundidade,
    receita::QUEM_LE_OS_DADOS,
    recursos::{self, Recurso},
    terreno::Terreno,
    texturas::Texturas,
};
use crate::{Resultado, dia::Iluminacao, partes::Partes};
use pecas::{Passada, criar_formato, criar_mapas, criar_quadro, criar_reserva, montar_receita};

pub const MAPAS: usize = 3;
/// Quantos pixels cada mapa de sombra tem de lado.
pub const LADO_DO_MAPA: u32 = 2048;
/// Até onde cada mapa vai, em blocos, para cada lado dos olhos. Eles não dependem de para
/// onde a câmera olha.
const RAIOS: [f64; MAPAS] = [12.0, 45.0, 160.0];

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

#[repr(C)]
#[derive(Clone, Copy)]
struct Sol {
    volta: [f32; 16],
    direcao: [f32; 4],
    lado: [f32; 4],
    cima: [f32; 4],
    cor: [f32; 4],
    sombra_em_cima: [f32; 4],
    sombra_embaixo: [f32; 4],
    horizonte: [f32; 4],
    zenite: [f32; 4],
    mapas: [[f32; 4]; MAPAS],
}

/// De onde se olha e o que ilumina, em um quadro.
#[derive(Clone, Copy)]
pub struct Vista {
    pub olhos: DVec3,
    pub visao: Mat4,
    pub iluminacao: Iluminacao,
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
    receitas: Vec<Recurso<vk::Pipeline>>,
    do_ceu: Recurso<vk::Pipeline>,
    da_sombra: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    _reserva: Recurso<vk::DescriptorPool>,
    _formato_do_conjunto: Recurso<vk::DescriptorSetLayout>,
    _comparador: Recurso<vk::Sampler>,
    vistas: Vec<Recurso<vk::ImageView>>,
    _vista_de_todos: Recurso<vk::ImageView>,
    mapas: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
    quadros: Vec<PorQuadro>,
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
                    .format(profundidade::FORMATO)
                    .subresource_range(
                        imagem_inteira(vk::ImageAspectFlags::DEPTH)
                            .base_array_layer(primeira)
                            .layer_count(quantas),
                    ),
            )
        };
        let vista_de_todos = vista(vk::ImageViewType::TYPE_2D_ARRAY, 0, MAPAS as u32)?;
        let vistas = (0..MAPAS as u32)
            .map(|mapa| vista(vk::ImageViewType::TYPE_2D, mapa, 1))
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
        let formato_do_conjunto = criar_formato(placa)?;
        let reserva = criar_reserva(placa, quadros as u32)?;
        let quadros = (0..quadros)
            .map(|_| {
                criar_quadro(
                    placa,
                    (&formato_do_conjunto, &reserva),
                    (vista_de_todos.alca, comparador.alca),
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
            |shader, passada| montar_receita(placa, entrada.alca, formato, shader, passada);
        let luz = Self {
            receitas: SHADERS
                .iter()
                .map(|shader| montar(shader, Passada::Blocos))
                .collect::<Resultado<_>>()?,
            do_ceu: montar(SHADERS[0], Passada::Ceu)?,
            da_sombra: montar(SHADERS[0], Passada::Sombra)?,
            entrada,
            _reserva: reserva,
            _formato_do_conjunto: formato_do_conjunto,
            _comparador: comparador,
            vistas,
            _vista_de_todos: vista_de_todos,
            mapas,
            _memoria: memoria,
            quadros,
            texturas: texturas.conjunto,
            placa: Rc::clone(placa),
        };
        // Sem a sombra ligada, ninguém desenha os mapas, mas o shader ainda os cita.
        enviar_e_esperar(placa, |comandos| {
            // SAFETY: os comandos estão sendo gravados, e ninguém usa os mapas ainda.
            unsafe {
                luz.mudar_mapas(comandos, Uso::Desenhar);
                luz.mudar_mapas(comandos, Uso::Ler);
            }
        })?;
        Ok(luz)
    }

    /// Guarda o que este quadro precisa saber da luz. A placa já precisa ter terminado o uso
    /// anterior do mesmo quadro.
    pub fn preparar(&self, quadro: usize, vista: &Vista) -> Resultado<()> {
        let sol = calcular_sol(vista);
        // SAFETY: `Sol` só tem números de 32 bits, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts((&raw const sol).cast(), size_of::<Sol>()) };
        self.quadros[quadro].sol.escrever(&self.placa, bytes)
    }

    /// Precisa ser chamada depois de `preparar`, com os comandos sendo gravados e antes do
    /// começo do desenho. Chama `terminou` depois de cada mapa.
    pub unsafe fn desenhar_mapas(
        &self,
        comandos: vk::CommandBuffer,
        quadro: usize,
        vista: &Vista,
        faces: &Terreno,
        mut terminou: impl FnMut(usize),
    ) {
        let tamanho = vk::Extent2D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
        };
        // SAFETY: vale a garantia de quem chama.
        unsafe { self.mudar_mapas(comandos, Uso::Desenhar) };
        for (mapa, imagem) in self.vistas.iter().enumerate() {
            let longe = vk::RenderingAttachmentInfo::default()
                .image_view(imagem.alca)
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
                self.ligar(comandos, self.da_sombra.alca, quadro, tamanho, vista, mapa);
                self.desenhar_faces(comandos, faces);
                self.placa.api.cmd_end_rendering(comandos);
                if mapa == MAPAS - 1 {
                    self.mudar_mapas(comandos, Uso::Ler);
                }
            }
            terminou(mapa);
        }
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
                self.ligar(comandos, self.do_ceu.alca, quadro, tamanho, vista, 0);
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
        mapa: usize,
    ) {
        let api = &self.placa.api;
        let area = vk::Viewport::default()
            .width(tamanho.width as f32)
            .height(tamanho.height as f32)
            .max_depth(1.0);
        let bloco = vista.olhos.floor();
        let dados = Dados {
            visao: vista.visao.to_cols_array(),
            ceu: CEU,
            bloco: bloco.as_ivec3().extend(mapa as i32).to_array(),
            sobra: (vista.olhos - bloco).as_vec3().extend(0.0).to_array(),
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
            api.cmd_draw(comandos, 6, faces.quantas, 0, 0);
        }
    }

    unsafe fn mudar_mapas(&self, comandos: vk::CommandBuffer, uso: Uso) {
        let teste = vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS
            | vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS;
        let grava = vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE;
        let barreira = vk::ImageMemoryBarrier2::default()
            .image(self.mapas.alca)
            .subresource_range(
                imagem_inteira(vk::ImageAspectFlags::DEPTH).layer_count(MAPAS as u32),
            );
        let barreiras = [match uso {
            // O que estava nos mapas nunca é aproveitado. A espera é pelo quadro anterior,
            // que ainda pode estar lendo.
            Uso::Desenhar => barreira
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .src_stage_mask(vk::PipelineStageFlags2::FRAGMENT_SHADER)
                .dst_stage_mask(teste)
                .dst_access_mask(grava | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ),
            Uso::Ler => barreira
                .old_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_stage_mask(teste)
                .src_access_mask(grava)
                .dst_stage_mask(vk::PipelineStageFlags2::FRAGMENT_SHADER)
                .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ),
        }];
        let pedido = vk::DependencyInfo::default().image_memory_barriers(&barreiras);
        // SAFETY: vale a garantia de `desenhar_mapas`.
        unsafe { self.placa.api.cmd_pipeline_barrier2(comandos, &pedido) };
    }
}

fn calcular_sol(vista: &Vista) -> Sol {
    let luz = &vista.iluminacao;
    let lado = DVec3::Y.cross(luz.direcao).normalize();
    let cima = luz.direcao.cross(lado);
    let no_papel = [lado, cima].map(|eixo| vista.olhos.dot(eixo));
    let guardar = |valores: Vec3| valores.extend(0.0).to_array();
    Sol {
        volta: vista.visao.inverse().to_cols_array(),
        direcao: guardar(luz.direcao.as_vec3()),
        lado: guardar(lado.as_vec3()),
        cima: guardar(cima.as_vec3()),
        cor: guardar(luz.sol),
        sombra_em_cima: guardar(luz.sombra_em_cima),
        sombra_embaixo: guardar(luz.sombra_embaixo),
        horizonte: guardar(luz.horizonte),
        zenite: guardar(luz.zenite),
        mapas: RAIOS.map(|raio| {
            let pixel = 2.0 * raio / f64::from(LADO_DO_MAPA);
            // O mapa anda de pixel em pixel. Sem isto, a borda da sombra tremeria enquanto o
            // jogador anda.
            let [x, y] = no_papel.map(|lugar| (lugar - (lugar / pixel).floor() * pixel) as f32);
            [x, y, (1.0 / raio) as f32, pixel as f32]
        }),
    }
}

#[derive(Clone, Copy)]
enum Uso {
    Desenhar,
    Ler,
}
