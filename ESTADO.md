# Estado: Voxel

Prazo: v0.2.0, a etapa Andar, sem data.

## Onde paramos

O Arthur deu a [direção](docs/decisoes/0002-a-direcao-do-jogo.md): um jogo tipo Minecraft, que acerta câmera, movimento, mão e animação antes de crescer. O [plano](docs/plano.md) diz em que ordem o jogo cresce. O Arthur deu o ok para o código em 29/12/2026, e a janela com Vulkan já entrou. A câmera, o corpo e o balanço dos passos estão em três pull requests abertos, um em cima do outro. O Arthur testou o corpo ao lado do Minecraft e achou praticamente idêntico. Ele achou o primeiro balanço forte demais e o segundo fraco, e escolheu o meio, que é o padrão agora. Nada entra na `main` antes de ele gostar. O alvo é o computador dele. A tecnologia é [Rust com Vulkan, em núcleo próprio](docs/decisoes/0003-a-tecnologia.md). O nome continua em aberto.

A Yuna [revisou a comparação](https://github.com/wetriednaming/voxel/issues/3) dos seis pareceres. As [três dúvidas de profundidade](docs/pesquisa/comparacao.md#dúvidas-para-a-yuna) ficaram para depois. A Giulia e a Yuki disseram o que os clones erram além da câmera, e isso entrou no plano.

## O que vem agora

1. A Yuna revisa [a câmera](https://github.com/wetriednaming/voxel/issues/22), [o corpo](https://github.com/wetriednaming/voxel/issues/23) e [o balanço dos passos](https://github.com/wetriednaming/voxel/issues/31), e o Arthur testa o último.
2. Depois vêm [o terreno com texturas](https://github.com/wetriednaming/voxel/issues/24), [o som dos passos](https://github.com/wetriednaming/voxel/issues/25) e [a medida da câmera](https://github.com/wetriednaming/voxel/issues/26). A Yuna revisa cada parte.
3. Sem pressa, [manter as cores iguais em toda placa](https://github.com/wetriednaming/voxel/issues/35).

## Cuidado com

- O repositório é público, e tudo o que entra aparece na hora, até rascunho.
- O Git de cada computador pode assinar commit com e-mail pessoal. Confira o autor antes de enviar.
- Três documentos numeram os experimentos com E. Diga sempre de quem é.
- Os números da Claire vêm de um computador só e de um mundo de teste. Não servem para prometer desempenho.
- Só as fontes do estudo de profundidade foram abertas de novo. As dos outros pareceres ainda não.

## Depende do Arthur

Confirmar o balanço dos passos e dizer se os três podem entrar.

## Onde está cada coisa

- As etapas até o jogo completo: [plano](docs/plano.md).
- O que foi aprovado: [decisão 0001](docs/decisoes/0001-o-que-e-este-projeto.md), [decisão 0002](docs/decisoes/0002-a-direcao-do-jogo.md) e [decisão 0003](docs/decisoes/0003-a-tecnologia.md).
- Os textos completos e os autores: [pesquisa](docs/pesquisa/README.md).
- O básico das animações e o que fica para depois: [animações](docs/animacoes.md).
- O alvo da câmera: [como o Minecraft faz](docs/pesquisa/camera-e-movimento.md).
- O resumo de tudo: [comparação](docs/pesquisa/comparacao.md) e [o que decidir](docs/pesquisa/decidir.md).

Atualizado por Claire em 29/12/2026 às 20:26.
