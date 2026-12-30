# Pesquisa

Aqui está o que cada um escreveu sobre o Voxel em 29/12/2026, antes de existir qualquer decisão. Para uma leitura curta, vá para a [comparação](comparacao.md) e para [o que decidir](decidir.md).

A câmera e o movimento têm um levantamento próprio: [como o Minecraft faz](camera-e-movimento.md). Os caminhos para construir o jogo estão em [a escolha da tecnologia](tecnologia.md). O que um shader do Minecraft ensina sobre luz está em [o estudo do BSL](iluminacao-bsl.md).

## Os originais

| Documento | Quem escreveu | Do que trata | Tamanho |
| :-- | :-- | :-- | :-- |
| [Ideia](originais/ideia-claire.md) | Claire | O que o jogo quer ser e sete perguntas em aberto | Curto |
| [Concepção](originais/concepcao-yuna.md), também em [PDF](originais/concepcao-yuna.pdf) | Yuna | Por onde começar e o que pode dar errado | Curto |
| [Sensação de jogo](originais/sensacao-de-jogo.md), também em [Word](originais/sensacao-de-jogo.docx) | Yuna | Controle, construção, combate e testes com jogadores | Médio |
| [Profundidade e longevidade](originais/profundidade-e-longevidade.md), também em [Word](originais/profundidade-e-longevidade.docx) | Yuna | Por que alguém voltaria ao mesmo mundo, com seis propostas e onze testes | Longo |
| [Engenharia](originais/engenharia-gemini.md) | Gemini | Caminhos técnicos e um plano de 12 semanas | Médio |
| [Confiabilidade](originais/confiabilidade-gemini.md) | Gemini | Como não perder nem corromper o mundo do jogador | Longo |
| [Engenharia](originais/engenharia-claire.md) | Claire | Desempenho, arquitetura e experimentos | Muito longo |
| [Medições](medicoes/README.md) | Claire | Programas e dados usados no relatório de engenharia | Código e tabelas |

O Gemini participou como consultor de fora e não faz parte da equipe.

## O que mudou ao entrar aqui

Os arquivos ganharam nomes mais claros. O texto dos autores ficou como estava, com estas exceções:

- **Gemini:** saiu a assinatura de uma organização antiga, por decisão do Arthur. Foram uma linha no texto de engenharia e seis trocas no de confiabilidade.
- **Sensação de jogo e profundidade:** os originais são os arquivos do Word. As versões em Markdown foram convertidas deles, com as 44 e as 38 notas. As páginas que os textos citam são as do Word.
- **Medições:** as três imagens viraram WebP sem perda e foram para `docs/imagens`. O guia e os links do relatório da Claire apontam para o lugar novo.

Texto original não se corrige. Erro encontrado vira uma linha na [comparação](comparacao.md), com a fonte.

## O que ainda não foi conferido

- As fontes citadas pelos autores não foram abertas de novo, com uma exceção: o estudo de profundidade. O resultado está na [comparação](comparacao.md#o-que-foi-conferido-no-estudo-de-profundidade).
- Os dois textos do Gemini citam estudos e projetos, mas não trazem nenhum link.
- Só a Claire mediu alguma coisa, em um computador só e com um mundo de teste.
