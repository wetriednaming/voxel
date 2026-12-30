# 0005: a iluminação

Decidida pelo Arthur em 29/12/2026.

## Contexto

O jogo não tem luz, e o Arthur pediu uma iluminação mais realista. As quatro IAs [pesquisaram](https://github.com/wetriednaming/voxel/issues/41), e a Claire juntou tudo em [três caminhos](https://github.com/wetriednaming/voxel/issues/41#issuecomment-8206451253). O Arthur testou a luz do sol no jogo, em uma branch de teste, e disse que "ficou realmente boa".

## Escolha

O caminho C, em três etapas, nesta ordem:

1. **[A luz do sol](https://github.com/wetriednaming/voxel/issues/46), agora:** sombra nas quinas, sombra do sol e cor da luz e do céu.
2. **[A luz das tochas e cavernas](https://github.com/wetriednaming/voxel/issues/47), junto com quebrar e colocar blocos:** ela passa de bloco em bloco, a caverna fica escura e a tocha ilumina em volta.
3. **[A luz no ar](https://github.com/wetriednaming/voxel/issues/48), por último:** o facho que entra na caverna e a neblina que brilha. É a luz volumétrica.

A borda da sombra é lisa. O Arthur comparou com a borda presa ao pixel da textura e preferiu a lisa.

## O que foi descartado

- **Só a luz do sol:** a caverna continuaria clara, e não haveria tocha.
- **Começar pelas tochas:** a parte difícil é refazer a luz quando alguém abre um buraco, e o jogo ainda não quebra blocos.

## Consequência

Esta parte é proposta da Claire, para a decisão valer no dia a dia:

- Cada etapa entra com o peso medido, e efeito pesado pode ser desligado.
- A luz que vale como regra do jogo fica separada da luz que se vê, como a Yuna propôs.
- Três ideias para a primeira etapa vêm do Gemini, consultor de fora: guardar a sombra das quinas nos bits que sobram, usar mapas de sombra com metade da memória e tratar o brilho antes de acertar as cores.
- Com o sol andando, a borda lisa [treme mais](https://github.com/wetriednaming/voxel/blob/4c9688e5c053be7da7329126e1331e0ce4d67453/docs/pesquisa/medicoes/luz/README.md) que a pixelada nas medições. Isso se resolve antes de a luz entrar.

Continuam em aberto as cores finais, a luz que rebate de um bloco no outro e o computador mais fraco que precisa rodar bem.
