# Sons

Os passos do jogo saem de dez gravações que duas pessoas publicaram no [Freesound](https://freesound.org): nove de botas e uma de movimento no mato alto.

Todas têm a licença [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br): qualquer pessoa pode usar, mudar e distribuir, sem pedir e sem dar crédito. O crédito está aqui porque o trabalho foi delas. A Claire conferiu a licença na página de cada gravação em 30/12/2026, e baixou os originais no mesmo dia.

## De onde vem cada som

| Arquivos | Gravação | Autor |
| :-- | :-- | :-- |
| `grama-andar`, `grama-correr` e `grama-pousar` | [Botas na grama](https://freesound.org/people/Nox_Sound/sounds/556042/) | Nox_Sound |
| `pedra-andar` | [Botas na rocha, andando](https://freesound.org/people/Nox_Sound/sounds/558472/) | Nox_Sound |
| `pedra-correr` | [Botas na rocha, correndo](https://freesound.org/people/Nox_Sound/sounds/558471/) | Nox_Sound |
| `pedra-pousar` | [Botas na rocha, pulando](https://freesound.org/people/Nox_Sound/sounds/558477/) | Nox_Sound |
| `areia-andar`, `areia-correr` e `areia-pousar` | [Botas na areia molhada](https://freesound.org/people/Nox_Sound/sounds/564893/) | Nox_Sound |
| `folha-andar` | [Movimento no mato alto](https://freesound.org/people/Nox_Sound/sounds/559082/) | Nox_Sound |
| `terra-andar` | [Botas na terra, andando](https://freesound.org/people/sturmankin/sounds/278911/) | sturmankin |
| `terra-correr` e `terra-pousar` | [Botas na terra, correndo](https://freesound.org/people/sturmankin/sounds/278931/) | sturmankin |
| `madeira-andar` | [Botas na madeira, andando](https://freesound.org/people/sturmankin/sounds/273365/) | sturmankin |
| `madeira-correr` e `madeira-pousar` | [Botas na madeira, correndo](https://freesound.org/people/sturmankin/sounds/273409/) | sturmankin |

O segundo exato de cada recorte está em [`recortar_sons.py`](../ferramentas/recortar_sons.py).

## O que mudou nos originais

- Cada passo virou um arquivo, que começa junto com a batida do pé.
- O ronco abaixo de 70 Hz saiu, e todos ficaram com a mesma força. Quem escolhe o volume é o jogo.
- **O pouso na terra e na madeira foi montado:** não havia gravação, então ele junta dois passos de corrida.
- **A folha só tem um conjunto,** que serve para andar, correr e pousar.

## Trocar um som

O arquivo precisa ser WAV, com um canal, 48 kHz e 16 bits. Trocar um muda o jogo na próxima compilação. Para pôr mais versões, mude também o número em [`lista.rs`](../src/som/lista.rs).

Som novo só entra com a origem e a licença escritas aqui.
