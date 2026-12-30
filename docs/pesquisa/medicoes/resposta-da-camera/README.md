# Quanto o giro da câmera demora para aparecer?

**O jogo leva 0,61 ms entre o pedido do mouse e o envio do quadro com o giro.** Carregar terreno soma no máximo 0,1 ms. Até a tela, a única medida que parece valer deu uns 7,2 ms, e a maior parte é espera fora do nosso código.

A Claire mediu em 30/12/2026, em uma GeForce RTX 4060 com Ryzen 5 5600, no Windows, em um monitor de 240 Hz. A tela troca de imagem a cada 4,17 ms.

## Do mouse até enviar o quadro

É o jogo como ele é, em 1.178 toques. Mediana e, depois da barra, o tempo que 99 em cada 100 toques não passam. Em milissegundos.

| Trecho | Janela, sem carga | Janela, carga sem parar | Tela cheia, sem carga | Tela cheia, carga sem parar |
| :-- | --: | --: | --: | --: |
| Do Windows até o jogo receber | 0,39 / 0,70 | 0,40 / 0,75 | 0,38 / 0,71 | 0,41 / 0,91 |
| Até o quadro começar | 0,01 / 0,07 | 0,01 / 0,08 | 0,01 / 0,04 | 0,01 / 0,04 |
| Até o quadro ser enviado | 0,18 / 0,28 | 0,23 / 0,44 | 0,22 / 0,31 | 0,27 / 0,49 |
| **Total** | **0,58 / 0,94** | **0,65 / 1,06** | **0,61 / 0,97** | **0,70 / 1,20** |

## Os quadros lentos

O jogo desenha uns 4.900 quadros por segundo na janela e 3.700 em tela cheia, sem carga. A tabela mostra o pior quadro de cada uma das duas rodadas, em milissegundos.

| Terreno                      |      Janela |  Tela cheia |
| :--------------------------- | ----------: | ----------: |
| Sem carga                    | 0,67 e 0,91 | 0,80 e 0,99 |
| Voo, 480 pedaços por segundo | 0,66 e 0,98 | 0,73 e 0,83 |
| Sem parar                    | 0,86 e 9,58 | 1,00 e 2,61 |

Só um quadro passou dos 4,17 ms da tela: o de 9,58, com o terreno chegando sem parar.

## Até a tela

A placa sabe dizer quando cada quadro saiu para o monitor. **Só que pedir essa hora muda o jogo.** Abri o jogo normal oito vezes, alternando:

| Hora da tela                            | Quadros por segundo | Aberturas |
| :-------------------------------------- | ------------------: | --------: |
| Desligada, como no jogo                 |    de 4.576 a 4.883 |    4 de 4 |
| Ligada, depois do primeiro meio segundo |                 240 |    4 de 4 |

Com ela ligada, o jogo passa a esperar a tela a cada quadro. A causa dentro do driver não é conhecida. Na primeira medição completa isso não aconteceu, e por isso há dois resultados:

| Com a hora da tela ligada             |  Até enviar |    Até a tela |
| :------------------------------------ | ----------: | ------------: |
| Solto, na primeira medição, sem carga | 0,52 / 1,07 |   7,15 / 9,32 |
| Preso aos 240 quadros, na janela      | 6,32 / 8,46 | 24,48 / 26,56 |

- **Solto:** é o mais parecido com o jogo de verdade. O quadro pronto leva de 4,3 a 9,0 ms para aparecer. Esperar a próxima troca de imagem explicaria de 0 a 4,2. Sobra uma troca inteira, e a suspeita é o Windows, que junta a janela com o resto da área de trabalho.
- **Preso:** mostra quanto custa esperar a tela. O quadro pronto ainda fica uns 18 ms na fila, ou quatro trocas de imagem. Vale lembrar disso se um dia o jogo ganhar uma opção para limitar os quadros.

## Pedir a imagem antes de ler o mouse

O jogo lia o mouse e só depois esperava a tela entregar uma imagem para desenhar. Agora ele espera primeiro. Medi as duas versões uma atrás da outra:

| Situação | Trecho | Antes | Depois |
| :-- | :-- | --: | --: |
| O jogo como ele é | Até enviar | 0,61 / 1,03 | 0,62 / 1,09 |
| Preso aos 240 quadros, na janela | Até enviar | 6,32 / 8,46 | 2,40 / 4,50 |
| Preso aos 240 quadros, na janela | Até a tela | 24,48 / 26,56 | 20,55 / 22,68 |

- **No jogo de hoje, nada muda.** Ele quase nunca espera a tela, então não havia atraso para tirar.
- **Quando o jogo espera a tela, o giro sai uns 4 ms mais novo.** Deve valer para placas que não têm o modo de mostrar só a imagem mais nova. Isso não foi testado em nenhuma.

## Como foi medido

- **Os toques.** O programa pede ao Windows para mexer o mouse 40 unidades, em intervalos de 25 a 55 ms. O caminho é o mesmo de um mouse de verdade, dentro do jogo de verdade.
- **A hora da tela.** Vem da [`VK_EXT_present_timing`](https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_present_timing.html), que marca o primeiro pixel de cada quadro.
- **A carga.** O jogo ainda não carrega terreno. Outra linha de execução monta pedaços de 32 × 32 × 32 blocos do terreno de teste, e o jogo os envia à placa. O ritmo de voo é o de quem anda 60 blocos por segundo vendo 512, pela [conta do relatório de engenharia](../../originais/engenharia-claire.md#33-andar-custa-pouco-por-segundo-mas-chega-em-rajadas).
- **As rodadas.** São 12 por medição, com 1 segundo de aquecimento e 4 de coleta. A ordem se inverte de uma volta para a outra.

Para repetir, sem mexer no mouse por um minuto:

```powershell
cargo run --release -- responder saida
```

Com a hora da tela, sabendo que ela muda o jogo:

```powershell
cargo run --release -- responder-tela saida
```

## O que não confiar

- **O atraso do mouse e o do monitor ficam de fora.** Medir isso exige um sensor ou uma câmera rápida.
- **Os 7,2 ms até a tela vêm de uma medição só,** na janela, com uma versão anterior do programa. As 11 a 30 trocas "fora do compasso" por rodada devem ser horas repetidas. Nos 1.183 toques, o quadro sempre apareceu pelo menos 4,3 ms depois do envio.
- **Em tela cheia não há hora da tela.** A placa repete horas velhas, anteriores ao envio do quadro. O programa descobre isso e deixa as colunas vazias.
- **A carga não é um mundo carregando.** Falta gerar, iluminar, ler do disco e desenhar os pedaços novos.
- **Isto não compara o Vulkan com outra tecnologia.** Mostra só que, aqui, a carga simulada não prejudicou a câmera.
- **É um computador só.** Os números não servem para prometer nada em outro.

## Os dados

| Medição | Cada toque | Cada rodada |
| :-- | :-- | :-- |
| O jogo como ele é | [toques](jogo-toques.csv) | [quadros](jogo-quadros.csv) |
| Com a hora da tela, solto | [toques](com-a-tela-solto-toques.csv) | [quadros](com-a-tela-solto-quadros.csv) |
| Com a hora da tela, preso | [toques](com-a-tela-preso-toques.csv) | [quadros](com-a-tela-preso-quadros.csv) |
| Depois do conserto, o jogo como ele é | [toques](conserto-jogo-toques.csv) | [quadros](conserto-jogo-quadros.csv) |
| Depois do conserto, com a hora da tela | [toques](conserto-com-a-tela-toques.csv) | [quadros](conserto-com-a-tela-quadros.csv) |
