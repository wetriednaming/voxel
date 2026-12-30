# Quanto o giro da câmera demora para aparecer?

**O jogo leva 0,56 ms entre o pedido do mouse e o fim do desenho do quadro com o giro.** Com a carga simulada de terreno, a mediana sobe no máximo 0,1 ms. Quanto falta até a tela ainda não dá para dizer com segurança.

A Claire mediu em 30/12/2026, em uma GeForce RTX 4060 com Ryzen 5 5600, no Windows, em um monitor de 240 Hz. A tela troca de imagem a cada 4,17 ms. A Yuna refez as contas da primeira versão e achou quatro defeitos no programa. Os números daqui são de depois do conserto.

## Do mouse até enviar o quadro

É o jogo como ele é, em 1.178 toques. Mediana e, depois da barra, o tempo que 99 em cada 100 toques não passam. Em milissegundos. "Enviar" inclui entregar o quadro para apresentação.

| Trecho | Janela, sem carga | Janela, carga sem parar | Tela cheia, sem carga | Tela cheia, carga sem parar |
| :-- | --: | --: | --: | --: |
| Do Windows até o jogo receber | 0,32 / 0,58 | 0,34 / 0,74 | 0,32 / 0,66 | 0,34 / 0,77 |
| Até o quadro começar | 0,01 / 0,03 | 0,01 / 0,07 | 0,01 / 0,04 | 0,01 / 0,04 |
| Até o quadro ser enviado | 0,19 / 0,29 | 0,25 / 0,63 | 0,22 / 0,36 | 0,28 / 0,58 |
| **Total** | **0,52 / 0,80** | **0,61 / 1,32** | **0,56 / 0,89** | **0,65 / 1,09** |

A carga pesa mais nos toques lentos: na janela, o segundo número sobe 0,5 ms. A medição anterior, com o programa ainda por consertar, deu 0,61 ms no total. Diferenças desse tamanho entre uma vez e outra são normais.

## Os quadros lentos

O jogo desenha uns 4.900 quadros por segundo na janela e 3.700 em tela cheia, sem carga. A tabela mostra o pior quadro de cada uma das duas rodadas, em milissegundos.

| Terreno                      |      Janela |  Tela cheia |
| :--------------------------- | ----------: | ----------: |
| Sem carga                    | 0,59 e 0,77 | 0,79 e 1,39 |
| Voo, 480 pedaços por segundo | 0,65 e 0,69 | 0,86 e 1,10 |
| Sem parar                    | 0,90 e 4,32 | 0,80 e 0,90 |

De 195.440 quadros, um passou dos 4,17 ms da tela, com o terreno chegando sem parar.

## Até a tela

A placa sabe dizer quando o primeiro pixel de cada quadro saiu para o monitor. **Só que preparar o jogo para isso muda o jogo.** A Claire abriu o jogo normal oito vezes, alternando:

| Hora da tela                            | Quadros por segundo | Aberturas |
| :-------------------------------------- | ------------------: | --------: |
| Desligada, como no jogo                 |    de 4.576 a 4.883 |    4 de 4 |
| Ligada, depois do primeiro meio segundo |                 240 |    4 de 4 |

A Yuna repetiu com outra montagem e viu cair de uns 4.800 para 480. Ela também achou o que basta para isso: criar as imagens da janela com a opção `VK_SWAPCHAIN_CREATE_PRESENT_TIMING_BIT_EXT`, mesmo sem perguntar hora nenhuma. Por que o driver faz isso não é conhecido, e o ritmo em que ele para não é sempre o mesmo.

Com o jogo preso assim, na janela, 296 toques deram:

| Trecho                             |         Tempo |
| :--------------------------------- | ------------: |
| Do mouse até enviar o quadro       |   6,21 / 8,49 |
| Do mouse até o primeiro pixel sair | 24,78 / 27,19 |

Isso mostra quanto custa esperar a tela, e não quanto o jogo demora. O quadro pronto ainda fica uns 19 ms na fila, ou quatro trocas de imagem.

**Uma medição antiga deu 7,2 ms até a tela.** Foi a única em que o jogo não ficou preso com a hora ligada. O programa daquele dia ainda não descobria as horas erradas, e de 11 a 30 trocas por rodada saíram do compasso. Não dá para conferir de novo, então o número fica só como história.

## Como foi medido

- **Os toques.** O programa pede ao Windows para mexer o mouse de 40 a 47 unidades, em intervalos de 25 a 55 ms. A distância muda a cada toque, e por ela o programa descobre se algum se perdeu. No fim de cada rodada, o mouse para, e a medição só continua se todos os toques chegaram. O caminho é o mesmo de um mouse de verdade, dentro do jogo de verdade.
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
- **A hora do primeiro pixel não é a do giro visto.** Falta o tempo de o monitor acender a imagem.
- **Nem toda hora da tela vale.** Em tela cheia, e na segunda volta da janela, a maioria das horas não podia estar certa. O programa descobre isso e deixa as colunas vazias. O tempo até o envio continua valendo.
- **O arquivo com a tela presa pode ter toques a menos.** O programa daquele dia deixava de fora o toque que ficava sem a hora da tela em uma rodada boa. Isso já foi consertado, e a medição não foi refeita.
- **A carga não é um mundo carregando.** Falta gerar, iluminar, ler do disco e desenhar os pedaços novos.
- **Isto não compara o Vulkan com outra tecnologia.** Mostra só que, aqui, a carga simulada não prejudicou a câmera.
- **É um computador só.** Os números não servem para prometer nada em outro.

## Os dados

| Medição | Cada toque | Cada rodada |
| :-- | :-- | :-- |
| O jogo como ele é | [toques](jogo-toques.csv) | [quadros](jogo-quadros.csv) |
| Com a hora da tela, preso | [toques](com-a-tela-preso-toques.csv) | [quadros](com-a-tela-preso-quadros.csv) |
| A antiga, dos 7,2 ms | [toques](antiga-toques.csv) | [quadros](antiga-quadros.csv) |
