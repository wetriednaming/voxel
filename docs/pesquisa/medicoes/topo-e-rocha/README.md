# Quanto custa olhar do alto do morro?

A maior parte da queda de FPS da [#53](https://github.com/wetriednaming/voxel/issues/53) vinha de pintar terreno que o próprio morro escondia. Com os fachos desligados, o topo e a rocha passaram a custar quase o mesmo na placa de teste.

## O que mudou

O chão de fora vinha primeiro. Olhando para oeste, também entravam cedo os blocos mais distantes. A placa calculava a luz deles e depois pintava por cima.

Experimentei empurrar só o chão de fora para o fim. Ainda sobrava trabalho escondido pelo morro, e alguns pixels na emenda mudaram um nível de cor. Ordenar todas as faces pela distância até os olhos funcionou, mas exigiria refazer a ordem quando o jogador andasse.

A versão do jogo agrupa as faces por altura uma vez, ao guardar o terreno. Em cada quadro, começa na camada dos olhos e visita as outras por distância vertical. Assim, de cima, o topo do morro cobre o chão cedo. A ordem dentro de cada altura fica intacta, inclusive onde os dois chãos se sobrepõem. Continua a haver uma cópia das faces na placa. Para a tela, há uma chamada de desenho por camada ocupada. Cada mapa de sombra continua com uma só.

Nos fachos, a placa pula a sombra do corpo onde os blocos já taparam toda a luz. Também pula a conta quando o ponto está mais perto do sol do que o centro de qualquer caixa do corpo. É o mesmo limite que a conta de cada caixa já usava.

## Tempo na placa

Mediana em milissegundos por quadro na RTX 4060, em 1920 × 1080, no terreno de teste. Usei a câmera parada às 9h00min30s. A mediana do total é calculada quadro a quadro.

| Vista | Luz ligada           |  Antes | Depois |
| :---- | :------------------- | -----: | -----: |
| Topo  | Nenhuma              | 0,0788 | 0,0585 |
| Rocha | Nenhuma              | 0,0468 | 0,0457 |
| Topo  | Quinas e cor         | 0,1073 | 0,0766 |
| Rocha | Quinas e cor         | 0,0724 | 0,0721 |
| Topo  | Quinas, cor e sombra | 0,2026 | 0,1188 |
| Rocha | Quinas, cor e sombra | 0,1196 | 0,1183 |
| Topo  | Tudo                 | 0,4062 | 0,2796 |
| Rocha | Tudo                 | 0,2270 | 0,2247 |

- **Sem fachos**, a diferença entre as duas vistas caiu de 0,0830 para 0,0005 ms. No terreno cheio em 1080p, o topo passou de 0,3295 para 0,1831 ms e a rocha de 0,1981 para 0,1788 ms.
- **Com fachos**, o desenho do topo passou de 0,2314 para 0,1382 ms. O da rocha ficou em 0,1372 ms. Quase toda a diferença restante está na conta do ar, que leva 0,1416 ms no topo e 0,0871 ms na rocha.
- **Em 4K**, com tudo ligado no terreno de teste, o topo passou de 0,9764 para 0,6010 ms. A rocha passou de 0,6044 para 0,6188 ms. Uma rodada não basta para distinguir uma diferença pequena da variação da máquina.

O desenho descarta o cálculo da sombra solar nas faces de costas para a luz. Isso muda o custo de cada pixel, mas a diferença já existia sem luz e diminuiu só de trocar a ordem das faces.

## Por que os fachos ainda pesam mais?

A conta do ar se organiza ao redor do sol. Medi quantas colunas o jogo envia à placa. No topo foram 239 e na rocha, 156. Quando o sol ou o ponto oposto aparece na tela, todas as 512 colunas entram. A placa ainda pode pular linhas dentro delas.

Em uma comparação extra, mantive os olhos em `[0.5, 30.0, 0.5]` e só girei a câmera. A tabela traz a mediana de três rodadas de 180 quadros por versão em 1080p, com 30 de aquecimento em cada uma. As versões rodaram na ordem anterior, nova, nova, anterior, anterior e nova.

| Direção | Colunas | Só o ar antes | Só o ar depois |
| :------ | ------: | ------------: | -------------: |
| Frente  |     512 |     0,2750 ms |      0,2431 ms |
| Costas  |     512 |     0,3099 ms |      0,2761 ms |
| Lado    |     149 |     0,0882 ms |      0,0917 ms |

O ganho foi maior de frente e de costas. De lado, a mediana subiu 0,0035 ms. A [#54](https://github.com/wetriednaming/voxel/issues/54) guarda os giros e o que falta investigar.

## FPS com a janela oculta

Usei o desenho do jogo com dois quadros na fila e o contador do F3. A janela ficou oculta em 1080p. A câmera ficou parada às nove e o vento continuou andando. Cada rodada durou 4,1 segundos depois de 100 quadros de aquecimento. A tabela traz a mediana das médias de [três rodadas por versão](janela-oculta.csv).

| Vista | Fachos     | FPS antes | FPS depois |
| :---- | :--------- | --------: | ---------: |
| Topo  | Desligados |       485 |        524 |
| Rocha | Desligados |       525 |        529 |
| Topo  | Ligados    |       435 |        474 |
| Rocha | Ligados    |       486 |        422 |

Na rocha com fachos, a segunda rodada da versão nova teve 0,1% low de 5 FPS. Mantive a rodada nos dados. Na terceira rodada de cada versão, as médias caíram para 389 e 393 FPS.

Repeti só a rocha com fachos por 10,15 segundos de cada vez. Na ordem em que rodei, a versão nova deu 383 FPS, a anterior deu 373 e 376 e a nova deu 394. O quadro mais lento dessas quatro rodadas levou 11,2 ms. Não reproduzi a travada nem identifiquei a causa. A comparação na janela ficou inconclusiva. Ainda falta repetir com janela visível e uma pessoa jogando.

## Como repetir

- Windows, RTX 4060, 30/12/2026. Outros programas estavam abertos. Parte da coleta coincidiu com compilações e testes de imagem. A frequência da placa pode variar. Os números valem para este terreno e este computador.
- Rode `cargo run --release -- medir PASTA` em [505a38c](https://github.com/wetriednaming/voxel/commit/505a38cc79430a149572feded6597a2184fbb683) para o [antes](antes.csv) e em [baf36a5](https://github.com/wetriednaming/voxel/commit/baf36a5562abaecf53cfbb8f2a8c33574da4bce5) para o [depois](depois.csv). Cada linha reúne cinco voltas de 150 quadros, depois de 30 de aquecimento em cada volta. Os tempos vêm da placa, sem a apresentação na janela.
- As vistas fixas estão em [tempos.rs](../../../../src/medicao/tempos.rs). O topo usa olhos em `[-4.5, 10.62, -52.5]` e giro `[297, -3]`. A rocha usa `[-10.5, 0.62, -27.5]` e `[185, 5]`. As seis vistas que já andavam continuam com o mesmo caminho.
- Em cópias temporárias, comparei os bytes RGB de 281 pares de imagens. Foram 33 pares em 1080p, oito em 4K com os dois terrenos e 240 em 640 × 360 variando câmera, hora, vento e pose. **Nenhum dos 190.080.000 pixels mudou.** Conferi os 18 módulos de shader de cada executável contra compilações separadas.

O teste de imagens e os roteiros extras foram temporários. A comparação do topo com a rocha faz parte da bancada do jogo.
