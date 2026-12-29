/**
 * Devolve quanto já foi visto, de 0 a 100.
 *
 * Lança IllegalArgumentException se o total não for maior que zero ou se vistos não couber nele.
 */
fun calcularProgresso(
    vistos: Int,
    total: Int,
): Int {
    require(total > 0) { "O total é $total. Informe um número maior que zero." }
    require(vistos in 0..total) { "Não dá para ter visto $vistos de $total. Confira." }
    // Arredonda para baixo: 199 de 200 não pode aparecer como 100%.
    return vistos * 100 / total
}
