# 0007: poeira só em lugar fechado

Decidida pelo Arthur em 30/12/2026.

## Contexto

Testando os [fachos](https://github.com/wetriednaming/voxel/issues/48), o Arthur achou [três defeitos](https://github.com/wetriednaming/voxel/issues/48#issuecomment-8226965158): eles piscavam quando se andava, a planície tinha anéis e a sombra da grama tinha um remendo. Os dois primeiros vinham da poeira, que a placa de vídeo acendia perto de qualquer sombra.

## Escolha

- **Poeira só em lugar fechado, e névoa do lado de fora.** O facho da gruta continua.
- **Em campo aberto e de costas para o sol, os fachos podem sumir.**
- **Os mapas de sombra trocam aos poucos,** para tirar o remendo.

## O que foi descartado

- **Apagar a poeira inteira:** o facho da gruta some, e foi dele que o Arthur mais gostou.
- **Deixar como estava, com mais leituras:** os anéis quase somem com o dobro das distâncias, mas a piscada continua, e a conta fica mais cara.

## Consequência

Esta parte é proposta da Claire, para a decisão valer no dia a dia:

- O jogo diz à placa onde é fechado. Cada lugar olha para 48 lados do céu, e só conta como fechado quando mais de 86% deles estão tapados. Folha não tapa o céu. Cada lugar também faz a média com os vizinhos, para um vão pequeno, como o de uma ponte, continuar aberto.
- A conta é feita uma vez, quando o jogo abre. Quando der para quebrar e colocar blocos, ela precisa ser refeita em volta do bloco que mudou.
- Com o mundo maior, a área guardada precisa acompanhar o jogador. Hoje ela cobre só o terreno de teste.
