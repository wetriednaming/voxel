def calcular_progresso(vistos, total):
    """Devolve quanto já foi visto, de 0 a 100.

    Lança ValueError se o total não for maior que zero ou se vistos não couber nele.
    """
    if total <= 0:
        raise ValueError(f"O total é {total}. Informe um número maior que zero.")
    if not 0 <= vistos <= total:
        raise ValueError(f"Não dá para ter visto {vistos} de {total}. Confira.")
    # Arredonda para baixo: 199 de 200 não pode aparecer como 100%.
    return vistos * 100 // total
