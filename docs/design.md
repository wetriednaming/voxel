# A cara do projeto

O [gosto do Arthur](https://github.com/wetriednaming/manual/blob/main/design/gosto.md) e as [regras de interface](https://github.com/wetriednaming/manual/blob/main/design/regras.md) valem aqui. Os dois links só abrem para a equipe. Este arquivo guarda só o que é deste projeto.

**O visual começou pelas texturas, e o estilo ainda não foi escolhido.** A [direção do jogo](decisoes/0002-a-direcao-do-jogo.md) já existe, mas o resto da aparência continua em aberto.

## O que já se sabe

- O visual é original. Quem olhar uma captura não pode confundir com o Minecraft.
- As texturas são nossas, com 16 × 16 pixels.
- O desempenho faz parte do projeto, então a aparência precisa caber no tempo de cada quadro.
- As imagens das [medições](pesquisa/medicoes/README.md) são de teste. As cores e as formas delas não são proposta de visual.

## Texturas: o estilo em escolha

São quatro propostas da Claire, com os mesmos oito blocos. No jogo, a tecla T troca uma pela outra. Quando o Arthur escolher, as outras três saem do repositório.

![O mesmo terreno em quatro estilos: grão fino e cor natural, verde vivo e formas grandes, manchas de vários tons, e traços escuros](imagens/texturas-lado-a-lado.webp)

| Estilo | Lugar na imagem | Ideia |
| :-- | :-- | :-- |
| Natural | Em cima, à esquerda | Grão fino, pouco contraste e cor de coisa de verdade |
| Lisa | Em cima, à direita | Cor viva e chapada, com poucas formas grandes |
| Pintada | Embaixo, à esquerda | Manchas de vários tons, com sombra fria e luz quente |
| Riscada | Embaixo, à direita | Traços de gravura, na direção de cada material |

**A Claire recomenda a Natural.** O chão fica quieto, os materiais se reconhecem de longe e a cor contida deixa espaço para a [iluminação realista](https://github.com/wetriednaming/voxel/issues/41). O risco é ser a que mais se aproxima do jeito do Minecraft, por causa do grão. A Lisa é a mais distante dele.

O grão fino veio de olhar pacotes de textura feitos para o Minecraft. O desenho é nosso, e nenhum pixel foi copiado.

As texturas ficam em [`texturas`](../texturas), uma pasta por estilo, em PNG de 16 × 16 sem transparência. Trocar um arquivo muda o jogo na próxima compilação.

## Referência de animação

**[Fresh Moves](https://modrinth.com/resourcepack/tras-fresh-player)**, escolhido pelo Arthur em 29/12/2026. É um pacote para o Minecraft que refaz a animação do jogador parado, andando e nadando. O Arthur acha o andar padrão do Minecraft sem graça.

- **Serve para:** o corpo, na etapa Mexer. Para a mão em primeira pessoa, ele quase não ajuda.
- **Não serve para:** velocidade, pulo e freio. O pacote só muda a aparência.
- **Não se copia nada dele.** As nossas animações são próprias.

O que aprendemos com ele e o que entra em cada etapa estão em [as animações](animacoes.md).

## O que falta escolher

- **Conceito:** a frase que resume a aparência do mundo.
- **Assinatura visual:** o que só este jogo tem.
- **Referências, cores e fontes:** saem lado a lado quando houver um conceito.

O banner e a prévia do link seguem a marca da We Tried Naming, e não a do jogo.
