//! O terreno de teste da etapa Andar. O jogador nasce em zero e olha para o norte, onde
//! o Z diminui. As medidas da escada, dos vãos e do corredor são as que o Arthur já
//! testou, e o resto do terreno cresce em volta delas.

use glam::IVec3;

use crate::mundo::{Bloco, MAIOR, MENOR, Mundo};

/// Canto menor, tamanho e bloco de cada caixa. Quem vem depois cobre quem veio antes.
const CAIXAS: [([i32; 3], [i32; 3], Bloco); 15] = [
    // A escada que sobe até o primeiro barranco.
    ([-1, 0, -8], [3, 1, 1], Bloco::Pedregulho),
    ([-1, 0, -9], [3, 2, 1], Bloco::Pedregulho),
    // O que sobrou de uma ponte, com vãos de 2, 3 e 4 blocos.
    ([-1, -1, -20], [1, 3, 1], Bloco::Tronco),
    ([1, -1, -20], [1, 3, 1], Bloco::Tronco),
    ([-1, -1, -17], [1, 3, 1], Bloco::Tronco),
    ([1, -1, -17], [1, 3, 1], Bloco::Tronco),
    ([-1, 2, -20], [3, 1, 4], Bloco::Tabua),
    ([-1, -1, -25], [1, 3, 1], Bloco::Tronco),
    ([1, -1, -25], [1, 3, 1], Bloco::Tronco),
    ([-1, 2, -27], [3, 1, 4], Bloco::Tabua),
    // Colunas soltas, para pular de uma em uma.
    ([7, -1, -18], [1, 2, 1], Bloco::Pedregulho),
    ([9, -1, -20], [1, 2, 1], Bloco::Pedregulho),
    ([7, -1, -22], [1, 3, 1], Bloco::Pedregulho),
    ([9, -1, -25], [1, 3, 1], Bloco::Pedregulho),
    ([7, -1, -28], [1, 4, 1], Bloco::Pedregulho),
];

/// Os troncos do bosque ficam a um bloco um do outro, para contornar as quinas.
const BOSQUE: [[i32; 2]; 9] = [
    [6, -9],
    [8, -9],
    [10, -9],
    [6, -11],
    [8, -11],
    [10, -11],
    [6, -13],
    [8, -13],
    [10, -13],
];

/// X, Z e altura do tronco das árvores soltas.
const ARVORES: [[i32; 3]; 12] = [
    [-20, 6, 5],
    [-13, 13, 4],
    [18, 8, 5],
    [9, 15, 4],
    [30, -2, 5],
    [22, -14, 4],
    [19, -26, 5],
    [-23, -8, 4],
    [-27, -26, 5],
    [-14, -46, 5],
    [9, -47, 4],
    [18, -52, 5],
];

/// Os vãos passam por cima de um rio seco. As margens são tortas, uma medida por coluna.
const MARGENS: [i32; 12] = [0, 0, 1, 2, 2, 1, 1, 0, 0, 1, 1, 0];

pub fn montar() -> Mundo {
    let mut mundo = Mundo::plano();
    cavar_o_rio(&mut mundo);
    // O morro do norte, onde a ponte chegava.
    levantar(&mut mundo, |x, z| medir_morro(x, z, [0, -51], [30, 18], 10));
    aplainar(&mut mundo, [-4, -36], [6, 5], 3);
    // O barranco do leste é reto de um lado, para correr raspando.
    levantar(&mut mundo, |x, z| {
        let esta_no_barranco = (14..24).contains(&x) && (-30..-6).contains(&z);
        let morro = medir_morro(x, z, [23, -18], [16, 17], 7);
        if x < 14 {
            0
        } else if esta_no_barranco {
            morro.max(3)
        } else {
            morro
        }
    });
    aplainar(&mut mundo, [-3, -14], [8, 5], 3);
    levantar_a_rocha(&mut mundo);
    cavar_a_gruta(&mut mundo);
    plantar_o_bosque(&mut mundo);
    for (menor, tamanho, bloco) in CAIXAS {
        let menor = IVec3::from_array(menor);
        mundo.encher(menor, menor + IVec3::from_array(tamanho), Some(bloco));
    }
    for [x, z, altura] in ARVORES {
        plantar(&mut mundo, x, z, altura);
    }
    mundo
}

fn cavar_o_rio(mundo: &mut Mundo) {
    // Para antes do barranco do leste, para sobrar uma faixa plana ao lado da parede.
    for x in -26_i32..12 {
        let torta = MARGENS[x.rem_euclid(12) as usize];
        let ponta = (-22 - x).max(0);
        let (norte, sul) = (
            -30 + torta + ponta,
            -15 - MARGENS[(x + 5).rem_euclid(12) as usize],
        );
        let coluna = |y, z| IVec3::new(x, y, z);
        mundo.encher(
            coluna(-2, norte - 1),
            coluna(0, sul + 2) + IVec3::X,
            Some(Bloco::Areia),
        );
        mundo.encher(coluna(-1, norte), coluna(0, sul + 1) + IVec3::X, None);
    }
}

