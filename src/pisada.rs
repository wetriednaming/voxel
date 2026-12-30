//! Quando cada pé toca o chão, e em que bloco. É daqui que sai o som dos passos.

use glam::DVec3;

use crate::{
    animacao::{contar_apoios, medir_apoio},
    colisao::LARGURA,
    corpo::Corpo,
    mundo::{Bloco, Mundo},
};

/// Do meio do corpo ao meio de cada pé, em blocos.
const LADO_DO_PE: f64 = 0.105;

/// Depois do pouso, em blocos. Sem isto, um passo que já estava para acontecer soaria
/// colado no pouso, como se o pé batesse duas vezes.
const SILENCIO_DO_POUSO: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Jeito {
    Andando,
    Correndo,
    Agachado,
    /// Com a velocidade da queda, em blocos por segundo.
    Pousando(f64),
}

/// Um toque no chão.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pisada {
    pub jeito: Jeito,
    pub bloco: Bloco,
    pub lugar: DVec3,
}

/// Lembra quais apoios já aconteceram, para nenhum soar duas vezes.
#[derive(Default)]
pub struct Compasso {
    contados: u64,
    /// Um apoio antes desta distância andada não soa.
    calado_ate: f64,
}

impl Compasso {
    /// Recebe o corpo no passo anterior e no atual, e quanto do caminho entre os dois já
    /// apareceu na tela, de 0 a 1. O lugar é o do instante exato do toque, e por isso não
    /// depende do FPS.
    pub fn andar(
        &mut self,
        [antes, agora]: [&Corpo; 2],
        fracao: f64,
        direcao: f64,
        mundo: &Mundo,
    ) -> Option<Pisada> {
        let caminho = agora.andado - antes.andado;
        let apoios = contar_apoios(antes.andado + caminho * fracao);
        if apoios <= self.contados {
            return None;
        }
        self.contados = apoios;
        let andado = medir_apoio(apoios);
        if !antes.esta_no_chao() || andado < self.calado_ate {
            return None;
        }
        // O arredondamento pode achar o apoio com o corpo já parado.
        let parte = (andado - antes.andado) / caminho.max(f64::MIN_POSITIVE);
        let pes = antes.pes.lerp(agora.pes, parte.clamp(0.0, 1.0));
        // O primeiro apoio é o da direita, a perna que o balanço leva à frente.
        let lado = if apoios % 2 == 1 { 1.0 } else { -1.0 };
        let (seno, cosseno) = direcao.sin_cos();
        let lugar = pes + DVec3::new(cosseno, 0.0, seno) * (lado * LADO_DO_PE);
        let jeito = if agora.esta_agachado() {
            Jeito::Agachado
        } else if agora.esta_correndo() {
            Jeito::Correndo
        } else {
            Jeito::Andando
        };
        // Sem bloco nenhum embaixo, é melhor calar do que soar o material errado.
        let bloco = achar_piso(mundo, lugar, pes)?;
        Some(Pisada {
            jeito,
            bloco,
            lugar,
        })
    }

    /// Recebe o corpo no instante em que ele chega ao chão. Os dois pés batem juntos.
    pub fn pousar(&mut self, corpo: &Corpo, mundo: &Mundo) -> Option<Pisada> {
        self.calado_ate = corpo.andado + SILENCIO_DO_POUSO;
        let toque = corpo.toque_do_pouso;
        Some(Pisada {
            jeito: Jeito::Pousando(corpo.queda),
            bloco: achar_piso(mundo, toque, toque)?,
            lugar: corpo.pes,
        })
    }
}

/// O bloco embaixo de um pé ou, se o pé está no ar, o que segura o corpo.
fn achar_piso(mundo: &Mundo, lugar: DVec3, pes: DVec3) -> Option<Bloco> {
    achar_embaixo(mundo, lugar).or_else(|| achar_apoio(mundo, pes))
}

fn achar_embaixo(mundo: &Mundo, lugar: DVec3) -> Option<Bloco> {
    mundo.achar((lugar - DVec3::Y * 0.01).floor().as_ivec3())
}

/// Na beirada, o pé pode ficar no ar. Quem segura o corpo é o bloco com mais área
/// embaixo dele.
fn achar_apoio(mundo: &Mundo, pes: DVec3) -> Option<Bloco> {
    let meia = LARGURA / 2.0;
    let medir = |meio: f64, ponta: f64| {
        let bloco = ponta.floor();
        (meio + meia).min(bloco + 1.0) - (meio - meia).max(bloco)
    };
    [(-meia, -meia), (-meia, meia), (meia, -meia), (meia, meia)]
        .into_iter()
        .filter_map(|(x, z)| {
            let canto = pes + DVec3::new(x, 0.0, z);
            let area = medir(pes.x, canto.x) * medir(pes.z, canto.z);
            achar_embaixo(mundo, canto).map(|bloco| (area, bloco))
        })
        .max_by(|(uma, _), (outra, _)| uma.total_cmp(outra))
        .map(|(_, bloco)| bloco)
}

#[cfg(test)]
mod testes;
