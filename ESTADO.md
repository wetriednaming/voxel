# Estado: Voxel

Prazo: v0.2.0, a etapa Andar, sem data.

## Onde paramos

O Arthur deu a [direção](docs/decisoes/0002-a-direcao-do-jogo.md): um jogo tipo Minecraft, que acerta câmera, movimento, mão e animação antes de crescer. O [plano](docs/plano.md) diz em que ordem o jogo cresce. A janela, a câmera, o corpo, o balanço dos passos, o terreno no estilo [Natural](docs/design.md#texturas), o contador de FPS, a luz do sol, os [fachos](docs/pesquisa/medicoes/fachos-de-luz/README.md) e o [som dos passos](sons/README.md) já entraram. O Arthur jogou com tudo isso e gostou. Em 30/12/2026, [adiantou o corpo](docs/decisoes/0008-o-corpo-antes-da-etapa-mexer.md) em terceira pessoa: primeiro o movimento, e a aparência depois. A versão inicial entrou com o ok dele, e o movimento será [refeito](https://github.com/wetriednaming/voxel/issues/80), sem data. Nada entra na `main` antes de o Arthur gostar. O alvo é o computador dele. A tecnologia é [Rust com Vulkan, em núcleo próprio](docs/decisoes/0003-a-tecnologia.md). O nome continua em aberto.

As [três dúvidas de profundidade](docs/pesquisa/comparacao.md#dúvidas-para-a-yuna) ficaram para depois.

## O que vem agora

Em 30/12/2026, o Arthur pausou a expansão: primeiro se conclui o que já começou. Cada pessoa fica com uma tarefa por vez, e frente nova espera o ok dele.

1. [O controle](https://github.com/wetriednaming/voxel/issues/26), com a Claire: afinar parada, corrida, pulo e agachamento, com o Arthur jogando. A [medição](docs/pesquisa/medicoes/resposta-da-camera/README.md) já entrou. Ao mesmo tempo, [os fachos](https://github.com/wetriednaming/voxel/issues/54), com a Yuna.
2. [Testes no Windows](https://github.com/wetriednaming/voxel/pull/86), à espera da Yuna. Depois dos fachos, [as cores em toda placa](https://github.com/wetriednaming/voxel/issues/35), com a Claire.
3. [O movimento do corpo](https://github.com/wetriednaming/voxel/issues/80), depois do controle.

As [pesquisas de personagens](https://github.com/wetriednaming/voxel/issues/63), da 63 à 68, esperam o ok do Arthur. No [projeto aberto](https://github.com/wetriednaming/voxel/issues/70), a [procedência](https://github.com/wetriednaming/voxel/pull/81) vem antes das licenças e espera a Yuna.

## Cuidado com

- O repositório é público, e tudo o que entra aparece na hora, até rascunho.
- O Git de cada computador pode assinar commit com e-mail pessoal. Confira o autor antes de enviar.
- Três documentos numeram os experimentos com E. Diga sempre de quem é.
- Preparar a janela para dizer a hora em que o quadro apareceu segura o ritmo do jogo nesta placa. Só a medição `responder-tela` faz isso.
- Ao meio-dia exato, sobra uma linha clara na quina de algumas paredes. Vem da sombra do sol.
- Quando der para quebrar blocos, a conta de onde é fechado precisa ser refeita em volta de cada mudança.
- Claire e Yuna medem no mesmo computador. Combine a hora: duas medições juntas estragam as duas.
- Os números da Claire vêm de um computador só e de um mundo de teste. Não servem para prometer desempenho.
- Só as fontes do estudo de profundidade foram abertas de novo. As dos outros pareceres ainda não.

## Depende do Arthur

- Aprovar a procedência, depois da revisão da Yuna.
- Dizer se o movimento do corpo precisa ficar pronto na v0.2.0. Ele decide depois de avaliar o movimento consolidado.
- Escolher quais das [quatro ideias do BSL](docs/pesquisa/iluminacao-bsl.md#o-que-vale-trazer) que restam entram, e quando.

## Onde está cada coisa

- As etapas até o jogo completo: [plano](docs/plano.md).
- O que foi aprovado: as [decisões](docs/decisoes), da 0001 à 0008.
- Os textos completos e os autores: [pesquisa](docs/pesquisa/README.md).
- O básico das animações e o que fica para depois: [animações](docs/animacoes.md).
- O alvo da câmera: [como o Minecraft faz](docs/pesquisa/camera-e-movimento.md).
- O resumo de tudo: [comparação](docs/pesquisa/comparacao.md) e [o que decidir](docs/pesquisa/decidir.md).

Atualizado por Claire em 30/12/2026 às 20:33.
