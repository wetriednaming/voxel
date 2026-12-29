# WTN | Voxel — Investigação Técnica Independente: Engenharia de Confiabilidade, Correção de Sistemas e Estratégias de Testes

**Autoria:** Gemini  
**Destinatário:** Arthur e equipe  
**Escopo:** Engenharia de confiabilidade, invariantes formais de mundos voxel, estratégias avançadas de verificação, concorrência e segurança de memória (Rust/C++), validação gráfica, persistência resiliente a falhas, testes distribuídos de multiplayer, isolamento de mods, infraestrutura de QA e catálogo experimental.  
**Natureza do Documento:** Parecer técnico independente de investigação pré-implementação.

---

## 0. Preâmbulo Epistemológico e Regime de Evidências

Em conformidade com o rigor exigido para as investigações fundacionais do **WTN | Voxel**, este relatório preserva independência estrita em relação às investigações paralelas de arquitetura, tecnologias, desempenho e experiência do jogador. Nenhuma escolha tecnológica definitiva (como Rust puro, C++ puro ou arquitetura híbrida, nem API gráfica específica além do baseline explícito moderno como Vulkan/D3D12) é presumida como aprovada; em vez disso, analisam-se as implicações verificáveis de cada caminho sobre a **demonstrabilidade contínua da correção**.

Para evitar ambiguidade entre conhecimento estabelecido e proposições de engenharia, o relatório emprega quatro marcadores explícitos:

- **[FATO]**: Propriedades matemáticas, garantias formais de especificações técnicas (IEEE 754-2019, modelo de memória C11/C++20/Rust, especificação Vulkan 1.3, semânticas POSIX/Win32) e termos de licenciamento verificados nos repositórios oficiais.
- **[EVIDÊNCIA EXTERNA]**: Resultados empíricos publicados em literatura científica revisada por pares ou relatórios públicos de engenharia de sistemas de produção (USENIX FAST, USENIX OSDI, ACM PLDI, ACM HPG, SQLite, FoundationDB, TigerBeetle, Wube/Factorio).
- **[HIPÓTESE]**: Proposições técnicas formuladas especificamente para o contexto do WTN | Voxel cuja validade e relação custo-benefício dependem de comprovação empírica por meio dos experimentos propostos na Seção 10.
- **[RECOMENDAÇÃO PROVISÓRIA]**: Diretrizes técnicas propostas por este parecer para adoção gradual, sujeitas à deliberação de Arthur e ao cruzamento com as demais frentes com a equipe.

> [!IMPORTANT]
> **Princípio Diretor desta Investigação:** Em um sandbox voxel persistente, multiplayer e extensível com horizonte de evolução de muitos anos, **testar exemplos isolados é insuficiente**. A complexidade emerge da interação combinatória entre mutações espaciais concorrentes, fronteiras de particionamento (chunks), caches assíncronos derivados (malhas, luz, colisão), falhas de hardware/rede e código de terceiros (mods). A confiabilidade precisa ser arquitetada como **verificabilidade por construção** (*design for testability and determinism*).

---

## 1. Fundamentação Teórica e Correção / Integridade do Mundo Voxel

### 1.1 Modelagem Formal: Estado Canônico vs. Projeções Derivadas

A maior fonte estrutural de bugs graves em motores voxel não reside na leitura ou escrita de um único voxel, mas no fato de que o mundo visível e interativo não é uma estrutura única: ele é um **sistema de visões materializadas assíncronas** derivadas de um estado primário esparso.

Formalmente, podemos modelar o estado lógico instantâneo do mundo no tick discreto $t \in \mathbb{N}$ como uma tupla canônica:

$$\mathcal{W}_t = (\mathcal{V}_t, \mathcal{B}_t, \mathcal{E}_t, \mathcal{Q}_t)$$

Onde:
1. $\mathcal{V}_t : \mathbb{Z}^3 \to \Sigma_{block}$ mapeia cada coordenada inteira global para um estado de bloco finito pertencente ao catálogo registrado $\Sigma_{block}$ (particionado espacialmente em chunks cúbicos de dimensão $N^3$, tipicamente $16^3$ ou $32^3$).
2. $\mathcal{B}_t : \mathbb{Z}^3 \rightharpoonup \mathcal{D}_{meta}$ é uma função parcial que associa coordenadas específicas a metadados ricos (*Block Entities*: inventários, máquinas, estados internos complexos).
3. $\mathcal{E}_t$ representa o conjunto de entidades dinâmicas livres (jogadores, criaturas, projéteis, itens soltos) com coordenadas contínuas.
4. $\mathcal{Q}_t$ representa a fila determinística de eventos agendados (*scheduled block ticks*, atualizações causais pendentes).

Para alcançar taxas de quadros competitivas e simular mundos vastos em múltiplos núcleos, nenhum motor voxel moderno renderiza ou colide diretamente contra $\mathcal{V}_t$ bruto em todo frame. Ele mantém **projeções derivadas (caches materializados)** para cada chunk $c \in \mathbb{Z}^3$:

- **Iluminação ($\mathcal{L}_c$)**: Campo escalar ou espectral (luz solar + luz artificial RGB) derivado de $\mathcal{V}$ em uma vizinhança expandida.
- **Malha Geométrica ($\mathcal{M}_c$)**: Buffers de vértices/índices/quads compactados na VRAM, derivados de $\mathcal{V}_c$, de $\mathcal{L}$ e de uma casca (*halo* ou *apron*) dos 26 chunks vizinhos na vizinhança de Moore $3 \times 3 \times 3$.
- **Estrutura de Colisão e Raycasting ($\mathcal{C}_c$)**: AABBs agregados, bitmasks de ocupação sólida ou BVHs locais usados pelo motor de física.
- **Imagem Persistida ($\mathcal{P}_c$)**: Representação comprimida em armazenamento secundário (SSD/HDD) e buffers de replicação de rede.

```mermaid
flowchart TD
    subgraph Canonical["Estado Canonico em RAM (Source of Truth)"]
        V["Grade Voxel Particionada (Chunk Epoch e)"]
        B["Block Entities e Metadados"]
        Q["Fila de Ticks Agendados"]
    end

    subgraph Halo["Contexto de Fronteira (Vizinhanca 3x3x3)"]
        H["Snapshot Imutavel + Halo Apron (Epochs Vizinhos)"]
    end

    subgraph Derived["Projecoes Derivadas Assincronas (Materialized Views)"]
        L["Campo de Iluminacao (BFS / Flood-Fill)"]
        M["Malhas Geometricas e AO (CPU -> VRAM)"]
        C["Volumes de Colisao / Bitmasks Fisicos"]
        P["Payload Serializado + Checksum (WAL / Regiao)"]
        N["Delta de Replicacao de Rede"]
    end

    V --> H
    B --> P
    Q --> P
    B --> N
    H --> L
    H --> C
    L --> M
    H --> M
    V --> P
    V --> N
```

**[FATO]** Qualquer divergência não convergida entre $\mathcal{W}_t$ e $\{\mathcal{L}, \mathcal{M}, \mathcal{C}, \mathcal{P}, \mathcal{N}\}$ manifesta-se para o jogador como uma anomalia severa: blocos invisíveis que bloqueiam passagem ($\mathcal{C} \neq \mathcal{M}$), paredes visíveis que o jogador atravessa caindo no vazio ($\mathcal{M} \neq \mathcal{C}$), manchas pretas ou luz fantasma após quebrar uma tocha ($\mathcal{L} \neq \mathcal{V}$), fendas entre chunks vizinhos ($\mathcal{M}_{c_1}$ gerado com halo desatualizado de $c_2$) ou perda/duplicação de itens ($\mathcal{P} \neq \mathcal{B}$).

---

### 1.2 Análise dos Dez Vetores Críticos de Integridade do Mundo

#### 1. Consistência entre chunks vizinhos e 2. Atualizações nas fronteiras de chunks
Em um particionamento regular de tamanho $N$, um voxel na coordenada local $(0, y, z)$ do chunk $(X, Y, Z)$ compartilha face direta com $(N-1, y, z)$ do chunk $(X-1, Y, Z)$, aresta com $(N-1, 0, z)$ de $(X-1, Y-1, Z)$ e vértice com $(N-1, N-1, N-1)$ de $(X-1, Y-1, Z-1)$.
- **Visibilidade de face (Face Culling)**: Exige leitura dos 6 vizinhos ortogonais (vizinhança de von Neumann).
- **Ambient Occlusion (AO) por vértice**: Cada vértice de face voxel depende da ocupação dos 4 voxels adjacentes ao vértice no plano tangente, o que exige leitura diagonal de até **3 chunks vizinhos simultâneos** (vizinhança de Moore $3 \times 3 \times 3$, casca de espessura 1).
- **Propagação de iluminação**: Uma fonte de luz com alcance $R = 15$ (ou $R = 31$ em sistemas de iluminação estendida) posicionada na borda de um chunk afeta chunks a distância $\lceil R / N \rceil$. Quando um único bloco opaco é removido na fronteira, uma cascata de luz solar vertical pode inundar dezenas de chunks abaixo e espalhar-se lateralmente para os 4 quadrantes vizinhos.
- **Armadilha clássica**: Permitir que threads de *meshing* leiam diretamente os arrays mutáveis dos chunks vizinhos por ponteiros ou locks finos independentes durante a geração da malha. Se o chunk vizinho sofrer mutação no meio da varredura da fronteira, metade da borda da malha é construída com o estado $t$ e metade com $t+1$, criando fendas geométricas permanentes que só somem se o chunk for modificado de novo.
- **Mecanismo de prevenção [RECOMENDAÇÃO PROVISÓRIA]**: O *mesher* jamais deve ler chunks vizinhos "ao vivo" de forma não atômica. Antes de despachar uma tarefa de meshing, o coordenador extrai um **Halo Snapshot Imutável** (cópia ultrarrápida das fatias de borda de 1 voxel ou referências Copy-on-Write `Arc` para blocos de páginas imutáveis dos 26 vizinhos), carimbado com o vetor das épocas exatas `NeighborEpochs[27]` lidas.

#### 3. Integridade dos estados dos blocos e estruturas multibloco
- **Compactação por Paleta (*Paletted Storage*)**: Motores modernos comprimem cada chunk mapeando IDs globais (`u32` ou strings namespaced) para índices locais de paleta de $b \in \{1, 2, 4, 8, 16\}$ bits por voxel. Riscos críticos incluem: índices no bit-array apontando para além de `palette.len()` após redimensionamento/remoção de entradas; desalinhamento de palavras de 64 bits quando $b$ não divide 64 (ex.: $b = 5$ ou $b = 6$ bits cruzando fronteiras de `u64`); dessincronização entre o voxel no bit-array e sua *Block Entity* no mapa esparso.
- **O problema do Split-Brain em Multiblocos**: Estruturas que ocupam múltiplos voxels (portas de 2 blocos, árvores/máquinas $3 \times 3 \times 3$, tubulações conectadas) frequentemente cruzam a fronteira entre dois chunks $C_A$ e $C_B$. Se $C_A$ permanece carregado e simulado enquanto $C_B$ é descarregado para o disco, e uma explosão ou máquina destrói a metade em $C_A$, a metade em $C_B$ torna-se um "bloco zumbi" decapitado quando $C_B$ for recarregado horas depois.
- **Mecanismo de prevenção**: Toda estrutura multibloco deve declarar seu *Bounding Box* de chunks; mutações estruturais ou ticks de máquina multibloco só executam se **todos** os chunks intersectados estiverem no estado `ActiveSimulated` (ou utilizam um *Tombstone Log / Pending Edge Mutation Queue* persistido no chunk vizinho que é drenado deterministicamente assim que o chunk adjacente transita para `ActiveSimulated`).

#### 4. Determinismo da geração procedural
Um gerador procedural não determinístico ou dependente da ordem de carregamento destrói a coesão do mundo: dois jogadores explorando a mesma `seed` por rotas diferentes obteriam fronteiras cortadas (*chunk walls*), árvores decepadas na divisa de chunks ou cavernas que terminam abruptamente em paredões retos.
- **[FATO]** Um gerador que utiliza uma instância compartilhada de PRNG sequencial (`rng.next()`) alimentada na ordem em que os threads do pool terminam tarefas **nunca será determinístico**.
- **[FATO]** Em ponto flutuante IEEE 754, mesmo expressões algebricamente equivalentes produzem resultados distintos entre arquiteturas (x86_64 vs. ARM64/Apple Silicon) e compiladores (MSVC, Clang, GCC) caso o compilador contraia multiplicação e soma em instruções **FMA (*Fused Multiply-Add*, $\text{fma}(a, b, c)$)** com um único arredondamento em vez de dois, reordene somas associativas (`-ffast-math`), ou invoque funções transcendentais (`sin`, `cos`, `pow`, `exp`) da biblioteca `libm` do sistema operacional (que não possuem precisão de 0.5 ULP padronizada entre glibc, musl e Windows UCRT).
- **Arquitetura de Geração Determinística Invariante à Ordem**:
  1. **PRNGs Puros Baseados em Coordenada e Estágio**: Cada decisão pseudoaleatória para o chunk $c = (X, Y, Z)$ no estágio $s$ deriva sua semente exclusivamente de uma função hash bijetiva de alta avalanche (ex.: `SplitMix64` ou `Philox-4x32-10`) sobre `(world_seed, X, Y, Z, stage_id, feature_index)`.
  2. **Pipeline de Geração em Estágios com Raio de Dependência Finito (*Staged Halo DAG*)**: A geração é dividida em fases explícitas $G_0, G_1, \dots, G_k$. Para um chunk atingir a fase $G_i$, todos os chunks em um raio $r_i$ ao seu redor devem ter concluído a fase $G_{i-1}$:
     - $G_0$ (*Campo de Densidade / Biomas Base*): $r_0 = 0$ (puramente funcional em $(x,y,z)$ via Simplex/OpenSimplex2/Perlin com aritmética controlada).
     - $G_1$ (*Escavação de Cavernas / Rios Locais*): $r_1 = 1$ ou $2$ chunks (avalia *worms*/esferas cujos centros podem nascer nos vizinhos dentro do raio máximo permitido por feature $R_{max} \le r_1 \cdot N$).
     - $G_2$ (*Estruturas e Decorações — árvores, minérios, ruínas*): Escrita restrita a um *Neighborhood Context* somente-leitura ou acumulação comutativa determinística ordenada lexicograficamente pela coordenada de origem da estrutura `(origin_x, origin_y, origin_z)` — garantindo que, se duas estruturas de chunks vizinhos competirem pelo mesmo voxel, o vencedor seja 100% determinístico independentemente de qual thread rodou primeiro!
  3. **Disciplina Aritmética**: Compilação dos módulos de geração e simulação com `-ffp-model=precise -ffp-contract=off` (Clang/GCC) / `/fp:precise` sem contração FMA implícita (MSVC), substituição de `libm` do SO por aproximações polinomiais determinísticas próprias em software (ou tabelas/ponto fixo `Q32.32`), validada continuamente em CI cruzando hashes de chunks gerados em x86_64 e ARM64.

#### 5. Alterações simultâneas no mundo
Quando múltiplos sistemas (ações de jogadores em threads de rede, física/explosões, autômatos celulares de fluidos/circuitos e streaming de decoração) tentam mutar o mesmo conjunto de chunks simultaneamente:
- **Risco**: Atualizações perdidas (*lost updates*), violação de invariantes locais (ex.: criar metade de um portal ou duplicar um fluido porque dois threads leram nível de água cheio no mesmo tick e ambos drenaram para direções opostas).
- **Prevenção**: Modelo de ** Dupla Fase (Read-Compute Paralelo $\to$ Ordered Commit Determinístico)** ou particionamento por **Tabuleiro de Xadrez Espacial (*Checkerboard / Graph Coloring Scheduling*)**: ao colorir a grade 3D de chunks em $2 \times 2 \times 2 = 8$ cores (ou $3 \times 3 \times 3 = 27$ cores quando o raio de escrita é de 1 chunk inteiro), dois chunks da mesma cor jamais são vizinhos diretos! Assim, dezenas de workers podem mutar chunks da Cor 0 em paralelo com exclusividade estrita sobre seu chunk e leitura segura dos vizinhos, sem contenção de locks finos e sem dependência da ordem de escalonamento do SO. Para comandos externos concorrentes no mesmo voxel, aplica-se um **Command Buffer Ordenado** por `(tick, source_priority, deterministic_actor_id, sequence_no)`.

#### 6. Carregamento e descarregamento de regiões
O gerenciamento de ciclo de vida de chunks sob movimentação rápida de jogadores é terreno fértil para *race conditions* assíncronas graves:
- **O Bug da Ressurreição (*Stale Disk Reload Race*)**:
  1. O jogador modifica o Chunk $C$ (época 12) e se afasta.
  2. O motor enfileira `SaveTask(C, epoch=12)` na fila assíncrona de disco e remove $C$ do mapa ativo em RAM para liberar memória.
  3. O jogador dá meia-volta imediatamente (teleporte ou veículo rápido) *antes* que a thread de I/O tenha gravado `SaveTask(C, epoch=12)` no SSD.
  4. Uma `LoadTask(C)` lê o disco e carrega a época 8 antiga, descartando silenciosamente tudo o que o jogador construiu na época 12 (ou pior: `SaveTask(12)` grava depois que o jogador já fez novas edições em cima da época 8 recarregada!).
- **Solução Estrutural**: Manter uma **Tabela de Chunks em Trânsito (*In-Flight Save / Eviction Cache*)** indexada por `ChunkCoord`. Nenhuma entrada sai completamente do índice em memória até que o commit do disco retorne confirmação durável. Se uma solicitação de `Load(C)` chegar enquanto $C$ estiver no estado `Saving` ou `PendingFlush`, o chunk é **promovido diretamente da memória (`Resurrected from Write-Buffer`)** em $O(1)$, sem tocar no disco!

```mermaid
stateDiagram-v2
    [*] --> Unloaded
    Unloaded --> LoadingFromDisk : Jogador entra no raio (existe no indice)
    Unloaded --> GeneratingStages : Jogador entra no raio (novo chunk)
    LoadingFromDisk --> HaloWaiting : Validacao de Checksum e Schema OK
    LoadingFromDisk --> Quarantine : Falha de Checksum / Corrupcao detectada
    GeneratingStages --> HaloWaiting : Estagios G0..Gk concluidos
    HaloWaiting --> ActiveSimulated : 26 vizinhos atingiram HaloReady
    ActiveSimulated --> HaloWaiting : Vizinho saiu do raio ativo
    HaloWaiting --> SavingInFlight : Fora do raio de retencao (Dirty = true)
    HaloWaiting --> Unloaded : Fora do raio de retencao (Dirty = false)
    SavingInFlight --> HaloWaiting : Requisitado novamente (Resurrect in RAM!)
    SavingInFlight --> Unloaded : Commit WAL / Disco confirmado + zero refs
```

#### 7. Consistência entre voxels, malhas, iluminação, colisões e dados persistidos & 8. Invalidação de caches
- **O Bug de Reordenação de Workers (*Out-of-Order Derived Cache Overwrite*)**:
  - No instante $t_1$, o Chunk $C$ (complexo, cheio de folhas e cavernas, época `e = 10`) é enviado ao Worker Thread 1 para meshing (leva `4.2 ms`).
  - No instante $t_2$ (`0.5 ms` depois), uma explosão limpa quase todo o chunk, avançando para `e = 11`, e o Worker Thread 2 pega o meshing de `e = 11` (agora quase vazio, termina em `0.3 ms`!) e publica a malha `e = 11` no renderizador.
  - No instante $t_3$, o Worker Thread 1 finalmente termina a malha pesada de `e = 10` e sobrescreve o slot da GPU — **o buraco da explosão desaparece visualmente na tela**, embora na física ($\mathcal{C}$, época 11) o buraco exista! O jogador vê chão sólido, pisa nele e cai num buraco invisível!
- **Solução Formal por Épocas Monotônicas e Cancelamento Cooperativo**:
  - Cada chunk mantém um contador atômico estritamente crescente `voxel_epoch: AtomicU64` incrementado a cada transação de mutação.
  - Toda tarefa derivada carrega o manifesto de origem `SourceStamp { center_epoch: u64, halo_epochs: [u64; 26], light_epoch: u64 }`.
  - Durante loops longos (meshing/iluminação), o worker verifica periodicamente se `chunk.voxel_epoch.load(Relaxed) > stamp.center_epoch` para abortar cedo (*early cancellation*) e economizar CPU.
  - No momento da publicação (*commit* da malha/colisor), o gerenciador aplica uma guarda estrita: **rejeita qualquer artefato cujo `stamp` seja estritamente dominado pelo artefato já instalado** e re-agenda uma recomputação apenas se `installed_stamp != current_world_stamp`.

