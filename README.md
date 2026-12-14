# Paperline

[**Try Paperline in your browser**](https://paperline-ocr.vercel.app) · [Run locally](#run-locally) · [How it works](#how-it-works)

Turn a photo, screenshot or PDF page into editable text. Paperline runs OCR on your device using Rust and WebAssembly. Try the built-in invoice, café receipt or letter without sharing a document.

[![Paperline showing the document drop area and three sample documents](docs/paperline.png)](https://paperline-ocr.vercel.app)

## Using Paperline

1. Drop a PNG, JPEG, WebP or PDF up to 25 MB, or paste an image.
2. Review the text. Rotate the page or select a writing system if automatic recognition misses something.
3. Edit and copy the text, save a text file, or export the original OCR lines and coordinates as JSON.

PDFs are scanned one page at a time. Save edits before switching pages or rescanning. The **Buyer** tab suggests the name and address on an invoice. It can return an incorrect value even if a field is missing. Check the original before using a suggestion.

## Privacy

The browser downloads static files, including about 30 MB of OCR assets on first use. The app has no upload endpoint, account system, database, tracking cookies or analytics. Files and OCR text stay in the active tab until you clear the document or close it. Anything you copy or save stays in your clipboard or downloads.

The hosting provider can see normal request metadata, such as IP addresses and timestamps. To check the data flow yourself, open the Network panel before trying a sample. You can also serve the whole app locally.

## Run locally

Install [Bun](https://bun.sh) and Python 3.10 or newer. The inference models and prebuilt WebAssembly are included. No API key or Rust toolchain is required to use the app.

```sh
git clone https://github.com/PiKa919/paperline.git
cd paperline/site
bun install --frozen-lockfile
bun run test
bun run build
python3 -m http.server 8000 --bind 127.0.0.1 --directory ../target/paperline
```

Open [localhost:8000](http://localhost:8000) in a recent browser with WebAssembly SIMD and web worker support. Serve only the generated `target/paperline` directory. For a static host, use the same directory as the site root.

## How it works

- [Page preparation](site/app.mjs) uses PDF.js or the browser image decoder. The canvas is capped at 2,300 pixels per side and 3.7 megapixels. Very small print can be lost. Password-protected PDFs are unsupported.
- [The worker](site/worker.mjs) loads the detector, orientation model and seven recognizers. It runs [Rust OCR](crates/ocr-core/src) through [WebAssembly bindings](crates/ocr-wasm/src/lib.rs). The supported writing systems are Latin, Greek, Cyrillic, Arabic, Chinese, Korean and Devanagari. Accuracy varies by script and layout.
- [Line grouping](site/lines.mjs) joins adjacent fragments for reading. [A small tree model](engine/invoice.mjs) ranks invoice buyer candidates. A labelled-block heuristic can fill missing suggestions. The raw JSON retains the original OCR output.

The checked-in engine files listed in [the checksum manifest](engine/checksums.json) total **29,684,733 bytes** before compression. That includes the OCR models, dictionaries, Wasm, JavaScript bindings and invoice extractor. It excludes the UI, fonts and PDF.js. It is a download-size measurement, not a runtime memory estimate.

## Development

To check the Rust source, install Rust and run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo check --locked --target wasm32-unknown-unknown -p ocr-wasm
```

To rebuild the optional Wasm module, install wasm-pack and Binaryen, then run `sh scripts/rebuild-wasm.sh`. The script writes to `target/rebuilt` for review. The default site build checks the pinned engine files and does not automatically use a local rebuild.

## Credits

The compact ONNX models are derived from [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR). See [source revisions](engine/sources.json), [third-party notices](docs/NOTICES.md) and [Rust dependency credits](docs/rust-notices.txt). The invoice scorer uses examples derived from [FATURA](https://zenodo.org/records/8261508). This repository contains the inference app and engine, without training datasets.
