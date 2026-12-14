"""Build only public assets into an isolated directory for static hosting."""

from pathlib import Path
import hashlib, json, shutil

root = Path(__file__).resolve().parents[1]
site = root / "site"
dest = root / "target/paperline"
deps = site / "node_modules"
pdf = deps / "pdfjs-dist"
font = deps / "@fontsource-variable/dm-sans"
dest.mkdir(parents=True, exist_ok=True)
engine = root / "engine"
manifest = json.loads((engine / "checksums.json").read_text())
for name, info in manifest.items():
    source = (engine / name).resolve()
    output = (dest / name).resolve()
    if not source.is_relative_to(engine) or not output.is_relative_to(dest):
        raise ValueError(f"Invalid engine path: {name}")
    if hashlib.sha256(source.read_bytes()).hexdigest() != info["sha256"]:
        raise ValueError(f"Engine checksum mismatch: {name}")
    output.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, output)
for name in [
    "index.html",
    "mark.svg",
    "scan.svg",
    "style.css",
    "app.mjs",
    "worker.mjs",
    "examples.mjs",
    "lines.mjs",
    "vercel.json",
]:
    shutil.copy(site / name, dest / name)
for name in ["pdf.min.mjs", "pdf.worker.min.mjs"]:
    shutil.copy(pdf / "build" / name, dest / name)
for name in ["wasm", "standard_fonts", "cmaps"]:
    shutil.copytree(pdf / name, dest / name, dirs_exist_ok=True)
shutil.copy(font / "files/dm-sans-latin-wght-normal.woff2", dest / "dm.woff2")
models = json.loads((engine / "sources.json").read_text())
with (dest / "notices.txt").open("w") as f:
    print(
        "Paperline — components and model sources\n\nInvoice model trained on derived FATURA examples, Limam et al.\nhttps://zenodo.org/records/8261508\nCC BY 4.0 https://creativecommons.org/licenses/by/4.0/\n\nPaddleOCR models and dictionaries, PaddlePaddle contributors. Modified for compact weight-only int8 inference.\nhttps://github.com/PaddlePaddle/PaddleOCR\n",
        file=f,
    )
    for name, entry in models.items():
        if (dest / "models/int8-wo" / name).exists():
            print(
                "https://huggingface.co/"
                + entry["repo"]
                + "/tree/"
                + entry["revision"],
                file=f,
            )
    print(
        "\nMozilla PDF.js and PaddleOCR — Apache 2.0\n",
        (pdf / "LICENSE").read_text(),
        file=f,
    )
    print("DM Sans\n", (font / "LICENSE").read_text(), file=f)
    for path in sorted(dest.glob("*/LICENSE*")):
        print(path.relative_to(dest), path.read_text(), file=f)
    print((root / "docs/rust-notices.txt").read_text(encoding="utf-8"), file=f)
