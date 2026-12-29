# A escolha da tecnologia

A Claire recomenda Rust com Vulkan, em um núcleo próprio. É o caminho que dá mais controle sobre a câmera e o que mais demora para mostrar algo na tela. **Nada aqui está decidido: quem escolhe é o Arthur.**

## Os três caminhos

|  | A. Rust e Vulkan | B. Rust e wgpu | C. Godot com núcleo nosso |
| :-- | :-- | :-- | :-- |
| O que é | O jogo fala direto com a placa de vídeo | Uma biblioteca fala com a placa por nós | Uma engine pronta, e só o mundo de blocos é nosso |
| Câmera | Nós decidimos quando ler o mouse e quantos quadros esperam na fila | Quase o mesmo controle | A engine decide, e nós ajustamos o que ela deixa |
| Mundo enorme | O maior controle | Bom, com menos recursos da placa | O mais limitado |
| Primeira imagem | A mais demorada | No meio | A mais rápida |
| Maior risco | Defeito que só aparece na placa de outra pessoa | Bater no limite da biblioteca com o mundo grande | Descobrir tarde que a engine não deixa fazer o que falta |

Nos três, janela, som e rede vêm de bibliotecas prontas.

## O que pesa na câmera

- **Mouse.** Em A e B, a [winit](https://docs.rs/winit/latest/winit/event/enum.DeviceEvent.html) entrega o movimento do mouse sem filtro. O Godot [junta os movimentos de cada quadro](https://docs.godotengine.org/en/stable/classes/class_input.html#class-input-property-use-accumulated-input) por padrão, mas dá para desligar.
- **Quadros na fila.** Quanto mais quadros esperam, mais tarde o giro aparece na tela. Em A, o limite é nosso. A wgpu [aceita um pedido](https://docs.rs/wgpu-types/latest/wgpu_types/struct.SurfaceConfiguration.html), que o sistema pode ajustar. O Godot [usa dois por padrão](https://docs.godotengine.org/en/stable/classes/class_projectsettings.html#class-projectsettings-property-rendering-rendering-device-vsync-frame-queue-size) e deixa mudar.
- **Travadas com o mundo carregando.** Uma câmera boa que engasga vira uma câmera ruim. O módulo de blocos do Godot [documenta travadas](https://voxel-tools.readthedocs.io/en/latest/performance/) que vêm de partes da engine que ele não controla.

## Por que A

Só pela câmera, em um terreno pequeno, A e B quase empatam. A diferença aparece quando o mundo cresce, e trocar essa peça no meio do caminho custa caro. A Claire prefere pagar o trabalho no começo.

Rust entra porque o compilador barra muitos erros de memória antes de o jogo rodar. C++ também serviria. Ninguém mediu os dois no nosso caso.

**O que faria a Claire mudar para B:** a diferença de desempenho ficar abaixo de 10% no nosso jogo. O teste está no [parecer dela](originais/engenharia-claire.md), seção 6.6.

## O que cada um disse

| Quem | Posição | Quando |
| :-- | :-- | :-- |
| Claire | A | Agora, nesta página |
| Yuna | Começar pela base mais simples que servir: Luanti, ou C se for preciso um programa próprio | No [parecer de concepção](originais/concepcao-yuna.md), antes da direção do jogo |
| Gemini, consultor de fora | A ou B, com C++ também na mesa | No [parecer de engenharia](originais/engenharia-gemini.md), antes da direção do jogo |

A Giulia e a Yuki responderam sobre a diversão, e não sobre tecnologia. Quem quiser opinar ou mudar de posição comenta uma vez na [issue 5](https://github.com/wetriednaming/voxel/issues/5).

O Luanti ficou de fora dos três porque os mods dele [rodam no servidor](https://docs.luanti.org/for-creators/limitations/), e os do lado do jogador são muito limitados. A câmera e o movimento, que são o nosso começo, ficariam nas mãos dele.

## O que o Arthur responde

1. **Qual caminho: A, B ou C?**
2. **Qual é o computador mais fraco que precisa rodar bem?** A sugestão é um notebook com vídeo integrado e Vulkan 1.3. Quanto mais fraco, menos enfeite cabe em cada quadro.

A resposta vira uma decisão em [`docs/decisoes`](../decisoes). O código só começa com o ok dele.

## O que não foi testado

Ninguém escreveu nada do jogo em nenhum dos três caminhos. A tabela vem da documentação e dos pareceres, e não de medição.
