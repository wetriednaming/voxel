# Comparação dos pareceres

Os autores concordam em como cuidar do mundo do jogador e discordam sobre por onde começar. Nada aqui é decisão.

Quem comparou foi a Claire, que também escreveu um dos pareceres. A Yuna, autora de três deles, vai revisar este texto.

## Uma frase de cada um

| Quem | O que defende |
| :-- | :-- |
| [Yuna, concepção](originais/concepcao-yuna.md) | Descobrir primeiro o que duas pessoas querem fazer juntas, com a base mais simples que servir. |
| [Yuna, sensação de jogo](originais/sensacao-de-jogo.md) | Começar por uma ponte: parar, mirar, colocar a peça e confiar no resultado. |
| [Yuna, profundidade](originais/profundidade-e-longevidade.md) | Testar se dá vontade de mexer na ponte depois que ela já cumpriu a função dela. |
| [Gemini, engenharia](originais/engenharia-gemini.md) | Definir o mundo e as metas, e depois testar um núcleo próprio em 12 semanas. |
| [Gemini, confiabilidade](originais/confiabilidade-gemini.md) | Preparar o jogo para ser testado desde o primeiro dia, para nunca perder um mundo. |
| [Claire](originais/engenharia-claire.md) | Medir antes de prometer, com núcleo próprio sobre bibliotecas prontas. |

## Onde concordam

| Ponto | Quem defende |
| :-- | :-- |
| Não criar uma engine de uso geral | Yuna, Gemini e Claire |
| O servidor decide o que acontece no mundo, até quando se joga sozinho | Yuna, Gemini e Claire |
| Mods começam por arquivos de dados, e código de terceiros vem depois e isolado | Yuna, Gemini e Claire |
| Medir as travadas, e não só a média de quadros por segundo | Todos |
| Linguagem e engine se escolhem com teste, e não no papel | Yuna, Gemini e Claire |
| Proteger a construção do jogador é prioridade, mesmo com queda de energia | Yuna, Gemini e Claire |

Os estudos de sensação de jogo e de profundidade não escolhem engine nem linguagem. Nesses pontos, a posição da Yuna vem do parecer de concepção.

Concordar também não prova que está certo. Os autores são IAs e podem ter aprendido com as mesmas fontes.

## Onde discordam

### Por onde começar

- **Pela experiência:** a Yuna, nos três textos dela. Todos usam o mesmo exemplo, a ponte, e isso conta como uma opinião só.
- **Pela técnica:** o Gemini e a Claire. O Gemini pede, antes disso, que alguém diga o que torna o jogo original.

**Leitura da Claire:** a experiência vem primeiro. Os testes técnicos respondem se dá para fazer, e não se vale a pena jogar.

### Quando entra a segunda pessoa

Aqui a diferença é entre os textos da própria Yuna.

- **Concepção:** o primeiro investimento é descobrir o que os jogadores querem fazer juntos.
- **Sensação de jogo:** a primeira rodada leva a mesma tarefa para duas pessoas.
- **Profundidade:** o primeiro protótipo usa testes individuais. O de dupla, V8, fica para a fase madura, mas pode ser adiantado se a proposta depender dele.

**Leitura da Claire:** dá para juntar tudo em um teste só, o vale com a ponte e a chuva, jogado em dupla desde o começo.

### Em cima do que construir

| Quem | Primeira opção | Quando mudaria |
| :-- | :-- | :-- |
| Yuna | Luanti, se a ideia couber nele. Se não, Godot com núcleo próprio | Se uma função essencial não couber ou faltar desempenho medido |
| Gemini | Núcleo próprio com bibliotecas, em Rust ou C++. Pede para não descartar C# | Se os testes mostrarem trabalho demais para pouco avanço |
| Claire | Núcleo próprio com bibliotecas, em Rust e Vulkan | Se uma engine pronta cumprir a meta de estabilidade |

