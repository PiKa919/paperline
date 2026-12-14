// Experimental invoice buyer extraction. Supply OCR lines and upright page dimensions.
const prefix =
  /^\s*(?:bill(?:ed)?[ _]?to|buyer|customer|address|ship[ _]?to|sold to)\b\s*:?\s*/i;
const buyer = /\b(?:bill(?:ed)?[ _]?to|buyer|customer|sold to)\b/i;
const contact =
  /\b(?:tel|phone|fax|site|email|date|invoice|total|price|gstin|qty)\b|[@$]/i;
export const normalize = (text) =>
  text
    .normalize("NFKC")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]/gu, "");

export function candidates(lines, width, height, field) {
  if (!(width > 0 && height > 0))
    throw new Error("Expected positive upright dimensions");
  const rows = lines.slice(0, 40).map(({ text, quad }) => ({
    text: text.trim(),
    x: Math.min(...quad.map((p) => p[0])) / width,
    y: Math.min(...quad.map((p) => p[1])) / height,
  }));
  const pool = new Map();
  rows.forEach(({ text, x, y }, i) => {
    const previous = rows
      .slice(Math.max(0, i - 8), i)
      .filter((r) => Math.abs(x - r.x) < 0.14);
    const above = previous.slice(-3).reverse();
    const below = rows
      .slice(i + 1, i + 9)
      .filter((r) => Math.abs(x - r.x) < 0.12 && r.y >= y && r.y - y < 0.18);
    const clean = text.replace(prefix, "").trim();
    const add = (value, count) => {
      const id = normalize(value);
      if (!id || pool.has(id)) return;
      const features = [
        field === "address",
        count,
        x,
        y,
        value.length,
        value.split(/\s+/).length,
        value.match(/\d/g)?.length ?? 0,
        /^\d/.test(value),
        /\d{4,6}/.test(value),
        /\b[A-Z]{2}\s*\d{5}/i.test(value),
        /,/.test(value),
        contact.test(value),
        buyer.test(text),
        prefix.test(text),
        buyer.test(value),
        /address/i.test(text),
        ...[0, 1, 2].map((j) => buyer.test(above[j]?.text ?? "")),
        /\d/.test(below[0]?.text ?? ""),
        /\d/.test(above[0]?.text ?? ""),
        /^\d{1,6}\s+\p{L}/u.test(value),
        value.toUpperCase() === value,
        /\b(?:road|ave|street|st|suite|apt|lane|unit)\b/i.test(value),
        /\b(?:ltd|llc|inc|corp|group|company)\b/i.test(value),
        /\b(?:ship|shipping)\b/i.test(text),
        below.length,
        previous.length,
      ].map(Number);
      pool.set(id, { value, features });
    };
    add(clean, 1);
    if (field === "address" && clean) {
      let joined = clean;
      for (const [j, r] of below.slice(0, 3).entries()) {
        if (contact.test(r.text)) break;
        joined += " " + r.text;
        add(joined, j + 2);
      }
    }
  });
  return pool;
}

export function score(trees, features) {
  let logit = 0;
  for (const { f, t, l, r, v } of trees) {
    let i = f.length ? 0 : -1;
    while (i >= 0) i = features[f[i]] <= t[i] ? l[i] : r[i];
    logit += v[-i - 1];
  }
  return 1 / (1 + Math.exp(-logit));
}

// Call only for invoices known to contain a buyer block. Scores are uncalibrated.
export function extractBuyer(lines, width, height, model, floor = 0) {
  if (!(floor >= 0 && floor <= 1))
    throw new Error("Expected a score floor in [0,1]");
  const result = {};
  for (const field of ["address", "holder_name"]) {
    let best = null,
      max = -1;
    for (const { value, features } of candidates(
      lines,
      width,
      height,
      field,
    ).values()) {
      const p = score(model.trees, features);
      if (p > max) {
        best = value;
        max = p;
      }
    }
    result[field] = {
      value: max >= Math.max(floor, model.thresholds[field]) ? best : null,
      score: Math.max(0, max),
    };
  }
  return result;
}
