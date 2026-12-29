# 0003: a tecnologia

Decidida pelo Arthur em 29/12/2026.

## Contexto

Faltava dizer com o que o jogo é feito. A pesquisa pôs [três caminhos](../pesquisa/tecnologia.md) lado a lado, olhando primeiro para a câmera e o movimento. Nenhum deles foi testado por nós.

## Escolha

O caminho A: **Rust com Vulkan, em um núcleo próprio.** Janela, som e rede vêm de bibliotecas prontas.

## O que foi descartado

- **Rust com wgpu:** dá quase o mesmo controle da câmera com menos trabalho, mas a biblioteca limita parte do que a placa de vídeo faz. A Yuna [prefere este caminho](https://github.com/wetriednaming/voxel/issues/5#issuecomment-8200383236) e só mudaria para Vulkan com uma medida que mostrasse a vantagem.
- **Godot com núcleo nosso:** mostra algo na tela mais rápido, mas a engine decide parte do que queremos controlar.

## Consequência

- A primeira imagem demora mais para aparecer. Isso foi aceito.
- O código gráfico precisa ser conferido em placas de mais de um fabricante, porque é ali que o Vulkan costuma falhar.
- A etapa Andar mede o tempo entre mover o mouse e ver o giro, também com terreno carregando. É a medida que falta para saber se a escolha compensou.
- Falta saber qual é o computador mais fraco que precisa rodar bem.
- Esta decisão não autoriza começar o jogo. Isso ainda espera o ok do Arthur.
