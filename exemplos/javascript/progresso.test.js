import assert from "node:assert/strict";
import { test } from "node:test";
import { calcularProgresso } from "./progresso.js";

test("só chega a 100 quando tudo foi visto", () => {
  assert.equal(calcularProgresso(199, 200), 99);
  assert.equal(calcularProgresso(200, 200), 100);
});

test("29 de 100 é 29, e não 28", () => {
  assert.equal(calcularProgresso(29, 100), 29);
});

test("total zerado diz o que corrigir", () => {
  assert.throws(() => calcularProgresso(0, 0), /maior que zero/);
});

test("mais vistos do que o total não passa", () => {
  assert.throws(() => calcularProgresso(13, 12), /13 de 12/);
});
