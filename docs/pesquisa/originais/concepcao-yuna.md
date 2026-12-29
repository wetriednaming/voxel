# WTN | Voxel

**Parecer independente de concepção · Yuna · 29 de dezembro de 2026**

We Tried Naming | Nome provisório | Sem decisão técnica ou implementação

## Viabilidade e dimensão

Eu avançaria com a concepção do jogo e adiaria o compromisso de criar uma engine completa. O primeiro investimento deve esclarecer o que os jogadores vão querer fazer juntos e quanto custa preservar o que fizerem.

### O tamanho da aposta

Vejo como viável investigar um jogo cooperativo em escala pequena. Para o conjunto completo da proposta, eu planejaria **anos de desenvolvimento e manutenção**. Sem dados sobre a dedicação da equipe, orçamento, plataformas e experiência prática, estimar uma data de lançamento seria especulação.

| Escopo possível | Compromisso assumido | Minha avaliação |
| --- | --- | --- |
| **Jogo cooperativo** | Uma plataforma inicial, grupo pequeno, mundo persistente e peças configuráveis. | Bom recorte para investigar a identidade e o custo por sessão. |
| **Servidores da comunidade** | Mundos de longa duração, permissões, restauração, atualizações e diagnóstico remoto. | Exige alguém responsável pela operação e por recuperar dados. |
| **Plataforma de criação** | Código de terceiros, ferramentas, documentação, versões e distribuição de extensões. | Exige suporte contínuo a criadores. Só assumiria esse custo com demanda e equipe. |

### Uma hipótese de identidade

Duas pessoas chegam a um desfiladeiro. Uma esboça um arco no ar. A outra adapta o desenho à margem oposta. Elas constroem a ponte e levam o arco para outra obra. A aposta é que **transformar parte de uma construção em ferramenta para outra pessoa** já seja divertido com pouquíssimos materiais.

**O que me faria rever essa hipótese**

Se várias duplas concluírem a ponte e depois ignorarem a ferramenta em outras obras, eu revisaria a ideia antes de ampliar o mapa. A ponte é um exemplo para discussão.

Parecer baseado em pesquisa documental. O nome é provisório. A WTN ainda não tomou decisões técnicas. Não houve implementação nem medição de desempenho para este estudo.

## Que parte precisa ser nossa?

Minha preferência inicial é manter sob controle da WTN as regras de edição, a identidade dos materiais e o significado dos dados salvos. A equipe pode fazer isso usando ferramentas existentes para apresentar o jogo.

