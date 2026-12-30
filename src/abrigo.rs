//! Quanto o lugar onde o jogador está é fechado, como uma caverna ou uma casa.

use std::f64::consts::TAU;

use glam::{DVec3, IVec3};

use crate::mundo::{MAIOR, Mundo};

/// Para quantos lados os olhos procuram um lugar aberto. Cada um ocupa um bit.
const LADOS: u32 = u64::BITS;
/// Quantos lados são olhados em cada passo do jogo. Uma volta inteira leva quatro passos.
const POR_PASSO: u32 = 16;
/// Quem enxerga mais longe que isto, em blocos, está em um lugar aberto.
const LONGE: f64 = 32.0;
/// A cada tantos segundos, sobra um terço do que falta para os olhos se acostumarem.
const COSTUME: f64 = 0.5;

#[derive(Default)]
pub struct Abrigo {
    /// Um bit por lado, aceso quando os olhos só alcançam um lugar coberto.
    cobertos: u64,
    proximo: u32,
    quanto: f64,
}

impl Abrigo {
    /// Precisa ser chamada a cada passo do jogo.
    pub fn olhar(&mut self, mundo: &Mundo, olhos: DVec3) {
        for _ in 0..POR_PASSO {
            let bit = 1 << self.proximo;
            self.cobertos &= !bit;
            if so_ve_coberto(mundo, olhos, apontar(self.proximo)) {
                self.cobertos |= bit;
            }
            self.proximo = (self.proximo + 1) % LADOS;
        }
    }

    /// Sair de uma caverna não muda o ar de uma vez.
    pub fn acostumar(&mut self, segundos: f64) {
        let parte = 1.0 - (-segundos / COSTUME).exp();
        self.quanto += (contar(self.cobertos) - self.quanto) * parte;
    }

    /// De 0, no campo aberto, a 1, sem nada aberto à vista.
    pub fn ler(&self) -> f32 {
        self.quanto as f32
    }
}

/// O mesmo, na hora e olhando para todos os lados.
pub fn medir(mundo: &Mundo, olhos: DVec3) -> f32 {
    let cobertos = (0..LADOS)
        .filter(|lado| so_ve_coberto(mundo, olhos, apontar(*lado)))
        .fold(0, |cobertos, lado| cobertos | 1 << lado);
    contar(cobertos) as f32
}

fn contar(cobertos: u64) -> f64 {
    f64::from(cobertos.count_ones()) / f64::from(LADOS)
}

/// Os lados se espalham por igual, de cima da cabeça até os pés.
fn apontar(lado: u32) -> DVec3 {
    let altura = 1.0 - 2.0 * (f64::from(lado) + 0.5) / f64::from(LADOS);
    // Girar pela proporção áurea nunca põe dois lados na mesma fileira.
    let (seno, cosseno) = (f64::from(lado) * TAU * 0.618_034).sin_cos();
    let raio = (1.0 - altura * altura).sqrt();
    DVec3::new(cosseno * raio, altura, seno * raio)
}

/// Debaixo de uma ponte há um teto, mas dali se vê o campo. O que conta é o teto do lugar
/// onde a vista para.
fn so_ve_coberto(mundo: &Mundo, olhos: DVec3, direcao: DVec3) -> bool {
    achar_onde_para(mundo, olhos, direcao).is_some_and(|lugar| tem_teto(mundo, lugar))
}

fn tem_teto(mundo: &Mundo, lugar: IVec3) -> bool {
    (lugar.y + 1..MAIOR.y).any(|y| mundo.tem_bloco(lugar.with_y(y)))
}

/// O último lugar vazio antes de um bloco. Passa de um em um, sempre pela divisa mais próxima.
fn achar_onde_para(mundo: &Mundo, olhos: DVec3, direcao: DVec3) -> Option<IVec3> {
    let mut lugar = olhos.floor().as_ivec3();
    let por_bloco = direcao.abs().recip();
    let dentro = olhos - olhos.floor();
    let mut falta = DVec3::select(direcao.cmpgt(DVec3::ZERO), 1.0 - dentro, dentro) * por_bloco;
    loop {
        let eixo = falta.min_position();
        if falta[eixo] > LONGE {
            return None;
        }
        let antes = lugar;
        lugar[eixo] += if direcao[eixo] > 0.0 { 1 } else { -1 };
        falta[eixo] += por_bloco[eixo];
        if mundo.tem_bloco(lugar) {
            return Some(antes);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{mundo::Bloco, terreno};

    const OLHOS: DVec3 = DVec3::new(0.5, 1.62, 0.5);

    /// Uma sala de pedra em volta dos olhos, com espaço para andar.
    fn montar_sala() -> Mundo {
        let mut mundo = Mundo::plano();
        let pedra = Some(Bloco::Pedra);
        mundo.encher(IVec3::new(-3, 0, -3), IVec3::new(4, 5, 4), pedra);
        mundo.encher(IVec3::new(-2, 0, -2), IVec3::new(3, 4, 3), None);
        mundo
    }

    #[test]
    fn o_campo_e_aberto_e_a_sala_e_fechada() {
        assert_eq!(medir(&Mundo::plano(), OLHOS), 0.0);
        assert_eq!(medir(&montar_sala(), OLHOS), 1.0);
    }

    #[test]
    fn um_buraco_no_teto_abre_so_um_pouco() {
        let mut mundo = montar_sala();
        mundo.encher(IVec3::new(0, 4, 0), IVec3::new(1, 5, 1), None);
        let abrigo = medir(&mundo, OLHOS);
        assert!((0.9..1.0).contains(&abrigo), "{abrigo}");
    }

    #[test]
    fn debaixo_da_ponte_e_mais_aberto_que_na_gruta() {
        let mundo = terreno::montar();
        let gruta = medir(&mundo, DVec3::new(-10.5, 1.62, -14.5));
        let ponte = medir(&mundo, DVec3::new(0.5, 0.62, -17.5));
        assert!(gruta > 0.9 && ponte < 0.8, "{gruta} e {ponte}");
    }

    #[test]
    fn entrar_na_sala_muda_o_abrigo_aos_poucos() {
        let mundo = montar_sala();
        let mut abrigo = Abrigo::default();
        let mut antes = 0.0;
        for passo in 0..60 {
            abrigo.olhar(&mundo, OLHOS);
            for _ in 0..12 {
                abrigo.acostumar(0.05 / 12.0);
                let agora = abrigo.ler();
                assert!((0.0..0.01).contains(&(agora - antes)), "no passo {passo}");
                antes = agora;
            }
        }
        // Três segundos depois, os olhos já se acostumaram.
        assert!(antes > 0.99, "{antes}");
    }
}
