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

Em primeira pessoa, quem mostra o movimento é a câmera, na [tarefa 31](https://github.com/wetriednaming/voxel/issues/31).

| Efeito | O que faz |
| :-- | :-- |
| Balanço | A câmera sobe, desce e vai de leve para os lados, no ritmo dos passos |
| Pouso | A câmera cede e volta, com mais força em queda alta |
| Visão na corrida | O campo de visão abre um pouco ao correr e volta ao parar |

### Etapa Andar: o corpo em terceira pessoa

O Arthur [adiantou o corpo](decisoes/0008-o-corpo-antes-da-etapa-mexer.md) em 30/12/2026. Ele é um boneco simples, e a aparência fica para depois. A tecla F passa dos olhos para trás, para a frente e volta, na [tarefa 62](https://github.com/wetriednaming/voxel/issues/62).

O Arthur jogou em 30/12/2026 e aprovou como versão inicial. O movimento será reformulado mais para a frente, ainda sem data.

| Movimento | O que o corpo faz |
| :-- | :-- |
| Parado | Respira, e os pés não saem do lugar |
| Andando | O calcanhar toca o chão junto com o som do passo, o joelho dobra e os ombros giram contra o quadril |
| Correndo | Pende para a frente, abre a passada, dobra os cotovelos e tira os dois pés do chão |
| De lado e de costas | As pernas viram para o caminho, e o peito continua de frente |
| Agachado | Pende o tronco e dá três passos curtos para cada som |
| No ar | Sobe os joelhos, e abre os braços na queda |
| Pouso | Dobra os joelhos, mais em queda alta |

O pé que apoia ainda escorrega. Pelas medidas da passada, ele desliza 44% do caminho no andar e 15% na corrida. As pernas são curtas para a velocidade e para o ritmo dos passos, que o Arthur já escolheu.

### Etapa Mexer: a mão

Parada, balançando com o passo, batendo e colocando bloco. As tarefas serão abertas quando a etapa começar.

## O que fica para depois

Nada desta lista está prometido. Cada item entra quando a etapa dele chegar e o básico estiver bom.

| Quando | Animação |
| :-- | :-- |
| Depois do básico da câmera | Inclinar de leve ao andar de lado |
| Depois do básico da mão | Atrasar um pouco ao girar, trocar de item e segurar cada tipo de item de um jeito |
| Depois do básico do corpo | Virar a cabeça antes do corpo e mexer-se quando está parado |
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
- **Se o jogador vê o próprio corpo ao olhar para baixo.** Em aberto, com o Arthur.
- **Como o Fresh Moves fica em movimento.** Ninguém da equipe viu o pacote rodando.