#### 9. Operações interrompidas e 10. Corrupção silenciosa de dados
- **Operações interrompidas em RAM**: Se uma atualização complexa (ex.: explosão modificando 1.500 voxels, removendo 12 *Block Entities* e enfileirando recálculo de luz) sofrer interrupção por erro de script/mod, timeout de orçamento de tick ou panic capturado no meio da mutação direta do array, o mundo entra em estado híbrido inválido (ex.: voxel virou `Ar`, mas o inventário do baú continuou órfão em $\mathcal{B}_t$). Toda mutação composta deve operar por **Staging / Write-Batch Atômico**: valida todas as pré-condições, constrói o lote de diffs `(coord, old_block, new_block, meta_op)` e aplica em uma única seção crítica infalível (sem alocação que possa falhar nem chamadas a código externo durante o `apply`).
- **Corrupção silenciosa (*Silent Data Corruption*)**: *Bit flips* induzidos por memória RAM não-ECC defeituosa (comum em PCs gamers domésticos com perfis XMP/EXPO instáveis!), firmware de SSDs NVMe econômicos (*misdirected/phantom writes*) ou *buffer overruns* sutis em C++/`unsafe`. Detectada por checksums ponta-a-ponta (em disco e em snapshots de memória frios/comprimidos) e por auditoria periódica dos invariantes abaixo.

---

### 1.3 Catálogo Formal de Invariantes Universais do Mundo Voxel

Os 12 invariantes a seguir devem permanecer verdadeiros **independentemente da dimensão do mundo, do tempo de execução, dos mods instalados ou da carga concorrente**. Eles constituem a especificação formal contra a qual *property-based tests*, *fuzzers*, *Deterministic Simulation Testing* e o modo de diagnóstico *Heavy Mode* validarão o motor:

| ID | Nome do Invariante | Formulação e Condição Verificável | Falha Capturada |
| :--- | :--- | :--- | :--- |
| **$I_1$** | **Pureza Espacial da Geração** | $\forall c \in \mathbb{Z}^3$, dado `(seed, gen_version)`, o chunk gerado ao final do estágio $G_{max}$ é idêntico bit-a-bit sob qualquer permutação da ordem temporal ou paralelismo de geração dos chunks vizinhos. | *Chunk walls*, árvores decepadas na fronteira, PRNG compartilhado com race condition, FMA/FP drift. |
| **$I_2$** | **Integridade de Paleta e Bit-Array** | Para todo chunk $C$ e índice linear $i \in [0, N^3)$, o valor extraído $p = \text{unpack}(C.\text{bits}, i)$ satisfaz $p < |C.\text{palette}|$, `palette[p]` é um `BlockStateId` registrado válido, e $\text{unpack}(\text{repack}(C)) \equiv C$. | Corrupção de bit-packing em larguras não-potência-de-2, índices dangling após *palette GC*. |
| **$I_3$** | **Bijeção Bloco $\leftrightarrow$ Block Entity** | $\forall v \in [0, N)^3 : \text{has\_entity\_trait}(C[v]) \iff v \in \text{dom}(C.\text{entities}) \land \text{type}(C.\text{entities}[v]) = \text{expected\_type}(C[v])$. | Inventários fantasmas em blocos de `Ar`, baús sem estrutura de dados causando crash ao clicar. |
| **$I_4$** | **Reciprocidade Geométrica de Fronteira** | Para todo par de voxels adjacentes $(u, w)$ cruzando a fronteira entre dois chunks `ActiveSimulated` com malhas convergidas ($e_{\mathcal{M}} = e_{atual}$), existe quad orientado $u \to w$ em $\mathcal{M}$ se, e somente se, a regra de visibilidade $\text{visible\_face}(C_A[u], C_B[w])$ for verdadeira. | Buracos transparentes para o void na divisa de chunks (*missing border faces*) ou faces internas duplicadas desperdiçando GPU. |
| **$I_5$** | **Fechamento Topológico e Zero T-Junctions Vazadas** | A união das malhas $\bigcup \mathcal{M}_c$ de uma cavidade completamente cercada por voxels opacos forma uma barreira visual estanque: nenhum raio ou rasterização a partir do interior atinge o céu/fundo externo. | *T-junction pixel cracks* no Greedy Meshing, erro de winding order (backface culling indevido), erro de costura de LOD. |
| **$I_6$** | **Ponto Fixo do Campo de Iluminação** | Quando a fila de propagação de luz está quiescente, $\forall v$ não-opaco: $L_{point}(v) = \max\big(E(v), \max_{n \in \mathcal{N}_6(v)} (L_{point}(n) - \text{atten}(v, n), 0)\big)$ e regra correspondente de atenuação vertical para $L_{sky}(v)$. | *Light leaks* em cavernas fechadas, manchas negras residuais após remover blocos (*dark spots*), loops infinitos de BFS. |
| **$I_7$** | **Equivalência Sólido–Colisão** | Para todo chunk simulado com colisor convergido, $\forall v \in [0, N)^3 : \mathcal{C}_c.\text{shape\_at}(v) \equiv \text{collision\_hull}(C[v])$. | Colisão fantasma (bater em bloco invisível já minerado) ou cair através do piso recém-construído. |
| **$I_8$** | **Monotonicidade e Convergência de Épocas** | Para toda projeção derivada $D \in \{\mathcal{L}, \mathcal{M}, \mathcal{C}\}$, a sequência temporal de épocas instaladas $e_D^{(1)}, e_D^{(2)}, \dots$ satisfaz $e_D^{(k+1)} \ge e_D^{(k)}$ e, cessadas novas mutações em $t_0$, $\exists \Delta t_{max}$ finito tal que $e_D(t_0 + \Delta t_{max}) = e_{voxel}(t_0)$. | *ABA / Out-of-order worker overwrite* e invalidações de cache esquecidas (*lost dirty flags*). |
| **$I_9$** | **Integridade de Grafos Multibloco** | Toda estrutura multibloco $S$ satisfaz: ou todos os seus chunks constituintes estão carregados e todos os voxels $v \in S$ apontam reciprocamente para o controlador de $S$, ou $S$ está em estado quiescente congelado nas fronteiras descarregadas. | Estruturas cortadas ao meio, duplicação de máquinas ao quebrar metade na fronteira de chunk. |
| **$I_{10}$** | **Idempotência de Round-Trip Persistente** | Para qualquer estado quiescente de região $\mathcal{R}$, $\text{deserialize}(\text{serialize}(\mathcal{R})) \equiv \mathcal{R}$ (incluindo voxels, iluminação persistida ou flag de dirty-light, *Block Entities* e ticks agendados com seus deltas temporais relativos). | Perda silenciosa de estado de circuitos/máquinas ou reset de plantações ao recarregar o mundo. |
| **$I_{11}$** | **Conservação Estrita em Transações** | Em qualquer tick ou operação de transferência de itens/fluidos discretos sem fontes/sumidouros explícitos de gameplay, a soma dos itens nos contêineres de origem, destino e cursor/entidades em trânsito é invariante ($\Delta \text{Total} = 0$), inclusive sob falha/desconexão ou descarga de chunk. | *Item duping* (exploração econômica em servidores multiplayer) ou destruição acidental de itens valiosos do jogador. |
| **$I_{12}$** | **Autoidentificação e Integridade Ponta-a-Ponta no Disco** | Todo bloco lido do armazenamento satisfaz `hash(payload) == parent_ptr.expected_hash` **e** `payload.header.coord == requested_coord` **e** `payload.header.epoch == parent_ptr.expected_epoch`. | *Chunk swapping*, *sector overlap*, *torn writes*, *phantom writes* e *misdirected writes*. |

---

## 2. Estratégias Avançadas de Testes Aplicadas a um Jogo Voxel

A pirâmide tradicional de testes corporativos (muitos testes unitários de getters/setters, alguns testes de integração com mocks frágeis e cliques manuais na UI) **fracassa clamorosamente** em motores de jogos sandbox. Abaixo analisa-se a aplicação concreta das 13 técnicas solicitadas aos subsistemas reais do WTN | Voxel, seguida da matriz rigorosa de custo-benefício.

### 2.1 Aplicação Concreta das 13 Técnicas aos Subsistemas Voxel

#### 1. Testes Unitários
- **Onde aplicam com alta precisão**: Algoritmos puros, sem estado externo e de contrato matemático fechado:
  - *Persistência/Memória*: Codificação/decodificação de paletas *bit-packed* nas transições críticas de largura de bits ($1 \to 2 \to 4 \to 5 \to 8 \to 16$ bits) e compactação após remoção da última instância de um tipo de bloco.
  - *Física*: Travessia de raio em grade 3D (algoritmo DDA de Amanatides & Woo) em casos degenerados: origem do raio exatamente sobre o plano inteiro $x = 16.0$, componentes de direção $+0.0$ vs. $-0.0$, `NaN`/`Inf` rejeitados na entrada, e colisões swept-AABB em quinas internas (*edge catching*, onde a cápsula do jogador tropeça na costura entre dois blocos coplanares perfeitamente lisos!).
  - *Indexação espacial*: Biunivocidade de curvas de Morton (Z-order) e conversão de coordenadas negativas em divisão euclidiana (`div_euclid` / `rem_euclid` — erro clássico em C/C++ onde `-1 / 16 == 0` e `-1 % 16 == -1` em vez do chunk `-1` com coordenada local `15`!).

#### 2. Testes de Integração
- **Aplicação Voxel**: Instanciar um *Micro-Mundo Headless* ($3 \times 3 \times 3$ ou $5 \times 5 \times 5$ chunks) conectando `WorldGen -> ChunkManager -> LightEngine -> Mesher -> PhysicsCollider -> StorageEngine` sem janela gráfica nem rede.
- **Exemplo concreto**: Gerar uma caverna que atravessa o canto interno de 8 chunks em $(16, 16, 16)$, posicionar uma fonte de luz em $(15, 15, 15)$, executar o pipeline completo de workers, salvar os 8 chunks no sistema de arquivos temporário, destruir o micro-mundo da RAM, recarregar do disco, remover a fonte de luz e verificar todos os invariantes $I_2$ a $I_{10}$.

#### 3. Testes de Sistema
- **Aplicação Voxel**: Executar o binário real do servidor dedicado + $M$ instâncias de clientes *headless* automatizados (*Bots Determinísticos de Cenário*) que realizam loops completos de gameplay (conectar, autenticar, receber stream de chunks, minerar em espiral, construir estruturas multibloco, transferir itens entre baús, desconectar e reconectar).
- **Problema real detectado**: Bugs de inicialização de subsistemas, deadlocks no desligamento gracioso do servidor (*graceful shutdown*), incompatibilidades entre serialização de rede e serialização de disco.

#### 4. Property-Based Testing (PBT — `proptest` em Rust; `RapidCheck` em C++)
Em vez de o programador inventar 5 casos de teste que confirmam seu próprio viés mental, o framework gera milhares de entradas estruturadas aleatórias e, ao encontrar uma violação de invariante, executa **Shrinking Automático** (reduzindo um caso de falha de 800 operações em um mundo grande para a sequência mínima de 3 operações que reproduz o bug!).
- **Exemplo concreto em Iluminação Incremental**:
  - *Gerador (`Strategy`)*: Sequência de 1 a 200 operações `Edit(x, y, z, BlockKind)` restritas a uma caixa $6 \times 6 \times 6$ centrada na interseção de 8 chunks ($x,y,z \in [13, 18]$), alternando entre `Ar`, `PedraOpaca`, `VidroColorido(atten=3)` e `Lampada(level=15)`, intercaladas com chamadas arbitrárias de `flush_light_step()`.
  - *Propriedade verificada*: Ao esvaziar a fila de iluminação, o invariante de ponto fixo $I_6$ deve valer em 100% dos voxels dos 8 chunks.
  - *Bug clássico revelado pelo Shrinking*: Colocar `Lampada(15)` em $(15,16,16)$, colocar outra `Lampada(14)` a dois blocos de distância em $(17,16,16)$, e remover a `Lampada(15)`. Algoritmos BFS de remoção de luz mal implementados re-propagam precocemente a luz residual da `Lampada(14)` antes de zerar toda a bacia de decaimento da `Lampada(15)`, criando um ciclo auto-alimentado onde a luz nunca apaga (*ghost light island*)!

#### 5. Fuzz Testing (*Coverage-Guided Fuzzing* — `cargo-fuzz` / `libFuzzer` / `AFL++`)
Instrumenta cada desvio condicional (`branch`/`edge`) do binário compilado com Sanitizers ativos e muta fluxos de bytes guiado por aumento de cobertura de código.
- **Alvos obrigatórios no WTN | Voxel**:
  1. **Decodificador de Pacotes de Rede**: Alimentar bytes arbitrários em `decode_client_packet(bytes)`. Nenhuma sequência de bytes — truncada, corrompida, com tamanhos negativos/gigantes ou UTF-8 inválido — pode causar `panic!`, abort, UB, loop infinito ou alocação superior ao limite de cota do pacote (ex.: `64 KB` para comandos de jogador).
  2. **Leitor de Arquivos de Save / Região e Descompressor**: Fuzzing direto no parser de chunks/WAL/NBT/binário. Garante que um arquivo de save corrompido ou baixado de um fórum malicioso retorne `Err(CorruptData)` limpo em vez de exploração de *buffer overflow* (RCE via save file compartilhado!) ou crash da aplicação.
  3. **Carregador de Schematics / Modelos / Manifestos de Mods**: Validação de limites geométricos, recursão máxima de JSON/estruturas aninhadas e referências circulares.

#### 6. Differential Testing (Teste Diferencial com Oráculo de Referência)
**[EVIDÊNCIA EXTERNA]** Na engenharia de compiladores (ex.: Csmith, Yang et al., PLDI 2011, que revelou centenas de bugs de geração de código incorreto no GCC e LLVM), o teste diferencial compara duas implementações independentes da mesma especificação para a mesma entrada. **Para um motor voxel de altíssimo desempenho, esta é a técnica de maior retorno prático contra bugs introduzidos por otimizações.**
- **Aplicação 1 — Meshing (Oráculo Ingênuo vs. SIMD Bitmask Greedy Mesher)**:
  - *Oráculo ($\mathcal{O}_{mesh}$)*: ~50 linhas de código cristalino, óbvio, sem SIMD e sem fusão gulosa de quads. Percorre `x, y, z` com 3 loops `for`, olha os 6 vizinhos e emite faces unitárias $1 \times 1$ individuais.
  - *Sistema Sob Teste ($\mathcal{S}_{mesh}$)*: O *Binary Greedy Mesher* ultra-otimizado com máscaras `u64`, intrínsecos `tzcnt`/`lzcnt`, SIMD `AVX2`/`NEON`, empacotamento de vértices em `u32` e cálculo bit-a-bit de Ambient Occlusion.
  - *Comparador Semântico*: Como $\mathcal{S}_{mesh}$ funde várias faces $1 \times 1$ em retângulos maiores $W \times H$, as listas de triângulos não são idênticas em contagem, mas **sua cobertura espacial de superfície orientada é matematicamente idêntica**! O verificador expande cada quad $W \times H$ emitido por $\mathcal{S}_{mesh}$ de volta em células unitárias orientadas `(x, y, z, normal_dir, material_id, corner_ao[4])`: deve ser um **conjunto com bijeção exata 1:1** (zero sobreposições de quads — *Z-fighting interno* — e zero células faltantes) contra $\mathcal{O}_{mesh}$!
- **Aplicação 2 — Iluminação (Relaxação Global Brute-Force vs. BFS Incremental Assíncrono)**:
  - Após aplicar lotes complexos de mutações, roda-se um solver iterativo simples de Bellman-Ford em grade do zero até convergência e compara-se byte-a-byte com o array de luz mantido incrementalmente pelo motor.
- **Aplicação 3 — Física e Raycast (Varredura Exaustiva de AABBs vs. DDA / Octree / Broadphase SIMD)**:
  - Qualquer raio ou volume varrido (`sweep_capsule`) deve retornar exatamente o mesmo `toi` (*time of impact*, dentro de $\epsilon = 10^{-5}$) e a mesma normal de contato que o teste contra todos os AABBs individuais da caixa envolvente.

#### 7. Metamorphic Testing (Teste Metamórfico)
Utilizado quando não existe um oráculo barato para saber a saída exata de um sistema complexo, mas conhecemos **relações matemáticas (relações metamórficas)** entre transformações da entrada e transformações da saída:
- **Geração Procedural ($R_1$: Invariância de Permutação e Subconjunto)**: Gerar a região $[-2, 2]^3$ em 1 thread na ordem crescente vs. em 8 threads na ordem reversa com delays aleatórios $\implies$ `Hash(Região_A) == Hash(Região_B)`.
- **Meshing e Ambient Occlusion ($R_2$: Equivariância sob o Grupo de Simetria do Cubo)**: Rotacionar os voxels de um chunk (e seu halo) em $90^\circ, 180^\circ, 270^\circ$ antes do meshing deve produzir exatamente a mesma área total por material, a mesma distribuição de valores de AO nos vértices e **a mesma escolha geométrica da diagonal de divisão dos quads** quando dois cantos opostos têm AO diferente! (Isso detecta automaticamente bugs de assimetria direcional na escolha da diagonal de triangulação do quad que geram artefatos de sombreamento dependentes da orientação Leste/Oeste vs. Norte/Sul).
- **Persistência e Compressão ($R_3$: Invariância à Fragmentação Histórica)**: Um chunk criado diretamente no estado final $S_{final}$ e salvo, versus um chunk que passou por 10.000 edições intermediárias, 50 redimensionamentos de paleta e 20 ciclos de save/reload até chegar ao mesmo estado lógico $S_{final}$, deve produzir **a mesma forma canônica normalizada** após compactação.
- **Sincronização de Rede ($R_4$: Convergência de Particionamento de Deltas)**: Transmitir uma sequência de mutações como snapshots completos periódicos vs. stream fino de deltas comprimidos com perda simulada e retransmissão QUIC/UDP confiável deve convergir para o mesmo `ChunkStateHash` no cliente.

#### 8. Testes de Regressão
- Todo bug encontrado em produção, por fuzzing, por PBT ou pelo simulador determinístico é cristalizado permanentemente em um **Corpus Versionado de Regressão** contendo: (a) bytes mínimos de entrada do fuzzer, (b) tupla `(seed, git_schema_version, replay_commands)` do simulador determinístico, ou (c) micro-chunk declarativo em texto ASCII visual (ex.: fatias $3 \times 3 \times 3$ legíveis no código de teste para o caso exato de luz/colisão).

#### 9. Testes de Carga e Estresse
- **Cenário "Furacão de Streaming"**: 32 bots em voo de alta velocidade movendo-se radialmente em direções opostas no mesmo servidor, forçando a taxa máxima de geração, compressão, envio de rede, alocação de buffers de malha e cancelamento imediato de tarefas obsoletas. Avalia *backpressure* (filas *bounded* não podem estourar a RAM do servidor!), latência máxima de tick do servidor ($\le 50\text{ ms}$ para tick de 20 Hz ou $\le 16.6\text{ ms}$ para 60 Hz) e ausência de *starvation* de I/O.
- **Cenário "Colapso de Cascata"**: Quebrar o suporte de uma camada de areia/cascalho ou represa de fluido suspensa na fronteira de 4 chunks sobre o topo do mundo ($Y = Y_{max}$), disparando dezenas de milhares de atualizações simultâneas de voxels, luz solar vertical e re-meshing em rajada.

#### 10. Soak Testing (Testes de Longa Duração / Envelhecimento)
- Execução automatizada contínua durante 12h a 72h (em velocidade acelerada quando headless e em tempo real com GPU ativa em runner dedicado).
- **O que somente o Soak Testing pega em jogos voxel**:
  1. *Fragmentação externa de memória e VRAM*: Mesmo sem vazamento estrito (*leak*), alocadores de buffers de malhas de tamanhos variáveis ($4\text{ KB}$ a $2\text{ MB}$) podem fragmentar blocos de `VkDeviceMemory` após 100.000 ciclos de carga/descarga de chunks até falhar com `VK_ERROR_OUT_OF_DEVICE_MEMORY` apesar de haver 60% de VRAM nominalmente livre!
  2. *Overflow de contadores de 32 bits*: Um contador de `tick_id: u32` a 60 Hz sofre wrap-around após ~828 dias (ou muito antes se usado para IDs de eventos/entidades criados a 10.000/s: estoura `u32` em **menos de 5 dias de uptime de servidor dedicado**!).
  3. *Degradação numérica longe da origem (*Far-Origin Precision Test*)**: Teletransportar bots de soak test para coordenadas extremas como $(X = 8\,388\,608, Y = 128, Z = -8\,388\,608)$ — onde um `f32` IEEE 754 (24 bits de significando) tem espaçamento de `1.0` metro inteiro entre números representáveis consecutivos! Qualquer cálculo de câmera, física ou matriz `ModelView` feito em coordenadas globais `f32` em vez de coordenadas relativas à câmera (*Camera-Relative Rendering* + posição global `i64`/`f64` ou `(ChunkCoord_i32, LocalOffset_f32)`) causará tremedeira severa de vértices (*vertex jitter*) e falha total de colisão!

