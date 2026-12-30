//! A bancada que mede a luz. Desenha fora da tela, e a própria placa cronometra cada passada.

use std::{rc::Rc, sync::Arc};

use ash::vk;
use winit::{raw_window_handle::HasDisplayHandle, window::Window};

pub use super::luz::{LADO_DO_MAPA, MAPAS, Vista};
use super::{
    Cena,
    blocos::{Blocos, CEU},
    cadeia::imagem_inteira,
    envio::enviar_e_esperar,
    instancia::Instancia,
    luz::Luz,
    memoria::{self, Tampao},
    placa::Placa,
    profundidade::Profundidade,
    recursos::{self, Recurso},
    superficie::Superficie,
    terreno::Terreno,
    texturas::Texturas,
};
use crate::{Resultado, malha::Retangulo, quinas::FaceComQuinas};

const FORMATO: vk::Format = vk::Format::B8G8R8A8_SRGB;

/// Um tempo no começo, um depois de cada mapa e um depois do desenho.
const TEMPOS: usize = MAPAS + 2;

/// Em milissegundos, medidos pela placa.
#[derive(Clone, Copy, Debug)]
pub struct Tempos {
    pub mapas: [f64; MAPAS],
    pub desenho: f64,
}

/// As mesmas faces, como o jogo guardava antes e com a luz dos cantos.
pub struct Faces {
    de_antes: Terreno,
    com_quinas: Terreno,
}

/// A ordem dos campos é a ordem de destruir.
pub struct Bancada {
    alvo: Alvo,
    sem_luz: Blocos,
    luz: Luz,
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
        let reserva = recursos::criar_reserva(&placa)?;
        let pedido = vk::CommandBufferAllocateInfo::default()
            .command_pool(reserva.alca)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);
        // SAFETY: a placa veio desta instância, e as duas chamadas só leem.
        let (dados, familias) = unsafe {
            (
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
        let alvo = Alvo::criar(&placa, 1920, 1080)?;
        let sem_luz = Blocos::criar(&placa, FORMATO, &texturas)?;
        let luz = Luz::criar(&placa, FORMATO, &texturas, 1)?;
        let terminou = recursos::criar_cerca(&placa)?;
        let do_relogio = vk::QueryPoolCreateInfo::default()
            .query_type(vk::QueryType::TIMESTAMP)
            .query_count(TEMPOS as u32);
        // SAFETY: a reserva acabou de ser criada nesta placa.
        let (comandos, relogio) = unsafe {
            (
                placa.api.allocate_command_buffers(&pedido)?[0],
                placa.api.create_query_pool(&do_relogio, None)?,
            )
        };
        Ok(Self {
            alvo,
            sem_luz,
            luz,
            texturas,
            relogio,
            nanossegundos_por_conta: f64::from(dados.limits.timestamp_period),
            comandos,
            reserva,
            terminou,
            placa,
            _superficie: superficie,
        })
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
            de_antes: Terreno::criar(&self.placa, faces)?,
            com_quinas: Terreno::criar(&self.placa, quinas)?,
        })
    }

    /// Desenha um quadro, espera a placa terminar e devolve os tempos dela.
    pub fn desenhar(&self, faces: &Faces, vista: &Vista) -> Resultado<Tempos> {
        self.luz.preparar(0, vista)?;
        let inicio = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        let api = &self.placa.api;
        let mut contas = [0_u64; TEMPOS];
        // SAFETY: o quadro anterior já terminou, porque esta função espera por ele.
        unsafe {
            api.reset_command_pool(self.reserva.alca, vk::CommandPoolResetFlags::empty())?;
            api.begin_command_buffer(self.comandos, &inicio)?;
            api.cmd_reset_query_pool(self.comandos, self.relogio, 0, TEMPOS as u32);
            self.gravar(faces, vista);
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

    /// Precisa ser chamada entre o começo e o fim da gravação dos comandos.
    unsafe fn gravar(&self, faces: &Faces, vista: &Vista) {
        let (comandos, tamanho) = (self.comandos, self.alvo.tamanho);
        // SAFETY: quem chama garante que os comandos estão sendo gravados.
        let marcar = |qual| unsafe { self.marcar(qual) };
        marcar(0);
        // SAFETY: vale a garantia desta função.
        unsafe {
            if vista.partes.sombra {
                self.luz
                    .desenhar_mapas(comandos, 0, vista, &faces.com_quinas, |mapa| {
                        marcar(mapa as u32 + 1);
                    });
            } else {
                (1..=MAPAS as u32).for_each(marcar);
            }
            self.comecar_desenho();
            if vista.partes.tem_alguma() {
                self.luz
                    .desenhar(comandos, 0, tamanho, vista, &faces.com_quinas);
            } else {
                let cena = Cena {
                    olhos: vista.olhos,
                    terreno: &faces.de_antes,
                    texturas: &self.texturas,
                };
                self.sem_luz.desenhar(comandos, tamanho, vista.visao, &cena);
            }
            self.placa.api.cmd_end_rendering(comandos);
            marcar(TEMPOS as u32 - 1);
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
            self.por_barreiras(&barreiras);
            self.placa.api.cmd_begin_rendering(self.comandos, &desenho);
        }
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
        unsafe { self.por_barreiras(&[barreira]) };
    }

    unsafe fn por_barreiras(&self, barreiras: &[vk::ImageMemoryBarrier2<'_>]) {
        let pedido = vk::DependencyInfo::default().image_memory_barriers(barreiras);
        // SAFETY: vale a garantia de `gravar`.
        unsafe {
            self.placa.api.cmd_pipeline_barrier2(self.comandos, &pedido);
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
