import { examples } from "./examples.mjs";
const $ = (id) => document.getElementById(id);
examples(openFile);
const icons = {
  lock: "M7 10V7a5 5 0 0110 0v3M5 10h14v11H5zM12 14v3",
  shield: "M12 2l8 3v6q0 7-8 11-8-4-8-11V5zM8 12l3 3 5-6",
  folder: "M3 7V4h6l3 3h8v3M3 7v13h16l3-10H6L3 20",
  right: "M9 6l6 6-6 6",
  left: "M15 6l-6 6 6 6",
  back: "M20 12H4m7-7-7 7 7 7",
  save: "M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5",
  copy: "M8 8h13v13H8zM4 16H3V3h13v1",
  close: "M5 5l14 14M19 5L5 19",
  trash: "M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
  rotate: "M20 10a8 8 0 10-1 7M20 4v6h-6",
};
document
  .querySelectorAll("[data-icon]")
  .forEach(
    (el) =>
      (el.innerHTML =
        '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="' +
        icons[el.dataset.icon] +
        '"/></svg>'),
  );
document.querySelectorAll("[data-dialog]").forEach(
  (b) =>
    (b.onclick = () => {
      $("body").replaceChildren($(b.dataset.dialog).content.cloneNode(true));
      $("info").showModal();
    }),
);
$("close").onclick = () => $("info").close();
$("info").onclick = (e) => {
  if (e.target === $("info") && !$("info").matches(":hover")) $("info").close();
};
if (/Mac|iPhone|iPad/.test(navigator.platform)) $("key").textContent = "⌘";
const sheet = $("sheet"),
  result = $("result");
let worker,
  pdfTask,
  source,
  revision = 0,
  current = 1,
  tab = "text",
  data,
  rotation = 0,
  copyTimer;
