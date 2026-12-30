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
        let toques = escolhidas.iter().flat_map(|rodada| &rodada.toques);
        let ate_enviar = toques.map(Toque::medir_ate_enviar).collect();
        let com_hora = escolhidas.iter().filter(|r| r.a_hora_da_tela_vale());
        let ate_a_tela = com_hora
            .flat_map(|rodada| &rodada.toques)
            .map(Toque::medir_total)
            .collect();
        println!(
            "{tela}, {nome}: até enviar, {}; até a tela, {}",
            descrever(ate_enviar),
            descrever(ate_a_tela)
        );
    }
    Ok(())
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

/// Sem hora da tela que valha, as duas últimas colunas ficam vazias.
fn listar_toques(rodadas: &[Rodada]) -> Resultado<String> {
    let mut linhas = String::from(
        "rodada;tela;terreno;até o jogo receber;até o quadro começar;até enviar;até a tela;total\n",
    );
    for (rodada, dados) in (1..).zip(rodadas) {
        for toque in &dados.toques {
            let [receber, comecar, enviar, aparecer] = toque.medir_trechos();
            write!(
                linhas,
                "{rodada};{};{};{receber:.4};{comecar:.4};{enviar:.4};",
                dados.tela, dados.ritmo.0
            )?;
            if dados.a_hora_da_tela_vale() {
                writeln!(linhas, "{aparecer:.4};{:.4}", toque.medir_total())?;
            } else {
                linhas.push_str(";\n");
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
