//! Quanto tempo a placa de vídeo passa em cada parte da luz.

use std::{fmt::Write as _, fs, path::Path};

use glam::DVec3;
use winit::event_loop::ActiveEventLoop;

use super::{
    CAMINHO, Cena, LUGARES, Lugar, PASSO, PASSO_DO_SOL, SEM_FACHOS, SO_CONFERE, andar,
    criar_bancada,
};
use crate::{
    Resultado,
    malha::{self, Retangulo},
    mundo::{MAIOR, MENOR},
    partes::Partes,
    terreno,
    video::medicao::{Bancada, LADO_DO_MAPA, Tempos, Vista},
    vulto::Vulto,
};

#[derive(Clone, Copy, PartialEq)]
enum Ritmo {
    /// Os mapas de sombra ficam prontos no primeiro quadro.
    Parado,
    /// O jogador e o sol andam. Um mapa só é refeito quando precisa.
    Andando,
    /// O pior quadro possível, repetido: todos os mapas de uma vez.
    Refazendo,
}

/// Ao andar, a rocha pode sair da frente da câmera. Compare as duas vistas do mesmo
/// ponto em todas as variantes, como na medição que revelou a queda de FPS.
pub(super) const PARADAS: [Lugar; 2] = [
    ("topo", [-4.5, 10.62, -52.5], [297.0, -3.0]),
    ("rocha", [-10.5, 0.62, -27.5], [185.0, 5.0]),
];