const showError = (msg) => {
  $("error").hidden = !msg;
  $("error").textContent = msg;
};
function clear() {
  revision++;
  worker?.terminate();
  worker = null;
  pdfTask?.destroy()?.catch(() => {});
  pdfTask = null;
  source = null;
  current = 1;
  rotation = 0;
  tab = "text";
  data = null;
  $("file").value = "";
  $("script").value = "auto";
  sheet.width = sheet.height = 1;
  result.value = "";
  $("name").textContent = "";
  $("summary").textContent = "";
  $("workspace").hidden = true;
  $("start").hidden = false;
  $("pagination").hidden = true;
  showError("");
}
function reset() {
  clear();
  $("choose").focus();
}
for (const id of ["clear", "discard", "home"]) $(id).onclick = reset;
function busy(message) {
  $("busy").hidden = false;
  $("busy").className = "loading";
  $("busy").textContent = message;
  $("save").disabled = $("copy").disabled = true;
  $("rotate").disabled = $("script").disabled = true;
  $("summary").textContent = "";
  $("note").hidden = result.hidden = true;
  result.value = "";
  data = null;
  showError("");
  $("copy").querySelector("span").textContent = "Copy";
}
function render() {
  document
    .querySelectorAll("[data-tab]")
    .forEach((b) => b.setAttribute("aria-pressed", b.dataset.tab === tab));
  if (!data) return;
  $("note").hidden = tab !== "buyer";
  result.readOnly = tab !== "text";
  result.value = data[tab];
  $("copy").disabled = $("save").disabled = !result.value;
  $("busy").hidden = true;
  result.hidden = false;
  result.placeholder =
    "No text detected. Try rotating the page or changing the script.";
  $("summary").textContent = data.summary;
}
document.querySelectorAll("[data-tab]").forEach(
  (b) =>
    (b.onclick = () => {
      tab = b.dataset.tab;
      render();
    }),
);
result.oninput = () => {
  if (data && tab === "text") {
    data.text = result.value;
    $("save").disabled = $("copy").disabled = !result.value;
  }
};
function failed(msg) {
  worker?.terminate();
  worker = null;
  $("busy").className = "";
  $("busy").textContent = msg;
  $("script").disabled = $("rotate").disabled = false;
}
async function scan() {
  const run = ++revision;
  busy(
    worker
      ? "Preparing scanner…"
      : "Loading scanner · About 30 MB on first use",
  );
  render();
  const { width, height } = sheet;
  const blob = await new Promise((resolve) =>
    sheet.toBlob(resolve, "image/png"),
  );
  if (run !== revision) return;
  if (!blob) return failed("Cannot render this image. Try a smaller page.");
  const bytes = new Uint8Array(await blob.arrayBuffer());
  if (run !== revision) return;
  worker ??= new Worker("./worker.mjs", { type: "module" });
  worker.onerror = () =>
    failed("The scanner stopped. Try a smaller image in a recent browser.");
  worker.onmessage = ({ data: msg }) => {
    if (run !== revision) return;
    if (msg.phase) {
      $("busy").textContent = msg.phase;
      return;
    }
    if (msg.error) return failed(msg.error);
    const { output, buyer } = msg;
    const text = msg.text;
    data = {
      text,
      json: JSON.stringify(output, null, 2),
      buyer: JSON.stringify(
        { holder_name: buyer.holder_name.value, address: buyer.address.value },
        null,
        2,
      ),
      summary: text ? text.split("\n").length + " lines" : "No lines",
    };
    $("rotate").disabled = $("script").disabled = false;
    render();
  };
  worker.postMessage({ bytes, script: $("script").value, width, height }, [
    bytes.buffer,
  ]);
}
function scale(w, h, target) {
  return Math.min(target, 2300 / Math.max(w, h), Math.sqrt(3700000 / (w * h)));
}
async function page(n) {
  if (!source) return;
  if (worker && $("script").disabled) {
    worker.terminate();
    worker = null;
  }
  const run = ++revision;
  busy("Opening page…");
  current = n;
  const { file, pdf } = source;
  $("prev").disabled = n === 1;
  $("next").disabled = n === (pdf?.numPages ?? 1);
  $("page").textContent = n + " / " + (pdf?.numPages ?? 1);
  $("pagination").hidden = !pdf || pdf.numPages < 2;
  const canvas = document.createElement("canvas");
  try {
    if (pdf) {
      const p = await pdf.getPage(n);
      if (run !== revision) return;
      const rotate = (p.rotate + rotation) % 360;
      const box = p.getViewport({ scale: 1, rotation: rotate });
      const viewport = p.getViewport({
        scale: scale(box.width, box.height, 2.6),
        rotation: rotate,
      });
      canvas.width = Math.ceil(viewport.width);
      canvas.height = Math.ceil(viewport.height);
      await p.render({
        canvas,
        canvasContext: canvas.getContext("2d"),
        viewport,
        annotationMode: 0,
      }).promise;
      p.cleanup();
    } else {
      const img = await createImageBitmap(file);
      if (run !== revision) {
        img.close();
        return;
      }
      const s = scale(img.width, img.height, 1);
      const w = Math.max(1, Math.round(img.width * s)),
        h = Math.max(1, Math.round(img.height * s));
      canvas.width = rotation % 180 ? h : w;
      canvas.height = rotation % 180 ? w : h;
      const ctx = canvas.getContext("2d");
      ctx.fillStyle = "white";
      ctx.fillRect(0, 0, canvas.width, canvas.height);
      ctx.translate(canvas.width / 2, canvas.height / 2);
      ctx.rotate((rotation * Math.PI) / 180);
      ctx.drawImage(img, -w / 2, -h / 2, w, h);
      img.close();
    }
    if (run !== revision) return;
    sheet.width = canvas.width;
    sheet.height = canvas.height;
    sheet.getContext("2d").drawImage(canvas, 0, 0);
    await scan();
  } catch (e) {
    if (run === revision) {
      clear();
      showError("This page could not be opened. Try a different image or PDF.");
    }
  }
}
async function openFile(file) {
  if (!file) return;
  if (
    !["image/jpeg", "image/webp", "image/png", "application/pdf"].includes(
      file.type,
    )
  )
    return showError("Choose a PNG, JPG, WebP or PDF file.");
  if (file.size > 25000000)
    return showError("This file exceeds 25 MB. Try a smaller file.");
  clear();
  const run = revision;
  $("workspace").hidden = false;
  $("start").hidden = true;
  $("name").textContent = file.name;
  busy("Opening document…");
  render();
  try {
    let pdf;
    if (file.type === "application/pdf") {
      const lib = await import("./pdf.min.mjs");
      const bytes = await file.arrayBuffer();
      if (run !== revision) return;
      lib.GlobalWorkerOptions.workerSrc = "./pdf.worker.min.mjs";
      pdfTask = lib.getDocument({
        data: bytes,
        isEvalSupported: false,
        enableXfa: false,
        disableFontFace: false,
        wasmUrl: new URL("./wasm/", location.href).href,
        standardFontDataUrl: new URL("./standard_fonts/", location.href).href,
        cMapUrl: new URL("./cmaps/", location.href).href,
        cMapPacked: true,
      });
      pdf = await pdfTask.promise;
    }
    if (run !== revision) return;
    source = { pdf, file };
    await page(1);
  } catch (e) {
    if (run === revision) {
      clear();
      showError("Cannot open this PDF. Try an unlocked PDF or a screenshot.");
    }
  }
}
$("script").onchange = scan;
$("rotate").onclick = () => {
  rotation = (rotation + 90) % 360;
  page(current);
};
$("prev").onclick = () => {
  rotation = 0;
  page(current - 1);
};
$("next").onclick = () => {
  rotation = 0;
  page(current + 1);
};
$("choose").onclick = () => $("file").click();
$("file").onchange = () => openFile($("file").files[0]);
document.addEventListener("dragover", (e) => {
  e.preventDefault();
  $("drop").classList.add("active");
});
document.addEventListener("dragleave", (e) => {
  if (!e.relatedTarget) $("drop").classList.remove("active");
});
document.addEventListener("drop", (e) => {
  e.preventDefault();
  $("drop").classList.remove("active");
  if (!$("info").open) openFile(e.dataTransfer.files[0]);
});
document.addEventListener("paste", (e) => {
  if (!$("info").open && e.clipboardData.files.length) {
    e.preventDefault();
    openFile(e.clipboardData.files[0]);
  }
});
$("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(result.value);
    $("copy").querySelector("span").textContent = "Copied";
    clearTimeout(copyTimer);
    copyTimer = setTimeout(
      () => ($("copy").querySelector("span").textContent = "Copy"),
      1800,
    );
  } catch {
    result.select();
    showError("Text selected. Use your keyboard or device menu to copy it.");
  }
};
$("save").onclick = () => {
  const link = document.createElement("a");
  const json = tab !== "text";
  link.href = URL.createObjectURL(
    new Blob([result.value], {
      type: json ? "application/json" : "text/plain",
    }),
  );
  link.download =
    "paperline-" + current + "-" + tab + (json ? ".json" : ".txt");
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 5000);
};
