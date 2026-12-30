# Quanto custa olhar do alto do morro?

**Com a sexta versão dos fachos em 1080p, o tempo da placa no topo caiu 43,1% sem fachos e 38,0% com eles.** Comparei a sexta versão com e sem a otimização do desenho do terreno da [#53](https://github.com/wetriednaming/voxel/issues/53). A [correção da poeira no bosque e na ponte](https://github.com/wetriednaming/voxel/pull/52#issuecomment-8230373112) está dos dois lados.

## Sexta versão dos fachos

Tempo da placa por quadro no terreno de teste, em uma GeForce RTX 4060 no Windows em 30/12/2026. A câmera ficou parada às 9h00min30s. Somei os tempos dos mapas, do ar e do desenho em cada quadro. A tabela mostra a mediana das medianas de [quatro rodadas por versão](sexta.csv), sem o tempo de apresentar o quadro na janela.

| Resolução | Vista | Fachos     |      Antes |     Depois |
| :-------- | :---- | :--------- | ---------: | ---------: |
| 1080p     | Topo  | Desligados | 0,21985 ms | 0,12505 ms |
| 1080p     | Rocha | Desligados | 0,12950 ms | 0,12660 ms |
| 1080p     | Topo  | Ligados    | 0,39105 ms | 0,24230 ms |
| 1080p     | Rocha | Ligados    | 0,21130 ms | 0,20745 ms |
| 4K        | Topo  | Desligados | 0,79520 ms | 0,41850 ms |
| 4K        | Rocha | Desligados | 0,47585 ms | 0,46425 ms |
| 4K        | Topo  | Ligados    | 1,04915 ms | 0,59255 ms |
| 4K        | Rocha | Ligados    | 0,63275 ms | 0,61655 ms |

- **Controle.** Usei [`9b03609`](https://github.com/wetriednaming/voxel/commit/9b03609c063bcc36907576e6bc8803bd7d786eee) com `git cherry-pick --no-commit 505a38c` para acrescentar só as vistas do topo e da rocha. A versão otimizada é [`5c96ee5`](https://github.com/wetriednaming/voxel/commit/5c96ee51270640c75a44605483dd80079288675a). A única mudança de código desde a medição da quinta versão foi o cálculo do abrigo na abertura.
- **Roteiro.** Em cópias de teste, usei as [vistas da bancada](../../../../src/medicao/tempos.rs) em 1080p e depois em 4K, com 30 quadros de aquecimento e 500 de coleta por combinação. Alternei a ordem dos executáveis em quatro pares. Comecei pelo controle nos pares 1 e 4 e pela versão otimizada nos pares 2 e 3. Inverti a ordem das vistas no segundo e no quarto. Conferi os 18 módulos de cada cópia contra sua compilação sem o roteiro extra.
- **Imagem.** Os **677.030.400 pixels dos 1.227 pares** coincidiram byte a byte. Repeti as 501 comparações descritas abaixo e acrescentei 121 posições em 960 × 540 em cada um de seis caminhos. Passei pelo bosque, pelos dois vãos da ponte, pelo rio, pela sala e pela porta da gruta.
- **Limite.** Medi o custo na placa com janela oculta. Não repeti o F3 nesta rodada. A fluidez com uma pessoa jogando ainda precisa ser conferida.

## Histórico da quinta versão

As tabelas e os arquivos a seguir são da quinta versão. Naquela comparação, a mediana no topo em 1080p caiu de 42,5% a 47,8% sem fachos e de 35,8% a 38,3% com eles. Os clarões do bosque ainda apareciam nos dois lados.

### O que muda na comparação

No [antes](antes.csv), o chão de fora entra primeiro. Na direção do topo, a placa calcula a luz de blocos distantes que o próprio morro vai esconder. No [depois](depois.csv), o jogo agrupa as faces por altura uma vez e começa cada quadro pelas camadas mais próximas da altura dos olhos. A ordem dentro de cada camada preserva a emenda dos dois chãos. Cada mapa de sombra continua com uma chamada de desenho.

Com a otimização, a conta do ar também pula a sombra do corpo se os blocos já taparam toda a luz ou se nenhuma caixa do corpo tem o centro mais próximo do sol que a amostra. É o limite que a conta de cada caixa já usava.

### Tempo na placa

Nas vistas fixas do topo e da rocha, a câmera ficou parada às 9h00min30s. Os números são milissegundos por quadro, sem a apresentação na janela. A bancada soma os tempos dos mapas, do ar e do desenho em cada quadro antes de tirar a mediana.

#### Primeira série de rodadas alternadas

Para separar os dois ganhos, medi uma versão intermediária com a ordem nova e o `ar.wgsl` do #52. A tabela mostra a mediana de [três rodadas por versão](rodadas.csv) de 500 quadros por vista, depois de 30 de aquecimento.

| Resolução | Vista | Fachos     |  Antes | Só a ordem | Depois |
| :-------- | :---- | :--------- | -----: | ---------: | -----: |
| 1080p     | Topo  | Desligados | 0,2414 |     0,1260 | 0,1259 |
| 1080p     | Rocha | Desligados | 0,1303 |     0,1277 | 0,1277 |
| 1080p     | Topo  | Ligados    | 0,4232 |     0,3189 | 0,2719 |
| 1080p     | Rocha | Ligados    | 0,2335 |     0,2292 | 0,2289 |
| 4K        | Topo  | Desligados | 1,3079 |     0,4124 | 0,4130 |
| 4K        | Rocha | Desligados | 0,9956 |     0,9879 | 0,9869 |
| 4K        | Topo  | Ligados    | 2,1083 |     1,1899 | 1,1438 |
| 4K        | Rocha | Ligados    | 1,1636 |     1,1515 | 1,1519 |

No topo com fachos em 1080p, mudar a ordem poupou 0,1043 ms e pular a sombra do corpo poupou mais 0,0470 ms. Sem fachos, só a ordem faz diferença. Na segunda rodada de cada série inverti a ordem das vistas.

#### Segunda série de rodadas alternadas

Repeti o ensaio com os mesmos executáveis e mudei a ordem das versões. Na primeira série comecei pelo controle. [Nesta](rodadas-b.csv), comecei pela versão com as duas otimizações. Em ambas as séries cada versão ocupou cada posição uma vez.

| Resolução | Vista | Fachos     |  Antes | Só a ordem | Depois |
| :-------- | :---- | :--------- | -----: | ---------: | -----: |
| 1080p     | Topo  | Desligados | 0,2181 |     0,1247 | 0,1254 |
| 1080p     | Rocha | Desligados | 0,1300 |     0,1265 | 0,1269 |
| 1080p     | Topo  | Ligados    | 0,3916 |     0,2882 | 0,2417 |
| 1080p     | Rocha | Ligados    | 0,2125 |     0,2082 | 0,2083 |
| 4K        | Topo  | Desligados | 0,7868 |     0,4205 | 0,4172 |
| 4K        | Rocha | Desligados | 0,4734 |     0,4621 | 0,4642 |
| 4K        | Topo  | Ligados    | 1,0488 |     0,6357 | 0,5889 |
| 4K        | Rocha | Ligados    | 0,6169 |     0,6205 | 0,6170 |

No topo com fachos em 1080p, a ordem poupou 0,1034 ms e o atalho na sombra poupou 0,0465 ms. Os dois ganhos se repetiram. Os tempos absolutos variaram bastante, especialmente em 4K. Os percentuais do início comparam antes e depois dentro de cada série.

#### Bancada completa em 1080p

| Vista | Luz ligada           |  Antes | Depois |
| :---- | :------------------- | -----: | -----: |
| Topo  | Nenhuma              | 0,0794 | 0,0493 |
| Rocha | Nenhuma              | 0,0467 | 0,0414 |
| Topo  | Quinas e cor         | 0,1080 | 0,0670 |
| Rocha | Quinas e cor         | 0,0725 | 0,0679 |
| Topo  | Quinas, cor e sombra | 0,2410 | 0,1156 |
| Rocha | Quinas, cor e sombra | 0,1304 | 0,1233 |
| Topo  | Tudo                 | 0,9556 | 0,2625 |
| Rocha | Tudo                 | 0,2357 | 0,2243 |

**Por que o primeiro número com tudo ligado é tão diferente?** A mediana do topo antes da mudança foi 0,9556 ms na bancada completa. Na primeira série alternada, ficou entre 0,4227 e 0,4241 ms. A variação veio sobretudo do desenho. A conta do ar ficou perto de 0,17 ms nos dois ensaios. Havia outro programa usando a placa e não isolei a causa. Usei as rodadas alternadas para estimar o ganho, sem descartar a execução completa.

Com a câmera e o sol andando nas seis vistas do roteiro, a média das medianas com tudo ligado passou de 0,3261 para 0,2707 ms em 1080p e de 1,3813 para 1,2013 ms em 4K no terreno de teste.

#### Terreno cheio e 4K

| Terreno | Resolução | Fachos | Topo antes | Topo depois | Rocha antes | Rocha depois |
| :-- | :-- | :-- | --: | --: | --: | --: |
| Cheio | 1080p | Desligados | 0,3627 | 0,1918 | 0,2191 | 0,1792 |
| Cheio | 1080p | Ligados | 1,0888 | 0,3331 | 0,3192 | 0,2786 |
| Teste | 4K | Desligados | 1,2780 | 0,4131 | 0,9863 | 0,9881 |
| Teste | 4K | Ligados | 2,0886 | 1,1430 | 1,1476 | 1,1536 |
| Cheio | 4K | Desligados | 2,0638 | 1,0287 | 1,0857 | 1,0131 |
| Cheio | 4K | Ligados | 2,3876 | 1,2516 | 1,2575 | 1,1829 |

Na rocha em 4K no terreno de teste, tanto a mediana sem fachos quanto a com fachos subiram menos de 0,01 ms. Com tudo ligado, o percentil 99 passou de 1,4129 para 1,7996 ms nessa execução. Na primeira série alternada, o percentil 99 variou de 1,4391 a 1,8474 ms antes e de 1,4287 a 1,8202 ms depois. Na segunda série, as faixas foram de 1,4400 a 1,5686 ms e de 1,3622 a 1,4466 ms, respectivamente. Em mais [quatro rodadas por versão](rocha-4k.csv) de 2.500 quadros, com 30 de aquecimento, a mediana dos percentis 99 passou de 1,4439 para 1,4222 ms. A variação entre rodadas limita a conclusão sobre os quadros mais lentos.

O terreno cheio repete a geometria de teste até o alcance da neblina. O volume de abrigo continua limitado ao terreno central. Esse ensaio serve para medir o custo de desenhar mais faces.

#### De frente e de costas para o sol

A conta do ar se organiza ao redor do sol. Quando ele ou o ponto oposto aparece na tela, todas as 512 colunas entram. A placa ainda pode pular linhas. Com os olhos em `[0.5, 30, 0.5]`, repeti as [três direções da #54](https://github.com/wetriednaming/voxel/issues/54), com campo vertical de 70°.

| Direção | Colunas | Ar antes (ms) | Ar depois (ms) |
| :------ | ------: | ------------: | -------------: |
| Frente  |     512 |        0,2273 |         0,2063 |
| Costas  |     512 |        0,2940 |         0,2553 |
| Lado    |     161 |        0,0747 |         0,0784 |
| Topo    |     248 |        0,1668 |         0,1193 |
| Rocha   |     156 |        0,0743 |         0,0744 |

Mediana de [três rodadas por versão](direcoes.csv) de 180 quadros em 1080p, com 30 de aquecimento por vista. A ordem foi antes, depois, depois, antes, antes e depois. Os giros foram `[117, -37]`, `[297, 37]` e `[207, 0]`. Topo e rocha usam as posições da bancada.

Com os fachos ligados, o desenho no topo levou 0,1516 ms e na rocha, 0,1536 ms. A diferença que sobrou está no ar. De lado, a conta do ar subiu 0,0037 ms. A #54 continua em aberto.

### FPS com a janela oculta

Usei dois quadros na fila, a janela oculta em 1080p e o contador do F3. A câmera ficou parada às 9h, com vento. Cada vista teve 100 quadros de aquecimento e 10,15 segundos de coleta. A tabela traz as medianas de [três rodadas por versão](janela-oculta.csv), na mesma ordem de versões do ensaio das direções.

| Vista | Fachos | Média antes | Média depois | 1% low antes | 1% low depois | 0,1% low antes | 0,1% low depois |
| :-- | :-- | --: | --: | --: | --: | --: | --: |
| Topo | Desligados | 410 | 451 | 280 | 307 | 192 | 189 |
| Rocha | Desligados | 439 | 479 | 288 | 283 | 254 | 164 |
| Topo | Ligados | 384 | 396 | 316 | 297 | 250 | 219 |
| Rocha | Ligados | 406 | 546 | 292 | 294 | 262 | 242 |

O 0,1% low de 5 FPS da medição antiga na rocha com fachos não se repetiu. O maior intervalo desta vez foi 21,456 ms na primeira rodada da versão nova, na rocha sem fachos. A mediana do 0,1% low caiu nas quatro comparações. Na rocha sem fachos, as leituras da versão nova variaram de 86 a 318 FPS. Com essa dispersão, o efeito sobre a fluidez continua inconclusivo. Ainda falta testar com a janela visível e uma pessoa jogando.

### Conferência das imagens

Comparei os bytes RGB de **501 pares de imagens**. Os 300.672.000 pixels coincidiram. Foram 48 pares em 1080p, 441 em 640 × 360 e 12 em 4K. Incluí as 16 combinações da luz no topo e na rocha, o limite entre os chãos, giros de câmera, poses, vento, horas do dia, gruta, terreno cheio e 81 posições no caminho dos clarões do bosque.

A otimização preservou a imagem daquela versão, inclusive os clarões que a sexta corrigiu.

### Como repetir a medição da quinta versão

- Para fazer o controle, em uma cópia limpa de [`a38845e`](https://github.com/wetriednaming/voxel/commit/a38845eb6b8b21e23df038a0104b094202750fd4), aplicar só o roteiro com `git cherry-pick --no-commit 505a38c`. A [mudança](https://github.com/wetriednaming/voxel/commit/505a38cc79430a149572feded6597a2184fbb683) acrescenta topo e rocha à bancada. Para o depois, usar [`7aef088`](https://github.com/wetriednaming/voxel/commit/7aef088286423fac973929b87acb27092df1a0b5), que resolveu o conflito com o #52.
- Em cada versão, compilar com `cargo build --release --locked` e executar `voxel.exe medir PASTA` com pastas de saída diferentes. O roteiro completo usa cinco voltas de 150 quadros por linha, com 30 de aquecimento em cada volta. Os dois CSVs da bancada têm 224 linhas de medidas cada.
- As vistas estão em [tempos.rs](../../../../src/medicao/tempos.rs). O topo usa olhos em `[-4.5, 10.62, -52.5]` e giro `[297, -3]`. A rocha usa `[-10.5, 0.62, -27.5]` e `[185, 5]`.
- A bancada completa rodou primeiro no controle e depois na versão com a otimização. As verificações de imagem, as rodadas extras e o F3 usaram cópias temporárias. Os 18 módulos de shader de cada cópia foram conferidos contra o respectivo executável da bancada.
- Windows e GeForce RTX 4060, em 30/12/2026, com outros programas abertos. As medições valem para este computador e estes percursos. A [medição anterior](https://github.com/wetriednaming/voxel/blob/7d13a58a9ac4652e15d817287319f493707e4f05/docs/pesquisa/medicoes/topo-e-rocha/README.md) usou outra versão dos fachos.
