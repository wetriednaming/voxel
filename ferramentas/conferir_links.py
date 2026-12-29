"""Confere se os links entre os arquivos do repositório levam a algum lugar."""

import re
import sys
from pathlib import Path
from urllib.parse import unquote

PASTAS_DE_FORA = {".git", ".venv", "node_modules"}
BLOCO_DE_CODIGO = re.compile(r"^\s*(`{3,}|~{3,}).*?^\s*\1", re.MULTILINE | re.DOTALL)
CODIGO_NA_LINHA = re.compile(r"`[^`\n]*`")
LINK = re.compile(r'\]\(([^)\s]+)[^)]*\)|(?:src|srcset|href)="([^"]+)"')
TITULO = re.compile(r"^#{1,6} (.+?)\s*$", re.MULTILINE)
EXTERNO = re.compile(r"[a-z][a-z+.-]*:|//", re.IGNORECASE)


def listar_textos(pasta):
    textos = pasta.rglob("*.md")
    return sorted(
        t for t in textos if not PASTAS_DE_FORA & set(t.relative_to(pasta).parts)
    )


def listar_ancoras(texto):
    """Devolve os endereços que o GitHub cria para os títulos de um texto."""
    ancoras = set()
    for titulo in TITULO.findall(BLOCO_DE_CODIGO.sub("", texto)):
        visivel = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", titulo)
        base = re.sub(r"[^\w\- ]", "", visivel.lower()).replace(" ", "-")
        ancora, repeticao = base, 0
        while ancora in ancoras:
            repeticao += 1
            ancora = f"{base}-{repeticao}"
        ancoras.add(ancora)
    return ancoras


def conferir_link(pasta, origem, link):
    """Devolve o que há de errado com o link, ou None se ele funciona."""
    if EXTERNO.match(link) or "{{" in link:
        return None
    caminho, _, ancora = unquote(link).partition("#")
    if caminho.startswith("/"):
        destino = pasta / caminho.lstrip("/")
    else:
        destino = origem.parent / caminho if caminho else origem
    if not destino.exists():
        return "o arquivo não existe"
    if not ancora or destino.suffix != ".md":
        return None
    if ancora not in listar_ancoras(destino.read_text(encoding="utf-8")):
        return "o arquivo existe, mas não tem esse título"
    return None


def conferir_projeto(pasta):
    """Devolve a lista de links quebrados da pasta. Lista vazia quer dizer tudo certo."""
    problemas = []
    for origem in listar_textos(pasta):
        texto = BLOCO_DE_CODIGO.sub("", origem.read_text(encoding="utf-8"))
        for partes in LINK.findall(CODIGO_NA_LINHA.sub("", texto)):
            link = partes[0] or partes[1]
            if erro := conferir_link(pasta, origem, link):
                problemas.append(f"{origem.relative_to(pasta)}: {link} ({erro})")
    return problemas


if __name__ == "__main__":
    encontrados = conferir_projeto(Path(sys.argv[1] if len(sys.argv) > 1 else "."))
    print("\n".join(encontrados) or "Tudo certo.")
    sys.exit(1 if encontrados else 0)
