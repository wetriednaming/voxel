//! A mesma cena de frente, de costas e de lado para o sol, com dois controles no terreno.

use super::{
    Cena, LUGARES, Lugar, SO_CONFERE, criar_bancada,
    imagens::guardar_foto,
    tempos::{PARADAS, resumir},
};
use crate::{Resultado, malha, partes::Partes, terreno, video::medicao::Bancada};
use std::{fmt::Write as _, fs, path::Path};
use winit::event_loop::ActiveEventLoop;

const OLHOS: [f64; 3] = [0.5, 30.0, 0.5];
const HORA: f64 = 9.0 + 30.0 / 3600.0;
const DIRECOES: [Lugar; 3] = [
    ("frente", OLHOS, [117.0, -37.0]),
    ("costas", OLHOS, [297.0, 37.0]),
    ("lado", OLHOS, [207.0, 0.0]),
];
const AQUECIMENTO: usize = if SO_CONFERE { 1 } else { 30 };
const QUADROS: usize = if SO_CONFERE { 2 } else { 180 };

pub fn medir(ciclo: &ActiveEventLoop, pasta: &Path) -> Resultado<()> {
    let mut bancada = criar_bancada(ciclo)?;
    let cena = Cena::montar(&mut bancada, &malha::montar(&terreno::montar()))?;
    bancada.mudar_tamanho(1920, 1080)?;
    let mut linhas = format!(
        "# {} com {AQUECIMENTO} quadros de aquecimento e {QUADROS} medidos por linha em ms\n\
         volta;lugar;mapas mediana;ar mediana;desenho mediana;total mediana;total p99;total média\n",
        bancada.descrever_placa()
    );
    for volta in 1..=3 {
        for lugar in DIRECOES.into_iter().chain(PARADAS) {
            let vista = cena.ver_de(lugar, HORA, Partes::TODAS);
            let mut tempos = Vec::with_capacity(QUADROS);
            for quadro in 0..AQUECIMENTO + QUADROS {
                let tempo = bancada.desenhar(&cena.faces, &vista)?;
                if quadro >= AQUECIMENTO {
                    tempos.push(tempo);
                }
            }
            writeln!(linhas, "{volta};{};{}", lugar.0, resumir(&tempos))?;
        }
    }
    fs::write(pasta.join("fachos.csv"), linhas)?;
    fotografar(&mut bancada, &cena, pasta)
}

fn fotografar(bancada: &mut Bancada, cena: &Cena, pasta: &Path) -> Resultado<()> {
    // A emenda das colunas fica no sentido oposto ao eixo de cima dos mapas.
    let sol = crate::dia::Dia::em(HORA).iluminar().direcao;
    let emenda = crate::dia::achar_eixo_da_volta().cross(sol).normalize();
    let giro = emenda.x.atan2(-emenda.z).to_degrees();
    let queda = -emenda.y.asin().to_degrees();
    let mut vistas = (0..36)
        .map(|i| ("volta", OLHOS, [10.0 * f64::from(i), 0.0]))
        .collect::<Vec<_>>();
    for (nome, olhos, [giro, inclinacao]) in DIRECOES {
        for passo in -4..=4 {
            vistas.push((nome, olhos, [giro + f64::from(passo) * 0.5, inclinacao]));
        }
    }
    for passo in -4..=4 {
        vistas.push(("emenda", OLHOS, [giro + f64::from(passo) * 0.25, queda]));
    }
    vistas.extend(PARADAS);
    vistas.extend([LUGARES[4], LUGARES[5]].repeat(4));
    for (i, lugar) in vistas.into_iter().enumerate() {
        let mut vista = cena.ver_de(lugar, HORA, Partes::TODAS);
        vista.iluminacao.vento = i as f64 / 15.0;
        bancada.desenhar(&cena.faces, &vista)?;
        let arquivo = pasta.join(format!("{i:03}-{}.png", lugar.0));
        guardar_foto(&arquivo, (1920, 1080), &bancada.fotografar()?)?;
    }
    // O mesmo quadro com e sem o jogador distingue a sombra dele da sombra do terreno.
    let mut vista = cena.ver_de(DIRECOES[1], HORA, Partes::TODAS);
    for nome in ["com-corpo", "sem-corpo"] {
        bancada.desenhar(&cena.faces, &vista)?;
        guardar_foto(
            &pasta.join(format!("{nome}.png")),
            (1920, 1080),
            &bancada.fotografar()?,
        )?;
        vista.vulto = None;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{camera::Camera, dia::Dia};

    #[test]
    fn as_tres_vistas_mudam_so_o_giro_e_apontam_para_os_lados_esperados() {
        let sol = Dia::em(HORA).iluminar().direcao;
        for ((nome, olhos, [x, y]), esperado) in DIRECOES.into_iter().zip([1.0, -1.0, 0.0]) {
            assert_eq!(olhos, OLHOS);
            let mut camera = Camera::default();
            camera.girar((x, y), 1.0);
            assert!(
                (camera.medir_frente().dot(sol) - esperado).abs() < 0.02,
                "{nome}"
            );
        }
    }
}
