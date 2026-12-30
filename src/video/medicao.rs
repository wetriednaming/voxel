//! A bancada que mede a luz. Desenha fora da tela, com o desenho de hoje e com cada
//! variante de `luz.wgsl`, e a própria placa cronometra cada passada.

use std::{io::Cursor, mem::offset_of, rc::Rc, slice, sync::Arc};

use ash::{util::read_spv, vk};
use glam::{DVec3, Mat4};
use winit::{raw_window_handle::HasDisplayHandle, window::Window};

use super::{
    Cena,
    blocos::{Blocos, CEU},
    cadeia::imagem_inteira,
    envio::enviar_e_esperar,
    instancia::Instancia,
    memoria::{self, Tampao},
    placa::Placa,
    profundidade::{self, Profundidade},
    receita::QUEM_LE_OS_DADOS,
    recursos::{self, Recurso},
    superficie::Superficie,
    terreno::Terreno,
    texturas::Texturas,
};
use crate::{
    Resultado,
    malha::Retangulo,
    medicao::{FaceComQuinas, VARIANTES},
};

const FORMATO: vk::Format = vk::Format::B8G8R8A8_SRGB;

pub const MAPAS: usize = 3;
/// Quantos pixels cada mapa de sombra tem de lado.
pub const LADO_DO_MAPA: u32 = 2048;
/// Até onde cada mapa vai, em blocos, para cada lado dos olhos. Eles não dependem de para
/// onde a câmera olha, então girar não obriga a refazer nenhum.
const RAIOS: [f64; MAPAS] = [12.0, 45.0, 160.0];

/// Um tempo no começo, um depois de cada mapa e um depois do desenho.
const TEMPOS: usize = MAPAS + 2;

macro_rules! abrir_shader {
    ($numero:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/luz-", $numero, ".spv"))
    };
}

const SHADERS: [&[u8]; VARIANTES.len()] = [
    abrir_shader!("0"),
    abrir_shader!("1"),
    abrir_shader!("2"),
    abrir_shader!("3"),
    abrir_shader!("4"),
    abrir_shader!("5"),
];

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
    mapas: [[f32; 4]; MAPAS],
}

/// Em milissegundos, medidos pela placa.
#[derive(Clone, Copy, Debug)]
pub struct Tempos {
    pub mapas: [f64; MAPAS],
    pub desenho: f64,
}

/// O que desenhar em uma medição.
#[derive(Clone, Copy)]
pub struct Pedido {
    pub olhos: DVec3,
    pub visao: Mat4,
    /// Para onde fica o sol.
    pub sol: DVec3,
    /// O lugar em `VARIANTES`, ou `None` para o desenho de hoje.
    pub variante: Option<usize>,
}

/// As mesmas faces, como o jogo guarda hoje e com a luz dos cantos.
pub struct Faces {
    de_hoje: Terreno,
    com_quinas: Terreno,
}

struct Receitas {
    blocos: Recurso<vk::Pipeline>,
    ceu: Recurso<vk::Pipeline>,
}

/// A ordem dos campos é a ordem de destruir.
pub struct Bancada {
    alvo: Alvo,
    hoje: Blocos,
    receitas: Vec<Receitas>,
    da_sombra: Recurso<vk::Pipeline>,
    entrada: Recurso<vk::PipelineLayout>,
    conjunto: vk::DescriptorSet,
    _reserva_de_conjuntos: Recurso<vk::DescriptorPool>,
    _formato_do_conjunto: Recurso<vk::DescriptorSetLayout>,
    _comparador: Recurso<vk::Sampler>,
    vistas: Vec<Recurso<vk::ImageView>>,
    _vista_de_todos: Recurso<vk::ImageView>,
    mapas: Recurso<vk::Image>,
    _memoria_dos_mapas: Recurso<vk::DeviceMemory>,
    sol: Tampao,
    texturas: Texturas,
    relogio: vk::QueryPool,
    nanossegundos_por_conta: f64,
    comandos: vk::CommandBuffer,
    reserva: Recurso<vk::CommandPool>,
    terminou: Recurso<vk::Fence>,
    placa: Rc<Placa>,
    _superficie: Superficie,
}

