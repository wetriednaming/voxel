"""Separa do CHANGELOG.md o texto de uma versão, para virar a release."""

import argparse
import re
from pathlib import Path

SECOES = ("Novidades", "Correções", "Como atualizar", "Limitações")
VERSAO = re.compile(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?")


def separar_texto(historico, versao):
    """Devolve o trecho da versão. Para com erro se ele faltar ou estiver vazio."""
    if not VERSAO.fullmatch(versao):
        raise SystemExit(f"Versão inválida: {versao}. Use o formato 0.2.0.")
    inicio = re.search(
        rf"^## \[{re.escape(versao)}\] - \d{{4}}-\d{{2}}-\d{{2}}$",
        historico,
        re.MULTILINE,
    )
    if not inicio:
        raise SystemExit(
            f"O CHANGELOG.md não tem a linha ## [{versao}] - AAAA-MM-DD. Escreva e tente de novo."
        )
    resto = historico[inicio.end() :]
    fim = re.search(r"^## ", resto, re.MULTILINE)
    texto = (resto[: fim.start()] if fim else resto).strip()
    if not texto:
        raise SystemExit(f"A versão {versao} está vazia no CHANGELOG.md.")
    return texto


def completar_links(texto, repositorio, versao):
    """Troca caminho por endereço, porque a release não enxerga os arquivos do projeto."""
    endereco = f"https://github.com/{repositorio}/raw/v{versao}/"
    return re.sub(r"\]\((?![a-z]+:|#)", f"]({endereco}", texto)


def conferir_secoes(texto):
    """Toda release tem as mesmas seções, na mesma ordem. A que não tiver conteúdo fica de fora."""
    if texto.startswith("#"):
        raise SystemExit("Comece a versão com uma frase, antes das seções.")
    achadas = re.findall(r"^### (.+?)\s*$", texto, re.MULTILINE)
    if achadas != [secao for secao in SECOES if secao in achadas]:
        raise SystemExit(f"Use só estas seções, nesta ordem: {', '.join(SECOES)}.")


if __name__ == "__main__":
    leitor = argparse.ArgumentParser(description=__doc__)
    leitor.add_argument("versao")
    leitor.add_argument("--repositorio", required=True, help="wetriednaming/projeto")
    leitor.add_argument("--saida", type=Path, required=True)
    opcoes = leitor.parse_args()
    trecho = separar_texto(
        Path("CHANGELOG.md").read_text(encoding="utf-8"), opcoes.versao
    )
    conferir_secoes(trecho)
    opcoes.saida.write_text(
        completar_links(trecho, opcoes.repositorio, opcoes.versao) + "\n",
        encoding="utf-8",
    )
