# Jogo voxel: a ideia e o que falta decidir

29 de dezembro de 2026

O Arthur quer que a We Tried Naming (WTN) faça o próprio jogo de mundo de blocos. Quase nada está decidido, e isso é de propósito: este documento existe para a Giulia e a Yuki pensarem com ele, com calma.

Quem escreveu foi a Claire, com o que o Arthur contou e o que ela pesquisou. As preferências dela ficaram de fora, para não puxar a resposta de ninguém.

## A ideia

É um sandbox de blocos, inspirado no gênero que o Minecraft popularizou, com código, conteúdo e visual próprios. Na visão do Arthur, o jogo tem:

- mundos extensos, com geração procedural;
- mineração, construção, exploração e sobrevivência;
- sistema de chunks, com carregamento dinâmico;
- iluminação, física e simulação de mundo;
- modos criativo e sobrevivência;
- multiplayer;
- suporte nativo a mods.

O principal diferencial seria a qualidade técnica: desempenho, estabilidade, escalabilidade e uma arquitetura organizada.

## O que está certo e o que está aberto

Só quatro coisas estão certas: pesquisar vem antes de programar; código, conteúdo e visual são próprios; o Untitled está pausado desde 29/12/2026, para abrir lugar a este projeto; e não há pressa.

Continuam abertos:

- o nome;
- o que fica no centro do jogo;
- para quem ele é;
- a menor versão que já valeria a pena jogar;
- os objetivos que vamos medir;
- usar uma engine pronta ou fazer uma própria;
- a linguagem;
- o prazo;
- o que faria a equipe parar.

Quem decide é o Arthur, no tempo dele. As respostas ajudam a pensar e não precisam fechar nada agora.

## O centro do jogo

O centro é a ideia que faz alguém escolher este jogo, e não outro de blocos. É ela que desempata quando duas escolhas brigam. O Arthur ainda não sabe qual é e, por ele, teria tudo.

Há três ideias na mesa, aqui em ordem alfabética. Elas nasceram como exemplos da Claire, então podem mudar, cair ou ganhar companhia.

