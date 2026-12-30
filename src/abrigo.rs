//! Diz onde o mundo é fechado, como em uma gruta. O jogo conhece os blocos, e assim a placa de
//! vídeo não precisa adivinhar pela sombra.

use std::thread;

use glam::{DVec3, IVec3};

use crate::mundo::{Bloco, MAIOR, MENOR, Mundo};

/// Para quantos lados do céu cada lugar olha, e até que distância, em blocos.
const LADOS: usize = 48;
const LONGE: f64 = 24.0;

/// Que parte do céu precisa estar tapada para um lugar começar a ser fechado, e para ser fechado
/// de vez. Debaixo de uma árvore ou de uma ponte, o céu aparece dos lados, e o lugar continua
/// aberto.
const COMECA: f32 = 0.86;
const TERMINA: f32 = 0.93;

/// Quantas vezes cada lugar faz a média com os vizinhos. Um vão entre dois troncos parece fechado
/// sozinho, mas em volta dele é aberto. Com três voltas, só um lugar grande continua fechado.
const VOLTAS: usize = 3;

/// Quanto cada lugar do mundo é fechado, de 0 a 255. Fora da área guardada, tudo é aberto.
pub struct Abrigo {
    /// Quantos blocos há em X, Y e Z. Os vizinhos em X ficam juntos, e os em Z, mais longe.
    pub tamanho: [u32; 3],
    pub lugares: Vec<u8>,
}