/// A imagem em que a bancada desenha, no lugar da janela.
struct Alvo {
    tamanho: vk::Extent2D,
    vista: Recurso<vk::ImageView>,
    imagem: Recurso<vk::Image>,
    _memoria: Recurso<vk::DeviceMemory>,
    profundidade: Profundidade,
    leitura: Tampao,
}

impl Alvo {
    fn criar(placa: &Rc<Placa>, largura: u32, altura: u32) -> Resultado<Self> {
        let tamanho = vk::Extent2D {
            width: largura,
            height: altura,
        };
        let descricao = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(FORMATO)
            .extent(tamanho.into())
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC);
        let (imagem, memoria) = memoria::criar_imagem(placa, &descricao)?;
        let vista = recursos::criar_vista(
            placa,
            &vk::ImageViewCreateInfo::default()
                .image(imagem.alca)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(FORMATO)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR)),
        )?;
        Ok(Self {
            tamanho,
            vista,
            imagem,
            _memoria: memoria,
            profundidade: Profundidade::criar(placa, tamanho)?,
            leitura: Tampao::criar(
                placa,
                contar_bytes(tamanho),
                vk::BufferUsageFlags::TRANSFER_DST,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?,
        })
    }
}

fn contar_bytes(tamanho: vk::Extent2D) -> usize {
    (tamanho.width * tamanho.height * 4) as usize
}