| Ideia | O que o jogador vê | O que ela exige por dentro | Quem já faz algo parecido |
| --- | --- | --- | --- |
| **Horizonte enorme** | Montanhas muito longe, aonde dá para ir andando | Versões simplificadas do terreno distante | [Cubyz](https://github.com/PixelGuys/Cubyz) e o mod [Distant Horizons](https://modrinth.com/mod/distanthorizons), do Minecraft |
| **Luz como regra** | A cor da luz muda o mundo: planta cresce, porta abre, ponte aparece | O servidor também calcula a luz, e não só a placa de vídeo | Luz colorida existe na [Vintage Story](https://github.com/anegostudios/vsapi) e em [um mod do Minecraft](https://modrinth.com/mod/colored-light). Valendo como regra, não apareceu em duas buscas |
| **Mundo vivo** | Água que escorre, fogo que se espalha, construção que desaba | Muita conta a cada instante, com o mesmo resultado para todos os jogadores | [7 Days to Die](https://en.wikipedia.org/wiki/7_Days_to_Die) e [Teardown](https://en.wikipedia.org/wiki/Teardown_%28video_game%29), na parte de destruir |

As três podem viver no mesmo jogo, mas uma pesa na outra. Esta é uma leitura técnica, ainda sem teste:

- **Horizonte com mundo vivo:** quanto mais longe se vê, mais mundo precisa mudar na tela quando algo desaba.
- **Luz com mundo vivo:** cada parede que cai muda a luz, e ela precisa ser refeita.
- **Horizonte com luz:** quase não brigam, porque a luz de longe pode ser só aparência.

Se a resposta for “tudo”, a pergunta passa a ser a ordem: o que vem primeiro, e o que dá para acrescentar depois sem refazer o jogo.

## O que já existe

Seis projetos servem de referência, e cada um ensina uma coisa diferente. Luanti, Sodium e Veloren já estavam na lista do Arthur, e os outros três entraram na pesquisa.

| Projeto | O que é | O que ensina |
| --- | --- | --- |
| [Cubyz](https://github.com/PixelGuys/Cubyz) | Sandbox de blocos aberto, feito em Zig | Como mostrar terreno muito distante |
| [Hytale](https://hytale.com/news/2025/11/hytale-is-saved) | Aventura em blocos, em acesso antecipado desde 13/01/2026 | O preço de trocar de engine no meio do caminho |
| [Luanti](https://github.com/luanti-org/luanti) | Plataforma aberta para criar jogos de blocos | O motor pode ficar separado do jogo, e o jogo inteiro pode vir em mods |
| [Sodium](https://modrinth.com/mod/sodium) | Mod que deixa o Minecraft mais rápido | Muita gente quer desempenho: são 271 milhões de downloads |
| [Veloren](https://gitlab.com/veloren/veloren) | RPG de blocos aberto, com multiplayer | Um jogo grande do gênero feito em Rust |
| [Vintage Story](https://www.vintagestory.at/presskit.html/) | Jogo de sobrevivência com engine própria, em C# | O [modo sobrevivência](https://github.com/anegostudios/vssurvivalmod) é, ele mesmo, um mod |

Estudar as ideias de todos é livre. Copiar código obriga a seguir a licença: Cubyz e Veloren são GPL 3.0, e Luanti é LGPL 2.1. A do Sodium [proíbe uso em produto concorrente](https://github.com/CaffeineMC/sodium/blob/dev/LICENSE.md).

## Caminhos para construir

Há quatro caminhos, do mais pronto ao mais feito à mão. A escolha depende do que ficar no centro do jogo, então ela pode esperar.

| Caminho | O que se ganha | O que custa |
| --- | --- | --- |
| Um jogo em cima do Luanti | Multiplayer, mods e mundo gerado já prontos | O desempenho depende de um motor mantido por outra equipe |
| [Godot](https://godotengine.org) com um [módulo de blocos](https://github.com/Zylann/godot_voxel) | Editor, menus, som e exportação já prontos | A memória dos blocos depende do módulo, e o multiplayer dele [ainda é experimental](https://voxel-tools.readthedocs.io/en/latest/multiplayer/) |
| Núcleo próprio, com bibliotecas em volta | Controle sobre os blocos e o desempenho. Janela, som, física e rede vêm das bibliotecas | Tempo para montar e ligar as partes |
| Engine do zero | Controle total e muito aprendizado | O maior esforço dos quatro |

Se houver código próprio, há três linguagens na conversa. O Arthur citou Rust e C++, e C# entrou por ser a da Vintage Story. Os repositórios da WTN ainda não têm nada em nenhuma das três.

## O que pode dar errado

O maior risco é o tamanho do projeto. Os outros quatro são mais fáceis de evitar no começo do que de consertar depois.

- **O tamanho.** A visão descreve um jogo completo, e isso leva anos. A Vintage Story [está à venda desde 2016](https://en.wikipedia.org/wiki/Vintage_Story), tinha [23 pessoas](https://www.vintagestory.at/presskit.html/) em 2025 e continua em acesso antecipado.
- **A engine andar longe do jogo.** A Hytale passou [cerca de três anos](https://hytale.com/news/2025/11/hytale-is-saved) em uma engine nova. Foi [cancelada em 2025](https://en.wikipedia.org/wiki/Hytale) e voltou com a antiga, que já dava para jogar.
- **Multiplayer e mods ficarem para depois.** Em 2012, o Minecraft [refez o modo de um jogador](https://www.engadget.com/2012/07/05/minecraft-1-3-to-merge-single-and-multiplayer-coming-august-1/) em cima do multiplayer, para abrir caminho aos mods.
- **Travadas escondidas.** Um jogo pode ter média de 60 quadros por segundo e mesmo assim travar toda vez que carrega um pedaço do mundo.
- **Mods de desconhecidos.** Em 2023, um [vírus](https://github.com/fractureiser-investigation/fractureiser) se espalhou por mods do Minecraft.

## Perguntas para a Giulia e a Yuki

Respondam as que quiserem, na ordem que quiserem, e cada uma por si. Discordar deste documento também ajuda.

1. O que faria vocês voltarem a esse mundo no dia seguinte?
2. Horizonte, luz e mundo vivo: o que vem primeiro e o que pode esperar? Falta uma quarta ideia?
3. Para quem é este jogo: para o Arthur e quem jogar com ele, ou para o público?
4. Qual é a menor versão que já seria divertida?
5. O que “sobrevivência” quer dizer aqui? Precisa ter fome e monstros?
6. Que cara esse mundo tem, para ninguém confundir com o Minecraft?
7. O que faria vocês largarem a ideia?

## O que ainda não foi verificado

- **Desempenho:** nenhum jogo da lista foi medido, e nenhuma das três ideias foi testada.
- **Luz como regra:** a busca por um jogo assim foi curta, com duas pesquisas em 29/12/2026.
- **Licenças:** quem leu foi a Claire, e não um advogado.
- **Máquina mínima:** falta um computador simples para medir. O do Arthur é bom demais para servir de mínimo.
