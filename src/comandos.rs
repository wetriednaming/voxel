use winit::keyboard::KeyCode;

/// O que o jogador pede em um passo do corpo.
#[derive(Clone, Copy, Default)]
pub struct Pedido {
    /// De -1, para a esquerda, a 1, para a direita.
    pub lado: f64,
    /// De -1, para trás, a 1, para a frente.
    pub frente: f64,
    /// Quantas vezes a tecla de ir para a frente desceu desde o passo anterior. Dois
    /// toques rápidos podem parecer uma tecla segurada para quem só olha nos passos.
    pub toques_na_frente: u32,
    pub pular: bool,
    pub correr: bool,
    pub agachar: bool,
}

#[derive(Default)]
struct Tecla {
    esta_apertada: bool,
    /// Um toque mais curto que o passo do corpo começa e termina entre duas leituras.
    /// Contar os toques impede que eles se percam.
    toques: u32,
}

impl Tecla {
    /// O sistema repete o aviso de uma tecla segurada. A repetição não é um toque.
    fn mudar(&mut self, apertou: bool) {
        if apertou && !self.esta_apertada {
            self.toques += 1;
        }
        self.esta_apertada = apertou;
    }

    fn ler(&mut self) -> bool {
        let toques = std::mem::take(&mut self.toques);
        toques > 0 || self.esta_apertada
    }
}

#[derive(Default)]
pub struct Comandos {
    frente: Tecla,
    tras: Tecla,
    esquerda: Tecla,
    direita: Tecla,
    pular: Tecla,
    correr: Tecla,
    agachar: Tecla,
}

impl Comandos {
    pub fn mudar(&mut self, tecla: KeyCode, apertou: bool) {
        let tecla = match tecla {
            KeyCode::KeyW => &mut self.frente,
            KeyCode::KeyS => &mut self.tras,
            KeyCode::KeyA => &mut self.esquerda,
            KeyCode::KeyD => &mut self.direita,
            KeyCode::Space => &mut self.pular,
            KeyCode::ControlLeft => &mut self.correr,
            KeyCode::ShiftLeft => &mut self.agachar,
            _ => return,
        };
        tecla.mudar(apertou);
    }

    /// Precisa ser chamada uma vez por passo do corpo, porque gasta os toques curtos.
    pub fn ler(&mut self) -> Pedido {
        let toques_na_frente = self.frente.toques;
        let (frente, tras) = (self.frente.ler(), self.tras.ler());
        let (esquerda, direita) = (self.esquerda.ler(), self.direita.ler());
        Pedido {
            lado: f64::from(direita) - f64::from(esquerda),
            frente: f64::from(frente) - f64::from(tras),
            toques_na_frente,
            pular: self.pular.ler(),
            correr: self.correr.ler(),
            agachar: self.agachar.ler(),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn um_toque_curto_nao_se_perde() {
        let mut comandos = Comandos::default();
        comandos.mudar(KeyCode::Space, true);
        comandos.mudar(KeyCode::Space, false);
        assert!(comandos.ler().pular);
        assert!(!comandos.ler().pular);
    }

    #[test]
    fn a_repeticao_da_tecla_segurada_nao_conta_como_toque() {
        let mut comandos = Comandos::default();
        for _ in 0..5 {
            comandos.mudar(KeyCode::KeyW, true);
        }
        assert_eq!(comandos.ler().toques_na_frente, 1);
        comandos.mudar(KeyCode::KeyW, true);
        assert_eq!(comandos.ler().toques_na_frente, 0);
        comandos.mudar(KeyCode::KeyW, false);
        comandos.mudar(KeyCode::KeyW, true);
        assert_eq!(comandos.ler().toques_na_frente, 1);
    }

    #[test]
    fn a_tecla_segurada_vale_em_todo_passo() {
        let mut comandos = Comandos::default();
        comandos.mudar(KeyCode::KeyW, true);
        assert_eq!((comandos.ler().frente, comandos.ler().frente), (1.0, 1.0));
        comandos.mudar(KeyCode::KeyS, true);
        assert_eq!(comandos.ler().frente, 0.0);
    }
}
