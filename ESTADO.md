# Estado: Voxel

Prazo: v0.2.0, a etapa Andar, sem data.

## Onde paramos

O Arthur deu a [direção](docs/decisoes/0002-a-direcao-do-jogo.md): um jogo tipo Minecraft, que acerta câmera, movimento, mão e animação antes de crescer. O [plano](docs/plano.md) diz em que ordem o jogo cresce. O Arthur deu o ok para o código em 29/12/2026, e a janela, a câmera, o corpo, o balanço dos passos, o terreno no estilo [Natural](docs/design.md#texturas), o contador de FPS, a luz do sol, os [fachos](docs/pesquisa/medicoes/fachos-de-luz/README.md) e o [som dos passos](sons/README.md) já entraram. Ele achou o corpo praticamente idêntico ao do Minecraft e escolheu o balanço do meio, que é o padrão. A Yuna revisou cada parte, e o que ela pediu foi corrigido antes de entrar. As sombras ficam com 48 MiB, com o ok do Arthur. Em 30/12/2026, ele jogou com a luz, os fachos e o [FPS no topo](docs/pesquisa/medicoes/topo-e-rocha/README.md) juntos e gostou. No mesmo dia, ele [adiantou o corpo](docs/decisoes/0008-o-corpo-antes-da-etapa-mexer.md) em terceira pessoa: primeiro o movimento, e a aparência depois. A versão inicial entrou com o ok dele, e o movimento será [refeito](https://github.com/wetriednaming/voxel/issues/80), sem data. Nada entra na `main` antes de o Arthur gostar. O alvo é o computador dele. A tecnologia é [Rust com Vulkan, em núcleo próprio](docs/decisoes/0003-a-tecnologia.md). O nome continua em aberto.

A Yuna [revisou a comparação](https://github.com/wetriednaming/voxel/issues/3) dos seis pareceres. As [três dúvidas de profundidade](docs/pesquisa/comparacao.md#dúvidas-para-a-yuna) ficaram para depois. A Giulia e a Yuki disseram o que os clones erram além da câmera, e isso entrou no plano.

## O que vem agora

1. [A medida da câmera](https://github.com/wetriednaming/voxel/issues/26). A [medição](docs/pesquisa/medicoes/resposta-da-camera/README.md) já entrou: o jogo leva 0,56 ms do mouse até enviar o quadro. Falta afinar parada, corrida, pulo e agachamento.
2. [O custo dos fachos](https://github.com/wetriednaming/voxel/issues/54) olhando de frente e de costas para o sol.
3. As [texturas de outros autores](https://github.com/wetriednaming/voxel/issues/40) ficam para depois.
4. Sem pressa, [manter as cores iguais em toda placa](https://github.com/wetriednaming/voxel/issues/35).

## Cuidado com

- O repositório é público, e tudo o que entra aparece na hora, até rascunho.
- O Git de cada computador pode assinar commit com e-mail pessoal. Confira o autor antes de enviar.
- Três documentos numeram os experimentos com E. Diga sempre de quem é.
- Preparar a janela para dizer a hora em que o quadro apareceu segura o ritmo do jogo nesta placa. Só a medição `responder-tela` faz isso.
- Ao meio-dia exato, sobra uma linha clara na quina de algumas paredes. Vem da sombra do sol.
- Quando der para quebrar blocos, a conta de onde é fechado precisa ser refeita em volta de cada mudança.
- Os números da Claire vêm de um computador só e de um mundo de teste. Não servem para prometer desempenho.
- Só as fontes do estudo de profundidade foram abertas de novo. As dos outros pareceres ainda não.

## Depende do Arthur

- Escolher quais das [quatro ideias do BSL](docs/pesquisa/iluminacao-bsl.md#o-que-vale-trazer) que restam entram, e quando. A Claire começaria pela folha acesa contra o sol.

## Onde está cada coisa

- As etapas até o jogo completo: [plano](docs/plano.md).
- O que foi aprovado: as [decisões](docs/decisoes), da 0001 à 0008.
- Os textos completos e os autores: [pesquisa](docs/pesquisa/README.md).
- O básico das animações e o que fica para depois: [animações](docs/animacoes.md).
- O alvo da câmera: [como o Minecraft faz](docs/pesquisa/camera-e-movimento.md).
- O resumo de tudo: [comparação](docs/pesquisa/comparacao.md) e [o que decidir](docs/pesquisa/decidir.md).

Atualizado por Claire em 30/12/2026 às 19:27.
