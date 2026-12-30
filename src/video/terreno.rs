use std::{rc::Rc, slice};

use ash::vk;

use super::{envio::enviar_e_esperar, memoria::Tampao, placa::Placa};
use crate::{Resultado, malha::Retangulo};

/// As faces do mundo, guardadas na placa de vídeo.
pub struct Terreno {
    pub faces: Tampao,
    pub quantas: u32,
    camadas: Vec<Camada>,
}

/// Um trecho contínuo do mesmo tampão de faces.
#[derive(Clone, Copy)]
pub struct Camada {
    altura: i32,
    pub primeira: u32,
    pub quantas: u32,
}

/// Agrupa uma vez, antes de enviar à placa. A ordem dentro de cada altura precisa ser
/// estável porque o chão de fora se sobrepõe à beira do terreno.
fn agrupar(faces: &mut [Retangulo]) -> Vec<Camada> {
    faces.sort_by_key(|face| face.canto[1]);
    let mut primeira = 0;
    let mut camadas = Vec::new();
    for grupo in faces.chunk_by(|a, b| a.canto[1] == b.canto[1]) {
        let quantas = grupo.len() as u32;
        camadas.push(Camada {
            altura: grupo[0].canto[1],
            primeira,
            quantas,
        });
        primeira += quantas;
    }
    camadas
}

/// Começa na altura dos olhos e avança para cima e para baixo sem ordenar outra vez.
fn por_distancia(camadas: &[Camada], altura: i32) -> impl Iterator<Item = &Camada> {
    let meio = camadas.partition_point(|c| c.altura < altura);
    let mut abaixo = camadas[..meio].iter().rev().peekable();
    let mut acima = camadas[meio..].iter().peekable();
    std::iter::from_fn(move || match (abaixo.peek(), acima.peek()) {
        (Some(a), Some(b)) if a.altura.abs_diff(altura) <= b.altura.abs_diff(altura) => {
            abaixo.next()
        }
        (_, Some(_)) => acima.next(),
        _ => abaixo.next(),
    })
}

impl Terreno {
    pub fn criar(placa: &Rc<Placa>, faces: &[Retangulo]) -> Resultado<Self> {
        let mut ordenadas = faces.to_vec();
        let camadas = agrupar(&mut ordenadas);
        let faces = ordenadas.as_slice();
        // SAFETY: `Retangulo` só tem números inteiros, sem espaço vazio entre eles.
        let bytes = unsafe { slice::from_raw_parts(faces.as_ptr().cast(), size_of_val(faces)) };
        let origem = Tampao::criar_com(placa, bytes)?;
        let destino = Tampao::criar(
            placa,
            bytes.len(),
            vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::VERTEX_BUFFER,
            vk::MemoryPropertyFlags::DEVICE_LOCAL,
        )?;
        let (_, faces_na_placa) =
            enviar_e_esperar(placa, (origem, destino), |comandos, (origem, destino)| {
                let tudo = [vk::BufferCopy::default().size(bytes.len() as u64)];
                // SAFETY: os dois lados têm o mesmo tamanho. Esperar a placa parar, logo
                // depois, garante que a cópia termina antes do primeiro desenho.
                unsafe {
                    placa
                        .api
                        .cmd_copy_buffer(comandos, origem.alca.alca, destino.alca.alca, &tudo);
                }
            })?;
        Ok(Self {
            faces: faces_na_placa,
            quantas: faces.len() as u32,
            camadas,
        })
    }

    /// As camadas mais perto dos olhos tendem a tapar as mais distantes.
    pub fn de_perto(&self, altura: i32) -> impl Iterator<Item = &Camada> {
        por_distancia(&self.camadas, altura)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{malha, terreno};

    #[test]
    fn o_topo_do_morro_vem_antes_do_chao_e_a_emenda_nao_muda() {
        let mut faces = malha::montar(&terreno::montar());
        let antes = faces.clone();
        let camadas = agrupar(&mut faces);
        let topo = por_distancia(&camadas, 10).next().unwrap();
        assert_eq!(topo.altura, 10);
        for altura in [-5, 0, 1, 4, 10, 40] {
            let ordem = por_distancia(&camadas, altura);
            let pronta: Vec<_> = ordem
                .flat_map(|c| {
                    let fim = c.primeira + c.quantas;
                    &faces[c.primeira as usize..fim as usize]
                })
                .copied()
                .collect();
            let mut esperada = antes.clone();
            // Em um empate, a camada mais baixa vem primeiro.
            esperada.sort_by_key(|f| (f.canto[1].abs_diff(altura), f.canto[1]));
            assert!(pronta == esperada, "olhos na altura {altura}");
        }
    }
}
