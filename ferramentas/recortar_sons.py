"""Recorta os sons dos passos das gravações originais, que não ficam no repositório.

Só é preciso para trocar ou refazer um som. Baixe as gravações listadas em `sons/README.md` e rode:

    pip install numpy scipy
    python3 ferramentas/recortar_sons.py pasta-das-gravacoes
"""

import sys
from pathlib import Path

import numpy as np
from scipy import signal
from scipy.io import wavfile

TAXA = 48_000
DESTINO = Path(__file__).parent.parent / "sons"

# O número da gravação no Freesound, quanto dura cada recorte e o segundo da batida de cada um.
RECORTES = {
    "grama-andar": (556042, 0.42, [0.03, 1.115, 8.58, 12.49, 16.86]),
    "grama-correr": (556042, 0.32, [24.77, 27.935, 29.245, 29.625, 30.05]),
    "grama-pousar": (556042, 0.45, [35.265, 38.44, 41.445, 43.24]),
    "terra-andar": (278911, 0.42, [3.23, 4.065, 5.81, 6.695, 30.205]),
    "terra-correr": (278931, 0.30, [10.73, 11.555, 13.115, 13.915, 17.055]),
    "pedra-andar": (558472, 0.42, [4.73, 9.295, 11.265, 13.205, 18.025]),
    "pedra-correr": (558471, 0.32, [2.625, 7.895, 11.8, 14.85, 17.85]),
    "pedra-pousar": (558477, 0.45, [0.47, 2.0, 6.525, 7.885]),
    "areia-andar": (564893, 0.42, [3.445, 5.8, 15.155, 21.8, 24.07]),
    "areia-correr": (564893, 0.32, [28.45, 28.845, 30.425, 31.225, 34.415]),
    "areia-pousar": (564893, 0.45, [36.9, 41.985, 44.74, 47.29]),
    "madeira-andar": (273365, 0.42, [3.54, 10.645, 16.855, 21.505, 36.215]),
    "madeira-correr": (273409, 0.30, [2.07, 2.845, 3.64, 13.32, 14.98]),
    "folha-andar": (559082, 0.40, [0.35, 7.39, 9.015, 10.585, 11.865]),
}

# Não há gravação de pouso nestes dois. O pouso junta dois passos de corrida, um pé logo depois
# do outro.
POUSOS_MONTADOS = {"terra-pousar": "terra-correr", "madeira-pousar": "madeira-correr"}
# Quais passos se juntam, e quantos segundos separam os dois pés.
PARES = [(0, 1, 0.014), (2, 3, 0.022), (4, 0, 0.018), (3, 1, 0.011)]

# Todos saem com a mesma força, em decibéis. Quem decide o volume de cada jeito de andar é o jogo.
FORCA = -25.0
PICO_MAXIMO = 0.89


def abrir(pasta, numero):
    achados = list(pasta.glob(f"{numero}__*.wav"))
    if len(achados) != 1:
        raise SystemExit(
            f"Esperava uma gravação {numero} em {pasta}, e achei {len(achados)}."
        )
    taxa, som = wavfile.read(achados[0])
    if taxa != TAXA or som.ndim != 1:
        raise SystemExit(f"{achados[0].name} precisa ser mono, com 48 kHz.")
    # Abaixo de 70 Hz só há vento e ronco do aparelho.
    grave = signal.butter(4, 70, "highpass", fs=TAXA, output="sos")
    return signal.sosfilt(grave, som / np.iinfo(som.dtype).max)


def medir_contorno(som, segundos=0.002):
    """Devolve a força do som, em decibéis, a cada 2 ms."""
    tamanho = int(TAXA * segundos)
    partes = som[: len(som) // tamanho * tamanho].reshape(-1, tamanho)
    return 10 * np.log10((partes**2).mean(1) + 1e-12)


def recortar(gravacao, segundo, duracao):
    """Começa no ataque, para o som sair junto com o pé, e termina sem corte seco."""
    batida = int(segundo * TAXA)
    antes = max(0, batida - int(0.04 * TAXA))
    contorno = medir_contorno(gravacao[antes : batida + int(0.02 * TAXA)])
    pico = contorno.argmax()
    fracos = np.flatnonzero(contorno[:pico] < contorno[pico] - 22)
    inicio = antes + (fracos[-1] if len(fracos) else 0) * int(0.002 * TAXA)
    trecho = gravacao[inicio : inicio + int(duracao * TAXA)].copy()
    subida, descida = int(0.002 * TAXA), int(len(trecho) * 0.5)
    trecho[:subida] *= np.linspace(0, 1, subida)
    trecho[-descida:] *= np.cos(np.linspace(0, np.pi / 2, descida)) ** 2
    return trecho


def montar_pouso(passos, primeiro, segundo, atraso):
    atraso = int(atraso * TAXA)
    um, outro = passos[primeiro], passos[segundo]
    pouso = np.zeros(max(len(um), len(outro) + atraso))
    pouso[: len(um)] += um
    pouso[atraso : atraso + len(outro)] += outro * 0.8
    return pouso


def medir_forca(som):
    """Mede os 200 ms mais fortes, com o peso que a BS.1770 dá a cada altura do som."""
    prateleira = (
        [1.53512485958697, -2.69169618940638, 1.19839281085285],
        [1.0, -1.69065929318241, 0.73248077421585],
    )
    corte = ([1.0, -2.0, 1.0], [1.0, -1.99004745483398, 0.99007225036621])
    pesado = signal.lfilter(*corte, signal.lfilter(*prateleira, som))
    janela = int(0.2 * TAXA)
    soma = np.convolve(np.pad(pesado, (0, janela)) ** 2, np.ones(janela), "valid")
    return 10 * np.log10(soma.max() / janela + 1e-12)


def igualar(som):
    som = som * 10 ** ((FORCA - medir_forca(som)) / 20)
    pico = np.abs(som).max()
    if pico > PICO_MAXIMO:
        # Um estalo de um milésimo não pode deixar o passo inteiro baixo. A curva só o arredonda.
        joelho = PICO_MAXIMO * 0.7
        sobra = PICO_MAXIMO - joelho
        alto = np.abs(som) > joelho
        curva = joelho + sobra * np.tanh((np.abs(som[alto]) - joelho) / sobra)
        som[alto] = np.sign(som[alto]) * curva
    return som


def guardar(nome, sons):
    for numero, som in enumerate(sons, 1):
        som = igualar(som)
        print(
            f"{nome}-{numero}: {len(som) / TAXA:.2f} s, força {medir_forca(som):.1f} dB,"
            f" pico {20 * np.log10(np.abs(som).max()):.1f} dB"
        )
        wavfile.write(
            DESTINO / f"{nome}-{numero}.wav", TAXA, np.int16(np.round(som * 32767))
        )


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    pasta = Path(sys.argv[1])
    DESTINO.mkdir(exist_ok=True)
    gravacoes = {numero: abrir(pasta, numero) for numero, _, _ in RECORTES.values()}
    prontos = {
        nome: [recortar(gravacoes[numero], segundo, duracao) for segundo in segundos]
        for nome, (numero, duracao, segundos) in RECORTES.items()
    }
    for nome, corrida in POUSOS_MONTADOS.items():
        prontos[nome] = [montar_pouso(prontos[corrida], *par) for par in PARES]
    for nome, sons in prontos.items():
        guardar(nome, sons)


if __name__ == "__main__":
    main()
