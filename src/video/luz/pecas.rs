//! O que a luz cria uma vez só: os mapas de sombra, os conjuntos e as receitas.

use std::{mem::offset_of, rc::Rc};

use ash::vk;

use super::{
    PorQuadro, Sol,
    ar::Ar,
    sombras::{CAMADAS, LADO_DO_MAPA},
};
use crate::{
    Resultado,
    malha::Retangulo,
    video::{
        abrigo::Abrigo,
        memoria::{self, Tampao},
        placa::Placa,
        profundidade,
        receita::{self, Pedido, QUEM_LE_OS_DADOS},
        recursos::{self, Recurso},
    },
};

/// Toda placa com Vulkan aceita este formato, que ocupa a metade do da tela. Com 512 blocos
/// de fundo, cada passo dele é menor que um centésimo de bloco.
pub const FORMATO_DOS_MAPAS: vk::Format = vk::Format::D16_UNORM;

pub fn criar_mapas(
    placa: &Rc<Placa>,
) -> Resultado<(Recurso<vk::Image>, Recurso<vk::DeviceMemory>)> {
    let descricao = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(FORMATO_DOS_MAPAS)
        .extent(vk::Extent3D {
            width: LADO_DO_MAPA,
            height: LADO_DO_MAPA,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(CAMADAS as u32)
        .samples(vk::SampleCountFlags::TYPE_1)
        .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED);
    memoria::criar_imagem(placa, &descricao)
}

/// O sol, os mapas e o jeito de comparar com eles, o ar já medido, o jeito de ler ele, o lugar
/// onde a conta escreve, o abrigo e o jeito de ler ele. Na ordem dos shaders.
const TIPOS: [vk::DescriptorType; 8] = [
    vk::DescriptorType::UNIFORM_BUFFER,
    vk::DescriptorType::SAMPLED_IMAGE,
    vk::DescriptorType::SAMPLER,
    vk::DescriptorType::SAMPLED_IMAGE,
    vk::DescriptorType::SAMPLER,
    vk::DescriptorType::STORAGE_IMAGE,
    vk::DescriptorType::SAMPLED_IMAGE,
    vk::DescriptorType::SAMPLER,
];

pub fn criar_formato(placa: &Rc<Placa>) -> Resultado<Recurso<vk::DescriptorSetLayout>> {
    let mut lugar = 0;
    let lugares = TIPOS.map(|tipo| {
        let descricao = vk::DescriptorSetLayoutBinding::default()
            .binding(lugar)
            .descriptor_type(tipo)
            .descriptor_count(1)
            .stage_flags(QUEM_LE_OS_DADOS | vk::ShaderStageFlags::COMPUTE);
        lugar += 1;
        descricao
    });
    recursos::criar_formato_do_conjunto(
        placa,
        &vk::DescriptorSetLayoutCreateInfo::default().bindings(&lugares),
    )
}

pub fn criar_reserva(placa: &Rc<Placa>, quadros: u32) -> Resultado<Recurso<vk::DescriptorPool>> {
    let tamanhos = TIPOS.map(|tipo| {
        vk::DescriptorPoolSize::default()
            .ty(tipo)
            .descriptor_count(quadros)
    });
    recursos::criar_reserva_de_conjuntos(
        placa,
        &vk::DescriptorPoolCreateInfo::default()
            .max_sets(quadros)
            .pool_sizes(&tamanhos),
    )
}

pub fn criar_quadro(
    placa: &Rc<Placa>,
    (formato, reserva): (
        &Recurso<vk::DescriptorSetLayout>,
        &Recurso<vk::DescriptorPool>,
    ),
    (mapas, comparador): (vk::ImageView, vk::Sampler),
    (ar, abrigo): (&Ar, &Abrigo),
) -> Resultado<PorQuadro> {
    let sol = Tampao::criar(
        placa,
        size_of::<Sol>(),
        vk::BufferUsageFlags::UNIFORM_BUFFER,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    let formatos = [formato.alca];
    let pedido = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(reserva.alca)
        .set_layouts(&formatos);
    // SAFETY: a reserva tem lugar para um conjunto por quadro.
    let conjunto = unsafe { placa.api.allocate_descriptor_sets(&pedido)?[0] };
    let numeros = [vk::DescriptorBufferInfo::default()
        .buffer(sol.alca.alca)
        .range(vk::WHOLE_SIZE)];
    let imagem = |vista, uso| {
        [vk::DescriptorImageInfo::default()
            .image_view(vista)
            .image_layout(uso)]
    };
    let mapas = imagem(mapas, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    let medido = imagem(ar.vista.alca, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    let a_medir = imagem(ar.vista.alca, vk::ImageLayout::GENERAL);
    let fechados = imagem(abrigo.vista.alca, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    let [comparador, leitor, do_abrigo] = [comparador, ar.leitor.alca, abrigo.leitor.alca]
        .map(|leitor| [vk::DescriptorImageInfo::default().sampler(leitor)]);
    let escrever = |lugar: usize| {
        vk::WriteDescriptorSet::default()
            .dst_set(conjunto)
            .dst_binding(lugar as u32)
            .descriptor_type(TIPOS[lugar])
    };
    let escritas = [
        escrever(0).buffer_info(&numeros),
        escrever(1).image_info(&mapas),
        escrever(2).image_info(&comparador),
        escrever(3).image_info(&medido),
        escrever(4).image_info(&leitor),
        escrever(5).image_info(&a_medir),
        escrever(6).image_info(&fechados),
        escrever(7).image_info(&do_abrigo),
    ];
    // SAFETY: a placa ainda não usou este conjunto.
    unsafe { placa.api.update_descriptor_sets(&escritas, &[]) };
    Ok(PorQuadro { conjunto, sol })
}

#[derive(Clone, Copy, PartialEq)]
pub enum Passada {
    Blocos,
    Corpo,
    Ceu,
    Sombra,
}

/// Qual lado das faces a placa pula. No papel do sol, a altura cresce para o lado contrário do da
/// tela, e a mesma face gira ao contrário. Guardar no mapa a face de trás faria a luz vazar nos
/// cantos.
pub fn escolher_corte(passada: Passada) -> vk::CullModeFlags {
    match passada {
        Passada::Blocos | Passada::Corpo => vk::CullModeFlags::BACK,
        Passada::Ceu => vk::CullModeFlags::NONE,
        Passada::Sombra => vk::CullModeFlags::FRONT,
    }
}

pub fn montar_receita(
    placa: &Rc<Placa>,
    entrada: vk::PipelineLayout,
    formato: vk::Format,
    shader: &[u8],
    passada: Passada,
) -> Resultado<Recurso<vk::Pipeline>> {
    let (vertice, fragmento, comparar) = match passada {
        // Mais perto é maior, como a câmera calcula.
        Passada::Blocos => (c"posicionar", c"pintar", vk::CompareOp::GREATER),
        Passada::Corpo => (c"posicionar_corpo", c"pintar_corpo", vk::CompareOp::GREATER),
        Passada::Ceu => (c"posicionar_ceu", c"pintar_ceu", vk::CompareOp::EQUAL),
        Passada::Sombra => (c"posicionar_sombra", c"", vk::CompareOp::LESS),
    };
    // A placa lê um retângulo por face, e o shader calcula os cantos dele.
    let leitura = [vk::VertexInputBindingDescription::default()
        .stride(size_of::<Retangulo>() as u32)
        .input_rate(vk::VertexInputRate::INSTANCE)];
    let campos = [
        (vk::Format::R32G32B32_SINT, offset_of!(Retangulo, canto)),
        (vk::Format::R32G32_SINT, offset_of!(Retangulo, tamanho)),
        // As quinas vêm logo depois da direção.
        (vk::Format::R8G8_UINT, offset_of!(Retangulo, direcao)),
        (vk::Format::R16_UINT, offset_of!(Retangulo, textura)),
    ];
    let mut lugar = 0;
    let campos = campos.map(|(formato, inicio)| {
        let campo = vk::VertexInputAttributeDescription::default()
            .location(lugar)
            .format(formato)
            .offset(inicio as u32);
        lugar += 1;
        campo
    });
    let le_faces = matches!(passada, Passada::Blocos | Passada::Sombra);
    let na_sombra = passada == Passada::Sombra;
    receita::montar(
        placa,
        &Pedido {
            formato: (!na_sombra).then_some(formato),
            formato_da_distancia: if na_sombra {
                FORMATO_DOS_MAPAS
            } else {
                profundidade::FORMATO
            },
            entrada,
            shader,
            vertice,
            fragmento,
            leitura: if le_faces { &leitura } else { &[] },
            campos: if le_faces { &campos } else { &[] },
            corte: escolher_corte(passada),
            distancia: vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(true)
                .depth_write_enable(passada != Passada::Ceu)
                .depth_compare_op(comparar),
            mistura: vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA),
        },
    )
}
