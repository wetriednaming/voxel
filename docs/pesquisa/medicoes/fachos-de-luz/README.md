# Os fachos de luz, medidos no jogo

Quanto os [fachos de luz](https://github.com/wetriednaming/voxel/issues/48) pesam e se eles tremem, na branch de teste. "Sem os fachos" é a [luz do sol](../luz-do-sol/README.md) como ela já era.

![O amanhecer entre as árvores, o entardecer, o sol pelo buraco do teto da gruta e o sol pela porta. À esquerda, sem os fachos. À direita, com eles](../../../imagens/fachos-de-luz.webp)

## Como funciona

- **O ar brilha onde o sol passa e some na sombra.** A conta usa os mapas da sombra do chão, então o facho sempre combina com ela.
- **A conta é feita em volta do sol, e não da câmera.** Girar a cabeça não muda nada nela. Cada quadro é calculado do zero, sem misturar com os anteriores, e por isso nada deixa rastro.
- **A névoa brilha para quem olha na direção do sol.** É mais forte no amanhecer e quase some às nove.
- **A poeira só brilha em lugar fechado,** como uma gruta. O jogo olha para 64 lados e conta quantos param debaixo de um teto. Debaixo de uma ponte, de onde se vê o campo, a poeira não aparece.
- **A lua também faz facho,** bem mais fraco.
- **A tecla 7 liga e desliga.** Os fachos só aparecem com a sombra do sol e as cores do dia ligadas.

## Peso

Tempo da placa de vídeo por quadro, em milissegundos, com o jogador e o sol andando. São médias das medianas de quatro lugares com o sol fora da vista e de dois com ele à frente. Em um dos dois, a rocha da gruta esconde o sol.

| O sol | O que se mede | Terreno de teste, 1080p | Terreno cheio, 1080p | Terreno de teste, 4K | Terreno cheio, 4K |
| :-- | :-- | --: | --: | --: | --: |
| Fora da vista | Sem os fachos | 0,170 | 0,239 | 0,632 | 0,696 |
| Fora da vista | Com os fachos | 0,242 | 0,316 | 0,781 | 0,857 |
| À frente | Sem os fachos | 0,092 | 0,156 | 0,300 | 0,327 |
| À frente | Com os fachos | 0,283 | 0,353 | 0,545 | 0,579 |

- **Os fachos custam 0,07 ms em 1080p, e 0,19 ms com o sol à frente.** Nesse caso, todas as direções em volta dele aparecem, e a placa mede todas. Em 4K, são cerca de 0,15 e 0,25 ms.
- **O que está fora da tela é pulado.** Em 54 vistas, a imagem sai idêntica à da conta completa, com um terço do tempo.
- **No quadro que refaz os seis mapas de sombra,** o total vai de 0,42 ms, no terreno de teste em 1080p, a 1,23 ms, no cheio em 4K.
- **A memória cresce 8 MiB.**

## Tremor

A câmera anda, a câmera gira ou o sol anda, por 40 quadros, em seis lugares e duas horas do dia. Em cada milhão de pixels, no pior caso:

| O que se move | O que se conta | Sem os fachos | Com os fachos |
| :-- | :-- | --: | --: |
| O sol | Mudam em um quadro e voltam no seguinte | 0,1 | 0 |
| O sol | Clareiam e escurecem de novo, mesmo devagar | 920 | 873 |
| A câmera anda | Mudam em um quadro e voltam no seguinte | 6.522 | 6.507 |
| A câmera gira | Mudam em um quadro e voltam no seguinte | 52.380 | 51.966 |

- **Com a câmera parada, os fachos não tremem.** Nenhum pixel passa a piscar por causa deles, e a parte deles na imagem oscila no máximo 2 níveis em 255.
- **Com a câmera em movimento, a textura dos blocos já pisca sem eles.** O ar muda o contraste dela. Nas 24 comparações, 21 têm menos pixels piscando com os fachos, e duas têm mais. O maior aumento é de 2%, na ponte, no entardecer.
- **Sem a textura, quase nada pisca por causa deles.** Com blocos de uma cor só, são no máximo 13 pixels em cada milhão, com a câmera andando, e 227, girando. Na vista que conferi, eles estão na borda dos blocos e das sombras e em faixas finas, como o lado dos troncos. No céu e nas paredes largas, não há nenhum.
- **O vaivém devagar subiu em 4 das 36 comparações,** no máximo 1,2%.
- **Os números menores não provam que a imagem melhorou.** A névoa diminui o contraste, e a contagem só vê mudanças de 8 níveis ou mais.
- **Nada salta nas viradas.** Às seis, ao meio-dia, às dezoito e à meia-noite, a maior mudança é de 2 níveis em 255.

## Com a janela aberta

Os números do F3, com o mesmo roteiro que correu e pulou sozinho na [medição da luz do sol](../luz-do-sol/README.md#com-a-janela-aberta). A janela estava maximizada em uma tela de 1080p. Cada linha é uma rodada de 10 segundos, na ordem em que rodaram:

| O que se mede | Média | 1% low | 0,1% low |
| :------------ | ----: | -----: | -------: |
| Sem os fachos | 4.887 |  1.945 |    1.546 |
| Com os fachos | 3.447 |  1.495 |    1.333 |
| Sem os fachos | 4.875 |  1.855 |    1.556 |
| Com os fachos | 3.509 |  1.493 |    1.338 |

**A média cai 29%, porque o quadro ainda é muito leve.** Cada um demora 0,08 ms a mais. Em um jogo a 240 FPS, isso seria 2% do tempo do quadro.

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 30/12/2026, com outros programas abertos.
- `cargo run --release -- medir PASTA` cronometra na própria placa. Cada linha de [quadros.csv](dados/quadros.csv) tem 750 quadros.
- `cargo run --release -- olhar PASTA` tira as fotos e conta o tremor, em [tremor.csv](dados/tremor.csv), e as viradas, em [viradas.csv](dados/viradas.csv).
- Quem piscou só com os fachos foi contado por um roteiro temporário, que não está no código. O resultado está em [so-com-os-fachos.csv](dados/so-com-os-fachos.csv).
- A câmera anda para a frente, em um caminho sem blocos. Na primeira rodada, ela atravessava a parede da gruta. Tudo foi medido de novo, e um teste agora impede isso.
- Com os fachos desligados, três fotos com o sol e a lua são idênticas às da luz do sol, pixel a pixel.
- Os dois comandos passam sem avisos com a validação do Vulkan ligada. O jogo aberto também, ligando e desligando cada parte da luz, mudando o tamanho da janela e encolhendo e voltando.

## O que ainda não dá para ver

- **A gruta não é escura.** A luz das cavernas vem com as [tochas](https://github.com/wetriednaming/voxel/issues/47), e a força do facho vai precisar de outro acerto.
- **Fechar o buraco e ver o facho sumir** depende de quebrar e colocar blocos.

**Não foi medido:** outra placa de vídeo, nem uma pessoa jogando com teclado e mouse.
