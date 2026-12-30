//! O terreno com sombra nas quinas, sombra do sol e cor. Cada parte liga e desliga sozinha.

mod ar;
mod mapas;
mod pecas;
mod silhueta;
mod sol;
mod sombras;

use std::{rc::Rc, slice};

use ash::vk;

use super::{
    abrigo::Abrigo,
    cadeia::imagem_inteira,
    envio::enviar_e_esperar,
    memoria::Tampao,
    placa::Placa,
    receita::{self, QUEM_LE_OS_DADOS},
    recursos::{self, Recurso},
    terreno::Terreno,
    texturas::Texturas,
};
use crate::{Resultado, partes::Partes, vulto::CAIXAS};
use ar::Ar;
pub use ar::COLUNAS as COLUNAS_DO_AR;
use mapas::Uso;
use pecas::{FORMATO_DOS_MAPAS, Passada, criar_formato, criar_mapas, criar_quadro, criar_reserva};
pub use sol::Vista;
use sol::{Sol, calcular_sol};
pub use sombras::LADO_DO_MAPA;
use sombras::{CAMADAS, Lugar};

/// A cor do céu sem as cores do dia, em valores lineares.
pub const CEU: [f32; 4] = [0.27, 0.50, 0.74, 1.0];

/// Cada face tem dois triângulos.
const PONTOS_DA_FACE: u32 = 6;
const PONTOS_DA_CAIXA: u32 = 6 * PONTOS_DA_FACE;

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
    do_corpo: Vec<Recurso<vk::Pipeline>>,
    /// Sem os fachos e com eles.
    do_ceu: [Recurso<vk::Pipeline>; 2],
    da_sombra: Recurso<vk::Pipeline>,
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
    /// texturas e o abrigo precisam durar mais que a luz.
    pub fn criar(
        placa: &Rc<Placa>,
        formato: vk::Format,
        (texturas, abrigo): (&Texturas, &Abrigo),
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
                    (&ar, abrigo),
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
        let montar_todas = |passada| {
            let receitas = SHADERS.iter().map(|shader| montar(shader, passada));
            receitas.collect::<Resultado<Vec<_>>>()
        };
        let luz = Self {
            formato,
            receitas: montar_todas(Passada::Blocos)?,
            do_corpo: montar_todas(Passada::Corpo)?,
            do_ceu: [
                montar(SHADERS[0], Passada::Ceu)?,
                montar(SHADERS[Partes::TODAS.numero()], Passada::Ceu)?,
            ],
            da_sombra: montar(SHADERS[0], Passada::Sombra)?,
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
            let (sombra, lugares) = sombras::calcular(vista.olhos, pedido);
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
            // O corpo está perto da câmera e esconde o que vem depois.
            if vista.vulto.is_some_and(|vulto| vulto.aparece) {
                let do_corpo = self.do_corpo[vista.partes.numero()].alca;
                self.ligar(comandos, do_corpo, quadro, tamanho, vista, 0);
                self.placa
                    .api
                    .cmd_draw(comandos, PONTOS_DA_CAIXA, CAIXAS as u32, 0, 0);
            }
            self.ligar(comandos, receita, quadro, tamanho, vista, 0);
            self.ligar_faces(comandos, faces);
            // Desenhar o morro primeiro poupa a conta da luz no chão que ele esconde.
            for camada in faces.de_perto(vista.olhos.y.floor() as i32) {
                self.placa.api.cmd_draw(
                    comandos,
                    PONTOS_DA_FACE,
                    camada.quantas,
                    0,
                    camada.primeira,
                );
            }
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
        let dados = Dados {
            visao: vista.visao.to_cols_array(),
            ceu: CEU,
            bloco: bloco.as_ivec3().extend(camada as i32).to_array(),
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

    unsafe fn ligar_faces(&self, comandos: vk::CommandBuffer, faces: &Terreno) {
        let api = &self.placa.api;
        // SAFETY: vale a garantia de `desenhar`.
        unsafe {
            api.cmd_bind_vertex_buffers(comandos, 0, &[faces.faces.alca.alca], &[0]);
        }
    }
}
