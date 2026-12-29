# Comparação dos pareceres

O Arthur [decidiu](../decisoes/0002-a-direcao-do-jogo.md) que câmera, movimento, mão e animação em primeira pessoa vêm antes do tamanho do mundo. Dos seis pareceres, só o de sensação de jogo descreve os quatro juntos.

A Claire fez a comparação e a Yuna conferiu as propostas nos originais. As duas também escreveram pareceres. As sugestões abaixo continuam em aberto.

## Como é jogar em primeira pessoa?

Imagine correr por uma ponte estreita, soltar o comando na borda, virar e acertar um bloco. O corpo ainda pode estar freando quando a pessoa já quer olhar para trás.

As seções 2 a 4 do [estudo de sensação de jogo](originais/sensacao-de-jogo.md) da Yuna acompanham esse gesto.

- **Câmera.** Começar com a imagem estável. Girar livremente enquanto o corpo freia. Suavizar a passagem pelo degrau sem atrasar o giro. Permitir desligar o balanço, o tremor e a mudança do campo de visão na corrida.
- **Movimento.** Medir quanto o corpo anda depois que a pessoa solta o comando. Distinguir um freio que demora a entrar de um freio fraco. Ver se dá para saltar na borda e deslizar pela parede sem perder a direção.
- **Mão.** Dar peso ao contato com um gesto curto da ferramenta e um som próprio do material. Manter a mira livre no impacto e permitir desligar a oscilação da ferramenta.
- **Animação.** Mostrar a preparação, o contato e a recuperação do golpe. Se a mão já voltou à posição de ataque, mas o próximo golpe ainda não sai, a animação engana.

**O que os outros cinco acrescentam?** Nenhum deles descreve como animar a mão em primeira pessoa.

| Parecer | Câmera e movimento |
| :-- | :-- |
| [Claire, engenharia](originais/engenharia-claire.md), seções 3.7, 8.4, 8.8 e 9.6 | Ler o mouse logo antes de montar a câmera. Mover o personagem na hora, resolver colisões um eixo por vez e refazer os passos se o servidor corrigir a posição. |
| [Gemini, engenharia](originais/engenharia-gemini.md), seções 3.3 e 4.3 | Calcular posições em relação à câmera para evitar tremor longe da origem. Verificar colisões ao longo do deslocamento para o personagem não tropeçar na emenda de dois blocos planos. |
| [Gemini, confiabilidade](originais/confiabilidade-gemini.md), seções 2, 4 e 6 | Procurar tremores longe da origem e falhas de imagem em giros rápidos. Se o jogador pisou num bloco que o servidor recusou, refazer o movimento sem aquele apoio. |
| [Yuna, concepção](originais/concepcao-yuna.md) | Manter a câmera igual ao comparar alternativas. Verificar se o chão já sustenta o jogador na chegada e durante uma edição. |
| [Yuna, profundidade](originais/profundidade-e-longevidade.md), V1 e V10 | Verifica se a pessoa reaproveita o que aprendeu na travessia e se o caminho continua transitável ao reabrir o mundo. Não propõe ajustes de câmera ou de movimento. |

**O que ainda falta.** Os textos dão pistas para reconhecer um golpe bom. Ainda não descrevem como a mão acompanha cada passo, a corrida e o pouso. Também não escolhem uma distância de parada. Os 80 e 160 milissegundos de Sensação E1 são alternativas para comparar.

## Onde concordam

A Yuna em concepção, o Gemini em engenharia e a Claire em engenharia concordam nos cinco primeiros pontos. No último, a proposta do Gemini vem de [confiabilidade](originais/confiabilidade-gemini.md), seção 5 e Gemini E3.