type Variante = (&'static str, Partes, Ritmo);

const COMPARACAO: [Variante; 4] = [
    ("sem luz", Partes::NENHUMA, Ritmo::Parado),
    (
        "quinas e cor",
        Partes {
            sombra: false,
            ..SEM_FACHOS
        },
        Ritmo::Parado,
    ),
    ("sem fachos, parado", SEM_FACHOS, Ritmo::Parado),
    ("tudo, parado", Partes::TODAS, Ritmo::Parado),
];

const VARIANTES: [Variante; 8] = [
    ("sem luz", Partes::NENHUMA, Ritmo::Parado),
    (
        "quinas",
        Partes {
            quinas: true,
            ..Partes::NENHUMA
        },
        Ritmo::Parado,
    ),
    (
        "sombra",
        Partes {
            sombra: true,
            ..Partes::NENHUMA
        },
        Ritmo::Parado,
    ),
    (
        "cor",
        Partes {
            cor: true,
            ..Partes::NENHUMA
        },
        Ritmo::Parado,
    ),
    ("tudo, parado", Partes::TODAS, Ritmo::Parado),
    ("sem fachos, andando", SEM_FACHOS, Ritmo::Andando),
    ("tudo, andando", Partes::TODAS, Ritmo::Andando),
    ("tudo, pior quadro", Partes::TODAS, Ritmo::Refazendo),
];

/// Uma tela comum, com 1920 × 1080, e uma com o quádruplo de pixels.
const TAMANHOS: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

/// O mesmo número de `luz.wgsl`.
const ALCANCE: i32 = 160;

/// Em cada volta, todas as variantes rodam uma vez. Assim um programa que pese no meio
/// da medição pesa em todas.
const VOLTAS: usize = if SO_CONFERE { 1 } else { 5 };
const QUADROS: usize = if SO_CONFERE { 2 } else { 150 };
/// Os primeiros quadros de cada vez pegam a placa ainda acordando.
const AQUECIMENTO: usize = if SO_CONFERE { 1 } else { 30 };
const _: () = assert!(PASSO * ((AQUECIMENTO + QUADROS) as f64) <= CAMINHO);

pub fn medir(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    let faces = malha::montar(&terreno::montar());
    let mut linhas = format!(
        "# {}; mapas de sombra de {LADO_DO_MAPA}; até {ALCANCE} blocos; {} quadros por linha\n\
         terreno;faces;largura;altura;lugar;variante;mapas mediana;ar mediana;desenho mediana;\
         total mediana;total p99;total média\n",
        bancada.descrever_placa(),
        VOLTAS * QUADROS,
    );
    let andando = LUGARES.map(|lugar| (lugar, VARIANTES.as_slice()));
    let paradas = PARADAS.map(|lugar| (lugar, COMPARACAO.as_slice()));
    for (lugar, variantes) in andando.into_iter().chain(paradas) {
        let olhos = DVec3::from_array(lugar.1);
        for (terreno, faces) in [("teste", faces.clone()), ("cheio", repetir(&faces, olhos))] {
            let cena = Cena::montar(&mut bancada, &faces)?;
            for (largura, altura) in TAMANHOS {
                bancada.mudar_tamanho(largura, altura)?;
                let medidas = medir_variantes(&mut bancada, &cena, lugar, variantes)?;
                for ((rotulo, ..), medida) in variantes.iter().zip(&medidas) {
                    writeln!(
                        linhas,
                        "{terreno};{};{largura};{altura};{};{rotulo};{}",
                        faces.len(),
                        lugar.0,
                        resumir(medida),
                    )?;
                }
            }
        }
    }
    fs::write(pasta.join("quadros.csv"), linhas)?;
    medir_corpo(&mut bancada, &faces, &pasta.join("corpo.csv"))
}

/// O mesmo lugar visto dos olhos, da câmera de fora sem desenhar o corpo e com ele.
fn medir_corpo(bancada: &mut Bancada, faces: &[Retangulo], arquivo: &Path) -> Resultado<()> {
    let cena = Cena::montar(bancada, faces)?;
    bancada.mudar_tamanho(1920, 1080)?;
    let dos_olhos = cena.ver_de(LUGARES[0], 9.0, Partes::TODAS);
    // O nascimento olha para o norte, e a câmera de fora fica ao sul.
    let sem_corpo = Vista {
        olhos: dos_olhos.olhos + DVec3::Z * 4.0,
        ..dos_olhos
    };
    let com_corpo = Vista {
        vulto: sem_corpo.vulto.map(|vulto| Vulto {
            aparece: true,
            ..vulto
        }),
        ..sem_corpo
    };
    let vistas = [
        ("dos olhos", dos_olhos),
        ("de fora, sem o corpo", sem_corpo),
        ("de fora, com o corpo", com_corpo),
    ];
    let mut medidas = vec![Vec::new(); vistas.len()];
    for _ in 0..VOLTAS {
        for ((_, vista), medida) in vistas.iter().zip(&mut medidas) {
            for quadro in 0..AQUECIMENTO + QUADROS {
                let tempos = bancada.desenhar(&cena.faces, vista)?;
                if quadro >= AQUECIMENTO {
                    medida.push(tempos);
                }
            }
        }
    }
    let mut linhas = String::from(
        "vista;mapas mediana;ar mediana;desenho mediana;total mediana;total p99;total média\n",
    );
    for ((nome, _), medida) in vistas.iter().zip(&medidas) {
        writeln!(linhas, "{nome};{}", resumir(medida))?;
    }
    fs::write(arquivo, linhas)?;
    Ok(())
}

fn medir_variantes(
    bancada: &mut Bancada,
    cena: &Cena,
    lugar: Lugar,
    variantes: &[Variante],
) -> Resultado<Vec<Vec<Tempos>>> {
    let mut medidas = vec![Vec::new(); variantes.len()];
    for _ in 0..VOLTAS {
        for ((_, partes, ritmo), medida) in variantes.iter().zip(&mut medidas) {
            for quadro in 0..AQUECIMENTO + QUADROS {
                let andou = if *ritmo == Ritmo::Andando {
                    quadro as f64
                } else {
                    0.0
                };
                // No meio de um minuto, as duas sombras aparecem, e a conta é a mais cara.
                let hora = 9.0 + 0.5 / 60.0 + PASSO_DO_SOL * andou;
                let vista = cena.ver_de(andar(lugar, PASSO * andou), hora, *partes);
                if *ritmo == Ritmo::Refazendo {
                    bancada.esquecer_os_mapas();
                }
                let tempos = bancada.desenhar(&cena.faces, &vista)?;
                if quadro >= AQUECIMENTO {
                    medida.push(tempos);
                }
            }
        }
    }
    Ok(medidas)
}

/// O terreno de teste repetido até onde a neblina fecha, no lugar do chão liso de fora.
fn repetir(faces: &[Retangulo], olhos: DVec3) -> Vec<Retangulo> {
    let area = MAIOR - MENOR;
    let vezes = -2..=2;
    vezes
        .clone()
        .flat_map(|x| vezes.clone().map(move |z| [x * area.x, z * area.z]))
        .flat_map(|[x, z]| {
            faces
                .iter()
                .filter(|face| face.tamanho == [1, 1])
                .map(move |face| {
                    let [de_x, y, de_z] = face.canto;
                    Retangulo {
                        canto: [de_x + x, y, de_z + z],
                        ..*face
                    }
                })
        })
        .filter(|face| {
            let [x, _, z] = face.canto;
            let (x, z) = (f64::from(x) - olhos.x, f64::from(z) - olhos.z);
            x.hypot(z) < f64::from(ALCANCE)
        })
        .collect()
}

/// As medianas de cada passada, e da soma a mediana, o percentil 99 e a média.
pub(super) fn resumir(tempos: &[Tempos]) -> String {
    let ordenar = |ler: fn(&Tempos) -> f64| {
        let mut valores: Vec<_> = tempos.iter().map(ler).collect();
        valores.sort_by(f64::total_cmp);
        valores
    };
    let mapas = ordenar(|tempo| tempo.mapas);
    let ar = ordenar(|tempo| tempo.ar);
    let desenho = ordenar(|tempo| tempo.desenho);
    let total = ordenar(|tempo| tempo.mapas + tempo.ar + tempo.desenho);
    let meio = total.len() / 2;
    format!(
        "{:.4};{:.4};{:.4};{:.4};{:.4};{:.4}",
        mapas[meio],
        ar[meio],
        desenho[meio],
        total[meio],
        total[(total.len() - 1) * 99 / 100],
        total.iter().sum::<f64>() / total.len() as f64,
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_comparacao_do_topo_com_a_rocha_mantem_a_camera_parada_e_fora_dos_blocos() {
        let mundo = terreno::montar();
        for (nome, olhos, _) in PARADAS {
            let bloco = DVec3::from_array(olhos).floor().as_ivec3();
            assert!(!mundo.tem_bloco(bloco), "{nome}: {bloco}");
        }
        assert!(
            COMPARACAO
                .iter()
                .all(|(_, _, ritmo)| *ritmo == Ritmo::Parado)
        );
    }
}
