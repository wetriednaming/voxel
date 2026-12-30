# O plano

O jogo nasce pequeno e bom de controlar, e só depois cresce.

O Arthur aprovou este plano em 29/12/2026.

## Onde estamos

Na etapa Andar. O Arthur deu o ok para o código em 29/12/2026, e as tarefas estão na [versão v0.2.0](https://github.com/wetriednaming/voxel/milestone/2).

A [direção](decisoes/0002-a-direcao-do-jogo.md), a [tecnologia](decisoes/0003-a-tecnologia.md) e o [alvo da câmera](pesquisa/camera-e-movimento.md) já existem. O jogo é testado no computador do Arthur. Nome, limite de altura e número de jogadores se decidem no caminho.

## As etapas

Cada etapa é uma versão. A próxima só começa quando a anterior estiver boa, e nenhuma tem data.

| Versão | Etapa | O que dá para fazer | Fica pronta quando |
| :-- | :-- | :-- | :-- |
| v0.2.0 | Andar | Olhar, andar, correr, pular e agachar em um terreno pequeno, com a câmera e o corpo em terceira pessoa mostrando os passos | O Arthur disser que está melhor que o Minecraft |
| v0.3.0 | Mexer | Mão, quebrar e colocar blocos | Construir for gostoso |
| v0.4.0 | Mundo | Terreno enorme, que carrega sem travar e salva sem perder nada | O Arthur viajar longe sem sentir travada |
| v0.5.0 | Sobreviver | Itens, criação, perigos e noite | Der vontade de voltar no dia seguinte |
| v0.6.0 | Juntos | Multiplayer e mods | O Arthur jogar com amigos |

- **A etapa Andar não é protótipo.** É o começo do jogo, e o código dela fica.
- **As animações começam pelo básico.** O que entra em cada etapa e o que fica para depois está em [as animações](animacoes.md).
- **O corpo foi adiantado** para a etapa Andar, como diz a [decisão 0008](decisoes/0008-o-corpo-antes-da-etapa-mexer.md). A aparência dele fica para depois.
- **As texturas são nossas desde o começo,** com 16 × 16 pixels. Nada do Minecraft entra no repositório, nem de forma provisória.
- **A luz entra em três etapas:** a do sol, a que aparece no ar e, com a etapa Mexer, a das tochas. O caminho está na [decisão 0005](decisoes/0005-a-iluminacao.md), e a ordem, na [decisão 0006](decisoes/0006-os-fachos-antes-das-tochas.md).
- **O multiplayer aparece por último, mas o código nasce preparado para ele.** Quem decide o que acontece no mundo é o servidor, até quando se joga sozinho.

## O que a equipe pediu em cada etapa

São opiniões da [Giulia](https://github.com/wetriednaming/voxel/issues/2#issuecomment-8200052417) e da [Yuki](https://github.com/wetriednaming/voxel/issues/2#issuecomment-8200205723), e não resultado de teste.

- **Andar:** parar, virar e encostar em uma quina de forma previsível. O passo soa diferente em cada material.
- **Mexer:** mostrar qual bloco e qual face vão receber a ação. Nenhum clique se perde, e nenhuma ação se repete depois de soltar o botão. A animação nunca prende o jogador.
- **Mundo:** lugares que dão vontade de ir até lá, em vez de muito terreno igual.
- **Sobreviver:** começar pela curiosidade, e não por uma lista de obrigações.

## A tecnologia

Rust e Vulkan, em um núcleo próprio, como diz a [decisão 0003](decisoes/0003-a-tecnologia.md).

## Quem faz o quê

| Quem          | O quê                                               |
| :------------ | :-------------------------------------------------- |
| Arthur        | Decide e joga. Só ele diz se o controle está certo. |
| Claire        | Código e visual                                     |
| Yuna          | Revisa cada parte antes de entrar                   |
| Giulia e Yuki | Dizem o que falta para ser divertido                |