| Ponto em comum | Até onde vai o acordo |
| :-- | :-- |
| Evitar uma engine de uso geral feita pela equipe | A diferença é quanto aproveitar de uma base pronta. |
| O servidor decide o resultado, inclusive no modo solo | O jogador pode ver uma resposta antes da confirmação. Ver a peça e poder pisar nela são coisas diferentes. |
| Começar os mods com arquivos de dados | Se vier código de terceiros, ele roda isolado. A Yuna anteciparia um teste se programar fosse parte da diversão. |
| Medir as travadas além da média de quadros por segundo | Sensação de jogo, seção 5.1, acrescenta as sequências de quadros lentos e as correções de posição. |
| Pôr as opções técnicas à prova | A Yuna também pesa quem vai manter o código. O Gemini e a Claire já indicam candidatos para os testes. |
| Recuperar o mundo e o inventário juntos após uma queda | A Yuna separa o que o servidor aceitou do que já gravou. Claire E11 tolera até cinco segundos de perda, sem corrupção ou duplicação. Gemini E3 exige preservar as gravações já confirmadas. |

## Onde discordam

### Uma parede recém-erguida segura o golpe?

A parede ficou pronta antes de a lâmina chegar. Na tela de quem atacou, a passagem ainda estava aberta.

- **Yuna, sensação de jogo, seção 4.2 e Sensação E7.** Para um golpe com trajetória, começaria pelo instante do contato. A lâmina bate na parede. O ensaio compara as duas regras.
- **Claire, engenharia, seções 9.6 e 9.7.** Propõe voltar até o que o atacante via, com um limite de tempo. Se a parede também voltar a esse instante, o golpe pode passar. O parecer não especifica como tratar essa parede.

A diferença importa para quem acabou de se proteger. A animação pode mostrar o impacto com clareza e, ainda assim, uma das pessoas achar o resultado injusto.

### Com que frequência o jogo atualiza o movimento?

O Gemini propõe de 20 a 30 atualizações por segundo no segundo protótipo de engenharia (seção 8). A Claire propõe 60 para movimento e combate e 20 para blocos (seção 8.4). São propostas para etapas diferentes. Nenhuma dessas frequências determina sozinha o tempo entre mover o mouse e ver o giro na tela.

### Por onde começar

- **Yuna.** Os três textos usam a ponte para perguntas diferentes. Em concepção, vale a pena criar algo juntos? Em sensação, consigo parar, virar e pôr a peça onde quis? Em profundidade, quero mexer na obra depois de pronta?
- **Gemini.** Engenharia pede a ideia original, as regras do mundo e as metas antes de testar o núcleo. Confiabilidade pede que seja possível reproduzir falhas desde o começo.
- **Claire.** A lista de engenharia começa por medições (seção 15.4), mas ela também sugere testar a diversão numa base pronta e ter algo jogável a cada etapa do núcleo (seção 6.1).

### Quando entra a segunda pessoa

- **Concepção.** A primeira pergunta já é sobre criar em dupla.
- **Sensação de jogo, seção 8.** Primeiro acertar a edição local. Na mesma rodada, levar a tarefa para duas pessoas. Só depois aumentar a carga.
- **Profundidade.** O primeiro vale usa V1, V2 e parte de V10. Em V8, duas pessoas se revezam na mesma cópia, sem rede. Esse ensaio pode sair da fase madura e vir antes se a ideia depender dele.

A Claire sugeriu juntar ponte, chuva e dupla desde o início. Essa proposta é anterior à decisão 0002.

### Em cima do que construir

| Quem | Proposta original | O que mudaria o caminho |
| :-- | :-- | :-- |
| Yuna, concepção | A base mais simples que servir. Luanti se a ideia couber. Se precisar de cliente próprio, investigar uma engine pronta como Godot com núcleo próprio. | Uma função essencial inviável ou ganho medido que justifique o custo de manutenção. |
| Gemini, engenharia, seções 2, 3 e 8 | Núcleo próprio com bibliotecas, em Rust ou C++. Considerar C# se criar conteúdo e mods depressa pesar mais. | Comparar outra opção se o trabalho ficar lento. Para seguir, atingir as metas na máquina mínima e conseguir testar mudanças no jogo diariamente. |
| Claire, engenharia, seção 1 | Núcleo próprio com bibliotecas, em Rust e Vulkan. | Reconsiderar uma engine pronta se passar em Claire E8 sem alterar o renderizador dela. Linguagem e API gráfica têm testes separados. |

