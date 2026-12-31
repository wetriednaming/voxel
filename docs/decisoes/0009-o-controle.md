# 0009: o controle

Decidida pelo Arthur em 30/12/2026, jogando.

## Contexto

O corpo ouvia o jogador 20 vezes por segundo, como no Minecraft. A mesma tecla podia esperar de 2 a 51 ms, e a mesma parada podia ir quase o dobro mais longe. A Claire [mediu](../pesquisa/medicoes/controle/README.md) e pôs três controles no jogo para ele comparar.

## Escolha

O Arthur ficou com o controle que se chamava **pronto** e disse que esta é a configuração perfeita para ele:

| Ajuste                        | Valor |
| :---------------------------- | ----: |
| Balanço ao andar              |  100% |
| Quanto a câmera cede no pouso |  150% |
| Quanto a visão abre ao correr |  200% |
| Sensibilidade do mouse        |   57% |
| Campo de visão                |   70° |

O jogo abre assim.

## O que foi descartado

- **O ritmo do Minecraft:** o comando demora mais, e a demora muda a cada toque.
- **O firme:** igual ao pronto, com a parada mais curta.

## Consequência

- O corpo dá 200 passos por segundo, com as velocidades do Minecraft.
- Os outros dois controles saíram do código. Eles continuam [neste commit](https://github.com/wetriednaming/voxel/tree/c2fa3ea).
- A sensibilidade depende do mouse de cada um. As setas mudam, e o jogo ainda não guarda a escolha.
- Para o Arthur, o controle já está melhor que o do Minecraft. Isso vale para o controle, e não para a etapa Andar inteira.