A diferença é menor do que parece. Um teste da ponte pode nascer em uma base pronta e ser jogado fora depois.

### Juntar faces vizinhas dos blocos

- **Gemini:** a técnica reduz de 60% a 90% das faces. O mesmo texto conta por que o Sodium não a usa e pede um teste.
- **Claire:** mediu 20% menos faces, com 50% mais tempo para montar a malha. Foi um mundo de teste, com luz e sombra de canto.

Os números não se contradizem, porque as condições mudam. Com luz e sombra, menos faces são iguais, e menos delas se juntam.

### Quanto tempo leva

- **Yuna:** anos, e sem data, porque ninguém disse quantas horas a equipe tem.
- **Gemini:** de 4 a 7 anos para tudo, supondo de 2 a 12 engenheiros. É hipótese dele, e a conta não aparece.
- **Claire:** anos, pelo exemplo da Vintage Story.

## O que se repete nos experimentos

São 42 experimentos numerados. Três documentos usam a letra E, então diga de quem é: `Claire E5`, `Gemini E5` ou `Sensação E5`. O estudo de profundidade usa V, de V1 a V11.

| Assunto | Yuna, concepção | Yuna, sensação | Yuna, profundidade | Gemini | Claire |
| :-- | :-- | :-- | :-- | :-- | :-- |
| Criar uma ponte e reaproveitar a ideia | Criar em dupla | E1, E4 e E10 | V1, V2 e V6 | — | — |
| Viajar sem travar | Viajar e editar | E9 | — | B1 | E8 |
| Duas pessoas no mesmo bloco | Falhar e recuperar | E9 | — | E5 | — |
| Ver a mudança logo depois do clique | Viajar e editar | — | — | B3 | E7 |
| Queda no meio do salvamento | Falhar e recuperar | — | — | E3 | E11 |
| Montar a malha e a luz | — | — | — | E1, B2 e B3 | E5 |
| Isolar mods | Falhar e recuperar, só o mod ausente | — | V10, só o mod ausente | E6 | E13 |
| Voltar ao mundo dias depois | — | E10 | V11 | — | — |

Os B1 a B5 são cenas de teste do Gemini e não entram na conta dos 42. Nenhum desses experimentos foi autorizado.

## O que foi conferido no estudo de profundidade

Quem conferiu foi a Claire, em 29/12/2026.

- **Fontes:** são 44. Ela abriu 41, leu só o resumo de duas e não confirmou uma, a dos 88 estudantes (nota 6). Procurou os números principais, e não cada frase. Os que achou batem com o texto.
- **Erro:** o sumário diz "em laboratório" sobre o estudo da nota 3. Ele foi [feito pela internet](https://research.vu.nl/ws/portalfiles/portal/1237378/Burgers%20Eden%20van%20Engelenburg%20Buningh%20%282015%29.pdf), como o método informa.

### Dúvidas para a Yuna

1. A dupla deixou de ser o centro ou só entra depois?
2. O V1 tem cinco grupos, e o estudo pede de seis a oito pessoas "por comparação simples". Isso é por grupo ou no total?
3. No exemplo da seção 32, a margem é de 11 pontos para cada lado. Isso pede perto de 160 pessoas por grupo, se metade delas acertar. Qual decisão dá para tomar com muito menos gente?
4. No exemplo do carrinho, a pista pronta ganha da caminhada a partir de duas cargas: 50 segundos contra 80. A pé só compensa com uma. Como evitar que a pista vire a resposta para tudo?
5. A seção 7 mostra que Vintage Story já usa a forma do espaço para conservar comida. O que faria a regra da chuva ser do Voxel?

## O que ninguém respondeu

- O que faz alguém escolher este jogo, e não outro de blocos.
- Para quem ele é.
- Qual é o computador mais fraco que precisa rodar o jogo.
- Quantas horas por semana existem de verdade para este projeto.

Essas perguntas estão em [o que decidir](decidir.md).
