# As animações

Começamos pelo básico. O resto fica anotado aqui, para entrar quando o básico estiver bom.

O Arthur aprovou esta ordem em 29/12/2026. Ele acha o andar padrão do Minecraft sem graça, então igualar o Minecraft não basta.

## As regras

1. **A animação só mostra.** Ela nunca muda a mira, a velocidade nem a altura do pulo, e nunca prende o jogador.
2. **O passo segue a distância andada, e não o relógio.** Quem empurra uma parede não anda no lugar.
3. **Um movimento passa para o outro com suavidade.** O comando responde na hora, e só a aparência leva um instante para acompanhar.
4. **Cada efeito da câmera tem o próprio ajuste, até zero.** Balanço enjoa algumas pessoas.
5. **Tudo é nosso.** Nenhum arquivo, fórmula ou número de outro pacote entra no jogo.

## O básico

### Etapa Andar: o que se sente em primeira pessoa

O corpo ainda não aparece. Quem mostra o movimento é a câmera, na [tarefa 31](https://github.com/wetriednaming/voxel/issues/31).

| Efeito | O que faz |
| :-- | :-- |
| Balanço | A câmera sobe, desce e vai de leve para os lados, no ritmo dos passos |
| Pouso | A câmera cede e volta, com mais força em queda alta |
| Visão na corrida | O campo de visão abre um pouco ao correr e volta ao parar |

### Etapa Mexer: a mão e o corpo

| Parte  | O que entra                                               |
| :----- | :-------------------------------------------------------- |
| Mão    | Parada, balançando com o passo, batendo e colocando bloco |
| Corpo  | Parado, andando, correndo, agachado e no ar               |
| Câmera | Terceira pessoa, para ver o corpo                         |

As tarefas da etapa Mexer serão abertas quando ela começar.

## O que fica para depois

Nada desta lista está prometido. Cada item entra quando a etapa dele chegar e o básico estiver bom.

| Quando | Animação |
| :-- | :-- |
| Depois do básico da câmera | Inclinar de leve ao andar de lado |
| Depois do básico da mão | Atrasar um pouco ao girar, trocar de item e segurar cada tipo de item de um jeito |
| Depois do básico do corpo | Andar de costas e de lado, subir, cair e pousar com poses próprias, virar a cabeça antes do corpo, mexer-se quando está parado |
| Quando existir água e escada | Nadar, boiar, andar na parte rasa e escalar |
| Etapa Sobreviver | Comer, beber, levar dano, dormir e usar ferramenta |
| Etapa Juntos | Gestos para os amigos e detalhes do rosto |

## O que aprender com o Fresh Moves

O [Fresh Moves](https://modrinth.com/resourcepack/tras-fresh-player) é a referência que o Arthur escolheu. A Claire leu o [arquivo das animações do jogador](https://github.com/IthanMendoza/Fresh-Moves/blob/main/assets/minecraft/optifine/cem/player.jem) em 29/12/2026, sem rodar o pacote.

| O que ele faz | Por que parece vivo |
| :-- | :-- |
| O corpo sobe e desce duas vezes a cada ciclo das pernas | Cada pé que apoia mexe o corpo inteiro |
| O tronco gira de leve com a passada, e os braços vão junto | As partes parecem ligadas, e não coladas em um bloco |
| Os pés levantam do chão, além de ir para a frente e para trás | A perna dá um passo, em vez de balançar como um pêndulo |
| Correr inclina o tronco para a frente e abre mais a passada | Correr não é só andar mais rápido |
| Parado, o corpo respira | Ninguém fica congelado |
| Cada jogador respira em um tempo diferente | Um grupo parado não se mexe em coro |
| A força de tudo cresce com a velocidade | Começar a andar não dá um salto na pose |

**Onde dá para fazer melhor:**

- **No ar:** o arquivo não traz uma pose própria para subir, cair ou pousar.
- **De andar para correr:** a corrida entra por uma chave de liga e desliga. Pela leitura, a pose pode mudar de repente.
- **Em primeira pessoa:** o arquivo deixa a mão como ela já era. Para a mão, ele quase não ajuda.

**Sobre a licença:** o GitHub mostra domínio público (CC0), e o Modrinth aponta para uma licença que proíbe uso comercial (CC BY-NC-SA). Como nada é copiado, isso não nos afeta.

## O que ainda não sabemos

- **O tamanho de cada efeito.** Só dá para acertar jogando. O Arthur decide na tarefa de [afinar o controle](https://github.com/wetriednaming/voxel/issues/26).
- **Se o jogador vê o próprio corpo ao olhar para baixo.** O Arthur decide na etapa Mexer.
- **Como o Fresh Moves fica em movimento.** Ninguém da equipe viu o pacote rodando.
