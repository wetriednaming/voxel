//! Monta pedaços de terreno em outra linha de execução, no ritmo de quem viaja pelo mundo.

use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use glam::IVec3;

use crate::{
    Resultado,
    malha::{self, Retangulo},
    mundo::{MAIOR, MENOR, Mundo},
};

/// Em blocos, nos três eixos: o tamanho de pedaço que o relatório de engenharia propõe.
const LADO: i32 = 32;
const _: () = assert!(MAIOR.y - MENOR.y == LADO);

/// Quantos pedaços prontos esperam pelo jogo.
const PRONTOS: usize = 8;

pub struct Pedacos {
    prontos: Option<Receiver<Vec<Retangulo>>>,
    linha: Option<JoinHandle<()>>,
}

impl Pedacos {
    /// Sem `por_segundo`, monta um atrás do outro, sem descanso.
    pub fn montar(mundo: &Arc<Mundo>, por_segundo: Option<f64>) -> Resultado<Self> {
        let (envio, prontos) = mpsc::sync_channel(PRONTOS);
        let mundo = Arc::clone(mundo);
        let linha = thread::Builder::new()
            .name("pedacos".into())
            .spawn(move || {
                let comeco = Instant::now();
                for (numero, menor) in (0_u32..).zip(cortar().into_iter().cycle()) {
                    if let Some(ritmo) = por_segundo {
                        let hora = comeco + Duration::from_secs_f64(f64::from(numero) / ritmo);
                        thread::sleep(hora.saturating_duration_since(Instant::now()));
                    }
                    if envio.send(montar_um(&mundo, menor)).is_err() {
                        return;
                    }
                }
            })?;
        Ok(Self {
            prontos: Some(prontos),
            linha: Some(linha),
        })
    }

    pub fn pegar(&self) -> Resultado<Option<Vec<Retangulo>>> {
        match self.prontos.as_ref().map(Receiver::try_recv) {
            Some(Ok(faces)) => Ok(Some(faces)),
            Some(Err(TryRecvError::Disconnected)) => {
                Err("a linha que monta o terreno parou antes da hora".into())
            }
            Some(Err(TryRecvError::Empty)) | None => Ok(None),
        }
    }
}

impl Drop for Pedacos {
    fn drop(&mut self) {
        // Sem quem receba, a linha para no próximo envio.
        self.prontos = None;
        if let Some(linha) = self.linha.take()
            && linha.join().is_err()
        {
            eprintln!("A linha que monta o terreno falhou. Rode a medição de novo.");
        }
    }
}

/// O número de faces do maior pedaço.
pub fn achar_maior(mundo: &Mundo) -> usize {
    cortar()
        .into_iter()
        .map(|menor| montar_um(mundo, menor).len())
        .max()
        .unwrap_or(0)
}

fn montar_um(mundo: &Mundo, menor: IVec3) -> Vec<Retangulo> {
    malha::montar_trecho(mundo, menor, menor + IVec3::splat(LADO))
}

/// O canto menor de cada pedaço do terreno de teste.
fn cortar() -> Vec<IVec3> {
    let passo = LADO as usize;
    (MENOR.x..MAIOR.x)
        .step_by(passo)
        .flat_map(|x| {
            (MENOR.z..MAIOR.z)
                .step_by(passo)
                .map(move |z| IVec3::new(x, MENOR.y, z))
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::terreno;

    #[test]
    fn os_pedacos_juntos_tem_as_faces_do_terreno_inteiro() {
        let mundo = terreno::montar();
        let chave = |face: &Retangulo| (face.canto, face.direcao);
        let mut juntos: Vec<_> = cortar()
            .into_iter()
            .flat_map(|menor| montar_um(&mundo, menor))
            .collect();
        let mut inteiro = malha::montar_trecho(&mundo, MENOR, MAIOR);
        juntos.sort_by_key(chave);
        inteiro.sort_by_key(chave);
        assert!(juntos == inteiro);
    }
}
