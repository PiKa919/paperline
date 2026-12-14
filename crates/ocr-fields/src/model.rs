//! The field model through tract with the fixed `[1, 512]` contract.

use crate::decode::{DOC_TYPES, TAG_COUNT};
use crate::features::{Token, MAX_GRAMS, MAX_TOKENS, NUMERIC_SIZE};
use ocr_core::OcrError;
use std::io::Cursor;
use tract_onnx::prelude::tract_ndarray::{Array2, Array3};
use tract_onnx::prelude::*;

pub struct FieldModel {
    plan: Arc<TypedRunnableModel>,
}

/// Row-major logits for all 512 positions.
#[derive(Debug, Clone)]
pub struct Logits {
    /// `[512, 23]`
    pub tags: Vec<f32>,
    /// `[512, 512]`
    pub links: Vec<f32>,
    /// `[9]`
    pub doc: Vec<f32>,
}

fn model_error(error: TractError) -> OcrError {
    OcrError::Model(format!("field model: {error:#}"))
}

impl FieldModel {
    pub fn load(onnx: &[u8]) -> Result<FieldModel, OcrError> {
        let mut graph = tract_onnx::onnx()
            .model_for_read(&mut Cursor::new(onnx))
            .map_err(model_error)?;
        let facts = [
            InferenceFact::dt_shape(i64::datum_type(), [1, MAX_TOKENS, MAX_GRAMS]),
            InferenceFact::dt_shape(f32::datum_type(), [1, MAX_TOKENS, NUMERIC_SIZE]),
            InferenceFact::dt_shape(i64::datum_type(), [1, MAX_TOKENS]),
            InferenceFact::dt_shape(f32::datum_type(), [1, MAX_TOKENS]),
        ];
        for (index, fact) in facts.into_iter().enumerate() {
            graph = graph.with_input_fact(index, fact).map_err(model_error)?;
        }
        let plan = graph
            .into_optimized()
            .map_err(model_error)?
            .into_runnable()
            .map_err(model_error)?;
        Ok(FieldModel { plan })
    }

    pub fn run(&self, tokens: &[Token]) -> Result<Logits, OcrError> {
        if tokens.len() > MAX_TOKENS {
            return Err(OcrError::Model("more than 512 field tokens".into()));
        }
        let mut grams = Array3::<i64>::zeros((1, MAX_TOKENS, MAX_GRAMS));
        let mut numeric = Array3::<f32>::zeros((1, MAX_TOKENS, NUMERIC_SIZE));
        let mut script = Array2::<i64>::zeros((1, MAX_TOKENS));
        let mut mask = Array2::<f32>::zeros((1, MAX_TOKENS));
        for (i, token) in tokens.iter().enumerate() {
            for (j, &gram) in token.grams.iter().enumerate() {
                grams[[0, i, j]] = gram;
            }
            for (j, &value) in token.numeric.iter().enumerate() {
                numeric[[0, i, j]] = value as f32;
            }
            script[[0, i]] = token.script_id;
            mask[[0, i]] = 1.0;
        }
        let outputs = self
            .plan
            .run(tvec![
                grams.into_tensor().into(),
                numeric.into_tensor().into(),
                script.into_tensor().into(),
                mask.into_tensor().into(),
            ])
            .map_err(model_error)?;
        if outputs.len() != 3 {
            return Err(OcrError::Model(
                "field model: expected three outputs".into(),
            ));
        }
        let flat = |index: usize, len: usize| -> Result<Vec<f32>, OcrError> {
            let view = outputs[index]
                .to_plain_array_view::<f32>()
                .map_err(model_error)?;
            let values: Vec<f32> = view.iter().copied().collect();
            if values.len() != len {
                return Err(OcrError::Model(format!(
                    "field model: output {index} has {} values, expected {len}",
                    values.len()
                )));
            }
            Ok(values)
        };
        Ok(Logits {
            tags: flat(0, MAX_TOKENS * TAG_COUNT)?,
            links: flat(1, MAX_TOKENS * MAX_TOKENS)?,
            doc: flat(2, DOC_TYPES.len())?,
        })
    }
}