impl Bancada {
    /// A janela só serve para escolher a mesma placa que o jogo escolhe. Pode ficar
    /// escondida.
    pub fn criar(janela: &Arc<Window>) -> Resultado<Self> {
        let instancia = Rc::new(Instancia::criar(janela.display_handle()?.as_raw())?);
        let superficie = Superficie::criar(&instancia, Arc::clone(janela))?;
        let placa = Rc::new(Placa::escolher(&instancia, &superficie)?);
        let texturas = Texturas::criar(&placa)?;
        let (mapas, memoria_dos_mapas) = criar_mapas(&placa)?;
        let vista = |tipo, primeira, quantas| {
            recursos::criar_vista(
                &placa,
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
            &placa,
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                .compare_enable(true)
                .compare_op(vk::CompareOp::LESS_OR_EQUAL),
        )?;
        let sol = Tampao::criar(
            &placa,
            size_of::<Sol>(),
            vk::BufferUsageFlags::UNIFORM_BUFFER,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let (formato_do_conjunto, reserva_de_conjuntos, conjunto) =
            criar_conjunto(&placa, &sol, vista_de_todos.alca, comparador.alca)?;

        let conjuntos = [texturas.formato_do_conjunto.alca, formato_do_conjunto.alca];
        let faixas = [vk::PushConstantRange::default()
            .stage_flags(QUEM_LE_OS_DADOS)
            .size(size_of::<Dados>() as u32)];
        let entrada = recursos::criar_entrada(
            &placa,
            &vk::PipelineLayoutCreateInfo::default()
                .set_layouts(&conjuntos)
                .push_constant_ranges(&faixas),
        )?;
        let receitas = SHADERS
            .iter()
            .map(|shader| {
                Ok(Receitas {
                    blocos: montar_receita(&placa, entrada.alca, shader, Passada::Blocos)?,
                    ceu: montar_receita(&placa, entrada.alca, shader, Passada::Ceu)?,
                })
            })
            .collect::<Resultado<_>>()?;
        let da_sombra = montar_receita(&placa, entrada.alca, SHADERS[0], Passada::Sombra)?;

        let reserva = recursos::criar_reserva(&placa)?;
        let pedido = vk::CommandBufferAllocateInfo::default()
            .command_pool(reserva.alca)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        let do_relogio = vk::QueryPoolCreateInfo::default()
            .query_type(vk::QueryType::TIMESTAMP)
            .query_count(TEMPOS as u32);
        // SAFETY: a reserva acabou de ser criada nesta placa, e as outras chamadas só leem.
        let (comandos, relogio, dados, familias) = unsafe {
            (
                placa.api.allocate_command_buffers(&pedido)?[0],
                placa.api.create_query_pool(&do_relogio, None)?,
                instancia.api.get_physical_device_properties(placa.fisica),
                instancia
                    .api
                    .get_physical_device_queue_family_properties(placa.fisica),
            )
        };
        if familias[placa.familia as usize].timestamp_valid_bits < 64 {
            return Err(
                "a placa de vídeo não cronometra com precisão, e a conta daria a volta".into(),
            );
        }
        let bancada = Self {
            alvo: Alvo::criar(&placa, 1920, 1080)?,
            hoje: Blocos::criar(&placa, FORMATO, &texturas)?,
            receitas,
            da_sombra,
            entrada,
            conjunto,
            _reserva_de_conjuntos: reserva_de_conjuntos,
            _formato_do_conjunto: formato_do_conjunto,
            _comparador: comparador,
            vistas,
            _vista_de_todos: vista_de_todos,
            mapas,
            _memoria_dos_mapas: memoria_dos_mapas,
            sol,
            texturas,
            relogio,
            nanossegundos_por_conta: f64::from(dados.limits.timestamp_period),
            comandos,
            reserva,
            terminou: recursos::criar_cerca(&placa)?,
            placa,
            _superficie: superficie,
        };
        // As variantes sem sombra não desenham os mapas, mas o shader delas ainda os cita.
        enviar_e_esperar(&bancada.placa, |comandos| {
            // SAFETY: os comandos estão sendo gravados, e ninguém usa os mapas ainda.
            unsafe {
                bancada.mudar_mapas(comandos, Uso::Desenhar);
                bancada.mudar_mapas(comandos, Uso::Ler);
            }
        })?;
        Ok(bancada)
    }

    pub fn descrever_placa(&self) -> String {
        // SAFETY: a placa existe, e a chamada só lê.
        let dados = unsafe {
            self.placa
                .instancia
                .api
                .get_physical_device_properties(self.placa.fisica)
        };
        let nome = dados.device_name_as_c_str().unwrap_or(c"sem nome");
        nome.to_string_lossy().into_owned()
    }

    pub fn mudar_tamanho(&mut self, largura: u32, altura: u32) -> Resultado<()> {
        self.placa.esperar_parar()?;
        self.alvo = Alvo::criar(&self.placa, largura, altura)?;
        Ok(())
    }

    pub fn guardar(&self, faces: &[Retangulo], quinas: &[FaceComQuinas]) -> Resultado<Faces> {
        Ok(Faces {
            de_hoje: Terreno::criar(&self.placa, faces)?,
            com_quinas: Terreno::criar(&self.placa, quinas)?,
        })
    }

    /// Desenha um quadro, espera a placa terminar e devolve os tempos dela.
    pub fn desenhar(&self, faces: &Faces, pedido: &Pedido) -> Resultado<Tempos> {
        let sol = self.calcular_sol(pedido);
        // SAFETY: `Sol` só tem números de 32 bits, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts((&raw const sol).cast(), size_of::<Sol>()) };
        self.sol.escrever(&self.placa, bytes)?;
        let inicio = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let api = &self.placa.api;
        let mut contas = [0_u64; TEMPOS];
        // SAFETY: o quadro anterior já terminou, porque esta função espera por ele.
        unsafe {
            api.reset_command_pool(self.reserva.alca, vk::CommandPoolResetFlags::empty())?;
            api.begin_command_buffer(self.comandos, &inicio)?;
            api.cmd_reset_query_pool(self.comandos, self.relogio, 0, TEMPOS as u32);
            self.gravar(faces, pedido);
            api.end_command_buffer(self.comandos)?;
            let lista = [vk::CommandBufferSubmitInfo::default().command_buffer(self.comandos)];
            let envio = vk::SubmitInfo2::default().command_buffer_infos(&lista);
            api.reset_fences(&[self.terminou.alca])?;
            api.queue_submit2(self.placa.fila, &[envio], self.terminou.alca)?;
            api.wait_for_fences(&[self.terminou.alca], true, u64::MAX)?;
            api.get_query_pool_results(
                self.relogio,
                0,
                &mut contas,
                vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
            )?;
        }
        let medir = |depois: usize| {
            (contas[depois] - contas[depois - 1]) as f64 * self.nanossegundos_por_conta / 1e6
        };
        Ok(Tempos {
            mapas: std::array::from_fn(|mapa| medir(mapa + 1)),
            desenho: medir(TEMPOS - 1),
        })
    }

    /// A última imagem desenhada, em vermelho, verde e azul.
    pub fn fotografar(&self) -> Resultado<Vec<u8>> {
        let copia = [vk::BufferImageCopy::default()
            .image_subresource(
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .layer_count(1),
            )
            .image_extent(self.alvo.tamanho.into())];
        enviar_e_esperar(&self.placa, |comandos| {
            // SAFETY: `gravar` deixou a imagem pronta para ser copiada.
            unsafe {
                self.placa.api.cmd_copy_image_to_buffer(
                    comandos,
                    self.alvo.imagem.alca,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    self.alvo.leitura.alca.alca,
                    &copia,
                );
            }
        })?;
        let bytes = self
            .alvo
            .leitura
            .ler(&self.placa, contar_bytes(self.alvo.tamanho))?;
        Ok(bytes
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|[azul, verde, vermelho, _]| [*vermelho, *verde, *azul])
            .collect())
    }

    fn calcular_sol(&self, pedido: &Pedido) -> Sol {
        let direcao = pedido.sol.normalize();
        let lado = DVec3::Y.cross(direcao).normalize();
        let cima = direcao.cross(lado);
        let no_papel = [lado, cima].map(|eixo| pedido.olhos.dot(eixo));
        let guardar = |eixo: DVec3| eixo.as_vec3().extend(0.0).to_array();
        Sol {
            volta: pedido.visao.inverse().to_cols_array(),
            direcao: guardar(direcao),
            lado: guardar(lado),
            cima: guardar(cima),
            mapas: RAIOS.map(|raio| {
                let pixel = 2.0 * raio / f64::from(LADO_DO_MAPA);
                // O mapa anda de pixel em pixel. Sem isto, a borda da sombra tremeria
                // enquanto o jogador anda.
                let [x, y] = no_papel.map(|lugar| (lugar - (lugar / pixel).floor() * pixel) as f32);
                [x, y, (1.0 / raio) as f32, pixel as f32]
            }),
        }
    }

    /// Precisa ser chamada entre o começo e o fim da gravação dos comandos.
    unsafe fn gravar(&self, faces: &Faces, pedido: &Pedido) {
        let partes = pedido.variante.map(|variante| VARIANTES[variante].1);
        let tem_sombra = partes.is_some_and(|partes| partes[1]);
        // SAFETY: quem chama garante que os comandos estão sendo gravados.
        unsafe {
            self.marcar(0);
            // Sem sombra, nem a troca de uso dos mapas pode entrar na conta.
            if tem_sombra {
                self.mudar_mapas(self.comandos, Uso::Desenhar);
            }
            for mapa in 0..MAPAS {
                if tem_sombra {
                    self.desenhar_mapa(faces, pedido, mapa);
                    if mapa == MAPAS - 1 {
                        self.mudar_mapas(self.comandos, Uso::Ler);
                    }
                }
                self.marcar(mapa as u32 + 1);
            }
            self.comecar_desenho();
            match pedido.variante {
                None => self.hoje.desenhar(
                    self.comandos,
                    self.alvo.tamanho,
                    pedido.visao,
                    &Cena {
                        olhos: pedido.olhos,
                        terreno: &faces.de_hoje,
                        texturas: &self.texturas,
                    },
                ),
                Some(variante) => self.desenhar_variante(faces, pedido, variante),
            }
            self.placa.api.cmd_end_rendering(self.comandos);
            self.marcar(TEMPOS as u32 - 1);
            self.liberar_para_copia();
        }
    }

    unsafe fn marcar(&self, qual: u32) {
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            self.placa.api.cmd_write_timestamp2(
                self.comandos,
                vk::PipelineStageFlags2::ALL_COMMANDS,
                self.relogio,
                qual,
            );
        }
    }

