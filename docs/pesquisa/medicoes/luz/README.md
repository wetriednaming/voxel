# Quanto pesa a luz

Quanto cada parte da luz soma ao quadro, no terreno de teste, para a [pesquisa de iluminação](https://github.com/wetriednaming/voxel/issues/41). O código é só de medição e não foi feito para entrar no jogo.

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

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 29/12/2026, com outros programas abertos.
- Alcance de 160 blocos, o mesmo do jogo. O terreno de teste tem 13.714 faces. O cheio repete o terreno até onde a neblina fecha, com cerca de 119 mil.
- Três mapas de sombra de 2048 × 2048, com 12, 45 e 160 blocos para cada lado, refeitos em todo quadro. Cada pixel lê nove pontos. O sol fica parado a 37 graus.
- "Hoje" é o desenho do jogo, sem mudança. Cada linha das tabelas de `dados` tem 750 quadros, e as variantes se revezam.
- A própria placa cronometra. A conta não inclui o processador nem mostrar a imagem na janela, então ela não vira quadros por segundo.

## Quadros lentos

Nos quadros mais longos, cerca de 2% levam 1,4 ms a mais. O [controle](dados/controle.csv) mostra que isso não vem da sombra: o desenho de hoje, em uma imagem enorme que leva 0,84 ms, tem 2,8% de quadros lentos com o mesmo excesso. A causa não foi investigada.

## Capturas

O mesmo lugar, com e sem cada parte. As cores são só para medir, e não proposta de visual.

![Terreno visto do alto em seis versões: hoje, sombra nas quinas, sombra do sol, cor, quinas com sombra e as três juntas](../../../imagens/luz-alto.webp)

Também há o [ponto onde o jogador nasce](../../../imagens/luz-nascimento.webp), o [bosque](../../../imagens/luz-bosque.webp) e a [rocha](../../../imagens/luz-ponte.webp).

A borda da sombra pode ser lisa ou seguir o pixel da textura:

![Sombra na pedra com a borda lisa, à esquerda, e presa ao pixel da textura, à direita](../../../imagens/luz-borda-da-sombra.webp)

## O que não foi testado

- A câmera andando e o sol se movendo, que é quando a borda da sombra costuma tremer.
- Outra placa de vídeo, principalmente uma mais fraca.
- Quebrar bloco, porque o jogo ainda não faz isso.
- Luz que se espalha, luz que rebate e luz volumétrica.

## Como rodar

```powershell
cargo run --release -- medir saida
```

Leva cerca de um minuto e grava as tabelas e as capturas na pasta `saida`, sem abrir janela. Sem `--release`, confere só um lugar, com a validação do Vulkan.
