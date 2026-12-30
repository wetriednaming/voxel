use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec3, Mat4, Vec4};

use crate::caixa::Caixa;

/// Nada mais perto que isto aparece, em blocos.
const PERTO: f32 = 0.05;

/// Até onde a imagem pode alcançar para cada lado no lugar mais perto que aparece, em blocos. Os
/// olhos chegam a 0,3 da parede. Mais larga que isso, a imagem começaria dentro dela.
const MEIA_LARGURA: f32 = 0.2;

/// Para onde o jogador olha, em radianos.
///
/// O giro recebe só o quanto o mouse andou, e nunca o tempo do quadro. Por isso a
/// sensibilidade não muda quando o jogo pesa.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Camera {
    /// Zero olha para o norte, no sentido negativo de Z. Cresce para a direita.
    direcao: f64,
    /// Zero olha para o horizonte. Cresce para cima.
    inclinacao: f64,
}

impl Camera {
    /// Precisa ser chamada a cada aviso do mouse. Somar os avisos e girar uma vez
    /// por quadro faria o limite de cima e de baixo depender do ritmo do jogo.
    pub fn girar(&mut self, (x, y): (f64, f64), graus_por_unidade: f64) {
        let ganho = graus_por_unidade.to_radians();
        // Sem dar a volta, a direção perderia precisão depois de muitos giros.
        self.direcao = (self.direcao + x * ganho).rem_euclid(TAU);
        // O mouse conta para baixo.
        self.inclinacao = (self.inclinacao - y * ganho).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    /// Em radianos, para a direita a partir do norte.
    pub fn direcao(&self) -> f64 {
        self.direcao
    }

    /// Em radianos, para cima a partir do horizonte.
    pub fn inclinacao(&self) -> f64 {
        self.inclinacao
    }

    /// Para onde ela olha no mundo, com tamanho 1.
    pub fn medir_frente(&self) -> DVec3 {
        let (seno, cosseno) = self.direcao.sin_cos();
        let (sobe, deitado) = self.inclinacao.sin_cos();
        DVec3::new(seno * deitado, sobe, -cosseno * deitado)
    }

    /// A câmera que olha para o lado contrário, como em um espelho à frente do jogador.
    pub fn virar(&self) -> Self {
        Self {
            direcao: (self.direcao + PI).rem_euclid(TAU),
            inclinacao: -self.inclinacao,
        }
    }

    /// O espaço logo à frente da câmera, que não aparece na imagem. O que entra nele é visto por
    /// dentro. Quanto maior o campo de visão e mais larga a janela, maior ele fica.
    pub fn medir_espaco_cego(&self, campo_de_visao: f32, proporcao: f32) -> Caixa {
        let frente = self.medir_frente();
        let (seno, cosseno) = self.direcao.sin_cos();
        let direita = DVec3::new(cosseno, 0.0, seno);
        let fundo = f64::from(achar_o_perto(campo_de_visao, proporcao));
        let altura = fundo * f64::from(campo_de_visao / 2.0).tan();
        let largura = altura * f64::from(proporcao);
        Caixa {
            centro: frente * fundo / 2.0,
            meios: [
                direita * largura,
                direita.cross(frente) * altura,
                frente * fundo / 2.0,
            ],
        }
    }

    /// Leva um ponto para o lugar dele na tela. O ponto é medido em blocos, a partir
    /// dos olhos: longe do zero, um `f32` não guardaria o lugar exato no mundo.
    pub fn calcular_visao(&self, campo_de_visao: f32, proporcao: f32) -> Mat4 {
        projetar(campo_de_visao, proporcao)
            * Mat4::from_rotation_x(-self.inclinacao as f32)
            * Mat4::from_rotation_y(self.direcao as f32)
    }
}

/// Em janelas muito largas com a visão aberta, o mais perto que aparece fica ainda mais perto.
fn achar_o_perto(campo_de_visao: f32, proporcao: f32) -> f32 {
    let abertura = (campo_de_visao / 2.0).tan() * proporcao;
    PERTO.min(MEIA_LARGURA / abertura)
}

/// A profundidade vai de 1, bem perto, a 0, no infinito. Assim a precisão sobra
/// longe, onde ela costuma faltar, e o mundo não tem um fim cortado.
fn projetar(campo_de_visao: f32, proporcao: f32) -> Mat4 {
    let zoom = 1.0 / (campo_de_visao / 2.0).tan();
    Mat4::from_cols(
        Vec4::new(zoom / proporcao, 0.0, 0.0, 0.0),
        // No Vulkan, o Y da tela cresce para baixo.
        Vec4::new(0.0, -zoom, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, -1.0),
        Vec4::new(0.0, 0.0, achar_o_perto(campo_de_visao, proporcao), 0.0),
    )
}

#[cfg(test)]
mod testes {
    use glam::Vec3;

    use super::*;

    const GANHO: f64 = 0.15;

    /// Joga o mesmo movimento em um ritmo de quadros e devolve a câmera de cada quadro.
    fn jogar(movimento: &[(f64, f64)], avisos_por_quadro: usize) -> Vec<Camera> {
        let mut camera = Camera::default();
        movimento
            .chunks(avisos_por_quadro)
            .map(|avisos| {
                for aviso in avisos {
                    camera.girar(*aviso, GANHO);
                }
                camera
            })
            .collect()
    }

