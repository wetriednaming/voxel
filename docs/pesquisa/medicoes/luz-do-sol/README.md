# A luz do sol, medida no jogo

Quanto a [luz do sol](https://github.com/wetriednaming/voxel/issues/46) pesa e quanto a borda da sombra treme, na versão feita para entrar no jogo. "Antes" é a [versão de teste](https://github.com/wetriednaming/voxel/blob/4c9688e5c053be7da7329126e1331e0ce4d67453/docs/pesquisa/medicoes/luz/README.md) que o Arthur experimentou.

![O terreno sem a luz e de manhã com ela, a rocha no entardecer e o sol baixo atrás das árvores](../../../imagens/luz-do-sol.webp)

## Peso

Tempo da placa de vídeo por quadro, em milissegundos, com as três partes ligadas. É a média das medianas de quatro lugares.

| O que se mede | Terreno de teste, 1080p | Terreno cheio, 1080p | Terreno de teste, 4K | Terreno cheio, 4K |
| :-- | --: | --: | --: | --: |
| Antes | 0,275 | 0,533 | 0,711 | 0,984 |
| Agora, com o jogador e o sol andando | 0,181 | 0,249 | 0,665 | 0,740 |
| Agora, com todos os mapas refeitos no mesmo quadro | 0,236 | 0,707 | 0,690 | 1,136 |

- **Os mapas de sombra só são refeitos quando mudam:** a cada minuto do dia do jogo ou quando o jogador se afasta. Antes, eram refeitos em todo quadro.
- **O pior quadro do terreno cheio ficou mais pesado que antes.** Ele refaz os seis mapas de uma vez, e isso quase só acontece quando a sombra liga ou o jogador pula para longe.
- **A memória dos mapas continua em 48 MiB.** Cada um ocupa a metade, mas agora são seis, e não três. O Arthur aceitou esse total em 30/12/2026.
- **Cada face tem 24 bytes,** com as quinas junto. Antes, eram 28 sem as quinas e 32 com elas.

## Tremor

O sol anda por quatro minutos do dia do jogo, em 40 quadros. Em cada milhão de pixels, no pior lugar:

| O que se conta                              |  Antes | Agora |
| :------------------------------------------ | -----: | ----: |
| Mudam em um quadro e voltam no seguinte     |    573 |     0 |
| Clareiam e escurecem de novo, mesmo devagar | 23.813 | 1.027 |

A borda tremia porque é feita de pixels, e eles giravam com o sol a cada quadro. Agora a sombra de cada minuto fica parada, e uma vira a outra aos poucos.

## Viradas

Ao meio-dia e à meia-noite, a luz passa de uma parede para a oposta. Às seis e às dezoito, o sol e a lua trocam de lugar. A tabela compara a imagem de um segundo do dia antes com a de um segundo depois, no pior caso de quatro lugares e quatro viradas:

| Sombra ligada | Pixels que mudam à vista, antes | Maior mudança, antes | Pixels, agora | Maior mudança, agora |
| :-- | --: | --: | --: | --: |
| Com a cor | 0% | 1 em 255 | 0% | 1 em 255 |
| Com a cor desligada | 23% | 53 em 255 | 0% | 1 em 255 |

A Yuna achou o salto. Sem a cor, nada enfraquecia o sol de lado nem perto do horizonte, e a parede inteira mudava de tom de uma vez. Agora a sombra some aos poucos nesses dois casos. Com a cor ligada, as imagens continuam idênticas.

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 29 e 30/12/2026, com outros programas abertos.
- `cargo run --release -- medir PASTA` cronometra na própria placa, sem o processador nem a janela. Cada linha de [quadros.csv](dados/quadros.csv) tem 750 quadros.
- `cargo run --release -- olhar PASTA` tira as fotos e conta o tremor, em [tremor.csv](dados/tremor.csv), e as viradas, em [viradas.csv](dados/viradas.csv).
- O terreno cheio repete o de teste até onde a neblina fecha, com cerca de 119 mil faces.
- O peso foi medido de novo depois da revisão da Yuna, porque o primeiro quadro do terreno cheio usava as sombras do terreno de teste. Os números da tabela mudaram menos de 0,01 ms. O desenho sem luz, em que nada foi mexido, mudou até 0,007 ms.
- O "Antes" do tremor foi contado de novo, com a mesma regra. O do peso vem das duas primeiras rodadas daquela versão.

## Com a janela aberta

Os números do F3 em uma captura do Arthur, com a luz toda ligada, o sol andando e a janela maximizada em uma tela de 1080p:

| Agora | Média | 1% low | 0,1% low |
| ----: | ----: | -----: | -------: |
| 5.134 | 4.945 |  1.356 |      572 |

O mouse estava solto no momento da captura, então ela não prova o ritmo com o jogador andando. O terreno de teste é pequeno, e esses números vão cair quando o mundo crescer.

**Não foi medido:** outra placa de vídeo, nem uma volta inteira pelo terreno com o jogador andando.
