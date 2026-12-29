# Medições do relatório técnico

Estes programas geraram os números do [relatório de engenharia da Claire](../originais/engenharia-claire.md#apêndice-a-minhas-medições).

Programas pequenos, feitos em 29/12/2026 só para comparar ideias. Não são base para o jogo e podem ser descartados.

- `codigo/cpu`: mundo de teste, formas de guardar chunks, malha, threads e custo de chamadas (C#).
- `codigo/gpu`: desenho do terreno em OpenGL 4.6 (C#, só Windows). Usa o mundo e a malha da pasta `cpu`.
- `codigo/disco`: compressão e gravação (Node.js).
- `dados`: resultados brutos, separados por ponto e vírgula, com ponto decimal.
- Imagens: três quadros gerados pelo teste de GPU, para conferir que o desenho está certo. [No chão, com sombra](../../imagens/medicao-chao-com-sombra.webp), [do alto, com sombra](../../imagens/medicao-alto-com-sombra.webp) e [do alto, sem sombra](../../imagens/medicao-alto-sem-sombra.webp).

## O que precisa ter instalado

- .NET 10
- Node.js 24 (traz SQLite e zstd embutidos)
- Para o teste de GPU: Windows e uma placa com OpenGL 4.6

## Como rodar

Abra o terminal nesta pasta. O segundo argumento é a pasta onde o resultado será salvo.

Testes de CPU. Os modos são `mundo`, `geracao`, `ffi`, `repr`, `malha` e `threads`:

```powershell
dotnet run -c Release --project codigo/cpu -- malha saida
```

Teste de GPU. Os argumentos são a pasta, que já precisa existir, os raios em pedaços de 256 blocos, um filtro de casos (vazio para todos, letras como `EGHI`, ou `ritmo`) e a altura extra da câmera em blocos:

```powershell
dotnet run -c Release --project codigo/gpu -- saida "1,3" "" 60
```

Compressão e gravação. O modo `dump` grava antes os chunks que os dois usam, cerca de 120 MB:

```powershell
dotnet run -c Release --project codigo/cpu -- dump saida
```

```powershell
node codigo/disco/compressao.mjs saida
```

```powershell
node codigo/disco/gravacao.mjs saida saida/tmp
```

## Cuidados ao comparar

- O cabeçalho dos arquivos mostra o tempo de geração com todas as threads. Para saber o custo por thread, use o modo `geracao`.
- Feche outros programas e desligue sobreposições.
- Rode cada teste pelo menos duas vezes e compare.
- Os números só valem entre si, na mesma máquina e no mesmo dia. Não comparam linguagens nem APIs gráficas.
- Não inclui céu, água, entidades, interface nem exibição na tela.
