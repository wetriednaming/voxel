# Quanto pesa a luz

> **Este relatório é de 29/12/2026 e foi guardado como estava.** Os comandos, as teclas e o código que ele cita só valem no commit [`4c9688e`](https://github.com/wetriednaming/voxel/tree/4c9688e5c053be7da7329126e1331e0ce4d67453). A `main` tem uma versão mais nova da luz, medida em [luz do sol](../luz-do-sol/README.md).

<details>
<summary>Os commits originais e como recuperar</summary>

| Commit | O que faz |
| :-- | :-- |
| [`84ef241`](https://github.com/wetriednaming/voxel/commit/84ef241e0b11c41e04ba8817bf77d203a695189a) | Mede a sombra nas quinas e a sombra do sol |
| [`7b63f1e`](https://github.com/wetriednaming/voxel/commit/7b63f1ee97a3b4d4daa84c3f06992f632e752efc) | Guarda as medições e as capturas |
| [`adbffb6`](https://github.com/wetriednaming/voxel/commit/adbffb6de3eba63b93af74e5a7406d28992607f4) | Liga a luz no jogo, com uma tecla para cada parte |
| [`4c7566f`](https://github.com/wetriednaming/voxel/commit/4c7566f60d2ead9048fcb9744d28b62f429ff89b) | Mede o tremor e mostra a luz nas horas do dia |
| [`4c9688e`](https://github.com/wetriednaming/voxel/commit/4c9688e5c053be7da7329126e1331e0ce4d67453) | Deixa a borda da sombra lisa como padrão |

O [pull request 87](https://github.com/wetriednaming/voxel/pull/87) guarda esse histórico. Um clone comum não o traz:

```powershell
git fetch origin refs/pull/87/head
git switch --detach 4c9688e5c053be7da7329126e1331e0ce4d67453
```

</details>

Quanto cada parte da luz soma ao quadro, no terreno de teste, para a [pesquisa de iluminação](https://github.com/wetriednaming/voxel/issues/41). A mesma branch tem a luz ligada no jogo, para ver andando. Nada disso foi aprovado para o jogo ainda.

## Resultado

Tempo da placa de vídeo por quadro, em milissegundos. É a média das medianas de quatro lugares, em duas rodadas.

| O que desenha | Terreno de teste, 1080p | Terreno cheio, 1080p | Terreno de teste, 4K | Terreno cheio, 4K |
| :-- | --: | --: | --: | --: |
| Hoje | 0,067 | 0,115 | 0,213 | 0,253 |
| Sombra nas quinas | 0,076 | 0,136 | 0,253 | 0,308 |
| Sombra do sol, borda lisa | 0,266 | 0,510 | 0,663 | 0,911 |
| Sombra do sol, borda no pixel da textura | 0,267 | 0,511 | 0,671 | 0,918 |
| Quinas e sombra do sol | 0,269 | 0,526 | 0,680 | 0,941 |
| Só a cor da luz e do céu | 0,080 | 0,134 | 0,274 | 0,319 |
| Quinas, sombra e cor | 0,275 | 0,533 | 0,711 | 0,984 |

- **Desenhar os mapas de sombra** é 0,11 ms do terreno de teste e 0,29 ms do cheio, em 1080p. O resto é ler esses mapas em cada pixel.
- **Montar as faces** do terreno de teste foi de 2,0 para 2,5 ms com a luz das quinas, em um núcleo, e cada face foi de 28 para 32 bytes.
- **As duas rodadas bateram.** A maior diferença entre as medianas foi de 1,3%.
- **A luz do jogo custa o mesmo.** A [terceira rodada](dados/quadros-rodada-3.csv) usa a peça que foi para o jogo. Em 1080p, ela ficou entre 0,5% abaixo e 3,2% acima das outras duas. Em 4K, entre 8,2% abaixo e 3,5% acima.

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 29/12/2026, com outros programas abertos.
- Alcance de 160 blocos, o mesmo do jogo. O terreno de teste tem 13.714 faces. O cheio repete o terreno até onde a neblina fecha, com cerca de 119 mil.
- Três mapas de sombra de 2048 × 2048, com 12, 45 e 160 blocos para cada lado, refeitos em todo quadro. Cada pixel lê nove pontos. O sol fica parado a 37 graus.
- "Hoje" é o desenho do jogo, sem mudança. Cada linha das tabelas de `dados` tem 750 quadros, e as variantes se revezam.
- A própria placa cronometra. A conta não inclui o processador nem mostrar a imagem na janela, então ela não vira quadros por segundo.

## Quadros lentos

Nos quadros mais longos, cerca de 2% levam 1,4 ms a mais. O [controle](dados/controle.csv) mostra que isso não vem da sombra: o desenho de hoje, em uma imagem enorme que leva 0,84 ms, tem 2,8% de quadros lentos com o mesmo excesso. A causa não foi investigada.

## A sombra treme?

Conta, em cada milhão de pixels, os que mudam em um quadro e voltam no seguinte. São 20 quadros seguidos de cada vez, nos mesmos quatro lugares, de manhã e no entardecer. Os números estão em [tremor.csv](dados/tremor.csv).

| O que se move | Hoje | Tudo, com a borda lisa | Tudo, com a borda no pixel |
| :-- | --: | --: | --: |
| A câmera, no pior lugar | 2.739 | 2.514 | 2.491 |
| O sol, no pior lugar | 0 | 584 | 169 |

- **Andando**, a sombra não treme mais que o desenho de hoje.
- **Com o sol andando**, a borda lisa treme mais que a pixelada. O pior caso é o bosque ao entardecer, com cerca de 1.200 pixels de uma tela em 1080p.
- O sol anda no ritmo do teste, de um dia a cada quatro minutos. Um dia mais longo não foi medido.

## Capturas

O mesmo lugar, com e sem cada parte. As cores são de teste, e não uma proposta final de visual.

![Terreno visto do alto em seis versões: hoje, sombra nas quinas, sombra do sol, cor, quinas com sombra e as três juntas](../../../imagens/luz-alto.webp)

Também há o [ponto onde o jogador nasce](../../../imagens/luz-nascimento.webp), o [bosque](../../../imagens/luz-bosque.webp) e a [rocha](../../../imagens/luz-ponte.webp).

A borda da sombra pode ser lisa ou seguir o pixel da textura:

![Sombra na pedra com a borda lisa, à esquerda, e presa ao pixel da textura, à direita](../../../imagens/luz-borda-da-sombra.webp)

As cinco horas do dia que a tecla 8 percorre, com tudo ligado:

![Rocha, à esquerda, e terreno do alto, à direita, no amanhecer, de manhã, ao meio-dia, no entardecer e à noite](../../../imagens/luz-dia.webp)

## O que não foi testado

- O tempo de cada quadro com a janela aberta e o jogador andando.
- Outra placa de vídeo, principalmente uma mais fraca.
- Quebrar bloco, porque o jogo ainda não faz isso.
- Luz que se espalha, luz que rebate e luz volumétrica.

## Para ver no jogo

```powershell
cargo run --release
```

A luz já começa ligada, de manhã, com a borda da sombra lisa. O título da janela mostra o que está valendo.

| Tecla | O que faz                                                            |
| :---- | :------------------------------------------------------------------- |
| 4     | Sombra nas quinas                                                    |
| 5     | Sombra do sol                                                        |
| 6     | Cor da luz e do céu                                                  |
| 7     | Borda da sombra lisa ou no pixel da textura                          |
| 8     | Pula para outra hora: meio-dia, entardecer, noite, amanhecer e manhã |
| 9     | O sol anda ou para                                                   |

Com 4, 5 e 6 desligadas, o desenho é o de antes.

## Como medir

```powershell
cargo run --release -- medir saida
```

Grava as tabelas e as capturas na pasta `saida`, sem abrir janela, em pouco mais de um minuto. Com `olhar` no lugar de `medir`, fotografa as horas do dia e mede o tremor. Sem `--release`, confere só um lugar, com a validação do Vulkan.
