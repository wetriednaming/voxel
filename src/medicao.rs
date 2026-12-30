//! Mede a luz no terreno de teste, sem mostrar nenhuma janela. Roda com
//! `cargo run --release -- medir PASTA`, e com `olhar` no lugar de `medir` para as imagens.

mod imagens;

use std::{fmt::Write as _, fs, path::Path, sync::Arc};

use glam::DVec3;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

use crate::{
    Resultado,
    ajustes::Ajustes,
    camera::Camera,
    corpo::OLHOS_EM_PE,
    dia::{Dia, Iluminacao},
    malha::{self, Retangulo},
    mundo::{MAIOR, MENOR},
    partes::Partes,
    terreno,
    video::medicao::{Bancada, LADO_DO_MAPA, Tempos, Terreno, Vista},
    vulto::{self, Pose},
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

/// O que o jogo mostrava antes dos fachos.
const SEM_FACHOS: Partes = Partes {
    fachos: false,
    ..Partes::TODAS
};

const VARIANTES: [(&str, Partes, Ritmo); 8] = [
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

/// Nome, olhos, e para onde olham, em graus: à direita do norte e para baixo.
type Lugar = (&'static str, [f64; 3], [f64; 2]);

const LUGARES: [Lugar; 6] = [
    ("nascimento", [0.5, 1.62, 0.5], [0.0, 0.0]),
    ("bosque", [3.5, 1.62, -4.5], [48.0, 4.0]),
    ("ponte", [-6.5, 4.62, -5.5], [28.0, 12.0]),
    ("alto", [-24.0, 17.0, 14.0], [42.0, 22.0]),
    ("gruta", [-12.6, 1.62, -17.6], [150.0, -14.0]),
    // Às nove, com o sol na tela, a conta do ar é a mais cara.
    ("contra-o-sol", [-2.5, 1.62, 4.5], [117.0, -25.0]),
];

/// Uma tela comum, com 1920 × 1080, e uma com o quádruplo de pixels.
const TAMANHOS: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

/// O mesmo número de `luz.wgsl`.
const ALCANCE: i32 = 160;

/// Em blocos por quadro: o passo de quem anda, a 240 quadros por segundo.
const PASSO: f64 = 0.018;
/// Em horas do dia por quadro: o ritmo do sol do jogo, a 60 quadros por segundo.
const PASSO_DO_SOL: f64 = 24.0 / 240.0 / 60.0;

/// Em cada volta, todas as variantes rodam uma vez. Assim um programa que pese no meio
/// da medição pesa em todas.
const VOLTAS: usize = if SO_CONFERE { 1 } else { 5 };
const QUADROS: usize = if SO_CONFERE { 2 } else { 150 };
/// Os primeiros quadros de cada vez pegam a placa ainda acordando.
const AQUECIMENTO: usize = if SO_CONFERE { 1 } else { 30 };
/// Com a validação ligada, a medição só procura erros, e poucos quadros bastam.
const SO_CONFERE: bool = cfg!(debug_assertions);
/// Em blocos: o espaço livre que cada lugar precisa ter à frente.
const CAMINHO: f64 = 3.3;
const _: () = assert!(PASSO * ((AQUECIMENTO + QUADROS) as f64) <= CAMINHO);

/// O que se faz com a janela escondida pronta.
type Tarefa = fn(&ActiveEventLoop, &Path) -> Resultado<()>;

/// Cronometra cada parte da luz.
pub fn medir(pasta: &str) -> Resultado<()> {
    rodar_escondido(pasta, medir_tempos)
}

/// Fotografa o dia e mede quanto a imagem treme.
pub fn olhar(pasta: &str) -> Resultado<()> {
    rodar_escondido(pasta, imagens::olhar)
}

fn rodar_escondido(pasta: &str, tarefa: Tarefa) -> Resultado<()> {
    fs::create_dir_all(pasta)?;
    let ciclo = EventLoop::new()?;
    let mut roteiro = Roteiro {
        pasta: pasta.to_owned(),
        tarefa,
        resultado: Ok(()),
    };
    ciclo.run_app(&mut roteiro)?;
    roteiro.resultado
}

struct Roteiro {
    pasta: String,
    tarefa: Tarefa,
    resultado: Resultado<()>,
}

impl ApplicationHandler for Roteiro {
    fn resumed(&mut self, ciclo: &ActiveEventLoop) {
        self.resultado = (self.tarefa)(ciclo, Path::new(&self.pasta));
        ciclo.exit();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

fn criar_bancada(ciclo: &ActiveEventLoop) -> Resultado<Bancada> {
    let atributos = Window::default_attributes().with_visible(false);
    Bancada::criar(&Arc::new(ciclo.create_window(atributos)?))
}

/// As faces do mundo, já guardadas na placa.
struct Cena {
    faces: Terreno,
}

impl Cena {
    fn montar(bancada: &mut Bancada, faces: &[Retangulo]) -> Resultado<Self> {
        Ok(Self {
            faces: bancada.guardar(faces)?,
        })
    }

    fn ver_de(&self, lugar: Lugar, hora: f64, partes: Partes) -> Vista {
        self.ver_com(lugar, Dia::em(hora).iluminar(), partes)
    }

    fn ver_com(&self, (_, olhos, giro): Lugar, iluminacao: Iluminacao, partes: Partes) -> Vista {
        let mut camera = Camera::default();
        camera.girar((giro[0], giro[1]), 1.0);
        let olhos = DVec3::from_array(olhos);
        Vista {
            olhos,
            visao: camera.calcular_visao(Ajustes::default().campo_em_radianos(), 16.0 / 9.0),
            iluminacao,
            vulto: Some(vulto::montar(&Pose {
                pes: olhos - DVec3::Y * OLHOS_EM_PE,
                altura_dos_olhos: OLHOS_EM_PE,
                direcao: camera.direcao(),
                inclinacao: camera.inclinacao(),
                balanco: 0.0,
            })),
            partes,
        }
    }
}

fn medir_tempos(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    let faces = malha::montar(&terreno::montar());
    let mut linhas = format!(
        "# {}; mapas de sombra de {LADO_DO_MAPA}; até {ALCANCE} blocos; {} quadros por linha\n\
         terreno;faces;largura;altura;lugar;variante;mapas mediana;ar mediana;desenho mediana;\
         total mediana;total p99;total média\n",
        bancada.descrever_placa(),
        VOLTAS * QUADROS,
    );
    for lugar in LUGARES {
        let olhos = DVec3::from_array(lugar.1);
        for (terreno, faces) in [("teste", faces.clone()), ("cheio", repetir(&faces, olhos))] {
            let cena = Cena::montar(&mut bancada, &faces)?;
            for (largura, altura) in TAMANHOS {
                bancada.mudar_tamanho(largura, altura)?;
                let medidas = medir_variantes(&mut bancada, &cena, lugar)?;
                for ((rotulo, ..), medida) in VARIANTES.iter().zip(&medidas) {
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
    Ok(())
}

/// Anda para a frente, sem sair do chão.
fn andar((nome, [x, y, z], giro): Lugar, blocos: f64) -> Lugar {
    let (leste, norte) = giro[0].to_radians().sin_cos();
    (nome, [x + leste * blocos, y, z - norte * blocos], giro)
}

fn medir_variantes(
    bancada: &mut Bancada,
    cena: &Cena,
    lugar: Lugar,
) -> Resultado<Vec<Vec<Tempos>>> {
    let mut medidas = vec![Vec::new(); VARIANTES.len()];
    for _ in 0..VOLTAS {
        for ((_, partes, ritmo), medida) in VARIANTES.iter().zip(&mut medidas) {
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
fn resumir(tempos: &[Tempos]) -> String {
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

    /// Já aconteceu na gruta: a câmera atravessou a parede e mediu de dentro da rocha.
    #[test]
    fn a_camera_nunca_entra_em_um_bloco() {
        let mundo = terreno::montar();
        let meia_largura = 0.3;
        let passos = (CAMINHO / PASSO) as usize;
        for (lugar, passo) in LUGARES
            .iter()
            .flat_map(|l| (0..=passos).map(move |p| (*l, p)))
        {
            let (nome, olhos, _) = andar(lugar, PASSO * passo as f64);
            for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let lado = DVec3::from_array(olhos) + DVec3::new(x, 0.0, z) * meia_largura;
                let bloco = lado.floor().as_ivec3();
                assert!(!mundo.tem_bloco(bloco), "{nome}, no passo {passo}: {bloco}");
            }
        }
    }
}
