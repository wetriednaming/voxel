# Os fachos de luz, medidos no jogo

Quanto os [fachos de luz](https://github.com/wetriednaming/voxel/issues/48) pesam e se eles tremem, na branch de teste. "Sem os fachos" é a [luz do sol](../luz-do-sol/README.md) como ela já era.

![O bosque às nove, o entardecer entre as árvores, o jogador na porta da gruta e o sol pelo buraco do teto. À esquerda, sem os fachos. À direita, com eles](../../../imagens/fachos-de-luz.webp)

## O que mudou na segunda versão

O Arthur testou a primeira em 30/12/2026 e gostou dos fachos dentro da gruta. No resto, achou tudo ensaiado: eles só apareciam ali, ficavam parados e não reagiam ao jogador. Ele também viu defeitos na imagem.

| O que ele disse | O que mudou |
| :-- | :-- |
| Os fachos só existem em um lugar | A regra do lugar fechado saiu. O ar brilha onde a luz passa no meio da sombra, em qualquer ponto do mundo. As folhas ganharam frestas para o sol, então toda árvore faz fachos |
| Eles ficam parados | O vento leva a poeira e abre e fecha as frestas das folhas, mesmo com o sol parado |
| O corpo não interage com a luz | O jogador faz sombra no chão, nas paredes e no ar. Quem para na porta da gruta corta o facho |
| Há defeitos na imagem | Ele não disse quais. Os que a Claire achou estão [mais abaixo](#defeitos-achados) |

No mesmo dia, ele viu a segunda versão e achou os fachos fortes demais. A névoa caiu para 40% do que era, e a poeira, para 78%. A poeira também passou a pedir mais sombra em volta para aparecer. Os números e as imagens daqui são dessa versão mais fraca, que ele ainda não viu.

## Como funciona

- **O ar brilha onde o sol passa e some na sombra.** A conta usa os mapas da sombra do chão, então o facho sempre combina com ela.
- **A conta é feita em volta do sol, e não da câmera.** Girar a cabeça não muda nada nela. Cada quadro é calculado do zero, sem misturar com os anteriores, e por isso nada deixa rastro.
- **A névoa brilha para quem olha na direção do sol.** É mais forte no amanhecer e quase some às nove.
- **A poeira aparece contra a sombra.** Para cada ponto do ar, a placa olha oito lugares em volta. Quanto mais deles estão na sombra, mais a poeira acesa aparece. No campo aberto, ela quase some.
- **As frestas só existem na sombra.** A copa continua desenhada como um bloco inteiro.
- **O corpo é feito de seis caixas:** cabeça, tronco, braços e pernas, que balançam com o passo. Só a sombra delas aparece. Olhar para baixo ainda não mostra os pés.
- **A lua também faz facho,** bem mais fraco.
- **A tecla 7 liga e desliga** os fachos e as frestas. Eles só aparecem com a sombra do sol e as cores do dia ligadas.

## Peso

Tempo da placa de vídeo por quadro, em milissegundos, com o jogador e o sol andando. São médias das medianas de quatro lugares com o sol fora da vista e de dois com ele à frente. Em um dos dois, a rocha da gruta esconde o sol.

| O sol | O que se mede | Terreno de teste, 1080p | Terreno cheio, 1080p | Terreno de teste, 4K | Terreno cheio, 4K |
| :-- | :-- | --: | --: | --: | --: |
| Fora da vista | Sem os fachos | 0,179 | 0,246 | 0,654 | 0,747 |
| Fora da vista | Com os fachos | 0,303 | 0,378 | 0,898 | 1,022 |
| À frente | Sem os fachos | 0,091 | 0,157 | 0,286 | 0,326 |
| À frente | Com os fachos | 0,408 | 0,484 | 0,724 | 0,827 |

- **Os fachos custam 0,12 ms em 1080p, e 0,32 ms com o sol à frente.** A primeira versão custava 0,07 e 0,19 ms. O aumento vem de olhar em volta de cada ponto do ar e do vento. Enfraquecer os fachos não mudou o peso em 1080p. Em 4K, os números variam até 0,11 ms de uma rodada para outra.
- **No quadro que refaz os seis mapas de sombra,** o total vai de 0,61 ms, no terreno de teste em 1080p, a 1,71 ms, no cheio em 4K. Com o vento, metade deles é refeita seis vezes por segundo, mesmo com o sol parado.
- **A memória cresce 8 MiB,** como antes.

## Tremor

O vento sopra, o sol anda, a câmera anda ou a câmera gira, por 40 quadros, em seis lugares e duas horas do dia. Em cada milhão de pixels, no pior caso, quantos mudam em um quadro e voltam no seguinte:

| O que se move | Sem os fachos | Com os fachos |
| :------------ | ------------: | ------------: |
| O vento       |             0 |             0 |
| O sol         |           0,1 |           0,5 |
| A câmera anda |         6.522 |         6.400 |
| A câmera gira |        52.380 |        45.995 |

- **Com a câmera parada, os fachos não tremem.** Eles se movem devagar: clareiam e escurecem de novo em até 0,6% da tela, no bosque, em dois terços de segundo. É o vento nas folhas.
- **Com o sol andando depressa,** esse vaivém chega a 1,2% da tela.
- **Com a câmera em movimento, a textura dos blocos já pisca sem eles.** Com os fachos, 23 das 24 comparações têm menos pixels piscando ou o mesmo tanto, e uma tem 0,1% a mais: a gruta, às nove.
- **Os números menores não provam que a imagem melhorou.** A névoa diminui o contraste, e a contagem só vê mudanças de 8 níveis ou mais.
- **Nada salta nas viradas.** Às seis, ao meio-dia, às dezoito e à meia-noite, a maior mudança é de 6 níveis em 255.
- **O que está fora da tela é pulado,** com metade do tempo na média. Em 54 vistas, a imagem sai idêntica à da conta completa.

## Com a janela aberta

Os números do F3, com o mesmo roteiro que correu e pulou sozinho na [medição da luz do sol](../luz-do-sol/README.md#com-a-janela-aberta). A janela estava maximizada em uma tela de 1080p. Cada linha é uma rodada de 10 segundos, na ordem em que rodaram:

| O que se mede | Média | 1% low | 0,1% low |
| :------------ | ----: | -----: | -------: |
| Sem os fachos | 4.692 |  1.249 |      426 |
| Com os fachos | 2.756 |  1.277 |    1.180 |
| Sem os fachos | 4.920 |  1.881 |    1.631 |
| Com os fachos | 2.781 |  1.274 |    1.171 |

**A média cai 42%, porque o quadro ainda é muito leve.** Cada um demora 0,15 ms a mais. Em um jogo a 240 FPS, isso seria 4% do tempo do quadro.

## Defeitos achados

- **Um buraco preto no ar em frente ao sol.** A sombra da árvore ficava sem névoa nenhuma, com bordas retas, e a árvore em volta perdia a textura. A névoa na sombra agora recebe luz da névoa ao lado, e a poeira brilha menos de frente para o sol.
- **O brilho mudava ao entrar na gruta,** porque a força da poeira dependia de onde a câmera estava. Agora ela depende de cada ponto do ar.
- **Riscos claros entre a cabeça, o tronco e as pernas** na sombra do corpo. Apareceram e sumiram nesta versão.
- **Ainda existe:** ao meio-dia exato, uma linha clara de uns 3 centímetros na quina de algumas paredes. Ela vem da borda macia da sombra do sol, e não dos fachos.

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 30/12/2026, com outros programas abertos.
- `cargo run --release -- medir PASTA` cronometra na própria placa. Cada linha de [quadros.csv](dados/quadros.csv) tem 750 quadros.
- `cargo run --release -- olhar PASTA` tira as fotos e conta o tremor, em [tremor.csv](dados/tremor.csv), e as viradas, em [viradas.csv](dados/viradas.csv).
- A câmera anda para a frente, em um caminho sem blocos. O corpo do jogador está em todas as medidas, com e sem os fachos.
- Os dois comandos passam sem avisos com a validação do Vulkan ligada.

## O que ainda não dá para ver

- **A gruta não é escura.** A luz das cavernas vem com as [tochas](https://github.com/wetriednaming/voxel/issues/47), e a força do facho vai precisar de outro acerto.
- **Fechar o buraco e ver o facho sumir** depende de quebrar e colocar blocos.

**Não foi medido:** outra placa de vídeo, nem uma pessoa jogando com teclado e mouse.