#### 11. Fault Injection (Injeção Controlada de Falhas)
**[EVIDÊNCIA EXTERNA]** Inspirado diretamente no framework TH3 do SQLite, que injeta falhas determinísticas de alocação (OOM) e de I/O iterativamente em cada ponto possível de falha para provar que nenhuma transação corrompe o banco.
- **No WTN | Voxel**: Através de *wrappers* injetáveis (`FaultyFileSystem`, `FaultyNetwork`, `FaultyGpuAllocator`), simular sistematicamente:
  - `ENOSPC` (disco 100% cheio no meio do salvamento automático do mundo: o jogo deve abortar o commit novo mantendo o checkpoint anterior intacto e alertar o jogador na UI para liberar espaço, **jamais** truncar o save atual para 0 bytes!).
  - *Short Writes* e quedas abruptas de processo antes de cada `fsync`.
  - Perda de contexto de GPU (`VK_ERROR_DEVICE_LOST` / TDR de driver Windows) para testar se o motor salva o mundo com segurança em RAM/disco antes de encerrar ou recria o dispositivo gráfico sem perder o progresso não salvo do jogador.

#### 12. Testes Determinísticos (*Deterministic Simulation Testing* — DST)
**[EVIDÊNCIA EXTERNA]** Técnica consagrada pelo FoundationDB e levada ao estado da arte pelo simulador VOPR do TigerBeetle.
- **Arquitetura para o WTN | Voxel**: Isolar as 4 fontes de não-determinismo do sistema operacional por trás de interfaces enxutas (zero custo em release via monomorfização estática/generics):
  1. Relógio (`Clock::now()` $\to$ relógio virtual monotônico controlado pelo simulador).
  2. Aleatoriedade (`Entropy` $\to$ ChaCha8/SplitMix64 semeado pela `master_seed` do teste).
  3. Escalonamento de Tarefas/Threads (`TaskSpawner` $\to$ em modo DST, executa um pool cooperativo single-thread que escolhe pseudoaleatoriamente qual tarefa pronta avança a seguir!).
  4. Rede e Disco (`Transport` & `StorageBackend` $\to$ roteador de pacotes em memória com matriz de latência/perda/partição e disco simulado em RAM com modelo explícito de *unflushed dirty blocks* descartados em caso de *simulated power cut*).
- **Impacto transformador**: Um servidor inteiro + 8 clientes + rede caótica + 3 quedas de energia no servidor + reconexão + verificação cruzada de todos os invariantes ($I_1$ a $I_{12}$) roda **em uma única thread determinística, 50x mais rápido que o tempo real** (pois não há `sleep()` real de rede nem I/O mecânico!). Se na madrugada o CI rodar 50.000 sementes e a `seed = 0x7F4A2C91` falhar após 40 minutos virtuais de jogo, qualquer desenvolvedor reproduz o bug **instrução por instrução** na sua máquina local em 10 segundos passando `--dst-seed 0x7F4A2C91`!

#### 13. Comparações Automatizadas de Imagens Renderizadas
- **Como evitar a armadilha de testes visuais frágeis (*flaky golden images*)**: Comparar screenshots RGB finais com pós-processamento temporal (TAA, bloom, nuvens dinâmicas) entre GPUs NVIDIA, AMD e Intel gera falsos positivos incessantes devido a diferenças legítimas de arredondamento em unidades de texturização e interpoladores de hardware.
- **Estratégia Robusta em Duas Camadas**:
  1. **Camada Exata / Analítica (Lavapipe em CI)**: Renderização determinística em software de *Debug Render Passes (AOVs)*: `ChunkID_Buffer`, `Normal_Buffer`, `AmbientOcclusion_Buffer`, `Depth_Buffer` e o **Sentinel Pinhole Test** (fundo `#FF00FF` para caçar fendas de 1 pixel). Aqui a tolerância pode ser **zero pixels anômalos**!
  2. **Camada Perceptual (Matrizes de Hardware / Mudanças de Shaders)**: Uso da métrica perceptual **NVIDIA ꟻLIP** (Andersson et al., HPG 2020 — licença BSD-3-Clause), projetada especificamente para computação gráfica (muito superior a MSE/PSNR/SSIM simples por modelar sensibilidade espacial e cromática humana ao alternar imagens). Estabelece limiar estatístico sobre o percentil 99 do mapa de erro ꟻLIP (`p99_flip < 0.05`) com geração automática de *heatmap* visual no artefato do CI quando excedido.

---

### 2.2 Matriz de Priorização: O que Vale o Custo vs. O que Não se Justifica

| Técnica / Abordagem | Veredito para WTN \| Voxel | Relação Custo × Benefício e Justificativa Técnica |
| :--- | :--- | :--- |
| **Differential Testing** (Oráculo simples vs. SIMD/GPU otimizado) | **ALTAMENTE RECOMENDADO (Prioridade Máxima)** | **ROI Altíssimo.** Um mesher ou propagador de luz ingênuo custa < 150 linhas de código para escrever uma vez e serve de oráculo vitalício contra bugs obscuros de intrínsecos SIMD, bitmasks e culling GPU. |
| **Deterministic Simulation Testing (DST)** (Rede + Persistência + Streaming) | **ALTAMENTE RECOMENDADO (Fundacional)** | **ROI Altíssimo se projetado desde o dia 1.** Custoso de retroencaixar em um motor legado acoplado a `std::thread::sleep` e sockets globais, mas barato quando `Clock`, `Net`, `Fs` e `Executor` nascem desacoplados. Elimina *Heisenbugs* distribuídos. |
| **Property-Based Testing (PBT)** com Shrinking | **ALTAMENTE RECOMENDADO** | **ROI Muito Alto** em estruturas de dados de chunks, iluminação, física local, serialização e resolução de conflitos. Encontra casos de borda multi-chunk que nenhum humano escreveria manualmente. |
| **Coverage-Guided Fuzzing** (Parsers, Rede, Saves, API de Mods) | **ALTAMENTE RECOMENDADO** | **ROI Muito Alto.** Baixo custo de manutenção (targets de 20–40 linhas) e indispensável para segurança e estabilidade de servidores públicos expostos a entradas maliciosas. |
| **Fault Injection em Persistência** (Estilo SQLite / ALICE) | **ALTAMENTE RECOMENDADO** | **ROI Muito Alto.** É a única maneira de *demonstrar* (e não apenas torcer) que quedas de energia e disco cheio não destroem mundos de 1.000 horas. |
| **Testes Gráficos de AOVs + Sentinel Clear-Color via Lavapipe** | **RECOMENDADO** | **ROI Alto.** Roda em containers Linux comuns no CI sem GPU física, pegando *T-junctions*, erros de culling e violações de Vulkan SyncVal antes do merge. |
| **Metamorphic Testing** (Simetrias espaciais e permutação de ordem) | **RECOMENDADO** | **ROI Alto e Baixo Custo.** Excelente para validar geração procedural invariante à ordem e simetria de iluminação/AO. |
| **Soak Testing + Far-Origin Tests** ($10^7$ blocos da origem) | **RECOMENDADO (Nightly / Pre-Release)** | **ROI Alto.** Não deve bloquear cada commit, mas em execuções noturnas pega vazamentos lentos, fragmentação de VRAM, wrap-around de IDs e perda de precisão `f32`. |
| **Verificação Formal Leve Focalizada** (`Kani` em `unsafe` curto / `TLA+` no protocolo de save) | **USO CIRÚRGICO / OPCIONAL** | **ROI Moderado/Focalizado.** Útil *apenas* para provar ausência de UB em ~100 linhas críticas de manipulação de bits ou modelar a máquina de estados de persistência/rede em alto nível. |
| **Golden-Image Testing Fotográfico Global** (Screenshots finais com pós-processamento em cada PR) | **NÃO JUSTIFICADO / EVITAR** | **ROI Negativo.** Altíssima taxa de falsos positivos entre drivers/GPUs e quebra legítima a cada ajuste artístico de iluminação ou shader, gerando "fadiga de alerta" onde a equipe passa a clicar em *Update Golden Images* sem olhar. |
| **Verificação Formal Completa de Código** (Coq / Lean / Isabelle sobre sistemas do jogo) | **NÃO JUSTIFICADO** | **Custo Proibitivo.** Paralisa a iteração de engenharia e game design; desproporcional para um jogo cuja especificação de gameplay evolui continuamente. |
| **Mutation Testing Global em CI** (`cargo-mutants` / `Mull` na codebase inteira) | **NÃO JUSTIFICADO GLOBALMENTE** | **Custo Computacional Excessivo.** Recompilar e rodar milhares de mutantes em Rust/C++ leva horas. Usar apenas esporadicamente sob demanda para auditar a qualidade dos testes do módulo de persistência. |
| **Meta Burocrática de 100% Line Coverage** em Gameplay/UI | **NÃO JUSTIFICADO** | **Métrica Vaidade.** Cobertura de linha não mede cobertura de intercalações concorrentes nem invariantes de estado, e incentiva testes acoplados à implementação em áreas experimentais. |

---

## 3. Concorrência e Segurança de Memória (Rust, C++ e Arquiteturas Híbridas)

Um motor voxel moderno precisa saturar 8 a 32+ threads lógicos simultaneamente: geração procedural, compressão/descompressão LZ4/Zstd, iluminação BFS, meshing SIMD, simulação física, streaming de I/O, rede e gravação paralela de *Command Buffers* gráficos.

> [!WARNING]
> **Desmistificação Necessária:** Adotar Rust **não** torna um sistema multithread automaticamente correto, livre de travamentos ou imune a corrupção lógica de mundo. Da mesma forma, adotar C++20/23 moderno com RAII (`std::unique_ptr`, `std::span`) **não** elimina condições sutis de *use-after-free* sob referências cruzadas assíncronas ou lambdas capturadas em sistemas de jobs.

### 3.1 Garantias Reais vs. Limitações das Linguagens e Compiladores

#### O que o compilador Rust (`safe Rust`) garante estaticamente [FATO]
1. **Ausência de *Data Races* de Memória**: O sistema de tipos (`Send`, `Sync` e a regra de aliasing XOR mutabilidade: múltiplas `&T` **ou** uma única `&mut T`) impede em tempo de compilação que duas threads acessem o mesmo endereço de memória concorrentemente onde ao menos um acesso é não-atômico de escrita.
2. **Segurança Temporal e Espacial em Código Seguro**: Impede *use-after-free*, *double-free*, desreferenciação de ponteiros nulos, *iterator invalidation* e leituras fora dos limites de slices (`bounds checking`).

#### O que `safe Rust` NÃO impede [FATO]
1. **Race Conditions Lógicas, Problemas de Ordenação e Inconsistências Assíncronas**: Proteger dois mapas separados com `Mutex<ChunkMap>` e `Mutex<MeshMap>` (ou usar `DashMap`) é 100% *memory-safe*, mas se a Thread A libera o lock de `ChunkMap` antes de atualizar `MeshMap`, a Thread B pode intercalar no meio e instalar estado obsoleto (violando $I_8$) ou ressuscitar dados velhos do disco!
2. **Deadlocks e Livelocks**:
   - *Deadlock clássico oculto em Rust*: Estruturas de mapa concorrente particionado por shards (como `DashMap`) retornam guardas `Ref` / `RefMut` que seguram um `RwLock` no shard interno. Se uma função segura `let c1 = chunks.get(&pos1);` tenta dentro do mesmo escopo fazer `chunks.get_mut(&pos2)` e `pos1` e `pos2` caem por colisão de hash **no mesmo shard** (ou duas threads adquirem shards na ordem inversa $(S_1, S_2)$ vs $(S_2, S_1)$), o processo congela permanentemente!
   - *Livelock*: Workers em loops de *Compare-And-Swap* (`compare_exchange`) otimistas sem *backoff* ou tarefas que falham na validação de halo e se re-enfileiram imediatamente com prioridade máxima no topo de uma fila *work-stealing*, consumindo 100% da CPU sem progredir o estado do mundo.
3. **Vazamentos de Memória e Retenção Indefinida**: `std::mem::forget` e vazamentos de memória são formalmente definidos como *memory-safe* na especificação do Rust! Ciclos de `Arc<Mutex<T>>`, caches LRU mal dimensionados, *generational arenas* (`SlotMap`) cujos handles nunca são removidos de listas de observadores, ou canais assíncronos ilimitados (`unbounded_channel`) causam exaustão fatal de memória (OOM).
4. **Comportamento Indefinido (UB) dentro de `unsafe`**: Em um motor de alta performance, `unsafe` inevitavelmente aparecerá em: intrínsecos SIMD explícitos, alocadores de arena/slab customizados para chunks, estruturas *lock-free*, mapeamento direto de ponteiros de VRAM (`vkMapMemory`) e fronteiras FFI. Em Rust, as regras de aliasing de ponteiros/referências (**Stacked Borrows** / **Tree Borrows**) são **mais estritas que as de C++**: apenas *criar* duas referências `&mut T` simultâneas para a mesma região de memória — mesmo sem escrever através delas! — já constitui Comportamento Indefinido imediato porque `rustc` emite metadados LLVM `noalias` agressivos!

#### Riscos Específicos em C++ e na Fronteira FFI (`Rust <-> C++`)
Caso o projeto adote C++ puro (ex.: motor próprio C++20 ou integração intensa com bibliotecas C++ como Jolt Physics, VulkanMemoryAllocator, SteamNetworkingSockets):
- **Em C++**: Ausência de verificação estática de lifetimes (`std::string_view` / `std::span` / referências capturadas por `[&]` em corrotinas C++20 ou task graphs apontando para objetos destruídos), *data races* silenciosas em qualquer variável compartilhada sem `std::atomic`, UB em *signed integer overflow*, leituras não inicializadas de membros de `struct` e *strict aliasing* (`reinterpret_cast`).
- **Na Fronteira FFI (`Rust <-> C++`) [FATO]**:
  1. **Unwinding através da Fronteira**: Se um `panic!` do Rust atravessar uma função `extern "C"` para um frame C++, ou uma exceção C++ (`throw`) atravessar para o Rust sem a ABI explícita `extern "C-unwind"` e captura na borda (`std::panic::catch_unwind` / `try-catch`), ocorre **Undefined Behavior imediato** (ou `abort` abrupto corrompendo locks e saves).
  2. **Assimetria de Alocadores**: Alocar um buffer no lado C++ (`new` / `malloc` do CRT específico) e liberá-lo no lado Rust (`Box::from_raw` / `Vec::from_raw_parts`) — ou vice-versa — causa corrupção silenciosa de heap, especialmente no Windows onde DLLs/módulos podem vincular instâncias distintas do allocator.
  3. **Invalidação por `Move` do Rust**: Em Rust, todo tipo não-`Pin` pode ser movido livremente em memória (`memcpy` bit-a-bit). Se o C++ armazenar o endereço `this` ou ponteiro interno para uma struct Rust que depois é movida para dentro de um `Vec` ou retornada por valor, o C++ passa a deter um ponteiro *dangling*!
  - **Mitigação Arquitetural FFI [RECOMENDAÇÃO PROVISÓRIA]**: Banir bindings manuais `extern "C"` espalhados pelo código. Concentrar 100% da fronteira FFI através do crate **`cxx`** (`#[cxx::bridge]`, MIT/Apache-2.0) que valida layouts de tipos estaticamente nos dois compiladores, usar **Handles Geracionais Opacos (`u64 = index:32 | generation:32`)** em vez de ponteiros brutos compartilhados entre linguagens, e transferir buffers pesados com funções explícitas de *release callback* pertencentes ao idioma que alocou a memória.

---

### 3.2 Arsenal de Detecção, Reprodução e Prevenção: Capacidades e Limitações Reais

| Ferramenta | Alvo Principal | Custo de Runtime | Garantias e Pontos Fortes | Limitações Reais (Onde Ela Falha!) |
| :--- | :--- | :--- | :--- | :--- |
| **Miri** (Rust MIR Interpreter) | UB em `unsafe` Rust, *Tree Borrows*, bytes não inicializados, leaks, data races, C11 weak atomics. | **100x a 1.000x** mais lento | **Exatidão semântica extrema.** Pega violações sutis de *pointer provenance* e aliasing que passam despercebidas no ASan em x86! | **Não executa C/C++ FFI externo, chamadas de GPU nem assembly inline SIMD não suportado.** Exige isolar estruturas `unsafe` em crates puros de domínio para testar. |
| **AddressSanitizer (ASan) + LSan** | Use-after-free, heap/stack/global buffer overflow, memory leaks. | **~2x CPU, ~2–3x RAM** | Rápido o suficiente para rodar o jogo completo com gráficos ativos! Funciona através de FFI Rust+C++ se ambos usarem o mesmo LLVM runtime (`Clang` + `rustc -Zsanitizer=address -Zbuild-std`). | **Cego a UAF dentro de *Custom Arena / Pool Allocators*** a menos que o próprio alocador chame macros `ASAN_POISON_MEMORY_REGION` ao reciclar slots! |
| **ThreadSanitizer (TSan)** | Data races em memória e uso incorreto de mutexes. | **~5x–15x CPU, ~5x–10x RAM** | Excelente para validar pools de workers C++ e código FFI híbrido sob carga real de streaming de chunks. | Só detecta corridas nos caminhos executados; pode emitir falsos positivos com `atomic_thread_fence` ou primitivas `futex` customizadas sem anotação TSan. |
| **UBSan** | Overflow de inteiro com sinal (C++), ponteiros desalinhados, null deref, shifts inválidos, `vptr` inválido. | **~1.2x CPU** (muito leve) | Overhead tão baixo que pode ficar permanentemente ligado em todas as builds de Debug/CI de C++. | Não rastreia lifetimes temporais (UAF) nem concorrência. |
| **Loom** (`tokio-rs/loom`) | Verificação exaustiva de permutações atômicas sob memória fraca C11 (`Relaxed`, `AcqRel`). | Exponencial no nº de operações | Encontra bugs de `Ordering::Relaxed`/`Acquire` que **jamais** falhariam em uma CPU x86_64 (TSO forte), mas quebrariam em ARM64 (Apple Silicon / consoles / servidores ARM)! | **Explosão combinatória severa.** Inviável para sistemas grandes; restrito a testar uma estrutura *lock-free* isolada com 2–3 threads e poucas operações. |
| **Shuttle** (`awslabs/shuttle`) | *Randomized Concurrency Testing* (algoritmo PCT) para subsistemas concorrentes inteiros. | Linear por execução (milhares de seeds/min) | Escala para testar o `ChunkStreamingPipeline` inteiro com 16 tasks concorrentes, cancelamentos e canais, controlando deterministicamente o escalonamento! | Probabilístico (não exaustivo como o Loom), embora PCT ofereça garantias matemáticas fortes para bugs de baixa profundidade de preempção. |
| **Kani** (Rust Model Checker) | Prova simbólica limitada (*Bounded Model Checking* via CBMC) de ausência de panics/UB. | Alto em loops grandes (SAT/SMT) | Prova matematicamente para **todos os $2^{64}$ valores possíveis** que uma função de bit-packing de paleta ou indexação Morton nunca entra em panic nem sofre overflow. | Não escala para estruturas dinâmicas complexas ou grafos grandes. |
| **Linux `rr` (Record & Replay)** | Gravação determinística de execução real no Linux e *Reverse Debugging* (`reverse-continue`, `watch -l`). | **~1.2x–2x CPU** na gravação | Quando um crash ou race condition acontece 1 vez em 500 rodadas no Linux, grava o trace completo e permite **voltar no tempo** no GDB até a instrução exata que corrompeu o ponteiro! | Funciona apenas em Linux x86_64/AArch64 com acesso a contadores de performance de hardware (PMU) e serializa threads em um único core lógico durante a gravação. |

### 3.3 Padrões Arquiteturais Obrigatórios de Prevenção Concorrente

1. **Instrumentação de Arenas/Pools para ASan e Gerações em Debug**: Todo *Slab/Pool Allocator* customizado do motor deve: (a) em builds com ASan, envenenar a memória livre (`__asan_poison_memory_region`) e desenvenenar na alocação; (b) usar índices geracionais (`SlotMap`) para que qualquer handle antigo guardado acidentalmente falhe de forma determinística e imediata (`generation mismatch`) em vez de ler silenciosamente o novo chunk alocado no mesmo endereço!
2. **Detecção Dinâmica de Inversão de Ordem de Locks (Estilo `lockdep` do Linux)**: Em builds de desenvolvimento/CI, encapsular `Mutex`/`RwLock` em um wrapper instrumentado (como `tracing-mutex` ou grafo local por thread `thread_local! { HELD_LOCKS: SmallVec<[LockRank; 8]> }`). Todo tipo de lock recebe uma hierarquia numérica explícita (`LockRank::GlobalWorld < LockRank::RegionIndex < LockRank::ChunkState < LockRank::DerivedCache`). **Se uma thread tentar adquirir um lock de rank menor ou igual a um lock que já segura, o motor dispara `assert!` imediatamente**, detectando o deadlock latente na primeira execução single-thread, sem precisar que duas threads colidam no tempo exato!
3. **Proibição de Filas Ilimitadas (`Unbounded Channels`) entre Subsistemas**: Toda fila entre rede $\to$ simulação, simulação $\to$ meshing e simulação $\to$ disco deve ter capacidade finita explícita e política de *backpressure* ou *coalescing* (ex.: se um chunk sofre 20 edições antes de o worker pegar a tarefa de meshing, elas coalescem em **1 único ticket dirty** no mapa de pendências, jamais 20 mensagens empilhadas na fila!).
4. **Watchdog de Progresso contra Livelocks e Stalls**: Uma thread sentinela ultra-leve verifica a cada `500 ms` se os contadores atômicos de batimento (`heartbeat_epoch`) do loop principal de simulação e das filas de workers avançaram. Em caso de estagnação (`> 5 s` sem progresso), captura automaticamente os *stack traces* de todas as threads do processo antes de abortar ou acionar diagnóstico.

