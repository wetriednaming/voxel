# O que o BSL ensina sobre luz

Estudo da Claire em 30/12/2026, na [tarefa 56](https://github.com/wetriednaming/voxel/issues/56). O Arthur escolheu o pacote e quer que o nosso jogo já nasça bonito assim, e leve. As propostas são da Claire. Depois do estudo, o Arthur [aprovou as duas primeiras](https://github.com/wetriednaming/voxel/pull/52), e as outras quatro continuam em aberto.

**O "hoje" deste texto e das imagens é a quarta versão dos fachos,** de antes do conserto.

**O BSL não resolve os nossos defeitos com uma conta melhor. Ele nem tem a parte que causa dois deles.** Os fachos dele só aparecem na direção do sol, e o próprio jogo informa a ele se o lugar é aberto ou fechado.

## O pacote

[BSL Shaders](https://modrinth.com/shader/bsl-shaders), de Capt Tatsu, versão 10.1.1. É um shader para o Minecraft, com todos os direitos reservados. Os termos deixam usar e modificar para si, e proíbem redistribuir ou dizer que o código é seu. Por isso, aqui só entram ideias, explicadas do nosso jeito: nenhum código, fórmula ou textura veio dele.

**O que foi lido:** o código da luz, das sombras, do céu, da neblina, das nuvens, da água, dos reflexos e do acabamento da imagem. Nas partes que repetem o terreno, como mobs, mão e versões para mods de distância, só foi lido parte do que muda. **O que não foi feito:** rodar o BSL ou medir o peso dele. O que este texto diz sobre peso vem de contar o trabalho no código.

## Os três defeitos

O Arthur achou os três testando os [fachos](https://github.com/wetriednaming/voxel/issues/48).

| Defeito | De onde vem no nosso jogo | Como o BSL escapa |
| :-- | :-- | :-- |
| Os fachos piscam quando se anda | A poeira, que acende onde há sombra em volta. Perto dos olhos, ela varre a tela | Não tem poeira |
| Anéis na planície, como uma espiral | A mesma poeira. Rente ao chão, ela confunde o próprio chão com sombra, como a [Yuna confirmou](https://github.com/wetriednaming/voxel/pull/57#issuecomment-8229466050) | Não tem poeira |
| Um remendo na sombra da grama | A troca seca entre dois mapas de sombra, um nítido e um borrado | Usa um mapa só, que perde nitidez aos poucos |

![A camada dos fachos na planície, 16 vezes mais forte. À esquerda, com anéis em volta do jogador. À direita, sem a medida de sombra em volta, eles somem](../imagens/aneis-na-planicie.webp)

## Como ele faz os fachos

- **Só na direção do sol.** A 45 graus do sol, sobra 11% da força de manhã e 4% ao meio-dia. A 90 graus, 1% e zero.
- **Poucas leituras.** São no máximo sete por pixel, bem juntas perto dos olhos e espalhadas ao longe.
- **Grão no lugar de listras.** Cada pixel começa em um ponto um pouco diferente, e o erro vira um chuvisco fino. Depois, a imagem é suavizada com os pixels vizinhos e com os quadros anteriores.

A suavização com quadros anteriores é o que segura o chuvisco. O preço é a imagem mais mole e o risco de rastro, que a [tarefa dos fachos](https://github.com/wetriednaming/voxel/issues/48) proíbe.

**O nosso método faz menos leituras de sombra.** O BSL lê até 14,5 milhões de vezes por quadro em 1080p. O nosso lia no máximo 1,4 milhão, e depois do conserto lê até 0,8 milhão, porque faz a conta em volta do sol, e não em cada pixel. Contar leituras não mede o tempo na placa. Vale manter o método e trocar a regra da poeira.

## O teste sem a poeira

A Claire tirou a poeira em uma cópia do jogo, deixou a névoa três vezes mais forte e a sombra dela mais escura. "Pisca" é a parte da tela em que os fachos mudam 6 níveis de 255, ou mais, em um quarto de segundo, com a câmera andando:

| Lugar                              |  Hoje | Só com a névoa |
| :--------------------------------- | ----: | -------------: |
| Morro, às 9h                       | 12,6% |           0,2% |
| Morro, às 9h, de costas para o sol |  3,5% |             0% |
| Morro, às 7h, com o sol na tela    |  8,6% |           5,7% |

![Três lugares, hoje e só com a névoa. O facho da gruta some. O véu claro sobre o bosque também. No amanhecer, a névoa fica mais dourada](../imagens/fachos-sem-poeira.webp)

- **Fora da gruta, melhora.** A poeira das 9h era mais um véu claro na frente das árvores do que um facho.
- **Na gruta, o facho desaparece,** e foi lá que o Arthur mais gostou dele. Apagar a poeira inteira não serve.
- **O amanhecer ainda muda 5,7%.** Uma parte é o facho passando de verdade atrás das árvores. O teste não separa quanto.

## O que vale trazer

Nesta ordem. "Leve" e "médio" são estimativas, e cada item só entra depois de medido no jogo.

| # | O que muda | O que se ganha | Peso | Situação |
| :-- | :-- | :-- | :-- | :-- |
| 1 | Poeira só em lugar fechado, e névoa do lado de fora. O jogo diz à placa quanto do céu está tapado em cada ponto | Some a causa da espiral e da maior parte do pisca-pisca, e o facho da gruta fica | Caiu | Aprovado e testado no [#52](https://github.com/wetriednaming/voxel/pull/52) |
| 2 | Misturar os dois mapas de sombra na faixa em que um dá lugar ao outro | Some o remendo na grama | Leve | Aprovado e testado no [#52](https://github.com/wetriednaming/voxel/pull/52) |
| 3 | Folha e grama acesas quando o sol está atrás delas | Árvores vivas contra o sol, o efeito mais bonito pelo que custa | Leve | Não testado |
| 4 | Um grão mais fino que um nível de cor | Somem as faixas do céu e da névoa | Leve | Não testado |
| 5 | Cores mais apagadas na sombra e na noite | A noite parece noite, e não um dia escuro | Leve | Não testado |
| 6 | Um brilho suave em volta do que é muito claro | Sol e tochas parecem quentes | Médio | Não testado. Forte demais, cansa |

**O item 1 muda uma coisa que o Arthur tinha pedido, e ele aceitou.** De costas para o sol, em campo aberto, os fachos podem sumir. Na direção do sol, continuam em qualquer lugar.

**Saber se há um teto em cima não basta.** Debaixo da ponte há teto, e o lugar é aberto. Embaixo do buraco da gruta não há, e o lugar é fechado. Por isso o jogo mede quanto do céu está tapado, para vários lados.

### Para quando a etapa chegar

- **Tochas coloridas:** a luz passa de um bloco para o vizinho, um passo por quadro, e o vidro colorido tinge a luz. O BSL refaz o volume inteiro a cada quadro, porque não sabe o que mudou. O nosso jogo sabe.
- **Água:** duas ondas de tamanhos diferentes, uma contra a outra, e o reflexo procurado na própria tela.
- **Nuvens com volume:** poucas camadas de um desenho plano, empilhadas, com até 32 leituras por pixel.
- **Plantas que balançam** e se afastam de quem passa.

### O que fica de fora

- **Misturar quadros para limpar a imagem:** deixa mole a textura de 16 pixels e pode deixar rastro.
- **Um mapa de sombra só, curvo:** as nossas faces são grandes, e a curva entortaria a sombra delas. Até 45 blocos, os nossos mapas também são de duas a quatro vezes mais nítidos.
- **Reflexo de lente, borda escura e desfoque:** imitam uma câmera, e não um olho.

## Por que um shader pesa tanto

Ele é encaixado por fora, em um jogo que não foi feito para ele. No ajuste padrão, o BSL passa nove vezes pela tela inteira depois de desenhar o mundo e refaz o mapa de sombra em todo quadro. Boa parte serve para adivinhar o que o jogo já sabia: onde há quina e o que mudou de lugar.

O nosso jogo já guarda a sombra das quinas em cada face e só refaz os mapas quando a sombra muda. **A regra que fica: o que o jogo sabe, a placa de vídeo não precisa adivinhar.**
