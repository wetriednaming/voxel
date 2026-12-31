//! Mede quanto cada comando demora para aparecer na câmera. Joga a partida de verdade em um chão
//! liso, sem janela, em quadros de 1 ms. O mouse e a tela ficam de fora.

use std::{fs, path::Path, time::Duration};

use glam::DVec3;
use winit::keyboard::KeyCode;

use crate::{Resultado, ajustes::Ajustes, mundo::Mundo, partida::Partida};

const QUADRO: Duration = Duration::from_millis(1);
/// Uma tecla pode descer em qualquer momento entre dois passos do corpo. Cada gesto se repete com
/// ela em 50 momentos seguidos, o bastante até para o passo do Minecraft.
const ESPERAS: usize = 50;
/// Quando o gesto começa, em milissegundos. Antes dele, o corpo já chegou à velocidade cheia.
const GESTO: usize = 1500;
const FIM: usize = 3500;

const ANDANDO: f64 = 4.317;
const CORRENDO: f64 = 5.612;
/// Em blocos. Menos que isto, ninguém vê a câmera sair do lugar.
const VISIVEL: f64 = 0.001;
const TOQUE: usize = 60;

/// Cada tecla, quando ela desce e quando ela sobe, em milissegundos.
type Tecla = (KeyCode, usize, usize);

/// Onde os olhos estavam em cada milissegundo, a partir do gesto.
struct Caminho(Vec<DVec3>);

/// Uma linha do resultado, com o número de cada espera.
struct Medida {
    gesto: &'static str,
    nome: &'static str,
    valores: Vec<f64>,
}

pub fn medir(pasta: &str) -> Resultado<()> {
    fs::create_dir_all(pasta)?;
    let mut linhas = vec!["gesto;medida;menor;mediana;maior".to_owned()];
    for mut medida in medir_tudo() {
        medida.valores.sort_by(f64::total_cmp);
        let [menor, antes, depois, maior] =
            [0, ESPERAS / 2 - 1, ESPERAS / 2, ESPERAS - 1].map(|n| medida.valores[n]);
        // São 50 valores, e a mediana fica entre os dois do meio.
        let meio = f64::midpoint(antes, depois);
        linhas.push(format!(
            "{};{};{menor:.3};{meio:.3};{maior:.3}",
            medida.gesto, medida.nome
        ));
    }
    let tabela = linhas.join("\n") + "\n";
    print!("{tabela}");
    fs::write(Path::new(pasta).join("controle.csv"), tabela)?;
    Ok(())
}

fn medir_tudo() -> Vec<Medida> {
    [medir_arrancada(), medir_parada(), medir_corrida()]
        .into_iter()
        .chain([medir_pulo(), medir_agachamento()])
        .flatten()
        .collect()
}

fn medir_arrancada() -> Vec<Medida> {
    let caminhos = repetir(&[(KeyCode::KeyW, GESTO, FIM)]);
    vec![
        medir_em("arrancada", "até sair do lugar, em ms", &caminhos, |c| {
            c.achar(|t| c.0[0].z - c.0[t].z > VISIVEL)
        }),
        medir_em(
            "arrancada",
            "até 90% da velocidade, em ms",
            &caminhos,
            |c| c.achar(|t| c.andar(t) > 0.9 * ANDANDO),
        ),
    ]
}

fn medir_parada() -> Vec<Medida> {
    let mut medidas = Vec::new();
    let correndo = [(KeyCode::KeyW, 0, GESTO), (KeyCode::ControlLeft, 0, GESTO)];
    for (gesto, teclas) in [
        ("parada andando", &correndo[..1]),
        ("parada correndo", &correndo),
    ] {
        let caminhos = repetir(teclas);
        medidas.push(medir_em(
            gesto,
            "quanto desliza, em blocos",
            &caminhos,
            |c| c.0[0].z - c.0[c.0.len() - 1].z,
        ));
        medidas.push(medir_em(gesto, "até quase parar, em ms", &caminhos, |c| {
            c.achar(|t| c.andar(t) < 0.05 * ANDANDO)
        }));
    }
    medidas
}

fn medir_corrida() -> Vec<Medida> {
    let caminhos = repetir(&[(KeyCode::KeyW, 0, FIM), (KeyCode::ControlLeft, GESTO, FIM)]);
    let passou = |parte: f64| ANDANDO + parte * (CORRENDO - ANDANDO);
    vec![
        medir_em("corrida", "até acelerar, em ms", &caminhos, |c| {
            c.achar(|t| c.andar(t) > passou(0.02))
        }),
        medir_em("corrida", "até 90% do ganho, em ms", &caminhos, |c| {
            c.achar(|t| c.andar(t) > passou(0.9))
        }),
    ]
}