---

## 4. Confiabilidade da Renderização

Sistemas gráficos de jogos voxel modernos enfrentam um paradoxo severo: para renderizar distâncias de visão enormes (32 a 128+ chunks de raio, centenas de milhões de faces potenciais) a centenas de quadros por segundo, os motores abandonam chamadas simples por objeto e adotam **GPU-Driven Rendering** (*Bindless Descriptors*, *Buffer Device Address*, *Mega-Buffers* subalocados customizados, compressão agressiva de vértices em 32 ou 64 bits, *Compute Frustum/Hi-Z Occlusion Culling* e `vkCmdDrawIndexedIndirectCount`).

**[FATO]** Cada uma dessas otimizações remove redes de segurança da CPU e transfere lógica de ponteiros e sincronização para shaders assíncronos na GPU, onde um erro de 1 barreira ou 4 bytes de offset causa artefatos intermitentes dependentes do fabricante da placa de vídeo ou derruba o driver inteiro (`VK_ERROR_DEVICE_LOST` / TDR).

### 4.1 Estratégias de Validação para os Dez Pontos Críticos de Renderização

#### 1. Consistência das malhas voxel e 3. Artefatos nas transições de LOD
- **Validador Analítico de Malha em CPU (`MeshSanitizer`, ativo em CI/Debug)**:
  - Verifica todo buffer gerado pelo mesher antes do upload: (a) zero `NaN`/`Inf` ou coordenadas fora do volume `[0, CHUNK_SIZE]` (com margem exata de *skirt*/transição se aplicável); (b) zero triângulos degenerados $(\|\mathbf{e}_1 \times \mathbf{e}_2\| > 0)$; (c) orientação consistente da normal geométrica $(\mathbf{e}_1 \times \mathbf{e}_2) \cdot \mathbf{n}_{declarada} > 0$; (d) coordenadas de textura/índice de material estritamente dentro dos limites do Texture Array / Atlas.
  - **Validação Topológica de Costuras de LOD**: Caso o WTN | Voxel utilize LOD geométrico (ex.: *Transvoxel* para terrenos suaves ou agregação SVO/Octree com células de costura para voxels cúbicos), o teste constrói o grafo de meias-arestas (*half-edge graph*) da fronteira entre um bloco `LOD k` e um vizinho `LOD k+1`: toda aresta na interface deve possuir exatamente uma meia-aresta oposta coincidente (**zero arestas abertas de fronteira = zero fendas geométricas matematicamente garantidas**!).
- **O Teste da Caixa Escura com Cor Sentinela (*Sentinel Clear-Color Pinhole Test*)**:
  - **Como funciona**: Constrói-se uma casca voxel completamente fechada (incorporando quinas de Greedy Meshing, junções de 8 chunks e transições `LOD 0 <-> LOD 1 <-> LOD 2`), desliga-se qualquer neblina/skybox e limpa-se o Color Attachment com Magenta Puro (`RGBA = (1.0, 0.0, 1.0, 1.0)`), proibindo o uso dessa cor exata na paleta de teste. Uma câmera automatizada renderiza 500 frames varrendo posições com *offsets sub-pixel irracionais* (ex.: múltiplos da razão áurea $\varphi$ para exercitar regras de arredondamento de sub-pixel `16.8` fixo do rasterizador de hardware!).
  - **Critério absoluto**: Um compute shader de redução conta quantos pixels no framebuffer possuem `color == vec4(1, 0, 1, 1)`. **Se `magenta_pixel_count > 0`, o teste falha imediatamente**, revelando fendas de *T-junction* de 1 único pixel que jamais seriam notadas em uma comparação percentual de imagem (onde 1 pixel em $1920 \times 1080$ representa `0.000048%` da imagem!).

#### 2. Precisão das operações de culling (Frustum, Face Cone e Hi-Z Occlusion)
- **Por que o Hi-Z Occlusion Culling falha sutilmente**: Quando a resolução da janela não é potência de 2 (ex.: $1920 \times 1080$, $2560 \times 1440$ ou modo janela redimensionado pelo usuário para $1367 \times 749$), uma redução ingênua $2 \times 2$ ao gerar o mipmap da pirâmide de profundidade (*Hierarchical-Z*) descarta a última coluna/linha ímpar de texels! Um objeto distante projetado naquela borda do texel lê uma profundidade oclusora falsa (mais próxima que a real) e é **indevidamente descartado (*false occlusion*)**, fazendo montanhas ou prédios piscarem! Outro erro clássico é testar o AABB contra o Hi-Z do frame $t-1$ sem considerar a matriz de reprojeção e sem desabilitar o culling para AABBs que cruzam o *near plane* ou saíram do frustum no frame anterior.
- **Implementação de Referência (Oráculo Gráfico de Visibilidade)**:
  - O motor deve manter um modo `ValidationRenderMode::VisibilityOracle`:
  - Para a mesma cena e câmera congelada, renderiza-se um **Visibility Buffer** (`R32_UINT` gravando `chunk_slot_id`) em duas passagens:
    1. **Oráculo ($\mathcal{O}_{vis}$)**: Culling totalmente desligado na GPU (apenas *Frustum Culling* conservador testado em ponto flutuante de dupla precisão `f64` na CPU, submetendo todos os chunks visíveis no frustum via `vkCmdDrawIndexed`).
    2. **Pipeline Otimizado ($\mathcal{S}_{vis}$)**: Todo o pipeline GPU-Driven (Compute Frustum + Normal Cone Culling + Two-Phase Hi-Z Occlusion Culling + `DrawIndirectCount`).
  - Um Compute Shader compara $\mathcal{O}_{vis}(x, y)$ e $\mathcal{S}_{vis}(x, y)$ em cada pixel da tela: se houver discrepância, grava o `chunk_slot_id` faltante em um *Diagnostic Buffer*! Resultado: sabemos não apenas que o culling errou, mas **exatamente qual chunk e qual AABB sofreram falso negativo**, testando automaticamente resoluções ímpares torturantes como $1023 \times 577$ no CI!

```mermaid
flowchart LR
    Scene["Cena Voxel Congelada + Camera (Resolucao Impar 1023x577)"] --> Oracle["Passagem A: Oraculo Conservador (Sem Occlusion Culling)"]
    Scene --> Fast["Passagem B: Pipeline GPU-Driven (Hi-Z + Cone + IndirectCount)"]
    Oracle --> VB_A["Visibility Buffer A (ChunkID + TriID)"]
    Fast --> VB_B["Visibility Buffer B (ChunkID + TriID)"]
    VB_A --> Diff["Compute Shader Diff Exato (Pixel a Pixel)"]
    VB_B --> Diff
    Diff --> Assert["0 Pixels Divergentes = Aprovado | > 0 = Dump automatico de .rdc (RenderDoc)"]
```

#### 4. Sincronização CPU–GPU, 5. Recursos gráficos, 6. Vazamentos de VRAM e 7. Corrupção de buffers
- **Prevenção de GPU Use-After-Free e Corrupção de Staging/Mega-Buffers**:
  - Toda liberação de sub-bloco do *Mega-Buffer* de malhas (quando um chunk é descarregado ou ganha uma malha nova em outro offset) **nunca** devolve o bloco imediatamente à lista livre (*free-list*) do subalocador! Ela insere `(SubAllocation, last_used_timeline_value)` em uma **Fila de Aposentadoria (*Deferred Deletion Queue*)**. O bloco só retorna à *free-list* depois que `vkGetSemaphoreCounterValue(gpu_timeline_semaphore) >= last_used_timeline_value`.
  - Em modo de validação (`gpu_debug_poison`), antes de reciclar ou liberar uma subalocação de malha, um comando `vkCmdFillBuffer` preenche a região morta com `0xDEADBEEF` (que decodifica como coordenadas inválidas gigantes ou `NaN`). Se qualquer `IndirectDrawCommand` obsoleto na GPU ainda apontar para aquela região por erro de sincronização, o **GPU-AV** ou o monitor de tela acusa o erro instantaneamente em vez de renderizar silenciosamente pedaços da malha antiga!
- **Detecção de Vazamentos e Fragmentação de VRAM**:
  - Uso de alocador auditável (ex.: `VulkanMemoryAllocator` em C++ ou `gpu-allocator` em Rust, ambos licença MIT) com *tracking* de callstack/tag por recurso (`"chunk_mesh_(12,-4,3)"`).
  - **Invariante de Encerramento em 100% dos Testes Gráficos**: Ao destruir o mundo de teste e aguardar `vkDeviceWaitIdle`, `allocator.allocated_bytes() == 0` é verificado com `assert_eq!`. Qualquer byte de VRAM órfão falha o build no ato.

#### 8. Vulkan Validation Layers, Ferramentas de Análise e Automação Headless
- **[FATO]** Ativar apenas o preset padrão de `VK_LAYER_KHRONOS_validation` **não** detecta a maioria das corridas de dados dentro da GPU nem acessos fora dos limites dentro de shaders *Bindless*! É indispensável habilitar explicitamente nas suítes de teste:
  1. **Synchronization Validation (`VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT` / SyncVal)**: Rastreia leituras e escritas em sub-regiões de buffers e imagens entre `vkCmdDispatch` (compute meshing/culling), `vkCmdCopyBuffer` (upload de chunks) e `vkCmdDrawIndexedIndirectCount`, detectando hazards `WRITE_AFTER_READ`, `READ_AFTER_WRITE` e `WRITE_AFTER_WRITE` por barreiras de memória ou *pipeline stages* incompletos.
  2. **GPU-Assisted Validation (`GPU-AV`)**: Instrumenta o bytecode SPIR-V dos shaders para validar em tempo real índices em arrays de descritores *bindless*, ponteiros `buffer_reference` (BDA) e argumentos gerados pela própria GPU dentro dos buffers de `DrawIndirect`!
  3. **Best Practices Layer**: Alerta sobre padrões patológicos específicos de arquiteturas mobile/tiled ou desktop (alocações pequenas excessivas, barreiras redundantes, pipeline stalls).
- **Automação Headless em CI com Mesa Lavapipe**:
  - **[FATO]** O **Lavapipe** (implementação Vulkan 1.3 completa em software via LLVM dentro do Mesa 3D, licença MIT) permite rodar toda a pilha `Engine -> Vulkan -> SyncVal -> GPU-AV -> Lavapipe` dentro de containers Linux comuns (GitHub Actions / GitLab CI) sem placa de vídeo física, validando renderização offscreen, compute shaders, *Sentinel Pinhole Tests* e *Visibility Oracles* a cada Pull Request!
- **Integração Programática com RenderDoc e Diagnóstico de GPU Crash**:
  - Integrar o header leve `renderdoc_app.h` (MIT): quando um teste automatizado detecta falha no *Visibility Oracle* ou *Pinhole Test*, o harness aciona `StartFrameCapture()`, re-executa o frame defeituoso, chama `EndFrameCapture()` e anexa o arquivo `.rdc` diretamente aos artefatos da falha no CI!
  - Em produção/hardware físico, habilitar `VK_EXT_device_fault` e marcadores de *breadcrumbs* em buffers mapeados em host (`HOST_VISIBLE | HOST_COHERENT`) antes e depois de cada render pass para diagnosticar `VK_ERROR_DEVICE_LOST` causados por bugs de driver ou timeouts (TDR).

#### 9. Falhas de shaders, 10. Compatibilidade de GPUs/Drivers e Diferenças entre Plataformas
- **Validação Estática Multi-Target no Build**: Todo shader deve passar por `spirv-val` (SPIRV-Tools) e transpilação/validação cruzada (ex.: SPIR-V $\to$ DXIL / MSL via `SPIRV-Cross` ou `naga`) no CI, mesmo quando o desenvolvedor trabalha apenas no Windows ou Linux, impedindo uso acidental de extensões exclusivas não declaradas.
- **Camada Simuladora de Limites Restritivos (*Strict Min-Spec Clamp Wrapper*)**: Desenvolvedores costumam usar GPUs topo de linha onde `minUniformBufferOffsetAlignment = 16` ou `64` bytes e `nonCoherentAtomSize = 64`, mas a especificação Vulkan permite até `256` bytes em outras GPUs! Nosso wrapper de dispositivo em modo debug/CI deve forçar artificialmente os **piores alinhamentos e menores limites permitidos pelo perfil mínimo de hardware do jogo**, capturando incompatibilidades de hardware no computador do próprio desenvolvedor antes mesmo de rodar na matriz física de GPUs!

---

## 5. Persistência e Proteção dos Mundos ("Zero Perda Tolerável")

Para o jogador de um sandbox voxel, o arquivo do mundo não é um mero "progresso de fase": é uma obra autoral única de centenas ou milhares de horas. **Qualquer corrupção não recuperável ou perda silenciosa de construções deve ser classificada como falha catastrófica de Severidade 0 (S0).**

### 5.1 Por que Mundos Voxel Corrompem na Prática: Lições da Literatura e de Motores Reais

1. **Lição do Formato Anvil (`.mca`) do Minecraft [EVIDÊNCIA EXTERNA]**: O formato tradicional de regiões de $32 \times 32$ chunks mantém uma tabela mutável *in-place* de 8 KB no cabeçalho apontando para setores de 4 KB no corpo do arquivo. Sob queda de energia ou encerramento abrupto (`SIGKILL` / tela azul), ocorrem três falhas clássicas documentadas amplamente por administradores de servidores:
   - *Header Truncation / Torn Table*: O cabeçalho é parcialmente gravado.
   - *Sector Overlap*: Um chunk cresce, é alocado em novos setores e o processo morre antes da sincronização coordenada da tabela de setores livres, levando dois chunks a compartilharem setores físicos e corromperem o stream comprimido um do outro.
   - *Chunk Swapping ("Wrong Location")*: Desalinhamento entre atualização de ponteiros de cabeçalho e flush de blocos de dados faz a coordenada $[X, Z]$ apontar para o setor de $[X', Z']$, transplantando pedaços inteiros de montanhas para o meio da base do jogador!
2. **Lição de Sistemas de Armazenamento — Bairavasundaram et al. (USENIX FAST 2008) [EVIDÊNCIA EXTERNA]**: O estudo empírico sobre mais de 1,5 milhão de discos rígidos ao longo de 41 meses provou que discos comerciais sofrem corrupção silenciosa (*bit rot*), **escritas mal direcionadas (*misdirected writes*** — o controlador grava um bloco válido no endereço físico errado!) e **escritas fantasmas (*phantom/lost writes*** — o drive reporta sucesso, mas o setor físico mantém a versão velha!). Um checksum simples guardado *apenas dentro do próprio bloco* **não detecta *phantom writes*** (pois o bloco antigo tinha um checksum internamente válido!).
3. **Lição de Crash Consistency em Sistemas de Arquivos — Pillai et al., ALICE (USENIX OSDI 2014) [EVIDÊNCIA EXTERNA]**: Analisando 11 sistemas famosos (incluindo LevelDB, Git e configurações de bancos de dados), os autores descobriram **60 vulnerabilidades de corrupção sob queda de energia** porque aplicações assumem erroneamente que `write(temp) -> rename(temp, target)` é atômico e durável sem `fsync(temp)` **antes** do `rename` e `fsync(parent_dir)` **após** o `rename`! Sem `fsync(temp)`, sistemas de arquivos com *delayed allocation* (como `ext4` em certos modos ou XFS) podem persistir a entrada de diretório renomeada apontando para um arquivo de **0 bytes** ou cheio de zeros após o reboot!

### 5.2 Arquitetura de Persistência Resiliente Recomendada para o WTN | Voxel

**[RECOMENDAÇÃO PROVISÓRIA]** O WTN | Voxel não deve jamais sobrescrever dados de chunks *in-place* sem proteção transacional. Existem dois caminhos tecnicamente legítimos, ambos muito superiores a arquivos de região ingênuos:

- **Caminho A (Motor Transacional Embarcado Validado — SQLite em modo WAL)**:
  - **[EVIDÊNCIA EXTERNA]** Usado com sucesso em jogos voxel (ex.: *Luanti* oferece backend SQLite/LevelDB; *Vintage Story* utiliza SQLite para armazenamento de chunks de mundo!). O SQLite em modo `PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;` (ou `FULL` em checkpoints críticos) oferece commits atômicos multi-tabela (permitindo salvar chunks + inventário de jogadores + metadados globais **na mesma transação ACID**!), leituras concorrentes sem bloquear escritas e um código testado contra quedas de energia com milhões de testes TH3. Combinado com uma extensão de checksum por página (SQLite Checksum VFS) ou coluna explícita `blake3_hash` validada na aplicação, entrega confiabilidade industrial imediata com licença de **Domínio Público**.
  - *Trade-off a avaliar em conjunto com a equipe de Desempenho*: Overhead de B-Tree freelist/vacuum em mundos de dezenas de gigabytes com escrita massiva em servidores dedicados de 100 jogadores.
- **Caminho B (Motor Regional Log-Structured / Copy-on-Write Customizado com WAL e Ping-Pong Superblocks — Inspirado em ZFS e LMDB)**:
  - Caso as metas extremas de vazão de I/O (`io_uring` / `IORING_OP_WRITEV` / DirectStorage) justifiquem um formato próprio de regiões (ex.: regiões 3D de $16 \times 16 \times 16$ chunks), ele **deve obrigatoriamente** obedecer às 5 regras estruturais abaixo:

```mermaid
flowchart TD
    subgraph RegionFile["Arquivo de Regiao Resiliente (.wtnr)"]
        SB_A["Superblock Slot A (4 KB): magic, tx_id=104, root_index_offset, root_index_blake3, sb_crc"]
        SB_B["Superblock Slot B (4 KB): magic, tx_id=105, root_index_offset, root_index_blake3, sb_crc"]
        Payloads["Segmentos Append-Only / CoW de Chunks Comprimidos (Zstd/LZ4)"]
        SelfID["Cada Chunk Header: magic, schema_ver, coord_xyz, chunk_epoch, raw_len, comp_len"]
        Index["Bloco de Indice CoW (tx_id=105): Mapa coord -> (offset, len, epoch, xxhash3_128_do_payload)"]
    end

    SB_B -->|Aponta para tx_id maior valido| Index
    SB_A -.->|Fallback instantaneo se Slot B tiver hash invalido| OldIndex["Indice Anterior Intacto (tx_id=104)"]
    Index -->|Parent-Pointer Checksum valida payload E identidade| Payloads
    Payloads --- SelfID
```

1. **Zero Sobrescrita *In-Place* (Copy-on-Write Estrito)**: Chunks modificados e o novo bloco de índice da região são sempre gravados em setores livres (alocados fora do conjunto ativo da transação `tx_id` atual). Os setores da versão `tx_id` só podem ser reutilizados após `tx_id + 2` estar duravelmente sincronizado!
2. **Self-Identifying Chunk Headers + Parent-Pointer Checksums (Padrão ZFS)**: Cada chunk comprimido começa com suas próprias coordenadas `(X, Y, Z)` e `chunk_epoch`. O bloco de índice pai armazena `(offset, size, expected_epoch, xxhash3_128_hash)`. Isso satisfaz o invariante $I_{12}$: detecta 100% de *bit rot*, *torn writes*, *sector overlaps*, *misdirected writes* e *phantom writes*!
3. **Protocolo de Commit em Duas Barreiras com Superblock Ping-Pong (Slots A e B)**:
   - Passo 1: Grava novos chunks + novo Bloco de Índice CoW no final/espaço livre do arquivo.
   - Passo 2: Executa `fsync` / `FlushFileBuffers` barreira 1 (garante que payloads e índice estão na mídia não-volátil).
   - Passo 3: Grava o Superblock de 4 KB no slot mais antigo (`tx_id % 2`), contendo `tx_id_novo`, ponteiro e hash BLAKE3 do novo índice, e hash do próprio Superblock.
   - Passo 4: Executa `fsync` / `FlushFileBuffers` barreira 2.
   - *Propriedade de recuperação*: Na abertura, o motor lê Slot A e Slot B (8 KB totais). Escolhe o slot com maior `tx_id` cujo hash interno e hash da raiz do índice sejam válidos. Se a energia caiu no Passo 1, 2 ou 3, o slot anterior está **100% intacto e intocado**!
