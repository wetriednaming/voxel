//! Grava os números da medição e mostra o resumo.

use std::{fmt::Write as _, fs, path::Path};

use super::{
    contas::{
        Resumo, Toque, contar_acima, contar_fora_do_compasso, contar_repetidas, medir_intervalos,
        resumir,
    },
    rodadas::{RITMOS, Rodada, TELAS},
};
use crate::Resultado;

/// `atualizacao` é quanto dura cada imagem na tela, em milissegundos.
pub fn gravar(pasta: &Path, rodadas: &[Rodada], atualizacao: f64) -> Resultado<()> {
    fs::write(pasta.join("toques.csv"), listar_toques(rodadas)?)?;
    fs::write(
        pasta.join("quadros.csv"),
        listar_quadros(rodadas, atualizacao)?,
    )?;
    for (tela, nome) in TELAS
        .into_iter()
        .flat_map(|tela| RITMOS.map(|(nome, _)| (tela, nome)))
    {
        let escolhidas: Vec<_> = rodadas
            .iter()
            .filter(|rodada| rodada.tela == tela && rodada.ritmo.0 == nome)
            .collect();
        println!(
            "{tela}, {nome}: até enviar, {}; até a tela, {}",
            descrever(juntar_envios(&escolhidas)),
            descrever(juntar_totais(&escolhidas))
        );
    }
    Ok(())
}

fn juntar_envios(rodadas: &[&Rodada]) -> Vec<f64> {
    let toques = rodadas.iter().flat_map(|rodada| &rodada.toques);
    toques.map(Toque::medir_ate_enviar).collect()
}

/// Só entram os toques com a hora da tela, das rodadas em que ela vale.
fn juntar_totais(rodadas: &[&Rodada]) -> Vec<f64> {
    let valem = rodadas.iter().filter(|rodada| rodada.a_hora_da_tela_vale());
    valem
        .flat_map(|rodada| &rodada.toques)
        .filter_map(Toque::medir_total)
        .collect()
}

fn descrever(valores: Vec<f64>) -> String {
    let quantos = valores.len();
    resumir(valores).map_or("sem medida".into(), |resumo| {
        format!(
            "mediana {:.2} ms e p99 {:.2} ms em {quantos} toques",
            resumo.mediana, resumo.p99
        )
    })
}

/// Sem hora da tela que valha, na rodada ou só no toque, as duas últimas colunas ficam vazias.
fn listar_toques(rodadas: &[Rodada]) -> Resultado<String> {
    let mut linhas = String::from(
        "rodada;tela;terreno;até o jogo receber;até o quadro começar;até enviar;até a tela;total\n",
    );
    for (rodada, dados) in (1..).zip(rodadas) {
        for toque in &dados.toques {
            let [receber, comecar, enviar] = toque.medir_trechos();
            write!(
                linhas,
                "{rodada};{};{};{receber:.4};{comecar:.4};{enviar:.4};",
                dados.tela, dados.ritmo.0
            )?;
            match (toque.medir_ate_a_tela(), toque.medir_total()) {
                (Some(aparecer), Some(total)) if dados.a_hora_da_tela_vale() => {
                    writeln!(linhas, "{aparecer:.4};{total:.4}")?;
                }
                _ => linhas.push_str(";\n"),
            }
        }
    }
    Ok(linhas)
}

/// Sem hora da tela que valha, as colunas das trocas ficam vazias.
fn listar_quadros(rodadas: &[Rodada], atualizacao: f64) -> Resultado<String> {
    let mut linhas = format!(
        "# a tela troca de imagem a cada {atualizacao:.4} ms\n\
         rodada;tela;terreno;pedaços;MiB;quadros;quadro mediana;quadro p99;quadro p99,9;\
         quadro maior;quadros acima da tela;horas da tela;horas impossíveis;troca mediana;troca p99;troca p99,9;\
         troca maior;repetidas;fora do compasso\n"
    );
    for (rodada, dados) in (1..).zip(rodadas) {
        let quadros = medir_intervalos(&dados.quadros);
        let acima = contar_acima(&quadros, atualizacao);
        write!(
            linhas,
            "{rodada};{};{};{};{:.1};{};{};{acima};{};{}",
            dados.tela,
            dados.ritmo.0,
            dados.pedacos,
            dados.bytes as f64 / f64::from(1 << 20),
            quadros.len(),
            escrever(resumir(quadros).ok_or("uma rodada acabou sem nenhum quadro")?),
            dados.chegadas.len(),
            dados.impossiveis,
        )?;
        let trocas = medir_intervalos(&dados.chegadas);
        let repetidas = contar_repetidas(&trocas, atualizacao);
        let fora = contar_fora_do_compasso(&trocas, atualizacao);
        match resumir(trocas) {
            Some(resumo) if dados.a_hora_da_tela_vale() => {
                writeln!(linhas, ";{};{repetidas};{fora}", escrever(resumo))?;
            }
            _ => linhas.push_str(";;;;;;\n"),
        }
    }
    Ok(linhas)
}

fn escrever(resumo: Resumo) -> String {
    let Resumo {
        mediana,
        p99,
        p999,
        maior,
    } = resumo;
    format!("{mediana:.4};{p99:.4};{p999:.4};{maior:.4}")
}

#[cfg(test)]
mod testes {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::janela::resposta::rodadas::Esperas;

    /// Já aconteceu: em uma rodada boa, o toque sem a hora da tela sumia do arquivo, e a
    /// mediana até o envio saía sem ele.
    #[test]
    fn o_toque_sem_a_hora_da_tela_guarda_o_tempo_ate_o_envio() {
        let comeco = Instant::now();
        let em = |ms: u64| comeco + Duration::from_millis(ms);
        let mut rodadas = [Rodada::montar("janela", RITMOS[0])];
        let mut esperas = Esperas::default();
        for quadro in [1, 2] {
            let pediu = em(100 * quadro);
            let toque = Toque {
                pediu,
                recebeu: pediu + Duration::from_millis(1),
                comecou: pediu + Duration::from_millis(3),
                enviou: pediu + Duration::from_millis(6),
                chegou: None,
            };
            esperas.guardar(&mut rodadas, 0, quadro, toque);
        }
        esperas.marcar_chegada(&mut rodadas, 1, em(116));
        rodadas[0].chegadas.push(em(116));

        let linhas = listar_toques(&rodadas).unwrap();
        let linhas: Vec<_> = linhas.lines().skip(1).collect();
        assert_eq!(
            linhas,
            [
                "1;janela;parado;1.0000;2.0000;3.0000;10.0000;16.0000",
                "1;janela;parado;1.0000;2.0000;3.0000;;",
            ]
        );
        assert_eq!(juntar_envios(&[&rodadas[0]]), [6.0, 6.0]);
        assert_eq!(juntar_totais(&[&rodadas[0]]), [16.0]);
    }
}
