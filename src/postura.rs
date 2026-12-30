//! Como o corpo se mexe: parado, andando, correndo, agachado e no ar. Nada daqui volta para o
//! corpo de verdade: o caminho, a velocidade e o pulo são os mesmos com qualquer postura.

mod passada;

use std::f64::consts::{FRAC_PI_3, TAU};

use glam::{DVec2, DVec3, FloatExt};

use crate::{
    animacao::{ANDANDO, medir_ciclo},
    corpo::Corpo,
    mola::Mola,
    vulto::{Braco, Giro, LADOS, MEIO_DA_PERNA, Pe, Postura},
};
use passada::{Marcha, Passo, suavizar};

const MOLA_DO_RUMO: f64 = 14.0;
const MOLA_DO_JEITO: f64 = 14.0;
const MOLA_DO_PULO: f64 = 16.0;
/// Os pés precisam estar no chão logo que o corpo chega nele.
const MOLA_DA_CHEGADA: f64 = 45.0;
const MOLA_DO_POUSO: f64 = 11.0;

/// Quanto o quadril desce para cada bloco por segundo da queda, e o máximo, em blocos.
const DESCE_POR_VELOCIDADE: f64 = 0.018;
const DESCE_NO_MAXIMO: f64 = 0.3;

/// A velocidade para cima, em blocos por segundo, em que a pose de subir está inteira.
const SUBINDO: f64 = 8.0;

/// A velocidade de quem anda agachado, como parte da de quem anda.
const RITMO_AGACHADO: f64 = 0.3;
/// Agachado, o corpo anda pouco em cada passo do som. As pernas dão três passos curtos no
/// lugar de um, e o terceiro cai junto com ele.
const PASSOS_AGACHADO: f64 = 3.0;

/// Quanto o quadril fica abaixo da perna esticada, em blocos. Sem isso, a respiração tiraria os pés
/// do chão.
const JOELHO_SOLTO: f64 = 0.018;

/// Em segundos.
const RESPIRACAO: f64 = 3.6;

/// O que o corpo está fazendo, já com a passagem suave de uma coisa para a outra.
#[derive(Default)]
pub struct Gestos {
    /// A velocidade no chão do mundo, em X e Z. Vale 1 na de quem anda.
    rumo: [Mola; 2],
    corrida: Mola,
    agachado: Mola,
    no_ar: Mola,
    /// De -1, caindo, a 1, subindo. Em queda alta, passa de -1.
    subida: Mola,
    /// Quanto o quadril desceu no pouso, em blocos.
    pouso: Mola,
    /// Em que parte da respiração o corpo está, de 0 a 1.
    respiracao: f64,
}

impl Gestos {
    pub fn avancar(&mut self, corpo: &Corpo, segundos: f64) {
        let velocidade = corpo.medir_deslocamento();
        let rumo = [velocidade.x, velocidade.z];
        for (mola, alvo) in self.rumo.iter_mut().zip(rumo) {
            mola.avancar(alvo / ANDANDO, MOLA_DO_RUMO, segundos);
        }
        let no_ar = !corpo.esta_no_chao();
        let do_ar = if no_ar { MOLA_DO_PULO } else { MOLA_DA_CHEGADA };
        for (mola, alvo, forca) in [
            (&mut self.corrida, corpo.esta_correndo(), MOLA_DO_JEITO),
            (&mut self.agachado, corpo.esta_agachado(), MOLA_DO_JEITO),
            (&mut self.no_ar, no_ar, do_ar),
        ] {
            mola.avancar(f64::from(alvo), forca, segundos);
        }
        // Andando no chão, a altura não muda a pose. A do pulo começa sempre do meio.
        let subida = if no_ar { velocidade.y / SUBINDO } else { 0.0 };
        self.subida
            .avancar(subida.clamp(-1.5, 1.0), MOLA_DO_PULO, segundos);
        self.pouso.avancar(0.0, MOLA_DO_POUSO, segundos);
        self.respiracao = (self.respiracao + segundos / RESPIRACAO).fract();
    }

    /// Recebe a velocidade da queda, em blocos por segundo.
    pub fn pousar(&mut self, queda: f64) {
        let fundo = (queda * DESCE_POR_VELOCIDADE).min(DESCE_NO_MAXIMO);
        self.pouso.empurrar(fundo, MOLA_DO_POUSO);
    }

    /// Recebe quantos blocos o corpo já andou e, em radianos, para onde ele está virado e quanto
    /// olha para cima.
    pub fn posar(&self, andado: f64, direcao: f64, inclinacao: f64) -> Postura {
        let (seno, cosseno) = direcao.sin_cos();
        let para_o_corpo = |[x, z]: [f64; 2]| {
            // Para a direita e para a frente do corpo.
            DVec2::new(x * cosseno + z * seno, x * seno - z * cosseno)
        };
        let agachado = self.agachado.valor.clamp(0.0, 1.0);
        let momento = Momento {
            ciclo: medir_ciclo(andado),
            rumo: para_o_corpo(self.rumo.map(|mola| mola.valor)),
            arranco: para_o_corpo(self.rumo.map(|mola| mola.velocidade)),
            marcha: passada::ANDANDO
                .misturar(&passada::CORRENDO, self.corrida.valor.clamp(0.0, 1.0))
                .misturar(&passada::AGACHADO, agachado),
            agachado,
            no_ar: self.no_ar.valor.clamp(0.0, 1.0),
            subida: self.subida.valor,
            pouso: self.pouso.valor.clamp(0.0, DESCE_NO_MAXIMO),
            folego: (self.respiracao * TAU).sin(),
            inclinacao,
        };
        momento.posar()
    }
}

