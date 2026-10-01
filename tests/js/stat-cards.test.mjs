/* Journey coberta:
   J2 — "clico num card de resumo e o filtro da tabela muda; eu sei qual filtro
        está ativo sem precisar deduzir pelo conteúdo da lista".

   Contrato testado: paintSteps() sincroniza data-active E aria-pressed nos
   quatro stat-cards conforme state.filter — um leitor de tela não pode
   anunciar o estado de um card e vê-lo desatualizado no outro. */
import test from "node:test";
import assert from "node:assert/strict";
import { loadApp } from "./load-app.mjs";

function fakeCard(filterLink, tone) {
  return {
    dataset: { filterLink, ...(tone ? { tone } : {}) },
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
  };
}

test("stat-cards: aria-pressed acompanha o filtro ativo nos quatro cards", () => {
  const { sandbox: s } = loadApp({});
  const cards = {
    all: fakeCard("all"),
    ready: fakeCard("ready", "success"),
    behind: fakeCard("behind", "warning"),
    unmapped: fakeCard("unmapped", "info"),
  };
  s.document.querySelectorAll = (sel) => (sel === "[data-filter-link]" ? Object.values(cards) : []);

  s.setFilter("behind");

  for (const [key, card] of Object.entries(cards)) {
    const expected = key === "behind" ? "true" : "false";
    assert.equal(card.dataset.active, expected, `data-active do card "${key}"`);
    assert.equal(card.attrs["aria-pressed"], expected, `aria-pressed do card "${key}"`);
  }

  s.setFilter("all");
  assert.equal(cards.all.attrs["aria-pressed"], "true", "aria-pressed volta para o card 'all'");
  assert.equal(cards.behind.attrs["aria-pressed"], "false", "card anterior desativa o aria-pressed");
});

test("stat-cards: card de revisão (attention) mapeia para o filtro não-vazio", () => {
  const { sandbox: s } = loadApp({});
  const attention = fakeCard("unmapped", "info");
  attention.dataset.attentionCard = "";
  let label = "";
  attention.setAttribute = function (k, v) {
    this.attrs[k] = String(v);
    if (k === "aria-label") label = String(v);
  };
  s.document.querySelectorAll = (sel) => (sel === "[data-filter-link]" ? [attention] : []);

  // sem itens unmapped: o link cai para "error"
  s.paintSteps({ all: 3, ready: 1, behind: 1, unmapped: 0, error: 1 });
  assert.equal(attention.dataset.filterLink, "error");
  assert.equal(label, "Ver itens com erro");

  // com unmapped > 0: o link cai para "unmapped"
  s.paintSteps({ all: 3, ready: 1, behind: 1, unmapped: 2, error: 0 });
  assert.equal(attention.dataset.filterLink, "unmapped");
  assert.equal(label, "Ver itens sem dono");
});
