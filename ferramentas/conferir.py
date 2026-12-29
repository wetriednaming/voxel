"""Confere os arquivos que as IAs leem antes de trabalhar."""

import re
import sys
from pathlib import Path

# O AGENTS.md precisa caber nas instruções de um projeto do ChatGPT.
LIMITES = {"AGENTS.md": 8000, "ESTADO.md": 4000}
SECOES = [
    "Onde paramos",
    "O que vem agora",
    "Cuidado com",
    "Depende do Arthur",
    "Onde está cada coisa",
]
# O protocolo começar manda preencher estes também. Repositório que não tem algum passa.
SO_LACUNAS = [
    "README.md",
    "docs/design.md",
    "docs/decisoes/0001-o-que-e-este-projeto.md",
]
ULTIMA_LINHA = re.compile(r"Atualizado por .+ em \d{2}/\d{2}/\d{4} às \d{2}:\d{2}\.")


def contar_caracteres(texto):
    # Emoji conta como dois: na dúvida, vale a conta mais rígida.
    return len(texto.encode("utf-16-le")) // 2


def conferir_tamanho(nome, texto):
    total, limite = contar_caracteres(texto), LIMITES[nome]
    print(f"{nome}: {total} de {limite} caracteres")
    if total > limite:
        return [f"{nome} tem {total} caracteres, e o limite é {limite}. Corte a sobra."]
    return []


def conferir_lacunas(nome, texto):
    lacunas = re.findall(r"\{\{.*?\}\}", texto)
    return [f"{nome} tem lacuna sem preencher: {lacuna}" for lacuna in lacunas]


def conferir_estado(texto):
    problemas = []
    secoes = re.findall(r"^## (.+)$", texto, re.MULTILINE)
    if secoes != SECOES:
        problemas.append(f"ESTADO.md precisa destas seções, nesta ordem: {SECOES}")
    if not re.search(r"^Prazo: ", texto, re.MULTILINE):
        problemas.append("ESTADO.md precisa da linha do prazo, mesmo sem data.")
    ultima = (texto.strip().splitlines() or [""])[-1]
    if not ULTIMA_LINHA.fullmatch(ultima):
        problemas.append("ESTADO.md precisa terminar com quem atualizou, dia e hora.")
    return problemas


def conferir_projeto(pasta):
    """Devolve a lista de problemas da pasta. Lista vazia quer dizer tudo certo."""
    problemas = []
    for nome in LIMITES:
        arquivo = pasta / nome
        if not arquivo.exists():
            problemas.append(f"Falta o {nome}. Copie o do repositório modelo.")
            continue
        texto = arquivo.read_text(encoding="utf-8")
        problemas += conferir_tamanho(nome, texto) + conferir_lacunas(nome, texto)
        if nome == "ESTADO.md":
            problemas += conferir_estado(texto)
    for nome in SO_LACUNAS:
        arquivo = pasta / nome
        if arquivo.exists():
            problemas += conferir_lacunas(nome, arquivo.read_text(encoding="utf-8"))
    return problemas


if __name__ == "__main__":
    encontrados = conferir_projeto(Path(sys.argv[1] if len(sys.argv) > 1 else "."))
    print("\n".join(encontrados) or "Tudo certo.")
    sys.exit(1 if encontrados else 0)