4. **Coerência Transacional Global (Manifesto Raiz do Mundo — Anti-Duping)**:
   - Para impedir dessincronização entre `players/`, `entities/` e `regions/` (causa número 1 de duplicação ou sumiço de itens sob crash!), todo checkpoint de salvamento é coordenado por um **World Commit Manifest (`manifest.wal`)**: as regiões gravam seus novos índices preparando a época global `SaveEpoch = K`, os estados de jogadores são gravados em `players_epoch_K`, ambos sofrem `fsync`, e por fim um único registro atômico `COMMIT SaveEpoch K` (listando os `tx_id` correspondentes de cada região tocada) é sincronizado no manifesto raiz. Na recuperação pós-crash, qualquer região que tenha avançado para `K` sem que o manifesto raiz tenha comitado `K` faz *rollback* automático de seu ponteiro para o slot de `K-1`!
5. **Salvamento Incremental sem Stutter**:
   - No tick de checkpoint, o loop principal não comprime nem faz I/O: ele apenas clona ponteiros `Arc` imutáveis dos chunks marcados com `dirty_since_last_save = true` (Copy-on-Write em memória: se o jogador editar o chunk 1 ms depois, `Arc::make_mut` clona apenas o array daquele chunk de ~8–32 KB) e entrega o snapshot consistente da época `K` para o pool de background comprimir (`LZ4` para streaming quente ou `Zstd` nível 3 com dicionário treinado em chunks voxel!) e persistir.

### 5.3 Backups, Quarentena Cirúrgica, Migrações de Versão e Testes de Corrupção

- **Estratégia de Backup Integrada (Retenção GFS — Grandfather-Father-Son)**:
  - O jogo não deve exigir que o usuário lembre de zipar pastas manualmente. O motor mantém snapshots leves automáticos (explorando *CoW reflinks* `ioctl(FICLONE)` / `CopyFileEx` em sistemas de arquivos modernos como Btrfs/APFS/ReFS, ou backups incrementais por região/WAL apenas das regiões modificadas!): últimos 3 checkpoints de sessão (15 min), 3 diários e 2 semanais, além de **backup obrigatório imutável antes de qualquer atualização de versão do jogo ou mudança na lista de mods**.
- **Validação Rigorosa no Carregamento e Isolamento de Falha (*Quarantine, Never Brick*)**:
  - Todo dado lido do disco é tratado como **entrada hostil não confiável** (mesmo pipeline de validação de limites, invariantes $I_2, I_3, I_{12}$ e tamanhos máximos descomprimidos contra *zip bombs*).
  - Se um setor físico do SSD morrer e corromper o chunk `(42, -1, 10)`, o motor move o blob defeituoso para `world/quarantine/chunk_42_-1_10_corrupt.bin`, busca automaticamente a versão mais recente íntegra daquele chunk específico nos snapshots locais de backup e, se inexistente, oferece à autoridade do mundo (jogador/admin) restaurar apenas aquele cubo $N^3$ via geração procedural limpa.
- **Como Validar Mudanças no Formato de Armazenamento ao Longo dos Anos**:
  1. **Evolução Aditiva e Tabelas Locais de Paleta**: Jamais gravar IDs numéricos internos efêmeros do motor no disco. Cada chunk/região armazena sua própria tabela de mapeamento `LocalIndex <-> CanonicalNamespacedString` (ex.: `"wtn:basalt"`, `"mymod:copper_pipe[facing=north]"`). Se um bloco de mod não estiver instalado, o chunk mantém o identificador e seu blob binário opaco de metadados preservados (*Unknown Block Passthrough*) em vez de zerar para `Ar`.
  2. **Pipeline Puro e Testável de Migração (`Schema V_k -> V_{k+1}`)**: Migradores são funções puras `fn migrate_chunk_v3_to_v4(ChunkV3) -> Result<ChunkV4, MigrationError>` encadeadas sob demanda (*lazy migration on chunk load*, evitando converter 40 GB de mundo de uma só vez ao abrir um save antigo!).
  3. **Três Gates Obrigatórios de CI para Qualquer Mudança de Schema**:
     - *Gate 1 (Golden Historical World Corpus)*: Repositório Git LFS / S3 interno contendo saves reais congelados de **todas** as versões já publicadas ($V_1, V_2, \dots, V_n$). Todo PR deve carregar, migrar para $V_{atual}$ e validar 100% dos invariantes $I_2$–$I_{12}$ em todos eles.
     - *Gate 2 (Teste de Comutatividade de Migração)*: `Migrate_V1_to_V3(Save_V1)` deve resultar em estado semanticamente idêntico e passar nos mesmos testes que `Migrate_V2_to_V3(Migrate_V1_to_V2(Save_V1))`.
     - *Gate 3 (Power-Loss Fault Injection durante a Migração)*: O simulador corta a energia artificialmente no meio da migração de um mundo $V_{n-1} \to V_n$; ao reiniciar, o mundo deve abrir perfeitamente sem chunks metade-$V_{n-1}$ corrompidos!

---

## 6. Multiplayer e Sistemas Distribuídos

### 6.1 Modelo Arquitetural e Implicações para Correção: Lockstep vs. Autoridade do Servidor

**[FATO]** Existem dois paradigmas fundamentais de sincronização em jogos multiplayer:
1. **Deterministic Lockstep** (ex.: *Factorio*, RTS clássicos): Apenas os comandos de entrada dos jogadores trafegam na rede; todos os clientes simulam 100% do mapa em passo travado. *Inadequado na forma pura para um sandbox voxel 3D aberto e competitivo/público* por três motivos: (a) exige que cada cliente baixe e mantenha na RAM todo o mundo ativo de todos os jogadores espalhados a quilômetros de distância; (b) expõe dados ocultos no subsolo a *map-hacks / X-Ray cheats*; (c) um único bit divergente derruba o cliente inteiro exigindo re-download completo do mapa.
2. **Servidor Autoritativo com Streaming Seletivo de Chunks, Predição no Cliente e Reconciliação** (*Server-Authoritative State Replication*): O servidor é o árbitro único da verdade ($\mathcal{W}_t$). Cada cliente recebe apenas a bolha espacial de chunks ao seu redor, prediz localmente seu próprio movimento e interações imediatas com blocos para ocultar a latência (RTT), e reconcilia seu estado local quando pacotes autoritativos chegam do servidor.

**[HIPÓTESE]** Embora o protocolo de produção deva ser **Servidor Autoritativo**, projetar a lógica de simulação física local e de edição de blocos de forma **estritamente determinística** reduz drasticamente as correções bruscas (*rubber-banding*) da predição no cliente e viabiliza o uso de **Deterministic Simulation Testing (DST)** em todo o stack multiplayer!

---

### 6.2 Engenharia de Resiliência sob as Onze Condições Adversas de Rede

#### 1. Latência variável (Jitter), 2. Perda de pacotes e 3. Duplicação e reordenação
- **Erro comum em testes de rede**: Testar apenas com `5%` de perda aleatória uniforme independente (distribuição de Bernoulli) e latência fixa de `100 ms`. Na Internet real (Wi-Fi congestionado, rotas móveis 4G/5G, bufferbloat de roteadores domésticos), perdas ocorrem em **rajadas correlacionadas (*burst loss*)** seguidas de picos súbitos de jitter (`40 ms -> 380 ms -> 45 ms`).
- **Modelagem realista no Simulador de Rede**: Utilizar um **Modelo Markoviano de 2 Estados de Gilbert-Elliott** (estado *Bom* com perda `0.1%` e estado *Ruim/Congestionado* com perda `40%–80%` durante `150–600 ms`), combinado com atraso distribuído segundo curva Log-Normal/Pareto, duplicação (`1%–3%`) e inversão deliberada da ordem de entrega de datagramas.
- **Separação de Canais para Evitar *Head-of-Line (HoL) Blocking***: Utilizar transporte sobre UDP estruturado por fluxos independentes (ex.: protocolo QUIC ou camada confiável/não-confiável customizada tipo `GameNetworkingSockets` / `quinn`):
  - *Datagramas efêmeros não-confiáveis com número de sequência monotônico*: Posição/orientação de entidades (pacotes atrasados ou duplicados com `seq <= last_applied_seq` são descartados em $O(1)$).
  - *Streams independentes por Chunk / Transação de Bloco*: A perda de 1 pacote contendo o payload comprimido de um chunk distante na borda da neblina **jamais** pode bloquear a entrega imediata da edição de um bloco a 2 metros do jogador!

#### 4. Desconexões, 5. Reconexões e Retomada Incremental
- Quando um jogador sofre queda momentânea de Wi-Fi ou *NAT Rebinding* (mudança de porta UDP de origem) por `3–10 segundos`, reenviar do zero os `2.000+` chunks em sua área de visão consome dezenas de megabytes, causa pico de CPU no servidor e deixa o jogador no escuro.
- **Protocolo de Reconexão Baseado em Épocas (`Session Resume + Epoch Diff`)**: O token de sessão permanece reservado no servidor por uma janela curta configurável (ex.: `45 s`). Ao reconectar, o cliente envia um resumo compacto de suas épocas locais `(region_id -> compact_epoch_vector / Merkle root)`. O servidor reenvia **apenas os chunks cuja `voxel_epoch` avançou** durante os segundos de ausência e invalida os demais. O teste automatizado derruba a conexão virtual aleatoriamente a cada `20 s` e verifica se após a reconexão o estado do cliente converge bit-a-bit com o servidor ($I_{10}$ estendido à rede).

#### 6. Alterações concorrentes realizadas por jogadores e 7. Dessincronização (Rollback Voxel Completo)
Considere a colisão temporal clássica: no tick `T`, o Jogador A (RTT `30 ms`) tenta colocar um bloco de `Obsidiana` em `(10, 65, 10)`, enquanto o Jogador B (RTT `220 ms`) já havia saltado ocupando o espaço físico de `(10, 65, 10)` ou colocado `Madeira` ali.
- No cliente de A, a **Predição Otimista** colocou `Obsidiana` localmente para resposta instantânea (`0 ms`), atualizou a luz local, regerou a malha do chunk e permitiu que A subisse em cima desse bloco predito!
- `35 ms` depois, o servidor rejeita a transação `tx_id = 89` de A (`RejectReason::EntityIntersecting` ou conflito vencido por B).
- **Por que jogos voxel dessincronizam aqui**: Muitos motores apenas restauram o ID do voxel no array para `Ar` ou `Madeira`, esquecendo de reverter efeitos colaterais encadeados!
- **Protocolo de Reconciliação Limpa em 4 Passos**:
  1. Manter no cliente um **Log de Predições Pendentes (`PendingVoxelEdits`)** contendo `(tx_id, tick, coord, previous_block_snapshot, predicted_block)`. Qualquer atualização autoritativa recebida do servidor é aplicada à **Base Autoritativa** do chunk, e as predições ainda não confirmadas (`tx_id > last_acked_tx`) são reaplicadas por cima.
  2. Se `tx_id` é rejeitada, ela é removida do log; a Base Autoritativa prevalece, incrementando `client_render_epoch` para disparar obrigatoriamente **recálculo de iluminação local ($\mathcal{L}$), malha ($\mathcal{M}$) e colisor ($\mathcal{C}$)**.
  3. **Reconciliação Física acoplada**: Se a posição física predita do jogador dependeu de colisão nos ticks `[T_tx .. T_now]` dentro do AABB expandido do bloco rejeitado, o cliente rebobina o estado cinemático do próprio jogador para `T_tx` e re-simula os comandos de movimento `[T_tx .. T_now]` contra o colisor corrigido, evitando que o jogador fique preso dentro de geometria sólida ou atravesse o chão.
  4. **Expiração de Predição Órfã (*Lease Timeout*)**: Se após `1.500 ms` nenhuma confirmação chegar (desconexão silenciosa), a predição entra em estado visual translúcido/alerta e sofre rollback seguro, impedindo que o jogador construa uma ponte fantasma de 50 blocos durante um *lag spike*.

#### 8. Sobrecarga do servidor (*Graceful Degradation & Backpressure*)
- Sob ataque ou concentração súbita de 80 jogadores na mesma área com máquinas e explosões:
  - O servidor **nunca** deve deixar filas de pacotes de entrada ou saída crescerem indefinidamente até sofrer crash por OOM.
  - Deve operar com **Orçamento Estrito por Tick**: tarefas não críticas ao determinismo imediato (como envio de novos chunks distantes de horizonte para jogadores em movimento rápido) sofrem *throttling* adaptativo dinâmico (reduzindo temporariamente a taxa de streaming de borda), preservando prioridade absoluta para processamento de inputs próximos, física e confirmações de blocos.

#### 9. Clientes incompatíveis, 10. Mensagens malformadas e 11. Entradas não confiáveis
**[FATO]** Em multiplayer público, "o cliente está nas mãos do adversário". Um atacante não precisa usar a UI do jogo: ele escreverá um script Python/Rust enviando pacotes binários forjados diretamente ao socket do servidor.
- **Defesas estruturais testadas continuamente por Fuzzing e Testes Adversariais**:
  1. **Handshake Criptográfico de Manifesto**: Na conexão, verifica-se `(protocol_semver, content_registry_blake3_hash, required_wasm_mods_hashes)`. Qualquer divergência recusa a conexão com código estruturado antes de instanciar a sessão de mundo.
  2. **Decodificação Zero-Trust com Cotas Pré-Alocação**: Nenhum deserializer pode confiar em prefixos de comprimento enviados na rede (`len: u64` seguido de `Vec::with_capacity(len)` $\to$ vetor trivial de crash OOM com 1 pacote UDP!). Todo campo variável possui constante estática `MAX_FIELD_LEN` verificada *antes* de alocar um único byte, e o tamanho declarado nunca pode exceder `remaining_packet_bytes`.
  3. **Sanitização Matemática de Entradas Contínuas**: Todo `f32`/`f64` recebido de pacotes de movimento/olhar do cliente deve passar por `val.is_finite()` e verificação de limites (`clamp`/rejeição). **Um único `NaN` aceito na velocidade ou rotação de um jogador propaga-se pela árvore espacial (BVH/Grid) dividindo o espaço por `NaN` e derrubando o servidor inteiro em 1 tick!**
  4. **Validação Estrita de Autoridade no Servidor**: Alcance máximo de interação com compensação de lag limitada (ex.: `max_reach + tolerancia_rtt <= 6.5 blocos` + verificação de linha de visão não obstruída por parede indestrutível), validação de posse real do item no inventário do servidor, e *Rate Limiting* por *Token Bucket* contra *packet flooding* e *clock speedhacks* (cliente enviando 300 pacotes de movimento por segundo para andar 5x mais rápido).

---

### 6.3 Mecanismo de Detecção e Diagnóstico de Divergências Cliente–Servidor

Dessincronizações silenciosas (*silent desyncs* — o servidor acha que a porta está fechada ou que há uma parede, o cliente vê aberto e fica sendo puxado de volta pelo anti-cheat sem entender o porquê) são os bugs mais frustrantes de diagnosticar sem instrumentação nativa.

**[RECOMENDAÇÃO PROVISÓRIA] Protocolo Contínuo de Auditoria de Estado (*Anti-Desync Merkle Beacon*)**:
1. **Função de Hash Canônico de Chunk (`canonical_chunk_hash`)**: Calcula em `< 15 µs` (via `xxHash3` SIMD) um digest de 64 bits sobre `(palette_normalizada, packed_voxels, block_entities_canonicas, light_summary)` do chunk.
2. **Batimento Leve em Produção**: A cada segundo, o servidor escolhe 2 a 4 chunks quiescentes ao redor do cliente (em rotação *round-robin*) e anexa ao pacote de sincronização `(chunk_coord, server_voxel_epoch, expected_hash64)` — apenas **24 bytes extras**!
3. **Verificação Silenciosa no Cliente**: Quando o cliente não possui predições locais pendentes para aquele chunk e `client_epoch == server_voxel_epoch`, ele compara seu `local_hash64` com `expected_hash64`:
   - *Em Produção*: Se divergir, incrementa o contador de telemetria `desync_detected_total`, grava o contexto resumido de diagnóstico e solicita silenciosamente um *Full Chunk Refresh* prioritário ao servidor — **auto-curando (*self-healing*) a visão do jogador em `< 100 ms`** sem exigir desconexão!
   - *Em CI / Simulação Determinística (DST) / Builds de QA*: Uma única divergência de hash aborta o teste imediatamente e dispara o **Forensic Diff Dumper**!
4. **Forensic Diff Dumper + Ring-Buffer de Auditoria**: Em builds de teste, cada chunk mantém um pequeno buffer circular das últimas 16 mutações `(tick, origin_system, local_xyz, old_id -> new_id)`. Ao falhar o hash, o simulador compara voxel por voxel a memória do servidor contra a do cliente e imprime um relatório exato:
   > `DESYNC em Chunk(2, 0, -1) na Epoch 47 | Voxel local (15, 64, 0): Servidor = wtn:stone_brick, Cliente = wtn:air | Última mutação Servidor: [Tick 1402, ExplosionSystem] | Última mutação Cliente: [Tick 1399, PredictedBreakRollbackFailed]`.

```mermaid
sequenceDiagram
    participant C as Cliente (Predicao + Hash Local)
    participant N as Rede Adversa / Simulador DST
    participant S as Servidor Autoritativo

    C->>C: Aplica Predicao Local tx=42 (Epoch predita)
    C->>N: Envia ActionBlockPlace(tx=42, pos, block)
    N->>S: Entrega com Jitter / Reordenacao
    S->>S: Valida Autoridade -> Aplica ou Rejeita (Epoch=19)
    S->>N: Ack/Nack(tx=42) + Delta(Epoch=19) + Beacon(coord, Epoch=19, Hash64)
    N->>C: Recebe confirmacao
    C->>C: Reconcilia Base Autoritativa (Epoch=19) e limpa tx=42
    C->>C: Compara Hash64_Local == Hash64_Servidor
    alt Hash Idêntico
        C->>C: Estado Convergido Verificado
    else Hash Divergente (Desync Detectado!)
        C->>S: Em Producao: Solicita FullChunkRepair(coord) + Telemetria
        C->>C: Em CI/QA: Dispara Forensic Voxel Diff + Falha imediata do teste
    end
```

---

## 7. Extensibilidade, Modding e Estabilidade de Longo Prazo

Oferecer suporte rico a mods e servidores personalizados ao longo de uma década cria uma tensão arquitetural clássica: **como dar poder expressivo aos criadores sem entregar a estabilidade da memória, a segurança do jogador e a liberdade de otimizar o núcleo do motor?**

### 7.1 Arquitetura de Isolamento em Duas Camadas (Zero Bibliotecas Nativas no Cliente)

**[FATO]** Permitir que mods distribuídos automaticamente ao entrar em um servidor personalizado sejam bibliotecas dinâmicas nativas (`.dll`, `.so`, `.dylib`) ou bytecodes sem sandbox de segurança equivale a distribuir um vetor de **Execução Remota de Código Arbitrário (RCE)**: um único servidor malicioso poderia ler chaves SSH, tokens de navegador ou criptografar o disco do jogador, além de qualquer ponteiro nulo em um mod amador derrubar o processo inteiro do jogo com `SIGSEGV`.

**[RECOMENDAÇÃO PROVISÓRIA]** Separar o sistema de extensões em dois níveis estritamente isolados:

1. **Nível 1 — Extensões Puramente Declarativas (*Data-Driven Content Packs*)**:
   - Novos blocos simples, variações geométricas, receitas, tabelas de geração de biomas/minérios, partículas, sons e localizações são descritos exclusivamente por arquivos de dados estruturados validados por **Schemas Tipados Versionados** no carregamento.
   - *Benefício*: **Zero código executável, zero custo de fronteira de script no loop quente** (o motor nativo simula e faz meshing desses blocos exatamente na mesma velocidade SIMD dos blocos oficiais do jogo!) e validação estática 100% determinística antes mesmo de iniciar o mundo.
2. **Nível 2 — Lógica Programável Isolada em Sandbox (*Capability-Based Sandbox*)**:
   - Para comportamentos inéditos de máquinas, regras de jogo customizadas, UIs dinâmicas e geradores procedurais programáveis, existem duas tecnologias maduras com licenças permissivas no estado da arte:

| Critério Técnico | **WebAssembly (`Wasmtime` + Component Model / WIT)** | **Luau (VM Derivada de Lua 5.1 pelo Roblox)** |
| :--- | :--- | :--- |
| **Licença Verificada** | **Apache-2.0 WITH LLVM-exception** | **MIT License** |
| **Linguagens para Modders** | Poliglota: Rust, C/C++, C#, Zig, Go (TinyGo), AssemblyScript | Exclusivamente Luau (sintaxe Lua com tipagem gradual estática) |
| **Isolamento de Memória** | Memória linear própria isolada por bounds-checking/guard pages; impossível corromper ponteiros do Host. | Sandbox total na VM; sem acesso a ponteiros nativos nem bibliotecas `io`/`os` do sistema. |
| **Desempenho Bruto** | Compilação AOT/JIT nativa via Cranelift (~70%–90% da velocidade C/Rust nativa em computação numérica/voxel!). | Interpretador bytecode ultra-otimizado + compilador nativo opcional; excelente para eventos de gameplay, mais lento para loops densos 3D. |
| **Controle Determinístico de CPU** | **Nativo via `Fuel`** (conta instruções exatas executadas!) e **`Epoch Interruption`** (timeout de relógio com overhead mínimo). | **Nativo via `interrupt` callbacks** na VM (contagem de saltos/instruções). |
| **Controle de Memória RAM** | `StoreLimitsBuilder` impõe teto rígido por instância de mod (ex.: máx. `64 MB` de memória linear Wasm). | Callback customizado de `lua_Alloc` permite impor cota estrita de heap por instância de mod. |
| **Segurança de Sistema (FS/Rede)** | **Zero-Trust por padrão**: sem WASI pre-opened dirs/sockets, o módulo não enxerga disco, rede, relógio real nem variáveis de ambiente. | **Zero-Trust**: ambiente global filtrado expõe apenas a tabela da Host API do WTN \| Voxel. |

