<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/banner-escuro.svg">
    <img alt="Voxel: sandbox voxel feito para rodar liso" src="docs/imagens/banner-claro.svg">
  </picture>
</p>

O Voxel é um jogo tipo Minecraft que a gente quer fazer, começando pelo que você sente primeiro: a câmera e o movimento. Mundos enormes, sobrevivência, multiplayer e mods vêm depois. Por enquanto, ele tem 42 experimentos propostos, oito blocos e um nome provisório.

![Colina verde de blocos, com árvores e céu azul, desenhada por um programa de teste](docs/imagens/medicao-chao-com-sombra.webp)

_Isto não é o jogo. É o mundo de teste das [medições](docs/pesquisa/medicoes/README.md), que só serviu para comparar ideias._

## O que tem aqui

| Pergunta | Resposta |
| :-- | :-- |
| O que já foi decidido? | [O que é este projeto](docs/decisoes/0001-o-que-e-este-projeto.md), [a direção do jogo](docs/decisoes/0002-a-direcao-do-jogo.md), [a tecnologia](docs/decisoes/0003-a-tecnologia.md) e [a ambição do jogo](docs/decisoes/0004-a-ambicao-do-jogo.md) |
| O que cada parecer defende? | [Comparação dos pareceres](docs/pesquisa/comparacao.md) |
| Quando começa o jogo, e por onde? | [O plano](docs/plano.md) |
| O que falta decidir? | [As perguntas em aberto](docs/pesquisa/decidir.md) |
| Onde estão os textos completos? | [Pesquisa](docs/pesquisa/README.md), com os originais e os autores |
| Quem fez cada parte, e com qual ferramenta? | [De onde veio cada parte](docs/procedencia.md) |

## Situação

O código começou em 29/12/2026, pela etapa de andar. Por enquanto, dá para olhar em volta, andar, correr, pular e agachar em um terreno de teste. Não há jogo para baixar nem data de lançamento. O ponto onde paramos está no [`ESTADO.md`](ESTADO.md).

![Terreno de blocos com grama, uma rocha cinza, uma escada de pedra, um bosque e um morro ao fundo](docs/imagens/terreno-de-teste.webp)

Para rodar, instale o [Rust](https://rustup.rs) e use `cargo run`. O jogo abre com o mouse preso. No Linux, instale antes o `libasound2-dev`, que o som usa.

| Tecla | O que faz |
| :-- | :-- |
| W, A, S e D | Andam |
| Espaço | Pula |
| Ctrl, ou dois toques no W | Corre |
| Shift | Agacha, e não deixa cair da borda |
| Esc | Solta o mouse. Um clique na janela prende de novo |
| ← e → | Mudam a sensibilidade, na mesma escala do Minecraft |
| ↓ e ↑ | Mudam o campo de visão |
| 4, 5, 6 e 7 | Ligam e desligam a sombra das quinas, a sombra do sol, as cores do dia e os fachos de luz. Os fachos só aparecem com a sombra do sol e as cores ligadas |
| 8 | Vai para o próximo momento do dia: manhã, meio-dia, entardecer, noite e amanhecer |
| 9 | Faz o sol andar ou parar. Um dia inteiro passa em quatro minutos |
| F | Passa a câmera para trás do jogador, para a frente dele e de volta aos olhos |
| F3 | Mostra e esconde o FPS: o atual, a média, o 1% low e o 0,1% low dos últimos 10 segundos |
| 0 | Muda o volume do som, de 0% a 100% |
| 1, 2 e 3 | Mudam o balanço, o pouso e a visão na corrida, de 0% a 200% |

## Licença

Este repositório não tem licença de uso. Dá para ler, mas não para reutilizar. A exceção são os [sons dos passos](sons/README.md), que vêm de gravações CC0 de outras pessoas.
