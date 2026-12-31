# Quanto cada comando demora para aparecer?

**No ritmo do Minecraft, andar, correr e pular esperam de 2 a 51 ms para mexer a câmera. Com um passo de 5 ms, esperam de 2 a 6 ms, e o corpo anda na mesma velocidade.** O Arthur jogou e [ficou com ele](../../../decisoes/0009-o-controle.md).

A Claire mediu em 30/12/2026, com a partida de verdade em um chão liso, sem janela. Cada gesto se repetiu 50 vezes, com a tecla descendo em cada milissegundo do passo. A Yuna repetiu a medição, chegou aos mesmos números e apontou o que faltava explicar.

## Os três controles

Só o pronto continua no jogo. Os outros dois estão [neste commit](https://github.com/wetriednaming/voxel/tree/c2fa3ea), em que a tecla C passava de um para o outro.

| Controle | O que muda |
| :-- | :-- |
| Minecraft | O corpo ouve o jogador 20 vezes por segundo, como no jogo de antes |
| Pronto | Ouve 200 vezes por segundo, com o mesmo peso. Os olhos descem suaves, raspar na parede não para a corrida e um pulo pedido até 0,1 s antes do chão vale |
| Firme | Como o pronto, com a parada mais curta |

## Os números

Do menor ao maior valor. Onde há um número só, os 50 deram igual. "Antes" é [o jogo antes desta mudança](https://github.com/wetriednaming/voxel/tree/8eb161d), já com o medidor.

| Gesto | Antes | Pronto | Firme |
| :-- | --: | --: | --: |
| Da tecla até a câmera andar | 2 a 51 ms | 2 a 6 ms | 2 a 6 ms |
| Da tecla até 90% da velocidade | 152 a 201 ms | 167 a 171 ms | 167 a 171 ms |
| Quanto desliza ao parar de andar | 0,26 a 0,47 bloco | 0,25 a 0,27 bloco | 0,21 a 0,23 bloco |
| Quanto desliza ao parar de correr | 0,33 a 0,61 bloco | 0,33 a 0,36 bloco | 0,27 a 0,30 bloco |
| Da tecla até sair do chão | 2 a 51 ms | 2 a 6 ms | 2 a 6 ms |
| Altura do pulo | 1,249 bloco | 1,261 bloco | 1,261 bloco |
| Tempo no ar | 599 ms | 564 ms | 564 ms |
| Velocidade da câmera de 20 a 10 ms antes do chão | 2,1 blocos/s | 8,2 blocos/s | 8,2 blocos/s |
| Da tecla até a câmera descer ao agachar | 2 a 51 ms | 4 a 8 ms | 4 a 8 ms |
| Da tecla até 90% da descida ao agachar | 47 a 96 ms | 88 a 92 ms | 88 a 92 ms |

- **A opção Minecraft não era igual ao jogo de antes.** Ela já não parava a queda perto do topo do pulo. Por isso sobe 1,252 bloco e chega ao chão a 2,4 blocos por segundo. Nas outras 16 linhas, as duas dão o mesmo.
- **O pulo subiu 12 milímetros** em relação ao jogo de antes.
- **Parar ficou previsível.** No ritmo do Minecraft, a mesma parada pode ir quase o dobro mais longe, conforme o instante em que a tecla sobe.
- **O pouso ficou seco.** Antes, a tela gastava 50 ms no último pedaço da queda e escondia a velocidade dela. No instante do toque, o corpo cai a 8,5 blocos por segundo. Isso também encurta o tempo no ar. Só jogando dá para saber se é melhor.
- **Correr pulando ficou 1% mais rápido:** 7,20 blocos por segundo, contra 7,13. Andar, correr e agachar não mudaram.
- **Agachar começa antes e termina parecido.** A descida mais rápida caiu de 1,6 para 1,3 bloco por segundo.
- **Raspar na parede:** no ritmo do Minecraft, encostar a 1 grau já derruba a corrida de 5,6 para 4,3 blocos por segundo. Nos outros dois, ela só para em cerca de 30 graus.

## Como o passo curto não muda a física

A conta do Minecraft foi refeita para passos de qualquer tamanho, em [`embalo.rs`](../../../../src/embalo.rs). Com as mesmas teclas e sem bater em nada, o corpo passa pelos mesmos lugares a cada 50 ms. Um teste compara os dois caminhos.

O passo custa de 0,28 a 0,29 µs no computador do Arthur. A Yuna mediu isso em seis séries de 500 mil passos, correndo em chão plano e sem desenhar. A 200 por segundo, são 0,06 ms de cada segundo. A primeira conta da Claire deu 0,41 µs, mas a receita dela não foi guardada.

A parada do firme desliza o mesmo que um freio constante de 80 ms, o valor mais curto que [Sensação E1](../../originais/sensacao-de-jogo.md) propõe comparar. A do Minecraft equivale a uns 120.

## Para repetir

No jogo de hoje, o comando mede só o controle que ficou. No commit acima, mede os três.

```powershell
cargo run --release -- controlar saida
```

Os números completos estão em [controle.csv](controle.csv).

## O que não confiar

- **O teclado, o Windows e a tela ficam de fora.** Os tempos começam quando o jogo recebe a tecla.
- **O controle Minecraft é a nossa conta,** feita com os números da pesquisa. Ninguém mediu o jogo original.
- **Nenhum número diz qual é melhor.** Quem escolheu foi o Arthur, jogando.