- **Síntese Comparativa**: **Wasmtime** é superior quando queremos que modders escrevam geradores de terreno customizados, autômatos complexos ou simulações pesadas em múltiplas linguagens com desempenho quase nativo e contratos formais estáticos via **WIT (*WebAssembly Interface Types*)**. **Luau** possui barreira de entrada menor para scripters iniciantes e *hot-reload* instantâneo. Uma arquitetura baseada em uma *Host API* limpa de comandos/eventos permite inclusive suportar Wasm como cidadão de primeira classe (e opcionalmente um runtime Luau compilado ou embutido sobre a mesma Host API no futuro).

---

### 7.2 Limitação de Recursos, Contenção de Falhas e Segurança da Cadeia de Suprimentos

1. **Orçamentos Computacionais Rígidos (*Resource Quotas & Watchdogs*)**:
   - Cada instância de mod recebe uma cota explícita: (a) **Memória**: teto configurável (ex.: `64 MB` padrão por mod, evitando vazamentos que derrubem o servidor); (b) **CPU por Tick**: medido deterministicamente por `fuel` (Wasmtime) ou contador de passos (Luau) — um callback de tick de mod que tente executar um `while(true) {}` sofre *trap* controlado após, por exemplo, `500.000` unidades de combustível (`~0.8 ms`); (c) **Taxa de Mutações/Entidades**: teto máximo de voxels alterados ou entidades instanciadas por tick sem permissão administrativa explícita.
2. **Isolamento Transacional de Falhas (*Staging Buffer + Circuit Breaker*)**:
   - **Regra de Ouro**: Um mod **nunca** recebe um ponteiro mutável direto para a memória interna dos chunks do motor! Toda chamada como `world.set_block(pos, id)` ou `inventory.transfer(...)` grava intenções validadas em um **Transactional Command Buffer do Callback**.
   - Se o mod sofrer `panic`/`trap` (divisão por zero, *out-of-fuel*, violação de memória interna do Wasm ou erro de tipo) na metade do seu callback, o motor simplesmente **descarta o Command Buffer não comitado daquele callback**! O mundo jamais fica em estado meio-atualizado!
   - **Circuit Breaker com Atribuição Clara**: Após $K$ falhas consecutivas de um mesmo handler do `mod_foo`, o motor suspende aquele handler específico (ou coloca os blocos daquele mod em estado inerte seguro), registra o stack trace simbolizado com o nome exato do mod e exibe aviso diagnóstico claro ao jogador/admin, em vez de fechar o jogo na cara do usuário (onde o jogador sempre culpa o jogo base pelo crash de um mod!).
3. **Validação Estática de Conteúdo e Segurança da Cadeia de Suprimentos**:
   - Ao baixar mods de um servidor personalizado: (a) o pacote é verificado por hash criptográfico **BLAKE3** declarado no manifesto assinado; (b) artefatos Wasm são compilados/cacheados localmente com validação completa do verificador de bytecode do Cranelift/Wasmtime; (c) assets (texturas PNG/KTX2, áudios OGG, malhas/JSONs) passam por parsers seguros em Rust (ou isolados no próprio sandbox Wasm!) com limites estritos de dimensões (ex.: rejeitar imagem de `100 bytes` cujo cabeçalho PNG declara `65535 x 65535` pixels visando explodir `16 GB` de RAM na descompressão!).

---

### 7.3 Evolução Arquitetural de Longo Prazo sem Reescritas Frequentes

Como permitir que o WTN | Voxel refatore completamente suas estruturas internas no Ano 4 (por exemplo, trocando o formato de paleta de chunks ou migrando o sistema de iluminação para Ray-Traced Global Illumination / Sparse Voxel DAGs) **sem quebrar todos os mods e mundos dos Anos 1 a 3**?

1. **Desacoplamento Total entre Representação Interna e Fronteira Pública (*Opaque Handles & Value DTOs*)**:
   - A API pública de modding nunca deve expor o layout de memória do chunk (`&[u16]` ou ponteiros para structs internas). Ela deve expor **Operações Semânticas de Domínio** (`get_block(Coord)`, `apply_batch(Span<BlockEdit>)`, `query_entities_in_aabb(AABB)`) e **Handles Opacos Geracionais (`EntityHandle`, `BlockTypeHandle`)**.
   - Para operações em massa (ex.: mod de geração de terreno preenchendo um chunk $32^3$ inteiro), fornece-se um *Buffer Linear Padrão Estável de Transferência* na fronteira WIT (`FlatChunkView`), que o motor converte internamente em SIMD para qualquer que seja a estrutura interna comprimida da versão atual!
2. **Versionamento Semântico de Interfaces (`api_version`) e Camada de Adaptação (*API Shims*)**:
   - Cada mod declara explicitamente a versão da interface WIT/Host que consome (ex.: `wtn:world-api@1.2.0`).
   - Quando a engine introduz `wtn:world-api@2.0.0`, ela não apaga imediatamente a `1.x`: mantém um *Adapter Shim* leve que traduz chamadas `1.x` para o núcleo `2.0` durante uma janela de depreciação previsível (ex.: 2 ciclos maiores de release), emitindo avisos nos logs de desenvolvedor do mod.
3. **Resolução Formal de Dependências (Algoritmo PubGrub / SAT)**:
   - O carregador de mods resolve o grafo de dependências, versões incompatíveis e ordem determinística de carregamento antes de inicializar o mundo, recusando combinações conflitantes com explicação legível em linguagem humana (estilo `PubGrub` do Cargo) e salvando a lista exata `(mod_id, version, content_hash)` no manifesto do save.
4. **Suíte Canário de Mods no CI do Motor (*Ecosystem Canary Suite*)**:
   - Manter no próprio CI do WTN | Voxel 5 a 10 mods de referência oficiais e comunitários cobrindo 100% da superfície da API pública. Qualquer PR no motor que quebre a compilação, o contrato comportamental ou degrade drasticamente a performance de fronteira de um mod canário é bloqueado automaticamente antes do merge!

---

## 8. Infraestrutura de Qualidade Proporcional à Maturidade

**[RECOMENDAÇÃO PROVISÓRIA]** Construir no Mês 1 uma infraestrutura corporativa pesada com 40 microsserviços de telemetria e fazendas próprias de GPUs seria um erro grave de engenharia: drenaria o foco criativo da equipe antes mesmo de o primeiro chunk existir. Inversamente, adiar determinismo, logs estruturados e CI automatizado para "depois que o jogo estiver pronto" torna a dívida técnica impagável.

A estratégia correta é **plantar no Dia 1 apenas as costuras arquiteturais de custo quase zero** (determinismo, abstração de relógio/rede/disco, invariantes e CI básico) e escalar a infraestrutura física conforme a maturidade do projeto.

### 8.1 Roteiro Evolutivo da Infraestrutura de Qualidade em Quatro Fases

| Pilar de Qualidade | **Fase 0: Primeiros Experimentos** (Protótipos & Validação Core) | **Fase 1: Fundação do Motor** (Vertical Slice Single/Local) | **Fase 2: Alpha Persistente & Rede** (Multiplayer & Mundos Reais) | **Fase 3: Beta, Produção & Mods** (Escala Pública & Longo Prazo) |
| :--- | :--- | :--- | :--- | :--- |
| **Integração Contínua (CI) & Gates de Merge** | Pipeline rápido (`< 5 min`): build, testes unitários, PBT curto (256 casos) e lints estritos bloqueando PRs quebrados. | Adiciona **Miri** (crates `unsafe`), **Differential Tests** (meshing/luz) e testes gráficos headless via **Lavapipe + SyncVal**. | Adiciona **DST Multiplayer** (500 seeds rápidas no PR; 50.000 seeds no *Nightly*), corpus histórico de migração de saves e fuzzing noturno (1h). | Merge Queue (*bors* / GitHub Merge Queue), *Canary Mod Suite*, benchmarks automatizados com trava de regressão (> 5% alerta) e *Release Gates* completos. |
| **Análise Estática & Verificação de Dependências** | `clippy` (`deny(warnings)`, proibição de `unwrap` sem justificativa fora de testes, documentação `// SAFETY:` obrigatória) e/ou `clang-tidy` + `-Wall -Wextra -Werror`. | Integração do **`cargo-deny`** (bloqueia licenças GPL acidentais, duplicatas críticas e advisories RustSec) / auditoria `vcpkg/conan`. | Regras customizadas de arquitetura (proibir chamadas diretas a relógio/FS/rede do SO fora da camada de plataforma para preservar o DST!). | **`cargo-vet`** (auditoria de diffs em atualizações de crates de terceiros) e geração automática de SBOM (*Software Bill of Materials*). |
| **Testes Multiplataforma & Matriz de Hardware** | Compilação cruzada/runners padrão Linux x86_64 + Windows x86_64 no CI em nuvem. | Adiciona runner **ARM64** (macOS Apple Silicon ou Linux ARM64) para validar determinismo numérico cruzado (`x86_64 == ARM64`)! | Runner noturno com 1 GPU dedicada real (NVIDIA ou AMD) rodando suíte de validação Vulkan/D3D12 e captura de métricas de VRAM. | **Matriz Física Enxuta de 4 Alvos** (1 NVIDIA, 1 AMD RDNA, 1 Intel iGPU/Arc, 1 Apple Silicon) executada nos *Nightlies* e *Release Candidates*. |
| **Compilações Reproduzíveis** | Lockfiles estritamente versionados (`Cargo.lock`, toolchain pinado `rust-toolchain.toml` / compilador C++ fixo). | Flags de determinismo de build (`--remap-path-prefix`, timestamps determinísticos, `LTO` padronizado). | Container/ambiente Nix ou Docker versionado para builds oficiais de servidor e cliente. | Verificação criptográfica de *Reproducible Builds* (dois builders independentes geram binários com o mesmo hash SHA-256). |
| **Instrumentação, Logs & Reprodução de Bugs** | Logs estruturados em árvore (`tracing` em Rust / `spdlog` em C++) + captura de `seed` em qualquer falha de `assert!`. | Integração nativa do **Tracy Profiler** (zonas de CPU/GPU/memória/locks) + comando **`--heavy-mode`** (verifica invariantes $I_1$–$I_{12}$ a cada $N$ ticks). | **Flight Recorder (*Blackbox Ring Buffer*)**: grava em RAM os últimos 300 ticks de inputs, seeds e eventos de rede em `< 2 MB` circulares. | **Crashpad / Minidump** multiplataforma (estritamente *opt-in*, sem PII!) anexando automaticamente o *Blackbox Ring Buffer* e simbolização automática via `.sym`/`.pdb`. |

---

### 8.2 Reprodução Cirúrgica de Bugs e Critérios Técnicos de Integração/Publicação

