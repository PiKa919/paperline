// Keep raw geometry in the JSON export. Merge nearby fragments only for reading.
export function joinFragments(lines) {
  const rows = [];
  for (const { text, quad } of lines) {
    const xs = quad.map((p) => p[0]),
      ys = quad.map((p) => p[1]);
    const x = Math.min(...xs),
      y = Math.min(...ys),
      right = Math.max(...xs),
      bottom = Math.max(...ys);
    const prior = rows.at(-1);
    if (prior) {
      const [[left, top], [end], [, base]] = prior.quad;
      const h = Math.min(base - top, bottom - y);
      if (
        x > left &&
        right > end &&
        x >= end - h * 0.6 &&
        x - end < 1.4 * h &&
        Math.abs(top + base - y - bottom) < 0.65 * h
      ) {
        prior.text += " " + text;
        prior.quad = box(left, Math.min(y, top), right, Math.max(base, bottom));
        continue;
      }
    }
    rows.push({ text, quad: box(x, y, right, bottom) });
  }
  return rows;
}
function box(l, t, r, b) {
  return [
    [l, t],
    [r, t],
    [r, b],
    [l, b],
  ];
}

// Only supplement an abstention for a labelled, consecutive, aligned buyer block.
export function supplement(buyer, rows) {
  const i = rows.findIndex((r) =>
    /^(bill(ed)? to|buyer|sold to)\s*:?$/i.test(r.text.trim()),
  );
  if (i < 0 || i + 3 >= rows.length) return buyer;
  const block = rows.slice(i, i + 4);
  const [[x, y], , [, bottom]] = block[0].quad;
  const h = bottom - y;
  if (
    !block
      .slice(1)
      .every(
        (r, j) =>
          Math.abs(r.quad[0][0] - x) < h &&
          r.quad[0][1] > block[j].quad[0][1] &&
          r.quad[0][1] - block[j].quad[0][1] < 3.5 * h,
      )
  )
    return buyer;
  const [, name, street, city] = block.map((r) => r.text.trim());
  if (
    !/^[\p{L} .'-]{3,70}$/u.test(name) ||
    !/^\d+\s+\p{L}/u.test(street) ||
    !/[\p{L}].*\d{4,6}\b/u.test(city)
  )
    return buyer;
  buyer.holder_name.value ??= name;
  buyer.address.value ??= street + " " + city;
  return buyer;
}
