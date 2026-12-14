use js_sys::{Array, Function, Uint8Array};
use ocr_core::{
    det::DetConfig,
    pipeline::{Ocr, RoutingConfig},
    OcrError, OcrOutput,
};
use ocr_fields::{rules::RulesPage, FieldExtractor};
use wasm_bindgen::{prelude::*, JsCast};

#[wasm_bindgen]
pub struct WasmOcr {
    ocr: Ocr,
    routing: Option<(RoutingConfig, Function)>,
    fields: Option<FieldExtractor>,
    /// Recognizer used by `extract`: "auto" after `for_auto`, else "latin" unless set.
    script: String,
}

#[wasm_bindgen]
impl WasmOcr {
    #[wasm_bindgen(constructor)]
    pub fn new(det: &[u8], rec: &[u8], dict: &str) -> Result<WasmOcr, JsError> {
        let ocr = Ocr::new(det, rec, dict, DetConfig::default())?;
        Ok(Self {
            ocr,
            routing: None,
            fields: None,
            script: "latin".into(),
        })
    }

    /// The synchronous loader receives a script name and returns [Uint8Array, dictionary].
    /// Rust calls it once for each candidate used, when the first page has detected text.
    pub fn for_auto(det: &[u8], candidates: &str, load: Function) -> Result<WasmOcr, JsError> {
        let routing = RoutingConfig::from_candidates(candidates)?;
        let ocr = Ocr::from_detector(det, DetConfig::default())?;
        Ok(Self {
            ocr,
            routing: Some((routing, load)),
            fields: None,
            script: "auto".into(),
        })
    }

    /// Restore a shipped model from its graph and weights.pack byte arrays.
    /// Pass the returned bytes to the constructor, loader callback or setter.
    pub fn unpack_model(onnx: &[u8], weights: &[u8]) -> Result<Vec<u8>, JsError> {
        Ok(ocr_core::packed::unpack_onnx(onnx, weights)?)
    }

    pub fn set_page_orientation(&mut self, onnx: &[u8]) -> Result<(), JsError> {
        Ok(self.ocr.set_page_orientation(onnx)?)
    }

    /// Load the field model (kaggle/field_model/FEATURES.md contract) for `extract`.
    pub fn set_field_model(&mut self, onnx: &[u8]) -> Result<(), JsError> {
        self.fields = Some(FieldExtractor::new(onnx)?);
        Ok(())
    }

    /// The recognizer name `extract` uses with a fixed-recognizer `WasmOcr`.
    pub fn set_script(&mut self, script: &str) {
        self.script = script.into();
    }

    pub fn run(&self, image: &[u8], name: &str, script: &str) -> Result<String, JsError> {
        Ok(serde_json::to_string(
            &self.run_output(image, name, script)?,
        )?)
    }

    /// OCR plus fields: JSON with doc_type, fields, lines and timings_ms.fields.
    pub fn extract(&self, image: &[u8]) -> Result<String, JsError> {
        let fields = self
            .fields
            .as_ref()
            .ok_or_else(|| JsError::new("Call set_field_model before extract"))?;
        let output = self.run_output(image, "image", &self.script)?;
        Ok(serde_json::to_string(
            &fields.extract_image(image, &output)?,
        )?)
    }

    /// OCR plus rule-based fields, without loading a field model.
    pub fn extract_rules(&self, image: &[u8]) -> Result<String, JsError> {
        let output = self.run_output(image, "image", &self.script)?;
        let page = RulesPage::from_ocr(image, &output)?;
        Ok(serde_json::to_string(&page.extract_fields(
            Some(output.timings_ms),
            Some(output.page_rotation),
        ))?)
    }
}

impl WasmOcr {
    fn run_output(&self, image: &[u8], name: &str, script: &str) -> Result<OcrOutput, JsError> {
        Ok(if script == "auto" {
            let (routing, load) = self
                .routing
                .as_ref()
                .ok_or_else(|| JsError::new("Use WasmOcr.for_auto to configure script routing"))?;
            self.ocr.run_auto(image, name, routing, |script| {
                let script = script.model_name();
                let value = load
                    .call1(&JsValue::UNDEFINED, &JsValue::from_str(script))
                    .map_err(|error| {
                        let message = error
                            .dyn_ref::<js_sys::Error>()
                            .and_then(|error| error.message().as_string())
                            .or_else(|| error.as_string())
                            .unwrap_or_else(|| "model loader threw".into());
                        OcrError::Model(format!("{script}: {message}"))
                    })?;
                let invalid =
                    || OcrError::Model(format!("{script}: expected [Uint8Array, dictionary]"));
                let pair = value.dyn_into::<Array>().map_err(|_| invalid())?;
                let onnx = pair
                    .get(0)
                    .dyn_into::<Uint8Array>()
                    .map_err(|_| invalid())?;
                let dictionary = pair.get(1).as_string().ok_or_else(invalid)?;
                Ok((onnx.to_vec(), dictionary))
            })?
        } else {
            self.ocr.run(image, name, script.parse()?)?
        })
    }
}