pub fn medir(mundo: &Mundo) -> Abrigo {
    let tamanho = MAIOR - MENOR;
    let raios = montar_raios();
    // O que está acima do bloco mais alto não tapa nada, e o raio pode parar ali.
    let teto = achar_teto(mundo);
    let medir_fatia = |z: i32| {
        (0..tamanho.y)
            .flat_map(|y| (0..tamanho.x).map(move |x| MENOR + IVec3::new(x, y, z)))
            .map(|lugar| (!mundo.tem_bloco(lugar)).then(|| medir_lugar(mundo, &raios, teto, lugar)))
            .collect::<Vec<_>>()
    };
    let nucleos = thread::available_parallelism().map_or(1, |quantos| quantos.get() as i32);
    let fatias: Vec<i32> = (0..tamanho.z).collect();
    let mut tapados: Vec<Option<f32>> = thread::scope(|contas| {
        let partes: Vec<_> = fatias
            .chunks((tamanho.z / nucleos).max(1) as usize)
            .map(|fatias| {
                contas.spawn(|| {
                    fatias
                        .iter()
                        .flat_map(|z| medir_fatia(*z))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        partes
            .into_iter()
            .flat_map(|parte| parte.join().expect("a conta não falha"))
            .collect()
    });
    for _ in 0..VOLTAS {
        tapados = (0..tapados.len())
            .map(|qual| juntar_vizinhos(&tapados, tamanho, qual))
            .collect();
    }
    let livres: Vec<_> = tapados.iter().map(|parte| parte.map(fechar)).collect();
    Abrigo {
        tamanho: tamanho.as_uvec3().to_array(),
        lugares: (0..livres.len())
            .map(|qual| livres[qual].unwrap_or_else(|| copiar_do_vizinho(&livres, tamanho, qual)))
            .collect(),
    }
}

/// Os blocos por onde cada raio passa, contados do lugar de onde ele sai.
fn montar_raios() -> Vec<Vec<IVec3>> {
    // Um giro que nunca se repete espalha os raios por igual.
    let giro = std::f64::consts::PI * (3.0 - 5.0_f64.sqrt());
    (0..LADOS)
        .map(|qual| {
            let sobe = (qual as f64 + 0.5) / LADOS as f64;
            let (seno, cosseno) = (giro * qual as f64).sin_cos();
            let de_lado = (1.0 - sobe * sobe).sqrt();
            let lado = DVec3::new(cosseno * de_lado, sobe, seno * de_lado);
            let mut blocos: Vec<_> = (1..(LONGE * 2.0) as i32)
                .map(|passo| (lado * f64::from(passo) * 0.5).round().as_ivec3())
                .filter(|bloco| *bloco != IVec3::ZERO)
                .collect();
            blocos.dedup();
            blocos
        })
        .collect()
}

fn achar_teto(mundo: &Mundo) -> i32 {
    let tem_na_altura = |y: &i32| {
        (MENOR.x..MAIOR.x)
            .any(|x| (MENOR.z..MAIOR.z).any(|z| mundo.tem_bloco(IVec3::new(x, *y, z))))
    };
    (MENOR.y..MAIOR.y)
        .rev()
        .find(tem_na_altura)
        .unwrap_or(MENOR.y)
}

/// Que parte do céu está tapada, de 0 a 1.
fn medir_lugar(mundo: &Mundo, raios: &[Vec<IVec3>], teto: i32, lugar: IVec3) -> f32 {
    let tapados = raios
        .iter()
        .filter(|raio| {
            raio.iter()
                .map(|bloco| lugar + *bloco)
                .take_while(|bloco| bloco.y <= teto)
                .any(|bloco| tapa_o_ceu(mundo, bloco))
        })
        .count();
    tapados as f32 / raios.len() as f32
}

/// A média de um lugar com os que encostam nele. Só vale quem encosta face com face: na quina de
/// um teto, a diagonal já é o lado de fora.
fn juntar_vizinhos(tapados: &[Option<f32>], tamanho: IVec3, qual: usize) -> Option<f32> {
    let propria = tapados[qual]?;
    let (soma, quantos) = achar_vizinhos(tamanho, qual)
        .filter_map(|vizinho| tapados[vizinho])
        .fold((propria, 1.0), |(soma, quantos), parte| {
            (soma + parte, quantos + 1.0)
        });
    Some(soma / quantos)
}

fn fechar(parte: f32) -> u8 {
    let fechado = ((parte - COMECA) / (TERMINA - COMECA)).clamp(0.0, 1.0);
    (fechado * fechado * (3.0 - 2.0 * fechado) * 255.0).round() as u8
}

/// Folha não fecha um lugar. Entre as copas de um bosque, a poeira acendia e apagava a cada passo.
fn tapa_o_ceu(mundo: &Mundo, lugar: IVec3) -> bool {
    mundo
        .achar(lugar)
        .is_some_and(|bloco| bloco != Bloco::Folha)
}

/// A placa mistura cada lugar com os vizinhos. Um bloco imita o vizinho mais aberto, para a
/// parede fina não deixar passar para fora o que é de dentro.
fn copiar_do_vizinho(livres: &[Option<u8>], tamanho: IVec3, qual: usize) -> u8 {
    achar_vizinhos(tamanho, qual)
        .filter_map(|vizinho| livres[vizinho])
        .min()
        .unwrap_or(0)
}

/// Os lugares que encostam em outro, face com face, sem sair da área guardada.
fn achar_vizinhos(tamanho: IVec3, qual: usize) -> impl Iterator<Item = usize> {
    let lugar = achar_lugar(tamanho, qual);
    IVec3::AXES
        .into_iter()
        .flat_map(move |eixo| [lugar + eixo, lugar - eixo])
        .filter(move |vizinho| vizinho.cmpge(IVec3::ZERO).all() && vizinho.cmplt(tamanho).all())
        .map(move |vizinho| achar_indice(tamanho, vizinho))
}

fn achar_lugar(tamanho: IVec3, qual: usize) -> IVec3 {
    let (largura, andar) = (tamanho.x, tamanho.x * tamanho.y);
    let qual = qual as i32;
    IVec3::new(qual % largura, qual % andar / largura, qual / andar)
}

fn achar_indice(tamanho: IVec3, lugar: IVec3) -> usize {
    ((lugar.z * tamanho.y + lugar.y) * tamanho.x + lugar.x) as usize
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::terreno;

    fn ler(abrigo: &Abrigo, x: i32, y: i32, z: i32) -> u8 {
        abrigo.lugares[achar_indice(MAIOR - MENOR, IVec3::new(x, y, z) - MENOR)]
    }

    #[test]
    fn so_a_gruta_e_fechada() {
        let abrigo = medir(&terreno::montar());
        for (x, y, z) in [(-11, 1, -16), (-12, 2, -15), (-10, 0, -14), (-13, 3, -18)] {
            let fechado = ler(&abrigo, x, y, z);
            assert!(fechado > 200, "a gruta em {x}, {y}, {z} tem {fechado}");
        }
        let abertos = [
            ("a planície", (36, 0, 20)),
            ("o meio do bosque", (9, 1, -10)),
            ("debaixo de uma árvore", (-20, 0, 7)),
            ("debaixo da ponte", (0, 0, -18)),
            ("a frente da porta", (-15, 0, -16)),
            ("o pé do barranco", (13, 0, -18)),
        ];
        for (nome, (x, y, z)) in abertos {
            assert_eq!(ler(&abrigo, x, y, z), 0, "{nome}");
        }
    }

    /// Já aconteceu: quem andava entre as árvores ou debaixo da ponte via o ar acender e apagar.
    #[test]
    fn fora_da_rocha_ninguem_fica_fechado() {
        let abrigo = medir(&terreno::montar());
        let (menor, maior) = (IVec3::new(-14, -1, -20), IVec3::new(-3, 6, -6));
        for (qual, fechado) in abrigo.lugares.iter().enumerate() {
            let lugar = MENOR + achar_lugar(MAIOR - MENOR, qual);
            let esta_na_rocha = lugar.cmpge(menor).all() && lugar.cmplt(maior).all();
            assert!(
                esta_na_rocha || *fechado == 0,
                "{lugar} tem {fechado}, do lado de fora"
            );
        }
    }

    #[test]
    fn a_parede_da_gruta_nao_vaza_para_fora() {
        let abrigo = medir(&terreno::montar());
        // A parede do oeste tem um bloco de largura, com a sala de um lado e o campo do outro.
        assert_eq!(ler(&abrigo, -14, 1, -18), 0);
    }
}
