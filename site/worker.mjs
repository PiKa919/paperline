import { joinFragments, supplement } from "./lines.mjs";
import init, { WasmOcr } from "./ocr_wasm.js";
import { extractBuyer } from "./invoice.mjs";
const scripts = [
  "latin",
  "ch",
  "korean",
  "greek",
  "cyrillic",
  "devanagari",
  "arabic",
];
const root = "./models/int8-wo/";
async function read(url, text = false) {
  const response = await fetch(url, { credentials: "omit" });
  if (!response.ok) throw Error("Missing asset");
  return text ? response.text() : new Uint8Array(await response.arrayBuffer());
}
async function load() {
  const assets = {};
  await Promise.all([
    init(),
    ...["det", "doc_ori", ...scripts].map(async (name) => {
      const path = root + name + "/";
      assets[name] = await Promise.all([
        read(path + "inference.onnx"),
        scripts.includes(name) ? read(path + "dict.txt", true) : null,
      ]);
    }),
  ]);
  assets.buyer = JSON.parse(await read("./invoice.json", true));
  return assets;
}
let ready;
onmessage = async ({ data: { script, bytes, width, height } }) => {
  let engine;
  try {
    const assets = await (ready ??= load());
    postMessage({ phase: "Reading text locally…" });
    const det = assets.det[0];
    engine =
      script === "auto"
        ? WasmOcr.for_auto(det, scripts.join(","), (key) => assets[key])
        : new WasmOcr(det, ...assets[script]);
    engine.set_page_orientation(assets.doc_ori[0]);
    const output = JSON.parse(engine.run(bytes, "page", script));
    const rotated = output.page_rotation % 180 !== 0;
    const rows = joinFragments(output.lines);
    const buyer = extractBuyer(
      rows,
      rotated ? height : width,
      rotated ? width : height,
      assets.buyer,
      0.5,
    );
    postMessage({
      output,
      buyer: supplement(buyer, rows),
      text: rows.map((r) => r.text).join("\n"),
    });
  } catch (e) {
    postMessage({
      error: ready
        ? "Could not scan this page. Check your connection or try a smaller image."
        : "Unable to load the scanner.",
    });
    ready = null;
  } finally {
    engine?.free();
  }
};