/// A altura de um morro em uma coluna. Fora dele, zero. As ondas entortam o contorno,
/// porque um morro redondo pareceria uma pilha de pratos.
fn medir_morro(x: i32, z: i32, meio: [i32; 2], raio: [i32; 2], altura: i32) -> i32 {
    let longe = |lugar: i32, eixo: usize| f64::from(lugar - meio[eixo]) / f64::from(raio[eixo]);
    let (dx, dz) = (longe(x, 0), longe(z, 1));
    let volta = dz.atan2(dx);
    let ondas = 0.16 * (3.0 * volta + 0.9).sin() + 0.09 * (7.0 * volta + 5.0 * dx).sin();
    let resto = 1.0 - (dx * dx + dz * dz) * (1.0 + ondas);
    let caroco = 0.7 * (f64::from(x) * 0.55).sin() * (f64::from(z) * 0.48 + 1.0).sin();
    if resto <= 0.0 {
        return 0;
    }
    (f64::from(altura) * resto + caroco).round().max(0.0) as i32
}

/// Põe terra em cada coluna até a altura pedida, com pedra no fundo e grama em cima.
fn levantar(mundo: &mut Mundo, medir: impl Fn(i32, i32) -> i32) {
    for x in MENOR.x..MAIOR.x {
        for z in MENOR.z..MAIOR.z {
            let altura = medir(x, z);
            if altura > 0 {
                encher_coluna(mundo, x, z, altura);
            }
        }
    }
}

fn encher_coluna(mundo: &mut Mundo, x: i32, z: i32, altura: i32) {
    for y in -2..altura {
        let bloco = match altura - y {
            1 => Bloco::Grama,
            2 | 3 => Bloco::Terra,
            _ => Bloco::Pedra,
        };
        let lugar = IVec3::new(x, y, z);
        mundo.encher(lugar, lugar + IVec3::ONE, Some(bloco));
    }
}

/// Deixa um retângulo inteiro na mesma altura.
fn aplainar(mundo: &mut Mundo, [x, z]: [i32; 2], [largura, fundo]: [i32; 2], altura: i32) {
    let menor = IVec3::new(x, altura, z);
    mundo.encher(menor, IVec3::new(x + largura, MAIOR.y, z + fundo), None);
    for x in x..x + largura {
        for z in z..z + fundo {
            encher_coluna(mundo, x, z, altura);
        }
    }
}

/// A rocha do oeste, com uma fenda de um bloco de largura. A metade do norte tem teto
/// baixo.
fn levantar_a_rocha(mundo: &mut Mundo) {
    for x in -14..-3 {
        for z in -20..-6 {
            let altura = 3 + medir_morro(x, z, [-9, -15], [6, 8], 3);
            let lugar = IVec3::new(x, -1, z);
            let topo = IVec3::new(x + 1, altura, z + 1);
            mundo.encher(lugar, topo, Some(Bloco::Pedra));
            // Pedras soltas em volta da entrada e no pé da rocha.
            if (x * 5 + z * 3).rem_euclid(7) < 2 {
                mundo.encher(lugar, topo.with_y(1), Some(Bloco::Pedregulho));
            }
        }
    }
    let fenda = IVec3::new(-8, 0, -20);
    mundo.encher(fenda, IVec3::new(-7, 2, -14), None);
    mundo.encher(fenda.with_z(-14), IVec3::new(-7, MAIOR.y, -6), None);
}

/// Uma sala dentro da rocha, para ver o sol entrar no escuro. De manhã e ao meio-dia, ele passa
/// pelo buraco do teto. No entardecer, pela porta.
fn cavar_a_gruta(mundo: &mut Mundo) {
    mundo.encher(IVec3::new(-13, 0, -18), IVec3::new(-9, 4, -13), None);
    let porta = IVec3::new(-14, 0, -16);
    mundo.encher(porta, porta + IVec3::new(1, 2, 1), None);
    let buraco = IVec3::new(-12, 4, -15);
    mundo.encher(buraco, buraco.with_y(MAIOR.y) + IVec3::new(1, 0, 1), None);
}

fn plantar_o_bosque(mundo: &mut Mundo) {
    let (menor, maior) = (IVec3::new(5, 4, -14), IVec3::new(12, 6, -7));
    mundo.encher(menor, maior, Some(Bloco::Folha));
    for (x, z) in [(5, -14), (11, -14), (5, -8), (11, -8)] {
        mundo.encher(IVec3::new(x, 4, z), IVec3::new(x + 1, 6, z + 1), None);
    }
    for [x, z] in BOSQUE {
        let raiz = IVec3::new(x, 0, z);
        mundo.encher(raiz, raiz + IVec3::new(1, 5, 1), Some(Bloco::Tronco));
    }
}