fn medir_pulo() -> Vec<Medida> {
    let caminhos = repetir(&[(KeyCode::Space, GESTO, GESTO + TOQUE)]);
    let subir = |c: &Caminho| c.achar(|t| c.0[t].y - c.0[0].y > VISIVEL) as usize;
    let pousar = |c: &Caminho| {
        let topo = subir(c) + 200;
        topo + c.0[topo..]
            .iter()
            .position(|olhos| olhos.y - c.0[0].y < VISIVEL)
            .unwrap_or(0)
    };
    // O segundo toque termina antes do chão. O jogo pode lembrar dele ou esquecer.
    let lembrar = |antes: usize| {
        let no_ar = caminhos.iter().map(pousar).collect::<Vec<_>>();
        (0..ESPERAS)
            .filter(|espera| {
                let toque = GESTO + no_ar[*espera] - antes;
                let teclas = [
                    (KeyCode::Space, GESTO, GESTO + TOQUE),
                    (KeyCode::Space, toque, toque + TOQUE),
                ];
                let caminho = jogar(&teclas, *espera);
                let chao = no_ar[*espera];
                caminho.0[chao + 100..chao + 300]
                    .iter()
                    .any(|olhos| olhos.y - caminho.0[0].y > 0.5)
            })
            .count() as f64
            / ESPERAS as f64
            * 100.0
    };
    let mut medidas = vec![
        medir_em("pulo", "até sair do chão, em ms", &caminhos, |c| {
            subir(c) as f64
        }),
        medir_em("pulo", "altura, em blocos", &caminhos, |c| {
            c.0.iter()
                .map(|olhos| olhos.y - c.0[0].y)
                .fold(0.0, f64::max)
        }),
        medir_em("pulo", "no ar, em ms", &caminhos, |c| {
            (pousar(c) - subir(c)) as f64
        }),
        medir_em(
            "pulo",
            "velocidade de 20 a 10 ms antes do chão, em blocos/s",
            &caminhos,
            |c| {
                let chao = pousar(c);
                (c.0[chao - 20].y - c.0[chao - 10].y) / 0.01
            },
        ),
    ];
    for (nome, antes) in [
        ("toque 70 ms antes do chão que vale, em %", 70),
        ("toque 100 ms antes do chão que vale, em %", 100),
        ("toque 150 ms antes do chão que vale, em %", 150),
    ] {
        medidas.push(Medida {
            gesto: "pulo",
            nome,
            valores: vec![lembrar(antes); ESPERAS],
        });
    }
    medidas
}

fn medir_agachamento() -> Vec<Medida> {
    let caminhos = repetir(&[(KeyCode::ShiftLeft, GESTO, FIM)]);
    let desceu = |c: &Caminho, t: usize| c.0[0].y - c.0[t].y;
    let fundo = |c: &Caminho| desceu(c, c.0.len() - 1);
    vec![
        medir_em("agachar", "até a câmera descer, em ms", &caminhos, |c| {
            c.achar(|t| desceu(c, t) > VISIVEL)
        }),
        medir_em("agachar", "até 90% da descida, em ms", &caminhos, |c| {
            c.achar(|t| desceu(c, t) > 0.9 * fundo(c))
        }),
        medir_em(
            "agachar",
            "descida mais rápida, em blocos/s",
            &caminhos,
            |c| {
                (1..c.0.len())
                    .map(|t| (desceu(c, t) - desceu(c, t - 1)) * 1000.0)
                    .fold(0.0, f64::max)
            },
        ),
    ]
}

fn medir_em(
    gesto: &'static str,
    nome: &'static str,
    caminhos: &[Caminho],
    medir: impl Fn(&Caminho) -> f64,
) -> Medida {
    Medida {
        gesto,
        nome,
        valores: caminhos.iter().map(medir).collect(),
    }
}

impl Caminho {
    /// O primeiro milissegundo depois do gesto em que algo acontece.
    fn achar(&self, aconteceu: impl Fn(usize) -> bool) -> f64 {
        (1..self.0.len())
            .find(|t| aconteceu(*t))
            .map_or(f64::NAN, |t| t as f64)
    }

    /// Para a frente, em blocos por segundo.
    fn andar(&self, t: usize) -> f64 {
        (self.0[t - 1].z - self.0[t].z) * 1000.0
    }
}

fn repetir(teclas: &[Tecla]) -> Vec<Caminho> {
    (0..ESPERAS).map(|espera| jogar(teclas, espera)).collect()
}

fn jogar(teclas: &[Tecla], espera: usize) -> Caminho {
    let mut partida = Partida::comecar();
    partida.mundo = Mundo::plano();
    let ajustes = Ajustes::sem_efeitos();
    for _ in 0..espera {
        partida.avancar(QUADRO);
    }
    let mut olhos = Vec::new();
    for agora in 0..FIM {
        if agora >= GESTO {
            olhos.push(partida.olhar(&ajustes).olhos);
        }
        for (tecla, desce, sobe) in teclas {
            if agora == *desce || agora == *sobe {
                partida.mudar_tecla(*tecla, agora == *desce);
            }
        }
        partida.avancar(QUADRO);
    }
    Caminho(olhos)
}
