# Parecer Técnico Independente — Projeto WTN | Voxel

**Cliente:** We Tried Naming (WTN)  
**Consultoria Técnica:** Gemini  
**Fase do Projeto:** Pesquisa, Concepção e Viabilidade Arquitetural (Pré-Implementação)  
**Data:** 29 de dezembro de 2026  

---

## Convenção Epistemológica deste Parecer

Para evitar que preferências estéticas de engenharia sejam confundidas com restrições físicas de hardware, toda análise crítica neste documento diferencia explicitamente três categorias:

- **[FATO]:** Propriedades matemáticas, limites verificáveis de hardware (largura de banda de memória, latência de cache/PCIe, overhead de drivers), comportamentos comprovados de algoritmos publicados e histórico documentado de projetos reais do setor.
- **[HIPÓTESE]:** Premissas implícitas na proposta inicial da WTN — ou variáveis organizacionais ainda não especificadas (tamanho da equipe, orçamento, granulometria exata do voxel, meta de jogadores por servidor) — que exigem validação empírica.
- **[RECOMENDAÇÃO]:** Diretrizes de arquitetura e gestão de engenharia orientadas a maximizar a relação entre desempenho técnico, sustentabilidade de código e probabilidade real de entrega do produto.

> [!IMPORTANT]
> Uma engine voxel de mundo aberto **não é um renderizador de cubos**. Do ponto de vista da ciência da computação, trata-se de um **banco de dados espacial distribuído e mutável em tempo real**, acoplado a um **compilador incremental concorrente de geometria e iluminação** operando sob orçamento estrito de `16,6 ms` por quadro (60 FPS) no cliente e `33 ms` a `50 ms` por tick no servidor.

---

## 1. Viabilidade Técnica e Dimensão Real do Projeto

### 1.1. O Multiplicador Combinatório de Escopo

**[HIPÓTESE QUESTIONADA]:** A visão apresentada lista mundos extensos procedurais, construção/mineração, sobrevivência, física/simulação, multiplayer e suporte a mods como itens cumulativos de backlog. Na engenharia de jogos, há uma tendência natural a estimar esses pilares de forma aditiva ($A + B + C$).

**[FATO]:** Em jogos sandbox voxel, **Multiplayer** e **Suporte a Mods** não são módulos periféricos; são **multiplicadores transversais ($A \times B \times C$)** que alteram o contrato de todos os outros subsistemas:

1. **Impacto do Multiplayer sobre o Mundo Voxel:** Todo estado de bloco, entidade e inventário precisa ser autoritativo no servidor, serializável em deltas compactos de rede e sujeito a *client-side prediction* com reconciliação sob latência (`50 ms` a `180 ms`). Sem predição local, quebrar ou posicionar blocos em servidores remotos parece travado; sem autoridade estrita, clientes modificados destroem a economia e o mapa em minutos.
2. **Impacto de Mods sobre o Multiplayer e a Engine:** Se um servidor comunitário carrega mods, o cliente que se conecta precisa sincronizar definições de blocos, texturas, receitas, sons e comportamentos de maneira determinística e segura (*sandboxing*). Um mod de código não isolado que execute chamadas arbitrárias ao sistema operacional transforma o carregamento automático de mods em uma vulnerabilidade crítica de execução remota de código (RCE).
3. **Escala Volumétrica Bruta:** Em um mundo de blocos de `1 m³`, um raio horizontal modesto de `32 chunks` (em seções de `16³` blocos, com `384 blocos` de altura, equivalente a 24 seções verticais) exige manter $(65 \times 65) \times 24 = 101.400$ sub-chunks ativos, totalizando **415,3 milhões de voxels** na vizinhança de um único jogador. Dobrar o raio para `64 chunks` sem um sistema hierárquico de nível de detalhe (LOD) eleva esse volume para **1,63 bilhão de voxels**.

### 1.2. Os Sete Produtos Ocultos dentro de "WTN | Voxel"

Construir o escopo proposto com tecnologia própria equivale a desenvolver simultaneamente sete produtos de engenharia distintos:

| Subsistema | Complexidade | Onde mora a dificuldade subestimada |
| :--- | :--- | :--- |
| **1. Núcleo Espacial & Persistência** | Alta | Compressão em memória, streaming assíncrono sem *stutter*, migração de versão de saves e formato de disco resistente à corrupção. |
| **2. Pipeline Gráfico & Iluminação** | Muito Alta | Sub-alocação de VRAM sem fragmentação, *occlusion culling* subterrâneo, transparência ordenada (água/vidro), sombras e LOD de horizonte. |
| **3. Geração Procedural em Grafo** | Alta | Estruturas que cruzam múltiplos chunks (cavernas, árvores grandes, vilas, hidrologia coerente) exigindo geração em estágios com margens (*halos*). |
| **4. Física & IA Volumétrica** | Alta | *Pathfinding* 3D dinâmico quando jogadores constroem ou escavam durante o combate; invalidação local de grafos de navegação sem travar o servidor. |
| **5. Arquitetura de Rede** | Muito Alta | *Interest management* espacial 3D, compressão de chunks sob demanda para jogadores em movimento rápido e sincronização de entidades. |
| **6. Plataforma de Modding** | Alta | Design de API estável, resolução de conflitos entre múltiplos mods, *sandboxing* de segurança e negociação de IDs cliente-servidor. |
| **7. Jogo, Ferramentas & UI** | Muito Alta | *Game feel*, combate, progressão de sobrevivência, áudio com oclusão espacial, UI complexa de inventário/crafting e ferramentas de debug/profiling. |

### 1.3. Diagnóstico de Viabilidade

- **[FATO]:** O projeto é **tecnicamente viável** — projetos como *Vintage Story*, *Veloren* e *Luanti* comprovam que equipes enxutas ou comunidades bem coordenadas conseguem construir engines voxel dedicadas superiores a adaptações em engines genéricas.
- **[HIPÓTESE]:** Assumindo que a WTN opera com uma equipe enxuta/média (2 a 12 engenheiros) e não com uma divisão AAA de 80 especialistas, tentar entregar **todos os sete pilares na versão 1.0 a partir do zero** levará realisticamente de **4 a 7 anos** antes da maturidade comercial.
- **[RECOMENDAÇÃO]:** A viabilidade depende de separar o que é **arquitetura fundacional do Dia 1** (topologia cliente-servidor, identificadores *data-driven*, coordenadas de 64 bits) do que deve ser **escopo faseado pós-fundação** (VM de scripts para mods de terceiros, LOD extremo de centenas de chunks, iluminação global avançada).

---

## 2. Engine Própria vs. Tecnologias Existentes