fn plantar(mundo: &mut Mundo, x: i32, z: i32, altura: i32) {
    let solo = (MENOR.y..MAIOR.y)
        .rev()
        .find(|y| mundo.tem_bloco(IVec3::new(x, *y, z)));
    let raiz = IVec3::new(x, solo.map_or(0, |y| y + 1), z);
    let copa = raiz + IVec3::Y * altura;
    for (y, raio) in [(-2, 2), (-1, 2), (0, 1), (1, 1)] {
        for dx in -raio..=raio {
            for dz in -raio..=raio {
                // Sem as quinas, a copa fica redonda.
                if dx * dx + dz * dz < 2 * raio * raio {
                    let lugar = copa + IVec3::new(dx, y, dz);
                    mundo.encher(lugar, lugar + IVec3::ONE, Some(Bloco::Folha));
                }
            }
        }
    }
    mundo.encher(raiz, copa + IVec3::new(1, 0, 1), Some(Bloco::Tronco));
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Onde pisa quem cai em uma coluna, por baixo de um limite.
    fn achar_topo(mundo: &Mundo, x: i32, z: i32, ate: i32) -> i32 {
        (MENOR.y..ate)
            .rev()
            .find(|y| mundo.tem_bloco(IVec3::new(x, *y, z)))
            .map_or(MENOR.y, |y| y + 1)
    }

    #[test]
    fn o_jogador_nasce_livre_e_a_escada_sobe_de_um_em_um() {
        let mundo = montar();
        let degraus: Vec<_> = [0, -7, -8, -9, -10]
            .map(|z| achar_topo(&mundo, 0, z, MAIOR.y))
            .to_vec();
        assert_eq!(degraus, [0, 0, 1, 2, 3]);
    }

    #[test]
    fn a_ponte_tem_vaos_de_dois_tres_e_quatro_blocos() {
        let mundo = montar();
        let mut vaos = Vec::new();
        let mut vao = 0;
        for z in (-36..-9).rev() {
            if achar_topo(&mundo, 0, z, MAIOR.y) == 3 {
                if vao > 0 {
                    vaos.push(vao);
                }
                vao = 0;
            } else {
                vao += 1;
            }
        }
        assert_eq!(vaos, [2, 3, 4]);
    }

    #[test]
    fn a_fenda_tem_um_bloco_de_largura_e_teto_baixo_na_metade() {
        let mundo = montar();
        for z in -20..-6 {
            for y in 0..2 {
                assert!(!mundo.tem_bloco(IVec3::new(-8, y, z)));
                assert!(mundo.tem_bloco(IVec3::new(-9, y, z)));
                assert!(mundo.tem_bloco(IVec3::new(-7, y, z)));
            }
            assert_eq!(mundo.tem_bloco(IVec3::new(-8, 2, z)), z < -14);
        }
    }

    #[test]
    fn a_gruta_so_abre_pela_porta_e_pelo_teto() {
        let mundo = montar();
        let (menor, maior) = (IVec3::new(-13, 0, -18), IVec3::new(-9, 4, -13));
        let mut abertos = Vec::new();
        for x in menor.x - 1..=maior.x {
            for y in menor.y..=maior.y {
                for z in menor.z - 1..=maior.z {
                    let lugar = IVec3::new(x, y, z);
                    let fora = (lugar.cmplt(menor) | lugar.cmpge(maior)).bitmask();
                    // A luz não passa por uma quina, então só conta quem encosta na sala.
                    if fora.count_ones() == 1 && !mundo.tem_bloco(lugar) {
                        abertos.push([x, y, z]);
                    }
                }
            }
        }
        assert_eq!(abertos, [[-14, 0, -16], [-14, 1, -16], [-12, 4, -15]]);
    }

    #[test]
    fn o_barranco_e_reto_para_correr_raspando() {
        let mundo = montar();
        for z in -30..-6 {
            assert!((0..3).all(|y| mundo.tem_bloco(IVec3::new(14, y, z))));
            assert!((0..3).all(|y| !mundo.tem_bloco(IVec3::new(13, y, z))));
        }
    }

    #[test]
    fn os_oito_blocos_aparecem() {
        let mundo = montar();
        let mut vistos = Vec::new();
        for x in MENOR.x..MAIOR.x {
            for y in -1..MAIOR.y {
                for z in MENOR.z..MAIOR.z {
                    let bloco = mundo.achar(IVec3::new(x, y, z));
                    if let Some(bloco) = bloco
                        && !vistos.contains(&bloco)
                    {
                        vistos.push(bloco);
                    }
                }
            }
        }
        assert_eq!(vistos.len(), 8);
    }

    /// Quem cai no rio precisa conseguir sair com um pulo.
    #[test]
    fn do_rio_se_sai_com_um_pulo() {
        let mundo = montar();
        for x in -26_i32..14 {
            for z in -31..-13 {
                let topo = achar_topo(&mundo, x, z, 0);
                assert!(
                    (-1..=0).contains(&topo),
                    "em {x}, {z}, o fundo está em {topo}"
                );
            }
        }
    }
}
