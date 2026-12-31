# Como o Minecraft faz a câmera e o movimento

O corpo se move 20 vezes por segundo, mas a câmera gira a cada quadro. Essa separação explica boa parte da sensação do jogo, e é o mínimo que o nosso precisa igualar.

Quem levantou foi a Claire, em 29/12/2026. Os números são da versão 1.8 do Java, menos onde a tabela diz outra. Nada foi medido dentro do jogo: eles vêm de páginas da comunidade, e não da Mojang.

## Os números

| Parte | Como é | Fonte |
| :-- | :-- | :-- |
| Ritmo do corpo | 20 passos por segundo, um a cada 50 ms | [MCPK, Ticks][ticks] |
| Giro da câmera | Segue o quadro, e não o passo do corpo | [MCPK, Ticks][ticks] |
| Mouse | Sem aceleração: cada unidade gira sempre o mesmo ângulo. Na sensibilidade padrão, 0,15° | [MCPK, Mouse][mouse] |
| Andar | 4,317 blocos por segundo | [Wiki, Player][player] |
| Correr | 5,612 blocos por segundo, 30% a mais | [Wiki, Sprinting][sprint] |
| Correr pulando | 7,127 blocos por segundo, em média | [Wiki, Sprinting][sprint] |
| Agachar | 1,3 bloco por segundo | [Wiki, Sneaking][sneak] |
| Embalo no chão | A cada passo, sobram 54,6% da velocidade | [MCPK, horizontal][horizontal] |
| Embalo no ar | A cada passo, sobram 91% da velocidade | [MCPK, horizontal][horizontal] |
| Pulo | Sobe 1,249 bloco e dura 12 passos, ou 0,6 s. Desde a 1.9, sobe 1,252 | [MCPK, vertical][vertical] |
| Pulo correndo | Dá um empurrão de 0,2 bloco por passo para a frente | [MCPK, horizontal][horizontal] |
| Segurar o pulo | Repete a cada 0,5 s | [Wiki, Jumping][jump] |
| Começar a correr | Tecla própria ou dois toques para a frente em até 7 passos | [MCPK, Sprinting][mcsprint] |
| Altura dos olhos em pé | 1,62 bloco | [Wiki, Player][player] |
| Altura dos olhos agachado | 1,54 bloco nas versões antigas e 1,27 hoje | [Spigot][spigot] e [Wiki, Player][player] |
| Descida ao agachar | Instantânea da 1.8 à 1.12 e suave desde a 1.13 | [Wiki, Sneaking][sneak] |
| Campo de visão | O padrão é 70° na vertical, e aumenta um pouco na corrida | [Wiki, Options][options] e [Wiki, Sprinting][sprint] |
| Balanço ao andar | A visão vai para os lados, desce, inclina e gira de leve, no ritmo da distância andada. Lido em código da 1.16.5 | [Fórum do Forge][bob] |
| Inclinação no pulo e na queda | Existia até a 1.13 e sumiu na 1.14 | [MC-225335][queda] |
| Golpe da mão | 6 passos, ou 0,3 s | [Fórum do Forge][golpe] |
| Mão ao girar | Chega um pouco depois da câmera | [No Shake][mao] |

## O que esses números fazem sentir

A Claire refez as contas com as fórmulas da 1.8. Elas devolveram as mesmas velocidades e a mesma altura de pulo das páginas.

- **Arrancada:** no primeiro passo, o corpo já está a 45% da velocidade. Chega a 90% em 0,2 s.
- **Parada:** ao soltar a tecla, quem anda ainda desliza 0,25 bloco. Quem corre desliza 0,33. É o mesmo que um freio constante de uns 117 milissegundos, entre os 80 e os 160 que [Sensação E1](originais/sensacao-de-jogo.md) propõe comparar.
- **No ar:** o embalo dura bem mais, e corrigir o rumo é mais lento.

É rápido para obedecer e tem um resto de peso ao parar. Parar na hora parece robô, e deslizar muito parece gelo.

## O que estraga uma câmera

Esta lista é a leitura da Claire. Ela não testou os clones.

| Erro | O que se sente | Como evitar |
| :-- | :-- | :-- |
| Desenhar o corpo só nas posições dos passos | O mundo treme, mesmo com muitos quadros | Desenhar a posição [entre o passo anterior e o atual][passo] |
| Girar a câmera no passo, e não no quadro | A mira anda aos pulinhos | Ler o mouse a cada quadro |
| Suavizar ou acelerar o mouse | A mira boia e nunca para no mesmo lugar | Ganho fixo, sem filtro |
| Multiplicar o mouse pelo tempo do quadro | A sensibilidade muda quando o jogo pesa | Usar só o quanto o mouse andou |
| Juntar quadros na fila antes de mostrar | A resposta chega atrasada | Manter a fila curta e medir o atraso |
| Andar e parar sem embalo | O corpo parece uma câmera voando | Aceleração e atrito, como na tabela |
| Enroscar nas quinas dos blocos | O corpo trava ao raspar na parede | Resolver a batida um eixo por vez, [como o Minecraft faz][colisao] |

## Onde dá para superar

São propostas. Cada uma ainda precisa de teste.

- **Resposta das teclas:** no Minecraft, um comando pode esperar [até 50 ms][ticks] pelo próximo passo. Um passo mais curto para o corpo diminui essa espera, como mostra a [medição do controle](medicoes/controle/README.md).
- **Agachar:** a descida pode ser suave sem atrasar o comando.
- **Balanço, mão e campo de visão:** cada efeito pode ter o próprio ajuste, até zero.

## O que não foi confirmado

- **Quanto o campo de visão abre na corrida:** o número que circula é 15%, mas nenhuma página aberta confirmou.
- **Tamanho do balanço:** a fórmula apareceu, mas não o valor que ela usa ao andar e ao correr.
- **Quanto a mão atrasa:** as fontes dizem que atrasa, e não quanto.
- **A mão na 1.8:** a página sobre o atraso fala de versões atuais.
- **Posição desenhada entre os passos:** modders usam esse recurso, e a [Fabric][fabric] descreve o valor que serve para isso. Nenhuma página da Mojang foi encontrada.

[bob]: https://forums.minecraftforge.net/topic/106836-1165-drawing-lines-from-the-center-of-screen-with-view-bobbing-enabled/
[colisao]: https://www.mcpk.wiki/wiki/Collisions
[fabric]: https://docs.fabricmc.net/develop/rendering/hud
[golpe]: https://forums.minecraftforge.net/topic/36177-confirmation-clarification-of-arm-swing-parameters-used-for-model-animation/
[horizontal]: https://www.mcpk.wiki/wiki/Horizontal_Movement_Formulas
[jump]: https://minecraft.wiki/w/Jumping
[mao]: https://modrinth.com/mod/noshake
[mcsprint]: https://www.mcpk.wiki/wiki/Sprinting
[mouse]: https://www.mcpk.wiki/wiki/Mouse_Movement
[options]: https://minecraft.wiki/w/Options
[passo]: https://gafferongames.com/post/fix_your_timestep/
[player]: https://minecraft.wiki/w/Player
[queda]: https://mojira.dev/MC-225335
[sneak]: https://minecraft.wiki/w/Sneaking
[spigot]: https://hub.spigotmc.org/jira/si/jira.issueviews:issue-html/SPIGOT-3807/SPIGOT-3807.html
[sprint]: https://minecraft.wiki/w/Sprinting
[ticks]: https://www.mcpk.wiki/wiki/Ticks
[vertical]: https://www.mcpk.wiki/wiki/Vertical_Movement_Formulas
