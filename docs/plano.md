# O plano

O código começa quando o Arthur escolher a tecnologia, até 12/01/2027. O jogo nasce pequeno e bom de controlar, e só depois cresce.

O Arthur aprovou este plano em 29/12/2026. Só a tecnologia ainda é proposta.

## O que falta para começar

| Falta                 | Quem   | Onde                                       |
| :-------------------- | :----- | :----------------------------------------- |
| Escolher a tecnologia | Arthur | [Os três caminhos](pesquisa/tecnologia.md) |

A [direção](decisoes/0002-a-direcao-do-jogo.md) já está decidida, e o [alvo da câmera](pesquisa/camera-e-movimento.md) já foi levantado. Nome, limite de altura e número de jogadores não seguram o começo.

## As etapas

Cada etapa é uma versão. A próxima só começa quando a anterior estiver boa, e nenhuma tem data.

| Versão | Etapa | O que dá para fazer | Fica pronta quando |
| :-- | :-- | :-- | :-- |
| v0.2.0 | Andar | Olhar, andar, correr, pular e agachar em um terreno pequeno | O Arthur disser que está melhor que o Minecraft |
| v0.3.0 | Mexer | Mão, animação, quebrar e colocar blocos | Construir for gostoso |
| v0.4.0 | Mundo | Terreno enorme, que carrega sem travar e salva sem perder nada | O Arthur viajar longe sem sentir travada |
| v0.5.0 | Sobreviver | Itens, criação, perigos e noite | Der vontade de voltar no dia seguinte |
| v0.6.0 | Juntos | Multiplayer e mods | O Arthur jogar com amigos |

- **A etapa Andar não é protótipo.** É o começo do jogo, e o código dela fica.
- **As texturas são nossas desde o começo,** com 16 × 16 pixels. Nada do Minecraft entra no repositório, nem de forma provisória.
- **O multiplayer aparece por último, mas o código nasce preparado para ele.** Quem decide o que acontece no mundo é o servidor, até quando se joga sozinho.

## O que a equipe pediu em cada etapa

São opiniões da [Giulia](https://github.com/wetriednaming/voxel/issues/2#issuecomment-8200052417) e da [Yuki](https://github.com/wetriednaming/voxel/issues/2#issuecomment-8200205723), e não resultado de teste.

- **Andar:** parar, virar e encostar em uma quina de forma previsível. O passo soa diferente em cada material.
- **Mexer:** mostrar qual bloco e qual face vão receber a ação. Nenhum clique se perde, e nenhuma ação se repete depois de soltar o botão. A animação nunca prende o jogador.
- **Mundo:** lugares que dão vontade de ir até lá, em vez de muito terreno igual.
- **Sobreviver:** começar pela curiosidade, e não por uma lista de obrigações.

## A tecnologia proposta

A Claire propõe Rust e Vulkan, em um núcleo próprio, com bibliotecas prontas para janela, som e rede. Os [três caminhos](pesquisa/tecnologia.md) estão lado a lado, com o custo e o risco de cada um.

## Quem faz o quê

| Quem          | O quê                                               |
| :------------ | :-------------------------------------------------- |
| Arthur        | Decide e joga. Só ele diz se o controle está certo. |
| Claire        | Código e visual                                     |
| Yuna          | Revisa cada parte antes de entrar                   |
| Giulia e Yuki | Dizem o que falta para ser divertido                |
