# Relatório técnico: engenharia, gráficos e desempenho de um jogo voxel original

**Autora:** Claire, We Tried Naming (WTN)
**Data:** 29 de dezembro de 2026
**Versão:** 1.0
**Situação:** parecer independente. Nada aqui é decisão aprovada.

Este relatório complementa o primeiro documento, "Jogo voxel: a ideia e o que falta decidir". Aquele texto continua valendo para a concepção do produto. Este trata só de engenharia.

## Sumário

Para uma leitura curta: seções 1, 2.6 e 15.

- [1. Resumo executivo](#1-resumo-executivo)
- [2. Compreensão dos objetivos técnicos](#2-compreensão-dos-objetivos-técnicos)
- [3. Fundamentação teórica](#3-fundamentação-teórica)
- [4. Estado das tecnologias existentes](#4-estado-das-tecnologias-existentes)
- [5. Análise das linguagens](#5-análise-das-linguagens)
- [6. Análise das engines e APIs gráficas](#6-análise-das-engines-e-apis-gráficas)
- [7. Representação e renderização voxel](#7-representação-e-renderização-voxel)
- [8. Arquitetura, concorrência e simulação](#8-arquitetura-concorrência-e-simulação)
- [9. Persistência, multiplayer e extensibilidade](#9-persistência-multiplayer-e-extensibilidade)
- [10. Estudos de implementações existentes](#10-estudos-de-implementações-existentes)
- [11. Alternativas arquiteturais e trade-offs](#11-alternativas-arquiteturais-e-trade-offs)
- [12. Principais riscos técnicos](#12-principais-riscos-técnicos)
- [13. Hipóteses que merecem experimentação](#13-hipóteses-que-merecem-experimentação)
- [14. Programa de experimentos e benchmarks](#14-programa-de-experimentos-e-benchmarks)
- [15. Recomendações fundamentadas](#15-recomendações-fundamentadas)
- [16. Questões que permanecem em aberto](#16-questões-que-permanecem-em-aberto)
- [17. Referências bibliográficas e técnicas](#17-referências-bibliográficas-e-técnicas)
- [Apêndice A. Minhas medições](#apêndice-a-minhas-medições)

## Como ler

Cada afirmação importante traz uma etiqueta que diz de onde ela vem.

| Etiqueta | O que significa |
|---|---|
| **[Fato]** | Fato verificado. Li na fonte primária ou no código, e o link está junto. |
| **[Terceiros]** | Resultado experimental publicado por outra pessoa. Vale para a carga e o hardware dela. |
| **[Medição]** | Medição minha, preliminar, feita em 29/12/2026. O método e os dados estão no Apêndice A. |
| **[Inferência]** | Conclusão técnica minha, tirada de fatos, medições ou contas. |
| **[Hipótese]** | Acho provável, mas não testei. |
| **[Proposta]** | Um desenho que sugiro para discussão. |
| **[Recomendação]** | Recomendação provisória, com o que me faria mudar de ideia. |
| **[Em aberto]** | Não há evidência suficiente para concluir. |

Frase sem etiqueta é explicação ou definição corrente da área.

**Sobre as minhas medições.** Rodei testes pequenos no computador em que esta sessão funciona: Ryzen 5 5600, RTX 4060 de 8 GB, 16 GB de RAM e Windows 11. Não sei se é o mesmo computador em que o Arthur mediu 1.000 a 2.000 FPS, e não presumo isso. Usei C# com .NET 10 e OpenGL 4.6, porque eram as ferramentas já instaladas. O mundo de teste é sintético. Esses números servem para comparar grandezas e descartar ideias ruins. Não servem para prometer FPS, nem para comparar linguagens ou APIs entre si.

**Sobre o código de terceiros.** Li repositórios públicos sem executar nem copiar nada. Cada link aponta para o commit lido. Não examinei a implementação do Voxy, porque a licença dele reserva todos os direitos. Do Vintage Story, li apenas a API e o módulo que a própria empresa publica.

---

## 1. Resumo executivo

### 1.1 Resposta curta

A ambição é viável em parte. Desenhar o terreno de uma cena equivalente em um terço do tempo parece possível. Isso não garante o mesmo ganho com sombras, água, entidades e interface, porque qualidade visual e FPS gastam o mesmo tempo de GPU. A conta está na seção 2.6.

O que mais pesa não é a linguagem nem a API gráfica. São quatro coisas:

1. não desenhar o que está escondido;
2. usar dados pequenos;
3. ter níveis de detalhe para o que está longe;
4. impedir que o trabalho de fundo atropele o quadro.

### 1.2 Cinco números que pesaram no meu parecer

| Achado | Números | Origem |
|---|---|---|
| Descartar na GPU os chunks escondidos foi, de longe, o maior ganho. | De 3,55 milhões para 0,13 milhão de faces desenhadas. A GPU caiu de 1,85 para 0,23 ms. | **[Medição]** raio de 768 blocos, câmera no chão |
| Dados compactos valem mais que truques de API. | A malha da mesma área ocupou 284 MiB com 32 bytes por vértice e 17,8 MiB com 8 bytes por face. | **[Medição]** |
| Uma única passada de sombra, sem otimização, custou várias vezes o terreno inteiro. | O terreno levou 0,14 a 0,23 ms. A sombra somou 0,76 a 1,08 ms. | **[Medição]** câmera no chão |
| Mais threads pioraram o jogo. | De 10 para 12 threads de malha: 13% mais chunks por segundo e 62% menos FPS médio. | **[Medição]** processador de 6 núcleos |
| Juntar faces vizinhas rende pouco quando há luz e sombra de canto. | 20% menos faces, com 50% mais tempo para construir a malha. | **[Medição]** |

### 1.3 Recomendações provisórias

| Tema | O que recomendo agora | Confiança | O que me faria mudar |
|---|---|---|---|
| Meta | Trocar "2 a 3 vezes mais FPS" por metas de tempo de quadro, estabilidade, distância e latência. Manter o FPS como um dos indicadores. | Alta | Nada técnico. É escolha do Arthur. |
| Estratégia | Núcleo voxel próprio sobre bibliotecas prontas. | Alta | Uma engine existente cumprir as metas do experimento E8 sem alterar o renderizador dela. |
| Linguagem | Rust em todo o núcleo. C++ é a alternativa séria. | Média | E1 mostrar perda de ponta a ponta que não some com ajuste, ou o ciclo de compilação atrapalhar o trabalho. |
| Rust + C++ | Usar bibliotecas em C e C++ pela interface C. Não escrever os dois. | Alta | Um subsistema nosso ganhar 15% ou mais no quadro, com interface grossa. |
| API gráfica | Vulkan, base 1.3, uma API só. | Média para alta | E3 mostrar que wgpu fica a menos de 10% e resolve a portabilidade. |
| Mundo | Chunks de 32³ com paleta de 1, 2, 4, 8 ou 16 bits, separados dos dados de desenho. | Média | E4 com blocos e edições reais. |
| Malha | 8 bytes por face, sem juntar faces perto do jogador, com descarte por oclusão na GPU. | Média para alta | E5 com conteúdo real. |
| Simulação | Servidor autoritativo desde o primeiro dia. O modo de um jogador usa o mesmo servidor, local. | Alta | Desistir de multiplayer. |
| Persistência | SQLite em modo WAL, numa thread só de disco. | Média | E11 mostrar pausas ou perda de dados. |
| Mods | Conteúdo em arquivos de dados e regras em ambiente isolado, no servidor. | Média | E13. |

### 1.4 Onde discordo

- **"Duas a três vezes mais FPS"** é um bom termômetro e um mau objetivo final. De 2.000 para 6.000 FPS, o jogador ganha 0,33 ms por quadro. Uma travada de 20 ms apaga esse ganho.
- **"Vulkan será mais rápido"** não se sustenta sozinho. Com o descarte feito na GPU, meu teste em OpenGL gastou só 6 a 9 microssegundos de CPU por quadro. O ganho do Vulkan está em outro lugar (seção 6.4).
- **"Rust e C++ juntos somam o melhor dos dois"** não tem evidência a favor no nosso caso, e tem custo permanente (seção 5.6).
- **"Juntar faces (greedy meshing) é essencial"** não aparece nos meus dados nem em dois dos projetos mais otimizados que li. Cubyz e Sodium não juntam faces.

### 1.5 O que eu faria primeiro

Cinco experimentos decidem quase tudo: medir a referência (E0), Rust contra C++ no mesmo núcleo de cálculo (E1), Vulkan contra wgpu e OpenGL (E3), estabilidade do quadro com o mundo carregando (E8) e queda de energia durante o salvamento (E11). O programa completo está na seção 14.

---

## 2. Compreensão dos objetivos técnicos

### 2.1 As ambições em termos que dá para medir

| Ambição | Tradução técnica | Como medir |
|---|---|---|
| Desempenho muito alto | Pouco tempo por quadro numa cena definida | Mediana do tempo de quadro, em ms |
| Estabilidade | Nenhum quadro muito pior que os outros, mesmo com o mundo carregando | p99, p99,9 e quadros acima de um limite |
| Qualidade visual | Tempo de GPU reservado para luz, sombra, água e distância | ms por passada de desenho |
| Mundos extensos e modificáveis | Pouca memória por área, muitos chunks por segundo e edição que aparece logo | Bytes por chunk, chunks por segundo, ms até a edição aparecer |
| Simulação | O tick termina no prazo com carga | p99 da duração do tick |
| Multiplayer | Pouca banda por jogador, custo baixo por jogador e resposta rápida | KB/s, ms de CPU por jogador, ms percebidos |
| Extensibilidade | Mods que não travam o jogo nem quebram a cada versão | Custo da fronteira e testes de compatibilidade |
| Eficiência | O mesmo resultado com menos energia e memória | Joules por quadro, RAM e VRAM |

### 2.2 O problema de medir a meta só em FPS

FPS é o inverso do tempo. Por isso, o mesmo múltiplo vale cada vez menos.

| De | Para | Tempo por quadro | Economia |
|---:|---:|---|---:|
| 1.000 FPS | 2.000 FPS | 1,000 → 0,500 ms | 0,500 ms |
| 1.000 FPS | 3.000 FPS | 1,000 → 0,333 ms | 0,667 ms |
| 2.000 FPS | 4.000 FPS | 0,500 → 0,250 ms | 0,250 ms |
| 2.000 FPS | 6.000 FPS | 0,500 → 0,167 ms | 0,333 ms |

Um monitor de 240 Hz troca a imagem a cada 4,17 ms. Acima disso, mais FPS ainda reduz a latência, porque o quadro mostrado usa uma entrada mais recente. Mas o ganho fica em frações de milissegundo.

FPS alto numa cena simples tem outra utilidade: mostra folga. Um jogo que gasta 0,2 ms no terreno tem espaço para gastar 3 ms em luz e ainda passar de 240 FPS.

### 2.3 A referência mudou este mês

A comparação com o Minecraft precisa de versão fixa, porque o alvo se moveu:

- **[Fato]** O Minecraft Java 26.2 trouxe Vulkan como opção experimental ([Mojang, 26.2][mc-262]).
- **[Fato]** Na versão 26.4, o Vulkan virou o padrão. O OpenGL ficou como reserva para quem não tem Vulkan 1.2. Os vértices do terreno passaram a ser lidos de um buffer de textura, e a transparência independente de ordem foi simplificada ([Mojang, 26.4][mc-264]).
- **[Fato]** A 26.4 saiu em dezembro de 2026 ([GamingOnLinux][gol-264]). O Sodium já tem versão para ela, a `mc26.4-0.9.4`, de 8/12/2026.

**[Inferência]** Um "2 a 3 vezes" medido contra uma versão antiga em OpenGL pode desaparecer contra a 26.4 com Sodium. A comparação honesta usa as duas: o jogo puro e o jogo com Sodium.

### 2.4 Metas reformuladas

**[Proposta]** Seis metas no lugar de uma. Os limites são um ponto de partida meu. O experimento E0 serve para calibrá-los.

| Meta | Cena | Critério inicial |
|---|---|---|
| A. Comparação direta | Cena equivalente à do Minecraft, mesma resolução e distância, sem sombra | Mediana de no máximo metade do tempo da referência, contra o jogo puro e contra o Sodium |
| B. Mundo maior | Mesmo tempo de quadro da referência | Pelo menos 4 vezes a área visível |
| C. Estabilidade | Voo a 60 blocos por segundo entrando em mundo novo | p99 até 4,2 ms e p99,9 até 8,3 ms (um e dois quadros de 240 Hz) |
| D. Modo bonito | Luz, sombra, água, céu e distância longa | Mediana até 4,2 ms na máquina de referência e 60 FPS estáveis em máquina de entrada |
| E. Edição | Quebrar ou colocar um bloco | Mudança visível em até 8,3 ms, localmente |
| F. Servidor | 100 jogadores espalhados, e 40 juntos em combate | p99 do tick em até metade do orçamento |

### 2.5 Premissas que questiono

| Premissa | Meu parecer |
|---|---|
| Mais FPS é igual a jogo melhor. | Vale até certo ponto. Depois, valem mais a estabilidade e a latência. |
| Qualidade excepcional e FPS máximo ao mesmo tempo. | São dois modos do mesmo jogo, não um modo só. No meu teste, uma sombra levou a cena de cerca de 4.600 para 740 FPS. |
| "Do zero" quer dizer escrever tudo. | "Do zero" deveria valer para o jogo, o mundo, o visual e o núcleo voxel. Escrever janela, áudio, compressão e banco de dados não nos diferencia. |
| O gargalo é a malha. | É só uma parte. No meu teste, ela foi cerca de um quinto do custo de um chunk novo. Gerar custou umas três vezes mais (seção 3.3). |
| Mais threads é igual a mais desempenho. | Só até encostar no número de núcleos livres. Depois, o quadro paga. |
| Uma escolha de linguagem define o desempenho. | O arranjo dos dados e o algoritmo definem mais. A linguagem pesa em segurança, ferramentas e manutenção. |

### 2.6 A ambição é viável?

Em parte. A conta começa pelo tempo disponível. Se a referência faz de 1.000 a 2.000 FPS, ela gasta de 1,0 a 0,5 ms por quadro. Ser de duas a três vezes mais rápido deixa de 0,50 a 0,17 ms para **tudo**: terreno, céu, água, entidades, interface e exibição.

**[Medição]** O que o terreno opaco gastou no meu teste, em 1080p, com todas as otimizações menos a junção de faces:

| Cena | GPU | Quadro completo, em média | Equivale a |
|---|---:|---:|---:|
| Tela vazia | 0,004 ms | 0,037 ms | 26.700 FPS |
| No chão, raio de 256 blocos | 0,142 ms | 0,164 ms | 6.110 FPS |
| No chão, raio de 768 | 0,229 ms | 0,219 ms | 4.560 FPS |
| 60 blocos acima, raio de 256 | 0,180 ms | 0,207 ms | 4.840 FPS |
| 60 blocos acima, raio de 768 | 0,906 ms | 0,944 ms | 1.060 FPS |
| No chão, raio de 768, com sombra | 1,309 ms | 1,355 ms | 740 FPS |

**[Inferência]** O que eu concluo:

- **Distância curta, sem sombra, cena parecida com a do Minecraft puro: possível.** O terreno cabe no limite, mas sobra pouco para o resto do jogo.
- **Vista do alto com raio longo: só com níveis de detalhe.**
- **Com sombra, água e luz elaborada: não.** Uma sombra simples já passa do orçamento sozinha. Nesse caso, a comparação justa é com o Minecraft usando sombras equivalentes, e não com o puro.

**Limites que nenhum código remove**

| Limite | Tamanho | Origem |
|---|---|---|
| Custo fixo do quadro | 0,037 ms sem desenhar nada e sem exibir na tela. A 6.000 FPS, isso já é 22% do quadro. | **[Medição]** |
| Pixels | De 1080p para 1440p são 78% mais pixels. A GPU gastou 37% a mais no chão e 14% a mais do alto. | **[Medição]** raio de 768 |
| Geometria | Do alto, com um quarto dos pixels, a GPU só economizou 18%. Ali, quem manda são os vértices. | **[Medição]** raio de 768 |
| Barramento | Enviar cerca de 1 MiB de malhas custou 0,27 ms de quadro. | **[Medição]** seção 3.8 |
| O que não é terreno | Se o terreno ocupar 60% do quadro, deixá-lo três vezes mais rápido acelera o quadro inteiro só 1,67 vez. | Conta de exemplo, com proporção inventada |

A última linha é a mais importante. Para o quadro inteiro ficar três vezes mais rápido, tudo precisa ser enxuto, e não só o terreno.

**Quem segura o quadro.** Nos meus casos otimizados, foi sempre a GPU. A CPU gastou de 7 a 9 µs para mandar os comandos do terreno. Um jogo de verdade tem mais trabalho ali: entidades, interface, som, eventos do sistema. A 4.000 FPS, a thread de desenho tem 0,25 ms para tudo isso. Por essa razão, ela não pode fazer mais nada.

### 2.7 Energia: a outra utilidade do desempenho

A 3.000 FPS num monitor de 240 Hz, a placa trabalha sem parar e só um quadro em cada doze aparece inteiro. O resto vira calor, ruído e bateria.

**[Proposta]**

- Limite de FPS ligado por padrão na taxa do monitor, com opção de liberar.
- Limite baixo em menus, na pausa e com a janela em segundo plano.
- Threads de fundo que dormem quando não há trabalho, sem ficar perguntando em laço.
- Medir **joules por quadro com o FPS travado**. Com FPS livre, qualquer versão usa a placa inteira, e a comparação não diz nada.

**[Inferência]** É aqui que o jogador comum sente a otimização. Um jogo que precisa de 0,2 ms por quadro e roda travado em 240 FPS ocupa a GPU 5% do tempo. Sobra máquina para notebook silencioso, transmissão ao vivo e hardware antigo.

Não medi energia. **[Em aberto]** O E0 e o E6 medem.

---

## 3. Fundamentação teórica

Esta seção junta as poucas ideias que sustentam o resto do relatório.

### 3.1 O quadro é uma corrida entre filas

CPU e GPU trabalham em paralelo. O tempo do quadro fica perto do maior dos dois, não da soma:

```
tempo do quadro ≈ máximo(CPU de simulação e desenho, GPU) + esperas
```

Acelerar o lado que não é o gargalo não muda nada. Se a GPU leva 0,9 ms e a CPU leva 0,1 ms, uma CPU dez vezes mais rápida dá o mesmo FPS. Por isso, toda medição precisa dizer quem estava esperando quem.

### 3.2 O custo cresce com a superfície, não com o volume

Quase todo bloco fica escondido. O que se desenha é a superfície, e ela cresce com o quadrado do raio de visão.

**[Inferência]** Projeção a partir das médias do meu mundo sintético: 9,3 KiB por chunk de 32³ e, por coluna de 32×32 blocos, 0,070 MiB de malha com 8 bytes por face, ou 1,11 MiB com 32 bytes por vértice.

| Raio (blocos) | Colunas | Chunks 32³ (altura 256) | Blocos na RAM | Malha, 8 B por face | Malha, 20 B por vértice | Malha, 32 B por vértice |
|---:|---:|---:|---:|---:|---:|---:|
| 256 | 201 | 1.608 | 15 MiB | 14 MiB | 139 MiB | 223 MiB |
| 512 | 804 | 6.434 | 58 MiB | 56 MiB | 558 MiB | 893 MiB |
| 1.024 | 3.217 | 25.736 | 233 MiB | 224 MiB | 2.232 MiB | 3.571 MiB |
| 2.048 | 12.868 | 102.944 | 933 MiB | 895 MiB | 8.927 MiB | 14.285 MiB |

Duas conclusões saem daí. O formato do dado decide a distância que cabe na placa de vídeo. E, a partir de certo raio, nenhum formato salva: é preciso reduzir o detalhe do que está longe.

### 3.3 Andar custa pouco por segundo, mas chega em rajadas

A quantidade de chunks novos cresce com o raio e com a velocidade: colunas novas por segundo ≈ 2 × raio × velocidade ÷ 32².

| Raio | Velocidade | Chunks novos por segundo | Parte de uma thread só para malha |
|---:|---:|---:|---:|
| 512 blocos | 20 blocos/s | 160 | 4% |
| 512 blocos | 60 blocos/s | 480 | 11% |
| 1.024 blocos | 60 blocos/s | 960 | 23% |

**[Medição]** Custo médio por chunk no meu mundo, com uma thread só: gerar levou de 0,58 a 0,73 ms, iluminar levou de 0,26 a 0,31 ms e construir a malha levou 0,23 ms, já com a cópia das bordas.

**[Inferência]** Voar a 60 blocos por segundo com raio de 512 pede de 0,5 a 0,6 de uma thread, e pouco mais da metade disso é geração. Já encher esse raio do zero são 6.434 chunks, ou de 7 a 8 segundos de trabalho de uma thread. Um gerador de verdade, com biomas e estruturas, deve custar bem mais que o meu. O problema então não é a vazão média. É a rajada inicial, a ordem em que os chunks chegam e o que acontece com o quadro enquanto isso.

### 3.4 Memória: o que cabe na cache é rápido

**[Medição]** Ler blocos ao acaso num mundo denso de 128 MiB custou 84 a 97 ns por leitura. No mesmo mundo guardado com paleta (18,6 MiB, chunks de 32³), custou 25 a 39 ns. A paleta exige uma conta a mais por leitura e mesmo assim ganhou. **[Inferência]** O motivo provável é que o mundo inteiro passou a caber nos 32 MB de cache L3.

Já em leituras vizinhas, como as de uma colisão, as duas formas empataram em cerca de 10 ns. A regra prática: compactar ajuda quando o acesso é espalhado, e não atrapalha quando é local.

### 3.5 Threads: contenção e coerência

A lei universal de escalabilidade descreve dois freios: a parte que só um faz por vez e o custo de manter todos de acordo ([Gunther, 2008][usl]). O segundo cresce com o quadrado do número de threads, então existe um ponto depois do qual adicionar threads reduz a vazão.

**[Medição]** Construindo malhas em 6 núcleos e 12 threads, os melhores arranjos ganharam de 5,3 a 5,8 vezes. Com uma trava global durante a tarefa inteira, o ganho foi zero em qualquer número de threads (0,95 a 0,99 vez). O meu gerador, que tem uma parte em sequência, ganhou só de 3,2 a 3,8 vezes.

### 3.6 A média e a mediana escondem o que se sente

Uso estas definições no relatório inteiro:

- **p50, p99 e p99,9:** o tempo de quadro que 50%, 99% e 99,9% dos quadros não passam.
- **1% low:** 1.000 dividido pela média, em ms, dos 1% de quadros mais lentos. **0,1% low** segue a mesma conta.

Outros programas calculam o "1% low" de outro jeito, então a definição precisa acompanhar o número.

**[Medição]** Um caso que me serviu de alerta: com 12 threads de malha ao fundo, a mediana do intervalo entre quadros visto pela CPU caiu de 0,230 para 0,008 ms. Parecia 28 vezes melhor. No mesmo teste, o FPS médio caiu de 4.510 para 1.709 e o p99 foi de 0,5 para 2,9 ms. A thread principal parava, a fila da GPU esvaziava e, na volta, vários quadros saíam em rajada. Quem olhasse só a mediana aprovaria uma piora.

### 3.7 Latência não é o inverso do FPS

O caminho do clique até a tela passa por entrada, simulação, desenho, fila da GPU e exibição. Deixar mais quadros na fila aumenta o FPS e também aumenta a espera. As duas coisas precisam ser medidas separadas.

**[Proposta]** Três cuidados baratos: no máximo dois quadros na fila, com opção de um; ler o mouse logo antes de montar a câmera; e, onde houver, usar as extensões de baixa latência do fabricante.

O PresentMon separa o tempo de quadro, o tempo de GPU, o atraso até a tela e o atraso do clique até a tela ([documentação][presentmon]).

### 3.8 Enviar dados à GPU também gasta o quadro

O barramento deste computador é PCIe 3.0 com 8 pistas, com limite teórico de 7,9 GB/s. Um MiB leva pelo menos 0,13 ms. **[Medição]** Enviar cerca de 1 MiB de malhas por quadro baixou o FPS médio de 4.510 para 2.038, o equivalente a 0,27 ms a mais por quadro. A 60 FPS isso some. A 4.000 FPS, é mais que o quadro inteiro.

---

## 4. Estado das tecnologias existentes

Retrato em 29 de dezembro de 2026. As versões vieram das páginas oficiais ou da API do GitHub no mesmo dia.

### 4.1 O que mudou há pouco e importa para nós

| Tecnologia | Situação | Por que importa |
|---|---|---|
| Vulkan | **[Fato]** O Roadmap 2026 e a extensão `descriptor_heap` saíram em janeiro de 2026 ([Khronos][kh-roadmap]). | Simplifica o acesso a recursos, mas ainda tem pouca cobertura em drivers. |
| Vulkan no macOS | **[Fato]** O driver KosmicKrisp passou nos testes de conformidade do Vulkan 1.4 em processadores Apple em setembro de 2026 ([LunarG][lunarg-kk]). Em novembro, o Khronos aposentou a iniciativa de portabilidade ([Khronos][kh-apple]). O MoltenVK segue para Mac com Intel e iOS. | Um caminho só, em Vulkan, passa a alcançar os Macs novos. |
| Ritmo de quadros | **[Fato]** `VK_EXT_present_timing` permite saber e pedir quando cada quadro aparece ([Khronos, dez. 2025][kh-present]). | Ajuda a meta de estabilidade. Cobertura ainda baixa. |
| wgpu | **[Fato]** Versão 31.0.1. Mesh shaders e ray tracing seguem experimentais ([recursos][wgpu-features]). O uso de várias filas está em aberto desde 2020 ([issue 1066][wgpu-1066]). | Boa portabilidade, com limites justamente no que queremos explorar. |
| Direct3D 12 | **[Fato]** Agility SDK 1.621.0, de dezembro de 2026 ([Microsoft][d3d-agility]). Nos work graphs, os nós que desenham malha ainda aparecem como proposta na especificação ([spec][d3d-wg]). | Forte no Windows, preso ao Windows. |
| OpenGL | **[Fato]** A especificação 4.6 tem data de maio de 2022 ([registro][gl-registry]) e a Apple descontinuou a API no macOS 10.14 ([Apple][apple-gl]). | Serve para testes. Não é base para muitos anos. |
| Rust | **[Fato]** Versão 1.101.0, de 24/12/2026 ([anúncio][rust-1101]). `std::simd` continua só na versão de testes ([documentação][rust-simd]). | Vetorização portátil depende de bibliotecas ou de código por processador. |
| C++26 | **[Fato]** O trabalho técnico foi reaberto e concluído de novo em novembro de 2026, depois de uma votação sem aprovação unânime. Ainda não foi publicado ([Herb Sutter][sutter]). | Não conte com C++26 completo nos compiladores agora. |
| Zig | **[Fato]** Na linha 0.17, a vetorização automática de laços do LLVM segue desligada, e as notas avisam sobre erros de compilação conhecidos ([notas da 0.17][zig-017]). | Atinge o tipo de laço que mais usamos. |
| .NET | **[Fato]** O .NET 10 tem suporte longo, até novembro de 2028 ([política][dotnet-policy]). O Native AOT não carrega código em tempo de execução ([documentação][dotnet-aot]). | Bom para ferramentas. Em mods, obriga a escolher entre AOT e carregamento dinâmico. |
| Godot e Bevy | **[Fato]** Godot 4.8 saiu em dezembro de 2026 e Bevy 0.20.1 em outubro. O próprio Bevy avisa sobre mudanças incompatíveis a cada três meses, mais ou menos ([Bevy][bevy-intro]). | Bevy inteiro como base traz manutenção frequente. |

### 4.2 O hardware do público

**[Fato]** Pesquisa da Steam de novembro de 2026 ([Valve][steam]): 93,6% usam Windows, 4,2% Linux e 2,3% macOS. As configurações mais comuns são 6 ou 8 núcleos físicos (56% somados), 16 GB de RAM (41%), 8 GB de VRAM (35%) e tela de 1080p (50%). AVX2 aparece em 95% das máquinas. Alguns itens variaram de 8 a 9 pontos em um mês, então trate os valores como aproximados.

**[Fato]** Recursos de Vulkan nos relatórios de Windows enviados ao gpuinfo, atualizado em 29/12/2026 ([extensões][gpuinfo-ext], [recursos 1.2][gpuinfo-12], [recursos 1.0][gpuinfo-10]):

| Recurso | Cobertura | Uso que eu faria |
|---|---:|---|
| `drawIndirectCount` | 98,6% | Base |
| `bufferDeviceAddress` | 98,3% | Base |
| `multiDrawIndirect` | 97,9% | Base |
| `VK_EXT_memory_budget` | 89,7% | Base, com reserva |
| `synchronization2` | 85,6% | Base |
| `dynamic_rendering` | 80,0% | Base |
| `VK_EXT_mesh_shader` | 48,6% | Opcional |
| `ray_query` | 46,4% | Opcional |
| `VK_NV_low_latency2` | 36,3% | Opcional |
| `VK_EXT_descriptor_heap` | 29,7% | Observar |
| `VK_EXT_present_timing` | 23,2% | Opcional |

Esses percentuais contam modelos relatados, não jogadores. Placas antigas pesam mais ali do que no público real.

**[Inferência]** Uma base em Vulkan 1.3 é razoável. Mesh shaders, não: metade dos modelos relatados ficaria de fora.

### 4.3 Bibliotecas que considero maduras

**[Fato]** Versões e licenças conferidas nos repositórios oficiais em 29/12/2026. Pela minha leitura, todas permitem uso em jogo comercial fechado, com aviso de autoria quando a licença pede.

| Função | Candidatas | Versão vista | Licença |
|---|---|---|---|
| Janela e entrada | [SDL3][l-sdl], [winit][l-winit] | SDL 3.4.22 | Zlib; Apache-2.0 |
| Vulkan em Rust | [ash][l-ash] | | MIT ou Apache-2.0 |
| Memória de GPU | [Vulkan Memory Allocator][l-vma], [OffsetAllocator][l-offset] | VMA 3.5.0 | MIT; MIT |
| Linguagem de shader | [Slang][l-slang], GLSL | Slang 2026.24.2 | Apache-2.0 com exceção LLVM |
| Compressão | [zstd][l-zstd], [LZ4][l-lz4] | zstd 1.6.0 | BSD; BSD (só a pasta `lib`) |
| Banco local | [SQLite][l-sqlite] | 3.51.2 (a que testei) | Domínio público |
| Física de corpos | [Jolt][l-jolt] (C++), [Rapier][l-rapier] e [Parry][l-parry] (Rust) | Jolt 5.7.0, Parry 0.31.1 | MIT; Apache-2.0 |
| Rede | [quinn][l-quinn] (QUIC em Rust), [GameNetworkingSockets][l-gns] | quinn-proto 0.11.19, GNS 1.6.1 | MIT ou Apache-2.0; BSD |
| Mods | [Wasmtime][l-wasmtime], [Luau][l-luau] | Wasmtime 52.0.1, Luau 0.751 | Apache-2.0; MIT |
| Ruído | [FastNoise2][l-fn2] | 1.1.1 | MIT |
| Medição | [Tracy][l-tracy], [RenderDoc][l-renderdoc] | Tracy 0.15.1 | BSD; MIT |

O OffsetAllocator não recebe mudanças desde abril de 2024. É pequeno o bastante para ser mantido por nós, se for preciso.

---

## 5. Análise das linguagens

### 5.1 O que a linguagem decide

A linguagem não decide o algoritmo, o arranjo dos dados nem o custo da GPU. Ela decide quatro coisas que duram anos: quais erros o compilador barra, quanto controle temos sobre a memória, quanto custa usar bibliotecas prontas e quanto tempo se perde esperando compilar e depurar.

Também lembro que o projeto já terá três linguagens de qualquer jeito: a do núcleo, a dos shaders e a dos mods. Uma quarta precisa se pagar.

### 5.2 Comparação

| Critério | Rust | C++ | Zig 0.17 | C# e .NET 10 |
|---|---|---|---|---|
| Desempenho equivalente | Perto de C quando o código ajuda o compilador | Referência | Perto de C em tese, hoje sem vetorização automática | Bom em laços numéricos; exige evitar alocação |
| Código de máquina | LLVM | LLVM, GCC ou MSVC | LLVM | JIT ou AOT da Microsoft |
| Controle de memória | Total, com posse conferida | Total | Total, com alocador explícito | Alto com `struct` e memória nativa; o coletor continua lá |
| Segurança de memória | Conferida fora de `unsafe` | Depende de disciplina e ferramentas | Parcial | Conferida |
| Concorrência | Corrida de dados barrada na compilação | Depende de disciplina e ferramentas | Depende de disciplina | Corrida de dados possível, sem corromper memória gerenciada |
| SIMD | Funções por processador; versão portátil só na de testes | Funções por processador e bibliotecas; [`std::simd`][cpp-simd] chega no C++26 | Vetores na linguagem | Vetores portáteis estáveis |
| Bibliotecas nativas | C direto; C++ por ferramentas | Direto | C direto | C por P/Invoke |
| APIs gráficas | ash e wgpu | Todas, oficiais | Vulkan pela interface C | Bibliotecas de terceiros |
| Depuração | Média no Windows | A melhor | Fraca | Muito boa |
| Compilação e pacotes | Cargo, simples, porém lento para compilar | CMake com vcpkg ou Conan; mais trabalho | Simples, muda entre versões | Simples |
| Ecossistema para jogos | Bom, com muita coisa antes da 1.0 | O maior | Pequeno | Médio |
| Portabilidade | Ótima em desktop | A maior | Boa em desktop | Boa em desktop |
| Prazo longo | Edições que mantêm compatibilidade | Décadas de compatibilidade | Ainda quebra entre versões | Versões longas de três anos |

Não verifiquei o suporte de cada linguagem em consoles, porque essas ferramentas ficam sob contrato de sigilo. Se console virar plano, isso precisa entrar na decisão. **[Em aberto]**

### 5.3 Desempenho: o que as evidências dizem

- **[Terceiros]** Um estudo de 2022 comparou programas equivalentes. Rust levou em média 1,77 vez o tempo de C. No grupo em que cada linguagem usava seu próprio estilo, a diferença caiu para 1,35. As checagens de limite explicaram 52,7% do excesso no grupo de algoritmos ([ASE 2022][ase22]). Parte dos testes também ligava a checagem de estouro de inteiros, que a compilação final padrão desliga.
- **[Terceiros]** Um estudo de novembro de 2026 achou, em 8 de 12 programas, ao menos uma versão em Rust a menos de 10% de C ou mais rápida ([arXiv 2611.33490][arx-ferro]).
- **[Terceiros]** Outro, de outubro de 2026, analisou C traduzido automaticamente para Rust. A tradução ficou mais lenta em 12 de 19 operações, em até 62,2%. Depois de ajustes guiados por medição, 18 de 41 operações passaram o C original ([arXiv 2610.23044][arx-crust]).

**[Inferência]** Os três apontam para o mesmo lugar. A diferença existe, mora em laços específicos e costuma ceder quando alguém mede e ajusta. Nenhum deles testou malha, luz ou geração de voxels, então nenhum prova nada sobre o nosso caso.

**[Hipótese]** Nossos laços centrais favorecem Rust. O tamanho do chunk é fixo e potência de dois, o que permite ao compilador remover checagens de limite. O laço da malha binária trabalha com inteiros de 32 ou 64 bits, e não com vetores. O E1 existe para testar isso.

### 5.4 Segurança de memória

- **[Terceiros]** No Android, falhas de memória ficaram abaixo de 20% das vulnerabilidades em 2025. O código em Rust teve densidade dessas falhas cerca de mil vezes menor que a de C e C++, quatro vezes menos reversões e 25% menos tempo de revisão ([Google, 2025][android-2025]).
- **[Terceiros]** C++ também melhora. A biblioteca padrão reforçada custou em média 0,30% de desempenho nos serviços do Google e reduziu em 30% as falhas de segmentação ([Google, 2024][hardened]).

São dados de uma empresa enorme, com muitos fatores misturados. Não provam que nós teríamos o mesmo ganho.

**[Inferência]** Mesmo assim, o argumento pesa para nós por três motivos. Um servidor com mods e jogadores desconhecidos processa dados hostis. O mundo é lido por muitas threads enquanto muda. E uma equipe pequena, com código escrito com ajuda de IA e pouca gente para revisar, ganha muito quando o compilador recusa classes inteiras de erro.

Há um limite que não pode ser esquecido: nenhuma linguagem protege contra uso errado da GPU. Um buffer liberado cedo demais ou uma barreira faltando passa pelo compilador de Rust do mesmo jeito.

### 5.5 Ferramentas e tempo de trabalho

- **[Terceiros]** Numa pesquisa oficial de 2026, pouco mais de 46% dos participantes disseram usar depurador em Rust ([Rust, 2026][rust-debug]). É sinal de que a experiência ainda fica atrás.
- **[Terceiros]** Entre os que largaram Rust e responderam à pesquisa de 2025, cerca de 45% citaram o tempo de compilação como um dos motivos ([Rust, 2025][rust-compile]).

**[Inferência]** O maior risco de Rust para nós é o ciclo de editar, compilar e ver. Por isso o E1 mede também esse tempo, e não só a velocidade do resultado.

### 5.6 A arquitetura híbrida Rust + C++

A pergunta certa não é "dá para misturar?". Dá. A pergunta é o que a mistura compra.

**Regras que a fronteira impõe**

| Tema | O que acontece | Regra que eu adotaria |
|---|---|---|
| ABI | **[Fato]** O leiaute padrão de Rust não dá garantias fora do que está documentado; o leiaute C existe para isso ([referência][rust-layout]). O padrão de C++ não define uma ABI comum, e a própria Microsoft lista condições para misturar versões do seu compilador ([Microsoft][ms-abi]). | Só funções e estruturas C na fronteira, com número de versão. |
| Posse da memória | Cada lado tem seu alocador. | Quem aloca libera. O outro lado recebe ponteiro e tamanho, ou um identificador. |
| Cópias | Texto e listas têm formatos diferentes nos dois lados. | Trafegar blocos contíguos de números, sem conversão. |
| Erros | **[Fato]** Um pânico de Rust que atravessa uma fronteira comum aborta o processo. Uma exceção de C++ que entra por ela é comportamento indefinido ([Rustonomicon][nomicon-ffi]). | Capturar dos dois lados e devolver código de erro. |
| Otimização | **[Fato]** O compilador só otimiza através da fronteira se os dois lados usarem LLVM, com o mesmo modo ([rustc][rust-lto]). | Compilar o C++ com Clang, ou aceitar a chamada comum. |
| Testes | **[Fato]** O Miri, que procura comportamento indefinido em Rust, não executa chamadas externas ([Miri][miri]). | A parte com fronteira precisa de outros testes. |
| Ferramentas de ligação | **[Fato]** Há três principais (Crubit, cxx e Zngur), com lacunas em sobrecarga, herança e tempos de vida ([Rust Foundation, set. 2026][rust-interop]). | Não apostar nelas para uma interface rica. |

**Quanto custa uma chamada**

**[Medição]** Chamar uma função C a partir de C# custou de 1,6 a 2,7 ns. Uma função interna, não expandida, custou 1,4 ns. Não medi Rust com C++, mas a ordem de grandeza deve ser a mesma ou menor. O E2 confere.

**[Inferência]** Com isso, o que importa é a quantidade de chamadas:

- Uma chamada por bloco soma 52 a 89 µs por chunk de 32³. É de 23% a 40% do custo de construir a malha (225 µs, com a cópia da borda).
- Uma chamada por chunk desaparece na conta.
- Copiar 64 KiB, o tamanho de um chunk denso, levou de 1,5 a 4,0 µs, ou menos de 2% do custo da malha.

Então o preço do híbrido não está na chamada. Está em ter dois sistemas de compilação, dois conjuntos de testes, dois depuradores, duas formas de lidar com erro e um trecho `unsafe` permanente no meio.

**Onde uma segunda linguagem se justificaria**

| Subsistema | Argumento a favor de C++ | Meu parecer |
|---|---|---|
| Malha, luz e geração | "C++ é mais rápido" | Sem prova para o nosso caso. Fica em Rust até o E1 dizer o contrário. |
| Renderizador | Exemplos e kits em C++ | Vulkan tem interface C, e o Rust fala com ela direto. |
| Corpos rígidos | O Jolt é maduro e há [ligações em C][jolt] | Reusar pronto, se o jogo precisar de corpos rígidos. |
| Ruído com SIMD | O FastNoise2 já faz | Reusar pronto, um bloco por chamada, ou escrever o nosso. |
| Kits de fabricantes, como os de redução de latência | Só existem em C e C++ | Usar pela interface C. |
| Servidor | Nenhum | Rust. |

**Quando eu aceitaria escrever C++ nosso.** As quatro condições juntas:

1. ganho medido de 15% ou mais no quadro ou no custo do servidor, e não num teste isolado;
2. o ganho continua depois de ajustar a versão em Rust;
3. interface grossa, de até umas mil chamadas por quadro, o que custa cerca de 3 µs;
4. alguém assume a manutenção.

**[Recomendação]** Núcleo em uma linguagem só, com bibliotecas de C e C++ usadas pela interface C. Isso já é um híbrido, do tipo que se paga. Dividir o nosso próprio código entre Rust e C++ não traz benefício demonstrado.

### 5.7 Zig e C#

**Zig.** O Cubyz mostra que dá para fazer um jogo voxel sério nessa linguagem. Mas o momento é ruim para um projeto longo: a linguagem ainda muda entre versões e a vetorização está desligada. No próprio Cubyz, o cálculo dos níveis de detalhe usa uma versão sem SIMD no macOS, à espera do Zig 0.18 ([`chunk.zig:659`][cz-chunk-659]). Eu reveria a posição quando sair a versão 1.0.

**C#.** É a alternativa que mais merece respeito e que quase ninguém coloca na mesa. Minhas medições inteiras rodaram em C#, com laços numéricos sem alocação. O Vintage Story é um jogo voxel comercial em C#, com mods de verdade. Os contras são as pausas do coletor de lixo, que atingem justamente o p99,9, e a escolha entre Native AOT e mods carregados em tempo de execução. Se a prioridade virasse "chegar logo a um jogo com mods" em vez de "desempenho extremo", C# subiria para o primeiro lugar da minha lista.

### 5.8 Parecer sobre linguagem

**[Recomendação]** Rust no núcleo, no servidor e nas ferramentas. Confiança média.

C++ continua sendo a alternativa séria. Ele ganha em depuração, exemplos, kits de fabricantes e consoles. Eu mudaria para C++ se acontecesse qualquer uma destas coisas:

- o E1 mostrar mais de 10% de perda de ponta a ponta, depois de ajuste;
- a compilação incremental passar de 10 segundos no tamanho de projeto esperado;
- console virar requisito e o suporte a Rust não se confirmar.

---

## 6. Análise das engines e APIs gráficas

### 6.1 As estratégias

| Estratégia | O que ganhamos | O que perdemos | Parecer |
|---|---|---|---|
| 1. Engine existente (Unreal, Unity, Godot, Bevy) | Editor, áudio, interface, física e exportação prontos | Controle do quadro, do envio de malhas e da memória, que são o centro do nosso problema | Não como base do jogo final |
| 2. Plataforma voxel existente (Luanti, mods de outro jogo) | Mundo, rede e mods funcionando no primeiro dia | Identidade, formato do mundo e teto técnico são dos outros | Só como laboratório de regras de jogo |
| 3. Núcleo voxel próprio sobre bibliotecas prontas | Controle do que nos diferencia, sem reescrever o resto | Precisamos integrar e manter as peças | **Preferida** |
| 4. Engine própria completa | Controle total | Anos em janela, áudio, interface, importação e editor antes de haver jogo | Não |
| 5a. Híbrida: regras testadas numa plataforma pronta enquanto o núcleo cresce | Descobre cedo se o jogo diverte | Parte do trabalho é descartável | Útil se a dúvida for de jogabilidade |
| 5b. Híbrida: engine pronta como casca, com o nosso renderizador dentro | Interface e ferramentas prontas | Dois donos do quadro e da memória | Só se o E8 mostrar que cabe |

**Evidências que pesaram**

- **[Fato]** O Voxel Tools, módulo voxel do Godot, documenta os limites que encontrou por não controlar a engine. No Godot 4, destruir muitas malhas pequenas trava a thread principal. Criar colisores a partir de malhas custa de 3 a 5 vezes a construção da malha e também cai na thread principal ([documentação de desempenho][gv-perf]).
- **[Fato]** O Hytale passou cerca de três anos numa engine multiplataforma nova em C++. Em novembro de 2025, os fundadores a abandonaram e voltaram à antiga, em C# e Java. A nova ainda pedia uns dois anos até um acesso antecipado ([Hytale][hytale-saved]).
- **[Fato]** Licenças: Godot é MIT ([Godot][godot-lic]). Unreal cobra 5% do que passar de 1 milhão de dólares por produto ([Epic][ue-lic]). Unity tem plano gratuito com limite de receita ([Unity][unity-price]).

**[Inferência]** O caso Hytale ensina sobre ordem, e não sobre C++. Uma engine sem jogo dentro não tem como provar que está pronta. A estratégia 3 só funciona se cada etapa do núcleo já rodar dentro do jogo.

### 6.2 O que construir e o que reutilizar

| Construir | Por quê |
|---|---|
| Armazenamento do mundo | Define memória, velocidade, disco e rede |
| Malha, oclusão e níveis de detalhe | É o centro do desempenho |
| Caminho de desenho do terreno | Depende do nosso formato |
| Agenda de tarefas e carregamento | É o centro da estabilidade |
| Etapas de geração do mundo | É parte da identidade |
| Simulação, regras e protocolo de chunks | É o jogo |
| Interface de mods | É a promessa que fazemos à comunidade |

| Reutilizar | Candidatas |
|---|---|
| Janela, teclado, mouse e controle | SDL3 ou winit |
| Alocador de memória de GPU | Vulkan Memory Allocator |
| Compilador de shader | Slang |
| Banco local e compressão | SQLite, zstd |
| Transporte de rede | QUIC, com quinn |
| Corpos rígidos, se precisar | Jolt ou Rapier |
| Execução isolada de mods | Wasmtime ou Luau |
| Medição | Tracy e RenderDoc |

A interface do jogo é o item que mais costuma ser subestimado. Inventário, texto, acessibilidade e idiomas dão muito trabalho, e eu não tenho uma candidata que me convença. **[Em aberto]**

### 6.3 As APIs, lado a lado

| Critério | Vulkan 1.3+ | Direct3D 12 | Metal | OpenGL 4.6 | wgpu 31 | SDL3 GPU |
|---|---|---|---|---|---|---|
| Custo de CPU por chamada | Baixo | Baixo | Baixo | Depende do driver | Baixo, mais validação | Baixo |
| Controle de recursos | Total | Total | Alto | Pequeno | Médio | Médio |
| Memória de GPU | Manual | Manual | Manual ou automática | Do driver | Automática | Automática |
| Sincronização | Manual | Manual | Manual ou automática | Automática | Automática | Automática |
| Gravar comandos em várias threads | Sim | Sim | Sim | Não na prática | Sim | Sim |
| Filas separadas | Sim | Sim | Sim | Não | Uma só | Não expõe |
| Desenho indireto com contagem vinda da GPU | Sim | Sim | Por outro mecanismo | Sim | Só em Vulkan e D3D12 | Indireto simples |
| Mesh shader | Extensão | Sim | Sim | Só extensão de fabricante | Experimental | Sem planos próximos |
| Controle do ritmo de exibição | Extensões novas | Sim | Sim | Fraco | Parcial | Parcial |
| Maturidade dos drivers | Boa em Windows e Linux, recente no Mac | Boa | Boa | Antiga e desigual entre fabricantes | A da API de baixo | A da API de baixo |
| Windows | Sim | Sim | Não | Sim | Sim | Sim |
| Linux | Sim | Só por tradução | Não | Sim | Sim | Sim |
| macOS | Por KosmicKrisp ou MoltenVK | Não | Sim | Descontinuado | Sim | Sim |
| Ferramentas | RenderDoc, Nsight, Radeon GPU Profiler, camadas de validação | PIX, Nsight | Xcode | RenderDoc, Nsight | As da API de baixo | As da API de baixo |

Fontes dos pontos menos óbvios:

- **[Inferência]** Maturidade dos drivers é leitura minha, a partir dos indícios da seção 6.5. Não achei um levantamento público que a meça.
- **[Fato]** SDL3 GPU: tem desenho indireto e não tem planos próximos de mesh shaders ([documentação][sdl-gpu]).
- **[Fato]** wgpu: a contagem vinda da GPU é um recurso opcional ([recursos][wgpu-features]). Ele valida os desenhos indiretos com um shader próprio, para manter a segurança, e a validação da versão com contagem ainda está em aberto ([issue 11379][wgpu-11379]). No Metal, listas de 512 desenhos ou mais passaram a usar comandos gerados na GPU ([mudanças][wgpu-changelog]).

### 6.4 Onde o Vulkan traz ganho que dá para medir

O argumento comum é "menos custo por chamada de desenho". No nosso desenho, esse argumento quase some.

**[Medição]** Em OpenGL, a partir de C#, com 9.828 chunks na cena:

| Quem escolhe os chunks | CPU por quadro | GPU por quadro |
|---|---:|---:|
| CPU, com uma chamada por chunk | 0,191 ms | 3,127 ms |
| CPU, com uma chamada múltipla | 0,125 ms | 3,129 ms |
| GPU, com compute shader | 0,007 ms | 2,540 ms (formato menor) |

Quando a GPU escolhe o que desenhar, a CPU emite poucas chamadas, seja qual for a API. O ganho do Vulkan precisa vir de outros lugares:

| Situação | Por que o Vulkan ajudaria | Evidência hoje |
|---|---|---|
| Mundo carregando enquanto se joga | Fila de transferência separada, que envia malhas sem ocupar a fila de desenho | **[Fato]** A AMD recomenda a fila de cópia para mover dados pelo PCIe ([guia RDNA][amd-guide]) e a indica para carregamento diluído em alguns quadros ([GDC 2017][amd-gdc17]). Falta medir no nosso caso: E8. |
| Travadas ao ver um material novo | Criação antecipada e em paralelo dos programas de GPU, com cache | **[Fato]** Recomendação da NVIDIA ([Vulkan dos and don'ts][nv-vk]). |
| Ritmo e latência | Controle de quantos quadros esperam e de quando aparecem | **[Hipótese]** Deve melhorar o p99,9 e o tempo entre clique e tela. E3 mede. |
| Memória perto do limite | Orçamento consultável e alocação própria, sem surpresa do sistema | **[Fato]** A NVIDIA liga estourar o orçamento a travadas ([mesma fonte][nv-vk]). |
| Oclusão, luz e detalhe calculados na GPU | Fila de compute em paralelo com o desenho | **[Hipótese]** Depende da placa. A NVIDIA desaconselha certas sobreposições em placas antigas. |
| Muitos anos de vida | Padrão ativo, com um caminho para Windows, Linux e Mac | **[Fato]** Seção 4.1. |

**Onde o Vulkan não ajuda.** Se a GPU está ocupada transformando vértices e pintando pixels, a mesma cena com os mesmos shaders custa quase o mesmo em qualquer API. Trocar de API também não conserta malha grande, falta de oclusão ou dados ruins.

### 6.5 Complexidade e risco são coisas diferentes

A complexidade do Vulkan é custo de desenvolvimento. O Arthur já disse que aceita, e eu não a uso como argumento contra. Estes são os riscos que continuam depois do aprendizado:

- **Erros de sincronização que só aparecem na placa dos outros.** Reduz-se com camadas de validação ligadas sempre e testes em mais de um fabricante.
- **Defeitos de driver.** **[Fato]** O projeto niagara lista 33 defeitos encontrados em drivers, camadas de validação e ferramentas de Vulkan, 30 deles já corrigidos ([README][ng-readme]). O OpenGL também tem os seus: o Sodium mantém desvios para defeitos de drivers da NVIDIA, da Intel e da AMD ([`Workarounds.java:65`][so-work]).
- **Extensões com cobertura baixa.** Cada caminho opcional dobra os testes. Por isso, poucos e bem escolhidos.
- **Desenho comandado pela GPU é difícil de depurar.** Quando um chunk some, o erro está num buffer, e não numa linha de código. É preciso criar desde cedo um modo de comparação que desenha tudo pela CPU.

### 6.6 Parecer sobre API

**[Recomendação]** Vulkan como única API, com esta base: Vulkan 1.3 com `dynamicRendering` e `synchronization2`, mais `drawIndirectCount`, `bufferDeviceAddress`, `descriptorIndexing` e semáforos de linha do tempo. No Mac com processador Apple, KosmicKrisp. Mesh shaders, `descriptor_heap`, `present_timing` e redução de latência entram como opcionais, depois.

Eu não escreveria uma camada para trocar de API. Ela custa caro, esconde o que queremos controlar e nivela por baixo. No lugar dela, uma divisão por função: "desenhar terreno", "desenhar entidades", "enviar malhas".

**wgpu é a segunda opção, e é boa.** Ele cuida de sincronização e memória e já roda em tudo. As perdas estão exatamente no nosso caminho principal: fila única e validação dos desenhos indiretos. Se o E3 mostrar menos de 10% de diferença no quadro e no p99,9, a economia de trabalho compensa e eu mudaria de lado.

---

## 7. Representação e renderização voxel

### 7.1 Guardar o mundo e desenhar o mundo são problemas diferentes

O armazenamento precisa ser pequeno, fácil de editar e seguro para muitas threads lerem. O desenho precisa de listas compactas que a GPU percorra em sequência. Um formato só para os dois é ruim nos dois.

```mermaid
flowchart LR
  B["Blocos<br/>paleta e bits<br/>(fonte da verdade)"] --> L["Luz"]
  B --> M["Malha próxima<br/>8 bytes por face"]
  L --> M
  B --> V["Visibilidade<br/>entre lados do chunk"]
  B --> C["Colisão e seleção"]
  B --> N["Níveis de detalhe"]
  N --> MD["Malha distante"]
  B --> S["Disco"]
  B --> R["Rede"]
```

**[Proposta]** Tudo à direita dos blocos é derivado. Pode ser jogado fora e refeito. Essa regra simplifica salvamento, correção de defeitos e troca de técnica de desenho no futuro.

### 7.2 O que cada carga pede do armazenamento

| Carga | Como acessa | O que ela pede |
|---|---|---|
| Regras e IA | Poucos blocos em muitos chunks | Caber na cache |
| Colisão e seleção | Blocos vizinhos | Conta simples por leitura |
| Malha | O chunk inteiro e uma borda, uma vez | Desempacotar em bloco |
| Luz | Busca em largura, com leitura e escrita | Vizinhança barata e luz separada dos blocos |
| Geração | Escreve o chunk inteiro | Montar em formato denso e compactar no fim |
| Edição do jogador | Um ou poucos blocos | Não parar quem está lendo |
| Explosão ou ferramenta | Milhares de blocos | Aplicar em lote e compactar uma vez |
| Simulação | Poucos blocos ativos | Lista de ativos, sem varrer o chunk |
| Disco e rede | O chunk inteiro, em sequência | Formato pequeno, com versão |

### 7.3 Estruturas comparadas

**[Medição]** Chunks de 32³, mundo sintético de 512×256×512 blocos, leituras e escritas em uma thread:

| Estrutura | Bytes por bloco | Pior caso (256 tipos ao acaso) | Leitura espalhada | Desempacotar, por bloco | Escrita, regime | Bytes por bloco após 200 mil edições |
|---|---:|---:|---:|---:|---:|---:|
| Densa, 16 bits | 2,00 | 2,00 | 86 ns | 0,06 ns | 9 ns | 2,00 |
| Paleta, bits em potência de dois | 0,29 | 1,02 | 25 ns | 0,31 ns | 54 ns | 0,68 |
| Paleta, bits exatos | 0,27 | 1,02 | 22 ns | 0,84 ns | 44 ns | 0,49 |
| RLE por coluna | 0,37 | 4,05 | 54 ns | 1,76 ns | 1.706 ns | 0,39 |
| Octree com ponteiros | 0,53 | 4,57 | 43 ns | 1,32 ns | 134 ns | 0,69 |

O que eu leio nessa tabela:

- **A paleta ganha no conjunto.** Ocupa sete vezes menos que a densa e lê mais rápido em mundo grande.
- **Bits em potência de dois valem a pena.** Gastam 9% mais memória que os bits exatos e desempacotam 2,7 vezes mais rápido, porque nenhum valor fica dividido entre duas palavras.
- **RLE não serve para dados que mudam.** Uma escrita custa 1,7 µs, e o pior caso ocupa o dobro da forma densa.
- **A octree não compensou.** Neste mundo, ficou maior que a paleta e mais lenta de ler.
- **A paleta tem dois pontos fracos.** Quando faltam bits, o chunk inteiro é recodificado: as primeiras 200 mil escritas custaram em média 1,1 µs cada. E edições espalhadas incham a memória, de 0,29 para 0,68 byte por bloco. É preciso aplicar edições em lote e recompactar em segundo plano.

**Onde cada estrutura se encaixa**

| Estrutura | Mundo que muda | Desenho | Uso que eu faria |
|---|---|---|---|
| Densa | Funciona, gasta memória | Não | Área de trabalho para gerar, iluminar e montar malha |
| Paleta com bits | Boa | Não direto | Armazenamento principal |
| RLE | Ruim | Não | Disco e camadas distantes que quase não mudam |
| Octree | Média | Raios | Não no começo |
| SVO e SVDAG | Ruim: editar exige refazer o caminho e o compartilhamento | Raios, com pouquíssima memória | Pesquisa, para o que está longe |
| HashDAG | Possível, com coleta de lixo própria | Raios | Pesquisa |
| Tijolos ou árvore de 4³ | Boa | Raios | Pesquisa, para sombra e luz |

- **[Fato]** O SVDAG nasceu para cenas estáticas enormes ([Kämpe e outros, 2013][svdag]).
- **[Terceiros]** O HashDAG permite editar, com a edição na CPU e o desenho na GPU. O custo é um traçado de raios 1,5 a 2 vezes mais lento por causa da memória virtual. A coleta de lixo, ainda sem otimização, levou 25 s numa cena de (64k)³ ([Careil e outros, 2020][hashdag]).
- **[Fato]** O Aokana não permite mudar voxels durante o jogo. Os autores sugerem malha perto e SVDAG longe para quem precisa disso ([Fang e outros, 2025][aokana]).

### 7.4 Tamanho do chunk

| | 16³ | 32³ | 64³ |
|---|---:|---:|---:|
| Blocos extras copiados na borda para montar a malha | +42% | +20% | +10% |
| Chunks com um só tipo de bloco **[Medição]** | 51% | 46% | 37% |
| Bytes por bloco com paleta em potência de dois **[Medição]** | 0,24 | 0,29 | 0,56 |
| Volume a refazer depois de uma edição | 1/8 | 1 | 8 |
| Chunks num raio de 512 blocos, altura 256 | 51.472 | 6.434 | 804 |
| Quem usa | Luanti, seções do Sodium | Cubyz, Vintage Story | Malha binária em C++ (62 úteis) |

**[Recomendação]** 32³. Além do equilíbrio da tabela, há um encaixe que me agrada: com 1, 2, 4, 8 e 16 bits, o conteúdo de um chunk ocupa exatamente 4, 8, 16, 32 e 64 KiB. São cinco tamanhos fixos, múltiplos da página de memória. Dá para usar um alocador simples por tamanho, sem fragmentação. E uma linha de 32 blocos cabe num inteiro de 32 bits, o que acelera a malha.

**[Proposta]** As áreas de trabalho de geração, luz e malha pertencem a cada thread e são reaproveitadas. Depois do aquecimento, montar um chunk não deveria pedir memória nenhuma ao sistema. Um contador de alocações nos testes automáticos garante isso.

### 7.5 AoS, SoA e canais

- **[Fato]** O Luanti guarda cada bloco como uma estrutura de 4 bytes, com tipo e dois parâmetros ([`mapnode.h:114`][lu-mapnode]). É simples, mas quem lê só o tipo carrega o resto junto, e a paleta fica menos eficaz.
- **[Fato]** O Cubyz guarda a luz numa paleta separada da dos blocos ([`lighting.zig:47`][cz-light]). O Vintage Story mantém os fluidos numa camada própria ([`IWorldChunk.cs`][vs-chunk]).

**[Proposta]** Separar em canais: tipo do bloco, fluido, luz e dados extras (baú, placa), estes num mapa esparso. Cada canal tem sua própria paleta. Um chunk sem fluido não paga nada por fluidos.

### 7.6 Ler enquanto alguém escreve

Há três caminhos usados em projetos reais:

1. **Trocar o ponteiro.** O escritor monta uma versão nova e publica com uma troca atômica. A antiga é liberada depois que os leitores saem. **[Fato]** O Cubyz faz isso ([`utils.zig:1119`][cz-palette]).
2. **Uma trava de leitura por chunk.** **[Fato]** O Voxel Tools usou isso e abandonou. Atualizar uma malha exigia 27 travas em ordem fixa, e cada uma ocupava 244 bytes no Windows ([documentação][gv-perf]).
3. **Uma trava por região do espaço.** **[Fato]** É a solução atual do Voxel Tools, desde junho de 2023 (mesma fonte).

**[Medição]** Um resultado me contrariou. Sem escritores, 27 travas de leitura por malha escalaram tão bem quanto nenhuma (5,8 contra 5,4 vezes em 12 threads). O que destruiu o ganho foi segurar uma trava global durante a tarefa inteira.

**[Inferência]** A trava em si não é o inimigo. O inimigo é segurar qualquer trava enquanto se trabalha. Copiar a vizinhança leva 31 µs em média. Depois disso, a tarefa não precisa de mais ninguém.

**[Recomendação]** Trocar o ponteiro, por simplicidade para o leitor. Falta testar com escritores ativos (E6).

### 7.7 Coordenadas e precisão

Um `f32` tem 24 bits de precisão. O passo entre dois valores cresce com a distância da origem:

| Distância da origem | Menor passo em `f32` |
|---:|---:|
| 16.384 blocos | 0,002 bloco |
| 131.072 blocos | 0,016 bloco |
| 1.048.576 blocos | 0,125 bloco |
| 8.388.608 blocos | 1 bloco |

A um milhão de blocos, o jogador já se moveria aos pulos de um oitavo de bloco.

**[Proposta]**

- Bloco: inteiro de 32 bits por eixo.
- Chunk: chave de 64 bits, com 24 bits para X, 16 para Y e 24 para Z. Isso dá ±268 milhões de blocos na horizontal e ±1 milhão na vertical.
- Entidade: posição em `f64` na simulação, ou chunk inteiro mais deslocamento em `f32`.
- GPU: tudo relativo à câmera, em `f32`.

Essa conta precisa ser feita no começo. **[Fato]** O Vintage Story avisa no próprio código que mudar o tamanho máximo do mundo pode quebrar os mundos existentes ([`GlobalConstants.cs`][vs-const]).

**Regiões modificadas pelo jogador.** Na memória, uma região editada não precisa de estrutura especial: a paleta absorve a mudança. A diferença aparece no disco, porque só o que mudou precisa ser salvo. Trato disso na seção 9.2.

### 7.8 Construir a malha

As opções, da mais simples à mais elaborada:

- **Só faces visíveis:** olha cada bloco e seus seis vizinhos.
- **Faces visíveis com bits:** trata uma linha de 32 blocos como um inteiro e acha as faces com deslocamento e máscara.
- **Junção gulosa (greedy):** junta faces vizinhas iguais em retângulos maiores.
- **Junção gulosa com bits:** faz a junção com operações em inteiros.

**[Medição]** Chunks de 32³, tempo mediano por chunk, sem contar a cópia de 29 µs da borda:

| O que precisa ser igual para juntar | Faces por chunk | Redução | Bits, sem juntar | Guloso escalar | Guloso com bits |
|---|---:|---:|---:|---:|---:|
| Só o tipo do bloco | 886 | 2,41× | 105 µs | 247 µs | 133 µs |
| Tipo e sombra de canto | 1.592 | 1,34× | 128 µs | 269 µs | 187 µs |
| Tipo, sombra de canto e luz | 1.706 | 1,25× | 129 µs | 270 µs | 194 µs |
| Tipo, sombra de canto e luz suave | 1.728 | 1,23× | 195 µs | 350 µs | 272 µs |

Sem junção são 2.134 faces por chunk. A junção promete muito em exemplos lisos e entrega pouco quando a luz varia de um bloco para outro. O motivo é conhecido: só se podem juntar faces com o mesmo valor nos quatro cantos ([0 FPS, 2013][fps0-ao]).

**[Fato]** Os projetos seguem caminhos diferentes. Cubyz usa bits e não junta ([`chunk_meshing.zig:862`][cz-mesh]). Sodium percorre bloco a bloco e não junta ([`ChunkBuilderMeshingTask.java`][so-task]). Veloren junta e guarda a luz e a cor numa textura à parte ([`greedy.rs`][ve-greedy]). A malha binária em C++ de cgerikj retirou a sombra de canto na segunda versão ([README][bgm-readme]).

**[Recomendação]** Perto do jogador, faces com bits e sem junção. O formato já reserva espaço para largura e altura, então a junção pode entrar depois sem mudar o resto. Longe, onde a luz é mais simples, juntar compensa: 2,4 vezes menos faces.

**[Terceiros]** Essa mesma malha binária relata média de 74 µs por chunk de 62³ num Ryzen 3800X, sem sombra de canto e em outro terreno. Não é comparável com os meus números, mas sugere que o meu código tem folga para melhorar.

Construir a malha na própria GPU, com compute shaders, é possível e me parece prematuro. A CPU gasta 0,2 ms por chunk, e a colisão e a visibilidade precisam desses dados na CPU de qualquer forma.

### 7.9 Malha incremental: depois que o jogador mexe num bloco

Uma edição no canto de um chunk afeta até 8 chunks, porque a sombra de canto olha os vizinhos na diagonal. A luz de uma tocha, com alcance de 15 blocos, também fica dentro desses 8 quando o chunk tem 32 de lado. Com chunks de 16, poderia tocar 27. A luz do céu é a exceção: abrir um teto pode iluminar uma coluna inteira.

**[Inferência]** O atraso percebido vem mais da luz e da fila do que da malha. Montar a malha inteira de um chunk leva 0,2 ms, então refazer só um pedaço dela é complicação sem retorno. Já esperar atrás de 500 tarefas de carregamento custa muito mais.

**[Proposta]**

1. O cliente aplica a edição na hora, antes da resposta do servidor.
2. A malha do chunk editado entra numa fila urgente, na frente de tudo. Se nenhuma thread estiver livre, a thread principal faz.
3. Se a luz não ficou pronta, a malha sai com a luz antiga e é corrigida no quadro seguinte.
4. Cada resultado leva a versão do chunk. Resultado velho é jogado fora.

### 7.10 Tirar a luz de dentro da malha

Hoje, quase todo jogo voxel grava a luz em cada vértice. Por isso, acender uma tocha obriga a refazer malhas cuja forma não mudou.

**[Proposta]** Guardar a luz de cada chunk num bloco de dados próprio na GPU e consultá-la no shader. O que se ganha:

- acender ou apagar uma luz envia só a luz, sem refazer malha;
- a junção de faces deixa de depender da luz e sobe de 1,25 para 1,34 vez;
- luz colorida e troca de estilo ficam mais fáceis.

O custo é uma leitura a mais por vértice ou por pixel e mais memória na GPU. **[Fato]** O Cubyz já vai nessa direção: cada face aponta para uma lista de valores de luz sem repetição ([`chunk_meshing.zig:463`][cz-facedata]). **[Hipótese]** Acho que essa é a melhoria estrutural com maior chance de nos diferenciar. O E5 a compara com a luz na malha.

### 7.11 Não desenhar o que não aparece

| Técnica | O que elimina | Onde roda |
|---|---|---|
| Campo de visão (frustum) | O que está fora da câmera | GPU, por chunk |
| Lado da face | Faces que apontam para o outro lado | GPU, por grupo de faces |
| Caminho entre lados do chunk | Cavernas sem ligação com a câmera | CPU |
| Oclusão em duas fases, com pirâmide de profundidade (Hierarchical Z-buffer) ou caixas | O que está atrás de morros e paredes | GPU |

**[Medição]** Cada linha soma a técnica à anterior. Tela de 1080p, só o terreno opaco:

| Configuração | Faces, chão, raio 768 | GPU, chão, 768 | GPU, 60 blocos acima, 768 | GPU, 60 blocos acima, 1.280 |
|---|---:|---:|---:|---:|
| 32 bytes por vértice, uma chamada por chunk | 6,26 mi | 3,13 ms | 3,12 ms | não medi |
| 8 bytes por face | 6,26 mi | 2,52 ms | 2,51 ms | não medi |
| Escolha na GPU | 6,26 mi | 2,54 ms | 2,53 ms | não medi |
| Descarte pelo lado da face | 3,55 mi | 1,85 ms | 1,84 ms | 4,62 ms |
| Oclusão em duas fases | 0,13 mi | 0,23 ms | 0,91 ms | 1,73 ms |
| Junção gulosa | 0,08 mi | 0,20 ms | 0,71 ms | 1,27 ms |

No chão, a oclusão eliminou 27 de cada 28 faces restantes. Do alto, onde se vê mais, eliminou de 58% a 66%. Comparei as imagens da primeira e da última configuração: menos de 0,02% dos pixels diferem em mais de 8 níveis de 255.

A oclusão em duas fases funciona assim: desenha o que estava visível no quadro anterior, testa todo o resto contra essa profundidade e desenha o que apareceu de novo. **[Terceiros]** Foi apresentada em 2015 num jogo de grande porte ([Haar e Aaltonen][gdr-2015]). **[Fato]** O niagara usa a versão com pirâmide de profundidade ([`drawcull.comp.glsl`][ng-cull]). O Cubyz desenha as caixas dos chunks e vê quais passam no teste ([`chunk_meshing.zig:323`][cz-draw]).

**[Terceiros]** O método por caminho entre lados do chunk, criado para o Minecraft de celular, relata cortes de 50% a 99% da geometria ([tomcc, 2014][tomcc]). **[Fato]** O Sodium usa uma busca em largura desse tipo, em outra thread ([`OcclusionCuller.java:212`][so-culler]).

**[Proposta]** Usar os dois, com papéis diferentes. A GPU decide o que desenhar. O caminho entre lados, na CPU, decide o que vale a pena **carregar e montar primeiro**. Uma caverna sem ligação com o jogador pode esperar.

### 7.12 Formato da malha

| Formato | Malha de 512×512 blocos **[Medição]** | GPU, chão, 768 | Observação |
|---|---:|---:|---|
| 32 bytes por vértice | 284,2 MiB | 3,13 ms | Formato comum de exemplo |
| 20 bytes por vértice | 177,6 MiB | 2,60 ms | O mesmo tamanho por vértice do Sodium ([`CompactChunkVertex.java:12`][so-vertex]) |
| 8 bytes por face | 17,8 MiB | 2,52 ms | O vertex shader monta os quatro cantos |

O ganho de velocidade foi de 17% a 20%. O de memória foi de 16 vezes, e é ele que decide a distância. Com 2 GiB de VRAM reservados para terreno e sem níveis de detalhe, caberia um raio de cerca de 775 blocos com 32 bytes por vértice e de 3.100 com 8 bytes por face. **[Inferência]**

**[Terceiros]** A técnica depende de desenhar com índices. A Kitware mediu 0,31 ms sem índices e 0,18 ms com índices, contra 0,19 ms do modo clássico, numa RTX A5000 ([Kitware, 2026][kitware]). **[Fato]** A AMD recomenda essa leitura direta para desenho indireto ([guia RDNA][amd-guide]), e o Minecraft 26.4 passou a usá-la no terreno ([Mojang][mc-264]).

### 7.13 Desenho comandado pela GPU e mesh shaders

**[Recomendação]** Começar com desenho indireto múltiplo e escolha na GPU. É uma técnica madura e com 98% de cobertura. O ganho não está no tempo de GPU, que ficou igual. Está em tirar 0,12 ms de CPU por quadro com 9.828 chunks e em abrir caminho para a oclusão.

**Mesh shaders são prematuros.** Metade dos modelos relatados não os tem. O principal benefício, dados compactos sem vértices tradicionais, já vem com a leitura direta. **[Terceiros]** O descarte fino por triângulo rendeu menos de 10% no caso apresentado em 2015 ([Haar e Aaltonen][gdr-2015]). **[Fato]** O Nvidium prova que a ideia funciona no Minecraft, mas só em placas NVIDIA a partir da série GTX 16, e não recebe mudanças desde agosto de 2024 ([README][nvd-readme]).

### 7.14 Memória de GPU e envio

**[Fato]** O Cubyz usa um buffer único por nível de detalhe. Quando enche, cria outro com o dobro do tamanho e copia tudo ([`graphics.zig:1666`][cz-largebuffer]). O Sodium desfragmenta aos poucos, em até cinco passos por vez ([`DefragmentingBufferArena.java:14`][so-arena]).

**[Proposta]**

- Páginas fixas de 64 MiB, com subdivisão interna. Crescer é criar mais uma página, sem copiar.
- Um anel de envio por quadro, na fila de transferência.
- Liberação só depois que a GPU terminou de usar.
- Limite de envio em **fração do quadro**, e não em milissegundos fixos.

O último ponto vem de um achado no Sodium. **[Fato]** O tempo mínimo de envio está fixado em 10 ms, com um comentário que diz 2 ms ([`RenderSectionManager.java:70`][so-budget]). **[Inferência]** A 60 FPS, isso cabe no quadro. A 2.000 FPS, equivale a 20 quadros. Um limite pensado para 60 FPS vira travada em quem roda a mil.

### 7.15 Transparência

| Conteúdo | Tratamento inicial |
|---|---|
| Folhas e grama | Recorte por pixel (opaco ou nada). Sem ordenação. |
| Água | Passada própria, depois do terreno, com leitura da profundidade |
| Vidro e gelo | Ordenar faces por chunk quando a câmera cruza certos planos |
| Partículas | Transparência aproximada, sem ordem |

**[Fato]** O Sodium separa a geometria transparente em quatro casos, para só reordenar quando precisa ([`SortType.java:23`][so-sort]). O Minecraft 26.4 oferece transparência sem ordenação, com faixas de profundidade ([Mojang][mc-264]). A versão clássica dessa ideia é de McGuire e Bavoil ([2013][wboit]).

**[Recomendação]** Começar com a tabela acima. Transparência sem ordenação fica para depois, porque resolve casos raros (vidro atrás de vidro atrás de água) com custo em todos os quadros.

### 7.16 Luz, sombra e sombra de canto

**Luz de blocos e do céu.** A propagação por busca em largura continua sendo a escolha certa: é barata e funciona em cavernas. **[Medição]** Iluminar o mundo de teste custou de 0,26 a 0,31 ms por chunk, em uma thread. **[Terceiros]** O Starlight mostra quanto a implementação pesa. Ele ficou de 12 a 37 vezes mais rápido que o Minecraft 1.16.5 em testes de remoção e colocação de blocos ([detalhes técnicos][starlight]).

**Sombra do sol.** **[Medição]** Um mapa de sombra de 2.048×2.048, com filtro 3×3 e sem nenhum cuidado, somou de 0,7 a 1,1 ms. Desenhei todos os chunks no campo da luz a cada quadro, então há muito a melhorar: guardar as faixas distantes entre quadros, aplicar o mesmo descarte do ponto de vista da luz e atualizar por partes. **[Terceiros]** No caso de 2015, de 30% a 80% dos triângulos da sombra puderam ser descartados ([Haar e Aaltonen][gdr-2015]).

**Sombra de canto (AO).** Gravada na malha, custa quase nada na GPU e fica estável. Calculada na tela, custa tempo fixo por pixel em todo quadro. Prefiro a gravada.

**Traçado de raios.** `ray_query` aparece em 46% dos modelos relatados. Serve como modo bonito opcional, e não como base.

Se o Arthur escolher "luz como regra" para o centro do jogo, uma das três ideias do primeiro documento, esta subseção vira a mais importante do projeto. O orçamento precisaria ser refeito em torno dela.

### 7.17 Distância longa

**[Medição]** Com raio de 1.280 blocos, vista do alto e todas as otimizações, só o terreno levou 1,3 a 1,7 ms. Sem níveis de detalhe, a distância consome o orçamento inteiro.

| Abordagem | Quem usa | A favor | Contra |
|---|---|---|---|
| Pirâmide de chunks, com voxels de 2, 4, 8... | Cubyz ([`chunk.zig:142`][cz-lod]) | Mesmo formato, mesma malha, cavernas e construções funcionam | Cada nível precisa ser gerado e guardado |
| Colunas com camadas verticais | Distant Horizons ([`FullDataPointUtil.java:50`][dh-point]) | Muito compacta em terreno aberto | Pior em cavernas e estruturas suspensas |
| Mapas de altura em anéis | Terreno clássico ([Losasso e Hoppe, 2004][clipmap]) | Simples e barata | Não representa construções nem arcos |
| SVDAG com raios | Aokana (pesquisa) | Pouquíssima memória | Não muda durante o jogo |

**[Proposta]** Pirâmide de chunks. O detalhe completo vai até uns 512 blocos, e cada nível seguinte dobra o raio. A conta é boa:

| | Colunas de chunks até 16.384 blocos |
|---|---:|
| Tudo em detalhe completo | 823.550 |
| Detalhe completo até 512 e cinco níveis | 3.820 |

Três cuidados definem se isso dá certo:

1. **O gerador precisa responder em baixa resolução.** Se o nível distante depender de gerar todos os blocos, o ganho some. Essa é uma exigência para o gerador desde o primeiro dia.
2. **A escolha do bloco que representa oito** não pode ser a média. Precisa preservar superfície e contorno. Uma torre fina não pode sumir.
3. **Mudanças sobem com atraso.** **[Fato]** O Distant Horizons propaga aos níveis superiores a cada 250 ms, em lotes ([`FullDataUpdatePropagatorV2.java:45`][dh-prop]).

### 7.18 Raios no lugar de triângulos

**[Terceiros]** O VoxelRT comparou nove estruturas numa GPU integrada. As melhores, em blocos e em árvore de 4³, chegaram a cerca de 110 milhões de raios por segundo numa cena grande. O autor estima de 5 a 10 vezes mais em placas dedicadas ([README][vrt-readme]).

**[Inferência]** Uma tela de 1080p pede 2,07 milhões de raios só para a imagem básica. A 110 milhões por segundo, são 53 FPS. Mesmo com dez vezes mais, seriam uns 530. Os triângulos, no meu teste no chão e com placa dedicada, passaram de 4.500.

Então, para blocos grandes e muito FPS, triângulos ganham perto da câmera. Raios fazem sentido em três lugares: sombra e luz, terreno muito distante e jogos de voxel miúdo, como o Teardown ([blog do autor][teardown]). É assunto de pesquisa, e não de base.

### 7.19 O que adotar, e quando

| Quando | Técnicas |
|---|---|
| Desde o começo | Paleta de 32³; malha com bits; 8 bytes por face; leitura direta; desenho indireto; frustum e lado da face na GPU; coordenadas relativas à câmera; gerador que responde em baixa resolução |
| Logo depois | Oclusão em duas fases; pirâmide de detalhe; fila de transferência; sombra em faixas com reaproveitamento |
| Pesquisar com experimento | Luz fora da malha; caminho entre lados para ordenar carregamento; transparência sem ordenação; mesh shaders; raios para sombra |
| Prematuro agora | SVDAG em mundo editável; ray tracing como base; vários níveis de API gráfica |
| Sem uso previsto | Uma chamada de desenho por chunk; vértices de 32 bytes; RLE como formato em memória |

---

## 8. Arquitetura, concorrência e simulação

### 8.1 Visão geral

```mermaid
flowchart TB
  subgraph Cliente
    E["Entrada"] --> P["Predição local"]
    P --> Q["Desenho"]
    T["Tarefas de CPU<br/>malha, luz, detalhe"] --> U["Envio à GPU"]
    U --> Q
    W1["Cópia local do mundo"] --> T
    W1 --> P
  end
  subgraph Servidor
    SIM["Simulação<br/>único escritor por região"] --> W2["Mundo"]
    G["Tarefas de CPU<br/>geração e luz"] --> W2
    W2 --> IO["Thread de disco<br/>SQLite"]
    W2 --> REP["Replicação<br/>área de interesse"]
    MOD["Mods isolados"] <--> SIM
  end
  P -- "ações" --> SIM
  REP -- "chunks e mudanças" --> W1
```

**[Proposta]** O jogo de um jogador usa o mesmo desenho, com cliente e servidor no mesmo processo e mensagens pela memória. **[Fato]** O Hytale segue essa linha: um jogador sozinho também joga num servidor local ([Hytale, mods][hytale-mods]).

### 8.2 ECS, dados, objetos ou mistura

| Modelo | Bom para | Ruim para |
|---|---|---|
| Objetos com herança | Ferramentas, interface, código que muda pouco por quadro | Milhares de itens por tick; dados espalhados na memória |
| Orientado a dados | Mundo, malha, luz, partículas | Regras com muitas exceções |
| ECS | Entidades com combinações variadas de comportamento | Blocos; relações entre poucas coisas únicas |
| Mistura | Um jogo real | Exige regra clara de onde cada coisa mora |

**[Recomendação]** Mistura, com três regras:

1. **Bloco não é entidade.** Bloco é um número num vetor. O comportamento fica numa tabela por tipo. Baús e placas têm dados extras num mapa à parte.
2. **Entidades usam ECS**, com uma biblioteca pronta.
3. **O mundo voxel fica fora do ECS**, como um recurso próprio, com suas regras de acesso.

**[Fato]** Há troca a considerar dentro do próprio ECS. No Bevy, o armazenamento em tabela percorre rápido e é lento para adicionar e remover componentes; o esparso é o contrário ([documentação][bevy-storage]). **[Fato]** O Veloren usa ECS para entidades e uma estrutura própria para o terreno. O Overwatch é um exemplo público de ECS ligado a rede e predição ([GDC 2017][gdc-ow]).

### 8.3 Tarefas, filas e prioridades

| Modelo de concorrência | Como funciona | Onde eu usaria |
|---|---|---|
| Uma thread por sistema | Física numa thread, IA em outra | Só disco, rede e som. Não cresce com os núcleos. |
| Dividir e esperar | O tick abre tarefas iguais e espera todas | Dentro da simulação, quando ela crescer |
| Fila de tarefas com prioridade | Tarefas independentes, sem prazo fixo | Geração, luz, malha e compressão |
| Grafo de tarefas com fibras | Cada etapa declara do que depende | Só se a fila simples não bastar |
| Regiões com mensagens | Cada pedaço do mundo tem um dono | Simulação no servidor, mais tarde |

**[Medição]** Este foi o resultado que mais mudou a minha opinião. O programa de teste desenhava uma cena de 768 blocos de raio enquanto threads montavam malhas ao fundo, num processador de 6 núcleos e 12 threads:

| Trabalho de fundo | FPS médio | 1% low | 0,1% low | Chunks por segundo |
|---|---:|---:|---:|---:|
| Nenhum | 4.510 | 677 | 451 | 0 |
| 4 threads | 4.511 | 688 | 435 | 15.550 |
| 6 threads | 4.504 | 670 | 434 | 21.679 |
| 10 threads | 4.473 | 662 | 423 | 29.024 |
| 12 threads | 1.709 | 267 | 197 | 32.860 |
| 24 threads | 486 | 101 | 87 | 32.708 |
| 12 threads, prioridade baixa | 3.452 | 577 | 413 | 30.747 |

Até 10 threads, o quadro não sentiu. Com 12, a thread de desenho passou a disputar processador e o jogo perdeu 62% do FPS para montar 13% mais malhas. Baixar a prioridade das threads recuperou a maior parte.

**[Fato]** Projetos maduros chegaram a limites parecidos por caminhos diferentes:

- O Luanti usa no máximo 4 threads de geração, porque testes mostraram que mais não acelerava enquanto o código depender tanto de travas ([`emerge.cpp:202`][lu-emerge]).
- O Sodium limita entre 1 e 10 threads, segundo a conta máximo(n/3, n−6), com prioridade reduzida ([`ChunkBuilder.java:113`][so-builder]).

**[Proposta]**

- Um conjunto só de threads para cálculo, com tamanho de núcleos físicos menos dois, no mínimo uma e no máximo dez. Prioridade abaixo do normal. É mais conservador que o meu teste, porque o jogo real terá também servidor local, áudio, rede e o próprio driver.
- Threads separadas para disco e rede, que passam a vida esperando e não contam como cálculo.
- Uma fila com quatro classes: **urgente** (edição do jogador), **visível**, **em breve** (direção do movimento) e **fundo**.
- Prioridade por distância, direção do olhar e caminho entre lados do chunk, recalculada de tempos em tempos.
- Toda tarefa pergunta se ainda é necessária antes de começar e a cada camada. **[Fato]** O Cubyz tem essa pergunta na própria interface da tarefa ([`utils.zig:776`][cz-pool]).
- Limite de tarefas prontas à espera. Fila sem limite vira memória sem limite.

Não usaria fibras nem um sistema sofisticado de dependências no começo. **[Fato]** Eles existem e funcionam em produções grandes ([Naughty Dog, GDC 2015][gdc-nd]). O nosso grafo tem poucas etapas, e as tarefas do meu teste duraram de 0,1 a 0,7 ms. Uma fila com prioridade basta.

### 8.4 Desenho e simulação separados

- O desenho roda livre. A simulação roda em passo fixo e acumula o tempo que sobra. O desenho interpola entre os dois últimos estados. É o modelo clássico descrito por [Glenn Fiedler][gaffer-step].
- Se a simulação atrasar, é preciso limitar quantos passos ela tenta recuperar. Sem esse limite, o atraso gera mais atraso (mesma fonte).

**[Proposta]** Um relógio de base de 60 passos por segundo, com sistemas em divisores:

| Sistema | Frequência | Por quê |
|---|---:|---|
| Movimento, combate e projéteis | 60 Hz | Resposta em PvP |
| Blocos, fluidos, plantas e máquinas | 20 Hz | Suficiente e barato |
| IA distante, clima e nascimento de criaturas | 1 a 5 Hz | Ninguém percebe |

**[Fato]** Para comparação: Minecraft usa 20 por segundo ([Folia][fo-readme]), Cubyz usa 20 ([`server.zig:574`][cz-tick]), Veloren usa 30 ([`main.rs:49`][ve-tps]). FPS e tick são coisas separadas: 3.000 FPS com tick de 20 Hz ainda recebe notícias do mundo a cada 50 ms.

### 8.5 Eventos no lugar de varreduras

**[Proposta]** Um chunk sem nada ativo não gasta nada. As regras:

- mudar um bloco avisa os seis vizinhos, por uma fila, e não por chamada recursiva;
- a fila não repete o mesmo bloco e tem ordem definida (posição e tipo), para o resultado ser sempre igual;
- atualizações agendadas ("daqui a 5 ticks") ficam numa lista por tempo;
- crescimento de plantas sorteia alguns blocos por chunk ativo;
- existe um limite por tick. O excesso passa para o próximo, com aviso no medidor de desempenho.

O último item protege contra a máquina gigante de um jogador travando o servidor de todos.

### 8.6 Simulação localizada e regiões

**[Fato]** O Folia divide o servidor de Minecraft em regiões independentes, cada uma com seu próprio ciclo de 20 ticks, sem thread principal. Recomenda 16 núcleos ou mais, e o autor avisa que não se deve esperar compatibilidade com nenhum plugin existente ([README][fo-readme]).

Dois ensinamentos saem daí. O modelo escala quando os jogadores estão espalhados, e não quando estão juntos. E ele chegou tarde: os plugins já supunham uma thread só.

**[Recomendação]** Começar com uma thread de simulação e **escrever as regras como se já houvesse várias**:

- cada chunk tem um único dono que pode escrever;
- nada de estado global mutável nas regras nem nos mods;
- efeito em outra região vai por mensagem e chega no próximo tick;
- toda função de mod recebe o contexto da região, e não "o mundo".

Isso custa pouco agora e é quase impossível de acrescentar depois.

### 8.7 Determinismo: onde precisa e onde não precisa

| Onde | Precisa? | Motivo |
|---|---|---|
| Geração do mundo | **Sim** | Mesma semente, mesmo mundo, em qualquer processador e em qualquer ordem |
| Simulação entre cliente e servidor | Não | O servidor manda. O cliente só adivinha e corrige. |
| Testes automáticos | **Sim, na mesma máquina** | Mesma entrada, mesmo resultado, para achar defeitos |

O perigo está nos números com vírgula. **[Fato]** O padrão IEEE não garante resultados iguais entre sistemas, e a operação que soma e multiplica de uma vez muda o arredondamento ([Bruce Dawson, 2013][dawson]). **[Fato]** O FastNoise2 escolhe o conjunto de instruções durante a execução, e o README não promete resultado idêntico entre eles ([README][fastnoise2]). **[Medição]** No meu teste, o mundo saiu idêntico com 1, 2, 4, 6 e 12 threads, sempre no mesmo processador. **[Hipótese]** Dois jogadores com processadores diferentes podem gerar bordas diferentes. O E9 testa isso.

**[Proposta]** Decisões do tipo "há ou não há bloco" usam limiar com inteiros ou ponto fixo no fim da conta. Um teste automático compara o resumo (hash) de regiões inteiras entre AVX2, SSE e código comum.

### 8.8 Física, colisão e seleção

- **Personagem contra blocos:** caixa alinhada aos eixos, movida um eixo por vez, contra os blocos vizinhos. Não precisa de biblioteca. **[Medição]** Com leituras locais de cerca de 10 ns, consultar 50 blocos custa meio microssegundo.
- **Seleção de bloco:** percurso na grade, célula por célula, de [Amanatides e Woo (1987)][amanatides]. Barato a ponto de não importar.
- **Corpos rígidos livres:** só se o jogo pedir. **[Fato]** O Parry, em Rust, já tem uma forma própria para voxels e documenta o problema das bordas internas ([documentação][parry-voxels]).
- **Nunca** transformar a malha de desenho em colisor. **[Fato]** O Voxel Tools relata que isso custa de 3 a 5 vezes a construção da malha ([documentação][gv-perf]).
- **Entidade contra entidade:** grade espacial simples, para não comparar todos com todos.

### 8.9 Quem compartilha o quê

| Dado | Quem escreve | Quem lê | Como fica seguro | Onde pode dar errado |
|---|---|---|---|---|
| Blocos | Só a simulação da região | Malha, luz, disco, rede, colisão | Ponteiro trocado e número de versão | Escritor lento por recodificar a paleta |
| Luz | Tarefa de luz da região | Malha, regras | Uma tarefa por vez por vizinhança | Duas propagações cruzando a mesma borda |
| Malha pronta | Tarefa de malha | Envio à GPU | Fila com limite e versão | Resultado velho chegando depois do novo |
| Buffers de GPU | Só o desenho | GPU | Liberação adiada | Liberar algo ainda em uso |
| Entidades | Simulação | Rede, desenho | Cópia do estado por tick | Cópia grande demais |
| Fila de tarefas | Todos | Todos | Trava curta | Contenção com tarefas muito pequenas |
| Banco | Só a thread de disco | Carregamento | Fila de pedidos | Pausa ao consolidar o arquivo |

**Podem rodar sem se ver:** geração de chunks distantes, malha, compressão, áudio, rede e desenho. **Não podem:** escrita de blocos e regras na mesma região, luz em chunks vizinhos e qualquer coisa que mexa em inventário e mundo ao mesmo tempo.

**A regra da versão.** Todo chunk tem um número que sobe a cada mudança. A tarefa anota o número ao começar. Quando termina, se o número mudou, o resultado é descartado e o pedido volta para a fila. Isso troca travas por um pouco de trabalho repetido.

### 8.10 Geração procedural

**A regra principal:** o conteúdo de um chunk depende só da semente, da versão do gerador e da posição. Nunca da ordem em que os chunks foram gerados.

**[Fato]** O Minecraft mostra o que acontece sem essa regra. O C2ME, um mod que paraleliza a geração, avisa que os mundos variam entre execuções com a mesma semente, por um defeito antigo do jogo original ([README][c2me-readme]).

**[Proposta]** Etapas, cada uma como função pura:

```mermaid
flowchart LR
  A["1. Clima e relevo<br/>mapas 2D"] --> B["2. Densidade 3D<br/>terreno e cavernas"]
  B --> C["3. Superfície<br/>solo por bioma"]
  C --> D["4. Recursos<br/>minérios e plantas"]
  D --> F["5. Estruturas"]
  F --> G["6. Luz"]
  A -. "baixa resolução" .-> H["Níveis de detalhe"]
  B -. "baixa resolução" .-> H
```

- **Ruído:** calcular a densidade numa grade mais grossa e interpolar reduz muito o custo. Processar em blocos, e não ponto a ponto. **[Fato]** O Voxel Tools percorre o grafo de geração uma vez e aplica cada operação a um bloco de voxels ([documentação][gv-perf]).
- **Biomas:** escolhidos por proximidade num espaço de clima (temperatura, umidade, altura, "estranheza"), com mistura nas bordas.
- **Cavernas:** ruído 3D para salões, e caminhos definidos por célula para túneis.
- **Recursos e plantas:** sorteio por célula da grade, com um número aleatório calculado a partir da posição. Nada de gerador aleatório que avança a cada uso.
- **Estruturas que cruzam bordas:** cada chunk pergunta "quais estruturas próximas me tocam?" e desenha a sua parte. Nenhum chunk escreve no vizinho.
- **Baixa resolução:** as etapas 1 e 2 precisam responder a pedidos a cada 2, 4, 8 blocos ou mais, sem passar pelas outras.

**Qual ruído usar.** **[Terceiros]** A velocidade abaixo foi publicada pelo próprio FastNoise2: ruído 3D, AVX2, um Intel 7820X a 4,9 GHz ([README][fastnoise2]). As outras colunas são conhecimento corrente da área.

| Ruído | Milhões de pontos por segundo | Onde eu usaria | Cuidado |
|---|---:|---|---|
| Valor | 494 | Variações suaves e baratas | A grade aparece no resultado |
| Perlin | 261 | Relevo e densidade, em várias oitavas | Deixa marcas alinhadas aos eixos |
| Simplex | 268 | O mesmo, com menos marcas | Há variantes, e cada uma dá um mundo diferente |
| Celular | 52 | Regiões e rachaduras | Cinco vezes mais caro que o Perlin |
| Azul, calculado de antemão | não informado | Espalhar árvores sem amontoar | O padrão se repete |

**[Inferência]** Com esses números, uma oitava de Perlin em cada bloco de um chunk de 32³ custaria 0,13 ms. Numa grade de 4 em 4 blocos, custaria 0,003 ms, sem contar a interpolação.

**[Fato]** Os projetos misturam. O Cubyz soma relevo por subdivisão repetida com colinas em Perlin ([`map_gen_v1.zig:119`][cz-noise]) e usa ruído azul para posicionar estruturas ([`simple_structure_gen.zig:100`][cz-blue]). O Veloren combina Perlin, SuperSimplex e Worley ([`mod.rs:61`][ve-noise]).

**[Proposta]** Começar simples. Perlin ou simplex em 2D para clima e relevo, calculado uma vez por coluna. Em 3D, só numa grade de 4 em 4 blocos, com interpolação. O meu gerador de teste faz assim.

**Versões do gerador.** Mudar o gerador muda mundos existentes. **[Proposta]** Cada região guarda a versão com que nasceu. Quando sai uma versão nova, regiões já visitadas mantêm a antiga, e só as nunca vistas usam a nova. Para isso, o gerador antigo fica no código, ou a região é gravada inteira na hora da troca. A emenda entre versões precisa de uma faixa de transição.

### 8.11 Carregar, descarregar e não travar

```mermaid
stateDiagram-v2
  [*] --> Pedido
  Pedido --> Lendo: existe no disco
  Pedido --> Gerando: nunca visto
  Lendo --> Blocos
  Gerando --> Blocos
  Blocos --> Iluminado: vizinhos prontos
  Iluminado --> Malhado
  Malhado --> Visivel: enviado à GPU
  Visivel --> Iluminado: bloco mudou
  Visivel --> Guardado: longe demais
  Guardado --> Blocos: voltou
  Pedido --> [*]: não interessa mais
  state "Visível" as Visivel
```

**Quatro distâncias independentes.** Desenho com detalhe reduzido, desenho completo, dados carregados e simulação. **[Fato]** O Cubyz já separa: simulação em 4 chunks, desenho em 12, e distância própria para os níveis de detalhe ([`settings.zig:19`][cz-settings]).

**Contra travamentos em voo rápido**

1. Nenhum passo de disco, geração, luz ou malha na thread de desenho. Só o envio, com limite.
2. Buscar à frente: o centro do carregamento fica na posição prevista para daqui a um ou dois segundos.
3. Cancelar o que ficou para trás antes de começar.
4. Descarregar mais longe do que se carrega (por exemplo, dois chunks de folga), para não ficar indo e voltando na borda.
5. Enquanto o detalhe não chega, mostrar o nível reduzido. Um buraco no mundo é pior que um morro simplificado.
6. Chunks que saem ficam um tempo comprimidos na RAM. **[Fato]** O Vintage Story comprime chunks em memória e exige chamar uma função para acessá-los ([`IWorldChunk.cs`][vs-chunk]).

**Contra travamentos em edição intensa.** Explosões viram um pedido só: aplicar todos os blocos, recodificar uma vez, iluminar uma vez, montar cada malha uma vez.

**Perfis de hardware.** **[Proposta]** Os valores são pontos de partida, para o E8 corrigir.

| Recurso | Entrada | Médio | Alto |
|---|---|---|---|
| Núcleos físicos | 4: 2 threads de cálculo | 6 a 8: 4 a 6 threads | 12 ou mais: 10 threads, sem subir além sem medir |
| RAM | 8 GB: sem cache comprimida | 16 GB: 512 MB de cache | 32 GB: 2 GB de cache |
| VRAM | 4 GB: 512 MB para terreno | 8 GB: 1,5 GB | 12 GB ou mais: 3 GB |

Os blocos em si cabem com folga: pela conta da seção 3.2, um raio de 512 ocupa 58 MiB. O que enche a RAM são texturas, luz, entidades, mods e o servidor local.

O jogo deve consultar o orçamento de memória em vez de supor. Quando a VRAM aperta, a resposta é reduzir o raio de detalhe, e nunca deixar o sistema decidir.

---

## 9. Persistência, multiplayer e extensibilidade

### 9.1 Guardar o mundo sem perder nada

**[Terceiros]** Salvar direito é mais difícil do que parece. Um estudo com 11 programas muito usados, entre eles bancos de dados, achou 60 falhas de recuperação após queda. Em 7 dos 11, o problema aparecia quando o sistema de arquivos gravava em outra ordem ([Pillai e outros, 2014][alice]). Por isso, eu não escreveria um formato de arquivo próprio para o mundo.

| Opção | A favor | Contra | Quem usa |
|---|---|---|---|
| Um arquivo por chunk | Simples | Milhões de arquivos pequenos | Veloren, só chunks alterados ([`terrain_persistence.rs:25`][ve-persist]) |
| Um arquivo por região | Fácil de copiar | Regravar tudo ou administrar buracos; sem transação com o inventário | Cubyz, com 4³ chunks por arquivo ([`storage.zig:12`][cz-region]) |
| SQLite | Transações, índice, recuperação testada | Um escritor por vez; pausa ao consolidar | Luanti ([formato][lu-format]) e Distant Horizons ([script][dh-wal]) |
| LevelDB ou RocksDB | Escrita muito rápida | Compactação em segundo plano, difícil de ajustar | Opção no Luanti |
| Registro próprio | O mais rápido | Escrever a recuperação do zero | Ninguém entre os que li |

**[Medição]** NVMe, chunk comprimido de 1,6 KB em média:

| Forma de gravar | Mediana | p99 | Pior caso |
|---|---:|---:|---:|
| SQLite WAL, `NORMAL`, 1 chunk por transação | 0,060 ms | 0,19 ms | 12,9 ms |
| SQLite WAL, `NORMAL`, 64 chunks por transação | 4,3 ms | 40,7 ms | 42,1 ms |
| SQLite WAL, `FULL`, 1 chunk por transação | 0,54 ms | 0,84 ms | 11,4 ms |
| SQLite com diário comum, `FULL`, 1 chunk | 2,5 ms | 4,1 ms | 8,2 ms |
| Regravar uma região de 831 KiB, com `fsync` | 1,9 ms | 4,6 ms | 21,1 ms |

A vazão ficou entre 6.700 e 9.300 chunks por segundo em modo WAL com `NORMAL`. O voo rápido da seção 3.3 pede 480. Sobra vazão. O problema são as pausas de 40 ms, que devem vir da consolidação do diário **[Inferência]**. Nenhuma gravação pode acontecer na thread do jogo.

**[Fato]** Em modo WAL com `synchronous=NORMAL`, uma queda de energia não corrompe o banco, mas pode desfazer as últimas transações ([SQLite][sqlite-pragma]).

**[Recomendação]** SQLite em WAL, numa thread só de disco, com `NORMAL` durante o jogo e um ponto durável ao salvar e sair.

O motivo que mais pesa para mim não é velocidade. É **gravar jogador e mundo na mesma transação**. Se o baú é salvo e o inventário não, uma queda de energia duplica ou apaga itens. Perder os últimos segundos é aceitável. Duplicar um item raro num servidor, não.

### 9.2 Salvar só o que mudou

| Estratégia | Espaço | Risco |
|---|---|---|
| Gravar tudo o que foi visitado | Maior | Nenhum de versão |
| Gravar só a diferença em relação ao gerador | Mínimo | Se o gerador mudar, o terreno muda embaixo da construção |
| Gravar o chunk inteiro, só se foi alterado | Médio | Emenda com vizinhos se o gerador mudar |

**[Fato]** O Veloren usa a segunda: guarda os blocos trocados de cada chunk e aplica por cima do terreno gerado.

**[Proposta]** A terceira, com a versão do gerador anotada por região. A diferença pura é elegante, mas amarra os mundos dos jogadores a um gerador que vamos querer melhorar por anos.

**Quanto ocupa.** **[Inferência]** Pelo meu mundo sintético, só os blocos dariam cerca de 6,9 KB por coluna de 32×32. **[Terceiros]** O Hytale informa cerca de 27 KB por chunk de 32×32 e 661 MB para 5.000×5.000 blocos, num jogo completo ([requisitos][hytale-req]). O número deles é o realista.

**Salvamento incremental.** Cada chunk alterado entra numa lista. A cada poucos segundos, a thread de disco pega a versão mais recente (só o ponteiro, sem travar), comprime e grava em lotes pequenos. Descarregar um chunk alterado o coloca na frente da lista.

### 9.3 Compressão

**[Medição]** Média por chunk de 32³ não uniforme, em uma thread:

| Entrada | Compressor | Tamanho | Comprimir | Descomprimir |
|---|---|---:|---:|---:|
| Denso, 64 KiB | zstd 3 | 2.168 B | 159 µs | 104 µs |
| Índices de 8 bits | zstd 3 | 1.806 B | 143 µs | 73 µs |
| Paleta com bits | zstd 3 | 1.606 B | 127 µs | 46 µs |
| Paleta com bits | zstd 9 | 1.354 B | 283 µs | 45 µs |
| Paleta com bits | zstd 19 | 1.188 B | 5.670 µs | 47 µs |
| Paleta com bits | deflate 6 | 1.380 B | 210 µs | 23 µs |

Comprimir a paleta já compactada sai menor e mais rápido do que comprimir o chunk denso. O formato em memória pode ir quase direto para o disco. O nível 19 não vale o tempo.

Não testei LZ4 nem dicionários treinados do zstd. **[Fato]** A documentação do zstd diz que o dicionário rende mais nos primeiros KB ([README][l-zstd]). Nossos chunks são pequenos e parecidos entre si. **[Hipótese]** O ganho deve ser grande. O E11 confere.

### 9.4 Formato que sobrevive aos anos

**[Proposta]** Regras para o primeiro dia:

1. Todo registro começa com a versão do formato, a versão do gerador e uma soma de verificação.
2. **Blocos gravados pelo nome** (`wtn:pedra`), e não pelo número. O número é só da sessão.
3. Bloco desconhecido, de um mod removido, vira um marcador que guarda os dados originais. Reinstalar o mod devolve o bloco.
4. Migração acontece na leitura, chunk por chunk. Abrir um mundo antigo não pode exigir meia hora de conversão.
5. Um conjunto de mundos antigos, de todas as versões, é aberto em cada teste automático.
6. Formato de disco e de rede têm versões separadas, mesmo que comecem iguais.

### 9.5 Recuperação

- Cópia de segurança automática e rotativa, feita com o recurso do próprio banco. Nunca copiando o arquivo em uso. **[Fato]** O SQLite lista isso entre as formas de estragar um banco ([documentação][sqlite-corrupt]).
- Chunk com soma errada vai para quarentena, é regerado e o jogador é avisado. Um chunk ruim não pode impedir o mundo de abrir.
- Teste repetido: matar o processo em momentos sorteados, centenas de vezes, e conferir. Queda de energia de verdade precisa de máquina virtual (E11).

### 9.6 Multiplayer

**Autoridade.** O cliente pede, o servidor decide. É a única base que resiste a trapaça e a mods diferentes. **[Recomendação]**

**Transporte.** **[Fato]** O QUIC oferece vários fluxos independentes numa conexão cifrada ([RFC 9000][rfc9000]) e, por extensão, mensagens sem garantia de entrega ([RFC 9221][rfc9221]). **[Inferência]** Isso encaixa bem:

| Tipo de dado | Canal |
|---|---|
| Chunks | Um fluxo próprio, que pode esperar |
| Ações, inventário, conversa | Outro fluxo, com garantia e ordem |
| Posições e movimentos | Mensagens sem garantia; a mais nova vale |

Assim, um chunk grande perdido no caminho não atrasa um golpe de espada. Evitar essa fila única é um dos benefícios que a própria especificação do QUIC cita.

**Área de interesse.** Cada jogador recebe só o que está perto. Para chunks, uma lista por distância e direção. Para entidades, prioridade que cresce com o tempo sem atualização, para que nada fique esquecido ([Fiedler][gaffer-state]).

**Sincronizar chunks.** O cliente informa a versão que tem. O servidor responde "igual", manda só as mudanças ou manda o chunk inteiro. Mudanças do mesmo tick vão agrupadas.

**Quanta banda.** **[Inferência]** Com 1,6 KB por chunk não uniforme, andar a 20 blocos por segundo com raio de 256 pede cerca de 0,55 Mbit/s. **[Terceiros]** O Hytale informa de 2 a 4 Mbit/s com 192 blocos, no pior caso ([requisitos][hytale-req]). De novo, confio mais no número deles, que inclui o jogo inteiro.

**Latência e previsão**

| Situação | Técnica |
|---|---|
| Meu movimento | Aplico na hora. Se o servidor discordar, volto e refaço os passos. |
| Meu bloco | Aparece na hora. Se for negado, some com um aviso. |
| Outros jogadores | Mostro com pequeno atraso e interpolo. **[Fato]** O padrão documentado pela Valve é 100 ms ([Valve][valve-net], lido pelo resumo da busca). |
| Acertar um golpe | O servidor volta no tempo até o que o atacante via, com limite |

### 9.7 PvP, muita gente e servidores personalizados

**O caso difícil é todos no mesmo lugar.** **[Inferência]** Com 100 jogadores se vendo, cada tick gera 100 × 99 atualizações. A 60 por segundo e 20 bytes cada (suposição minha), são 95 Mbit/s de saída só para posições. Dividir o mundo em regiões não ajuda, porque estão todos na mesma.

O que ajuda, na ordem em que eu faria:

1. frequência por importância: quem está perto ou na mira a 60 Hz, o resto a 10 ou 20;
2. posições compactadas em relação ao chunk;
3. lista de quem vê quem, calculada uma vez por tick e reaproveitada;
4. envio por outras threads, a partir de uma cópia do estado.

**Para a luta parecer justa**

- combate no relógio de 60 Hz, separado dos blocos;
- limite para a volta no tempo (por exemplo, 150 ms), para conexão ruim não virar vantagem;
- o tick de combate roda primeiro. Se o tempo acabar, plantas e máquinas esperam.

**Servidores personalizados**

- servidor sem dependência de placa de vídeo;
- orçamento de tempo por mod em cada tick, com medição embutida. O dono do servidor precisa ver qual mod está pesando;
- modos sem mundo aberto (arena, minijogo) desligam geração, salvamento e simulação de terreno;
- distância de visão que diminui sozinha quando o tick atrasa.

**Escala.** **[Recomendação]** Uma thread de simulação bem feita primeiro. Depois, regiões. Vários processos ou máquinas só se um servidor de verdade precisar.

### 9.8 Conteúdo, regras e engine

```mermaid
flowchart TB
  C["Conteúdo em dados<br/>blocos, itens, receitas, biomas, texturas"] --> API
  S["Regras em script isolado<br/>eventos e comportamentos"] --> API
  API["Interface de mods<br/>com versão"] --> N["Núcleo<br/>mundo, simulação, rede, desenho"]
  J["O próprio jogo base"] --> C
  J --> S
```

**[Recomendação]** O jogo base usa a mesma interface dos mods. É o único jeito de garantir que ela serve para algo real.

**Qual linguagem para mods?**

| Opção | Isolamento | Velocidade | Facilidade para quem cria | Exemplo |
|---|---|---|---|---|
| Só dados | Total | Total | A maior | Pacotes de dados do Minecraft |
| Luau | Forte, sem prova formal | Média | Alta | Roblox |
| WebAssembly | Forte | Alta | Menor: exige compilar | Veloren |
| Código nativo ou .NET direto | Nenhum | A maior | Média | Vintage Story, Hytale (Java) |
| Lua comum | Depende do cuidado de quem embute | Média | Alta | Luanti |

- **[Fato]** O Luau foi feito para rodar código não confiável. Tira acesso a arquivos e a bytecode externo e permite interromper scripts. Os autores avisam que o isolamento não é provado formalmente ([Luau][luau]).
- **[Fato]** O Wasmtime isola a memória e a pilha do código ([segurança][wasm-sec]) e pode interrompê-lo por consumo ou por tempo ([documentação][wasm-interrupt]). O Veloren usa Wasmtime com uma interface descrita em arquivo ([`module.rs:16`][ve-plugin]).
- **[Fato]** O Hytale decidiu que mods rodam no servidor, sem baixar nada no cliente, e não terá script em texto. Promete programação visual e plugins em Java ([Hytale][hytale-mods]).
- **[Fato]** Em junho de 2023, mods de Minecraft foram usados para espalhar um vírus que rouba dados ([investigação][fractureiser]). É o risco de carregar código sem isolamento.

**[Recomendação]** Dados primeiro. Depois, script isolado no servidor. Minha inclinação é Luau para a maioria dos mods, com WebAssembly para os pesados. Confiança baixa: o E13 compara os dois.

**O que importa mais do que a linguagem.** A forma da interface é a decisão difícil de desfazer:

- mods recebem identificadores, e nunca ponteiros;
- chamadas em lote ("troque estes 500 blocos"), porque a fronteira custa por chamada;
- mods são chamados em poucos pontos do tick. **[Fato]** O documento de segurança do Luanti explica o motivo: chamar um script no meio de uma operação permite que ele mude o que o programa ainda está usando ([`sscsm_security.md`][lu-sscsm]);
- toda função recebe a região;
- cada mod declara o que precisa (mundo, inventário, rede), e o dono do servidor autoriza;
- mods não baixam código para o cliente sem isolamento.

**Compatibilidade.** Versão semântica da interface. Função marcada como antiga continua por pelo menos duas versões. O arquivo do mod declara a faixa de versões e as dependências. Os mods de exemplo rodam nos testes automáticos do jogo.

### 9.9 O que decidir agora e o que pode esperar

| Precisa estar na arquitetura desde o início | Pode vir depois |
|---|---|
| Separação entre cliente e servidor | Previsão refinada e volta no tempo |
| Um escritor por região e versão por chunk | Várias regiões em paralelo |
| Relógio fixo com divisores | Ajuste automático de frequência |
| Blocos por nome, com registro | Editor visual de conteúdo |
| Versão no formato do mundo e no gerador | Conversores entre versões |
| Gerador que não depende da ordem e responde em baixa resolução | Biomas, estruturas e cavernas elaborados |
| Tamanho máximo do mundo e formato da coordenada | Várias dimensões |
| Posição relativa à câmera na GPU | Sombras, água e efeitos |
| Interface de mods por identificador, em lote, com região | Escolha final entre Luau e WebAssembly |
| Medição embutida (tempo por etapa) | Painel bonito para mostrar isso |
| Jogador e mundo na mesma transação | Cópia de segurança em nuvem |

---

## 10. Estudos de implementações existentes

### 10.1 Quadro geral

| Projeto | Lido em | Linguagem e API | Manutenção e maturidade | Licença | O que podemos fazer |
|---|---|---|---|---|---|
| [Cubyz][r-cubyz] | `3868032`, 29/12/2026 | Zig, Vulkan | Muito ativo. Desde 2019 no GitHub e ainda antes da 1.0 (0.5.0 em 19/12/2026). Um autor fez 63% dos commits. | GPL-3.0 | Estudar ideias. Copiar código obrigaria o nosso jogo a ser GPL. |
| [Sodium][r-sodium] | `aa9d23a`, 18/12/2026 | Java, OpenGL e Vulkan | Muito ativo, desde 2020. Versão 0.9.4 em 08/12/2026. | PolyForm Shield 1.0.0 | Só ideias. A licença proíbe uso em produto concorrente. |
| [Luanti][r-luanti] | `81b84b8`, 27/12/2026 | C++, OpenGL, mods em Lua | Ativo, desde 2011. Versão 5.18.1 em 01/12/2026. Trabalho bem distribuído. | LGPL-2.1 ou posterior | Estudar. Usar como base traz obrigações. |
| [Veloren][r-veloren] | `ec255cd`, 25/12/2026 | Rust, wgpu | Ativo, ainda antes da 1.0. Versão 0.18.0 em janeiro de 2026. | GPL-3.0 | Estudar ideias |
| [Voxel Tools][r-gv] | `6e52093`, 28/12/2026 | C++, módulo do Godot | Ativo, desde 2016. Versão 1.7 em 20/08/2026. Um autor fez 95% dos commits. | MIT | Pode reaproveitar com o aviso de autoria |
| [Distant Horizons (núcleo)][r-dh] | `6aece4d`, 29/12/2026 | Java | Ativo. Versão 3.5.0 em 24/12/2026. | LGPL-3.0 | Estudar |
| [Vintage Story (API)][r-vsapi] | `b6c1ae0`, 27/12/2026 | C#, OpenGL | Ativo, comercial | Proprietária, leitura permitida | Só aprender. Não copiar. |
| [Nvidium][r-nvidium] | `f2028b2`, 20/08/2024 | Java, OpenGL com mesh shaders da NVIDIA | Parado | LGPL-3.0 | Referência histórica |
| [Malha binária em C++][r-bgm] | `af8c688`, 30/03/2025 | C++ | Estável, pouco movimento | MIT | Pode reaproveitar com aviso |
| [Malha binária em Rust][r-bgmrs] | `c205532`, 23/04/2024 | Rust | Demonstração | MIT ou Apache-2.0 | Pode reaproveitar com aviso |
| [Starlight][r-starlight] | `cca03d6`, 08/03/2024 | Java | Arquivado | LGPL-3.0 | Ler a explicação técnica |
| [Folia][r-folia] | `78a3f62`, 12/12/2026 | Java | Ativo | GPL-3.0 | Estudar ideias |
| [C2ME][r-c2me] | `f8ff377`, 22/12/2026 | Java | Ativo. Um autor fez 97%. | LGPL-3.0, com uma pasta reservada | Estudar |
| [niagara][r-niagara] | `4a6e611`, 08/12/2026 | C++, Vulkan 1.4 | Ativo, didático | MIT | Melhor referência de desenho comandado pela GPU |
| [VoxelRT][r-voxelrt] | `e605812`, 19/10/2025 | C++ e Slang, Vulkan | Experimento | MIT | Comparação de estruturas para raios |
| [HashDAG][r-hashdag] | `efd7d5d`, 03/01/2024 | C++, CUDA | Código de artigo | MIT | Pesquisa |

**Cuidado com licenças.** **[Recomendação]** Três regras simples. Ninguém escreve código nosso com o código de outro projeto aberto ao lado. Ideia estudada vira texto com as nossas palavras antes de virar código. E a origem de cada ideia fica registrada. Esta é a minha leitura das licenças, e não um parecer jurídico.

### 10.2 Cubyz

O projeto mais próximo do que queremos fazer.

- **Mundo.** Chunks de 32³ com paleta e bits em potência de dois. Trocar o tamanho cria uma versão nova e publica com ponteiro atômico ([`utils.zig:1119`][cz-palette]).
- **Malha.** Máscaras de bits, sem junção, 8 bytes por face ([`chunk_meshing.zig:463`][cz-facedata]). O vertex shader lê a face por conta própria ([`chunk_vertex.vert:76`][cz-vert]).
- **Desenho.** A GPU preenche os comandos, desenha o que era visível, testa caixas e desenha o que apareceu ([`chunk_meshing.zig:323`][cz-draw]).
- **Distância.** Seis níveis, com voxels de 1 a 32 blocos, e cada nível salvo em disco ([`chunk.zig:142`][cz-lod]).
- **Limites.** Guarda cada nível num buffer único que dobra de tamanho com cópia. Regrava o arquivo de região inteiro. Troca o arquivo por outro novo, mas não encontrei `fsync` ([`files.zig:118`][cz-rename]). **[Inferência]** Uma queda de energia pode perder a gravação.
- **Vale estudar separado:** paleta com troca de ponteiro, dados por face, oclusão com caixas.
- **Depende do projeto:** o mundo sem limite de altura nem de profundidade, que influencia o formato dos chunks e dos níveis de detalhe.

### 10.3 Sodium

Mostra até onde dá para otimizar um jogo que já existe.

- **Vértice** de 20 bytes ([`CompactChunkVertex.java:12`][so-vertex]). Regiões de 8×4×8 seções, com uma chamada múltipla por região ([`RenderRegion.java:33`][so-region]).
- **Três caminhos de envio.** No OpenGL, chamada múltipla. No Vulkan, chamada múltipla direta quando a placa oferece, e indireta quando não oferece ([`DrawBackend.java:9`][so-backend]).
- **Visibilidade** calculada em outra thread, por busca em largura ([`RenderSectionManager.java:120`][so-async]).
- **Transparência** com quatro estratégias ([`SortType.java:23`][so-sort]).
- **Limite:** está preso ao formato de 16³ e às regras do Minecraft. O orçamento mínimo de envio de 10 ms pesa para quem roda a mil quadros.
- **Vale estudar separado:** a separação dos casos de transparência e a desfragmentação aos poucos.
- **Depende do projeto:** quase tudo que lida com modelos e recursos do Minecraft.

### 10.4 Luanti

É o mais antigo e o mais usado como plataforma.

- **Mundo** em blocos de 16³, com 4 bytes por posição ([`mapnode.h:114`][lu-mapnode]). Um bloco todo igual é guardado como um valor só ([`mapblock.h:229`][lu-mono]).
- **Limite** de ±31.007 posições por eixo ([`constants.h:54`][lu-limit]).
- **Geração** com no máximo 4 threads, pelo motivo da seção 8.3.
- **Mods** em Lua no servidor. Script do servidor rodando no cliente ainda é plano, e o isolamento por processo não foi implementado ([`sscsm_security.md`][lu-sscsm]).
- **Interessante:** anos de compatibilidade com mundos e mods. A documentação do formato registra cada versão ([`world_format.md`][lu-format]).
- **Limite para nós:** servir de base obrigaria a aceitar o formato, o protocolo e o teto de desempenho dele.

### 10.5 Veloren

A maior referência de jogo voxel em Rust.

- **Mundo** em colunas de 32×32, com camadas de 16 de altura, divididas em grupos de 4³. Grupo todo igual não ocupa espaço ([`chunk.rs:14`][ve-chunk]).
- **Malha** com junção, e luz e cor numa textura montada por chunk ([`greedy.rs`][ve-greedy]). O vértice tem 8 bytes ([`terrain.rs:14`][ve-vertex]).
- **Evita trabalho:** detecta mudanças de bloco que não alteram a forma e pula a reconstrução ([`mod.rs:806`][ve-skip]).
- **Salvamento** por diferenças em relação ao gerador, com troca atômica de arquivo e formato com versão ([`terrain_persistence.rs:193`][ve-atomic]).
- **Mods** com Wasmtime e interface descrita em arquivo.
- **Limites:** depende de uma versão de testes do compilador (de junho de 2026). E me parece que o terreno alterado pelo jogador é menos central ali do que será no nosso jogo.
- **Vale estudar separado:** a textura de luz por chunk, uma alternativa à minha proposta da seção 7.10.
- **Depende do projeto:** salvar só as diferenças. **[Fato]** O mapa padrão vem pronto com o jogo ([`mod.rs:580`][ve-map]), então mapa e gerador mudam juntos. Com mundos sorteados por cada jogador, isso fica mais arriscado.

### 10.6 Voxel Tools para Godot

A melhor documentação de tropeços que encontrei.

- **Dados** em canais separados. **Malha de blocos** sem junção.
- **História das travas:** cópias na thread principal, depois uma trava por bloco, depois uma trava por região do espaço ([`performance.md`][gv-perf]). Cada etapa explica por que a anterior falhou.
- **Limites herdados do Godot:** envio de malhas, destruição de buffers e colisores na thread principal.
- **Vale estudar separado:** a trava espacial e o grafo de geração processado em blocos.
- **Depende do projeto:** o orçamento de tempo por quadro existe por causa das regras da engine.

### 10.7 Distant Horizons

- **Dados** em colunas com camadas. Cada camada cabe em 64 bits: tipo, altura, base e luz ([`FullDataPointUtil.java:50`][dh-point]).
- **Seleção** do nível por logaritmo da distância, numa quadtree ([`LodQuadTree.java:1457`][dh-quad]).
- **Mudanças** sobem para os níveis maiores a cada 250 ms, em lotes.
- **Banco** SQLite em WAL com `NORMAL` ([script 0031][dh-wal]), a mesma configuração que recomendo.
- **Limite:** precisa conviver com um jogo que não foi feito para isso, então lê os chunks prontos do Minecraft.
- **Vale estudar separado:** o ponto de 64 bits e a propagação em lotes.

### 10.8 Vintage Story

Li só a API pública e o módulo de conteúdo.

- Chunk de 32, mundo de até 67.108.864 blocos na horizontal e 16.384 na vertical ([`GlobalConstants.cs:34`][vs-const]).
- Chunks comprimidos na memória, com função obrigatória para abrir. Camada própria para fluidos ([`IWorldChunk.cs`][vs-chunk]).
- **Interessante:** parte do conteúdo do jogo é um mod oficial que usa a mesma API dos outros mods ([vsessentialsmod][r-vsess]), e isso funciona num produto comercial.
- **Limite do estudo:** o motor é fechado. Não sei como ele desenha.

### 10.9 Os menores, em uma linha cada

| Projeto | O que ensina |
|---|---|
| Nvidium | Mesh shaders servem para blocos, e depender de um fabricante encurta a vida do projeto. |
| Malha binária (C++ e Rust) | Tratar 64 faces de uma vez com inteiros. Na versão em Rust, um comentário no código avisa que ler só a borda dos vizinhos, sem otimizar, custa quase tanto quanto ler o chunk inteiro. |
| Starlight | Trocar o algoritmo de luz rendeu mais de dez vezes. O autor avisa que o ganho também deixou à mostra travadas que o cliente já tinha. |
| Folia | Regiões independentes escalam com jogadores espalhados e quebram toda suposição de thread única. |
| C2ME | Geração em etapas, em paralelo, precisa lidar com a falta de determinismo do jogo original. |
| niagara | Um renderizador completo comandado pela GPU cabe em cerca de 9 mil linhas, com os shaders, e funciona no Mac com KosmicKrisp. |
| VoxelRT | Compara nove estruturas para raios na mesma cena, com custo de construção. |
| HashDAG e Aokana | O que existe de mais avançado para mundos enormes por raios, com limites claros para edição. |
| Teardown | Voxel miúdo com raios é outro jogo, com outro orçamento. |

### 10.10 O que se repete entre eles

1. **Quase ninguém guarda o chunk denso.** Há paleta (Cubyz, Vintage Story), grupos (Veloren), camadas (Distant Horizons) e valor único para chunk uniforme (Luanti).
2. **Todos ordenam o trabalho de fundo por importância.** Cubyz, Sodium e Voxel Tools também cancelam o que perdeu o sentido.
3. **O envio à GPU tem um limite por quadro** no Sodium e no Voxel Tools.
4. **O número de threads é limitado de propósito** no Luanti e no Sodium.
5. **SQLite** é a escolha de quem precisou de banco: Luanti, Distant Horizons e, como opção mais completa, Voxel Tools.
6. **[Inferência]** **As correções de concorrência vieram tarde e custaram caro** no Voxel Tools e no Folia. É o melhor argumento para acertar as regras cedo.

---

## 11. Alternativas arquiteturais e trade-offs

### 11.1 As opções completas

| Opção | Desempenho possível | Risco técnico | Trabalho até a primeira versão jogável | Mods | Vida longa |
|---|---|---|---|---|---|
| **A. Rust, Vulkan e bibliotecas** | Muito alto | Médio | Alto | WebAssembly ou Luau | Boa |
| **B. C++, Vulkan e bibliotecas** | Muito alto | Médio a alto, por segurança de memória | Alto | Luau ou WebAssembly | Muito boa |
| **C. Rust e wgpu** | Alto, com teto menor | Baixo a médio | Médio | Iguais a A | Boa |
| **D. Rust e C++ divididos** | Muito alto | Alto | Muito alto | Iguais a A | Incerta |
| **E. Godot com extensão voxel** | Médio | Médio, fora do nosso controle | Médio | GDScript ou próprio | Boa |
| **F. C# com Vulkan ou OpenGL** | Alto | Médio, por pausas do coletor | Médio | O mais fácil de todos | Boa |
| **G. Base no Luanti** | Médio | Baixo | Baixo | Lua, pronto | Presa ao projeto |
| **H. Zig e Vulkan** | Muito alto | Alto, pela linguagem | Alto | Próprio | Incerta |

São julgamentos meus, apoiados nas seções anteriores. Não atribuí notas numéricas porque dariam uma precisão falsa.

### 11.2 O que cada troca significa

- **A contra B.** Troco ferramentas melhores e mais exemplos por um compilador que barra corridas de dados e uso de memória liberada.
- **A contra C.** Troco meses de trabalho com sincronização e memória por controle de filas, ritmo de quadros e validação zero no caminho quente. É a troca mais apertada da lista. O E3 decide.
- **A contra F.** Troco facilidade para mods e velocidade de desenvolvimento por previsibilidade no p99,9.
- **A contra G.** Troco anos de trabalho por identidade, formato próprio e teto técnico.
- **D perde para A e para B** em quase tudo. Só faria sentido se a equipe já tivesse um núcleo pronto em C++.

### 11.3 A arquitetura que eu levaria para os experimentos

```mermaid
flowchart TB
  IM["Interface de mods"] --> SI["Simulação e ECS"]
  PR["Protocolo e replicação"] --> SI
  SI --> MU["Mundo"]
  MU --> TA["Tarefas<br/>geração, luz e malha"]
  TA --> RE["Desenho do terreno"]
  IM -.-> WA(["Luau ou Wasmtime"])
  PR -.-> QU(["QUIC"])
  MU -.-> SQ(["SQLite e zstd"])
  RE -.-> VK(["Vulkan, alocador e janela"])
```

Caixa reta é código nosso, em Rust. Caixa arredondada é biblioteca pronta.

---

## 12. Principais riscos técnicos

| # | Risco | Chance | Impacto | Primeiro sinal | O que fazer |
|---|---|---|---|---|---|
| 1 | Construir engine e nunca chegar ao jogo | Alta | Muito alto | Meses sem nada novo para jogar | Toda etapa do núcleo termina dentro do jogo |
| 2 | Perseguir FPS e perder qualidade e estabilidade | Média | Alto | FPS médio sobe e p99,9 piora | Metas da seção 2.4 em vez de um número só |
| 3 | Travadas ao carregar o mundo | Alta | Alto | p99 alto só em movimento | E8 antes de fechar a arquitetura |
| 4 | Gerador que depende da ordem ou do processador | Média | Alto | Emendas visíveis entre chunks | Teste automático com hash de regiões |
| 5 | Mundo corrompido ou item duplicado | Média | Muito alto | Relatos raros e sem padrão | Uma transação para jogador e mundo; teste de queda |
| 6 | Interface de mods que não escala nem envelhece | Média | Muito alto | Mod que precisa de acesso interno | O jogo base usa a mesma interface |
| 7 | Defeitos de GPU que só aparecem na placa dos outros | Alta | Médio | Relatos de um fabricante só | Testar em NVIDIA, AMD e Intel; camada de validação |
| 8 | Memória que cresce com edições | Média | Médio | RAM subindo em construções grandes | Recompactar em segundo plano |
| 9 | Muita gente no mesmo lugar derruba o servidor | Alta | Alto | Tick atrasa em eventos | Prioridade por importância; E12 |
| 10 | Tempo de compilação de Rust trava o ritmo | Média | Médio | Mudança pequena leva mais de 10 s | Dividir em partes; medir no E1 |
| 11 | Dependência de biblioteca mantida por uma pessoa | Média | Médio | Meses sem resposta | Interface fina em volta de cada uma |
| 12 | Contaminação por licença | Baixa | Muito alto | Trecho parecido demais com o de outro projeto | Regras da seção 10.1 |
| 13 | A referência fica mais rápida enquanto trabalhamos | Alta | Médio | Nova versão do Minecraft ou do Sodium | Repetir o E0 a cada versão grande |
| 14 | Código gerado por IA aceito sem revisão | Média | Alto | Ninguém sabe explicar um trecho | Teste, medição e revisão antes de juntar |

Para mim, os três mais perigosos são o 1, o 3 e o 6. Os outros têm conserto depois. Esses três, quase não.

---

## 13. Hipóteses que merecem experimentação

| # | Hipótese | Confiança | Teste | O que me faria rejeitar |
|---|---|---|---|---|
| H1 | Rust fica a até 10% de C++ nos nossos laços, depois de ajuste | Média | E1 | Perda acima de 10% na cadeia completa, ou em dois ou mais laços |
| H2 | A chamada entre linguagens não importa por chunk e importa por bloco | Alta | E2 | Custo por chunk acima de 1% da tarefa |
| H3 | Com escolha na GPU, a API quase não muda a mediana. Muda o p99,9 e o envio. | Média | E3, E8 | Vulkan 15% melhor na mediana, ou igual em tudo |
| H4 | Paleta em potência de dois com chunk de 32³ é a melhor forma com carga mista | Média | E4 | Outra forma ganhar em memória e tempo ao mesmo tempo |
| H5 | Juntar faces perto do jogador não compensa | Média | E5 | Ganho de 15% ou mais no quadro completo com conteúdo real |
| H6 | Luz fora da malha reduz o trabalho por edição sem pesar na GPU | Baixa a média | E5, E7 | Mais de 5% de GPU a mais, ou imagem pior |
| H7 | Trocar ponteiro ganha de travas quando há escritores | Média | E6 | Diferença menor que o ruído |
| H8 | O quadro só fica estável com threads de cálculo abaixo do número de threads livres | Alta | E6, E8 | Estabilidade igual com todas as threads ocupadas |
| H9 | Dá para mostrar uma edição em até 8,3 ms, e em até 16,7 ms durante carregamento pesado | Média | E7 | p99 acima desses limites com a fila urgente ligada |
| H10 | O gerador dá o mesmo resultado em qualquer processador | Média | E9 | Um único bloco diferente |
| H11 | A pirâmide de chunks alcança 16 mil blocos com menos de 1 ms de GPU | Baixa a média | E10 | Mais de 2 ms, ou perda visível de construções |
| H12 | SQLite em WAL atende o salvamento sem afetar o jogo | Alta | E11 | Qualquer corrupção, ou p99 do quadro pior durante o salvamento |
| H13 | Uma thread de simulação bem feita segura 100 jogadores espalhados | Baixa | E12 | p99 do passo de 60 Hz acima de 8,3 ms, metade do orçamento |
| H14 | Mods isolados custam menos de 10% do tick com interface em lote | Média | E13 | Acima de 20% num mod realista |

---

## 14. Programa de experimentos e benchmarks

Isto é pesquisa. Nenhum destes programas vira o jogo. O código serve para medir e depois pode ser descartado.

### 14.1 Regras comuns a todos

**Antes de medir**

1. Registrar processador, placa, memória, versão do sistema, do driver, do compilador e as opções de compilação.
2. Fixar resolução, plano de energia e taxa do monitor. Desligar sincronização vertical, limitadores e sobreposições.
3. Fechar programas de fundo. Aquecer por 60 segundos.
4. Anotar a semente e a versão do mundo de teste.

**Durante**

5. Alternar as opções em ordem sorteada (A, C, B, B, A, C...), para que calor e tarefas do sistema não favoreçam uma delas.
6. Repetir o programa inteiro pelo menos 10 vezes, e não só o laço interno. **[Terceiros]** Detalhes do ambiente que parecem inofensivos podem inverter uma conclusão. Num levantamento de 133 artigos, nenhum com resultados experimentais tratava disso direito ([Mytkowicz e outros, 2009][mytkowicz]).
7. Uma medição por vez no computador.

**Depois**

8. Publicar dados brutos, código e um texto com o que deu errado.
9. Informar mediana, intervalo de confiança de 95% e tamanho do efeito. Diferença menor que o intervalo é empate. O método segue [Kalibera e Jones (2013)][kalibera].
10. Outra pessoa da equipe repete antes de a decisão ser tomada.

### 14.2 Como comparar com o Minecraft

**O que controlar**

| Fator | Como |
|---|---|
| Hardware e drivers | A mesma máquina no mesmo dia. Relatar versões. **[Fato]** Segundo o código do Sodium, os drivers da NVIDIA e da AMD reconhecem o Minecraft e mudam de comportamento ([`Workarounds.java:65`][so-work]). Anotar o perfil que o driver aplica a cada jogo. |
| Resolução | 1920×1080 em tela cheia exclusiva ou sem borda, igual nos dois. Repetir em 1440p. |
| Configurações gráficas | Lista escrita, com captura da tela de opções. Dois perfis: mínimo e bonito. |
| Distância de renderização | Em blocos, e não em chunks. Testar 192, 384 e 512. |
| Complexidade geométrica | O mesmo terreno nos dois. Exportar uma área do Minecraft por ferramenta própria e reproduzir a geometria. Contar as faces visíveis e relatar. |
| Entidades | Zero, 100 e 500, em posições fixas |
| Estado do mundo | Cópia do mesmo mundo, com o tempo e o clima parados |
| Carga de simulação | Simulação ligada e desligada, em medições separadas |
| Movimentação | Percurso gravado: parado, giro de 360°, corrida, voo a 20 e a 60 blocos por segundo |
| Geração e modificação | Três casos: mundo já gerado, mundo novo e explosões repetidas |
| Mods e versões | Minecraft 26.4 puro e com Sodium `mc26.4-0.9.4`, em Vulkan e em OpenGL |
| Sincronização e limitadores | Desligados e confirmados pelo PresentMon |

Usar só blocos comuns na reprodução. As texturas são nossas. Nada do Minecraft entra no nosso repositório.

**O que medir**

| Métrica | Definição | Ferramenta |
|---|---|---|
| Tempo de quadro | p50, p99, p99,9 e máximo | PresentMon |
| 1% e 0,1% low | 1.000 ÷ média, em ms, dos 1% ou 0,1% de quadros mais lentos, com pelo menos 10 mil quadros | Cálculo sobre o PresentMon |
| Quem é o gargalo | Tempo ocupado de CPU e de GPU por quadro | PresentMon, Tracy |
| Latência de interação | Do clique até a mudança na tela | PresentMon e, se houver, sensor de luz |
| Geração e malha | Tempo por chunk e chunks por segundo | Marcação interna |
| RAM e VRAM | Pico e valor estável após 10 minutos | Sistema e consulta de orçamento |
| Carregamento | Tempo até o mundo completo no raio; buracos vistos no percurso | Marcação interna, vídeo |
| Salvamento | p99 da gravação; efeito no quadro | Marcação interna |
| Ticks | p50, p99 e atrasos por minuto | Marcação interna |
| Servidor | CPU, RAM e banda por jogador | Sistema, robôs jogadores |
| Energia | Joules por quadro, com o FPS travado em 240 | Consumo de GPU e CPU no PresentMon |

O PresentMon registra tempo de quadro, atraso até a tela, clique até a tela e consumo ([documentação][presentmon]).

### 14.3 Os experimentos

Cada ficha tem os mesmos dez itens e, no fim, o resultado que me faria abandonar a hipótese.

#### E0. Medir a referência

1. **Pergunta:** Quanto tempo o Minecraft gasta por quadro, em condições escritas?
2. **Hipótese:** A maior parte do tempo está na GPU com distância longa, e na CPU com distância curta.
3. **Alternativas:** Versão 26.4 pura e com Sodium; Vulkan e OpenGL.
4. **Fica fixo:** Máquina, mundo, percurso e opções da tabela 14.2.
5. **Carga:** Planície, montanha, floresta, caverna, vila com 100 entidades e voo em mundo novo.
6. **Métricas:** Todas as da tabela 14.2.
7. **Método:** PresentMon em 10 execuções de 60 segundos por caso, em ordem sorteada.
8. **Erros possíveis:** Sobreposição do lançador, driver que trata o Minecraft de forma especial, coletor de lixo do Java, diferença entre a primeira e a segunda visita ao mesmo lugar.
9. **Critério:** Resultado aceito se duas sessões, em dias diferentes, diferirem menos de 5% na mediana.
10. **Efeito na decisão:** Define os números das metas A, B e C.

**Rejeita:** se a CPU for o gargalo também com distância longa, a minha ênfase em GPU está errada para essa comparação.

#### E1. Rust contra C++

1. **Pergunta:** Quanto Rust perde ou ganha nos nossos laços, e quanto custa trabalhar em cada um?
2. **Hipótese:** (H1) Rust fica a até 10% de C++ nos nossos laços, depois de ajuste.
3. **Alternativas:** Rust direto, Rust ajustado, C++ com Clang, C++ com MSVC. Mesmo algoritmo, escrito e revisado por quem domina cada linguagem.
4. **Fica fixo:** Mesmo LLVM em Rust e Clang, mesmas instruções permitidas (AVX2), mesmos dados de entrada.
5. **Carga:** Quatro laços: malha com bits, propagação de luz, ruído 3D e leitura de paleta. Depois, os quatro ligados numa cadeia.
6. **Métricas:** Tempo por chunk, instruções, falhas de cache, tamanho do binário, tempo de compilação do zero e após mudar uma linha.
7. **Método:** 10 processos por versão, 1.000 chunks reais por processo, resultado conferido bit a bit.
8. **Erros possíveis:** Um código mais bem cuidado que o outro; opções de compilação diferentes; dados que cabem na cache.
9. **Critério:** Diferença relevante: acima de 5% na cadeia completa. Compilação após mudar uma linha: até 10 segundos.
10. **Efeito na decisão:** Até 5%, decide-se por segurança e ferramentas. Entre 5% e 10%, pesa também o tempo de compilação. Acima de 10%, C++ passa à frente.

**Rejeita H1:** perda acima de 10% na cadeia completa ou em dois ou mais laços, mesmo depois do ajuste.

#### E2. Fronteira entre linguagens

1. **Pergunta:** Quanto custa passar um chunk de Rust para C++ e de volta?
2. **Hipótese:** (H2) A chamada entre linguagens não importa por chunk e importa por bloco.
3. **Alternativas:** Uma chamada por bloco, por linha e por chunk; com e sem otimização entre linguagens; ponteiro direto contra cópia.
4. **Fica fixo:** O mesmo cálculo dos dois lados.
5. **Carga:** Malha de 1.000 chunks e uma consulta de colisão.
6. **Métricas:** Tempo por chunk, instruções por chamada, linhas de código `unsafe`, tempo de compilação somado.
7. **Método:** Como no E1. Incluir um pânico e uma exceção provocados na fronteira.
8. **Erros possíveis:** O compilador remover a chamada; medir só o caso ideal.
9. **Critério:** Aceitável se a fronteira custar menos de 1% da tarefa.
10. **Efeito na decisão:** Confirma ou derruba a regra "bibliotecas sim, núcleo dividido não".

**Rejeita H2:** chamada por chunk acima de 1%, ou falha não contida ao cruzar a fronteira.

#### E3. APIs gráficas

1. **Pergunta:** O que muda entre OpenGL 4.6, Vulkan 1.3 e wgpu na mesma cena, com os mesmos shaders?
2. **Hipótese:** (H3) Com escolha na GPU, a API quase não muda a mediana. Muda o p99,9 e o envio.
3. **Alternativas:** As três, com escolha na GPU, 8 bytes por face e oclusão em duas fases.
4. **Fica fixo:** Dados, ordem de desenho, formato de tela e quadros em espera.
5. **Carga:** Raios de 256, 768 e 1.280, no chão e do alto, com e sem envio de 1 MiB por quadro.
6. **Métricas:** p50, p99, p99,9, CPU por quadro, GPU por quadro, clique até a tela, linhas de código e defeitos encontrados.
7. **Método:** 10 execuções por caso, em pelo menos uma placa NVIDIA, uma AMD e uma Intel.
8. **Erros possíveis:** Driver de OpenGL da NVIDIA muito otimizado; camadas de validação ligadas por engano; formatos de tela diferentes.
9. **Critério:** Diferença relevante: 10% na mediana ou 20% no p99,9.
10. **Efeito na decisão:** Se wgpu ficar a menos de 10%, ele vira o candidato principal pela economia de trabalho.

**Rejeita H3:** Vulkan mais de 15% à frente na mediana, ou sem vantagem em nada.

#### E4. Representação de chunks

1. **Pergunta:** Qual forma serve melhor quando todas as cargas acontecem juntas?
2. **Hipótese:** (H4) Paleta em potência de dois com chunk de 32³ é a melhor forma com carga mista.
3. **Alternativas:** Densa, paleta em potência de dois, paleta exata e grupos de 4³ com valor padrão. Chunks de 16, 32 e 64.
4. **Fica fixo:** Os mesmos mundos e a mesma sequência de operações gravada.
5. **Carga:** Três mundos: natural, cidade construída e "arte de pixels" com centenas de tipos. Mistura de 90% leitura, 9% malha e 1% escrita, e depois 50% escrita.
6. **Métricas:** RAM, tempo por operação (p50 e p99), tempo de malha, custo de recompactar.
7. **Método:** 10 execuções, com 1, 4 e 8 threads.
8. **Erros possíveis:** Mundo sintético fácil demais; medir com tudo na cache.
9. **Critério:** Escolhe-se quem fica até 10% do melhor em todas as cargas, e não quem vence uma.
10. **Efeito na decisão:** Define o formato central do mundo.

**Rejeita H4:** outra forma com menos memória e menos tempo nas cargas mistas.

#### E5. Malha e luz

1. **Pergunta:** Juntar faces compensa? E guardar a luz fora da malha?
2. **Hipótese:** (H5) Juntar faces perto do jogador não compensa. (H6) Luz fora da malha reduz o trabalho por edição sem pesar na GPU.
3. **Alternativas:** Quatro combinações: com e sem junção, com luz na malha e com luz à parte.
4. **Fica fixo:** Mesmo mundo, mesma iluminação, mesma câmera.
5. **Carga:** Os três mundos do E4, com luz de tochas e luz suave.
6. **Métricas:** Faces, tempo de malha, GPU por quadro, memória, diferença de imagem.
7. **Método:** 10 execuções. Comparação de imagem pixel a pixel e inspeção a olho.
8. **Erros possíveis:** Blocos lisos demais no teste; triângulos com emendas visíveis na junção.
9. **Critério:** A junção precisa dar 15% no quadro completo. A luz à parte pode custar até 5% de GPU.
10. **Efeito na decisão:** Define o formato da face e o caminho da luz.

**Rejeita H5 ou H6:** os limites do item 9 no sentido contrário.

#### E6. Paralelização

1. **Pergunta:** Como dividir o trabalho sem prejudicar o quadro?
2. **Hipótese:** (H7) Trocar ponteiro ganha de travas quando há escritores. (H8) O quadro só fica estável com threads de cálculo abaixo do número de threads livres.
3. **Alternativas:** Troca de ponteiro, trava por chunk e trava por região. Fila única contra fila por thread. De 1 a 24 threads. Prioridade normal e baixa.
4. **Fica fixo:** Mesma lista de tarefas e a mesma cena sendo desenhada.
5. **Carga:** Malha contínua com 0, 10 e 1.000 edições por segundo.
6. **Métricas:** Tarefas por segundo, p99 do quadro, tempo de espera por trava, consumo de energia.
7. **Método:** 10 execuções por ponto. Repetir num processador com núcleos de tipos diferentes.
8. **Erros possíveis:** O sistema mudar threads de núcleo; frequência variando com o calor.
9. **Critério:** Vale a configuração com maior vazão entre as que mantêm o p99 do quadro a até 10% do caso sem trabalho de fundo.
10. **Efeito na decisão:** Define o tamanho do conjunto de threads e o modo de ler o mundo.

**Rejeita H7:** empate entre as três formas com 1.000 edições por segundo. **Rejeita H8:** quadro estável com todas as threads ocupadas.

#### E7. Edição em tempo real

1. **Pergunta:** Quanto tempo passa entre o clique e o bloco novo na tela?
2. **Hipótese:** (H9) Dá para mostrar uma edição em até 8,3 ms, e em até 16,7 ms durante carregamento pesado.
3. **Alternativas:** Fila comum contra fila urgente; esperar a luz contra mostrar antes; luz na malha contra luz à parte.
4. **Fica fixo:** Mesma cena, mesma sequência de cliques.
5. **Carga:** Um bloco no centro, um no canto do chunk, uma tocha, um teto aberto e uma explosão de 5 mil blocos. Com e sem carregamento pesado.
6. **Métricas:** ms até a malha pronta, até o envio e até a tela (p50 e p99); chunks refeitos por edição.
7. **Método:** 1.000 edições por caso.
8. **Erros possíveis:** Medir só a malha e esquecer a fila e a exibição.
9. **Critério:** p99 até 8,3 ms sem carga e até 16,7 ms com carga.
10. **Efeito na decisão:** Define prioridades e a ordem entre luz e malha.

**Rejeita H9:** p99 acima de qualquer um dos dois limites com a fila urgente ligada.

#### E8. Carregamento e estabilidade

1. **Pergunta:** Dá para voar a 60 blocos por segundo sem travada?
2. **Hipótese:** (H3) Com escolha na GPU, a API quase não muda a mediana. Muda o p99,9 e o envio. (H8) O quadro só fica estável com threads de cálculo abaixo do número de threads livres. Agora com o sistema todo ligado.
3. **Alternativas:** Vulkan com fila de transferência contra fila única. Limite de envio em ms fixos contra fração do quadro. Também uma engine pronta com extensão voxel.
4. **Fica fixo:** Mesmo gerador, mesmo percurso, mesmo raio.
5. **Carga:** Voo reto, zigue-zague, teletransporte e volta ao mesmo lugar.
6. **Métricas:** p99, p99,9, quadros acima de 4,2 e 8,3 ms, buracos visíveis, tarefas canceladas, RAM e VRAM.
7. **Método:** 10 execuções de 120 segundos. Repetir limitando a 4 núcleos, 8 GB de RAM e 2 GB de VRAM.
8. **Erros possíveis:** Mundo já em cache; gerador simples demais.
9. **Critério:** Meta C da seção 2.4.
10. **Efeito na decisão:** Se a engine pronta cumprir a meta C, a estratégia 1 volta para a mesa.

**Rejeita:** se nenhuma variante cumprir a meta C com raio de 512, a arquitetura da seção 8 precisa mudar.

#### E9. Geração determinística

1. **Pergunta:** A mesma semente dá o mesmo mundo em qualquer processador e em qualquer ordem?
2. **Hipótese:** (H10) O gerador dá o mesmo resultado em qualquer processador.
3. **Alternativas:** Ruído em `f32` com AVX2, SSE e sem SIMD; ponto fixo na decisão final; FastNoise2 contra versão própria.
4. **Fica fixo:** Semente e versão do gerador.
5. **Carga:** 10 mil chunks em ordem sorteada, com 1, 4 e 12 threads.
6. **Métricas:** Hash por chunk, tempo por chunk, diferença entre baixa resolução e detalhe completo.
7. **Método:** Rodar em processadores Intel, AMD e Apple.
8. **Erros possíveis:** Testar só um processador; comparar por imagem em vez de hash.
9. **Critério:** Zero diferenças.
10. **Efeito na decisão:** Define se dá para confiar em vírgula flutuante no gerador.

**Rejeita H10:** um único bloco diferente.

#### E10. Distância longa

1. **Pergunta:** Até onde a vista chega dentro do orçamento?
2. **Hipótese:** (H11) A pirâmide de chunks alcança 16 mil blocos com menos de 1 ms de GPU.
3. **Alternativas:** Pirâmide de chunks, colunas com camadas e, como pesquisa, SVDAG com raios.
4. **Fica fixo:** Mesmo mundo, câmera e resolução.
5. **Carga:** Raios de 1.024, 4.096 e 16.384, no chão e a 200 blocos de altura, com e sem construções altas.
6. **Métricas:** GPU por quadro, RAM, VRAM, disco, tempo até completar a vista, tempo para uma mudança aparecer longe.
7. **Método:** 10 execuções. Comparar com uma imagem de referência em detalhe completo.
8. **Erros possíveis:** Mundo sem construções; não ver o "salto" entre níveis em movimento.
9. **Critério:** Até 1 ms de GPU a 16.384 blocos e nenhuma construção de 8 blocos ou mais sumindo a 1.024.
10. **Efeito na decisão:** Escolhe a técnica de distância e as exigências do gerador.

**Rejeita H11:** mais de 2 ms, ou perda evidente de construções.

#### E11. Persistência e queda

1. **Pergunta:** O mundo sobrevive a uma queda no pior momento?
2. **Hipótese:** (H12) SQLite em WAL atende o salvamento sem afetar o jogo.
3. **Alternativas:** SQLite com `NORMAL` e com `FULL`, arquivo por região com troca atômica. zstd, LZ4 e zstd com dicionário.
4. **Fica fixo:** Mesmo mundo e mesma sequência de mudanças.
5. **Carga:** Edição normal, explosões e 100 jogadores simulados. Um caso que move itens entre baú e inventário sem parar.
6. **Métricas:** p99 da gravação, efeito no quadro, tamanho, itens duplicados ou perdidos, segundos perdidos.
7. **Método:** 500 processos mortos em momentos sorteados e 200 desligamentos forçados de máquina virtual.
8. **Erros possíveis:** A máquina virtual mentir sobre `fsync`; testar só com SSD rápido.
9. **Critério:** Zero corrupção e zero duplicação. Até 5 segundos perdidos.
10. **Efeito na decisão:** Confirma ou troca o SQLite.

**Rejeita H12:** uma corrupção, ou piora de mais de 10% no p99 do quadro durante o salvamento.

#### E12. Escala da simulação e da rede

1. **Pergunta:** Quantos jogadores e entidades cabem numa thread? E em regiões?
2. **Hipótese:** (H13) Uma thread de simulação bem feita segura 100 jogadores espalhados.
3. **Alternativas:** Uma thread contra regiões. Envio de estado simples contra envio por importância.
4. **Fica fixo:** Mesmas regras, mesmo mundo, robôs com roteiros gravados.
5. **Carga:** 10, 50, 100 e 200 robôs, espalhados e todos juntos em combate. De 1.000 a 20.000 entidades. Rede simulada com 50 e 150 ms e 2% de perda.
6. **Métricas:** p50 e p99 do tick, banda por jogador, RAM, golpes que o atacante viu acertar e o servidor negou.
7. **Método:** 10 minutos por caso, 5 repetições, robôs em outra máquina.
8. **Erros possíveis:** Robôs previsíveis demais; rede local perfeita.
9. **Critério:** Meta F da seção 2.4.
10. **Efeito na decisão:** Diz se regiões entram na primeira versão ou depois.

**Rejeita H13:** p99 do passo de 60 Hz acima de 8,3 ms com 100 jogadores espalhados.

#### E13. Mods

1. **Pergunta:** Quanto custa isolar mods, e o isolamento segura um mod hostil?
2. **Hipótese:** (H14) Mods isolados custam menos de 10% do tick com interface em lote.
3. **Alternativas:** Luau, WebAssembly com Wasmtime e código nativo como referência. Uma chamada por bloco contra chamada em lote.
4. **Fica fixo:** As mesmas três regras escritas nas três formas.
5. **Carga:** Plantação que cresce, máquina com muitos blocos e ferramenta que troca 5 mil blocos. Mais um mod que nunca termina e outro que pede memória sem parar.
6. **Métricas:** Tempo por tick, memória, tempo para escrever cada mod, tempo até interromper o mod hostil.
7. **Método:** 10 execuções. Uma pessoa de fora escreve um mod em cada opção.
8. **Erros possíveis:** Mod de teste pequeno demais; quem escreve já conhecer uma das linguagens.
9. **Critério:** Até 10% do tick, com o mod hostil contido em até um tick.
10. **Efeito na decisão:** Escolhe o ambiente de mods.

**Rejeita H14:** mais de 20% do tick num mod realista em lote.

### 14.4 Ordem sugerida

```mermaid
flowchart LR
  E0["E0 Referência"] --> E3["E3 APIs"]
  E1["E1 Rust e C++"] --> E2["E2 Fronteira"]
  E1 --> E4["E4 Chunks"]
  E4 --> E5["E5 Malha e luz"]
  E4 --> E6["E6 Threads"]
  E3 --> E8["E8 Carregamento"]
  E6 --> E8
  E9["E9 Geração"] --> E8
  E5 --> E7["E7 Edição"]
  E8 --> E10["E10 Distância"]
  E9 --> E10
  E11["E11 Persistência"]
  E12["E12 Simulação e rede"] --> E13["E13 Mods"]
```

E0, E1, E9 e E11 não dependem de nada e podem ser feitos em qualquer ordem. São também os mais baratos. O E8 é o mais importante, porque é o primeiro a testar o sistema inteiro.

---

## 15. Recomendações fundamentadas

Nenhuma destas é decisão. Cada uma traz o motivo, o ponto fraco e o custo de voltar atrás.

### 15.1 As doze recomendações

**R1. Trocar a meta de FPS pelas seis metas da seção 2.4.** Confiança alta.

- *Por quê:* o FPS esconde travadas (3.6) e rende cada vez menos (2.2).
- *Ponto fraco:* "três vezes o Minecraft" é fácil de contar às pessoas. Seis metas, não.
- *Voltar atrás:* não custa nada.

**R2. Núcleo voxel próprio sobre bibliotecas prontas.** Confiança alta.

- *Por quê:* mundo, malha, envio e tarefas definem o desempenho, e são justamente o que uma engine pronta não deixa controlar (6.1). O resto não nos diferencia.
- *Ponto fraco:* ficamos sem editor, sem importação de modelos e sem interface pronta.
- *Voltar atrás:* caro depois de meses. Por isso o E8 inclui uma engine pronta na comparação.

**R3. Rust no núcleo.** Confiança média.

- *Por quê:* muitas threads lendo um mundo que muda, servidor exposto a estranhos e equipe pequena são três casos em que o compilador ajuda muito (5.4). A evidência publicada aponta diferença de desempenho pequena e ajustável (5.3).
- *Ponto fraco:* não medi Rust. A compilação lenta e a depuração mais fraca são reais.
- *Voltar atrás:* muito caro com o núcleo pronto. É a decisão que mais precisa de experimento antes (E1).

**R4. Não dividir o nosso código entre Rust e C++.** Confiança alta.

- *Por quê:* a chamada custa pouco, mas os dois sistemas de compilação, teste e depuração custam para sempre (5.6). Nenhum subsistema mostrou ganho que pague isso.
- *Ponto fraco:* se um laço importante ficar lento em Rust, não teremos a saída pronta.
- *Voltar atrás:* barato. Se as interfaces internas forem grossas, dá para trocar uma peça depois.

**R5. Vulkan 1.3 como única API gráfica.** Confiança média para alta.

- *Por quê:* cobertura larga, padrão ativo e caminho para o Mac (4.1 e 4.2). O ganho que espero está no envio, no ritmo e na latência, e não no FPS médio (6.4).
- *Ponto fraco:* esse ganho ainda é hipótese. Meu teste em OpenGL foi muito bem, e o wgpu entregaria parte disso com menos trabalho.
- *Voltar atrás:* custo médio, se o desenho estiver dividido por função.

**R6. Mundo em chunks de 32³ com paleta, separado do desenho.** Confiança média.

- *Por quê:* sete vezes menos memória que a forma densa, com leitura mais rápida em mundo grande (7.3).
- *Ponto fraco:* meu mundo tem só 24 tipos, contando o ar. Cidades e desenhos feitos de blocos podem mudar a conta. E aumentar a paleta é lento.
- *Voltar atrás:* barato enquanto o número 32 ficar escondido. Se ele aparecer na interface de mods ou no arquivo salvo, vira permanente.

**R7. Oito bytes por face, sem juntar faces perto, com oclusão em duas fases.** Confiança média para alta.

- *Por quê:* 16 vezes menos memória de malha (7.12), e a oclusão levou a GPU de 1,85 para 0,23 ms no chão (7.11).
- *Ponto fraco:* medi numa placa só, com blocos cheios. Escadas, plantas e modelos precisam de um segundo caminho.
- *Voltar atrás:* barato. A malha é derivada e pode ser refeita.

**R8. Regras de concorrência desde o primeiro dia.** Confiança alta.

- *O quê:* um escritor por região, versão em cada chunk, nenhum estado global nas regras.
- *Por quê:* Voxel Tools, Folia e Luanti mostram quanto custa corrigir isso depois (seção 10).
- *Ponto fraco:* pede disciplina numa fase em que o resultado não aparece.
- *Voltar atrás:* abrir mão é fácil. Acrescentar depois é que não é.

**R9. Servidor autoritativo, com o modo de um jogador em cima dele.** Confiança alta.

- *Por quê:* evita manter dois jogos diferentes. Mods e regras funcionam igual nos dois modos.
- *Ponto fraco:* o modo de um jogador gasta um pouco mais de memória e precisa esconder o atraso de um tick.
- *Voltar atrás:* muito caro, nos dois sentidos.

**R10. Gerador puro, com versão e com resposta em baixa resolução.** Confiança alta.

- *Por quê:* sem isso não há distância longa (7.17), nem geração em paralelo, nem mundos que sobrevivem a atualizações (8.10).
- *Ponto fraco:* proíbe truques que dependem do que já foi gerado ao redor.
- *Voltar atrás:* caro depois que existirem mundos de jogadores.

**R11. SQLite em WAL, salvando só o que mudou, com jogador e mundo na mesma transação.** Confiança média.

- *Por quê:* a recuperação já foi testada por outros. No meu teste, a vazão ficou entre 14 e 19 vezes a que o voo rápido pede (9.1).
- *Ponto fraco:* pausas de cerca de 40 ms e um escritor por vez.
- *Voltar atrás:* custo médio. O formato do chunk não depende do banco.

**R12. Mods por dados primeiro. Depois, script isolado no servidor.** Confiança média.

- *Por quê:* a maior parte do conteúdo não precisa de código, e código sem isolamento já causou estrago real (9.8).
- *Ponto fraco:* quem faz mods visuais vai pedir código no cliente, e essa proposta só atende em parte.
- *Voltar atrás:* caro, porque passa a existir uma comunidade em cima.

### 15.2 O que eu não faria agora

- SVDAG ou traçado de raios como base do desenho.
- Mesh shaders.
- Uma camada para trocar de API gráfica.
- ECS, formato de arquivo ou sistema de mods inventados por nós.
- Servidor dividido em várias máquinas.
- Editor visual.
- Qualquer otimização antes de existir o percurso de teste gravado do E0.

### 15.3 Onde eu posso estar errada

- **Meu mundo de teste é bonzinho.** Blocos cheios, poucos tipos, nenhuma construção e o mesmo pedaço repetido até o horizonte.
- **Testei uma placa só.** O driver de OpenGL da NVIDIA é muito trabalhado. AMD, Intel e Apple podem inverter conclusões, principalmente sobre leitura direta de vértices e oclusão.
- **Não escrevi Rust nem Vulkan nesta investigação.** R3 e R5 são as recomendações que menos testei.
- **Cubyz pesou no meu olhar.** Cheguei a um desenho parecido com o dele. Pode ser porque é bom, ou porque foi um dos que mais estudei.
- **Li o código dos outros, mas não rodei nada.** O que descrevo é o que o código diz fazer.

### 15.4 A ordem que eu seguiria

1. E0, E1, E9 e E11, que não dependem de nada.
2. E3 e E4.
3. E5, E6 e E8.
4. Reunião da equipe para fechar linguagem, API e formato do mundo, com os números na mesa.
5. E2, E7, E10, E12 e E13, que podem acontecer com o jogo já em construção.

Quase todos rodam sozinhos e geram tabelas. O E0 é o único que precisa do Arthur, para sabermos em que condições ele mediu os 1.000 a 2.000 FPS.

---

## 16. Questões que permanecem em aberto

| # | Questão | Por que importa | Quem ou o que responde |
|---|---|---|---|
| 1 | Em que versão, distância, resolução e cena o Minecraft faz de 1.000 a 2.000 FPS? | Sem isso, as metas A e B não têm número | Arthur e E0 |
| 2 | Qual é a máquina mais fraca que vamos atender? | Define a base do Vulkan, a memória e o modo bonito | Equipe |
| 3 | Qual será o centro do jogo? | Horizonte enorme puxa o E10. Luz como regra puxa o E5. Mundo vivo puxa o E12. | Equipe |
| 4 | Haverá console ou celular? | Pode mudar a linguagem e a API | Arthur |
| 5 | O nosso código será aberto ou fechado? | Define quais projetos podemos reaproveitar | Arthur |
| 6 | O mundo terá limite de altura? | Muda a chave do chunk, a luz do céu e os níveis de detalhe | Equipe |
| 7 | Quantos blocos não serão cubos cheios? | Escadas, cercas e plantas usam outro caminho de desenho e colisão | Equipe |
| 8 | Quantos jogadores por servidor? | Define se regiões entram cedo | Equipe e E12 |
| 9 | Quem calcula o terreno distante no multiplayer? | Ver a explicação abaixo | Experimento novo |
| 10 | Qual biblioteca de interface usar? | Inventário, texto, idiomas e acessibilidade dão muito trabalho | Pesquisa à parte |
| 11 | Quanta energia o jogo gasta? | Notebook e ruído | E0 e E6 |
| 12 | Como AMD, Intel e Apple se comportam? | Só medi NVIDIA | E3 e E8 |
| 13 | A luz fora da malha funciona com luz colorida e suave? | É a minha maior aposta de diferença técnica | E5 |

**Sobre a questão 9.** Se o cliente gerar sozinho o terreno distante, economiza muita banda. Mas ele precisa da semente, e quem tem a semente consegue achar minérios e estruturas. Se o servidor gerar e enviar, protege a semente e paga em processamento e banda. Um meio-termo possível: semente separada para relevo e para recursos, com a segunda guardada no servidor. **[Proposta]** Não encontrei esse caso bem documentado nos projetos que li.

---

## 17. Referências bibliográficas e técnicas

Todas consultadas em 29 de dezembro de 2026, salvo indicação. Quando a fonte tem versão ou data própria, ela aparece junto.

### 17.1 Especificações e documentação oficial

**Vulkan, OpenGL, Direct3D e abstrações**

- Khronos. [Vulkan Introduces Roadmap 2026 and New Descriptor Heap Extension][kh-roadmap]. Janeiro de 2026.
- Khronos. [From Portability to Conformance: A New Chapter for Layered Vulkan on Apple][kh-apple]. Novembro de 2026.
- Khronos. [VK_EXT_present_timing: the Journey to State-of-the-Art Frame Pacing in Vulkan][kh-present]. Dezembro de 2025.
- Khronos. [Registro do OpenGL][gl-registry]. Especificação 4.6, maio de 2022.
- LunarG. [KosmicKrisp Achieves Vulkan 1.4 Conformance on Apple Silicon][lunarg-kk]. Setembro de 2026.
- Apple. [About OpenGL for OS X][apple-gl]. Aviso de descontinuação.
- Microsoft. [DirectX 12 Agility SDK][d3d-agility], versão 1.621.0, e [especificação de Work Graphs][d3d-wg].
- wgpu 31. [Recursos opcionais][wgpu-features], [histórico de mudanças][wgpu-changelog], [issue 1066][wgpu-1066] (várias filas) e [issue 11379][wgpu-11379] (validação do desenho indireto com contagem).
- SDL. [CategoryGPU][sdl-gpu].
- AMD GPUOpen. [RDNA Performance Guide][amd-guide].
- NVIDIA. [Tips and Tricks: Vulkan Dos and Don'ts][nv-vk]. 2019, atualizado em janeiro de 2025.

**Linguagens**

- Rust. [Versão 1.101.0][rust-1101], de 24/12/2026. [Leiaute de tipos][rust-layout]. [`std::simd`][rust-simd]. [Otimização na ligação entre linguagens][rust-lto]. [Rustonomicon, capítulo de FFI][nomicon-ffi]. [Miri][miri].
- Rust. [Rust debugging survey 2026 results][rust-debug] e [Rust compiler performance survey 2025 results][rust-compile].
- Rust Foundation. [Rust/C++ Interop Initiative: Progress Update][rust-interop]. Setembro de 2026.
- Microsoft. [C++ binary compatibility 2015-2026][ms-abi].
- cppreference. [Data-parallel types (SIMD)][cpp-simd], desde o C++26.
- Zig. [Notas da versão 0.17.0][zig-017].
- .NET. [Política de suporte][dotnet-policy] e [Native AOT][dotnet-aot].

**Dados, rede e isolamento**

- SQLite. [Pragmas][sqlite-pragma] e [How To Corrupt An SQLite Database File][sqlite-corrupt].
- IETF. [RFC 9000: QUIC][rfc9000] e [RFC 9221: An Unreliable Datagram Extension to QUIC][rfc9221].
- Wasmtime. [Security][wasm-sec] e [Interrupting Execution][wasm-interrupt].
- Luau. [Embedding a sandboxed Luau virtual machine][luau].
- Bevy. [Introdução][bevy-intro] e [StorageType][bevy-storage].
- Parry. [Voxels][parry-voxels], versão 0.31.1.
- FastNoise2. [README][fastnoise2], versão 1.1.1.
- Intel. [PresentMon, aplicativo de captura][presentmon].

**Jogos e engines**

- Mojang. [Minecraft Java Edition 26.2][mc-262] e [26.4][mc-264].
- Hypixel Studios. [Hytale is saved!][hytale-saved], novembro de 2025. [Modding Strategy and Status][hytale-mods], novembro de 2025. [Hardware Requirements][hytale-req], dezembro de 2025.
- Licenças de [Godot][godot-lic], [Unreal Engine][ue-lic] e [Unity][unity-price].

### 17.2 Código-fonte examinado

Projetos, commits e licenças estão na tabela 10.1. Todos os links para linhas de código apontam para esses commits. Li sem executar.

### 17.3 Artigos científicos

- Amanatides, J.; Woo, A. [A Fast Voxel Traversal Algorithm for Ray Tracing][amanatides]. Eurographics, 1987.
- Careil, V.; Billeter, M.; Eisemann, E. [Interactively Modifying Compressed Sparse Voxel Representations][hashdag]. Computer Graphics Forum, 2020.
- Davis, D.; Pai, K.; Palit, T. [Cross-Layer Characterization and AI-Assisted Diagnosis of C-to-Rust Performance][arx-ferro]. arXiv 2611.33490, novembro de 2026. Ainda sem revisão por pares.
- Fang, Y.; Wang, Q.; Wang, W. [Aokana: A GPU-Driven Voxel Rendering Framework for Open World Games][aokana]. Proc. ACM Comput. Graph. Interact. Tech., 2025.
- Gunther, N. J. [A General Theory of Computational Scalability Based on Rational Functions][usl]. arXiv 0808.1431, 2008.
- Kalibera, T.; Jones, R. [Rigorous Benchmarking in Reasonable Time][kalibera]. ISMM, 2013.
- Kämpe, V.; Sintorn, E.; Assarsson, U. [High Resolution Sparse Voxel DAGs][svdag]. ACM Transactions on Graphics, 2013.
- Losasso, F.; Hoppe, H. [Geometry clipmaps: Terrain rendering using nested regular grids][clipmap]. SIGGRAPH, 2004.
- McGuire, M.; Bavoil, L. [Weighted Blended Order-Independent Transparency][wboit]. JCGT, 2013.
- Mytkowicz, T.; Diwan, A.; Hauswirth, M.; Sweeney, P. F. [Producing Wrong Data Without Doing Anything Obviously Wrong!][mytkowicz]. ASPLOS, 2009. Li só o resumo.
- Pillai, T. S. e outros. [All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications][alice]. OSDI, 2014.
- Yuan, Z. e outros. [Where Does the Performance Go? Understanding and Recovering Performance Regressions in C-to-Rust Translation][arx-crust]. arXiv 2610.23044, outubro de 2026. Ainda sem revisão por pares.
- Zhang, Y. e outros. [Towards Understanding the Runtime Performance of Rust][ase22]. ASE, 2022.

### 17.4 Apresentações e relatos de engenharia

- Chajdas, M. [D3D12 & Vulkan: Lessons learned][amd-gdc17]. AMD, GDC 2017.
- Dawson, B. [Floating-Point Determinism][dawson]. Random ASCII, 2013.
- Fiedler, G. [Fix Your Timestep!][gaffer-step] e [State Synchronization][gaffer-state]. Gaffer On Games.
- Ford, T. ['Overwatch' Gameplay Architecture and Netcode][gdc-ow]. GDC 2017. Li só a descrição.
- Fractureiser. [Investigação sobre mods infectados][fractureiser]. 2023.
- Google. [Rust in Android: move fast and fix things][android-2025]. Novembro de 2025.
- Google. [Retrofitting spatial safety to hundreds of millions of lines of C++][hardened]. Novembro de 2024.
- Gustafsson, D. [Voxagon Blog][teardown]. Autor do Teardown.
- Gyrling, C. [Parallelizing the Naughty Dog Engine Using Fibers][gdc-nd]. GDC 2015. Li só a descrição.
- Haar, U.; Aaltonen, S. [GPU-Driven Rendering Pipelines][gdr-2015]. SIGGRAPH 2015.
- Lysenko, M. [Ambient occlusion for Minecraft-like worlds][fps0-ao]. 0 FPS, 2013.
- Panchumarti, J.; Quammen, C. [One PolyData Mapper Instead of Two: Measuring Vertex Pulling on the Desktop][kitware]. Kitware, junho de 2026.
- Spottedleaf. [Starlight, detalhes técnicos][starlight].
- Sutter, H. [Relato da reunião de novembro de 2026 do comitê de C++][sutter].
- tomcc. [The Advanced Cave Culling Algorithm][tomcc]. 2014.
- Valve. [Source Multiplayer Networking][valve-net]. Li pelo resumo da busca, porque a página bloqueia leitura automática.

### 17.5 Dados de mercado e de hardware

- Valve. [Steam Hardware & Software Survey][steam]. Novembro de 2026.
- Willems, S. Vulkan Hardware Database: [extensões][gpuinfo-ext], [recursos 1.0][gpuinfo-10] e [recursos 1.2][gpuinfo-12], só Windows.
- GamingOnLinux. [Notícia da versão 26.4 do Minecraft][gol-264]. Dezembro de 2026.

### 17.6 O que não consegui ler

- A implementação do **Voxy**, por causa da licença.
- O motor do **Vintage Story** e o do **Teardown**, que são fechados.
- O texto completo de Mytkowicz e outros (2009) e os vídeos das duas palestras da GDC.
- Kits de desenvolvimento de consoles, que ficam sob contrato.

---

## Apêndice A. Minhas medições

Feitas em 29 de dezembro de 2026, só para esta pesquisa. O código e os resultados brutos estão na pasta [`medicoes`](../medicoes/), ao lado deste relatório. As tabelas daqui foram geradas direto dos arquivos brutos.

### A.1 Ambiente

| Item | Valor |
|---|---|
| Processador | AMD Ryzen 5 5600, 6 núcleos, 12 threads, 32 MB de cache L3 |
| Memória | 16 GB DDR4-3200 |
| Placa de vídeo | NVIDIA GeForce RTX 4060 de 8 GB, driver 621.14, em PCIe 3.0 com 8 pistas |
| Disco | SSD NVMe |
| Sistema | Windows 11 Pro, compilação 26300 |
| Programas | .NET 10.0.5, OpenGL 4.6, Node.js 24.14.0, SQLite 3.51.2, zstd 1.5.7 |

É o computador em que esta sessão de trabalho roda. Não sei se é o mesmo em que o Arthur mediu o Minecraft.

### A.2 Mundo de teste

- 512×256×512 blocos, semente 20261229, nível do mar em 80.
- Relevo com ruído de Perlin em várias oitavas, cavernas com ruído 3D interpolado, veios de minério, árvores, capim, água e tochas nas cavernas.
- 24 tipos de bloco contando o ar. 61,2% de ar e 38,7% de blocos opacos.
- Dos 2.048 chunks de 32³, 46,4% têm um tipo só.
- Para distâncias maiores que o mundo, o mesmo pedaço se repete lado a lado.

### A.3 Como medi

- **Geração e luz:** o mundo inteiro, com o número de threads fixado. Mediana de sete repetições, depois de uma de aquecimento. Rodei tudo duas vezes. A luz usa sempre uma thread.
- **Representação:** cada estrutura guarda o mundo inteiro. Mesma lista de posições sorteadas para todas. Depois, 400 mil edições em duas etapas.
- **Malha:** 862 chunks com alguma face. Cinco rodadas, alternando os algoritmos. O tempo de cada chunk é a mediana das cinco.
- **Threads:** as threads retiram chunks de um contador comum. Mediana de cinco rodadas.
- **Compressão e gravação:** uma thread, com os chunks não uniformes do mundo.
- **GPU:** janela oculta, desenho fora da tela, sem sincronização vertical e sem exibição. Oito direções de câmera, com 40 quadros de aquecimento e 120 medidos em cada uma. Até três quadros em espera. Tempo de GPU por marcadores de tempo da própria placa.
- **Ritmo:** caso H, raio de 768, câmera no chão, de 5 mil a 10 mil quadros por situação, em duas rodadas.

### A.4 Resultados

**Geração e luz do mundo inteiro, em ms. Entre parênteses, ms por chunk**

| Etapa | Rodada | 1 thread | 2 | 4 | 6 | 12 |
|---|---:|---:|---:|---:|---:|---:|
| Gerar | 1 | 1.502 (0,73) | 866 (0,42) | 552 (0,27) | 445 (0,22) | 393 (0,19) |
| Gerar | 2 | 1.196 (0,58) | 869 (0,42) | 504 (0,25) | 398 (0,19) | 378 (0,18) |
| Iluminar | 1 | 639 (0,31) | — | — | — | — |
| Iluminar | 2 | 603 (0,29) | — | — | — | — |

O mundo saiu idêntico, bloco a bloco, em todos os casos. Minérios, plantas e tochas rodam em sequência no meu código, e isso limita o ganho com mais threads.

**Representação do mundo**

| Chunk | Estrutura | MiB do mundo | Bytes por bloco | Leitura espalhada (ns) | Leitura vizinha (ns) | Desempacotar (ns/bloco) | Codificar chunk (µs) | Escrita, primeiras 200 mil (ns) | Escrita, seguintes (ns) | Bytes por bloco após editar |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 16³ | Densa, 16 bits | 128,2 | 2,00 | 97,0 | 9,0 | 0,08 | 2,9 | 15 | 11 | 2,00 |
| 16³ | Paleta, potência de dois | 15,4 | 0,24 | 35,9 | 9,5 | 0,29 | 8,1 | 1.343 | 167 | 0,47 |
| 16³ | Paleta, bits exatos | 12,7 | 0,20 | 31,3 | 9,5 | 0,83 | 12,2 | 2.496 | 305 | 0,42 |
| 16³ | RLE por coluna | 35,5 | 0,56 | 109,8 | 11,3 | 0,78 | 5,7 | 774 | 628 | 0,57 |
| 16³ | Octree com ponteiros | 34,2 | 0,53 | 44,7 | 11,6 | 1,34 | 25,8 | 184 | 139 | 0,69 |
| 32³ | Densa, 16 bits | 128,0 | 2,00 | 86,0 | 9,9 | 0,06 | 18,1 | 9 | 9 | 2,00 |
| 32³ | Paleta, potência de dois | 18,6 | 0,29 | 24,6 | 9,5 | 0,31 | 73,6 | 1.062 | 54 | 0,68 |
| 32³ | Paleta, bits exatos | 17,1 | 0,27 | 22,4 | 9,7 | 0,84 | 106,3 | 2.651 | 44 | 0,49 |
| 32³ | RLE por coluna | 23,6 | 0,37 | 54,4 | 11,5 | 1,76 | 44,7 | 1.687 | 1.706 | 0,39 |
| 32³ | Octree com ponteiros | 34,0 | 0,53 | 43,4 | 12,9 | 1,32 | 202,2 | 152 | 134 | 0,69 |
| 64³ | Densa, 16 bits | 128,0 | 2,00 | 84,0 | 10,5 | 0,06 | 55,6 | 9 | 7 | 2,00 |
| 64³ | Paleta, potência de dois | 36,0 | 0,56 | 36,7 | 10,5 | 0,36 | 526,8 | 610 | 48 | 0,77 |
| 64³ | Paleta, bits exatos | 23,6 | 0,37 | 26,3 | 10,0 | 0,84 | 953,5 | 1.658 | 43 | 0,52 |
| 64³ | Octree com ponteiros | 34,0 | 0,53 | 57,0 | 17,5 | 1,52 | 1.625,1 | 176 | 168 | 0,69 |

Na primeira execução deste teste, que não guardei em arquivo, a leitura espalhada com 32³ deu 92,9 ns na densa, 38,6 na paleta em potência de dois e 33,7 na paleta exata. As faixas da seção 3.4 incluem essa execução.

**Pior caso: tipos sorteados bloco a bloco, chunk de 32³, em bytes por bloco**

| Tipos sorteados | Densa | Potência de dois | Bits exatos | RLE | Octree |
|---:|---:|---:|---:|---:|---:|
| 1 | 2,00 | 0,00 | 0,00 | 0,19 | 0,00 |
| 2 | 2,00 | 0,13 | 0,13 | 2,13 | 4,53 |
| 4 | 2,00 | 0,25 | 0,25 | 3,10 | 4,57 |
| 16 | 2,00 | 0,50 | 0,50 | 3,83 | 4,57 |
| 64 | 2,00 | 1,02 | 0,76 | 4,01 | 4,57 |
| 256 | 2,00 | 1,02 | 1,02 | 4,05 | 4,57 |
| 1.024 | 2,00 | 2,06 | 1,31 | 4,06 | 4,57 |

**Construção da malha, chunk de 32³**

| Precisa ser igual | Algoritmo | Faces por chunk | Redução | Mediana (µs) | p99 (µs) | Média (µs) |
|---|---|---:|---:|---:|---:|---:|
| Tipo | Bloco a bloco | 2.134 | 1,00× | 201,3 | 216,1 | 179,9 |
| Tipo | Bits, sem juntar | 2.134 | 1,00× | 105,4 | 121,9 | 105,3 |
| Tipo | Guloso escalar | 886 | 2,41× | 246,5 | 331,6 | 240,0 |
| Tipo | Guloso com bits | 886 | 2,41× | 133,4 | 181,4 | 133,8 |
| Tipo e canto | Bloco a bloco | 2.134 | 1,00× | 213,4 | 243,4 | 195,0 |
| Tipo e canto | Bits, sem juntar | 2.134 | 1,00× | 128,1 | 171,9 | 127,5 |
| Tipo e canto | Guloso escalar | 1.592 | 1,34× | 268,7 | 383,3 | 262,5 |
| Tipo e canto | Guloso com bits | 1.592 | 1,34× | 187,0 | 311,3 | 189,6 |
| Tipo, canto e luz | Bloco a bloco | 2.134 | 1,00× | 212,9 | 245,0 | 195,5 |
| Tipo, canto e luz | Bits, sem juntar | 2.134 | 1,00× | 129,3 | 175,3 | 129,2 |
| Tipo, canto e luz | Guloso escalar | 1.706 | 1,25× | 269,9 | 386,2 | 263,5 |
| Tipo, canto e luz | Guloso com bits | 1.706 | 1,25× | 193,9 | 324,3 | 196,6 |
| Tipo, canto e luz suave | Bloco a bloco | 2.134 | 1,00× | 244,5 | 329,7 | 232,7 |
| Tipo, canto e luz suave | Bits, sem juntar | 2.134 | 1,00× | 195,4 | 335,6 | 195,4 |
| Tipo, canto e luz suave | Guloso escalar | 1.728 | 1,23× | 349,9 | 571,9 | 343,9 |
| Tipo, canto e luz suave | Guloso com bits | 1.728 | 1,23× | 272,1 | 501,9 | 273,4 |
| — | Só copiar a borda | — | — | 29,2 | 64,2 | 31,2 |

**Vazão por número de threads, em chunks por segundo (ganho sobre uma thread)**

| Forma de ler o mundo | 1 | 2 | 4 | 6 | 8 | 10 | 12 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Sem trava, guloso com bits | 4.178 (1,00×) | 5.727 (1,37×) | 11.332 (2,71×) | 15.616 (3,74×) | 19.462 (4,66×) | 21.609 (5,17×) | 22.627 (5,42×) |
| Sem trava, bits sem juntar | 6.402 (1,00×) | 10.082 (1,57×) | 16.752 (2,62×) | 21.920 (3,42×) | 29.168 (4,56×) | 31.899 (4,98×) | 33.883 (5,29×) |
| Trava global só na cópia | 4.354 (1,00×) | 5.245 (1,20×) | 9.854 (2,26×) | 14.039 (3,22×) | 17.066 (3,92×) | 18.927 (4,35×) | 19.145 (4,40×) |
| Trava global na tarefa inteira | 4.254 (1,00×) | 4.133 (0,97×) | 4.088 (0,96×) | 4.161 (0,98×) | 4.158 (0,98×) | 4.028 (0,95×) | 4.135 (0,97×) |
| 27 travas de leitura na cópia | 4.017 (1,00×) | 5.781 (1,44×) | 11.929 (2,97×) | 16.624 (4,14×) | 20.227 (5,03×) | 22.744 (5,66×) | 23.301 (5,80×) |

**Chamadas e cópias**

| Medida | Valor |
|---|---:|
| Laço vazio | 0,45 ns |
| Função em C#, sem expansão | 1,36 ns |
| Função em C, chamada sem transição do coletor | 1,59 ns |
| Função em C, chamada comum | 2,72 ns |
| Copiar 64 KiB que já estão na cache | 1,5 µs |
| Copiar 64 KiB alternando entre 512 blocos | 4,0 µs |

**Compressão, média por chunk não uniforme**

| Entrada | Compressor | Bytes antes | Bytes depois | Comprimir (µs) | Descomprimir (µs) |
|---|---|---:|---:|---:|---:|
| Denso | deflate 1 | 65.536 | 3.212 | 128 | 63 |
| Denso | deflate 6 | 65.536 | 1.689 | 492 | 50 |
| Denso | zstd 1 | 65.536 | 2.239 | 127 | 129 |
| Denso | zstd 3 | 65.536 | 2.168 | 159 | 104 |
| Denso | zstd 9 | 65.536 | 1.613 | 521 | 100 |
| Denso | zstd 19 | 65.536 | 1.277 | 18.101 | 115 |
| Índices de 8 bits | deflate 1 | 32.795 | 2.440 | 81 | 38 |
| Índices de 8 bits | deflate 6 | 32.795 | 1.449 | 328 | 31 |
| Índices de 8 bits | zstd 1 | 32.795 | 1.881 | 92 | 73 |
| Índices de 8 bits | zstd 3 | 32.795 | 1.806 | 143 | 73 |
| Índices de 8 bits | zstd 9 | 32.795 | 1.420 | 423 | 60 |
| Índices de 8 bits | zstd 19 | 32.795 | 1.169 | 10.755 | 70 |
| Paleta com bits | deflate 1 | 17.620 | 1.983 | 70 | 25 |
| Paleta com bits | deflate 6 | 17.620 | 1.380 | 210 | 23 |
| Paleta com bits | zstd 1 | 17.620 | 1.663 | 76 | 49 |
| Paleta com bits | zstd 3 | 17.620 | 1.606 | 127 | 46 |
| Paleta com bits | zstd 9 | 17.620 | 1.354 | 283 | 45 |
| Paleta com bits | zstd 19 | 17.620 | 1.188 | 5.670 | 47 |

**Gravação em disco, chunk comprimido de 1.621 bytes em média**

| Forma de gravar | Chunks por gravação | Gravações | Mediana (ms) | p99 (ms) | Máximo (ms) | Chunks por segundo |
|---|---:|---:|---:|---:|---:|---:|
| SQLite WAL, `NORMAL` | 1 | 2.000 | 0,060 | 0,191 | 12,92 | 9.286 |
| SQLite WAL, `NORMAL` | 64 | 263 | 4,339 | 40,677 | 42,12 | 6.714 |
| SQLite WAL, `FULL` | 1 | 2.000 | 0,541 | 0,836 | 11,36 | 1.709 |
| SQLite WAL, `FULL` | 64 | 255 | 5,208 | 38,625 | 39,30 | 6.524 |
| SQLite com diário comum, `FULL` | 1 | 985 | 2,475 | 4,140 | 8,23 | 394 |
| SQLite com diário comum, `FULL` | 64 | 190 | 13,506 | 16,941 | 17,18 | 4.852 |
| Região inteira (831 KiB), sem `fsync` | 1 | 2.000 | 0,727 | 1,214 | 2,77 | 1.289 |
| Região inteira (831 KiB), com `fsync` | 1 | 1.238 | 1,899 | 4,618 | 21,11 | 495 |
| Anexar a um registro, sem `fsync` | 1 | 2.000 | 0,004 | 0,031 | 0,16 | 190.920 |
| Anexar a um registro, com `fsync` | 1 | 2.000 | 0,460 | 0,765 | 7,33 | 2.052 |

**Desenho: mediana do tempo de GPU / tempo médio do quadro, em ms, 1080p quando não indicado**

| Caso | Chão, 256 | Chão, 768 | Alto, 256 | Alto, 768 | Alto, 1.280 |
|---|---:|---:|---:|---:|---:|
| Vazio: só limpar a tela | 0,004 / 0,038 | 0,004 / 0,037 | 0,004 / 0,039 | 0,004 / 0,038 | — |
| A. 32 bytes por vértice, uma chamada por chunk | 0,384 / 0,420 | 3,127 / 3,277 | 0,295 / 0,331 | 3,121 / 3,267 | — |
| B. A com chamada múltipla | 0,385 / 0,420 | 3,129 / 3,276 | 0,296 / 0,329 | 3,124 / 3,268 | — |
| C. B com 20 bytes por vértice | 0,329 / 0,353 | 2,595 / 2,708 | 0,244 / 0,273 | 2,566 / 2,680 | — |
| D. B com 8 bytes por face | 0,313 / 0,340 | 2,517 / 2,635 | 0,241 / 0,269 | 2,510 / 2,630 | — |
| D sem ordenar por distância | 0,316 / 0,344 | 2,519 / 2,640 | 0,242 / 0,270 | 2,514 / 2,635 | — |
| E. D com junção gulosa | 0,251 / 0,269 | 1,992 / 2,083 | 0,179 / 0,203 | 1,965 / 2,063 | 5,242 / 5,471 |
| F. D com escolha na GPU | 0,330 / 0,358 | 2,540 / 2,662 | 0,253 / 0,282 | 2,526 / 2,649 | — |
| G. F com descarte por lado | 0,279 / 0,307 | 1,851 / 1,951 | 0,202 / 0,229 | 1,841 / 1,944 | 4,615 / 4,876 |
| H. G com oclusão em duas fases | 0,142 / 0,164 | 0,229 / 0,219 | 0,180 / 0,207 | 0,906 / 0,944 | 1,731 / 1,847 |
| I. H com junção gulosa | 0,138 / 0,156 | 0,195 / 0,203 | 0,153 / 0,170 | 0,710 / 0,725 | 1,267 / 1,325 |
| J. H com sombra | 0,905 / 0,961 | 1,309 / 1,355 | 0,863 / 0,919 | 1,931 / 2,016 | — |
| H em 960×540 | 0,067 / 0,092 | 0,094 / 0,131 | 0,129 / 0,149 | 0,741 / 0,776 | — |
| H em 2560×1440 | 0,227 / 0,242 | 0,313 / 0,316 | 0,226 / 0,253 | 1,032 / 1,069 | — |

"Chão" é a câmera na altura dos olhos. "Alto" é 60 blocos acima. O número é o raio em blocos. O tempo médio às vezes fica abaixo da mediana da GPU, porque algumas das oito direções têm pouco para desenhar.

**Ritmo dos quadros com trabalho de fundo**

| Rodada | Trabalho de fundo | p50 (ms) | p99 | p99,9 | Máximo | FPS médio | 1% low | 0,1% low | Chunks por segundo | MiB por quadro |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | Sem trabalho de fundo | 0,230 | 0,505 | 2,128 | 2,387 | 4.510 | 677 | 451 | 0 | 0,00 |
| 1 | Envia 8 malhas por quadro | 0,262 | 1,024 | 2,123 | 5,602 | 3.847 | 599 | 380 | 0 | 0,13 |
| 1 | Envia 64 malhas por quadro | 0,482 | 1,785 | 2,025 | 2,229 | 2.038 | 523 | 451 | 0 | 1,04 |
| 1 | 4 threads | 0,227 | 0,457 | 1,817 | 2,378 | 4.511 | 688 | 435 | 15.550 | 0,00 |
| 1 | 6 threads | 0,214 | 0,474 | 2,008 | 2,436 | 4.504 | 670 | 434 | 21.679 | 0,00 |
| 1 | 10 threads | 0,206 | 0,574 | 1,893 | 2,449 | 4.473 | 662 | 423 | 29.024 | 0,00 |
| 1 | 12 threads | 0,008 | 2,949 | 4,250 | 7,107 | 1.709 | 267 | 197 | 32.860 | 0,00 |
| 1 | 24 threads | 0,012 | 8,952 | 10,373 | 13,237 | 486 | 101 | 87 | 32.708 | 0,00 |
| 1 | 10 threads, prioridade baixa | 0,213 | 0,591 | 2,065 | 2,418 | 4.450 | 651 | 425 | 28.058 | 0,00 |
| 1 | 12 threads, prioridade baixa | 0,150 | 1,534 | 1,963 | 2,590 | 3.452 | 577 | 413 | 30.747 | 0,00 |
| 2 | Sem trabalho de fundo | 0,229 | 0,409 | 1,815 | 2,383 | 4.521 | 690 | 457 | 0 | 0,00 |
| 2 | Envia 8 malhas por quadro | 0,262 | 1,022 | 1,976 | 2,234 | 3.853 | 614 | 463 | 0 | 0,13 |
| 2 | Envia 64 malhas por quadro | 0,481 | 1,800 | 2,203 | 2,639 | 2.041 | 517 | 419 | 0 | 1,04 |
| 2 | 4 threads | 0,224 | 0,540 | 1,938 | 2,358 | 4.504 | 672 | 438 | 15.505 | 0,00 |
| 2 | 6 threads | 0,228 | 0,409 | 1,909 | 2,508 | 4.506 | 680 | 426 | 21.783 | 0,00 |
| 2 | 10 threads | 0,203 | 0,619 | 1,866 | 2,400 | 4.473 | 656 | 433 | 29.523 | 0,00 |
| 2 | 12 threads | 0,008 | 2,900 | 4,484 | 6,010 | 1.736 | 265 | 191 | 32.877 | 0,00 |
| 2 | 24 threads | 0,014 | 10,867 | 12,757 | 16,043 | 391 | 85 | 72 | 32.562 | 0,00 |
| 2 | 10 threads, prioridade baixa | 0,221 | 0,546 | 2,171 | 2,723 | 4.408 | 652 | 418 | 28.581 | 0,00 |
| 2 | 12 threads, prioridade baixa | 0,133 | 1,576 | 2,266 | 2,454 | 3.403 | 567 | 421 | 32.017 | 0,00 |

Sem indicação, a prioridade das threads é a normal.

### A.5 Limitações

1. **Uma máquina só.** Nenhum dado de AMD, Intel ou Apple na placa de vídeo.
2. **Uma linguagem só.** C# com compilação em tempo de execução. Nada aqui compara linguagens.
3. **OpenGL só.** Nada aqui compara APIs.
4. **Só o terreno opaco.** Sem céu, água, transparência, entidades, interface, som ou exibição na tela. Um jogo inteiro terá FPS menor.
5. **Mundo sintético e repetido.** Sem construções e com poucos tipos de bloco.
6. **Computador em uso.** O sistema e outros programas rodavam ao mesmo tempo.
7. **O descarte na CPU testa todos os chunks, um por um.** Com uma estrutura hierárquica, o tempo de CPU dos casos A a E seria menor.
8. **O p99 da GPU às vezes sobe cerca de 1,4 ms.** **[Hipótese]** É o compositor do Windows usando a placa. Não confirmei.
9. **A sombra não foi otimizada**, de propósito. É um teto, e não uma estimativa do custo final.

### A.6 Como repetir

As instruções estão em [`medicoes/README.md`](../medicoes/README.md). Todo o teste de CPU roda em poucos minutos. O de GPU precisa de Windows e de uma placa com OpenGL 4.6.

Seguindo essas instruções numa cópia limpa, repeti dois testes. O caso H do alto, com raio de 256, deu de novo 0,180 ms de GPU, com a mesma contagem de faces. As chamadas deram de 1,8 a 2,8 ns, e a cópia de 64 KiB levou de 1,1 a 2,6 µs. Ou seja, nas medidas mais curtas, conte com variação de até um terço entre execuções.

---

<!-- Fontes na web -->

[mc-262]: https://www.minecraft.net/en-us/article/minecraft-java-edition-26-2
[mc-264]: https://www.minecraft.net/en-us/article/minecraft-java-edition-26-4
[gol-264]: https://www.gamingonlinux.com/2026/12/minecraft-java-edition-26-4-deep-freeze-is-out-with-vulkan-as-the-default-lots-of-new-content/
[usl]: https://arxiv.org/abs/0808.1431
[presentmon]: https://github.com/GameTechDev/PresentMon/blob/main/README-CaptureApplication.md
[kh-roadmap]: https://www.khronos.org/blog/vulkan-introduces-roadmap-2026-and-new-descriptor-heap-extension
[lunarg-kk]: https://www.lunarg.com/kosmickrisp-achieves-vulkan-1-4-conformance-on-apple-silicon/
[kh-apple]: https://www.khronos.org/blog/from-portability-to-conformance-a-new-chapter-for-layered-vulkan-on-apple
[kh-present]: https://www.khronos.org/blog/vk-ext-present-timing-the-journey-to-state-of-the-art-frame-pacing-in-vulkan
[wgpu-features]: https://docs.rs/wgpu/latest/wgpu/struct.Features.html
[wgpu-1066]: https://github.com/gfx-rs/wgpu/issues/1066
[wgpu-11379]: https://github.com/gfx-rs/wgpu/issues/11379
[wgpu-changelog]: https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md
[d3d-agility]: https://devblogs.microsoft.com/directx/directx12agility/
[d3d-wg]: https://microsoft.github.io/DirectX-Specs/d3d/WorkGraphs.html
[gl-registry]: https://registry.khronos.org/OpenGL/index_gl.php
[apple-gl]: https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/OpenGL-MacProgGuide/opengl_intro/opengl_intro.html
[rust-1101]: https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/
[rust-simd]: https://doc.rust-lang.org/std/simd/index.html
[rust-debug]: https://blog.rust-lang.org/2026/09/07/rust-debugging-survey-2026-results/
[rust-compile]: https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results/
[rust-layout]: https://doc.rust-lang.org/reference/type-layout.html
[rust-lto]: https://doc.rust-lang.org/rustc/linker-plugin-lto.html
[rust-interop]: https://rustfoundation.org/media/rust-cpp-interop-initiative-progress-update/
[nomicon-ffi]: https://doc.rust-lang.org/nomicon/ffi.html
[miri]: https://github.com/rust-lang/miri/blob/master/README.md
[ms-abi]: https://learn.microsoft.com/en-us/cpp/porting/binary-compat-2015-2017
[cpp-simd]: https://en.cppreference.com/w/cpp/numeric/simd.html
[sutter]: https://herbsutter.com/
[zig-017]: https://ziglang.org/download/0.17.0/release-notes.html
[dotnet-policy]: https://dotnet.microsoft.com/en-us/platform/support/policy/dotnet-core
[dotnet-aot]: https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/
[bevy-intro]: https://bevy.org/learn/quick-start/introduction/
[bevy-storage]: https://docs.rs/bevy_ecs/latest/bevy_ecs/component/enum.StorageType.html
[steam]: https://store.steampowered.com/hwsurvey/Steam-Hardware-Software-Survey-Welcome-to-Steam
[gpuinfo-ext]: https://vulkan.gpuinfo.org/listextensions.php?platform=windows
[gpuinfo-12]: https://vulkan.gpuinfo.org/listfeaturescore12.php?platform=windows
[gpuinfo-10]: https://vulkan.gpuinfo.org/listfeaturescore10.php?platform=windows
[ase22]: https://doi.org/10.1145/3551349.3559494
[arx-ferro]: https://arxiv.org/abs/2611.33490
[arx-crust]: https://arxiv.org/abs/2610.23044
[android-2025]: https://security.googleblog.com/2025/11/rust-in-android-move-fast-fix-things.html
[hardened]: https://security.googleblog.com/2024/11/retrofitting-spatial-safety-to-hundreds.html
[jolt]: https://github.com/jrouwe/JoltPhysics/blob/master/README.md
[hytale-saved]: https://hytale.com/news/2025/11/hytale-is-saved
[hytale-mods]: https://hytale.com/news/2025/11/hytale-modding-strategy-and-status
[hytale-req]: https://hytale.com/news/2025/12/hytale-hardware-requirements
[godot-lic]: https://godotengine.org/license/
[ue-lic]: https://www.unrealengine.com/en-US/license
[unity-price]: https://unity.com/products/pricing-updates
[sdl-gpu]: https://wiki.libsdl.org/SDL3/CategoryGPU
[amd-guide]: https://gpuopen.com/learn/rdna-performance-guide/
[amd-gdc17]: https://gpuopen.com/download/GDC2017-D3D12-And-Vulkan-Lessons-Learned.pdf
[nv-vk]: https://developer.nvidia.com/blog/vulkan-dos-donts/
[svdag]: https://doi.org/10.1145/2461912.2462024
[hashdag]: https://doi.org/10.1111/cgf.13916
[aokana]: https://arxiv.org/abs/2505.02017
[fps0-ao]: https://0fps.net/2013/07/03/ambient-occlusion-for-minecraft-like-worlds/
[gdr-2015]: https://advances.realtimerendering.com/s2015/aaltonenhaar_siggraph2015_combined_final_footer_220dpi.pdf
[tomcc]: https://tomcc.github.io/2014/08/31/visibility-1.html
[kitware]: https://www.kitware.com/one-polydata-mapper-instead-of-two-measuring-vertex-pulling-on-the-desktop/
[wboit]: https://jcgt.org/published/0002/02/09/
[clipmap]: https://hhoppe.com/proj/geomclipmap/
[teardown]: https://blog.voxagon.se/
[gaffer-step]: https://gafferongames.com/post/fix_your_timestep/
[gaffer-state]: https://gafferongames.com/post/state_synchronization/
[gdc-ow]: https://gdcvault.com/play/1024001
[gdc-nd]: https://gdcvault.com/play/1022186
[dawson]: https://randomascii.wordpress.com/2013/07/16/floating-point-determinism/
[fastnoise2]: https://github.com/Auburn/FastNoise2
[amanatides]: https://diglib.eg.org/items/60c72224-00f3-416d-9952-ee41e8c408da
[parry-voxels]: https://docs.rs/parry3d/latest/parry3d/shape/struct.Voxels.html
[alice]: https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai
[sqlite-pragma]: https://www.sqlite.org/pragma.html
[sqlite-corrupt]: https://www.sqlite.org/howtocorrupt.html
[rfc9000]: https://www.rfc-editor.org/rfc/rfc9000.txt
[rfc9221]: https://www.rfc-editor.org/rfc/rfc9221.txt
[valve-net]: https://developer.valvesoftware.com/wiki/Source_Multiplayer_Networking
[wasm-sec]: https://docs.wasmtime.dev/security.html
[wasm-interrupt]: https://docs.wasmtime.dev/examples-interrupting-wasm.html
[luau]: https://luau.org/sandbox
[fractureiser]: https://github.com/fractureiser-investigation/fractureiser
[kalibera]: https://doi.org/10.1145/2464157.2464160
[mytkowicz]: https://doi.org/10.1145/1508244.1508275

<!-- Bibliotecas -->

[l-sdl]: https://github.com/libsdl-org/SDL
[l-winit]: https://github.com/rust-windowing/winit
[l-ash]: https://github.com/ash-rs/ash
[l-vma]: https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator
[l-offset]: https://github.com/sebbbi/OffsetAllocator
[l-slang]: https://github.com/shader-slang/slang
[l-zstd]: https://github.com/facebook/zstd
[l-lz4]: https://github.com/lz4/lz4
[l-sqlite]: https://www.sqlite.org/copyright.html
[l-jolt]: https://github.com/jrouwe/JoltPhysics
[l-rapier]: https://github.com/dimforge/rapier
[l-parry]: https://github.com/dimforge/parry
[l-quinn]: https://github.com/quinn-rs/quinn
[l-gns]: https://github.com/ValveSoftware/GameNetworkingSockets
[l-wasmtime]: https://github.com/bytecodealliance/wasmtime
[l-luau]: https://github.com/luau-lang/luau
[l-fn2]: https://github.com/Auburn/FastNoise2
[l-tracy]: https://github.com/wolfpld/tracy
[l-renderdoc]: https://github.com/baldurk/renderdoc

<!-- Repositórios no commit lido -->

[r-cubyz]: https://github.com/PixelGuys/Cubyz/tree/38680320cdd72030126933bdef7bbe9d9635daf8
[r-sodium]: https://github.com/CaffeineMC/sodium/tree/aa9d23a023b9d501198eae4eca17d676ad8d8e94
[r-luanti]: https://github.com/luanti-org/luanti/tree/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba
[r-veloren]: https://gitlab.com/veloren/veloren/-/tree/ec255cd99bd4d96eba0db1d450196ac7d5a8566e
[r-gv]: https://github.com/Zylann/godot_voxel/tree/6e520932e288a6e255eca977fb2a580351f0acf3
[r-dh]: https://gitlab.com/distant-horizons-team/distant-horizons-core/-/tree/6aece4d0a33e65f74da954994bb72e156713d5bd
[r-vsapi]: https://github.com/anegostudios/vsapi/tree/b6c1ae0200e9d569724a3ebd83200c7734629895
[r-vsess]: https://github.com/anegostudios/vsessentialsmod/tree/f6e1a5bc38fb1e47d8a6c4ff264d81939e910dc1
[r-nvidium]: https://github.com/MCRcortex/nvidium/tree/f2028b2ba9a5dc95d69e73a9eaeadcb447367d7d
[r-bgm]: https://github.com/cgerikj/binary-greedy-meshing/tree/af8c688ed3af63e98f9631c05774f30e1350a021
[r-bgmrs]: https://github.com/TanTanDev/binary_greedy_mesher_demo/tree/c2055321b99f5f17096bab606e3fef755ac3a392
[r-starlight]: https://github.com/PaperMC/Starlight/tree/cca03d62da48e876ac79196bad16864e8a96bbeb
[r-folia]: https://github.com/PaperMC/Folia/tree/78a3f6279967dbc6dc26f7683e29ab7c35106861
[r-c2me]: https://github.com/RelativityMC/C2ME-fabric/tree/f8ff37722bbf33b8b1f29347c15b2d0835b08561
[r-niagara]: https://github.com/zeux/niagara/tree/4a6e611ffe68ecdead6ca86b665dd9cf0093b472
[r-voxelrt]: https://github.com/dubiousconst282/VoxelRT/tree/e605812840a9f6abbadf84a436f8602e2972ee43
[r-hashdag]: https://github.com/Phyronnaz/HashDAG/tree/efd7d5d869a687a56a12bff890cdbd32163fe6d3

<!-- Linhas de código -->

[cz-chunk-659]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/chunk.zig#L659
[cz-noise]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/server/terrain/map_gen/map_gen_v1.zig#L119
[cz-blue]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/server/terrain/structure_map_gen/simple_structure_gen.zig#L100
[cz-lod]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/chunk.zig#L142
[cz-light]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/renderer/lighting.zig#L47
[cz-palette]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/utils.zig#L1119
[cz-pool]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/utils.zig#L776
[cz-mesh]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/renderer/chunk_meshing.zig#L862
[cz-facedata]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/renderer/chunk_meshing.zig#L463
[cz-draw]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/renderer/chunk_meshing.zig#L323
[cz-largebuffer]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/graphics.zig#L1666
[cz-region]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/server/storage.zig#L12
[cz-rename]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/files.zig#L118
[cz-settings]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/settings.zig#L19
[cz-tick]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/src/server/server.zig#L574
[cz-vert]: https://github.com/PixelGuys/Cubyz/blob/38680320cdd72030126933bdef7bbe9d9635daf8/assets/cubyz/shaders/chunks/chunk_vertex.vert#L76
[so-work]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/boot/java/net/caffeinemc/mods/sodium/client/compatibility/workarounds/Workarounds.java#L65
[so-task]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/compile/tasks/ChunkBuilderMeshingTask.java
[so-builder]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/compile/executor/ChunkBuilder.java#L113
[so-culler]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/occlusion/OcclusionCuller.java#L212
[so-vertex]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/vertex/format/impl/CompactChunkVertex.java#L12
[so-arena]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/gpu/arena/DefragmentingBufferArena.java#L14
[so-backend]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/gpu/device/backend/DrawBackend.java#L9
[so-budget]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/RenderSectionManager.java#L70
[so-async]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/RenderSectionManager.java#L120
[so-region]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/region/RenderRegion.java#L33
[so-sort]: https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/translucent_sorting/SortType.java#L23
[lu-emerge]: https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/src/emerge.cpp#L202
[lu-format]: https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/doc/world_format.md
[lu-limit]: https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/src/constants.h#L54
[lu-mapnode]: https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/src/mapnode.h#L114
[lu-mono]: https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/src/mapblock.h#L229
[lu-sscsm]: https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/doc/sscsm_security.md
[ve-chunk]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/common/src/volumes/chunk.rs#L14
[ve-greedy]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/voxygen/src/mesh/greedy.rs
[ve-vertex]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/voxygen/src/render/pipelines/terrain.rs#L14
[ve-skip]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/voxygen/src/scene/terrain/mod.rs#L806
[ve-persist]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/server/src/terrain_persistence.rs#L25
[ve-atomic]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/server/src/terrain_persistence.rs#L193
[ve-plugin]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/common/state/src/plugin/module.rs#L16
[ve-noise]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/world/src/sim/mod.rs#L61
[ve-map]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/world/src/sim/mod.rs#L580
[ve-tps]: https://gitlab.com/veloren/veloren/-/blob/ec255cd99bd4d96eba0db1d450196ac7d5a8566e/server-cli/src/main.rs#L49
[gv-perf]: https://github.com/Zylann/godot_voxel/blob/6e520932e288a6e255eca977fb2a580351f0acf3/doc/source/performance.md
[dh-point]: https://gitlab.com/distant-horizons-team/distant-horizons-core/-/blob/6aece4d0a33e65f74da954994bb72e156713d5bd/core/src/main/java/com/seibel/distanthorizons/core/util/FullDataPointUtil.java#L50
[dh-prop]: https://gitlab.com/distant-horizons-team/distant-horizons-core/-/blob/6aece4d0a33e65f74da954994bb72e156713d5bd/core/src/main/java/com/seibel/distanthorizons/core/file/fullDatafile/V2/FullDataUpdatePropagatorV2.java#L45
[dh-quad]: https://gitlab.com/distant-horizons-team/distant-horizons-core/-/blob/6aece4d0a33e65f74da954994bb72e156713d5bd/core/src/main/java/com/seibel/distanthorizons/core/render/QuadTree/LodQuadTree.java#L1457
[dh-wal]: https://gitlab.com/distant-horizons-team/distant-horizons-core/-/blob/6aece4d0a33e65f74da954994bb72e156713d5bd/core/src/main/resources/sqlScripts/0031-sqlite-useSqliteWalJournaling.sql
[vs-chunk]: https://github.com/anegostudios/vsapi/blob/b6c1ae0200e9d569724a3ebd83200c7734629895/Common/API/IWorldChunk.cs
[vs-const]: https://github.com/anegostudios/vsapi/blob/b6c1ae0200e9d569724a3ebd83200c7734629895/Config/GlobalConstants.cs#L34
[ng-readme]: https://github.com/zeux/niagara/blob/4a6e611ffe68ecdead6ca86b665dd9cf0093b472/README.md
[ng-cull]: https://github.com/zeux/niagara/blob/4a6e611ffe68ecdead6ca86b665dd9cf0093b472/src/shaders/drawcull.comp.glsl
[bgm-readme]: https://github.com/cgerikj/binary-greedy-meshing/blob/af8c688ed3af63e98f9631c05774f30e1350a021/README.md
[nvd-readme]: https://github.com/MCRcortex/nvidium/blob/f2028b2ba9a5dc95d69e73a9eaeadcb447367d7d/README.md
[starlight]: https://github.com/PaperMC/Starlight/blob/cca03d62da48e876ac79196bad16864e8a96bbeb/TECHNICAL_DETAILS.md
[vrt-readme]: https://github.com/dubiousconst282/VoxelRT/blob/e605812840a9f6abbadf84a436f8602e2972ee43/README.md
[fo-readme]: https://github.com/PaperMC/Folia/blob/78a3f6279967dbc6dc26f7683e29ab7c35106861/README.md
[c2me-readme]: https://github.com/RelativityMC/C2ME-fabric/blob/f8ff37722bbf33b8b1f29347c15b2d0835b08561/README.md