    unsafe fn desenhar_mapa(&self, faces: &Faces, pedido: &Pedido, mapa: usize) {
        let tamanho = vk::Extent2D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
        };
        let longe = vk::RenderingAttachmentInfo::default()
            .image_view(self.vistas[mapa].alca)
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
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            self.placa.api.cmd_begin_rendering(self.comandos, &desenho);
            self.preparar(self.da_sombra.alca, tamanho, pedido, mapa as i32);
            self.desenhar_faces(&faces.com_quinas);
            self.placa.api.cmd_end_rendering(self.comandos);
        }
    }

    unsafe fn comecar_desenho(&self) {
        let fundo = [vk::RenderingAttachmentInfo::default()
            .image_view(self.alvo.vista.alca)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(vk::ClearValue {
                color: vk::ClearColorValue { float32: CEU },
            })];
        let longe = vk::RenderingAttachmentInfo::default()
            .image_view(self.alvo.profundidade.vista.alca)
            .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE);
        let desenho = vk::RenderingInfo::default()
            .render_area(self.alvo.tamanho.into())
            .layer_count(1)
            .color_attachments(&fundo)
            .depth_attachment(&longe);
        let teste = vk::PipelineStageFlags2::EARLY_FRAGMENT_TESTS
            | vk::PipelineStageFlags2::LATE_FRAGMENT_TESTS;
        let grava = vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE;
        let barreiras = [
            vk::ImageMemoryBarrier2::default()
                .image(self.alvo.imagem.alca)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR))
                .dst_stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
                .dst_access_mask(vk::AccessFlags2::COLOR_ATTACHMENT_WRITE)
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
            vk::ImageMemoryBarrier2::default()
                .image(self.alvo.profundidade.imagem.alca)
                .subresource_range(imagem_inteira(vk::ImageAspectFlags::DEPTH))
                .src_stage_mask(teste)
                .src_access_mask(grava)
                .dst_stage_mask(teste)
                .dst_access_mask(grava | vk::AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ)
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL),
        ];
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            self.por_barreiras(self.comandos, &barreiras);
            self.placa.api.cmd_begin_rendering(self.comandos, &desenho);
        }
    }

    unsafe fn desenhar_variante(&self, faces: &Faces, pedido: &Pedido, variante: usize) {
        let receitas = &self.receitas[variante];
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            self.preparar(receitas.blocos.alca, self.alvo.tamanho, pedido, 0);
            self.desenhar_faces(&faces.com_quinas);
            // O céu vem por último, para só pintar o que os blocos não taparam.
            if VARIANTES[variante].1[3] {
                self.preparar(receitas.ceu.alca, self.alvo.tamanho, pedido, 0);
                self.placa.api.cmd_draw(self.comandos, 3, 1, 0, 0);
            }
        }
    }

    unsafe fn preparar(
        &self,
        receita: vk::Pipeline,
        tamanho: vk::Extent2D,
        pedido: &Pedido,
        mapa: i32,
    ) {
        let api = &self.placa.api;
        let area = vk::Viewport::default()
            .width(tamanho.width as f32)
            .height(tamanho.height as f32)
            .max_depth(1.0);
        let bloco = pedido.olhos.floor();
        let dados = Dados {
            visao: pedido.visao.to_cols_array(),
            ceu: CEU,
            bloco: bloco.as_ivec3().extend(mapa).to_array(),
            sobra: (pedido.olhos - bloco).as_vec3().extend(0.0).to_array(),
        };
        // SAFETY: vale a garantia de `gravar`. `Dados` só tem números de 32 bits.
        unsafe {
            api.cmd_bind_pipeline(self.comandos, vk::PipelineBindPoint::GRAPHICS, receita);
            api.cmd_set_viewport(self.comandos, 0, &[area]);
            api.cmd_set_scissor(self.comandos, 0, &[tamanho.into()]);
            api.cmd_bind_descriptor_sets(
                self.comandos,
                vk::PipelineBindPoint::GRAPHICS,
                self.entrada.alca,
                0,
                &[self.texturas.conjunto, self.conjunto],
                &[],
            );
            let bytes = slice::from_raw_parts((&raw const dados).cast(), size_of::<Dados>());
            api.cmd_push_constants(self.comandos, self.entrada.alca, QUEM_LE_OS_DADOS, 0, bytes);
        }
    }

    unsafe fn desenhar_faces(&self, terreno: &Terreno) {
        let api = &self.placa.api;
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            api.cmd_bind_vertex_buffers(self.comandos, 0, &[terreno.faces.alca.alca], &[0]);
            api.cmd_draw(self.comandos, 6, terreno.quantas, 0, 0);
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
            )
            // O que estava nos mapas nunca é aproveitado.
            .old_layout(vk::ImageLayout::UNDEFINED);
        let barreira = match uso {
            Uso::Desenhar => barreira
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
        };
        // SAFETY: vale a garantia de `gravar`.
        unsafe { self.por_barreiras(comandos, &[barreira]) };
    }

    unsafe fn liberar_para_copia(&self) {
        let barreira = vk::ImageMemoryBarrier2::default()
            .image(self.alvo.imagem.alca)
            .subresource_range(imagem_inteira(vk::ImageAspectFlags::COLOR))
            .src_stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
            .src_access_mask(vk::AccessFlags2::COLOR_ATTACHMENT_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags2::COPY)
            .dst_access_mask(vk::AccessFlags2::TRANSFER_READ)
            .old_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL);
        // SAFETY: vale a garantia de `gravar`.
        unsafe { self.por_barreiras(self.comandos, &[barreira]) };
    }

    unsafe fn por_barreiras(
        &self,
        comandos: vk::CommandBuffer,
        barreiras: &[vk::ImageMemoryBarrier2<'_>],
    ) {
        let pedido = vk::DependencyInfo::default().image_memory_barriers(barreiras);
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            self.placa.api.cmd_pipeline_barrier2(comandos, &pedido);
        }
    }
}

