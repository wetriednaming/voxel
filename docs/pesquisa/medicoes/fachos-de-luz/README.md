# Os fachos de luz, medidos no jogo

Quanto os [fachos de luz](https://github.com/wetriednaming/voxel/issues/48) pesam e se eles tremem, na branch de teste. "Sem os fachos" é a [luz do sol](../luz-do-sol/README.md) como ela já era.

![O bosque às nove, o entardecer entre as árvores, o jogador na porta da gruta e o sol pelo buraco do teto. À esquerda, sem os fachos. À direita, com eles](../../../imagens/fachos-de-luz.webp)

## O que o Arthur viu e o que mudou

Ele testou quatro versões em 30/12/2026:

| O que ele disse | O que mudou |
| :-- | :-- |
| **Primeira:** gostou dentro da gruta. No resto, tudo ensaiado e parado | O ar brilha onde a luz passa no meio da sombra, em qualquer ponto do mundo, e o vento move a poeira |
| O corpo não interage com a luz | O jogador faz sombra no chão, nas paredes e no ar. Quem para na porta da gruta corta o facho |
| **Segunda:** forte demais | A névoa caiu para 40% do que era, e a poeira, para 78% |
| **Terceira:** a luz pisca no ar, e a sombra das árvores fica errada | As frestas nas folhas saíram, como conta a próxima parte |

Os números e as imagens daqui são da quarta versão. Ele testou no mesmo dia e gostou.

## O erro das frestas

Na segunda versão, a Claire abriu frestas nas folhas só no mapa de sombra, para toda árvore fazer fachos. O vento abria e fechava essas frestas seis vezes por segundo. Isso causou os dois defeitos que o Arthur viu:

- **A sombra ficou errada.** A copa é um bloco inteiro, mas a sombra dela no chão e no tronco saía cheia de buracos.
- **O ar piscava.** Com a câmera parada, 11% da tela mudava 6 níveis ou mais em um quarto de segundo, no bosque às nove. Sem as frestas, e com o vento ainda soprando, 0%.

Agora a sombra é a mesma com e sem os fachos, e a tecla 7 só mexe no ar. O vento continua movendo a poeira: em 4 segundos, a luz do bosque muda até 11 níveis em 255, mas nunca mais de 3 em um quarto de segundo.

**Com o sol andando, dois outros tremores saíram:**

- A poeira olhava oito lugares em volta de cada ponto. A beira de uma sombra passava por eles aos saltos, e agora são dezesseis.
- O mapa de sombra rodava depressa perto do meio-dia, e o facho da gruta tremia. Agora ele se apoia na linha em torno da qual o sol gira, que nunca se mexe. Isso também deixou mais firme a sombra do sol.

## Como funciona

- **O ar brilha onde o sol passa e some na sombra.** A conta usa os mapas da sombra do chão, então o facho sempre combina com ela.
- **A conta é feita em volta do sol, e não da câmera.** Girar a cabeça não muda nada nela. Cada quadro é calculado do zero, sem misturar com os anteriores, e por isso nada deixa rastro.
- **A névoa brilha para quem olha na direção do sol.** É mais forte no amanhecer e quase some às nove.
- **A poeira aparece contra a sombra.** Para cada ponto do ar, a placa olha dezesseis lugares perto e quatro longe. Quanto mais deles estão na sombra, mais a poeira acesa aparece. No campo aberto, ela quase some.
- **O corpo é feito de seis caixas:** cabeça, tronco, braços e pernas, que balançam com o passo. Só a sombra delas aparece. Olhar para baixo ainda não mostra os pés.
- **A lua também faz facho,** bem mais fraco.
- **A tecla 7 liga e desliga** os fachos, sem mudar a sombra. Eles só aparecem com a sombra do sol e as cores do dia ligadas.

## Peso

Tempo da placa de vídeo por quadro, em milissegundos, com o jogador e o sol andando. São médias das medianas de quatro lugares com o sol fora da vista e de dois com ele à frente. Em um dos dois, a rocha da gruta esconde o sol.

| O sol | O que se mede | Terreno de teste, 1080p | Terreno cheio, 1080p | Terreno de teste, 4K | Terreno cheio, 4K |
| :-- | :-- | --: | --: | --: | --: |
| Fora da vista | Sem os fachos | 0,179 | 0,237 | 0,804 | 0,786 |
| Fora da vista | Com os fachos | 0,315 | 0,379 | 1,061 | 1,044 |
| À frente | Sem os fachos | 0,091 | 0,145 | 0,295 | 0,345 |
| À frente | Com os fachos | 0,431 | 0,496 | 0,693 | 0,758 |

- **Os fachos custam 0,14 ms em 1080p, e 0,34 ms com o sol à frente.** São de 0,01 a 0,02 ms a mais que na versão das frestas, pelos lugares a mais em volta de cada ponto. Em 4K, os números variam mais de 0,1 ms de uma rodada para outra.
- **No quadro que refaz os seis mapas de sombra,** o total vai de 0,54 ms, no terreno de teste em 1080p, a 1,48 ms, no cheio em 4K. Com o sol parado, nenhum mapa é refeito por causa do vento.
- **A memória cresce 8 MiB,** como antes.

## Tremor

São 40 fotos seguidas, em seis lugares e duas horas do dia. O vento sopra por 2,7 segundos, e o sol anda por dois terços de segundo. Em cada milhão de pixels, no pior caso:

| O que se move | O que se conta | Sem os fachos | Com as frestas | Agora |
| :-- | :-- | --: | --: | --: |
| O vento | Clareiam e escurecem de novo | 0 | 70.285 | 0 |
| O sol | Clareiam e escurecem de novo | 322 | 11.523 | 310 |
| A câmera anda | Mudam em uma foto e voltam na seguinte | 6.545 | 6.400 | 6.415 |
| A câmera gira | Mudam em uma foto e voltam na seguinte | 52.395 | 45.995 | 47.306 |

- **O relatório anterior dizia que os fachos não tremiam com a câmera parada.** Era verdade só para o tremor de uma foto para a outra. A piscada mais lenta, que o Arthur viu, aparecia na contagem, e a Claire não deu o peso certo a ela.
- **A bancada também errava o relógio do vento,** como a [Yuna mostrou](https://github.com/wetriednaming/voxel/pull/52#issuecomment-8225450715). Cada foto começava um dia novo, e as folhas voltavam atrás no meio da sequência. Agora um relógio só vale para a sequência toda. A coluna "Com as frestas" foi medida de novo assim.
- **Com a câmera em movimento, a textura dos blocos já pisca sem eles.** Com os fachos, 23 das 24 comparações têm menos pixels piscando ou o mesmo tanto, e uma tem 0,1% a mais: a gruta, às nove.
- **Os números menores não provam que a imagem melhorou.** A névoa diminui o contraste, e a contagem só vê mudanças de 8 níveis ou mais.
- **Nada salta nas viradas.** Às seis, ao meio-dia, às dezoito e à meia-noite, a maior mudança é de 2 níveis em 255.
- **O que está fora da tela é pulado,** com metade do tempo na média. Em 54 vistas, a imagem sai idêntica à da conta completa.

## Com a janela aberta

Os números do F3, com o mesmo roteiro que correu e pulou sozinho na [medição da luz do sol](../luz-do-sol/README.md#com-a-janela-aberta). A janela estava maximizada em uma tela de 1080p. Cada linha é uma rodada de 10 segundos, na ordem em que rodaram:

| O que se mede | Média | 1% low | 0,1% low |
| :------------ | ----: | -----: | -------: |
| Sem os fachos | 4.884 |  1.836 |    1.471 |
| Com os fachos | 2.738 |  1.148 |      824 |
| Sem os fachos | 4.677 |  1.538 |      893 |
| Com os fachos | 2.677 |  1.227 |      988 |

**A média cai 43%, porque o quadro ainda é muito leve.** Cada um demora 0,16 ms a mais. Em um jogo a 240 FPS, isso seria 4% do tempo do quadro.

## Defeitos achados

- **Um buraco preto no ar em frente ao sol.** A sombra da árvore ficava sem névoa nenhuma, com bordas retas, e a árvore em volta perdia a textura. A névoa na sombra agora recebe luz da névoa ao lado, e a poeira brilha menos de frente para o sol.
- **O brilho mudava ao entrar na gruta,** porque a força da poeira dependia de onde a câmera estava. Agora ela depende de cada ponto do ar.
- **Riscos claros entre a cabeça, o tronco e as pernas** na sombra do corpo. Apareceram e sumiram nesta versão.
- **Ainda existe:** ao meio-dia exato, uma linha clara de uns 3 centímetros na quina de algumas paredes. Ela vem da borda macia da sombra do sol, e não dos fachos.

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 30/12/2026, com outros programas abertos.
- `cargo run --release -- medir PASTA` cronometra na própria placa. Cada linha de [quadros.csv](dados/quadros.csv) tem 750 quadros.
- `cargo run --release -- olhar PASTA` tira as fotos e conta o tremor, em [tremor.csv](dados/tremor.csv), e as viradas, em [viradas.csv](dados/viradas.csv).
- A piscada em um quarto de segundo foi contada em uma cópia de teste, com 4 segundos gravados a 30 fotos por segundo em quatro lugares. Esse roteiro não está no código.
- A câmera anda para a frente, em um caminho sem blocos. O corpo do jogador está em todas as medidas, com e sem os fachos.
- Os dois comandos passam sem avisos com a validação do Vulkan ligada.

## O que ainda não dá para ver

- **A gruta não é escura.** A luz das cavernas vem com as [tochas](https://github.com/wetriednaming/voxel/issues/47), e a força do facho vai precisar de outro acerto.
- **Fechar o buraco e ver o facho sumir** depende de quebrar e colocar blocos.

**Não foi medido:** outra placa de vídeo, nem uma pessoa jogando com teclado e mouse.