#### O "Flight Recorder" (Caixa-Preta em Memória) e o "Heavy Mode"
**[EVIDÊNCIA EXTERNA]** Inspirado diretamente no `/heavy-mode` do *Factorio* (FFF #63), que provou ser a ferramenta mais decisiva da Wube Software para caçar corrupções de estado ocultas e *desyncs*:
- **Heavy Mode no WTN | Voxel**: Uma flag de execução (`--heavy-mode`) que ativa: (1) serialização e desserialização completa em memória de chunks recém-modificados comparando o hash antes e depois ($I_{10}$); (2) auditoria periódica do ponto fixo de iluminação ($I_6$) e bijeção de *Block Entities* ($I_3$); (3) verificação de hash completo de estado cliente–servidor a cada tick. Muito pesado para jogar normalmente, mas **inestimável para rodar em bots de CI e reproduzir bugs elusivos relatados por testadores**.
- **Pacote Autônomo de Reprodução (`CrashBundle`)**: Quando um `assert!` ou crash ocorre em testes internos (ou via Crashpad opt-in de jogadores), o motor gera um pacote compacto contendo: `minidump` + `build_id` + metadados de hardware/driver GPU + `world_seed` + `mod_manifest` + os últimos segundos do `Blackbox Ring Buffer` (comandos e pacotes recebidos).

#### Critérios Técnicos Objetivos de Gate (Sem Burocracia Subjetiva)
- **Para aprovar Merge na `main` (Todo Pull Request — meta `< 10 min`)**:
  1. Zero warnings de compilação e zero violações de análise estática / `cargo-deny`.
  2. 100% de aprovação em testes unitários, PBT padrão, Differential Tests (meshing/iluminação/física) e Miri nos módulos `unsafe` tocados.
  3. Zero erros ou warnings emitidos pelas **Vulkan Validation Layers (incluindo SyncVal e GPU-AV)** nos testes headless em Lavapipe, e `allocated_vram_at_exit == 0`.
  4. Zero quebra no corpus de compatibilidade retroativa de saves históricos.
  5. Toda correção de bug vem obrigatoriamente acompanhada do teste de regressão ou `dst_seed` que falhava antes do patch.
- **Para publicar uma Build (Experimental / Stable Release Gate)**:
  1. Aprovação em `50.000+` sementes do **Deterministic Simulation Testing** (incluindo *power-loss injection* e rede Gilbert-Elliott) sem nenhuma violação de $I_1$–$I_{12}$.
  2. Soak Test de 12h sem crescimento monotônico anômalo de RAM/VRAM (inclinação linear estabilizada após aquecimento de caches $\approx 0\text{ MB/h}$) e sem picos fatais de latência P99.9 de tick.
  3. Aprovação na Matriz Física de GPUs (zero `DEVICE_LOST`, zero falhas no *Visibility Oracle* e ꟻLIP dentro do orçamento perceptual) e 100% da *Canary Mod Suite* verde.

---

## 9. Projetos, Estudos de Caso Interdisciplinares e Auditoria de Licenças

### 9.1 Conhecimentos Transferíveis de Outros Domínios Críticos da Computação

Um jogo voxel persistente de grande escala reúne simultaneamente os problemas clássicos de **um banco de dados espacial**, **um sistema distribuído replicado**, **um compilador/VM de plugins** e **um simulador científico em grade 3D**. As adaptações mais valiosas identificadas na literatura são:

1. **Bancos de Dados (`SQLite`, `FoundationDB`, `TigerBeetle`, `LMDB`)**:
   - *Técnica adaptada*: **Write-Ahead Logging (WAL)**, **Copy-on-Write B+Trees / Ping-Pong Superblocks** (LMDB) para persistência imune a corrupção por queda de energia; **Injeção exaustiva determinística de falhas de I/O e OOM** (SQLite TH3); e **Deterministic Simulation Testing single-thread acelerado** (FoundationDB e simulador VOPR do TigerBeetle) para comprimir meses de caos distribuído em minutos de CPU.
2. **Sistemas de Arquivos (`ZFS`, `Btrfs`, Estudos FAST '08 e ALICE OSDI '14)**:
   - *Técnica adaptada*: **Parent-Pointer Checksums** e **Self-Identifying Block Headers** do ZFS para erradicar silenciosamente *chunk swaps*, *misdirected writes* e *phantom writes* documentados por Bairavasundaram et al. (FAST '08); protocolo estrito de duas barreiras `fsync` validado contra reordenação de blocos inspirado pelo explorador ALICE de Pillai et al. (OSDI '14).
3. **Sistemas Distribuídos (`Lamport Clocks`, `Dynamo/Cassandra Anti-Entropy`)**:
   - *Técnica adaptada*: **Relógios Lógicos / Vetores de Época (`ChunkEpoch` + `HaloEpochs[26]`)** para ordenação parcial causal de caches assíncronos derivados (malhas, luz, colisores) sem locks globais; e **Merkle/Hash Anti-Entropy Beacons** em background para detectar e auto-reparar dessincronizações silenciosas entre servidor e clientes.
4. **Computação Gráfica (`Mesa Lavapipe`, `Khronos GPU-AV/SyncVal`, `NVIDIA FLIP`, `Transvoxel`, `Greedy Meshing`)**:
   - *Técnica adaptada*: Pipeline de validação CI headless sem GPU física via Lavapipe + instrumentação de shaders SPIR-V (GPU-AV); avaliação perceptual cientificamente calibrada com ꟻLIP (Andersson et al., HPG 2020); costura topológica de LOD (Eric Lengyel, 2010) validada pelo *Sentinel Pinhole Test* contra T-junctions do Greedy Meshing (Mikola Lysenko, 2012).
5. **Compiladores (`Csmith` PLDI '11, `C-Reduce`, `Cranelift / Wasmtime`)**:
   - *Técnica adaptada*: **Geração Aleatória Estruturada + Differential Testing** (padrão Csmith de Yang et al., 2011) para encontrar bugs silenciosos em passes de otimização SIMD de meshing e iluminação; *Test-Case Shrinking* automático para isolar contraexemplos mínimos de 3 blocos; e sandboxing poliglota baseado em capacidades e contagem determinística de instruções (`fuel`).
6. **Sistemas Concorrentes (`CDSChecker / Loom`, `PCT / Shuttle`, `Linux lockdep`)**:
   - *Técnica adaptada*: Verificação exaustiva do modelo de memória fraco C11 em primitivas atômicas críticas (`Loom`), escalonamento probabilístico controlado em pipelines assíncronos (`Shuttle`), e grafo dinâmico de hierarquia de locks por thread (`lockdep`) para detectar inversões de lock antes que causem deadlock real.
7. **Simulações Científicas e CFD (`MPI Ghost Cells / Halo Exchange`, `IEEE 754 Reproducibility`)**:
   - *Técnica adaptada*: Em Dinâmica dos Fluidos Computacional (CFD) e métodos de diferenças finitas em supercomputadores, domínios 3D são decompostos em subgrades cercadas por **Células Fantasmas (*Ghost Cells / Halo Aprons*)** trocadas em fases discretas sincronizadas por época — exatamente a abstração matemática limpa que elimina *data races* e leituras rasgadas nas fronteiras de chunks $3 \times 3 \times 3$! Soma-se o controle estrito de contração FMA (`-ffp-contract=off`) e testes de leis de conservação ($I_{11}$).
8. **Software de Alta Confiabilidade e Jogos Exemplares (`Factorio`, `NASA JPL Power of Ten`, `Veloren`, `Luanti`)**:
   - *Técnica adaptada*: Alta densidade de asserções de invariantes em runtime e limites estáticos explícitos em todas as filas e loops (*Power of Ten*, Gerard Holzmann, NASA JPL, 2006); modo de verificação pesada de determinismo e serialização (`/heavy-mode` do Factorio); e lições arquiteturais de streaming multithread em Rust (*Veloren*) e backends transacionais de mundo (*Luanti* / *Vintage Story*).

---

### 9.2 Auditoria Verificada de Licenças de Projetos, Bibliotecas e Ferramentas

> [!CAUTION]
> **Alerta Jurídico e Arquitetural de Licenciamento:** Projetos voxel open-source proeminentes como **Veloren (GPLv3)** e **Luanti / Minetest (LGPLv2.1+)** possuem licenças *copyleft*. Se o WTN | Voxel for um produto comercial proprietário (ou possuir núcleo proprietário), **nenhum trecho de código-fonte de projetos GPLv3 pode ser copiado ou vinculado ao projeto**, sob pena de contaminação legal (*copyleft viral*). Seu estudo deve restringir-se estritamente a conceitos públicos e literatura arquitetural (*clean-room engineering*). Da mesma forma, atenção especial à diferença entre a biblioteca `libxxhash` (**BSD-2-Clause**, livre para uso comercial) e seu utilitário CLI `xxhsum` (**GPLv2+**)!

| Ferramenta / Biblioteca / Projeto | Categoria de Uso | Licença Verificada | Adequação a Projeto Comercial Proprietário |
| :--- | :--- | :--- | :--- |
| **Rust Toolchain (`rustc`, `std`, `Miri`, `Clippy`)** | Linguagem, linter e verificador de UB | **MIT OR Apache-2.0** | **Totalmente Compatível** (Permissiva). |
| **LLVM / Clang (`ASan`, `TSan`, `UBSan`, `MSan`)** | Compilador C++ e Sanitizers runtime | **Apache-2.0 WITH LLVM-exception** | **Totalmente Compatível** (Exceção explícita isenta binários compilados de obrigações extras). |
| **`proptest` / `cargo-deny` / `cargo-vet` / `cxx`** | PBT, auditoria supply-chain e ponte FFI C++ | **MIT OR Apache-2.0** | **Totalmente Compatível** (Permissiva). |
| **`tokio-rs/loom` & `tokio-rs/turmoil`** | Verificação C11 atomics e simulação de rede | **MIT License** | **Totalmente Compatível** (Permissiva). |
| **`awslabs/shuttle`** | Teste concorrente randomizado (PCT) | **Apache-2.0** | **Totalmente Compatível** (Permissiva). |
| **`Kani Rust Verifier`** | Bounded Model Checking formal | **MIT AND Apache-2.0** | **Totalmente Compatível** (Ferramenta de dev/CI). |
| **`Wasmtime` (Bytecode Alliance)** | Runtime WebAssembly e sandbox de mods | **Apache-2.0 WITH LLVM-exception** | **Totalmente Compatível** para embutir no cliente e servidor comercial. |
| **`Luau` (Roblox)** | Linguagem e VM de scripting em sandbox | **MIT License** | **Totalmente Compatível** para embutir no motor. |
| **`Jolt Physics`** | Motor de física 3D (`CROSS_PLATFORM_DETERMINISTIC`) | **MIT License** | **Totalmente Compatível** (Usado comercialmente em AAA como *Horizon Forbidden West*). |
| **`Rapier` (`dim3` + `enhanced-determinism`)** | Motor de física 3D nativo em Rust | **Apache-2.0** | **Totalmente Compatível** (Permissiva). |
| **`SQLite` (Core Library)** | Motor transacional ACID / WAL embarcado | **Public Domain (Domínio Público)** | **Totalmente Compatível** (Zero restrições). |
| **`BLAKE3` (Official Rust/C impl)** | Hash criptográfico ultrarrápido SIMD | **CC0-1.0 OR Apache-2.0** | **Totalmente Compatível** (Domínio Público / Permissiva). |
| **`xxHash` (`libxxhash` / `xxhash-rust`)** | Checksum não-criptográfico SIMD em RAM/disco | **BSD-2-Clause** (lib C) / **BSL-1.0** (`xxhash-rust`) | **Compatível** (*Nota: usar apenas a biblioteca BSD/BSL; não embutir o binário CLI `xxhsum` que é GPLv2+*). |
| **`Vulkan-ValidationLayers` & `SPIRV-Tools`** | Validação gráfica Khronos (SyncVal, GPU-AV) | **Apache-2.0** | **Totalmente Compatível** (Permissiva). |
| **`Mesa 3D / Lavapipe`** | Rasterizador Vulkan 1.3 em software para CI | **MIT License** (núcleo Mesa/Lavapipe) | **Totalmente Compatível** para execução em pipelines de CI/testes. |
| **`RenderDoc` & `GFXReconstruct`** | Captura programática de frames `.rdc` e replay | **MIT License** | **Totalmente Compatível** (`renderdoc_app.h` sob MIT). |
| **`VulkanMemoryAllocator` (VMA) / `gpu-allocator`** | Subalocação auditável de VRAM | **MIT License** | **Totalmente Compatível** (Permissiva). |
| **`NVIDIA FLIP` (ꟻLIP)** | Métrica perceptual de comparação de imagens | **BSD-3-Clause** | **Totalmente Compatível** para ferramentas de QA e CI. |
| **`Tracy Profiler`** | Profiler nanosegundo de CPU/GPU/Locks | **BSD-3-Clause** | **Totalmente Compatível** (Permissiva). |
| **`Crashpad` (Google)** | Coleta multiplataforma segura de `minidumps` | **Apache-2.0** | **Totalmente Compatível** (Permissiva). |
| **`rr` (`rr-debugger`)** | Gravação e depuração reversa determinística Linux | **MIT License** (maioria) / BSD | **Totalmente Compatível** (Ferramenta externa de depuração/CI). |
| **`Transvoxel` (Algoritmo vs. Tabelas `Transvoxel.h`)** | Costura de malhas LOD volumétricas | Algoritmo **livre de patentes**; tabelas C++ de E. Lengyel sob **MIT / Licença autoral com atribuição** | **Compatível com Cuidado**: Se usar as tabelas prontas de Lengyel (ou derivadas), exige crédito explícito no código-fonte e proíbe reivindicar autoria exclusiva. |
| **`Luanti` (ex-Minetest)** | Estudo de referência arquitetural voxel C++ | **LGPL-2.1-or-later** | **Apenas Referência Conceitual** (Não copiar código para binário estático proprietário). |
| **`Veloren`** | Estudo de referência arquitetural voxel Rust | **GPL-3.0-or-later** | **PROIBIDO Copiar Código** em projeto proprietário (Copyleft estrito; usar apenas como referência conceitual externa). |

---

## 10. Experimentos Técnicos Propostos

Em estrita observância à diretriz de **não iniciar nenhuma implementação oficial do projeto** e **não inventar resultados experimentais**, apresentam-se a seguir **6 protocolos experimentais rigorosos e autônomos** desenhados para validar empiricamente as estratégias de maior impacto propostas neste relatório — com ênfase deliberada nos cenários críticos em que **uma otimização agressiva de desempenho introduz defeitos sutis de correção**.

---

### Experimento E1 — Validação Diferencial, Metamórfica e Sub-Pixel de *SIMD Binary Greedy Meshing* e *Ambient Occlusion*

1. **Problema investigado**: Algoritmos de *Binary Greedy Meshing* (que operam sobre colunas de 64 bits `u64` com shifts bitwise e intrínsecos SIMD) reduzem o tempo de meshing em 10x–30x e a contagem de triângulos em até 80%, mas frequentemente introduzem bugs invisíveis a testes superficiais: *off-by-one* nos bits de halo ($0$ e $63$), fusão indevida de quads com valores distintos de Ambient Occlusion (AO), assimetria na escolha da diagonal de triangulação de quads sob rotação, e fendas sub-pixel (*T-junction cracks*) na rasterização GPU.
2. **Hipótese**: **[HIPÓTESE]** Uma suíte combinando (a) um Oráculo Ingênuo de faces unitárias $1 \times 1$, (b) verificação metamórfica sob as 24 rotações próprias do grupo octaédrico do cubo ($SO(3)_{\mathbb{Z}}$) e (c) o *Sentinel Clear-Color Pinhole Test* em Lavapipe detecta 100% das discrepâncias geométricas, de iluminação de vértice e de fendas de rasterização antes da integração no motor.
3. **Metodologia**:
   - Implementar em protótipo isolado o Oráculo $\mathcal{O}_{mesh}$ (~60 linhas sem otimizações) e o candidato otimizado $\mathcal{S}_{simd\_greedy}$ (com duas variantes: *Unconstrained Greedy* que permite T-junctions vs. *T-Junction-Safe / Delaunay-Split ou Micro-Vertex Snap*).
   - Gerar `10.000` configurações $3 \times 3 \times 3$ de micro-chunks via `proptest` (incluindo tabuleiros de xadrez 3D, diagonais finas, escadas em fronteiras de 8 chunks e ruído esparso).
   - Comparar a decomposição celular orientada de $\mathcal{S}$ contra $\mathcal{O}$, aplicar as 24 matrizes de rotação inteira $90^\circ$ verificando equivariância de área e de AO, e rasterizar cavidades fechadas em Lavapipe com fundo `#FF00FF` sob 200 poses sub-pixel irracionais por amostra.
4. **Condições de execução**: Ambiente headless Linux/Windows em CPU x86_64 (`AVX2`) e ARM64 (`NEON`), mais Mesa Lavapipe `1080p` e `1023x577` com `VK_LAYER_KHRONOS_validation` ativo.
5. **Propriedades ou invariantes verificadas**: Invariantes $I_4$ (Reciprocidade Geométrica de Fronteira), $I_5$ (Fechamento Topológico e Zero Fendas Vazadas) e Equivariância Rotacional de AO ($R_2$).
6. **Falhas que o experimento deveria detectar**: Vazamento de pixels magenta em T-junctions durante varredura sub-pixel de câmera; faces faltantes ou duplicadas nas bordas de bit `0`/`31`; inversão de winding order em eixos negativos; anisotropia visual de sombreamento AO entre paredes Norte/Sul e Leste/Oeste.
7. **Critérios de sucesso**: Zero divergências no comparador celular diferencial em `10.000` chunks gerados; zero violações de simetria nas 24 rotações; `magenta_pixel_count == 0` em 100% dos frames rasterizados; mutantes sintéticos injetados deliberadamente (ex.: trocar `>` por `>=` na regra de flip da diagonal de AO ou errar 1 bit de shift no halo) devem ser 100% capturados em `< 5 segundos`.
8. **Limitações**: Valida exatidão geométrica, topológica e de AO por vértice em blocos discretos; não avalia estética subjetiva de materiais PBR nem transições contínuas de terreno suave (que exigiriam extensão do teste para células *Transvoxel*).
9. **Reprodutibilidade**: Determinismo total garantido por semente explícita do `proptest` (`PROPTEST_RNG_SEED`) e rasterização determinística em software via Lavapipe com versão do Mesa fixada em container.

---

### Experimento E2 — Verificação Concorrente de Streaming, Cancelamento e Invalidação de Caches Derivados (*Shuttle + Loom + Miri*)

1. **Problema investigado**: Para evitar travamentos no thread principal, motores voxel movem carregamento de disco, geração procedural, propagação de iluminação e meshing para um grafo assíncrono *lock-free* ou fracamente acoplado de workers. Essa otimização introduz *race conditions* severas: malhas/colisores de épocas antigas sobrescrevendo épocas novas (*ABA / Out-of-Order Worker Completion*), o *Bug da Ressurreição* (recarregar versão antiga do disco enquanto a versão suja ainda está na fila de escrita) e UB em arenas customizadas de memória.
2. **Hipótese**: **[HIPÓTESE]** O protocolo de carimbo monotônico `SourceStamp { center_epoch, halo_epochs[26] }` aliado à tabela `InFlightSaveCache` preserva os invariantes $I_7, I_8, I_{10}$ sob qualquer escalonamento adversarial de threads, enquanto versões sem guarda atômica de época ou sem cache de trânsito falharão rapidamente sob `Shuttle`.
3. **Metodologia**:
   - Modelar um núcleo mínimo do `ChunkLifecycleAndCachePipeline` (4x4x4 chunks, pool de workers de geração, iluminação, meshing e I/O assíncrono simulado com latências variáveis) instrumentado com primitivas do **`Shuttle`** (e a fila/arena `unsafe` interna isolada sob **`Loom`** e **`Miri`**).
   - Executar cargas concorrentes intensas onde threads simulando jogadores editam fronteiras repetidamente enquanto forçam ciclos rápidos de `Load -> Edit -> Evict -> ImmediateReload`.
4. **Condições de execução**: `100.000` escalonamentos randomizados PCT no `Shuttle` (`max_steps` e `preemption_bound` variados de 2 a 6), verificação exaustiva `Loom` em 3 threads para primitivas atômicas `Acquire/Release`, e execução no `Miri` com `-Zmiri-preemption-rate=0.05 -Zmiri-check-number-validity`.
5. **Propriedades ou invariantes verificadas**: $I_7$ (Equivalência Sólido–Colisão após convergência), $I_8$ (Monotonicidade estrita de épocas instaladas $e^{(k+1)} \ge e^{(k)}$ e convergência final $e_{derived} == e_{voxel}$), $I_{10}$ (Ausência de regressão de estado em ciclos rápidos de descarga/recarga) e ausência total de UB/leaks/deadlocks.
6. **Falhas que o experimento deveria detectar**: Sobrescrita de malha nova por worker lento atrasado; perda de edição recente durante *Evict-Reload Race*; *lost wakeups* (chunk marcado como `dirty` exatamente no instante em que o worker estava encerrando, ficando eternamente sem atualizar a malha!); deadlocks por aquisição cruzada de shards; violações de *Tree Borrows* ou ordenação de memória fraca ARM64 (`Relaxed` onde deveria ser `AcqRel`).
7. **Critérios de sucesso**: Zero falhas nas `100.000` execuções `Shuttle`, zero erros no `Loom` e `Miri`, convergência de 100% dos caches derivados ao final de cada rodada dentro do número finito esperado de passos, e captura imediata (em `< 1.000` seeds) quando a guarda `if stamp < current` é comentada como controle negativo.
8. **Limitações**: O `Shuttle` explora intercalações no nível das primitivas instrumentadas (`shuttle::sync::*`); instruções não-atômicas fora dessas primitivas dependem complementarmente do `Miri` e de rodadas com `TSan` em hardware real multi-core (especialmente ARM64).
9. **Reprodutibilidade**: O `Shuttle` emite um token hexadecimal `schedule_seed` determinístico em qualquer falha, permitindo replay exato single-thread passo a passo no debugger local.

---

### Experimento E3 — Simulação de Queda de Energia, Reordenação de Bloco e Corrupção Silenciosa no Motor de Persistência (Modelo ALICE/BOB)

1. **Problema investigado**: Otimizar o salvamento de mundo agrupando múltiplos chunks em arquivos de região com buffers assíncronos em background elimina *frame drops*, mas pode destruir mundos inteiros sob queda de energia, falta de espaço em disco (`ENOSPC`) ou falhas silenciosas de SSD (*phantom writes* e *misdirected writes*), além de causar duplicação ou perda de itens entre o arquivo do jogador e o arquivo da região.
2. **Hipótese**: **[HIPÓTESE]** A arquitetura transacional com *Superblock Ping-Pong / WAL*, *Parent-Pointer Checksums* e *World Commit Manifest* (ou SQLite WAL com checksum por página) garante atomicidade multi-região/jogador ($I_{11}$) e zero perda de commits anteriores confirmados sob 100% das permutações válidas de reordenação de blocos não-sincronizados antes de uma queda de energia, ao passo que um formato estilo Anvil *in-place* sofrerá corrupção estrutural reproduzível.
3. **Metodologia**:
   - Construir um **`SimulatedBlockDevice` (inspirado no ALICE/BOB da OSDI '14)** em memória que intercepta todas as chamadas `write(offset, buf)`, `fsync(fd)` e `rename()`. Entre duas chamadas `fsync()`, o dispositivo mantém todas as escritas em um buffer de setores pendentes e gera **subconjuntos arbitrários, reordenações de setores de 512B/4KB e *torn writes* (setores gravados pela metade)** para simular o estado físico do SSD após corte instantâneo da fonte de alimentação!
   - Adicionalmente, injetar falhas determinísticas: `ENOSPC` no meio do commit $K$, *bit-flip* de 1 bit em payload de chunk, *misdirected write* (gravar chunk $A$ no offset de $B$) e *phantom write* (ignorar silenciosamente a gravação de um setor sem retornar erro de I/O).
   - Executar uma sequência de 50 transações onde um bot retira itens de seu inventário e os deposita em baús espalhados por 4 arquivos de região distintos, ramificando 200 "universos pós-apagão" a cada transação e executando a rotina de recuperação do motor em cada um.
4. **Condições de execução**: Execução in-memory determinística de alta velocidade (`10.000` cenários de corte de energia + `2.000` cenários de corrupção silenciosa e `ENOSPC`), complementada por validação real de semântica de SO em Linux (`ext4`, `btrfs`) e Windows (`NTFS`).
5. **Propriedades ou invariantes verificadas**: $I_{10}$ (Integridade completa do estado recuperado correspondente exatamente a algum `SaveEpoch <= K` válido), $I_{11}$ (Conservação estrita da soma de itens `player_inv + chest_inv == CONSTANTE` em **todos** os universos pós-crash — zero *item duping*, zero perda!), e $I_{12}$ (100% dos *phantom/misdirected writes* e *bit flips* detectados pelo verificador de Parent-Pointer Checksum e isolados em quarentena sem panic).
6. **Falhas que o experimento deveria detectar**: *Chunk swapping* e *sector overlap*; truncamento para 0 bytes por `rename` sem `fsync` prévio; duplicação/desaparecimento de itens entre `player.dat` e `region.dat`; corrupção silenciosa aceita por checksums guardados apenas localmente sem ponteiro pai; destruição do save anterior quando o disco enche (`ENOSPC`) durante o novo autosave.
7. **Critérios de sucesso**: Em 100% dos `10.000` cortes de energia simulados, o mundo abre limpo na época `K` ou na época `K-1` integral, preservando $\Delta \text{Itens} = 0$; em 100% das corrupções físicas injetadas após o commit, o motor identifica precisamente a coordenada afetada, recusa dados inválidos sem UB/panic e restaura do slot anterior ou quarentena cirúrgica.
8. **Limitações**: Um dispositivo simulado em RAM modela perfeitamente o contrato POSIX/Win32 de reordenação de cache, mas não substitui testes pontuais contra firmwares defeituosos de SSDs físicos que mentem sobre o comando `FLUSH CACHE` ATA/NVMe (onde apenas backups geracionais e ZFS/checksums de ponteiro pai mitigam o dano).
9. **Reprodutibilidade**: 100% determinística via tupla `(workload_seed, crash_op_index, subset_bitmask)`.

---

### Experimento E4 — Validação Diferencial de *GPU-Driven Hi-Z Occlusion Culling* e Subalocação Assíncrona de VRAM

1. **Problema investigado**: Migrar para *GPU-Driven Indirect Rendering* com pirâmide de profundidade *Hierarchical-Z (Hi-Z)* calculada em Compute Shader e subalocação dinâmica em *Mega-Buffers* multiplica a taxa de quadros em grandes distâncias de visão, mas frequentemente introduz *false-occlusion popping* (especialmente em resoluções de janela não-potência-de-2, rotações rápidas de câmera ou chunks cruzando o *near plane*), *hazards* de sincronização entre Compute e `DrawIndirect`, e *GPU Use-After-Free* durante streaming intenso.
2. **Hipótese**: **[HIPÓTESE]** O *Visibility Buffer Oracle* (comparando na própria GPU o pipeline completo contra uma passagem conservadora sem occlusion culling) aliado a `SyncVal` + `GPU-AV` + preenchimento de memória liberada com `0xDEADBEEF` (`gpu_debug_poison`) expõe automaticamente qualquer pixel descartado erroneamente e qualquer leitura prematura/pós-liberação de buffer em voo.
3. **Metodologia**:
   - Renderizar um mundo de teste com relevo acidentado, cavernas profundas, pilares finos de 1 bloco e pontes distantes sob uma trajetória de câmera automatizada torturante (rotações bruscas de $120^\circ/\text{frame}$, passagem rasante por quinas a `0.01m` do *near plane*, e redimensionamento dinâmico do framebuffer por resoluções ímpares como `1367x749`, `1023x577`, `1920x1080`), enquanto 50 chunks por frame são alocados, realocados e desalocados no *Mega-Buffer* com 3 frames em voo (`MAX_FRAMES_IN_FLIGHT = 3`).
   - A cada $M$ frames, congelar a cena e rodar o *Compute Diff* entre o *Visibility Buffer* do pipeline otimizado e o Oráculo Conservador.
4. **Condições de execução**: Execução headless automatizada em Lavapipe (CI) e em ao menos duas arquiteturas físicas distintas (ex.: GPU discreta desktop + GPU integrada), com `VK_LAYER_KHRONOS_validation`, `SyncVal` e `GPU-AV` habilitados e `renderdoc_app.h` conectado para captura automática em caso de `diff_pixels > 0`.
5. **Propriedades ou invariantes verificadas**: Zero falsos negativos de visibilidade ($\forall (x,y), \mathcal{S}_{vis}(x,y) = \mathcal{O}_{vis}(x,y)$); zero hazards `READ_AFTER_WRITE` / `WRITE_AFTER_READ` no SyncVal; zero leituras de `0xDEADBEEF` ou *out-of-bounds* no GPU-AV; `allocated_vram == 0` após teardown.
6. **Falhas que o experimento deveria detectar**: Erro clássico de truncamento $2 \times 2$ em mipmaps Hi-Z de dimensões ímpares; falta de `VK_ACCESS_INDIRECT_COMMAND_READ_BIT` ou `VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT` na barreira pós-compute; reciclagem prematura de offset do *Mega-Buffer* no frame $t$ enquanto o frame $t-2$ ainda está executando na GPU; fragmentação severa do subalocador após 50.000 ciclos de streaming.
7. **Critérios de sucesso**: `0` pixels divergentes contra o Oráculo de Visibilidade em toda a trajetória em todas as resoluções testadas; `0` mensagens de erro do SyncVal/GPU-AV; geração bem-sucedida de `.rdc` automático quando um erro deliberado de mipmap Hi-Z é injetado como controle negativo.
8. **Limitações**: A execução com `GPU-AV` e `SyncVal` reduz drasticamente o FPS (5x–20x mais lento), portanto mede **correção funcional e de sincronização**, não devendo ser usada simultaneamente para coletar métricas finais de desempenho em milissegundos.
9. **Reprodutibilidade**: Trajetória de câmera e sequência de mutações/streaming dirigidas por `seed` fixa de simulação (passo de tempo fixo `dt`, independente do FPS real!).

---

### Experimento E5 — Simulação Determinística de Rede Adversa (DST) para Edições Concorrentes, Predição e Reconciliação

1. **Problema investigado**: Implementar predição otimista de edição de blocos e movimento no cliente com streaming delta assíncrono sobre UDP/QUIC esconde a latência da rede, mas cria um labirinto de bugs sob perda em rajadas, reordenação de pacotes e conflitos entre dois jogadores editando a mesma fronteira de chunk: blocos fantasmas permanentes, luz dessincronizada após rollback, jogador preso dentro de bloco rejeitado e crashes de servidor diante de pacotes truncados/maliciosos.
2. **Hipótese**: **[HIPÓTESE]** Executar servidor e múltiplos clientes dentro de um harness single-thread de **Deterministic Simulation Testing (DST)** com rede Markoviana de Gilbert-Elliott e verificador contínuo *Anti-Desync Merkle Beacon* permite encontrar, reproduzir deterministicamente e eliminar falhas de reconciliação que levariam semanas para ocorrer e seriam irreproduzíveis em playtests manuais.
3. **Metodologia**:
   - Instanciar em um único processo determinístico (usando `Turmoil` ou roteador virtual próprio) 1 servidor autoritativo e 4 clientes com perfis heterogêneos de rede (Cliente 1: fibra `15 ms`; Cliente 2: `180 ms` + jitter Pareto; Cliente 3: perda em rajadas Gilbert-Elliott `50%` em janelas de `400 ms` + reordenação e duplicação `3%`; Cliente 4: desconexão/reconexão forçada a cada `15 s` + envio ocasional de pacotes fuzzados/corrompidos).
   - Os bots disputam intensamente a construção, destruição de fontes de luz, transferência em baús compartilhados e movimentação física sobre uma arena $2 \times 2 \times 2$ chunks exatamente sobre a fronteira $(16, 64, 16)$.
   - Ao final de cada surto de caos, a rede virtual estabiliza por `2 segundos virtuais` (quiescência) e o harness compara os hashes completos de voxels, iluminação, malha lógica, inventários e posições físicas entre todos os clientes e o servidor.
4. **Condições de execução**: Execução de `10.000` sementes distintas aceleradas em tempo virtual (sem `sleep` real, rodando a dezenas de milhares de ticks simulados por minuto nos núcleos da máquina de CI).
5. **Propriedades ou invariantes verificadas**: Convergência eventual exata de 100% dos chunks, luzes e colisores dos clientes ao estado autoritativo do servidor após janela de quiescência; invariante $I_{11}$ (zero duplicação ou sumiço de itens sob conflito concorrente de abertura/retirada de baú + desconexão); sobrevivência inabalável do servidor diante dos pacotes malformados do Cliente 4.
6. **Falhas que o experimento deveria detectar**: *Silent desync* por rollback de bloco que esqueceu de invalidar o halo do chunk vizinho ou a fila BFS de iluminação; *race condition* de duplicação de item em inventário compartilhado; jogador preso dentro de bloco após rejeição tardia; deadlock ou estouro de memória em reconexão parcial; panic no servidor por pacote UDP truncado ou contendo `NaN`.
7. **Critérios de sucesso**: `10.000 / 10.000` sementes convergindo com zero divergências no *Merkle Beacon*, zero violações de conservação de itens, zero panics no servidor, e tempo de reprodução local de qualquer semente falha injetada `< 5 segundos` com log idêntico byte-a-byte entre execuções repetidas.
8. **Limitações**: O transporte virtual valida toda a máquina de estados do protocolo, serialização, predição e reconciliação, mas abstrai peculiaridades da pilha real do kernel do SO (fragmentação de MTU IP real, firewalls domésticos e *socket buffer exhaustion*), que devem ser cobertas por um teste complementar menor de integração sobre loopback real com injeção de falhas no socket.
9. **Reprodutibilidade**: Absoluta por construção (`--dst-seed <u64>`), desde que o código sob teste respeite a proibição estática de acessar relógio real do SO, `HashMap` com `RandomState` não semeado (usar `FxHash`/`AHash` com seed fixa no modo DST!) ou threads externas não gerenciadas pelo executor determinístico.

---

### Experimento E6 — Contenção Transacional de Falhas, Determinismo de Orçamento (`Fuel`) e Overhead de Fronteira em Sandbox de Mods

1. **Problema investigado**: Sistemas de modding sofrem historicamente de dois extremos igualmente ruins: ou são lentos demais para interagir com voxels em alta frequência por excesso de serialização na fronteira, ou expõem acesso direto que permite a um único mod mal escrito travar o tick do servidor em loop infinito, vazar gigabytes de RAM, quebrar o determinismo da geração procedural ou deixar o mundo corrompido pela metade ao sofrer erro no meio de um evento.
2. **Hipótese**: **[HIPÓTESE]** Uma fronteira baseada em *Transactional Staging Buffers* + sandbox (`Wasmtime` com `StoreLimits` + `Fuel` determinístico, comparado lado a lado com `Luau` com cota de heap e `interrupt`) é capaz de conter 100% de falhas hostis/acidentais de mods com rollback atômico das mutações parciais do tick, mantendo custo de fronteira viável (`< 1.5 ms` do orçamento de um tick de `16.6 ms` para uma carga representativa de milhares de eventos/blocos de mods).
3. **Metodologia**:
   - Prototipar uma micro-API de Host idêntica (`on_tick`, `on_block_interact`, `generate_chunk_decorator`) exposta tanto para um módulo WebAssembly (`Wasmtime` WIT) quanto para um script `Luau`.
   - Submeter ambos os runtimes a duas baterias:
     1. *Bateria de Desempenho Realista*: Mod "benigno pesado" simulando 5.000 blocos de máquinas/tubulações por tick e um decorador procedural de árvores customizadas em lote (*batch buffer*).
     2. *Bateria Adversarial / Chaos Mod Suite*: 6 mods patológicos: (M1) `while true {}` infinito após modificar metade de uma estrutura multibloco; (M2) bomba de alocação tentando alocar `4 GB` de RAM; (M3) bomba de recursão infinita (*stack overflow*); (M4) envio de handles falsificados/expirados (`u64::MAX`), coordenadas fora do mundo e floats `NaN` para a Host API; (M5) divisão por zero / `unreachable!` trap após transferir metade de um item; (M6) tentativa de ler relógio/arquivos do host ou introduzir não-determinismo na geração de chunk.
4. **Condições de execução**: Execução em x86_64 e ARM64 medindo latência P50/P99 (via `Tracy` / `Criterion`), consumo de memória RSS e determinismo bit-a-bit do chunk decorado entre as duas arquiteturas de CPU.
5. **Propriedades ou invariantes verificadas**: Rollback transacional completo das mutações parciais de M1–M5 ($I_9, I_{11}$ intactos após a trap do mod!); interrupção determinística de M1 exatamente no limite de instruções/combustível sem exceder o teto de tempo de tick; contenção rígida de RAM de M2 em `<= 64 MB` sem afetar o processo Host; determinismo cruzado `x86_64 == ARM64` na saída de geração de chunk ($I_1$, atenção especial a `NaN canonicalization` no Wasm!).
6. **Falhas que o experimento deveria detectar**: Mutação parcial persistida no mundo após crash de mod; estouro da pilha nativa C/Rust do Host provocado por recursão no Guest; vazamento de memória do Guest não recolhido ao descarregar/recarregar o mod; overhead proibitivo de chamadas individuais finas (*chatty FFI*) versus chamadas em lote (*batched commands*); não-determinismo de bits de payload de `NaN` em WebAssembly entre x86 e ARM se a canonicalização de `NaN` não for tratada em geração procedural.
7. **Critérios de sucesso**: Sobrevivência de 100% do processo Host contra M1–M6 com zero corrupção de estado do mundo, atribuição exata do erro ao ID do mod culpado, desativação limpa via *Circuit Breaker*, e medição objetiva de throughput comparando chamadas unitárias vs. chamadas em lote (*batching*) em Wasmtime e Luau para subsidiar a decisão final de arquitetura da equipe.
8. **Limitações**: Mede a mecânica de segurança, isolamento, determinismo e custo de travessia Host $\leftrightarrow$ Guest; não avalia a ergonomia humana de documentação e ferramentas de IDE para a comunidade de modders.
9. **Reprodutibilidade**: Benchmarks e testes adversariais encapsulados em suíte automatizada reproduzível com versões pinadas do `wasmtime` e `luau` e sementes fixas.

---

## 11. Síntese Estratégica Inicial de QA e Questões em Aberto para a equipe

### 11.1 Estratégia Inicial Recomendada ("Os Sete Mandamentos Fundacionais do Dia 1")

Para que a qualidade e a demonstrabilidade da correção não se tornem um projeto paralelo atrasado, mas sim a espinha dorsal que acelera o desenvolvimento do **WTN | Voxel**, recomenda-se instituir desde o primeiro commit oficial apenas sete decisões estruturais de altíssima alavancagem:

1. **Isolar as Quatro Fronteiras do Caos (`Clock`, `Entropy`, `Network`, `Storage`)**: Proibir por regra estática de lint que a lógica de domínio e simulação chame APIs globais não-determinísticas do sistema operacional (incluindo `HashMap` com seed aleatória por execução nos caminhos de simulação!), garantindo que todo o jogo possa rodar sob **Deterministic Simulation Testing** desde o embrião.
2. **Estado Canônico Versionado por Época (`ChunkEpoch`) + Snapshots Imutáveis de Halo**: Tratar malhas, iluminação, colisores e pacotes como projeções derivadas assíncronas estritamente subordinadas a épocas monotônicas, erradicando por construção sobrescritas fora de ordem e fendas de fronteira concorrentes.
3. **Pares "Oráculo Simples + Implementação Otimizada"**: Nenhuma otimização complexa (SIMD Greedy Meshing, BFS incremental de luz, GPU Hi-Z Occlusion Culling, Broadphase física) entra na `main` sem manter ao lado seu Oráculo Ingênuo de ~50–100 linhas verificado por **Differential Testing** e **Property-Based Testing**.
4. **Persistência Transacional sem Sobrescrita *In-Place***: Adotar desde a primeira versão de save um protocolo transacional com *Parent-Pointer Checksums*, cabeçalhos autoidentificados e barreira atômica global entre jogadores e regiões (via SQLite WAL auditado ou formato Log-Structured/Ping-Pong CoW validado pelo simulador de queda de energia E3).
5. **Validação Gráfica Headless Contínua**: Rodar Lavapipe + `VK_LAYER_KHRONOS_validation` (`SyncVal` + `GPU-AV`) + *Sentinel Pinhole Test* automaticamente no CI a cada PR, exigindo zero avisos e zero bytes de VRAM vazados no encerramento.
6. **Fronteira Transacional e Zero-Trust para Extensões**: Desenhar todas as mutações externas ao mundo (rede de clientes e futura API de mods) passando por *Command Buffers* validados e limitados por cota, nunca por mutação direta de ponteiros internos.
7. **Cultura do `/heavy-mode` e Corpus Imortal de Regressão**: Converter cada falha descoberta em uma semente reproduzível ou micro-mundo permanente na suíte automatizada.

---

### 11.2 Questões Arquiteturais em Aberto (Dependências Cruzadas com as Demais Investigações)

Preservando a independência deste parecer, registram-se abaixo as decisões que pertencem à interseção com as frentes de **Arquitetura, Tecnologias, Desempenho e Experiência do Jogador**, e que precisarão ser deliberadas por Arthur e pela equipe antes da implementação oficial:

1. **Composição de Linguagens (`Rust Puro` vs. `Híbrido Rust + C++` vs. `C++20/23 Puro`)**:
   - *Impacto na Confiabilidade*: Rust puro reduz drasticamente a superfície de *data races* e *use-after-free* no código de domínio e habilita nativamente `Miri`, `Loom`, `Shuttle` e `Turmoil`. Se a investigação de Tecnologias/Física recomendar bibliotecas C++ críticas (como `Jolt Physics` ou `VulkanMemoryAllocator`), a estratégia de QA exigirá impor a fronteira estrita via `cxx`, handles geracionais opacos e builds noturnas unificadas Clang + `rustc -Zsanitizer=address/thread -Zbuild-std`.
2. **Representação Geométrica do Mundo Voxel (Blocos Cúbicos Discretos vs. Micro-Voxels/SVO vs. Terreno Suave Isosuperfície / Dual Contouring)**:
   - *Impacto na Confiabilidade*: Define a formulação exata do invariante geométrico $I_5$, o algoritmo de costura de LOD (skirts/agregação discreta vs. *Transvoxel*) e o design do Oráculo Diferencial do Experimento E1.
3. **Requisitos de Determinismo de Gameplay entre Plataformas (Simulação Física e Mundo 100% Determinísticos vs. Apenas Geração Procedural Determinística)**:
   - *Impacto na Confiabilidade*: Determinismo bit-a-bit entre `x86_64` e `ARM64` na geração procedural ($I_1$) é altamente recomendável em qualquer cenário; estendê-lo para toda a simulação física em runtime (ex.: `Jolt` com `CROSS_PLATFORM_DETERMINISTIC` a ~8% de custo de CPU) simplifica enormemente replays compactos (*Flight Recorder*), predição multiplayer sem *jitter* e o DST (E5), mas precisa ser sopesado pela frente de Desempenho.
4. **Escala Alvo de Servidores Multiplayer (Co-op 4–16 Jogadores vs. Servidores Dedicados Persistentes de 100+ Jogadores)**:
   - *Impacto na Confiabilidade*: Determina o ponto de equilíbrio entre **SQLite em modo WAL** (simplicidade transacional máxima para singleplayer/co-op e servidores médios) versus um **Motor Regional CoW/WAL Customizado com `io_uring`** (Experimento E3) e o rigor das defesas anti-DoS/anti-cheat de autoridade na Seção 6.
5. **Escopo e Público do Ecossistema de Modding (Pacotes Declarativos + Scripting Acessível em `Luau` vs. Mods de Alta Performance Poliglotas em `Wasmtime` vs. Ambos)**:
   - *Impacto na Confiabilidade*: Os resultados empíricos do Experimento E6 fornecerão dados concretos de custo de fronteira e contenção de falhas para calibrar essa escolha junto à visão de Experiência do Jogador/Comunidade.
6. **Baseline de API Gráfica e Plataformas Alvo (Vulkan 1.3 exclusivo / Vulkan + D3D12 + Metal via camada própria ou `wgpu`)**:
   - *Impacto na Confiabilidade*: Define onde posicionar os interceptadores de *Visibility Oracle*, os testes em Lavapipe/WARP (software rasterizer D3D12 da Microsoft) e a matriz física de hardware da Fase 3.

---

## 12. Referências Técnicas e Científicas Verificáveis

1. **Bairavasundaram, L. N., Goodson, G. R., Schroeder, B., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H.** (2008). *An Analysis of Data Corruption in the Storage Stack*. In **6th USENIX Conference on File and Storage Technologies (FAST '08)**, pp. 223–238. USENIX Association. (Estudo empírico em larga escala sobre corrupção silenciosa, *misdirected writes* e *phantom writes*).
2. **Pillai, T. S., Chidambaram, V., Alagappan, R., Al-Kiswany, S., Arpaci-Dusseau, A. C., & Arpaci-Dusseau, R. H.** (2014). *All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications*. In **11th USENIX Symposium on Operating Systems Design and Implementation (OSDI '14)**, pp. 433–448. USENIX Association. (Introduz as ferramentas BOB e ALICE e documenta 60 vulnerabilidades de crash consistency em sistemas reais envolvendo `fsync` e `rename`).
3. **Zhou, J., Chen, M., et al. (FoundationDB Team)** (2021). *FoundationDB: A Distributed Unbundled Transactional Key Value Store*. In **Proceedings of the 2021 International Conference on Management of Data (ACM SIGMOD '21)**, pp. 2653–2666. (Fundamentação industrial de *Deterministic Simulation Testing* single-thread para sistemas distribuídos e armazenamento).
4. **TigerBeetle Engineering Documentation** (2022–2026). *The VOPR: Deterministic Simulation Testing & Storage Fault Models*. Repositório oficial `tigerbeetle/tigerbeetle` (Apache-2.0). (Arquitetura moderna de simulação determinística acoplada a modelo de corrupção de storage e rede).
5. **Hipp, D. R. & SQLite Consortium**. *How SQLite Is Tested* & *Write-Ahead Logging / Atomic Commit in SQLite*. Documentação técnica oficial `sqlite.org/testing.html` e `sqlite.org/wal.html`. (Metodologia TH3, injeção exaustiva de falhas de I/O e OOM, garantias transacionais WAL).
6. **Bonwick, J., Ahrens, M., Henson, V., Maybee, M., & Shellenbaum, M.** (2003 / OpenZFS Spec). *The Zettabyte File System (ZFS)*. Sun Microsystems / OpenZFS Documentation. (Arquitetura de *Merkle Parent-Pointer Checksums*, *Self-Identifying Blocks* e *Uberblock* transacional CoW).
7. **Andersson, P., Nilsson, J., Akenine-Möller, T., Oskarsson, M., Åström, K., & Fairchild, M. D.** (2020). *ꟻLIP: A Difference Evaluator for Alternating Images*. **Proceedings of the ACM on Computer Graphics and Interactive Techniques (High Performance Graphics — HPG 2020)**, 3(2), Article 15. Código oficial `NVlabs/flip` (BSD-3-Clause).
8. **Lengyel, E.** (2010). *Voxel-Based Terrain for Real-Time Virtual Simulations*. Ph.D. Dissertation, Department of Computer Science, University of California at Davis / `transvoxel.org`. (Algoritmo *Transvoxel* para eliminação topológica de fendas entre níveis de detalhe em terrenos volumétricos).
9. **Lysenko, M.** (2012). *Meshing in a Minecraft Game (Part 1 & Part 2)*. Publicação técnica `0fps.net`. (Formalização clássica e análise algorítmica de *Culled Meshing* vs. *Greedy Meshing* e suas implicações topológicas).
10. **Amanatides, J., & Woo, A.** (1987). *A Fast Voxel Traversal Algorithm for Ray Tracing*. In **Eurographics '87**, pp. 3–10. (Algoritmo DDA canônico para travessia exata de grade voxel).
11. **Yang, X., Chen, Y., Eide, E., & Regehr, J.** (2011). *Finding and Understanding Bugs in C Compilers*. In **Proceedings of the 32nd ACM SIGPLAN Conference on Programming Language Design and Implementation (PLDI '11)**, pp. 283–294. (Csmith e fundamentação moderna de *Differential Testing* para encontrar bugs sutis introduzidos por otimizações).
12. **Norris, B., & Demsky, B.** (2013). *CDSChecker: Checking Concurrent Data Structures Written with C/C++ Atomics*. In **ACM SIGPLAN OOPSLA '13**, pp. 131–150. (Base teórica de model checking do modelo de memória fraco C11 implementada em Rust pelo **`tokio-rs/loom`**).
13. **Burckhardt, S., Kothari, P., Musuvathi, M., & Nagarakatte, S.** (2010). *A Randomized Scheduler with Probabilistic Guarantees of Finding Bugs*. In **ACM ASPLOS '10**, pp. 167–178. (Algoritmo *Probabilistic Concurrency Testing — PCT*, base teórica do **`awslabs/shuttle`**).
14. **Jung, R., Jourdan, J.-H., Krebbers, R., & Dreyer, D.** (2020). *Stacked Borrows: An Aliasing Model for Rust* (**POPL '20**), e **Villani, N., Hostert, J., Dreyer, D., & Jung, R.** (2025). *Tree Borrows* (**PLDI '25**). (Semântica formal de aliasing verificada pelo interpretador **Miri**).
15. **Wube Software (Kovařík, M. et al.)** (2014–2024). *Factorio Friday Facts (#55 Automated Testing, #63 Heavy Mode & Determinism, #149/#302 Desync Debugging & Lockstep)*. `factorio.com/blog`. (Relatos industriais verificáveis de engenharia de determinismo, reprodução de *desyncs* e testes automatizados em jogos complexos).
16. **Rouwe, J.** (2022–2026). *Jolt Physics Documentation — Determinism & Cross-Platform Determinism (`CROSS_PLATFORM_DETERMINISTIC`)*. Repositório `jrouwe/JoltPhysics` (MIT). (Requisitos práticos de compiladores, FMA e ordem de execução para física determinística entre x86_64 e ARM64).
17. **Khronos Group & LunarG** (2023–2026). *Vulkan Validation Layers Documentation: Synchronization Validation & GPU-Assisted Validation (GPU-AV)*, `KhronosGroup/Vulkan-ValidationLayers` (Apache-2.0), e **Mesa 3D Documentation**: *Lavapipe Software Vulkan Rasterizer* (MIT).
18. **Bytecode Alliance** (2022–2026). *Wasmtime Security, Sandboxing, Fuel Metering & Epoch-Based Interruption*. Documentação oficial `docs.wasmtime.dev` (Apache-2.0 WITH LLVM-exception), e **Roblox Corporation**: *Luau Language & Sandbox Security Documentation*, `luau.org` (MIT).
19. **Holzmann, G. J.** (2006). *The Power of 10: Rules for Developing Safety-Critical Code*. **IEEE Computer**, 39(6), pp. 95–97. NASA/JPL Laboratory for Reliable Software.
