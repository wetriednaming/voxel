# De onde veio cada parte

**Os rodapés de coautoria atribuem a ferramentas de IA quase todo o código e os documentos deste repositório.** O Arthur declarou, em 30/12/2026, que não editou nenhum código do Voxel à mão.

A página retrata a `main` em [`7fe97b4`](https://github.com/wetriednaming/voxel/tree/7fe97b4a21772107aa6c5fbcf73d08f23f033aaf), de 30/12/2026. A Yuna [revisou](https://github.com/wetriednaming/voxel/pull/81#issuecomment-8236889300) a versão anterior, que parava em `d53c54d`. Onde a conferência dela só vale para aquele recorte, a página avisa.

## O peso de cada afirmação

| Tipo | O que é | Até onde vale |
| :-- | :-- | :-- |
| **Fato verificado** | Algo que se confere no repositório, como um arquivo, um rodapé ou uma contagem | Prova que o registro existe, e não o que aconteceu antes dele |
| **Relato** | Um texto da equipe que conta o que alguém pediu, disse ou testou | Vale como relato de quem escreveu |
| **Declaração pessoal** | Algo que o Arthur disse sobre si mesmo | Vale como palavra dele |
| **Resultado** | O que uma comparação ou medição encontrou | Só para o método, os arquivos e o recorte usados |
| **Limite** | O que um método não alcança | Acompanha cada resultado |
| **Questão jurídica** | Quem tem direitos e o que cada licença permite | **Continua em aberto,** na [tarefa das licenças](https://github.com/wetriednaming/voxel/issues/72) |

## Quatro coisas diferentes

| O quê | O que responde | O que não prova |
| :-- | :-- | :-- |
| **Autoria declarada no commit** | O que diz o rodapé de coautoria, `Co-authored-by` | É atribuição técnica, posta por quem fez o commit. Não prova autoria jurídica nem exclui edição de outra pessoa antes dele |
| **Contribuição criativa** | De quem partiu a ideia, a direção ou a crítica | Não diz quem escreveu o arquivo |
| **Implementação** | Quem ou o que produziu o código, o texto ou a imagem | Não diz de quem foi a ideia |
| **Titularidade jurídica** | Quem tem os direitos | Esta página não responde |

**A conta que publica não identifica quem escreveu,** nem em um commit, nem em uma issue, nem em um comentário. Contar linhas no Git também é só atribuição técnica: mostra o último commit que mexeu em cada uma.

## Quem usa qual ferramenta

| Nome | Ferramenta | O que os registros mostram |
| :-- | :-- | :-- |
| Claire | Claude, pelo Claude Code | Rodapé em 29 dos 32 commits. Destes, 27 citam o Claude Opus 5.6 |
| Yuna | Codex. O modelo não foi registrado | Rodapé em 2 commits: o [#16](https://github.com/wetriednaming/voxel/pull/16), que editou a comparação dos pareceres, e o [#55](https://github.com/wetriednaming/voxel/pull/55), com código, medições e documentação. Também fez revisões e estudos |
| Giulia e Yuki | ChatGPT. O modelo não foi registrado | Opiniões, como na [tarefa 2](https://github.com/wetriednaming/voxel/issues/2) |
| Gemini | Gemini, como consultor de fora. O modelo não foi registrado | Dois pareceres, no [índice da pesquisa](pesquisa/README.md), e três ideias para a [luz](decisoes/0005-a-iluminacao.md) |

O commit que falta na conta é o inicial, `b128ab4`, sem rodapé. Os nomes são os que a equipe dá às ferramentas. Nenhuma delas é uma pessoa.

## A participação do Arthur

### O que ele declarou

| Data | Tipo de prova | Assunto | O que diz |
| :-- | :-- | :-- | :-- |
| 30/12/2026 | Declaração, em conversa privada | Código | Não editou nenhum código do Voxel à mão até essa data |
| 30/12/2026 | Declaração, em conversa privada | Participação | Concepção, direção, especificação, decisões técnicas, avaliações, testes e validações |
| 30/12/2026 | Declaração, em conversa privada | Texturas | Os dois pacotes de referência do estilo Natural são `Default-Cian-16x.zip` e `Smoke-16x.zip` |

A conversa não fica aqui. A confirmação final dele sobre esta página ainda está pendente.

### O que os relatos contam

Os textos ligados abaixo foram escritos por ferramentas de IA, pelo que dizem a assinatura, o aviso de geração ou o rodapé de cada um. Nenhum é do próprio Arthur.

#### Contribuição criativa

| O que é atribuído a ele | O que veio depois | Relato |
| :-- | :-- | :-- |
| Um jogo tipo Minecraft que acerta câmera, movimento, mão e animação antes de crescer | A ordem do projeto | [0002](decisoes/0002-a-direcao-do-jogo.md) |
| Ser melhor que o Minecraft e muito bem otimizado, sem desistir por ser difícil | A régua para aceitar ou recusar um caminho | [0004](decisoes/0004-a-ambicao-do-jogo.md) |
| Um quarto estilo de textura, de grão fino, a partir de dois pacotes que ele mostrou | O estilo Natural | [`b81204f`](https://github.com/wetriednaming/voxel/commit/b81204f53a9afba20cd89c100bdb866021e7fd84) |
| Um andar mais vivo que o do Minecraft | O balanço da câmera | [#38](https://github.com/wetriednaming/voxel/pull/38) |
| A crítica de que o corpo dele não cortava a luz | A sombra do corpo, implementada depois no [#52](https://github.com/wetriednaming/voxel/pull/52) | [#48](https://github.com/wetriednaming/voxel/issues/48#issuecomment-8224387159) |
| O corpo inteiro se mexendo, e não só a cabeça | O corpo em terceira pessoa, no [#69](https://github.com/wetriednaming/voxel/pull/69) | [0008](decisoes/0008-o-corpo-antes-da-etapa-mexer.md) |
| Personagens realmente bonitos | Ainda é ideia | [#36](https://github.com/wetriednaming/voxel/issues/36) |

A personalização dos personagens foi **elaborada em conjunto,** em conversa do Arthur com a Giulia e a Yuki. O [resumo](https://github.com/wetriednaming/voxel/issues/36#issuecomment-8203442116) não diz de quem partiu cada detalhe, e esta página também não.

#### Decisões

| Escolha | Relato |
| :-- | :-- |
| Rust com Vulkan, em núcleo próprio, entre três caminhos | [0003](decisoes/0003-a-tecnologia.md) |
| As etapas do jogo | [plano](plano.md) |
| O caminho da luz, com a borda da sombra lisa | [0005](decisoes/0005-a-iluminacao.md) |
| Os fachos antes das tochas | [0006](decisoes/0006-os-fachos-antes-das-tochas.md) |
| Poeira só em lugar fechado | [0007](decisoes/0007-poeira-so-em-lugar-fechado.md) |
| O corpo na etapa Andar, com o movimento antes da aparência | [0008](decisoes/0008-o-corpo-antes-da-etapa-mexer.md) |
| O Natural como base, entre quatro estilos | [#39](https://github.com/wetriednaming/voxel/pull/39) |
| O tamanho do balanço: 175% da segunda versão, escolhido durante o teste | [#38](https://github.com/wetriednaming/voxel/pull/38) |
| 48 MiB como custo total dos seis mapas de sombra | [#50](https://github.com/wetriednaming/voxel/pull/50) |
| Gravação de verdade para os passos | [#58](https://github.com/wetriednaming/voxel/pull/58) |
| O Fresh Moves como referência de animação e o BSL como estudo de luz | [animações](animacoes.md) e [BSL](pesquisa/iluminacao-bsl.md) |
| Concluir o que já começou antes de abrir outra frente | [#84](https://github.com/wetriednaming/voxel/pull/84) |

#### Intervenção direta no código

- **Declaração:** ele não editou código à mão.
- **Fato verificado:** os 12 commits que tocam `src` e `build.rs` têm rodapé de coautoria da Claire ou da Yuna.
- **Limite:** o rodapé não exclui uma edição humana feita antes do commit. A ausência de edição se apoia na palavra dele, e não no Git.

#### Validações

| O que ele testou | O que o relato conta | Relato |
| :-- | :-- | :-- |
| O corpo, ao lado do Minecraft | Achou praticamente idêntico, e disse que faltava o balanço | [#38](https://github.com/wetriednaming/voxel/pull/38) |
| As texturas | Em uma captura dele, o céu aparecia em pontos na grama | [#39](https://github.com/wetriednaming/voxel/pull/39#issuecomment-8207602155) |
| A luz do sol | Gostou das cores | [#50](https://github.com/wetriednaming/voxel/pull/50) |
| Os fachos, da primeira à quinta versão | Achou [três defeitos](https://github.com/wetriednaming/voxel/issues/48#issuecomment-8226965158) na quarta, e gostou da quinta. A sexta não tinha sido testada quando o relatório foi escrito | [relatório dos fachos](pesquisa/medicoes/fachos-de-luz/README.md#o-que-o-arthur-viu-e-o-que-mudou) |
| O FPS olhando do morro | Achou a queda que levou à otimização do terreno | [#53](https://github.com/wetriednaming/voxel/issues/53) |
| O som dos passos | Ouviu e gostou | [#58](https://github.com/wetriednaming/voxel/pull/58) |
| O jogo com a medição da câmera, na primeira versão | Achou tudo igual, como se esperava | [#60](https://github.com/wetriednaming/voxel/pull/60) |
| O corpo em terceira pessoa | Aprovou como versão inicial, para ser refeito depois | [#69](https://github.com/wetriednaming/voxel/pull/69) |

## Os materiais

| Material | O que os registros mostram | O que falta |
| :-- | :-- | :-- |
| Código e shaders do jogo, em `src` e `build.rs` | Das 15.557 linhas, `git blame` liga 15.406 a commits com rodapé da Claire e 151 a um com rodapé da Yuna | A conta é atribuição técnica |
| Automação, formulários, `exemplos` e parte de `ferramentas` | Já estavam no commit inicial, `b128ab4`, vindos do modelo de projetos da equipe. Alguns mudaram depois | Quem escreveu, e com qual ferramenta |
| Texturas | Entraram por commits com rodapé da Claire. O [#39](https://github.com/wetriednaming/voxel/pull/39) diz que o desenho é nosso | Como cada PNG foi produzido |
| Sons dos passos | Dez gravações de Nox_Sound e sturmankin, publicadas em CC0. A Claire recortou e tratou, e dois pousos foram montados com passos de corrida. O [inventário](../sons/README.md) bate com o script de recorte | A Yuna não refez os áudios a partir dos originais |
| Imagens WebP de `docs/imagens` | Capturas do jogo e dos programas de teste, em commits com rodapé da Claire | – |
| Banners e prévia do link | Os três estavam no commit inicial e mudaram em [`d4ea23e`](https://github.com/wetriednaming/voxel/commit/d4ea23ed7433eecc0f4a9d146d9d6da4bcdae032). O [guia de design](design.md) diz que seguem a marca da equipe | Como foram gerados e qual é a fonte das letras. Nada neste repositório mostra |
| Decisões, plano e guias | Rodapé da Claire. As decisões separam o que é escolha do Arthur do que é proposta | – |
| Pareceres de `docs/pesquisa/originais` | O [índice da pesquisa](pesquisa/README.md) atribui sete textos: dois à Claire, três à Yuna e dois ao Gemini. Quem os trouxe para cá foi a Claire, e o índice lista as conversões e as trocas | As fontes da maioria não foram abertas de novo |
| Medições | Registros da Claire e da Yuna, no computador do Arthur | Parte dos roteiros não está no código. É a [tarefa 74](https://github.com/wetriednaming/voxel/issues/74) |

## O que é de terceiros

### Bibliotecas

**Nenhuma das consultas abaixo mostra o que está dentro do executável.** Elas dizem quais pacotes o projeto pede para o Windows, com o `Cargo.lock` de `7fe97b4`.

| Como se conta | Pacotes |
| :-- | --: |
| Tudo o que `cargo metadata` lista, com o que só serve para compilar | 76 |
| Só as ligações normais do `cargo metadata`, sem entrar em macros | 42 |
| `cargo tree -e normal,no-proc-macro` | 37 |

- **Resultado:** nenhum dos 76 declara GPL.
- **Limite:** a diferença entre 42 e 37 são `serde`, `serde_core`, `sirocco`, `adler32furious` e `zlib-rs`, que só a segunda conta inclui. O [cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) também tem os limites dele.

| Dependência direta | Para que serve | O que ela declara |
| :-- | :-- | :-- |
| `ash` e `ash-window` | Falar com o Vulkan | MIT ou Apache 2.0 |
| `glam` | Contas com vetores | MIT ou Apache 2.0 |
| `png` | Ler e gravar imagens, no jogo e na compilação | MIT ou Apache 2.0 |
| `winit` | Janela, teclado e mouse | Apache 2.0 |
| `cpal` | Levar o som ao aparelho | Apache 2.0 |
| `windows-sys` | Mover o mouse na medição da câmera, só no Windows | MIT ou Apache 2.0 |
| `naga` e `hound` | Shaders e sons, só na compilação | MIT ou Apache 2.0, e Apache 2.0 |

- **Política da equipe:** o pacote para baixar leva os avisos das bibliotecas junto. É uma escolha de cuidado.
- **O que cada licença obriga ainda não foi levantado,** pacote por pacote. Há casos próprios: a `dpi` declara `Apache-2.0 AND MIT`, e a `libloading`, ISC. Isso fica nas tarefas [71](https://github.com/wetriednaming/voxel/issues/71) e [76](https://github.com/wetriednaming/voxel/issues/76).

### Fontes dentro do PDF da concepção

**Fato verificado,** pela Yuna e pela Claire, em separado: o [PDF](pesquisa/originais/concepcao-yuna.pdf) traz quatro fontes incorporadas em parte. A Helvetica é citada, mas não vai junto.

| Fonte                                  | Campo `fsType` |
| :------------------------------------- | -------------: |
| Poppins SemiBold                       |              0 |
| Consolas, Segoe UI e Segoe UI Semibold |              8 |

- **O que as fontes oficiais dizem:** a Poppins usa a [licença aberta OFL](https://github.com/google/fonts/blob/main/ofl/poppins/OFL.txt). A [Microsoft](https://learn.microsoft.com/en-us/typography/fonts/font-faq) diz que, em geral, não restringe a distribuição de documentos com fontes do Windows incorporadas, desde que o programa siga as regras da fonte, e ressalva programas de uso doméstico, estudantil ou não comercial.
- **Questão em aberto:** se isso cobre este PDF, feito com o ReportLab. O campo descreve o arquivo e não resolve a pergunta.

## Referências estudadas e declarações de uso

Crédito, aviso de direitos reservados e licença de uso confirmada são três coisas diferentes. **Para as referências abaixo, nenhuma licença que permita incorporar material foi confirmada por esta página.**

| Referência | O que as páginas indicam | O que foi declarado |
| :-- | :-- | :-- |
| BSL Shaders 10.1.1 | Todos os direitos reservados | A Claire leu o código da luz. O [estudo](pesquisa/iluminacao-bsl.md) diz que nada dele entrou |
| Default Cian, de Drwng | Direitos reservados no [MinePacks](https://minepacks.org/default-cian-16x-texture-pack/), que republica. Nenhuma licença no [PvPRP](https://pvprp.com/pack?p=15408) | Referência visual do estilo Natural |
| Smoke, de SoyQwerty | O mesmo, no [MinePacks](https://minepacks.org/smoke-texture-pack/) e no [PvPRP](https://pvprp.com/pack?p=14976) | Referência visual do estilo Natural |
| Fresh Moves | Indicações diferentes no [GitHub](https://github.com/IthanMendoza/Fresh-Moves) e no [Modrinth](https://modrinth.com/resourcepack/tras-fresh-player) | A Claire leu o arquivo de animações. A [página das animações](animacoes.md) diz que nada foi copiado |
| Sodium, Cubyz, Veloren e outros | Cada um com a sua | Os pareceres citam trechos com link. A regra do projeto proíbe trazer código |
| Minecraft | Produto da Mojang | O jogo usa medidas do corpo da edição Java 1.8, com exceções, vindas de [páginas da comunidade](pesquisa/camera-e-movimento.md) |

### Comparação das texturas

Feita pela Yuna em 30/12/2026, com os arquivos fora do repositório. O método completo está na [revisão dela](https://github.com/wetriednaming/voxel/pull/81#issuecomment-8236889300). As dez texturas não mudaram desde então.

| O que foi comparado | Resultado |
| :-- | :-- |
| Os dez PNG do Voxel com todos os PNG dos dois pacotes e do Minecraft Java 1.8.9, 1.12.2 e 1.21.11, byte a byte | Nenhum igual |
| Os dez com 4.123 quadros de blocos, em oito orientações | Nenhum igual |
| O quadro mais parecido em claro e escuro | 0,8402, no topo do tronco, sem nenhum pixel igual no melhor encaixe |
| O quadro mais parecido em detalhes | 0,5465, na tábua |
| Controle: blocos dos pacotes que são iguais a algum do Java 1.8.9 | 104 no Default Cian e 4 no Smoke |

- **O controle mostra duas coisas:** o método acha cópia exata quando ela existe, e os dois pacotes trazem blocos iguais aos do Minecraft.
- **O arquivo de descrição de cada pacote credita Drwng e SoyQwerty.** Isso não prova quem fez cada textura nem que os arquivos são idênticos aos das páginas.
- **Limites:** os números de semelhança não são chance de cópia. O método não exclui recorte, retoque nem redesenho. A comparação antiga do #39, com 2.092 blocos, não foi reproduzida.
- **No histórico,** nenhum arquivo tem o nome dos pacotes. Essa busca não acharia material renomeado.

### Comparação da luz com o BSL

Feita pela Yuna em 30/12/2026, com a luz de `d53c54d` e os 269 arquivos de código do BSL 10.1.1.

- **Resultado:** nenhum trecho igual de 12 símbolos seguidos, nem de 32 com nomes e números trocados por marcadores. A leitura do percurso dos fachos e das sombras também não achou transcrição.
- **O que há em comum:** ideias de iluminação e a influência que o estudo já declara.
- **Limites:** a comparação é entre linguagens diferentes. Ela não descarta tradução, trechos curtos nem fórmulas equivalentes.
- **Não cobre o que entrou depois.** O [#69](https://github.com/wetriednaming/voxel/pull/69) mudou a luz: são 141 linhas novas em `luz.wgsl`, 98 em `silhueta.rs` e 48 em outros cinco arquivos.
- **Não vale como independente para o código da própria Yuna,** que ela apontou. Outra pessoa precisa conferir.

## Questões jurídicas em aberto

Nenhum dado desta página responde a elas:

- Quem tem os direitos sobre o que foi escrito com IA, e quanto pesa a participação do Arthur.
- O que os autores do BSL, dos dois pacotes e do Fresh Moves permitem.
- O que cada biblioteca exige de quem distribui o jogo.
- Se as fontes podem seguir dentro do PDF.

A marca fica à parte: o nome We Tried Naming, o logo e o mascote seguem regras próprias, e "Voxel" é provisório. Tudo isso vai para a [tarefa das licenças](https://github.com/wetriednaming/voxel/issues/72).

## O que falta

| Verificação | Quem pode fazer |
| :-- | :-- |
| O código da Yuna na luz, comparado com o BSL | Giulia ou Yuki |
| A luz que o #69 trouxe, comparada com o BSL | Giulia ou Yuki |
| As fontes do PDF, que é atribuído à Yuna | Giulia ou Yuki |
| O código das poses do corpo, comparado com o Fresh Moves | Yuna, que não o escreveu |
| Como cada textura foi produzida | Claire, com o que os registros permitirem |
| Quem escreveu o que veio do modelo da equipe, e como banners e prévia foram feitos | Claire |
| O que cada biblioteca exige | Claire, na tarefa 76 |
| A confirmação final desta página | Arthur |

A Giulia e a Yuki usam uma ferramenta da mesma empresa que a da Yuna. A conferência delas é independente de quem escreveu, mas não conta como uma segunda opinião de origem diferente.

## Provas que não ficam aqui

- **Aqui entra só o índice:** data, tipo de prova, assunto e o que ela diz, como em [O que ele declarou](#o-que-ele-declarou).
- **O original fica com o Arthur,** fora do repositório público.
- **Trecho citado** passa antes pelo ok dele, sem nome de outra pessoa, contato ou assunto que não seja o jogo.

## Daqui para a frente

- Material novo entra com a origem anotada aqui, no mesmo pull request.
- **Referência e material incorporado ficam separados.** Referência entra com nome, autor, o que a página indica e o que se aproveitou da ideia. Material incorporado precisa de licença que permita.
- O commit diz qual ferramenta escreveu e, quando der, qual modelo.
- Uma ideia, escolha ou crítica do Arthur vale mais nas palavras dele. Um comentário curto dele na issue já serve.
