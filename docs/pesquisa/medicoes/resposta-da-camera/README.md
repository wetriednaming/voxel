# Quanto o giro da câmera demora para aparecer?

**Com a janela solta, o giro aparece em 7,2 ms. Com ela presa ao ritmo da tela, o jogo já gasta 6,4 ms só até enviar o quadro.** Carregar terreno quase não muda a resposta. O maior atraso que dá para tirar está no estado preso.

A Claire mediu em 30/12/2026, em uma GeForce RTX 4060 com Ryzen 5 5600, no Windows, em um monitor de 240 Hz. A tela troca de imagem a cada 4,17 ms.

## Os dois estados

O mesmo jogo, sem nenhum ajuste diferente, rodou de dois jeitos. O que faz ele cair em um ou no outro ainda não se sabe.

- **Solto:** o jogo desenha uns 3.700 quadros por segundo, e a tela mostra o mais novo.
- **Preso:** o jogo desenha 240 por segundo, e cada quadro espera a vez dele.

## O caminho do giro

Mediana e, depois da barra, o tempo que 99 em cada 100 toques não passam. Em milissegundos.

| Trecho | Solto, sem carga | Solto, carga sem parar | Preso, sem carga | Preso, carga sem parar |
| :-- | --: | --: | --: | --: |
| Do Windows até o jogo receber | 0,33 / 0,76 | 0,38 / 0,94 | 2,19 / 4,30 | 2,33 / 4,75 |
| Até o quadro começar | 0,01 / 0,08 | 0,01 / 0,07 | 0,01 / 0,03 | 0,01 / 0,03 |
| Até o quadro ser enviado | 0,16 / 0,59 | 0,21 / 0,65 | 4,11 / 6,28 | 4,11 / 6,28 |
| **Do começo até enviar** | **0,52 / 1,07** | **0,61 / 1,24** | **6,33 / 9,33** | **6,43 / 9,38** |
| **Do começo até a tela** | **7,15 / 9,32** | **7,38 / 9,33** | sem medida | sem medida |

- **Solto:** o quadro pronto leva de 4,3 a 9,0 ms para aparecer. Esperar a próxima troca de imagem explicaria de 0 a 4,2. Sobra uma troca inteira, e a suspeita é o Windows, que junta a janela com o resto da área de trabalho.
- **Preso:** o jogo lê o mouse e só depois pede a imagem para desenhar. Em uma sonda à parte, esse pedido esperou 3,5 ms por quadro. O giro já nasce velho.

## Os quadros lentos

O pior quadro de cada rodada, em milissegundos.

| Terreno | Solto | Preso, na janela | Preso, em tela cheia |
| :-- | --: | --: | --: |
| Sem carga | de 0,93 a 2,94 | de 4,59 a 6,80 | de 6,59 a 8,79 |
| Voo, 480 pedaços por segundo | de 0,94 a 1,10 | de 6,71 a 6,88 | de 6,45 a 6,67 |
| Sem parar | de 1,13 a 1,43 | de 6,71 a 15,83 | de 6,52 a 6,67 |

- **Solto:** nenhuma troca de imagem se perdeu, nem com cerca de 4.900 pedaços por segundo.
- **Preso:** a carga não derrubou o ritmo de 240 quadros por segundo. Se alguma imagem se repetiu na tela, esta medida não vê.

## O que dá para melhorar

São propostas. Nenhuma foi testada.

1. **Pedir a imagem antes de ler o mouse.** No estado preso, pode tirar uns 3,5 ms do atraso.
2. **Descobrir o que prende a janela.** Sem isso, o jogo muda de comportamento sem ninguém pedir.

## Como foi medido

- **Os toques.** O programa pede ao Windows para mexer o mouse 40 unidades, em intervalos de 25 a 55 ms. O caminho é o mesmo de um mouse de verdade, dentro do jogo de verdade.
- **A hora da tela.** A placa diz quando o primeiro pixel de cada quadro sai para o monitor, pela [`VK_EXT_present_timing`](https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_present_timing.html).
- **A carga.** O jogo ainda não carrega terreno. Outra linha de execução monta pedaços de 32 × 32 × 32 blocos do terreno de teste, e o jogo os envia à placa. O ritmo de voo é o de quem anda 60 blocos por segundo vendo 512, pela [conta do relatório de engenharia](../../originais/engenharia-claire.md#33-andar-custa-pouco-por-segundo-mas-chega-em-rajadas).
- **As rodadas.** São 12 por medição, com 1 segundo de aquecimento e 4 de coleta. A ordem se inverte de uma volta para a outra.

Para repetir, sem mexer no mouse por um minuto:

```powershell
cargo run --release -- responder saida
```

## O que não confiar

- **O atraso do mouse e o do monitor ficam de fora.** Medir isso exige um sensor ou uma câmera rápida.
- **No estado preso não há hora da tela.** A placa repete horas velhas, anteriores ao envio do quadro. O programa descobre isso e deixa as colunas vazias.
- **O estado solto só foi medido na janela.** Depois da primeira medição completa, o jogo caiu sempre no preso. Falta comparar com a tela cheia.
- **Os dados do estado solto vêm de uma versão anterior do programa**, sem a tela cheia e sem a conferência das horas velhas. As 11 a 30 trocas "fora do compasso" por rodada devem ser horas repetidas. Nos 1.183 toques, o quadro sempre apareceu pelo menos 4,3 ms depois do envio, então o atraso não foi afetado.
- **A carga não é um mundo carregando.** Falta gerar, iluminar, ler do disco e desenhar os pedaços novos.
- **Isto não compara o Vulkan com outra tecnologia.** Mostra só que, aqui, a carga simulada não prejudicou a câmera.
- **É um computador só.** Os números não servem para prometer nada em outro.

## Os dados

| Estado | Cada toque                 | Cada rodada                  |
| :----- | :------------------------- | :--------------------------- |
| Solto  | [toques](solto-toques.csv) | [quadros](solto-quadros.csv) |
| Preso  | [toques](preso-toques.csv) | [quadros](preso-quadros.csv) |
