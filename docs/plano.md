# O plano

O código começa quando a equipe tiver opinado e o Arthur escolher a tecnologia, até 12/01/2027. O jogo nasce pequeno e bom de controlar, e só depois cresce.

O Arthur aprovou este plano em 29/12/2026. Só a tecnologia ainda é proposta.

## O que falta para começar

| Falta | Quem | Onde |
| :-- | :-- | :-- |
| Dizer o que os clones de Minecraft erram além da câmera | Giulia e Yuki | [Issue 2](https://github.com/wetriednaming/voxel/issues/2) |
| Escolher a tecnologia | Arthur | [Issue 5](https://github.com/wetriednaming/voxel/issues/5) |

A [direção](decisoes/0002-a-direcao-do-jogo.md) já está decidida, e o [alvo da câmera](https://github.com/wetriednaming/voxel/issues/4) já foi levantado. Nome, limite de altura e número de jogadores não seguram o começo.

## As etapas

Cada etapa é uma versão. A próxima só começa quando a anterior estiver boa, e nenhuma tem data.

| Versão | Etapa | O que dá para fazer | Fica pronta quando |
| :-- | :-- | :-- | :-- |
| v0.2.0 | Andar | Olhar, andar, correr, pular e agachar em um terreno pequeno | O Arthur disser que está melhor que o Minecraft |
| v0.3.0 | Mexer | Mão, animação, quebrar e colocar blocos | Construir for gostoso |
| v0.4.0 | Mundo | Terreno enorme, que carrega sem travar e salva sem perder nada | O Arthur viajar longe sem sentir travada |
| v0.5.0 | Sobreviver | Itens, criação, perigos e noite | Der vontade de voltar no dia seguinte |
| v0.6.0 | Juntos | Multiplayer e mods | O Arthur jogar com amigos |

- **A etapa Andar não é protótipo.** É o começo do jogo, e o código dela fica.
- **As texturas são nossas desde o começo,** com 16 × 16 pixels. Nada do Minecraft entra no repositório, nem de forma provisória.
- **O multiplayer aparece por último, mas o código nasce preparado para ele.** Quem decide o que acontece no mundo é o servidor, até quando se joga sozinho.

## A tecnologia proposta

A Claire propõe Rust e Vulkan, em um núcleo próprio, com bibliotecas prontas para janela, som e rede.

- **Núcleo próprio:** a câmera depende de controlar cada quadro, do mouse até a tela.
- **Rust:** o compilador barra muitos erros de memória antes de o jogo rodar.
- **Vulkan:** dá mais controle da placa de vídeo.
- **O custo:** demora mais até algo aparecer na tela.

O parecer de concepção da Yuna prefere partir da base mais simples que servir, como Luanti ou Godot. Os dois lados estão na [comparação](pesquisa/comparacao.md#em-cima-do-que-construir). Cada integrante opina uma vez, e o Arthur decide.

## Quem faz o quê

| Quem          | O quê                                               |
| :------------ | :-------------------------------------------------- |
| Arthur        | Decide e joga. Só ele diz se o controle está certo. |
| Claire        | Código e visual                                     |
| Yuna          | Revisa cada parte antes de entrar                   |
| Giulia e Yuki | Dizem o que falta para ser divertido                |
