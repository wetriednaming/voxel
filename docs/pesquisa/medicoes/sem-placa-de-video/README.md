# Dá para conferir o Vulkan sem placa de vídeo?

**Dá.** As máquinas do GitHub não têm placa, mas o [lavapipe](https://docs.mesa3d.org/drivers/llvmpipe.html) faz o papel dela no processador. Os modos `medir`, `filmar` e `olhar` chegam ao fim ali, em uma versão curta, com a validação do Vulkan ligada e sem nenhum erro.

A Claire testou em 30/12/2026, com o Mesa 26.2.4 no Ubuntu do GitHub. A comparação é com uma GeForce RTX 4060, no Windows. A Yuna refez a comparação, chegou ao mesmo número e apontou o que a versão curta deixa de fora.

## O que isso pega

Para saber se a conferência reprova, o `build.rs` deixou de chamar `tirar_passos`, e os shaders saíram com um defeito conhecido. Foi de propósito, no [pull request 86](https://github.com/wetriednaming/voxel/pull/86), e logo desfeito. Os testes em Rust passaram assim mesmo, no Windows e no Linux. O clippy reclamou, mas só da função que sobrou sem uso. Quem apontou o erro do Vulkan foi a conferência `video`, nos três modos.

As imagens também servem. Das 52 fotos do `olhar`, a que mais mudou entre o lavapipe e a RTX tem 0,08% dos pixels com diferença à vista, de 8 níveis ou mais em 255.

## O que isso não pega

- **O que só aparece com muitos quadros.** Com a validação ligada, cada modo faz só uma amostra:

  | Modo | Na conferência | Completo |
  | :-- | :-- | :-- |
  | `medir` | 1 volta, com 1 quadro de aquecimento e 2 de medida | 5 voltas, com 30 e 150 |
  | `olhar` | as 52 fotos, e 3 quadros em cada sequência de tremor | as 52 fotos, e 40 quadros |
  | `filmar` | 4 fotos espalhadas por clipe | todos os quadros, a 30 por segundo |

- **Tempo.** Quem desenha é o processador de uma máquina alugada. Os tempos que o `medir` grava ali não valem nada.
- **Avisos.** Só erro reprova. Os avisos ficam no registro da conferência.
- **Defeito de um driver só.** O que falha apenas na NVIDIA, na AMD ou na Intel continua passando.
- **A janela.** Os três modos desenham fora da tela. O jogo aberto, com menu e troca de quadros, não é conferido.
- **Imagem errada sem erro.** Ninguém compara as fotos sozinho. Elas ficam guardadas por 3 dias em cada conferência, para quem quiser olhar.

## Quanto demora

As conferências rodam ao mesmo tempo, então a espera é a da mais lenta: era de uns 2 minutos e passou a uns 5.

| Conferência | Antes | Depois |
| :-- | --: | --: |
| `testes`, no Linux | de 1min26s a 2min34s, em seis vezes | de 1min40s a 1min55s, em três |
| `windows` | não existia | de 1min26s a 2min05s, em três |
| `video`, no Linux sem placa | não existia | 5min02s e 5min07s, em duas |

Na `video`, quase metade do tempo é do `medir`, que também desenha com 3840 × 2160.

## Como repetir

A receita está em [`testes.yml`](../../../../.github/workflows/testes.yml), na parte `video`. São dois cuidados:

- O jogo é compilado com otimização e com `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`. Sem isso, a validação não liga. Na versão de desenvolvimento, o `olhar` passou de 3 minutos em um Ryzen 5 5600 e foi interrompido. Otimizado, levou 31 segundos.
- A camada de validação precisa estar instalada. Se ela falta, o jogo só avisa e segue, e por isso a conferência reprova quando não a encontra. Isso prova que a camada existe, e não que o jogo a pediu. Se um dia ele deixar de pedir, a conferência passa sem validar nada.