/// Tudo o que decide a pose de um quadro.
struct Momento {
    /// Em que parte do ciclo das pernas o pé direito está, de 0 a 1. Em zero, ele apoia.
    ciclo: f64,
    /// Para a direita e para a frente do corpo. Vale 1 na velocidade de quem anda.
    rumo: DVec2,
    /// Quanto o rumo muda por segundo.
    arranco: DVec2,
    marcha: Marcha,
    agachado: f64,
    no_ar: f64,
    subida: f64,
    pouso: f64,
    folego: f64,
    inclinacao: f64,
}

impl Momento {
    fn posar(&self) -> Postura {
        let volta_do_quadril = self.virar_o_quadril();
        let forca = self.medir_forca();
        let passada = (self.ciclo * TAU).cos() * forca * self.medir_sentido();
        let quadril = self.por_quadril(forca);
        Postura {
            quadril,
            volta_do_quadril: volta_do_quadril - passada * self.marcha.torcao * 0.35,
            tronco: self.por_tronco(volta_do_quadril, passada, forca),
            cabeca: Giro {
                para_a_frente: -self.inclinacao,
                ..Giro::default()
            },
            bracos: LADOS.map(|lado| self.por_braco(lado, passada, forca)),
            pes: LADOS.map(|lado| self.por_pe(lado, volta_do_quadril, quadril.y)),
        }
    }

    /// Quanto da passada aparece, de 0, parado ou no ar, a 1.
    fn medir_forca(&self) -> f64 {
        let inteira = 1.0.lerp(RITMO_AGACHADO, self.agachado);
        (self.rumo.length() / inteira).min(1.0) * (1.0 - self.no_ar)
    }

    /// De -1, andando de costas, a 1, andando para a frente ou de lado.
    fn medir_de_frente(&self) -> f64 {
        (1.0 + 3.0 * self.rumo.normalize_or_zero().y).clamp(-1.0, 1.0)
    }

    /// Quanto os braços e os ombros acompanham as pernas, e para que lado. Andando de lado, eles
    /// se mexem menos.
    fn medir_sentido(&self) -> f64 {
        self.medir_de_frente() * (0.4 + 0.6 * self.rumo.normalize_or_zero().y.abs())
    }

    /// Andando de lado, as pernas viram para o caminho e o peito continua de frente. De costas,
    /// elas viram para o lado contrário, e o corpo não cruza os pés.
    fn virar_o_quadril(&self) -> f64 {
        FRAC_PI_3 * self.rumo.normalize_or_zero().x * self.medir_de_frente() * self.medir_forca()
    }

    fn por_quadril(&self, forca: f64) -> DVec3 {
        let compasso = 1.0.lerp(PASSOS_AGACHADO, self.agachado.round());
        // O corpo está mais baixo no meio do apoio de cada pé, e o peso passa para esse pé.
        let batida = ((self.ciclo * compasso - 0.4 * self.marcha.no_chao) * 2.0 * TAU).cos();
        let peso = ((self.ciclo - 0.2) * TAU).cos();
        DVec3::new(
            0.015 * peso * forca,
            -self.marcha.desce * (0.5 + 0.5 * batida) * forca - JOELHO_SOLTO
                + 0.005 * self.folego * (1.0 - forca)
                - 0.08 * self.agachado
                - self.pouso,
            0.14 * self.agachado + 0.25 * self.pouso,
        )
    }

    fn por_tronco(&self, volta_do_quadril: f64, passada: f64, forca: f64) -> Giro {
        let batida = ((self.ciclo - 0.1) * 2.0 * TAU).cos() * forca;
        let para_o_caminho = (3.0 * self.rumo.y).clamp(-1.0, 1.0) * forca;
        // Agachado, o tronco pende mesmo parado ou de costas.
        let pende = self.marcha.tronco * para_o_caminho.lerp(1.0, self.agachado);
        Giro {
            para_a_frente: pende
                + 0.025 * batida
                + (0.012 * self.arranco.y).clamp(-0.16, 0.16) * (1.0 - self.no_ar)
                + 1.1 * self.pouso
                + self.no_ar * (0.1 + 0.06 * self.subida)
                - 0.025 * self.folego * (1.0 - forca)
                - 0.1 * self.inclinacao,
            para_a_direita: (0.05 * self.rumo.x + 0.01 * self.arranco.x).clamp(-0.14, 0.14),
            // Os ombros giram contra o quadril.
            volta: volta_do_quadril * 0.4 + passada * self.marcha.torcao,
        }
    }

