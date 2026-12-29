/**
 * Devolve quanto já foi visto, de 0 a 100.
 * Lança um erro se o total não for maior que zero ou se vistos não couber nele.
 */
export function calcularProgresso(vistos, total) {
  if (total <= 0) {
    throw new Error(`O total é ${total}. Informe um número maior que zero.`);
  }
  if (vistos < 0 || vistos > total) {
    throw new Error(`Não dá para ter visto ${vistos} de ${total}. Confira.`);
  }
  // Arredonda para baixo: 199 de 200 não pode aparecer como 100%.
  // Multiplica antes de dividir, porque 29 / 100 * 100 dá 28,99 em JavaScript.
  return Math.floor((vistos * 100) / total);
}
