"""Confere se o título do pull request segue o formato do commit."""

import re
import sys

TIPOS = ["feat", "design", "fix", "docs", "refactor", "perf", "test", "chore"]
# O "!" é a marca do Conventional Commits para mudança que quebra algo.
FORMATO = re.compile(rf"(?:{'|'.join(TIPOS)})\([^()\s]+\)!?: \S.*")


def conferir_titulo(titulo):
    """Devolve a lista de problemas do título. Lista vazia quer dizer tudo certo."""
    if not FORMATO.fullmatch(titulo):
        return [
            f"O título precisa ser tipo(parte): o que muda. Veio: {titulo}",
            "Exemplo: feat(busca): adiciona filtro por ano",
            f"Tipos que valem: {', '.join(TIPOS)}.",
        ]
    if titulo.endswith("."):
        return ["Tire o ponto final do título."]
    return []


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit('Passe o título entre aspas: conferir_titulo.py "feat(busca): ..."')
    encontrados = conferir_titulo(sys.argv[1])
    print("\n".join(encontrados) or "Tudo certo.")
    sys.exit(1 if encontrados else 0)