    fn por_braco(&self, lado: f64, passada: f64, forca: f64) -> Braco {
        // O braço vai com a perna do outro lado.
        let vai = -lado * passada;
        let solto = Braco {
            para_a_frente: 0.02 + 0.03 * self.folego * (1.0 - forca),
            para_fora: 0.07 + 0.03 * self.folego * (1.0 - forca),
            cotovelo: 0.12,
        };
        let marcha = &self.marcha;
        let andando = Braco {
            para_a_frente: marcha.braco * (vai - 0.12) + 0.9 * marcha.tronco,
            para_fora: 0.06,
            // Dobra mais na frente do que atrás.
            cotovelo: marcha.cotovelo * (1.0 + 0.35 * vai),
        };
        // Quem agacha pendura os braços na frente do corpo.
        let parado = misturar_bracos(
            solto,
            Braco {
                para_a_frente: 0.45,
                para_fora: 0.08,
                cotovelo: 0.5,
            },
            self.agachado,
        );
        let subindo = self.subida.clamp(0.0, 1.0);
        let caindo = (-self.subida).clamp(0.0, 1.5);
        let no_ar = Braco {
            para_a_frente: 0.15 + 0.55 * subindo - 0.1 * caindo,
            para_fora: 0.3 + 0.15 * subindo + 0.65 * caindo,
            cotovelo: 0.45 + 0.25 * subindo,
        };
        let mut braco = misturar_bracos(
            misturar_bracos(parado, andando, forca),
            no_ar,
            suavizar(self.no_ar),
        );
        braco.para_a_frente += 1.2 * self.pouso;
        braco.para_fora += 1.4 * self.pouso;
        braco.cotovelo += 1.5 * self.pouso;
        braco
    }

    fn por_pe(&self, lado: f64, volta_do_quadril: f64, altura_do_quadril: f64) -> Pe {
        let ciclo = self.ciclo + if lado > 0.0 { 0.0 } else { 0.5 };
        let longo = self.marcha.achar_pe(ciclo.fract());
        let curto = passada::AGACHADO.achar_pe((ciclo * PASSOS_AGACHADO).fract());
        // Quem levanta já correndo não pode dar os passos curtos na velocidade nova.
        let depressa = suavizar((self.rumo.length() - RITMO_AGACHADO) / (1.0 - RITMO_AGACHADO));
        let curtos = self.agachado * (1.0 - depressa);
        let entre = |ler: fn(&Passo) -> f64| ler(&longo).lerp(ler(&curto), curtos);
        let inteiro = 1.0.lerp(RITMO_AGACHADO, self.agachado);
        // Sem dividir pelo tamanho do rumo, trocar de lado passa pelo pé parado.
        let caminho = (self.rumo / inteiro).clamp_length_max(1.0);
        let forca = caminho.length();
        let andou = caminho * entre(|passo| passo.a_frente);
        let (seno, cosseno) = volta_do_quadril.sin_cos();
        let afastado = lado * (MEIO_DA_PERNA + 0.02 * (1.0 - forca) + 0.03 * self.agachado);
        // Parado, um pé fica um dedo à frente do outro.
        let descanso = lado * -0.03 * (1.0 - forca);
        let no_chao = DVec3::new(
            afastado * cosseno + andou.x,
            entre(|passo| passo.altura) * forca,
            afastado * seno + descanso - andou.y,
        );
        let ponta = entre(|passo| passo.ponta) * forca * self.medir_sentido().max(-0.6);
        let (no_alto, ponta_no_alto) = self.por_pe_no_ar(lado);
        let mut sola = no_chao.lerp(no_alto, self.no_ar);
        // Com o quadril baixo, sobra pouco lugar para a perna. Um pé que subisse o mesmo tanto quase
        // encostaria nele, e o joelho daria um tranco.
        sola.y *= (1.0 + 2.4 * altura_do_quadril).clamp(0.2, 1.0);
        Pe {
            sola,
            ponta: ponta.lerp(ponta_no_alto, self.no_ar),
        }
    }

    /// Subindo, os joelhos sobem, um mais que o outro. Caindo, as pernas descem para o chão.
    fn por_pe_no_ar(&self, lado: f64) -> (DVec3, f64) {
        let subindo = suavizar(0.5 + 0.5 * self.subida);
        // Quem vai na frente é a perna que já ia no passo.
        let na_frente = 0.5 + 0.5 * lado * (self.ciclo * TAU).cos();
        let sola = DVec3::new(
            lado * (MEIO_DA_PERNA + 0.03),
            0.06 + subindo * 0.06.lerp(0.24, na_frente),
            0.2.lerp(-0.16, na_frente) * (0.45 + 0.55 * subindo),
        );
        (sola, (-0.75).lerp(-0.2, na_frente) * (0.4 + 0.6 * subindo))
    }
}

fn misturar_bracos(um: Braco, outro: Braco, quanto: f64) -> Braco {
    Braco {
        para_a_frente: um.para_a_frente.lerp(outro.para_a_frente, quanto),
        para_fora: um.para_fora.lerp(outro.para_fora, quanto),
        cotovelo: um.cotovelo.lerp(outro.cotovelo, quanto),
    }
}

#[cfg(test)]
mod testes;
