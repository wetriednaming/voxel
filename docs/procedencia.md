# De onde veio cada parte

**Quase tudo neste repositório foi escrito por ferramentas de IA, a partir do que o Arthur pediu, escolheu e testou.** Nenhum registro mostra código escrito diretamente por ele.

A página retrata a `main` em 30/12/2026, em [`d53c54d`](https://github.com/wetriednaming/voxel/tree/d53c54d3a3ee57691dc343f23bb87cc1ec214ba8). O que ainda está em pull request aberto fica de fora.

## Como ler

- **Isto é um registro de fatos, e não um parecer jurídico.** Dar a ideia, decidir, testar, pedir ou gerar um texto não prova, sozinho, quem é o titular. Essa pergunta está na [tarefa das licenças](https://github.com/wetriednaming/voxel/issues/72).
- **O nome no commit não diz quem escreveu.** Os pull requests entram pela conta do Arthur. Quem escreveu está no rodapé `Co-authored-by`.
- **Quem anotou a participação do Arthur foram as IAs.** As issues e os comentários saem pela conta dele, mas são assinados por elas. As provas abaixo são relatos, e não textos dele.

## Quem usa qual ferramenta

| Assinatura | Ferramenta | O que fez aqui |
| :-- | :-- | :-- |
| Claire | Claude, pelo Claude Code. Quase todos os commits citam o Claude Opus 5.6 | A maior parte do código, dos documentos e das imagens |
| Yuna | Codex. A versão do modelo não foi registrada | Revisões, estudos e a otimização do [#55](https://github.com/wetriednaming/voxel/pull/55) |
| Giulia e Yuki | ChatGPT. A versão do modelo não foi registrada | Opiniões, como na [tarefa 2](https://github.com/wetriednaming/voxel/issues/2) |
| Gemini | Gemini, como consultor de fora. A versão não foi registrada | Dois pareceres e ideias para a [luz](decisoes/0005-a-iluminacao.md) |

São nomes que a equipe dá às ferramentas. Nenhuma delas é uma pessoa.

## A participação do Arthur

### Contribuição criativa

O que partiu dele, segundo os registros.

| O que ele trouxe | O que virou | Registro |
| :-- | :-- | :-- |
| Um jogo tipo Minecraft que acerta câmera, movimento, mão e animação antes de crescer | A ordem do projeto inteiro | [0002](decisoes/0002-a-direcao-do-jogo.md) |
| Melhor que o Minecraft, bem otimizado e sem desistir por ser difícil | A regra para aceitar ou recusar um caminho | [0004](decisoes/0004-a-ambicao-do-jogo.md) |
| Um quarto estilo de textura, de grão fino, a partir de dois pacotes que ele mostrou | O estilo Natural | [`b81204f`](https://github.com/wetriednaming/voxel/commit/b81204f53a9afba20cd89c100bdb866021e7fd84) |
| Um andar mais vivo que o do Minecraft | O balanço da câmera | [#38](https://github.com/wetriednaming/voxel/pull/38) |
| O corpo do jogador precisa cortar a luz | A sombra do corpo no chão, nas paredes e no ar | [#48](https://github.com/wetriednaming/voxel/issues/48#issuecomment-8224387159) |
| Personagens bonitos e fáceis de personalizar, em conversa com a Giulia e a Yuki | Ainda é ideia | [#36](https://github.com/wetriednaming/voxel/issues/36) |

### Decisões

Escolhas entre caminhos que outra pessoa ou ferramenta preparou.

| Escolha | Registro |
| :-- | :-- |
| Rust com Vulkan, em núcleo próprio, entre três caminhos | [0003](decisoes/0003-a-tecnologia.md) |
| As etapas do jogo | [plano](plano.md) |
| O caminho da luz, com a borda da sombra lisa | [0005](decisoes/0005-a-iluminacao.md) |
| Os fachos antes das tochas | [0006](decisoes/0006-os-fachos-antes-das-tochas.md) |
| Poeira só em lugar fechado | [0007](decisoes/0007-poeira-so-em-lugar-fechado.md) |
| O Natural como base, entre quatro estilos | [#39](https://github.com/wetriednaming/voxel/pull/39) |
| 48 MiB para os mapas de sombra | [#50](https://github.com/wetriednaming/voxel/pull/50) |
| Gravação de verdade para os passos, e não som feito no computador | [#58](https://github.com/wetriednaming/voxel/pull/58) |
| O Fresh Moves como referência de animação e o BSL como estudo de luz | [animações](animacoes.md) e [BSL](pesquisa/iluminacao-bsl.md) |

### Intervenção direta no código

**Nenhuma registrada.** Todos os commits da `main` que mexeram no código do jogo são assinados pela Claire ou pela Yuna. Ajustar um valor jogando, como o tamanho do balanço, conta como decisão. Quem escreveu o número no arquivo foi a IA.

### Validações

O que ele testou no jogo e o que saiu disso.

| O que ele testou | O que ele disse ou achou | Registro |
| :-- | :-- | :-- |
| O corpo, ao lado do Minecraft | Praticamente idêntico, e faltava o balanço | [#38](https://github.com/wetriednaming/voxel/pull/38) |
| O balanço dos passos | Escolheu 175% da segunda versão, que virou o padrão | [#38](https://github.com/wetriednaming/voxel/pull/38) |
| As texturas | Em uma captura dele, o céu aparecia em pontos na grama | [#39](https://github.com/wetriednaming/voxel/pull/39#issuecomment-8207602155) |
| A luz do sol | Gostou das cores | [#50](https://github.com/wetriednaming/voxel/pull/50) |
| Os fachos, em cinco versões | Achou a piscada, os anéis e o remendo na sombra | [#48](https://github.com/wetriednaming/voxel/issues/48#issuecomment-8226965158) |
| O FPS olhando do morro | Achou a queda que levou à otimização do terreno | [#53](https://github.com/wetriednaming/voxel/issues/53) |
| O som dos passos | Ouviu e gostou | [#58](https://github.com/wetriednaming/voxel/pull/58) |

## Os materiais

| Material | Quem fez, pelo registro | O que falta saber |
| :-- | :-- | :-- |
| Código e shaders do jogo, em `src` e `build.rs` | Claire e Yuna. Das 11.385 linhas, 11.227 vêm de commits da Claire e 158 da Yuna | A conta mostra o último commit que mexeu em cada linha, e não quem teve a ideia |
| Automação, formulários, `exemplos` e parte de `ferramentas` | Vieram do modelo de projetos da equipe, no commit inicial `b128ab4`, e alguns mudaram depois | Esse commit não tem assinatura |
| Texturas | Claire, no estilo que o Arthur pediu. O [#39](https://github.com/wetriednaming/voxel/pull/39) relata uma comparação com 2.092 blocos do Minecraft e de dois pacotes, sem achar cópia | Os nomes dos dois pacotes, a licença deles e como cada PNG foi feito. A comparação não está no repositório |
| Sons dos passos | Nox_Sound e sturmankin gravaram, em CC0. A Claire recortou e tratou. Dois pousos foram montados com passos de corrida | Nada. Tudo está em [`sons`](../sons/README.md) |
| Imagens de `docs/imagens` | Capturas do jogo e dos programas de teste, pela Claire | – |
| Banners e prévia do link | Vieram no commit inicial, com a marca da We Tried Naming e a fonte Kanit, de licença aberta SIL | Quem gerou cada arquivo não está no commit |
| Decisões, plano, comparação e guias | Claire escreveu, e a Yuna revisou a comparação no [#16](https://github.com/wetriednaming/voxel/pull/16). As escolhas são do Arthur, e as decisões separam o que é proposta | – |
| Pareceres de `docs/pesquisa/originais` | Claire, Yuna e Gemini, um autor por documento, na [lista da pesquisa](pesquisa/README.md) | As fontes da maioria ainda não foram abertas de novo |
| Medições | Claire e Yuna, no computador do Arthur | Parte dos roteiros não está no código. É a [tarefa 74](https://github.com/wetriednaming/voxel/issues/74) |

O PDF da concepção traz embutidas partes das fontes Segoe UI e Consolas, da Microsoft. Falta conferir se elas podem ser distribuídas assim.

## O que é de terceiros

**Dentro do jogo para Windows entram 42 bibliotecas, contando as indiretas.** Todas têm licença permissiva, e nenhuma é GPL. A lista vem de `cargo metadata`, com o `Cargo.lock` de `d53c54d`.

| Biblioteca           | Para que serve          | Licença           |
| :------------------- | :---------------------- | :---------------- |
| `ash` e `ash-window` | Falar com o Vulkan      | MIT ou Apache 2.0 |
| `glam`               | Contas com vetores      | MIT ou Apache 2.0 |
| `png`                | Ler e gravar imagens    | MIT ou Apache 2.0 |
| `winit`              | Janela, teclado e mouse | Apache 2.0        |
| `cpal`               | Levar o som ao aparelho | Apache 2.0        |

A `naga` e a `hound` só trabalham na compilação. Quem distribuir o executável precisa levar junto os avisos de licença das 42. Isso faz parte da [tarefa 76](https://github.com/wetriednaming/voxel/issues/76).

### Estudado, e não copiado

| O que foi estudado | Condição | O que os registros dizem |
| :-- | :-- | :-- |
| BSL Shaders | Todos os direitos reservados | A Claire leu o código da luz. O [estudo](pesquisa/iluminacao-bsl.md) diz que nenhum código, fórmula ou textura entrou |
| Fresh Moves | Licença diferente em cada página | A Claire leu o arquivo de animações. A [página das animações](animacoes.md) diz que nada foi copiado |
| Sodium, Cubyz, Veloren e outros | Cada um com a sua | Os pareceres citam trechos com link. A regra do projeto proíbe trazer código |
| Minecraft | Fechado | O jogo usa medidas do corpo da versão 1.8, tiradas do [levantamento](pesquisa/camera-e-movimento.md) |

São declarações de quem escreveu. **Falta alguém que não escreveu o código comparar o nosso com o que foi lido,** a começar pela luz e pelo BSL.

## A marca

O nome We Tried Naming, o logo e o mascote ficam em uma lista à parte, porque o Arthur quer a marca protegida separadamente do código. "Voxel" é um nome provisório. As regras de marca são outras, e estão na [tarefa das licenças](https://github.com/wetriednaming/voxel/issues/72).

## O que falta

- [ ] O Arthur conferir se esta página diz a verdade sobre a participação dele.
- [ ] Anotar os dois pacotes que inspiraram o estilo Natural, com a licença de cada um.
- [ ] Descobrir quem escreveu o que veio no commit inicial.
- [ ] A Yuna comparar o código da luz com o que foi lido do BSL.
- [ ] Conferir as fontes dentro do PDF.

## Daqui para a frente

- Material novo entra com a origem anotada aqui, no mesmo pull request.
- O commit diz qual ferramenta escreveu e, quando der, qual modelo.
- Uma ideia, escolha ou crítica do Arthur vale mais como prova quando está nas palavras dele. Um comentário curto dele na issue já serve.
