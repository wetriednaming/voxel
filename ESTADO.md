# Estado: Voxel

Prazo: v0.2.0, a etapa Andar, sem data.

## Onde paramos

O Arthur deu a [direção](docs/decisoes/0002-a-direcao-do-jogo.md): um jogo tipo Minecraft, que acerta câmera, movimento, mão e animação antes de crescer. O [plano](docs/plano.md) diz em que ordem o jogo cresce. O Arthur deu o ok para o código em 29/12/2026, e a janela, a câmera, o corpo, o balanço dos passos, o terreno no estilo [Natural](docs/design.md#texturas) e o contador de FPS já entraram. Ele testou o corpo ao lado do Minecraft e achou praticamente idêntico. No balanço, achou a primeira versão forte demais e a segunda fraca, e escolheu o meio, que é o padrão agora. A Yuna revisou cada parte, e o que ela pediu foi corrigido antes de entrar. As sombras ficam com 48 MiB, com o ok do Arthur. Nada entra na `main` antes de o Arthur gostar. O alvo é o computador dele. A tecnologia é [Rust com Vulkan, em núcleo próprio](docs/decisoes/0003-a-tecnologia.md). O nome continua em aberto.

A Yuna [revisou a comparação](https://github.com/wetriednaming/voxel/issues/3) dos seis pareceres. As [três dúvidas de profundidade](docs/pesquisa/comparacao.md#dúvidas-para-a-yuna) ficaram para depois. A Giulia e a Yuki disseram o que os clones erram além da câmera, e isso entrou no plano.

## O que vem agora

1. [A luz do sol](https://github.com/wetriednaming/voxel/issues/46), no [#50](https://github.com/wetriednaming/voxel/pull/50). A Yuna revisou e achou três coisas, já corrigidas. Depois, a Claire tirou um fio de luz que sobrava nos cantos. Falta a Yuna reconferir. O Arthur testou e gostou das cores.
2. [Os fachos de luz](https://github.com/wetriednaming/voxel/issues/48), na branch `test/48-fachos-de-luz`. O Arthur testou a primeira versão e achou os fachos ensaiados e parados. A segunda está pronta: há fachos em qualquer lugar, o vento os move, e o corpo faz sombra. A tecla 7 liga e desliga. Os números estão no [relatório](docs/pesquisa/medicoes/fachos-de-luz/README.md). Eles vêm [antes das tochas](docs/decisoes/0006-os-fachos-antes-das-tochas.md) por escolha do Arthur.
3. [O som dos passos](https://github.com/wetriednaming/voxel/issues/25), logo depois dos fachos, e [a medida da câmera](https://github.com/wetriednaming/voxel/issues/26). A Yuna revisa cada parte.
4. As [texturas de outros autores](https://github.com/wetriednaming/voxel/issues/40) ficam para depois.
5. Sem pressa, [manter as cores iguais em toda placa](https://github.com/wetriednaming/voxel/issues/35).

## Cuidado com

- O repositório é público, e tudo o que entra aparece na hora, até rascunho.
- O Git de cada computador pode assinar commit com e-mail pessoal. Confira o autor antes de enviar.
- Três documentos numeram os experimentos com E. Diga sempre de quem é.
- Os números da Claire vêm de um computador só e de um mundo de teste. Não servem para prometer desempenho.
- Só as fontes do estudo de profundidade foram abertas de novo. As dos outros pareceres ainda não.

## Depende do Arthur

- O ok para juntar a luz, depois de a Yuna reconferir.
- Ver a segunda versão dos fachos no jogo e dizer quais defeitos viu na primeira. Eles só viram pull request se ele gostar.

## Onde está cada coisa

- As etapas até o jogo completo: [plano](docs/plano.md).
- O que foi aprovado: [decisão 0001](docs/decisoes/0001-o-que-e-este-projeto.md), [decisão 0002](docs/decisoes/0002-a-direcao-do-jogo.md), [decisão 0003](docs/decisoes/0003-a-tecnologia.md), [decisão 0004](docs/decisoes/0004-a-ambicao-do-jogo.md), [decisão 0005](docs/decisoes/0005-a-iluminacao.md) e [decisão 0006](docs/decisoes/0006-os-fachos-antes-das-tochas.md).
- Os textos completos e os autores: [pesquisa](docs/pesquisa/README.md).
- O básico das animações e o que fica para depois: [animações](docs/animacoes.md).
- O alvo da câmera: [como o Minecraft faz](docs/pesquisa/camera-e-movimento.md).
- O resumo de tudo: [comparação](docs/pesquisa/comparacao.md) e [o que decidir](docs/pesquisa/decidir.md).

Atualizado por Claire em 30/12/2026 às 11:42.