    /// Onde um ponto cai na tela, de -1 a 1. `None` quando está atrás.
    fn achar_na_tela(camera: &Camera, ponto: Vec3) -> Option<(f32, f32)> {
        let visao = camera.calcular_visao(70_f32.to_radians(), 16.0 / 9.0);
        let lugar = visao * ponto.extend(1.0);
        (lugar.w > 0.0).then(|| (lugar.x / lugar.w, lugar.y / lugar.w))
    }

    #[test]
    fn so_a_janela_muito_larga_muda_o_mais_perto_que_aparece() {
        let maior_campo = 124_f32.to_radians();
        assert_eq!(achar_o_perto(maior_campo, 16.0 / 9.0), PERTO);
        assert_eq!(achar_o_perto(70_f32.to_radians(), 32.0 / 9.0), PERTO);
        assert!(achar_o_perto(maior_campo, 32.0 / 9.0) < PERTO);
    }

    #[test]
    fn a_sensibilidade_e_a_mesma_com_o_jogo_rapido_e_com_o_jogo_pesado() {
        // Um segundo de um mouse de 1000 Hz, que também bate no limite de cima e volta.
        let movimento: Vec<_> = (0..1000)
            .map(|aviso| (3.0, if aviso < 700 { -2.0 } else { 1.0 }))
            .collect();
        let rapido = jogar(&movimento, 1);
        let pesado = jogar(&movimento, 100);
        assert_eq!((rapido.len(), pesado.len()), (1000, 10));
        for (quadro, camera) in pesado.iter().enumerate() {
            assert_eq!(*camera, rapido[quadro * 100 + 99]);
        }
    }

    #[test]
    fn juntar_o_movimento_em_menos_avisos_gira_o_mesmo() {
        let mut aos_poucos = Camera::default();
        for _ in 0..500 {
            aos_poucos.girar((1.0, -1.0), GANHO);
        }
        let mut de_uma_vez = Camera::default();
        de_uma_vez.girar((500.0, -500.0), GANHO);
        assert!((aos_poucos.direcao - de_uma_vez.direcao).abs() < 1e-9);
        assert!((aos_poucos.inclinacao - de_uma_vez.inclinacao).abs() < 1e-9);
        assert!((de_uma_vez.direcao.to_degrees() - 75.0).abs() < 1e-9);
    }

    #[test]
    fn a_camera_nao_passa_de_reto_para_cima_nem_de_reto_para_baixo() {
        let mut camera = Camera::default();
        camera.girar((0.0, -1e6), GANHO);
        assert_eq!(camera.inclinacao, FRAC_PI_2);
        camera.girar((0.0, 1e6), GANHO);
        assert_eq!(camera.inclinacao, -FRAC_PI_2);
        // No limite, qualquer volta já responde.
        camera.girar((0.0, -1.0), GANHO);
        assert!(camera.inclinacao > -FRAC_PI_2);
    }

    #[test]
    fn o_ponto_a_frente_dos_olhos_fica_no_meio_da_tela() {
        let (x, y) = achar_na_tela(&Camera::default(), Vec3::new(0.0, 0.0, -5.0)).unwrap();
        assert!(x.abs() < 1e-6 && y.abs() < 1e-6);
        assert_eq!(
            achar_na_tela(&Camera::default(), Vec3::new(0.0, 0.0, 5.0)),
            None
        );
    }

    #[test]
    fn o_mundo_vai_para_o_lado_contrario_do_mouse() {
        let ponto = Vec3::new(0.0, 0.0, -5.0);
        let mut para_a_direita = Camera::default();
        para_a_direita.girar((100.0, 0.0), GANHO);
        assert!(achar_na_tela(&para_a_direita, ponto).unwrap().0 < 0.0);
        let mut para_cima = Camera::default();
        para_cima.girar((0.0, -100.0), GANHO);
        assert!(achar_na_tela(&para_cima, ponto).unwrap().1 > 0.0);
    }

    #[test]
    fn um_quarto_de_volta_para_a_direita_olha_para_o_leste() {
        let mut camera = Camera::default();
        camera.girar((600.0, 0.0), GANHO);
        let (x, _) = achar_na_tela(&camera, Vec3::new(5.0, 0.0, 0.0)).unwrap();
        assert!(x.abs() < 1e-5);
    }

    #[test]
    fn a_frente_e_o_meio_da_tela_e_a_camera_virada_ve_o_contrario() {
        for (direcao, inclinacao) in [(0.0, 0.0), (400.0, -200.0), (-900.0, 350.0)] {
            let mut camera = Camera::default();
            camera.girar((direcao, inclinacao), GANHO);
            let frente = camera.medir_frente();
            let (x, y) = achar_na_tela(&camera, frente.as_vec3() * 5.0).unwrap();
            assert!(x.abs() < 1e-5 && y.abs() < 1e-5);
            assert!((camera.virar().medir_frente() + frente).length() < 1e-12);
        }
    }

    #[test]
    fn o_campo_de_visao_vai_ate_a_borda_da_tela() {
        // A 35° do centro, o ponto fica na borda de cima de um campo de 70°.
        let altura = 5.0 * 35_f32.to_radians().tan();
        let (_, y) = achar_na_tela(&Camera::default(), Vec3::new(0.0, altura, -5.0)).unwrap();
        assert!((y + 1.0).abs() < 1e-5);
    }
}
