import { expect, test } from "bun:test";
import { joinFragments, supplement } from "./lines.mjs";
function row(text, x, y, w = 80) {
  return {
    text,
    quad: [
      [x, y],
      [x + w, y],
      [x + w, y + 18],
      [x, y + 18],
    ],
  };
}
const empty = () => ({
  holder_name: { value: null },
  address: { value: null },
});
test("join nearby OCR fragments without altering raw lines or combining columns", () => {
  const lines = [
    row("Ava", 20, 20, 35),
    row("Smith", 63, 21),
    row("INVOICE", 420, 20),
  ];
  expect(joinFragments(lines).map((r) => r.text)).toEqual([
    "Ava Smith",
    "INVOICE",
  ]);
  expect(lines[0].text).toBe("Ava");
});
test("only supplement an aligned, labelled buyer block", () => {
  const rows = [
    row("Bill to", 20, 50),
    row("Ava Smith", 21, 86),
    row("33 Birch Lane", 22, 130),
    row("Dover DE 19901", 20, 165),
  ];
  expect(supplement(empty(), rows).address.value).toBe(
    "33 Birch Lane Dover DE 19901",
  );
  expect(supplement(empty(), rows.slice(1))).toEqual(empty());
  rows[2] = row("99 River St", 500, 130);
  expect(supplement(empty(), rows)).toEqual(empty());
});
test("expanded OCR boxes can overlap for adjacent words", () => {
  const lines = [row("Ada", 58, 342, 103), row("Lovelace", 153, 343, 100)];
  expect(joinFragments(lines)[0].text).toBe("Ada Lovelace");
});