impl Drop for Bancada {
    fn drop(&mut self) {
        if let Err(erro) = self.placa.esperar_parar() {
            eprintln!("A placa de vídeo não terminou a medição: {erro}.");
        }
        // SAFETY: a placa parou, e só a bancada usa este relógio.
        unsafe { self.placa.api.destroy_query_pool(self.relogio, None) };
    }
}

fn criar_mapas(placa: &Rc<Placa>) -> Resultado<(Recurso<vk::Image>, Recurso<vk::DeviceMemory>)> {
    let descricao = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(profundidade::FORMATO)
        .extent(vk::Extent3D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(MAPAS as u32)
        .samples(vk::SampleCountFlags::TYPE_1)
        .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED);
    memoria::criar_imagem(placa, &descricao)
}

type Conjunto = (
    Recurso<vk::DescriptorSetLayout>,
    Recurso<vk::DescriptorPool>,
    vk::DescriptorSet,
);

fn criar_conjunto(
    placa: &Rc<Placa>,
    sol: &Tampao,
    mapas: vk::ImageView,
    comparador: vk::Sampler,
) -> Resultado<Conjunto> {
    let tipos = [
        vk::DescriptorType::UNIFORM_BUFFER,
        vk::DescriptorType::SAMPLED_IMAGE,
        vk::DescriptorType::SAMPLER,
    ];
    let mut lugar = 0;
    let lugares = tipos.map(|tipo| {
        let descricao = vk::DescriptorSetLayoutBinding::default()
            .binding(lugar)
            .descriptor_type(tipo)
            .descriptor_count(1)
            .stage_flags(QUEM_LE_OS_DADOS);
        lugar += 1;
        descricao
    });
    let formato = recursos::criar_formato_do_conjunto(
        placa,
        &vk::DescriptorSetLayoutCreateInfo::default().bindings(&lugares),
    )?;
    let tamanhos = tipos.map(|tipo| {
        vk::DescriptorPoolSize::default()
            .ty(tipo)
            .descriptor_count(1)
    });
    let reserva = recursos::criar_reserva_de_conjuntos(
        placa,
        &vk::DescriptorPoolCreateInfo::default()
            .max_sets(1)
            .pool_sizes(&tamanhos),
    )?;
    let formatos = [formato.alca];
    let pedido = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(reserva.alca)
        .set_layouts(&formatos);
    // SAFETY: a reserva tem lugar para um conjunto deste formato.
    let conjunto = unsafe { placa.api.allocate_descriptor_sets(&pedido)?[0] };
    let numeros = [vk::DescriptorBufferInfo::default()
        .buffer(sol.alca.alca)
        .range(vk::WHOLE_SIZE)];
    let imagens = [vk::DescriptorImageInfo::default()
        .image_view(mapas)
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let leitores = [vk::DescriptorImageInfo::default().sampler(comparador)];
    let escrever = |lugar: usize| {
        vk::WriteDescriptorSet::default()
            .dst_set(conjunto)
            .dst_binding(lugar as u32)
            .descriptor_type(tipos[lugar])
    };
    let escritas = [
        escrever(0).buffer_info(&numeros),
        escrever(1).image_info(&imagens),
        escrever(2).image_info(&leitores),
    ];
    // SAFETY: a placa ainda não usou este conjunto.
    unsafe { placa.api.update_descriptor_sets(&escritas, &[]) };
    Ok((formato, reserva, conjunto))
}

#[derive(Clone, Copy)]
enum Uso {
    Desenhar,
    Ler,
}

#[derive(Clone, Copy, PartialEq)]
enum Passada {
    Blocos,
    Ceu,
    Sombra,
}

fn montar_receita(
    placa: &Rc<Placa>,
    entrada: vk::PipelineLayout,
    shader: &[u8],
    passada: Passada,
) -> Resultado<Recurso<vk::Pipeline>> {
    let shader = recursos::criar_shader(placa, &read_spv(&mut Cursor::new(shader))?)?;
    let etapa = |quando, nome| {
        vk::PipelineShaderStageCreateInfo::default()
            .stage(quando)
            .module(shader.alca)
            .name(nome)
    };
    let (vertice, fragmento) = (vk::ShaderStageFlags::VERTEX, vk::ShaderStageFlags::FRAGMENT);
    let etapas = match passada {
        Passada::Blocos => vec![etapa(vertice, c"posicionar"), etapa(fragmento, c"pintar")],
        Passada::Ceu => vec![
            etapa(vertice, c"posicionar_ceu"),
            etapa(fragmento, c"pintar_ceu"),
        ],
        Passada::Sombra => vec![etapa(vertice, c"posicionar_sombra")],
    };
    let leitura = [vk::VertexInputBindingDescription::default()
        .stride(size_of::<FaceComQuinas>() as u32)
        .input_rate(vk::VertexInputRate::INSTANCE)];
    let campo = |lugar, formato, inicio: usize| {
        vk::VertexInputAttributeDescription::default()
            .location(lugar)
            .format(formato)
            .offset(inicio as u32)
    };
    let campos = [
        campo(0, vk::Format::R32G32B32_SINT, offset_of!(Retangulo, canto)),
        campo(1, vk::Format::R32G32_SINT, offset_of!(Retangulo, tamanho)),
        // A direção e a textura terminam a face, e as quinas vêm logo depois.
        campo(
            2,
            vk::Format::R32G32B32_UINT,
            offset_of!(Retangulo, direcao),
        ),
    ];
    let mut cantos = vk::PipelineVertexInputStateCreateInfo::default();
    if passada != Passada::Ceu {
        cantos = cantos
            .vertex_binding_descriptions(&leitura)
            .vertex_attribute_descriptions(&campos);
    }
    let montagem = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let area = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);
    let preenchimento = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
    let amostras = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let distancia = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(passada != Passada::Ceu)
        .depth_compare_op(match passada {
            Passada::Blocos => vk::CompareOp::GREATER,
            Passada::Ceu => vk::CompareOp::EQUAL,
            Passada::Sombra => vk::CompareOp::LESS,
        });
    let canais = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let formatos = [FORMATO];
    let mut mistura = vk::PipelineColorBlendStateCreateInfo::default();
    let mut destino =
        vk::PipelineRenderingCreateInfo::default().depth_attachment_format(profundidade::FORMATO);
    if passada != Passada::Sombra {
        mistura = mistura.attachments(&canais);
        destino = destino.color_attachment_formats(&formatos);
    }
    let muda_na_hora = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dinamico = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&muda_na_hora);
    let descricao = vk::GraphicsPipelineCreateInfo::default()
        .stages(&etapas)
        .vertex_input_state(&cantos)
        .input_assembly_state(&montagem)
        .viewport_state(&area)
        .rasterization_state(&preenchimento)
        .multisample_state(&amostras)
        .depth_stencil_state(&distancia)
        .color_blend_state(&mistura)
        .dynamic_state(&dinamico)
        .layout(entrada)
        .push_next(&mut destino);
    recursos::criar_receita(placa, &descricao)
}
