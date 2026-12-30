# Os fachos de luz, medidos no jogo

Quanto os [fachos de luz](https://github.com/wetriednaming/voxel/issues/48) pesam e se eles tremem, na branch de teste. "Sem os fachos" é a [luz do sol](../luz-do-sol/README.md) como ela já era.

![As árvores ao amanhecer, o sol ao entardecer, o buraco no teto da gruta ao meio-dia e a porta dela ao entardecer. À esquerda, sem os fachos. À direita, com eles](../../../imagens/fachos-de-luz.webp)

## O que o Arthur viu e o que mudou

Ele testou quatro versões em 30/12/2026:

| O que ele disse | O que mudou |
| :-- | :-- |
| **Primeira:** gostou dentro da gruta. No resto, tudo ensaiado e parado | O ar brilha onde a luz passa no meio da sombra, em qualquer ponto do mundo, e o vento move a poeira |
| O corpo não interage com a luz | O jogador faz sombra no chão, nas paredes e no ar. Quem para na porta da gruta corta o facho |
| **Segunda:** forte demais | A névoa caiu para 40% do que era, e a poeira, para 78% |
| **Terceira:** a luz pisca no ar, e a sombra das árvores fica errada | As frestas nas folhas saíram, como conta a próxima parte |

Ele gostou da quarta versão, mas achou três defeitos andando. A quinta consertou os três, e ele testou e gostou. Depois disso, a Yuna achou [um lugar em que o ar ainda piscava](#o-que-sobrou-no-bosque-e-na-ponte). A sexta conserta esse, e o Arthur ainda não a testou.

## Os três defeitos

![Três comparações, com o antes à esquerda e o depois à direita: a camada dos fachos na planície, 16 vezes mais forte; a sombra no morro, ampliada; e o facho da gruta, que continua](../../../imagens/fachos-consertados.webp)

| O que se via | O que mudou |
| :-- | :-- |
| Os fachos piscavam quando se andava | A poeira só acende em [lugar fechado](../../../decisoes/0007-poeira-so-em-lugar-fechado.md). Do lado de fora fica a névoa, duas vezes mais forte |
| Anéis na planície, como uma espiral | A placa não procura mais sombra em volta de cada ponto. O jogo diz onde é fechado |
| Um remendo na sombra da grama | O mapa nítido passa a vez ao borrado aos poucos, entre 9 e 11 blocos dos olhos |

"Pisca" é a parte da tela em que os fachos mudam 6 níveis de 255, ou mais, em um quarto de segundo, com a câmera andando. "Vai e volta" é a parte em que eles clareiam e escurecem de novo, 8 níveis ou mais, em 2 segundos:

| Lugar | Pisca, antes | Pisca, agora | Vai e volta, antes | Vai e volta, agora |
| :-- | --: | --: | --: | --: |
| Morro, às 9h | 12,6% | 0,1% | 23,2% | 0% |
| Morro, às 9h, de costas para o sol | 3,5% | 0% | 8,6% | 0% |
| Bosque, às 9h | 23,8% | 0,1% | 56,2% | 0% |
| Morro, às 7h, com o sol na tela | 8,6% | 3,6% | 12,4% | 1,0% |
| Árvores, às 6h36, com o sol na tela | 6,5% | 4,2% | 3,1% | 1,6% |
| Gruta, ao meio-dia | 16,6% | 16,0% | 43,1% | 40,5% |

- **O que sobra no amanhecer é a névoa passando atrás das árvores,** e não a luz indo e voltando. Isso é uma leitura da Claire: a conta não separa uma coisa da outra.
- **Na gruta, o número não cai, e não deveria.** Quem anda perto de um facho o vê atravessar a tela. Ele passa uma vez só: nenhum ponto vai e volta duas vezes.
- **A sombra agora sai do lugar bem menos.** Ela precisa se afastar um pouco da face, para a face não fazer sombra nela mesma. O afastamento era fixo, e agora sai da inclinação da face.

## O que sobrou no bosque e na ponte

A Yuna [achou dois clarões](https://github.com/wetriednaming/voxel/pull/52#issuecomment-8228395988) para quem anda entre os troncos do bosque. Procurando a causa, a Claire achou o mesmo defeito debaixo da ponte.

![O bosque, a ponte e a gruta, antes à esquerda e depois à direita. O véu claro sobre os troncos some, e o facho da gruta continua](../../../imagens/fachos-no-bosque.webp)

- **No bosque,** as folhas contavam como teto. Agora só bloco maciço tapa o céu.
- **Na ponte,** o vão entre quatro troncos parecia fechado, com o rio aberto em volta. Agora cada lugar faz a média com os vizinhos, três vezes. Uma sala continua fechada, e um vão pequeno não.

A conta abaixo desenha cada foto com e sem a poeira e compara as duas. São 121 fotos em 4 segundos, em 960 × 540, com a câmera andando. "Aceso" é o ponto em que a poeira soma 8 níveis de 255, ou mais, na pior foto:

| Caminho | Aceso, antes | Aceso, agora | Acende duas vezes, antes | Acende duas vezes, agora |
| :-- | --: | --: | --: | --: |
| Bosque, às 8h, no caminho da Yuna | 13,6% | 0% | 8,6% | 0% |
| Bosque, às 8h, em outra fila de troncos | 56,2% | 0% | 30,8% | 0% |
| Bosque, às 17h12, atravessando | 11,0% | 0% | 5,6% | 0% |
| Debaixo da ponte, às 8h | 86,7% | 0% | 3,1% | 0% |
| Rio, às 8h, passando pela ponte | 4,0% | 0% | 0,1% | 0% |
| Gruta, ao meio-dia | 100% | 100% | 0% | 0% |
| Porta da gruta, às 17h12 | 48,0% | 47,9% | 0,3% | 0,3% |

Os três caminhos do bosque e os dois da ponte foram a zero, e a gruta quase não mudou. Um teste confere que nenhum lugar fora da rocha é fechado.

## O erro das frestas

Na segunda versão, a Claire abriu frestas nas folhas só no mapa de sombra, para toda árvore fazer fachos. O vento abria e fechava essas frestas seis vezes por segundo. Isso causou os dois defeitos que o Arthur viu:

- **A sombra ficou errada.** A copa é um bloco inteiro, mas a sombra dela no chão e no tronco saía cheia de buracos.
- **O ar piscava.** Com a câmera parada, 11% da tela mudava 6 níveis ou mais em um quarto de segundo, no bosque às nove. Sem as frestas, e com o vento ainda soprando, 0%.

Agora a sombra é a mesma com e sem os fachos, e a tecla 7 só mexe no ar. O vento continua movendo o ar. Na quarta versão, a luz do bosque mudava até 11 níveis em 255 em 4 segundos, mas nunca mais de 3 em um quarto de segundo.

**Com o sol andando, dois outros tremores saíram:**

- A poeira olhava oito lugares em volta de cada ponto, e a beira de uma sombra passava por eles aos saltos. A quarta versão olhava dezesseis. A quinta não olha mais nenhum, porque o jogo diz onde é fechado.
- O mapa de sombra rodava depressa perto do meio-dia, e o facho da gruta tremia. Agora ele se apoia na linha em torno da qual o sol gira, que nunca se mexe. Isso também deixou mais firme a sombra do sol.

## Como funciona

- **O ar brilha onde o sol passa e some na sombra.** A conta usa os mapas da sombra do chão, então o facho sempre combina com ela.
- **A conta é feita em volta do sol, e não da câmera.** Girar a cabeça não muda nada nela. Cada quadro é calculado do zero, sem misturar com os anteriores, e por isso nada deixa rastro.
- **A névoa brilha para quem olha na direção do sol.** É mais forte no amanhecer e fraca às nove. De costas para o sol, quase não se vê.
- **A poeira só aparece em lugar fechado.** O jogo conta quanto do céu está tapado em cada lugar e guarda o resultado na placa. Folha não conta como teto, e um vão pequeno também não. Debaixo de uma árvore ou de uma ponte, não há poeira.
- **O corpo é feito de seis caixas:** cabeça, tronco, braços e pernas, que balançam com o passo. Só a sombra delas aparece. Olhar para baixo ainda não mostra os pés.
- **A lua também faz facho,** bem mais fraco.
- **A tecla 7 liga e desliga** os fachos, sem mudar a sombra. Eles só aparecem com a sombra do sol e as cores do dia ligadas.

## Peso

Tempo da placa de vídeo por quadro, em milissegundos, com o jogador e o sol andando. São médias das medianas de quatro lugares com o sol fora da vista e de dois com ele à frente. Em um dos dois, a rocha da gruta esconde o sol.

| O sol | O que se mede | Terreno de teste, 1080p | Terreno cheio, 1080p | Terreno de teste, 4K | Terreno cheio, 4K |
| :-- | :-- | --: | --: | --: | --: |
| Fora da vista | Tudo, antes do conserto | 0,314 | 0,385 | 0,874 | 0,977 |
| Fora da vista | Tudo, agora | 0,297 | 0,359 | 0,913 | 0,990 |
| Fora da vista | Só os fachos, agora | 0,101 | 0,104 | 0,182 | 0,181 |
| À frente | Tudo, antes do conserto | 0,433 | 0,507 | 0,693 | 0,744 |
| À frente | Tudo, agora | 0,333 | 0,393 | 0,597 | 0,641 |
| À frente | Só os fachos, agora | 0,239 | 0,245 | 0,300 | 0,305 |

- **Os fachos ficaram 28% mais leves em 1080p.** Na média dos seis lugares, custam 0,147 ms, e custavam 0,203. A placa não lê mais a sombra em volta de cada ponto.
- **A sombra ficou mais cara,** porque perto da troca o ponto lê dois mapas. São 0,02 ms a mais em 1080p e uns 0,07 em 4K, em quatro lugares, medidos sem os fachos.
- **No total, o quadro ficou 12% mais leve em 1080p.** Em 4K, quase empata: com o sol fora da vista, a troca de mapa pesa mais do que se ganhou nos fachos. Os números de 4K variam mais de 0,1 ms de uma rodada para outra.
- **No quadro que refaz os seis mapas de sombra,** o total vai de 0,48 ms, no terreno de teste em 1080p, a 1,44 ms, no cheio em 4K. Com o sol parado, nenhum mapa é refeito por causa do vento.
- **A sexta versão custa o mesmo que a quinta.** Medindo uma e outra em seguida, duas vezes, no terreno de teste em 1080p, as duas deram 0,309 ms. Só a conta feita na abertura mudou, e a tabela é da quinta.
- **A memória cresce 8 MiB,** como antes, mais 0,3 MiB para dizer onde é fechado.

## Tremor

São 40 fotos seguidas, em seis lugares e duas horas do dia. O vento sopra por 2,7 segundos, e o sol anda por dois terços de segundo. Em cada milhão de pixels, no pior caso:

| O que se move | O que se conta | Sem os fachos | Com as frestas | Agora |
| :-- | :-- | --: | --: | --: |
| O vento | Clareiam e escurecem de novo | 0 | 70.285 | 0 |
| O sol | Clareiam e escurecem de novo | 318 | 11.523 | 315 |
| A câmera anda | Mudam em uma foto e voltam na seguinte | 6.508 | 6.400 | 6.493 |
| A câmera gira | Mudam em uma foto e voltam na seguinte | 52.371 | 45.995 | 52.055 |

- **O relatório anterior dizia que os fachos não tremiam com a câmera parada.** Era verdade só para o tremor de uma foto para a outra. A piscada mais lenta, que o Arthur viu, aparecia na contagem, e a Claire não deu o peso certo a ela.
- **A bancada também errava o relógio do vento,** como a [Yuna mostrou](https://github.com/wetriednaming/voxel/pull/52#issuecomment-8225450715). Cada foto começava um dia novo, e as folhas voltavam atrás no meio da sequência. Agora um relógio só vale para a sequência toda. A coluna "Com as frestas" foi medida de novo assim.
- **Com a câmera em movimento, a textura dos blocos já pisca sem eles.** Com os fachos, as 24 comparações têm menos pixels piscando ou o mesmo tanto. A maior diferença para mais é de 0,001%.
- **Os números menores não provam que a imagem melhorou.** A névoa diminui o contraste, e a contagem só vê mudanças de 8 níveis ou mais.
- **Nada salta nas viradas.** Às seis, ao meio-dia, às dezoito e à meia-noite, a maior mudança é de 1 nível em 255.
- **O que está fora da tela é pulado,** com metade do tempo na média. Em 54 vistas da quarta versão, a imagem saiu idêntica à da conta completa. Essa parte não mudou no conserto.

## Com a janela aberta

Medida na sexta versão. A janela estava maximizada em uma tela de 1080p, com o sol andando. Um roteiro correu, pulou e girou a câmera sozinho. Cada linha é uma rodada, com os números do F3 nos últimos 10 segundos, na ordem em que rodaram:

| O que se mede | Média | 1% low | 0,1% low |
| :------------ | ----: | -----: | -------: |
| Sem os fachos | 4.661 |  1.427 |      856 |
| Com os fachos | 3.053 |  1.352 |    1.195 |
| Sem os fachos | 4.857 |  1.819 |    1.552 |
| Com os fachos | 3.049 |  1.372 |    1.261 |

- **A média cai 36%, porque o quadro ainda é muito leve.** Cada um demora 0,12 ms a mais. Em um jogo a 240 FPS, isso seria 3% do tempo do quadro. Na quarta versão, a média caía 43%, mas o roteiro era outro.
- **O jogo abre em 0,34 a 0,38 segundo,** até o primeiro quadro. A conta de onde é fechado leva de 0,05 a 0,06 segundo disso.

## Defeitos achados

- **Um buraco preto no ar em frente ao sol.** A sombra da árvore ficava sem névoa nenhuma, com bordas retas, e a árvore em volta perdia a textura. A névoa na sombra agora recebe luz da névoa ao lado, e a poeira brilha menos de frente para o sol.
- **O brilho mudava ao entrar na gruta,** porque a força da poeira dependia de onde a câmera estava. Agora ela depende de cada ponto do ar.
- **Riscos claros entre a cabeça, o tronco e as pernas** na sombra do corpo. Apareceram e sumiram nesta versão.
- **Ainda existe:** ao meio-dia exato, uma linha clara de uns 3 centímetros na quina de algumas paredes. Ela vem da borda macia da sombra do sol, e não dos fachos.

## Como foi medido

- Placa GeForce RTX 4060, processador Ryzen 5 5600, Windows 11, em 30/12/2026, com outros programas abertos.
- `cargo run --release -- medir PASTA` cronometra na própria placa. Cada linha de [quadros.csv](dados/quadros.csv) tem 750 quadros.
- `cargo run --release -- olhar PASTA` tira as fotos e conta o tremor, em [tremor.csv](dados/tremor.csv), e as viradas, em [viradas.csv](dados/viradas.csv).
- A piscada em um quarto de segundo foi contada em uma cópia de teste, na quinta versão, com 4 segundos gravados a 30 fotos por segundo em quatro lugares. Os caminhos do bosque, da ponte e da gruta e a janela aberta também vêm de cópias de teste. Esses roteiros não estão no código.
- A câmera anda para a frente, em um caminho sem blocos. O corpo do jogador está em todas as medidas, com e sem os fachos.
- Os dois comandos passam sem avisos com a validação do Vulkan ligada.

## O que ainda não dá para ver

- **A gruta não é escura.** A luz das cavernas vem com as [tochas](https://github.com/wetriednaming/voxel/issues/47), e a força do facho vai precisar de outro acerto.
- **Fechar o buraco e ver o facho sumir** depende de quebrar e colocar blocos.

**Não foi medido:** outra placa de vídeo, nem uma pessoa jogando com teclado e mouse.
