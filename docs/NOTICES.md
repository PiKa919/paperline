# Third-party notices

- **PaddleOCR and PP-LCNet**, PaddlePaddle contributors. [Apache License 2.0](Apache-2.0.txt). The [source manifest](../engine/sources.json) identifies the original Hugging Face repositories, revisions and upstream hashes. Models were converted to compact weight-only int8 graphs and internal identifiers shortened. [Packaged file hashes](../engine/checksums.json) refer to the modified assets.
- **FATURA**, Limam et al., [A Multi-Layout Invoice Image Dataset for Document Analysis and Understanding](https://zenodo.org/records/8261508), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). OCR text and layout features derived from generated invoices were used to train the invoice buyer scorer. Original invoice images are not distributed here.
- **PDF.js**, Mozilla contributors, [Apache License 2.0](Apache-2.0.txt). The build copies the package's standard font, CMap and image decoder notices with the corresponding assets.
- **DM Sans**, [SIL Open Font License 1.1](https://openfontlicense.org/). The build copies the font notice into notices.txt.
- **Rust dependencies** are listed in [rust-notices.txt](rust-notices.txt). The packaged Wasm has been optimized for size and local build prefixes in embedded diagnostic strings have been remapped.

These notices apply to the respective third-party components.
