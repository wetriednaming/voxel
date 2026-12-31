//! Mede a luz no terreno de teste, sem mostrar nenhuma janela. Roda com
//! `cargo run --release -- medir PASTA`, com `olhar` no lugar de `medir` para as imagens e com
//! `filmar` para o corpo em movimento.

mod fachos;
mod filme;
mod imagens;
mod tempos;

use std::{fs, path::Path, sync::Arc};

use glam::DVec3;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

use crate::{
    Resultado, abrigo,
    ajustes::Ajustes,
    camera::Camera,
    corpo::OLHOS_EM_PE,
    dia::{Dia, Iluminacao},
    malha::Retangulo,
    partes::Partes,
    postura::Gestos,
    terreno,
    video::medicao::{Bancada, Terreno, Vista},
    vulto,
};

/// O que o jogo mostrava antes dos fachos.
const SEM_FACHOS: Partes = Partes {
    fachos: false,
    ..Partes::TODAS
};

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

/// Em blocos por quadro: o passo de quem anda, a 240 quadros por segundo.
const PASSO: f64 = 0.018;
/// Em horas do dia por quadro: o ritmo do sol do jogo, a 60 quadros por segundo.
const PASSO_DO_SOL: f64 = 24.0 / 240.0 / 60.0;

/// Com a validação ligada, a medição só procura erros, e poucos quadros bastam.
const SO_CONFERE: bool = cfg!(debug_assertions);
/// Em blocos: o espaço livre que cada lugar precisa ter à frente.
const CAMINHO: f64 = 3.3;

/// O que se faz com a janela escondida pronta.
type Tarefa = fn(&ActiveEventLoop, &Path) -> Resultado<()>;

/// Mede as direções separadamente e guarda os quadros para comparar duas versões.
pub fn medir_fachos(pasta: &str) -> Resultado<()> {
    rodar_escondido(pasta, fachos::medir)
}

/// Cronometra cada parte da luz.
pub fn medir(pasta: &str) -> Resultado<()> {
    rodar_escondido(pasta, tempos::medir)
}

/// Fotografa o dia e mede quanto a imagem treme.
pub fn olhar(pasta: &str) -> Resultado<()> {
    rodar_escondido(pasta, imagens::olhar)
}

/// Filma o corpo em cada movimento.
pub fn filmar(pasta: &str) -> Resultado<()> {
    rodar_escondido(pasta, filme::filmar)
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
    let abrigo = abrigo::medir(&terreno::montar());
    Bancada::criar(&Arc::new(ciclo.create_window(atributos)?), &abrigo)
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
            vulto: Some(vulto::montar(
                olhos - DVec3::Y * OLHOS_EM_PE,
                camera.direcao(),
                &Gestos::default().posar(0.0, camera.direcao(), camera.inclinacao()),
            )),
            partes,
        }
    }
}

/// Anda para a frente, sem sair do chão.
fn andar((nome, [x, y, z], giro): Lugar, blocos: f64) -> Lugar {
    let (leste, norte) = giro[0].to_radians().sin_cos();
    (nome, [x + leste * blocos, y, z - norte * blocos], giro)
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
