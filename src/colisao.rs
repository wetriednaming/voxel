//! A batida do corpo nos blocos.

use glam::DVec3;

use crate::mundo::Mundo;

pub const LARGURA: f64 = 0.6;
const ALTURA: f64 = 1.8;

/// Encostar não é bater. Sem esta folga, o arredondamento faria o corpo encostado em
/// uma parede enroscar na emenda entre dois blocos.
const FOLGA: f64 = 1e-7;

const X: usize = 0;
const Y: usize = 1;
const Z: usize = 2;

/// Os dois cantos do corpo, a partir do ponto entre os pés.
fn medir(pes: DVec3) -> (DVec3, DVec3) {
    let meia = LARGURA / 2.0;
    (
        pes - DVec3::new(meia, 0.0, meia),
        pes + DVec3::new(meia, ALTURA, meia),
    )
}

/// Diz até onde o corpo consegue ir. Resolve um eixo por vez, para a parede parar só
/// o movimento contra ela. A altura vem antes, para o chão não contar como parede.
pub fn mover(mundo: &Mundo, pes: DVec3, caminho: DVec3) -> DVec3 {
    let (menor, maior) = medir(pes);
    // Olhar o caminho inteiro impede atravessar um bloco em queda rápida.
    let blocos = mundo.achar_blocos(
        menor + caminho.min(DVec3::ZERO),
        maior + caminho.max(DVec3::ZERO),
    );
    let lados = if caminho.x.abs() >= caminho.z.abs() {
        [Y, X, Z]
    } else {
        [Y, Z, X]
    };
    let mut andado = DVec3::ZERO;
    for eixo in lados {
        let (menor, maior) = medir(pes + andado);
        let mut passo = caminho[eixo];
        for bloco in &blocos {
            let inicio = bloco.as_dvec3();
            let fim = inicio + DVec3::ONE;
            let esta_na_frente = (0..3).filter(|outro| *outro != eixo).all(|outro| {
                maior[outro] - inicio[outro] > FOLGA && fim[outro] - menor[outro] > FOLGA
            });
            if !esta_na_frente {
                continue;
            }
            if passo > 0.0 && inicio[eixo] - maior[eixo] > -FOLGA {
                passo = passo.min((inicio[eixo] - maior[eixo]).max(0.0));
            } else if passo < 0.0 && menor[eixo] - fim[eixo] > -FOLGA {
                passo = passo.max((fim[eixo] - menor[eixo]).min(0.0));
            }
        }
        andado[eixo] = passo;
    }
    andado
}

/// Encurta o caminho para os pés não saírem de cima do chão. Vale também no passo em
/// que o corpo pousa. Sem chão embaixo, o caminho não muda.
pub fn segurar_na_borda(mundo: &Mundo, pes: DVec3, caminho: DVec3) -> DVec3 {
    let mut seguro = DVec3::new(0.0, caminho.y, 0.0);
    let descida = mover(mundo, pes, seguro);
    if caminho.y >= 0.0 || descida.y == caminho.y {
        return caminho;
    }
    let pes = pes + descida;
    for eixo in [X, Z] {
        let mut lado = DVec3::ZERO;
        lado[eixo] = caminho[eixo];
        let base = pes + DVec3::new(seguro.x, 0.0, seguro.z);
        seguro[eixo] = caminho[eixo] * achar_parte_segura(mundo, base, lado);
    }
    seguro
}

/// A parte do caminho, de 0 a 1, que ainda termina em cima de um bloco.
fn achar_parte_segura(mundo: &Mundo, pes: DVec3, lado: DVec3) -> f64 {
    if tem_chao(mundo, pes + lado) {
        return 1.0;
    }
    // Um passo é bem menor que um bloco, então só há uma borda para achar.
    let (mut segura, mut solta) = (0.0, 1.0);
    for _ in 0..20 {
        let meio = (segura + solta) / 2.0;
        if tem_chao(mundo, pes + lado * meio) {
            segura = meio;
        } else {
            solta = meio;
        }
    }
    segura
}

fn tem_chao(mundo: &Mundo, pes: DVec3) -> bool {
    let queda = DVec3::new(0.0, -0.01, 0.0);
    mover(mundo, pes, queda).y > queda.y
}

/// Só os testes perguntam isto: em jogo, o corpo nunca entra em um bloco.
#[cfg(test)]
pub fn esta_dentro_de_um_bloco(mundo: &Mundo, pes: DVec3) -> bool {
    let (menor, maior) = medir(pes);
    let folga = DVec3::splat(1e-6);
    !mundo.achar_blocos(menor + folga, maior - folga).is_empty()
}
