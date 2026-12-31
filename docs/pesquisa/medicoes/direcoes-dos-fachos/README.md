# Quanto custa olhar para o sol e para o lado oposto?

**O tempo do ar caiu 5,4% de frente e 29,8% de costas para o sol.** Na [tarefa 54](https://github.com/wetriednaming/voxel/issues/54), medi o terreno de teste no Windows, com uma GeForce RTX 4060, em 30/12/2026. O resultado vale para essa placa e essas vistas, com janela escondida.

| Vista | Ar antes (ms) | Ar depois (ms) | Queda do ar | Total antes (ms) | Total depois (ms) |
| :-- | --: | --: | --: | --: | --: |
| Frente | 0,1968 | 0,1862 | 5,4% | 0,2538 | 0,2429 |
| Costas | 0,2722 | 0,1910 | 29,8% | 0,5167 | 0,4349 |
| Lado | 0,0732 | 0,0662 | 9,6% | 0,1922 | 0,1852 |
| Topo | 0,1021 | 0,0956 | 6,4% | 0,2496 | 0,2438 |
| Rocha | 0,0644 | 0,0583 | 9,5% | 0,2105 | 0,2048 |

O total soma mapas, ar e desenho em cada quadro. Ficam de fora a apresentação na janela e o tempo da CPU. Os arquivos [antes](antes.csv) e [depois](depois.csv) separam as três partes. Usei a mediana das três medianas de cada vista. A bancada toma o elemento de índice 90, a partir de zero, entre os 180 tempos ordenados. Cada série começa com mais 30 quadros de aquecimento. Rodei primeiro a versão anterior e depois a nova. A variação entre rodadas aparece nos arquivos.

## O que mudou

A última linha de cada plano olha exatamente para o lado oposto ao sol. Ali a sombra do jogador pode alcançar todas as distâncias. A projeção no plano fica na origem e só a altura muda. As 64 linhas dividem entre si as 127 distâncias antes da sincronização que já existia. Isso usa mais 512 bytes de memória compartilhada por grupo.

Cada minuto de sombra agora guarda suas leituras juntas. A conta do ar processa duas fatias por vez, na ordem original. O vento e o abrigo já eram comuns ao par. A fatia 127 continua sozinha. Permanecem os 512 planos, 64 linhas, 128 fatias e 192 leituras por plano. O ganho da tabela é das mudanças juntas.

## Como repetir

Rode `cargo run --release --locked -- medir-fachos PASTA` em duas cópias, uma por vez, com pastas de saída diferentes. Para o controle, use a mesma bancada com [o shader anterior](https://github.com/wetriednaming/voxel/blob/7fe97b4/src/video/ar.wgsl). Ele já inclui o corpo do #69. O comando grava `fachos.csv` e 84 PNG em 1920 × 1080.

Às 9h00min30s, com tudo ligado e campo vertical de 70°, os olhos ficam em `[0.5, 30.0, 0.5]`. Os giros em graus são `[117, -37]`, `[297, 37]` e `[207, 0]`. Topo e rocha usam as duas [vistas paradas](../topo-e-rocha/README.md).

## O que mudou na imagem

Para a conta completa, fiz uma terceira compilação local com o shader anterior. Em `src/video/luz/ar.rs`, enviei as 512 colunas desde a zero em vez de chamar `achar_colunas`. Em `medir_ar`, retirei o retorno antecipado de `!aparece`. Os 84 PNG dessa referência foram idênticos em bytes aos do controle com os cortes habituais.

Comparei cada par de mesmo nome em RGB de 8 bits com Pillow. Para cada pixel tomei o maior valor absoluto entre as diferenças dos três canais. **191 dos 174.182.400 pixels diferiram, todos por um nível em 255.** Houve diferenças em 52 imagens, no máximo 20 pixels em uma imagem. Veja a [contagem por quadro](imagens.csv).

- O giro cobre 360° em passos de 10°. Há nove quadros em torno de cada uma das três direções, com passos de 0,5°, e nove em torno da emenda das colunas, com passos de 0,25°.
- Há ainda topo e rocha, mais quatro pares na gruta e contra o sol. O vento avança 1/15 de segundo por imagem numerada. Entre as imagens 074 e 080 da gruta, só o vento mudou e 11.167 pixels responderam na versão nova.
- Nos dois quadros de costas com vento fixo, retirar o jogador mudou 82.349 pixels na versão nova. Comparada à conta completa, a imagem com o corpo ficou igual e a sem ele diferiu em um pixel por um nível.

A comparação cobre esses quadros. Não mede a percepção em jogo nem garante o mesmo resultado em outra placa.

Medição e implementação por Yuna, com Codex.
