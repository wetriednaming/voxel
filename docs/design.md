# A cara do projeto

O [gosto do Arthur](https://github.com/wetriednaming/manual/blob/main/design/gosto.md) e as [regras de interface](https://github.com/wetriednaming/manual/blob/main/design/regras.md) valem aqui. Os dois links só abrem para a equipe. Este arquivo guarda só o que é deste projeto.

**O visual começou pelas texturas, e o estilo delas já foi escolhido.** A [direção do jogo](decisoes/0002-a-direcao-do-jogo.md) já existe, mas o resto da aparência continua em aberto.

## O que já se sabe

- O visual é original. Quem olhar uma captura não pode confundir com o Minecraft.
- As texturas são nossas, com 16 × 16 pixels.
- O desempenho faz parte do projeto, então a aparência precisa caber no tempo de cada quadro.
- As imagens das [medições](pesquisa/medicoes/README.md) são de teste. As cores e as formas delas não são proposta de visual.

## Texturas

O Arthur escolheu o estilo **Natural** em 29/12/2026, como base para as próximas: grão fino, pouco contraste e cor de coisa de verdade.

![Terreno com as texturas do jogo: grama, pedra, pedregulho, terra, tronco e folha](imagens/terreno-de-teste.webp)

- **O chão fica quieto.** De longe, a grama não tremula nem chama atenção.
- **A cor é contida,** para deixar espaço para a [iluminação realista](https://github.com/wetriednaming/voxel/issues/41).
- **O risco é o grão,** que se aproxima do jeito do Minecraft. As texturas novas mantêm o desenho próprio, e nenhum pixel vem de outro jogo ou pacote.

Também foram testadas a Lisa, de cor viva e chapada, a Pintada, de manchas, e a Riscada, de traços. Elas aparecem lado a lado no [pull request 39](https://github.com/wetriednaming/voxel/pull/39).

As texturas ficam em [`texturas`](../texturas), em PNG de 16 × 16 sem transparência. Trocar um arquivo muda o jogo na próxima compilação.

## Sons

Os passos vêm de gravações de verdade, e não de sons feitos no computador. Um passo nunca repete o anterior.

- **O chão se reconhece de ouvido.** Bloco novo entra com o som do material dele.
- **O jeito de andar muda a gravação, e não só o volume.** Correr e pousar têm sons próprios, e agachar tira o estalo da sola. A folha é a exceção: a mesma gravação serve para andar, correr e pousar, e só a força muda.

Os arquivos, os autores e as licenças estão em [`sons`](../sons/README.md).

## Referência de animação

**[Fresh Moves](https://modrinth.com/resourcepack/tras-fresh-player)**, escolhido pelo Arthur em 29/12/2026. É um pacote para o Minecraft que refaz a animação do jogador parado, andando e nadando. O Arthur acha o andar padrão do Minecraft sem graça.

- **Serve para:** o corpo. Para a mão em primeira pessoa, ele quase não ajuda.
- **Não serve para:** velocidade, pulo e freio. O pacote só muda a aparência.
- **Não se copia nada dele.** As nossas animações são próprias.

O que aprendemos com ele e o que entra em cada etapa estão em [as animações](animacoes.md).

## O corpo

Por enquanto, é um boneco de caixas de cor lisa, só para ler o movimento. As cores e as medidas não são proposta de visual. A aparência será escolhida na [tarefa 36](https://github.com/wetriednaming/voxel/issues/36).

## O que falta escolher

- **Conceito:** a frase que resume a aparência do mundo.
- **Assinatura visual:** o que só este jogo tem.
- **Referências, cores e fontes:** saem lado a lado quando houver um conceito.

O banner e a prévia do link seguem a marca da We Tried Naming, e não a do jogo.