| Caminho | Quando faz sentido | Como ele pode falhar |
| --- | --- | --- |
| **Jogo sobre uma base voxel** | Se a experiência couber nas APIs do [Luanti](https://docs.luanti.org/about/luanti/), a equipe pode concentrar o trabalho em regras, ferramentas e conteúdo original. | Uma ferramenta que exija interação local inédita pode esbarrar nos [limites do cliente](https://docs.luanti.org/for-creators/limitations/). Verificar isso antes de adaptar a engine. |
| **Engine existente com núcleo voxel próprio** | Minha primeira opção se a edição pedir um cliente próprio. No Godot, investigar [GDExtension](https://docs.godotengine.org/en/stable/engine_details/engine_api/gdextension/what_is_gdextension.html) para código nativo e [servidor sem janela](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_dedicated_servers.html) para testes. | O fluxo de dados entre núcleo, física e renderização pode introduzir cópias e esperas. Medir com o editor fechado e o jogo exportado. |
| **Engine específica com bibliotecas** | Se uma restrição medida impedir a experiência, controlar filas e desenho com Rust e [wgpu](https://wgpu.rs/), ou C++ e [SDL3 GPU](https://wiki.libsdl.org/SDL3/CategoryGPU), conforme a experiência da equipe. | A WTN passa a integrar e manter interface, ferramentas de autoria, diagnóstico, empacotamento e compatibilidade gráfica. |
| **Engine própria de uso geral** | Só se criar tecnologia reutilizável para vários jogos passar a ser um objetivo financiado à parte. | Projetar editor, abstrações e extensões para jogos hipotéticos atrasa a primeira resposta sobre este jogo. |

### Como escolher sem confundir causas

Começaria com a alternativa mais simples que atenda à experiência. Se o limite for uma API ausente, confirmaria a lacuna na documentação e no fluxo de uso. Se for desempenho, isolaria o custo. Uma fila de geração sem limite também pode travar uma engine própria.

Compararia alternativas só no trecho em dúvida, mantendo iguais o mundo, o percurso, a câmera, a qualidade visual, a carga e o hardware. Registraria também as horas para acrescentar uma peça, reproduzir um defeito e entregar uma versão testável. A linguagem deve acompanhar quem vai manter e depurar esse código.

**Meu critério para assumir mais tecnologia**

Eu mudaria de caminho se uma função essencial fosse inviável na base atual ou se uma alternativa medida recuperasse a margem necessária com custo de manutenção aceitável. Em empate, ficaria com a opção que a equipe consegue alterar e diagnosticar mais depressa.

## Quanto custa enxergar mais longe?

Eu separaria três distâncias. Até onde o jogador enxerga? Quanto terreno fica na memória? A que distância uma máquina continua funcionando?

### Uma conta de ordem de grandeza

Imagine uma região de 32 × 32 × 32 voxels, ou chunk, com 2 bytes por célula. São 64 KiB por região. Vamos manter oito regiões na vertical e, na horizontal, um quadrado que inclui a coluna central e mais R colunas de cada lado. São premissas ilustrativas.

| Alcance | Colunas | Regiões | Dados residentes | Faixa de entrada |
| --- | --- | --- | --- | --- |
| R = 8 | 17 × 17 | 2.312 | 144,5 MiB | 8,5 MiB |
| R = 16 | 33 × 33 | 8.712 | 544,5 MiB | 16,5 MiB |

A faixa de entrada mostra os dados novos ao avançar uma coluna em um único eixo, sem reaproveitar dados de visitas anteriores.

Os dados residentes crescem com **(2R + 1)² × 8** regiões. O avanço por um eixo traz **(2R + 1) × 8** regiões novas. Neste exemplo, dobrar R multiplica a memória por 3,77 e a entrada de dados por passo por 1,94. A velocidade de exploração determina a frequência desses passos.

Essa conta cobre só os identificadores em uma grade densa. Compressão, vazios, luz, colisão, malhas e filas alteram a memória real. O tráfego de rede depende ainda dos dados transmitidos.

**O exemplo supõe blocos discretos.** Se a proposta for esculpir [superfícies contínuas](https://voxel-tools.readthedocs.io/en/latest/smooth_terrain/), eu reavaliaria os dados, a geração de malha e a colisão antes de definir o formato do mundo.

### Três situações com os mesmos quatro jogadores

| Situação | O que pressiona o sistema | O que observar |
| --- | --- | --- |
| **Construindo juntos** | Muitas alterações na mesma área e vários clientes recebendo cada efeito. | Tempo até todos verem a mesma edição e custo por destinatário. |
| **Explorando separados** | Cada área distante pode exigir seu próprio conjunto de dados. | Memória, geração, leitura de disco e bytes por jogador. |
| **Em viagem rápida** | Trabalho agendado para áreas que já ficaram para trás. | Espera nas filas e tempo até o solo ficar utilizável. |

Se o jogador parar e a fila de regiões continuar crescendo, eu investigaria o agendamento antes de tentar gerar terreno mais rápido. Uma fila menor também pode esconder regiões que nunca ficaram prontas.

## O que acontece ao editar um bloco?

Duas pessoas alteram o mesmo apoio da ponte, na divisa entre regiões. Uma perde a conexão e repete a ação. O servidor reinicia. Mais tarde, o material de um mod fica indisponível. Este é o caso que eu usaria para discutir a arquitetura.

### Quem decide o resultado?

Eu testaria um servidor que valide alcance, permissão e estado esperado, inclusive no modo solo com um servidor local. O cliente pode antecipar a resposta visual. Ao receber duas ações incompatíveis, o servidor precisa resolver o conflito, explicar a rejeição e reconhecer a tentativa repetida sem aplicar o efeito duas vezes.

### Quem precisa saber?

Ao entrar numa região, o jogador recebe uma cópia do estado dela. Depois, recebe mudanças relevantes e pode pedir nova cópia se faltar uma revisão. Uma posição recente substitui outra antiga, mas a última peça adicionada não descreve a ponte toda. Eu daria [prioridade de envio](https://gafferongames.com/post/state_synchronization/) às ações urgentes e mediria o atraso enquanto o terreno é carregado.

### Quando a ponte volta a ser utilizável?

Uma edição na borda pode mudar faces, luz e colisão do outro lado. Priorizar o que o jogador toca, agrupar mudanças e descartar resultados calculados sobre revisões antigas. Testar o piso enquanto a malha visual é refeita. Para água ou máquinas, decidir o que continua ativo à distância e limitar a propagação por atualização.

### O que sobrevive a uma queda?

Separar “aceito pelo servidor” de “gravado de forma durável”. Se a ação consumir material, recuperar inventário e terreno no mesmo ponto lógico. Ensaiar interrupção durante a gravação e restaurar uma cópia. Salvar só as alterações pode poupar espaço, mas exige recuperar a base correta. Se uma atualização mudar a altura do rio, a mesma semente pode deixar a ponte suspensa. Testar migração ou preservar a versão anterior do terreno.

### O que fazer quando falta um mod?

Manter nome estável, versão e estado de cada tipo de conteúdo. Testar a abertura de uma cópia em modo protegido, avisar qual dependência falta e verificar se as peças voltam intactas após a reinstalação. Transformar um bloco desconhecido em ar e salvar por cima do original pode destruir a obra.

**Consequência para o desenho do sistema**

Eu separaria os dados do mundo das representações que podemos reconstruir. Uma malha atrasada pode ser refeita. Uma peça removida por engano do mundo salvo talvez nunca volte. Essa diferença deve orientar o tratamento de falhas.

## O que estudar em cada referência

As fontes destacadas levam à documentação dos projetos, a trechos de código ou aos relatos dos autores. As recomendações para o Voxel são inferências minhas. Nenhum desempenho observado em outro jogo foi atribuído à WTN.

### Luanti  /  Identidade dos materiais

O modo solo usa [cliente e servidor no mesmo processo](https://docs.luanti.org/for-engine-devs/structure/). As [extensões em Lua](https://docs.luanti.org/about/luanti/) concentram a lógica de jogo no servidor. O [código de gravação e leitura](https://github.com/luanti-org/luanti/blob/81b84b8e8a5e17c09e56dbb14dd3090b2a87f2ba/src/mapblock.cpp#L319-L387) mapeia números locais para nomes e prevê tipos desconhecidos. Estudaria como permitir identificadores compactos sem fazer um mundo antigo depender da ordem em que os mods foram carregados.

### Veloren  /  Separação de responsabilidades

O projeto [compartilha definições entre cliente e servidor](https://book.veloren.net/contributors/developers/codebase-structure.html) e estudou [como aliviar o trabalho de preparar regiões para envio](https://veloren.net/blog/devblog-172/). Já o [manual de construção](https://book.veloren.net/players/building.html) descreve uma persistência experimental para administradores e exclui a mineração. Aproveitaria as lições de concorrência, com critérios próprios para preservar as obras dos jogadores.

### Sodium  /  Resposta visual durante a edição

As opções do [renderizador](https://github.com/CaffeineMC/sodium) explicam que [adiar a atualização](https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/resources/assets/sodium/lang/en_us.json#L64-L69) pode elevar o FPS e fazer uma peça demorar a aparecer. O [agendamento](https://github.com/CaffeineMC/sodium/blob/aa9d23a023b9d501198eae4eca17d676ad8d8e94/common/src/main/java/net/caffeinemc/mods/sodium/client/render/chunk/RenderSectionManager.java#L738-L786) distingue tarefas por urgência. Eu registraria tanto o tempo por quadro quanto o intervalo entre o comando e o primeiro quadro correto. Uma melhora pode esconder uma piora na outra medida.

### Voxel Tools e 0 FPS  /  Custo de redesenhar

O [gerador de malhas de blocos](https://voxel-tools.readthedocs.io/en/latest/blocky_terrain/) remove faces ocultas. [Malhas que cobrem áreas maiores](https://voxel-tools.readthedocs.io/en/latest/performance/) podem reduzir chamadas de desenho e aumentar o custo de edição. Compararia essa base com a [fusão de faces compatíveis](https://0fps.net/2012/06/30/meshing-in-a-minecraft-game/), em paredes lisas e obras detalhadas. A [sincronização documentada](https://voxel-tools.readthedocs.io/en/latest/multiplayer/) é experimental. Convém estudar também [quando os dados são salvos](https://voxel-tools.readthedocs.io/en/latest/streams/).

### Vintage Story, Luau e Wasmtime  /  Liberdade com limites

A [classificação do Vintage Story](https://wiki.vintagestory.at/Modding:Types_Of_Mod) separa temas, conteúdo e código. Começaria com peças e receitas declarativas, usando o próprio conteúdo do jogo para testar o fluxo. Se os criadores precisarem de lógica, avaliaria [Luau](https://luau.org/sandbox/) e [WebAssembly com Wasmtime](https://docs.wasmtime.dev/examples-interrupting-wasm.html). Limitaria permissões, tempo, memória e o trabalho pedido à engine. Uma única chamada para alterar uma montanha pode custar mais que o script inteiro.

**Uma pergunta antes de oferecer código a terceiros**

Que criação os dados disponíveis impedem? Se programar for a graça do jogo, eu testaria cedo uma pequena extensão feita por outra pessoa, antes de prometer uma API estável.

## Como eu começaria

Eu fecharia a concepção com uma página que permita decidir se vale financiar um ensaio. Linguagem, engine e data de lançamento podem esperar.

### Agora, sem implementação

**1. Escolher uma experiência.** Descrever uma ação própria do Voxel, o que duas pessoas fariam nos primeiros quinze minutos e por que voltariam amanhã. Comparar a ideia com uma versão mais simples. Se for divertido só depois de produzir muito conteúdo, explicitar o custo.

**2. Fixar um cenário de estudo.** Definir o PC de referência, a resolução, quem hospeda, o tamanho do grupo, o tipo de terreno e o que pode ser modificado. Distinguir um servidor entre amigos de um mundo público. Definir a perda de dados tolerável após uma falha.

**3. Verificar a capacidade real.** Registrar dedicação, competências e orçamento do estudo. Identificar quem cuida do jogo, cliente, servidor, dados e testes. Se faltar alguém para manter uma área essencial, reduzir o escopo.

**Deixar em aberto** o tamanho dos chunks, o banco de dados, o protocolo de rede, a API pública de mods e promessas de mundo infinito, muitos jogadores ou várias plataformas.

### Depois, se a WTN autorizar um ensaio

Eu testaria com dois a quatro jogadores. Repetiria o percurso com cache frio e quente, em rede local e com atraso e perda controlados. Registraria versões, semente, hardware e resultados por execução.

| Prova | Evidência para decidir |
| --- | --- |
| **Criar em dupla** | Outra dupla consegue criar, variar e reutilizar uma peça sem instrução passo a passo? Observar o que tentou fazer fora do roteiro. |
| **Viajar e editar** | Medir p95 e p99 de tempo por quadro e por atualização do servidor, atraso até a edição correta, memória e filas. A 60 quadros/s há 16,7 ms por quadro em média. A 20 atualizações/s, o intervalo é 50 ms. |
| **Falhar e recuperar** | Conflito, repetição, reconexão, queda e mod ausente. Exigir convergência, nenhuma duplicação e nenhuma perda de dados já indicados como duráveis. |

p95 e p99 são os tempos abaixo dos quais ficam 95% e 99% das amostras. As frequências acima ilustram orçamentos separados. Fixar os limites antes dos ensaios e registrar também as piores travadas.

**Quando avançar, reduzir ou parar**

Avançar se a criação se sustentar e o mundo for confiável no cenário escolhido. Reduzir a carga ou isolar o gargalo se faltar desempenho. Se a diversão depender só da promessa de escala futura, rever o jogo antes de financiar mais infraestrutura.