### Juntar faces vizinhas dos blocos

- **Gemini, engenharia, seções 3.4 e 8.** Cita uma redução de 60% a 90% no número de faces, discute limitações e propõe comparar as duas técnicas. Não apresenta uma medição do Voxel para essa faixa.
- **Claire, engenharia, seção 7.8.** Com luz e sombra de canto, a contagem caiu de 2.134 para 1.706 faces por região e o tempo de montagem subiu de 129 para 194 microssegundos. São cerca de 20% menos faces e 50% mais tempo em um mundo de teste. Ela começaria sem juntar faces perto do jogador.

Sem a mesma cena e as mesmas regras de iluminação, não dá para comparar os percentuais diretamente.

### Quanto tempo leva

- **Yuna, concepção.** Anos para a proposta completa. Faltam dedicação, orçamento e experiência da equipe para estimar uma data.
- **Gemini, engenharia, seção 1.3.** Estima de 4 a 7 anos para os sete pilares chegarem à maturidade comercial, supondo de 2 a 12 engenheiros. Não mostra a conta.
- **Claire.** A previsão de anos com o exemplo de Vintage Story vem do [texto da ideia](originais/ideia-claire.md). O jogo continua sem data.

## O que se repete nos experimentos

São 42 experimentos numerados. A tabela mostra uma seleção. Três documentos usam a letra E, então diga de quem é: `Claire E5`, `Gemini E5` ou `Sensação E5`. O estudo de profundidade usa V, de V1 a V11.

| Assunto | Yuna, concepção | Yuna, sensação | Yuna, profundidade | Gemini | Claire |
| :-- | :-- | :-- | :-- | :-- | :-- |
| Parar, saltar e mirar | — | E1, E2 e E3 | — | — | — |
| Ler o contato e o ritmo dos golpes | — | E5 e E8 | — | — | — |
| Construir ou retomar uma ponte | Criar em dupla | E4 | V1 e V2 | — | — |
| Viajar sem travar | Viajar e editar | E9 | — | B1 | E8 |
| Duas pessoas no mesmo bloco | Falhar e recuperar | E9 | — | E5 | — |
| Medir a resposta ao comando | Viajar e editar | E2 (giro) | — | — | E7 |
| Queda no meio do salvamento | Falhar e recuperar | — | — | E3 | E11 |
| Montar a malha ou atualizar a luz | — | — | — | E1, B2 e B3 | E5 |
| Reabrir sem um pacote | Falhar e recuperar | — | V10 | — | — |
| Isolar código de mods | — | — | — | E6 | E13 |
| Voltar ao mundo dias depois | — | E10 | V11 | — | — |

Os B1 a B5 são cenas de teste do Gemini e não entram na conta dos 42. Nenhum desses experimentos foi autorizado.

## O que foi conferido no estudo de profundidade

Quem conferiu foi a Claire, em 29/12/2026.

- **Fontes:** são 44. Ela abriu 41, leu só o resumo de duas e não confirmou uma, a dos 88 estudantes (nota 6). Procurou os números principais, e não cada frase. Os que achou batem com o texto.
- **Erro:** o sumário diz "em laboratório" sobre o estudo da nota 3. Ele foi [feito pela internet](https://research.vu.nl/ws/portalfiles/portal/1237378/Burgers%20Eden%20van%20Engelenburg%20Buningh%20%282015%29.pdf), como o método informa.

### Dúvidas para a Yuna

Estas três dúvidas ficam para outra rodada.

1. A dupla deixou de ser o centro ou só entra depois?
2. No exemplo do carrinho, a pista pronta ganha da caminhada a partir de duas cargas: 50 segundos contra 80. A pé só compensa com uma. Como evitar que a pista vire a resposta para tudo?
3. A seção 7 mostra que Vintage Story já usa a forma do espaço para conservar comida. O que faria a regra da chuva ser do Voxel?

## O que continua em aberto

[O que decidir](decidir.md) reúne as quatro perguntas que restam. Também falta saber quantas horas por semana a equipe quer dedicar ao jogo.