**[HIPÓTESE QUESTIONADA]:** Frequentemente trata-se essa escolha como um dilema binário entre *"escrever tudo do zero em C++/Rust"* ou *"usar Unreal/Unity"*. Na prática moderna, existem **quatro patamares arquiteturais**, e os extremos raramente são ótimos.

### 2.1. O Alerta Histórico Recente: O Caso *Hytale* (2022–2026)

**[FATO]:** O maior estudo de caso contemporâneo do gênero voxel ocorreu entre 2022 e 2026 com *Hytale* (Hypixel Studios). Originalmente desenvolvido com cliente em C# e servidor em Java, o estúdio decidiu em 2022 reescrever toda a engine em C++ em nome de desempenho multiplataforma, pureza arquitetural e longevidade técnica.
- Em **23 de junho de 2025**, a Riot Games anunciou o cancelamento do jogo e o encerramento do estúdio após anos de atraso e custos superiores a \$100 milhões sem recuperar a paridade funcional com o protótipo antigo.
- Em **17 de novembro de 2025**, os fundadores originais recompraram os direitos da obra, **descartaram a nova engine C++**, retornaram à *Legacy Engine* (C#/Java) e lançaram o acesso antecipado em **13 de janeiro de 2026**, ultrapassando 1 milhão de jogadores.

A lição técnica não é que C++ seja inadequado, mas sim que **infraestrutura de engine consome anos invisíveis em ferramental, UI, áudio, input, empacotamento e depuração antes de produzir um único minuto de jogo divertido**.

### 2.2. Comparativo Técnico das Quatro Abordagens

| Critério | 1. Engine Comercial Generalista (UE5 / Unity) | 2. Engine Modular / Aberta com Módulo Voxel (Godot 4 + `godot_voxel` / Bevy) | 3. "Micro-Engine" Própria sobre Bibliotecas Maduras (Rust ou C++) | 4. Engine Própria em Runtime Gerenciado Moderno (C# / .NET 8+) |
| :--- | :--- | :--- | :--- | :--- |
| **Controle de Memória & Cache** | Baixo/Médio (luta contra o modelo de Actors/GameObjects) | Alto (em Bevy ECS ou via extensão C++ nativa no Godot) | **Máximo** (layout binário sob medida, zero abstrações parasitas) | Alto (com uso disciplinado de `struct`, `Span<T>` e pools nativos) |
| **Pipeline Gráfico Voxel** | Exige contornar o pipeline padrão via *Custom Render Passes* / *Indirect Draw* | Médio/Alto (`wgpu` customizável no Bevy; `RenderingServer` no Godot) | **Máximo** (*Vertex Pulling*, arenas de região, *GPU-driven culling*) | Alto (via bindings diretos para Vulkan/SDL_GPU/OpenGL) |
| **Servidor Dedicado Headless** | Pesado (especialmente UE5: binários grandes e alto uso de RAM por instância) | Leve (trivial em Bevy; viável em Godot headless) | **Extremamente Leve** (binário único de poucos MB, dezenas de MB de RAM base) | Muito Leve (.NET headless multiplataforma) |
| **Suporte a Mods** | Complexo (exige embutir Lua/WASM/C# e criar pipeline de assets paralelo ao editor) | Médio | Alto controle, porém exige construir API, *loader* e VM do zero | **Excepcional** (carregamento dinâmico de assemblies C# + Harmony + JSON, estilo *Vintage Story*) |
| **Velocidade até Protótipo Jogável** | Semanas (porém bate num teto arquitetural severo depois) | **1 a 3 meses** | **6 a 14 meses** (até igualar UI, áudio, janela, rede e ferramentas básicas) | 4 a 9 meses |
| **Risco Principal** | Gastar 60% do projeto "desligando" sistemas nativos da engine que assumem malhas estáticas | *Breaking changes* frequentes (no caso do Bevy) ou limites do renderizador (Godot) | **Paralisia de infraestrutura**: construir tecnologia brilhante e nunca terminar o jogo | Pausas de *Garbage Collector* se a equipe não dominar programação *zero-allocation* |

> [!WARNING]
> Em engines generalistas como Unreal Engine 5, sistemas vitais como *Lumen* (dependente de SDFs/malhas com topologia previsível), *Nanite* (projetado para malhas estáticas densas pré-processadas, não para dezenas de milhares de remeshings procedurais por minuto) e *NavMesh* padrão **não resolvem o problema de um sandbox voxel dinâmico**. Adotar uma mega-engine para voxel frequentemente resulta no pior dos dois mundos: paga-se o peso de memória, compilação e royalties da engine, mas ainda é necessário programar do zero o armazenamento, o mesher, a colisão voxel, a iluminação celular e a replicação de rede.

### 2.3. Parecer sobre "Engine Própria"

- **[RECOMENDAÇÃO]:** Se desempenho, eficiência computacional, servidor dedicado leve e modding profundo são pilares inegociáveis da WTN, **não utilizem Unity ou Unreal Engine**. Contudo, **"engine própria" jamais deve significar "reinventar subsistemas comoditizados"**. O caminho tecnicamente superior é uma **Micro-Engine de Domínio Específico**: compor bibliotecas industriais prontas para janela/input (`SDL3` ou `winit`), abstração gráfica (`Vulkan`/`wgpu`), áudio (`miniaudio`/`kira`), ECS (`flecs`/`EnTT`/`bevy_ecs`), compressão (`LZ4`/`zstd`) e profiling (`Tracy`), escrevendo internamente **apenas o motor espacial voxel, o renderizador de chunks, a simulação e a camada de rede/mods**.

---

## 3. Linguagens, APIs Gráficas, Bibliotecas e Algoritmos a Investigar

### 3.1. Linguagens Candidatas

#### Rust
- **[FATO]:** Uma engine voxel moderna executa quase todo o seu trabalho pesado fora da thread principal: geração de terreno, descompressão de disco, propagação de luz, cálculo de visibilidade e *chunk meshing*. O sistema de tipos do Rust (`Send`, `Sync`, *ownership*) elimina matematicamente *data races* e *use-after-free* em código seguro sem introduzir *Garbage Collector*. O projeto *Veloren* comprova sua maturidade nessa exata arquitetura.
- **[FATO] (Pontos de Atenção):** Tempos de compilação podem crescer rapidamente se o projeto não for particionado em múltiplos *crates* desacoplados; e interfaces gráficas complexas (inventários, HUDs dinâmicos) ainda possuem um ecossistema menos maduro em Rust puro do que em C++ ou C#.

#### C++ (C++20 / C++23)
- **[FATO]:** Oferece acesso direto, sem camadas de *binding*, a 100% das APIs gráficas modernas (Vulkan, DirectX 12, SDKs nativos de consoles), intrínsecos SIMD explícitos, alocadores polimórficos (`std::pmr`) e ferramentas maduras de indústria (`VulkanMemoryAllocator`, `Jolt Physics`, `EnTT`, `RmlUi`, `Dear ImGui`, `SDL3`).
- **[FATO] (Pontos de Atenção):** Em arquiteturas massivamente assíncronas de streaming de chunks, um único erro de ciclo de vida entre a thread de descarga de região e um worker de meshing produz corrupção silenciosa de memória. Exige disciplina rigorosa desde o início: compilação contínua com *AddressSanitizer (ASan)* e *ThreadSanitizer (TSan)* no pipeline de CI.

#### Candidato Alternativo para Questionar Premissas: C# (.NET 8/9/10)
- **[HIPÓTESE]:** A exclusão prévia de C# assume que linguagens gerenciadas são incompatíveis com motores voxel de alta eficiência.
- **[FATO]:** *Vintage Story* contradiz essa premissa empiricamente. O runtime moderno do .NET suporta tipos por valor contíguos (`readonly record struct`), fatias de memória sem alocação (`Span<T>`), memória não-gerenciada (`NativeMemory`), intrínsecos vetoriais (`Vector256<T>` / `AVX2`) e compilação *NativeAOT*, oferecendo produtividade de gameplay e modding substancialmente mais rápida que C++ e Rust — desde que os *hot paths* de geração e meshing operem sobre buffers *unmanaged* ou em pool para evitar pressão no GC. Vale incluí-lo na avaliação estratégica caso a equipe priorize velocidade de criação de sistemas de sobrevivência e facilidade extrema de modding.

### 3.2. APIs Gráficas

1. **Descartar OpenGL para um projeto iniciado em 2027:**
   - **[FATO]:** OpenGL está congelado na versão 4.1 e depreciado no macOS, não possui suporte nativo multiplataforma confiável a submissão multithread de comandos e depende de extensões específicas de fornecedor (`GL_ARB_multi_draw_indirect`, `GL_ARB_bindless_texture`) cujo comportamento varia drasticamente entre drivers Windows da NVIDIA, AMD e Intel. O *Sodium* utiliza OpenGL exclusivamente por herança obrigatória do *Minecraft Java*.
2. **Vulkan 1.3+ (Candidato de Máxima Eficiência):**
   - **[FATO]:** Com o núcleo moderno do Vulkan 1.3 (*Dynamic Rendering* eliminando o boilerplate de `VkRenderPass`/`VkFramebuffer`, *Synchronization2*, *Buffer Device Address* e *Descriptor Indexing*), obtém-se acesso irrestrito às técnicas que mais aceleram mundos voxel: **`vkCmdDrawIndexedIndirectCount`**, *culling* inteiramente na GPU via Compute Shaders e texturas *bindless*. Cobre nativamente Windows, Linux/SteamOS, Android e macOS (via *MoltenVK* / *KosmicKrisp*).
3. **`wgpu` (Candidato de Melhor Portabilidade/Segurança em Rust):**
   - **[FATO]:** Abstrai Vulkan, DirectX 12 e Metal com validação robusta e ergonomia superior, validada em produção pelo *Veloren*.
   - **Limitação a investigar:** O modelo base do WebGPU é mais conservador quanto a recursos *GPU-driven* avançados. Embora o `wgpu` nativo exponha extensões além da web (`Features::MULTI_DRAW_INDIRECT`, `MULTI_DRAW_INDIRECT_COUNT`, `TEXTURE_BINDING_ARRAY`, `PUSH_CONSTANTS`), seu overhead de validação e rastreamento de estado de recursos na CPU é mensuravelmente maior que Vulkan puro quando submetendo dezenas de milhares de operações dinâmicas.
4. **`SDL_GPU` (SDL3):**
   - **[FATO]:** Nova API gráfica de nível intermediário da `SDL3` em C, projetada para cobrir Vulkan, D3D12 e Metal com uma fração da verbosidade do Vulkan. Excelente para prototipação rápida em C++, mas menos flexível que Vulkan 1.3 direto caso decidam implementar *GPU-driven occlusion culling* avançado.

### 3.3. Bibliotecas Recomendadas para Investigação

- **ECS (Apenas para Entidades, NUNCA para Voxels!):** `flecs` ou `EnTT` (C++); `bevy_ecs` (usado como crate independente) ou `hecs` (Rust).
- **Geração de Ruído SIMD:** `FastNoise2` (C++, com bindings possíveis para Rust) — compila grafos de geração procedural diretamente para instruções `AVX2`/`AVX-512`/`NEON` em tempo de execução.
- **Compressão:** `LZ4` (para compressão/descompressão ultrarrápida em RAM superior a `4 GB/s` por núcleo) e `Zstandard (zstd)` com treinamento de dicionário (para armazenamento em disco e transmissão de chunks pequenos via rede).
- **Física:** Motor **AABB Swept-Collision próprio** para interação básica com a grade de blocos (evita o bug clássico de *internal edge ghost collisions*, onde personagens "tropeçam" nas costuras entre dois cubos planos adjacentes em motores genéricos), opcionalmente acoplado a `Jolt Physics` (C++) ou `Rapier` (Rust) apenas se o design exigir corpos rígidos livres complexos (veículos, máquinas articuladas).
- **Rede:** `Valve GameNetworkingSockets` (C/C++) ou `Quinn` / `Renet` (Rust) para canais UDP multiplexados (confiáveis e não-confiáveis) com criptografia e controle de congestionamento.
- **Telemetria e Profiling:** **`Tracy Profiler`** — integração obrigatória desde o primeiro protótipo para inspeção de *frame time*, contenção de *mutexes*, alocações de memória e zonas de GPU em escala de nanossegundos.
- **Runtime de Modding (para investigação futura):** Comparar **`Luau`** (fork de alta performance do Lua criado pela Roblox, com tipagem gradual, *sandbox* seguro e custo mínimo por instância) contra **`Wasmtime` + WebAssembly Component Model (WIT)** (isolamento de memória linear garantido por hardware, execução a 80–90% da velocidade nativa e liberdade para modders escreverem em Rust/C/C++/Zig, ao custo de maior complexidade de *toolchain* e necessidade estrita de APIs em lote).

### 3.4. Algoritmos Críticos de Domínio Voxel

1. **Vertex Pulling (Programmable Vertex Fetching) vs. Vértices Tradicionais:** Em vez de enviar 4 vértices gordos por face visível, armazena-se **1 registro compacto de `8 bytes` (`uint64_t`) por face (quad)** em um *Storage Buffer (SSBO)*. O *Vertex Shader* reconstrói os 4 cantos matematicamente usando `gl_VertexIndex >> 2` e `gl_VertexIndex & 3`.
2. **Face Culling Padrão vs. Binary Greedy Meshing — O Trade-off Oculto:**
   - **Binary Greedy Meshing** empacota fileiras de `32` ou `62` voxels (+2 vizinhos de borda) em inteiros de `64 bits`, executando *face culling* de uma linha inteira com operações bit-a-bit (`mask & ~(mask >> 1)`) em poucos ciclos de clock e fundindo faces adjacentes coplanares idênticas em um único retângulo maior (reduzindo a contagem de quads em 60% a 90%).
   - **[FATO] Por que o *Sodium* NÃO usa Greedy Meshing:** A equipe do *Sodium* (JellySquid / CaffeineMC) abandonou *greedy meshing* deliberadamente por quatro razões práticas:
     1. **Fissuras de T-Junctions:** Quads mesclados de tamanhos diferentes criam vértices no meio da aresta de quads vizinhos; imprecisões de ponto flutuante na rasterização geram micro-fendas brilhantes de 1 pixel vazando luz do céu em cavernas escuras.
     2. **Deformação de Smooth Lighting / Ambient Occlusion:** Se um quad de $8 \times 8$ blocos possui apenas 4 vértices, não é possível interpolar a iluminação suave bloco a bloco nos vértices intermediários sem mesclar apenas faces com AO/luz idênticos (o que reduz drasticamente a taxa de fusão em áreas iluminadas por tochas).
     3. **Incompatibilidade com Texture Atlases + Mipmapping:** Repetir coordenadas UV (`fract()` no fragment shader) dentro de um atlas tradicional causa *texture bleeding* nas bordas dos tiles em níveis altos de mipmap — exigindo obrigatoriamente o uso de **`Texture2DArray`** (onde o hardware faz `GL_REPEAT` / `VK_SAMPLER_ADDRESS_MODE_REPEAT` nativamente por camada sem sangrar para texturas vizinhas!).
     4. **Custo de Remeshing em Chunks Dinâmicos:** Em GPUs modernas, processar quads de `8 bytes` via *Vertex Pulling* é tão barato que economizar ciclos de CPU no *remeshing* às vezes vale mais do que espremer os últimos 40% de triângulos.
   - **[RECOMENDAÇÃO]:** Se optarem por *Binary Greedy Meshing*, adotem desde o início **`Texture2DArray`** para materiais de blocos e incluam a assinatura de AO/luz na máscara de fusão (ou avaliem iluminação via buffer/textura 3D no *Fragment Shader*).
3. **Axis-Aligned Face Bucket Culling:** Separar os quads gerados de cada sub-chunk em **6 fatias contíguas por direção da normal** (`+X, -X, +Y, -Y, +Z, -Z`). Antes mesmo da GPU ler os quads, sabe-se geometricamente que um sub-chunk situado inteiramente a Norte da câmera jamais terá suas faces voltadas para o Norte visíveis — eliminando até **50% da geometria submetida** sem custo de rasterização.
4. **Visibilidade Subterrânea (*Tommaso Checchi's Cave Culling*) + *Hi-Z GPU Occlusion*:**
   - Durante o meshing na CPU, um *flood-fill* rápido nos blocos não-opacos do sub-chunk calcula uma matriz booleana simétrica de conectividade entre as 6 faces ($\binom{6}{2} = 15\text{ bits}$, armazenados em um simples `uint16_t` por sub-chunk!). A cada quadro, uma busca em largura (BFS) a partir do sub-chunk da câmera descarta instantaneamente 100% das cavernas seladas por rocha sólida.
   - Para montanhas e muralhas na superfície (onde o ar acima do terreno permanece conectado no BFS), um segundo passe de **Hierarchical Z-Buffer (Hi-Z) Occlusion Culling** em Compute Shader na GPU descarta os *bounding boxes* de chunks encobertos pelo relevo frontal.
5. **Travessia Exata de Raios (*Amanatides & Woo 3D DDA*, 1987):** Algoritmo incremental em $O(k)$ voxels atravessados para seleção de blocos, linha de visão de IA e balística rápida, sem falhas de tunelamento por passo fixo.

---

## 4. Arquitetura de Dados, Geração, Renderização, Paralelismo e Memória

```mermaid
flowchart LR
    subgraph SimThread["Servidor Local ou Remoto (Tick Fixo 20-30 Hz)"]
        WG["DAG de Geração Procedural (SIMD)"] --> CS["Chunk Store (Palette Compressed)"]
        PHY["Simulação, Física AABB & IA"] <--> CS
        CS <--> DISK["Persistência (Regiões / SQLite + Zstd)"]
    end

    CS -- "Deltas / Snapshots Compactos" --> CLIENT_CACHE["Cache Espacial do Cliente"]

    subgraph WorkerPool["Thread Pool Lock-Free do Cliente"]
        CLIENT_CACHE -- "Cópia Padded 34x34x34 (Thread-Local Arena)" --> MESH["Mesher + AO + Matriz 15-bit Cave Culling"]
    end

    subgraph RenderPipeline["Pipeline Gráfico (CPU Leve + GPU-Driven)"]
        MESH -- "Staging Ring Buffer" --> ARENA["Region Buffer Arenas (VRAM SSBOs)"]
        CULL["BFS Cave Culling + Frustum / Hi-Z"] --> MDI["MultiDrawIndirect (Face Buckets + Vertex Pulling 8B/Quad)"]
        ARENA --> MDI
    end
```

### 4.1. Tamanho do Sub-Chunk e Armazenamento com *Palette Compression*

- **[RECOMENDAÇÃO] Adotar Sub-Chunks Cúbicos de `32³` (`32.768 voxels`):**
  - Seções de `16³` (`4.096 voxels`, padrão *Minecraft/Luanti*) geram **8 vezes mais nós** no grafo de visibilidade, 8 vezes mais metadados de alocação e 8 vezes mais entradas no buffer de `MultiDrawIndirect`.
  - Seções de `32³` reduzem drasticamente o overhead administrativo na CPU/GPU, encaixam-se naturalmente em máscaras binárias de `32` ou `64 bits` (com `1 voxel` de margem de cada lado $\rightarrow 34^3$) e ainda mantêm latência sub-milissegundo para reconstrução completa de malha quando um bloco é alterado. (Alternativa digna de benchmark: `62³`, pois $62 + 2\text{ vizinhos} = 64\text{ bits}$, preenchendo 100% de um registrador `uint64_t` no *Binary Meshing*).

- **Matemática do Consumo de Memória (*Palette Compression*):**
  - **[FATO]:** Armazenar `uint16_t` (ID de bloco/estado) + `uint16_t` (luz) de forma ingênua consome $32.768 \times 4\text{ B} = 128\text{ KB}$ por sub-chunk `32³`. Com `25.000` sub-chunks carregados em um mundo amplo, isso exige **3,2 GB de RAM apenas para os arrays brutos**.
  - Com **Contêineres Paletizados Empacotados em Bits (*Bit-Packed Paletted Containers*)**:
    \[
    \text{Memória}(\text{SubChunk}) = \begin{cases} 
    \mathcal{O}(1) \approx 8\text{ bytes (Cabeçalho Inline)}, & \text{se } |P| = 1 \text{ (100\% ar ou rocha maciça)} \\
    |P| \cdot \text{sizeof}(\text{BlockStateId}) + \frac{32.768 \cdot \lceil \log_2 |P| \rceil}{8}\text{ bytes}, & \text{se } |P| > 1
    \end{cases}
    \]
  - Em terreno natural típico, **60% a 75% dos sub-chunks `32³`** no céu ou no subsolo profundo possuem $|P| = 1$ (custo de array: **zero bytes**), e a vasta maioria dos chunks de superfície tem entre 2 e 16 tipos distintos de blocos (`4 bits/voxel` = `16 KB`). O consumo total de RAM cai de `3,2 GB` para **`250 MB – 450 MB`**, aumentando drasticamente a taxa de acerto em cache L3.
  - **Separação Estrita Quente/Frio:** Dados ricos de blocos específicos (inventário de fornalhas, textos, circuitos complexos) **jamais** entram no array denso de voxels; ficam em um mapa esparso separado no chunk, indexado pela coordenada local compactada em `15 bits` (`5 bits X | 5 bits Y | 5 bits Z`).

- **Persistência em Disco:**
  - **[FATO]:** Salvar um arquivo individual por chunk destrói o desempenho de I/O (especialmente no NTFS do Windows devido ao lock e overhead de metadados por arquivo).
  - **[RECOMENDAÇÃO]:** Agrupar chunks em **Arquivos de Região** (ex.: blocos de $16 \times 16 \times 16$ sub-chunks) ou utilizar **SQLite em modo WAL (*Write-Ahead Logging*)** com blobs comprimidos via **Zstandard (`zstd`) usando dicionário pré-treinado** em amostras do próprio mundo (dicionários Zstd aumentam a taxa de compressão e a velocidade em buffers pequenos de `4 KB` a `32 KB` de forma expressiva).

### 4.2. Geração Procedural Determinística em Pipeline (DAG)

- **[FATO]:** Estruturas interessantes (árvores largas, cavernas sinuosas, ruínas, transições de bioma) ultrapassam as fronteiras de um único chunk `32³`. Tentar gerar um chunk isoladamente em um único passo gera paredes cortadas nas divisas (*chunk borders*).
- **[RECOMENDAÇÃO]:** Modelar o gerador como um **Grafo Acíclico Dirigido (DAG) de Estágios com Margem de Vizinhança (*Halo / Apron*)**:
  1. `Estágio 0 (Macro-Mapa Regional 2D)`: Clima, placas tectônicas simplificadas, bacias hidrográficas e marcos de mundo (cacheado em baixa resolução).
  2. `Estágio 1 (Topografia Base & Densidade 3D)`: Avaliação de ruído 3D SIMD + *Signed Distance Fields (SDFs)* por chunk individual (sem depender de vizinhos).
  3. `Estágio 2 (Escavação / Cavernas)`: Opera quando vizinhos imediatos atingiram o Estágio 1.
  4. `Estágio 3 (Features & Estruturas)`: Um chunk só executa este estágio quando sua vizinhança $3 \times 3 \times 3$ concluiu o Estágio 2, permitindo escrever folhas de árvores ou salas de masmorras nos vizinhos dentro de uma janela determinística sem *locks* globais.
  5. `Estágio 4 (Propagação Inicial de Luz Solar e Emissores)`.

### 4.3. Paralelismo sem Contenção (*Snapshot Meshing*) e Gerenciamento de Memória

- **O Problema da Contenção de Vizinhos:** Para construir a malha e o *Ambient Occlusion* dos vértices de um sub-chunk `32³`, o algoritmo precisa inspecionar uma casca de `1 voxel` nos **26 sub-chunks adjacentes** (diagonal, aresta e face). Adquirir `27 RwLocks` simultâneos em múltiplas threads de meshing enquanto a simulação altera blocos causa *lock contention* severa e inversão de prioridade.
- **A Solução Arquitetural (*Padded Snapshot*):**
  1. No início da tarefa, copia-se rapidamente o sub-chunk central e apenas as **fatias de `1 voxel` de borda** dos 26 vizinhos (descomprimindo da paleta) para um buffer plano contíguo de $34 \times 34 \times 34 = 39.304$ entradas alocado em uma **Scratch Arena Thread-Local**.
  2. Essa extração leva poucas dezenas de microssegundos (ou lê de estruturas imutáveis compartilhadas via `Arc`/COW — *Copy-on-Write* — por sub-chunk, eliminando locks por completo!).
  3. O worker executa face culling, AO, *greedy meshing* e cálculo da matriz de *Cave Culling* **100% isolado**, em memória linear amiga do *prefetcher* da CPU, e reseta o ponteiro da sua arena em $O(1)$ ao concluir.
- **Precisão Numérica (Prevenção de *Far Lands* e Jitter):**
  - **[FATO]:** Um `IEEE-754 float32` possui apenas `24 bits` de precisão na mantissa. A `16.384 blocos` da origem, a precisão cai para `1,0 mm`; a `1.048.576 blocos`, o menor incremento representável já é de `6,25 cm`, causando tremores visíveis na câmera e falhas graves de colisão.
  - **[RECOMENDAÇÃO]:** Posições canônicas de blocos em inteiros de `64 bits` (`i64` ou coordenada de chunk `i32` + índice local). Posições de entidades em ponto fixo `i64` ou `float64` (`double`), convertidas na CPU para **`float32` relativo à posição da câmera** antes de qualquer cálculo de matriz *View-Projection* ou envio à GPU.

---

## 5. Gargalos de Desempenho Subestimados e Metodologia de Benchmarks

### 5.1. Os Cinco Gargalos que Costumam Surpreender Equipes Voxel

1. **Cascatas de Iluminação e *Chunk Thrashing*:** Remover um teto acima de um abismo subterrâneo propaga luz solar verticalmente por dezenas de sub-chunks, enfileirando centenas de reconstruções de malha no mesmo quadro. Sem **filas de prioridade espacial** (priorizando chunks dentro do frustum e próximos ao jogador) e **coalescência por tick** (agrupar múltiplas edições no mesmo chunk antes de disparar um único *remesh*), surgem atrasos visuais e piscadas de geometria (*world holes*).
2. **Orçamento de Upload PCIe e Fragmentação de Arenas em VRAM:** Gerar malhas rápido em 16 núcleos de CPU não adianta se todas forem copiadas de uma vez para a GPU bloqueando a barreira do frame. É indispensável um **Staging Ring Buffer com cota máxima por frame** (ex.: máximo de `8 MB` a `16 MB` transferidos por quadro) e um sub-alocador de arenas na VRAM (*free-list* / *buddy allocator*) com desfragmentação incremental assíncrona.
3. **Overdraw de Folhagem (`Alpha-Cutout`) e Ordenação de Transparência:** Florestas densas onde cada bloco de folha renderiza faces internas com `discard` no *Fragment Shader* desativam otimizações de `Early-Z` em diversas GPUs e multiplicam o *overdraw*. Já líquidos e blocos translúcidos exigem reordenação periódica de índices *back-to-front* conforme a câmera se move ou técnicas de *Order-Independent Transparency (Weighted Blended OIT)*.
4. **Pathfinding 3D Patológico no Servidor:** Em terrenos livremente editáveis, não há *NavMesh* estática barata. Quando dezenas de agentes tentam calcular `A*` em grade 3D até um jogador cercado por paredes ou empoleirado em uma torre, a busca exaure toda a área alcançável antes de falhar — sendo historicamente um dos maiores assassinos de *tick rate* em servidores sandbox. Exige busca hierárquica por regiões/portais de chunk, orçamento estrito de nós visitados por tick e cache compartilhado de campos de fluxo (*Flow Fields*) ou alvos inacessíveis.
5. **Fronteira de Chamadas Finas em Mods (*O Gargalo FFI*):** Como observado empiricamente em servidores pesados de *Luanti*, se a API de mods encorajar loops `for x, y, z` chamando `world.get_block(x, y, z)` individualmente através da fronteira Host↔Script, o custo de *marshaling* e verificação de limites domina a CPU. A API de modding deve nascer orientada a **operações em lote sobre visões de volume (*Bulk Voxel Views / Buffers*)**.

### 5.2. Como Estabelecer Benchmarks Confiáveis e Reprodutíveis

> [!TIP]
> **Nunca utilizem "média de FPS" como critério de aprovação arquitetural.** Uma engine rodando a `240 FPS` médios (`4,1 ms`), mas que sofre um pico de `48 ms` a cada 2 segundos durante alocação ou upload de chunk, proporciona uma experiência perceptivelmente travada. Todas as metas devem ser expressas em **percentis de tempo de quadro (`P50`, `P95`, `P99` e `P99.9` em ms)** no cliente e **MSPT (*Milliseconds Per Tick*, `P95`/`P99`)** no servidor.

Para comparar algoritmos e stacks sem viés subjetivo, a WTN deve instituir uma **Suíte Automatizada de 5 Cenas Canônicas Determinísticas** (mesma *seed*, trajetória de câmera pré-gravada, execução headless/automatizada exportando CSV/JSON + capturas do *Tracy*):

| Benchmark Canônico | O que o teste faz | Subsistemas estressados e métricas coletadas |
| :--- | :--- | :--- |
| **B1. High-Speed Flythrough** | Câmera percorre trajetória fixa a alta velocidade sobre terreno montanhoso/florestal com raio de `24–32 chunks` (`32³`). | Throughput de geração (chunks/s), latência da fila de meshing, consumo de banda do *Staging Ring Buffer* e `P99.9` frame time. |
| **B2. "Esponja de Menger / Xadrez 3D"** | Volume sintético onde blocos sólidos e ar se alternam em padrão xadrez ($50\%$ ocupação, máxima entropia). | **Teste de pior caso matemático**: zero fusão em *greedy meshing*, tamanho máximo de paleta e máximo número de faces expostas. Valida limites de VRAM e ausência de *Out-Of-Memory*. |
| **B3. Bomba de Mutação & Luz** | Remoção instantânea de uma esfera de `32 blocos` de raio no teto de uma caverna escura complexa. | Tempo total de propagação BFS de luz entre fronteiras de chunks, coalescência de remeshing e garantia de zero buracos visuais entre quadros. |
| **B4. Oclusão Subterrânea Densa** | Câmera posicionada na superfície olhando na direção do horizonte sobre um subsolo repleto de cavernas e estruturas. | Razão entre quads alocados na VRAM e quads efetivamente desenhados após *Cave Culling* + *Hi-Z*, e tempo gasto no passe de visibilidade (`< 0,3 ms`). |
| **B5. Cerco de Entidades (Server MSPT)** | `250 entidades` com física e IA tentando alcançar um alvo isolado enquanto blocos ao redor sofrem alterações periódicas. | MSPT `P99` do servidor, acerto de cache da colisão AABB e respeito ao orçamento máximo de CPU do *pathfinder*. |

**Regra de Hardware de Referência:** Todo benchmark gráfico deve ser validado não apenas em GPUs dedicadas modernas, mas obrigatoriamente em uma **GPU integrada de memória compartilhada (iGPU moderna ou classe Steam Deck)**. Em renderizadores voxel, o gargalo real em máquinas de jogadores quase sempre é **largura de banda de memória (VRAM bandwidth)** e *overdraw*, que GPUs topo de linha mascaram facilmente.

---

## 6. Projetos, Artigos e Documentação Técnica de Referência

### 6.1. Projetos e Código-Fonte para Estudo Arquitetural

1. **Sodium / CaffeineMC** (`github.com/CaffeineMC/sodium`): Referência obrigatória para engenharia de renderização de blocos em GPUs modernas. Estudar especificamente o empacotamento de vértices (`CompactChunkVertex`), o gerenciador regional de buffers em VRAM (`GlBufferArena`), o grafo de oclusão baseado em máscaras de bits (`OcclusionCuller`) e o agrupamento por chamadas indiretas (`MultiDraw`).
2. **Veloren** (`gitlab.com/veloren/veloren` e *Veloren Architecture Book*): Melhor referência aberta em **Rust + `wgpu` + ECS** em escala real. Analisar a divisão modular de *crates* (`common`, `world`, `server`, `voxygen`), a estrutura híbrida coluna/sub-chunk (`Chonk`), a simulação macro-geográfica de rios/erosão pré-mundo e o protocolo de *spatial subscriptions* na rede.
3. **Luanti (antigo Minetest)** (`github.com/luanti-org/luanti` e `docs.luanti.org`): Estudar tanto os acertos (arquitetura estrita cliente-servidor mesmo offline, backend SQLite para mapas, `VoxelManipulator` para operações em lote de mods) quanto as armadilhas históricas (acoplamento de propagação de luz entre `MapBlocks`, custo de *Active Block Modifiers* varrendo o mapa em Lua e limitações de um pipeline gráfico legado).
4. **Vintage Story** (Devlogs técnicos de Tyron Madlener e documentação da API em `wiki.vintagestory.at`): Referência máxima de **arquitetura *Game-as-a-Mod***. Praticamente todo o conteúdo oficial do jogo base é implementado sobre a mesma API de registros JSON e módulos de código exposta à comunidade, garantindo que a API de modding nunca seja um cidadão de segunda classe.
5. **`godot_voxel` por Marc Gilleron / Zylann** (`github.com/Zylann/godot_voxel` e `voxel-tools.readthedocs.io`): Mesmo que não usem Godot, a documentação técnica de Zylann sobre *streaming*, *blocky vs. smooth meshing*, grafos procedurais vetorizados e gargalos de geração é uma das mais lúcidas e honestas disponíveis publicamente.
6. **Distant Horizons** (`gitlab.com/distant-horizons-team/distant-horizons-core`): Referência prática para arquiteturas hierárquicas de Quadtree/Octree de LOD para horizontes de centenas de chunks com baixo custo de draw calls.

### 6.2. Artigos Científicos e Literatura Fundamental

- **Mikola Lysenko (2012), Blog *0 FPS*** — *"Meshing in a Minecraft Game"* e *"Ambient Occlusion for Minecraft-like Games"*: Formulação matemática clássica de *greedy meshing*, cálculo dos 4 estados de AO por vértice a partir dos 3 vizinhos adjacentes e a **correção de anisotropia diagonal do quad** (girar a diagonal de triangulação do quadrado dependendo dos pesos de AO para evitar artefatos assimétricos de sombra).
- **Tommaso Checchi (2014, Mojang)** — *"Advanced Cave Culling Algorithm"*: Descrição original da pré-computação de visibilidade face-a-face por seção de chunk e busca BFS por quadro implementada no *Minecraft Pocket/Bedrock Edition*.
- **John Amanatides & Andrew Woo (1987, Eurographics)** — *"A Fast Voxel Traversal Algorithm for Ray Tracing"*: O algoritmo 3D DDA canônico para travessia exata de grade regular.
- **Sebastian Aaltonen (2015, SIGGRAPH Advances in Real-Time Rendering)** — *"GPU-Driven Rendering Pipelines"*: Fundamentação técnica de *Two-Pass Hierarchical Z-Buffer (Hi-Z) Occlusion Culling* e submissão indireta massiva, diretamente aplicável ao culling de dezenas de milhares de seções de terreno.
- **Samuli Laine & Tero Karras (2010, NVIDIA Research)** — *"Efficient Sparse Voxel Octrees"*: Leitura recomendada **apenas** se decidirem investigar *ray marching*, sombras por *cone tracing* ou representação esparsa em GPU para iluminação avançada.
- **Eric Lengyel (2010)** — *"Voxel-Based Terrain for Real-Time Virtual Simulations"* (Algoritmo *Transvoxel*): Relevante unicamente para avaliar e decidir se o projeto permanecerá em grade ortogonal estrita ou se adotará superfícies contínuas baseadas em isosuperfícies.

---

## 7. Riscos Arquiteturais e Decisões: O Que Travar Cedo vs. O Que Adiar

> [!CAUTION]
> O maior risco arquitetural de projetos voxel ambiciosos é **inverter a ordem das decisões**: adiar invariantes estruturais (como a separação cliente-servidor) achando que "dá para refatorar depois", enquanto se toma prematuramente decisões complexas de infraestrutura (como embutir e estabilizar uma VM completa de modding antes de existir um loop de jogo validado).

### 7.1. As Quatro Decisões Fundacionais (NÃO Podem Ser Adiadas)

Refatorar qualquer um destes quatro pontos após 6 meses de código equivale a reescrever o projeto:

1. **Invariante Geométrica do Voxel:** O mundo é composto exclusivamente por blocos ortogonais de `1 m³` (+ modelos decorativos sub-bloco), micro-voxels esculpíveis (`1/16`, estilo *Vintage Story*), micro-voxels físicos destrutíveis (`10 cm`, estilo *Teardown*, que exige *ray marching* em vez de rasterização poligonal tradicional) ou terreno suave (*Marching Cubes / Dual Contouring*)? **Essa resposta dita 100% da estrutura de memória, do renderizador, da física e da UX de construção.**
2. **Topologia Vertical do Mundo (Altura Finita vs. *Cubic Chunks* Infinitos em Y):** Um mundo com teto/piso finitos (ex.: `512` ou `1.024 blocos` de altura) simplifica enormemente a propagação instantânea de luz solar vertical, mapas de altura 2D e geração de biomas superficiais. Um mundo verticalmente ilimitado (*Cubic Chunks* puros em 3D) permite oceanos abissais de quilômetros e montanhas colossais, mas torna o cálculo de luz solar ("há algum bloco sólido acima de mim a 10 km de altura?") um problema não-trivial de indexação esparsa por coluna (*Heightmap Trees*).
3. **Isolamento Lógico Cliente-Servidor desde o Protótipo 1:** Mesmo no modo um jogador, o cliente gráfico jamais deve possuir um ponteiro mutável direto para a estrutura de dados do mundo do servidor. Toda leitura/escrita deve atravessar mensagens/canais claros.
4. **Coordenadas Globais Inteiros 64-bit + Identidade Orientada a Registros (`namespace:id`):** Nenhum bloco ou item deve ser codificado como `enum` fixo espalhado pela lógica do motor. O motor opera sobre *traits/propriedades* indexadas em uma tabela de registro (`Registry`) carregada a partir de dados estruturados.

### 7.2. Decisões que NÃO Devem Ser Tomadas Prematuramente

1. **Não construir a VM de Scripting de Mods (Lua/WASM) na Fase Inicial:** Enquanto a simulação do jogo não estiver madura, vocês ainda não sabem quais eventos, ganchos e estruturas de lote a API de mods realmente precisa expor. Expor uma API prematura congela a arquitetura interna ou gera quebras constantes. **Construam o sistema de dados (*Data-Driven Registries*) cedo, mas adiem o runtime de scripts de terceiros** até que o loop central de sobrevivência esteja provado.
2. **Não escolher iluminação Global Ray-Traced / SVO antes de definir direção de arte e hardware mínimo:** Iluminação celular RGB por flood-fill + AO por vértice + sombras direcionais limpas entregam legibilidade visual excelente, rodam em qualquer iGPU e custam uma fração do tempo de engenharia.
3. **Não assumir simulações celulares globais pesadas (fluidos conservativos volumétricos, física estrutural de desabamento global, termodinâmica por bloco) sem que isso seja o diferencial central de Game Design:** No *Minecraft*, a água não conserva volume por acidente técnico apenas — fluidos celulares que inundam cavernas inteiras drenando lagos geram cascatas perpétuas de chunks sujos no servidor. Se física estrutural ou fluidos reais forem um pilar do *WTN | Voxel*, o raio de simulação ativa precisará ser dimensionado especificamente em torno desse custo.
4. **Não fechar a decisão definitiva "Engine Própria vs. Framework (ex.: Bevy) vs. Stack C++/Rust" no papel:** Essa decisão deve ser a **saída** de uma fase curta e empírica de *spikes*, não a sua premissa de entrada.

---

## 8. Proposta de Organização da Fase Inicial de P&D (12 Semanas)

Em vez de meses produzindo documentos teóricos de especificação, propõe-se um **Programa Empírico de Pesquisa e Experimentação de 12 Semanas**, estruturado em quatro *gates* curtos com código explicitamente tratado como **laboratório descartável de medição** (para impedir que gambiarras de pesquisa virem a base permanente do produto).

```mermaid
flowchart LR
    G0["Semanas 1-2: Fase 0 (Invariantes e Orçamento)"] --> G1["Semanas 3-6: Spike 1 (Armazenamento, Meshing e GPU)"]
    G1 --> G2["Semanas 7-9: Spike 2 (Mutação, Luz, Física e Rede)"]
    G2 --> G3["Semanas 10-12: Spike 3 (Avaliação Cruzada e ADR Final)"]
```

### Fase 0 — Alinhamento de Invariantes de Produto e Orçamento (Semanas 1–2)
- **Objetivo:** Eliminar ambiguidades de escopo que paralisam decisões de engenharia.
- **Atividades:**
  - Redigir um documento enxuto de **Invariantes do Mundo (`ADR-000`)**: granulometria exata do voxel, limites verticais/horizontais do mundo, meta de jogadores simultâneos por instância de servidor (ex.: co-op de 4–16 jogadores vs. servidor comunitário de 100+ jogadores) e **qual é a tese criativa original do jogo** (o que faz o jogador escolher *WTN | Voxel*?).
  - Definir a máquina de referência mínima (*Minimum Spec Target*) e configurar repositório de experimentos com integração contínua, sanitizadores e **`Tracy Profiler`**.
- **Critério de Saída:** Orçamento numérico fechado (ex.: `< 12 ms P99` em 1080p na máquina alvo a `24 chunks` de raio `32³`; `< 1,5 GB` de RAM total; `< 15 ms P99 MSPT` no servidor).

### Spike 1 — Prova de Conceito do Núcleo Espacial & Renderização (Semanas 3–6)
- **Objetivo:** Testar a stack candidata primária (ex.: Rust + `wgpu`/Vulkan ou C++20 + Vulkan/SDL3) no problema mais denso de dados do projeto, **sem UI de jogo, sem áudio e sem mecânicas de sobrevivência**.
- **Escopo Estrito do Protótipo:**
  - Contêiner de sub-chunk `32³` com *Palette Compression*.
  - Gerador multithread simples (`FastNoise2` / Simplex 3D) populando terreno montanhoso com cavernas.
  - Pipeline de *Padded Snapshot Meshing* comparando **Face Culling + Vertex Pulling (`8 bytes/quad`)** contra **Binary Greedy Meshing + `Texture2DArray`**.
  - Sub-alocador de arenas em VRAM + submissão `MultiDrawIndirect` + BFS de *Cave Culling* (`15 bits/chunk`).
- **Entregável Verificável:** Relatório com capturas do *Tracy* e métricas dos benchmarks canônicos **B1 (Flythrough)**, **B2 (Xadrez 3D)** e **B4 (Oclusão Subterrânea)** na máquina mínima alvo.

### Spike 2 — Dinâmica em Tempo Real, Fronteira Cliente-Servidor e Persistência (Semanas 7–9)
- **Objetivo:** Validar onde 80% dos protótipos bonitos de voxel falham — **mutação concorrente sob rede**.
- **Escopo Estrito do Protótipo:**
  - Separar a simulação em um loop lógico independente (`20–30 Hz`) comunicando com o cliente renderizador via protocolo binário local (com simulador de latência artificial de `100 ms` e `1%` de perda de pacotes).
  - Implementar colisão AABB swept + raycast 3D DDA (Amanatides & Woo), quebra/colocação de blocos com predição no cliente e reconciliação.
  - Implementar propagação incremental BFS de luz cruzando fronteiras de sub-chunks e salvamento assíncrono de regiões comprimidas com `zstd`.
- **Entregável Verificável:** Execução aprovada do benchmark **B3 (Bomba de Mutação & Luz)** sem *data races*, sem *world holes* e sem travamento perceptível de frame (`P99`).

### Spike 3 — Teste de Atrito de Desenvolvimento e Gate de Decisão Arquitetural (Semanas 10–12)
- **Objetivo:** Avaliar friamente a **velocidade da equipe** (*developer velocity*), não apenas a velocidade da CPU.
- **Atividades:**
  - Medir tempos de compilação incremental, facilidade de depuração gráfica no *RenderDoc*, ergonomia para carregar 10 tipos de blocos definidos inteiramente via arquivos externos de dados (simulando o esqueleto *data-driven* de mods) e prototipar uma tela mínima de HUD/inventário.
  - Caso os Spikes 1 e 2 tenham revelado atrito desproporcional na stack primária (por exemplo, excesso de boilerplate gráfico ou lentidão de iteração), dedicar 2 semanas a um micro-experimento comparativo focalizado na alternativa imediata (ex.: `Bevy` modular vs. `wgpu` direto, ou C++ vs. Rust).
- **Gate de Decisão Go/No-Go (Semana 12):**
  - **Critério para Aprovar Micro-Engine Própria:** Metas de `P99` atingidas na máquina mínima + consenso técnico da equipe de que o pipeline de ferramentas/UI/compilação permite iterar gameplay em ciclos diários rápidos.
  - **Resultado da Fase:** Publicação das *Architecture Decision Records* definitivas (`Stack`, `Formato de Chunk`, `Modelo de Rede`, `Estratégia de Meshing`) e abertura limpa do repositório oficial de produção (`v0.1.0`), descartando qualquer código improvisado dos spikes que não atenda ao padrão arquitetural definitivo.
