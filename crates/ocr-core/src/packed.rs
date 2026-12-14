//! Portable reader for the ONNX companions produced by `tools/pack_weights.py`.
//!
//! Native callers can find the pair on disk. Browser callers supply both byte
//! slices. The initializers are restored before tract parses or optimises the graph.

use crate::OcrError;
use half::f16;
use prost::Message;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
#[cfg(not(target_family = "wasm"))]
use std::path::Path;
use tract_onnx::pb::{tensor_proto::DataType, ModelProto, TensorProto};

const MAGIC: &[u8; 8] = b"OCRPACK1";
const PACK_DIGEST: &str = "ocr.weights_pack.sha256";
#[cfg(not(target_family = "wasm"))]
const GRAPH_FILE: &str = "model.packed.onnx";
#[cfg(not(target_family = "wasm"))]
const PACK_FILE: &str = "weights.pack";

#[derive(Deserialize)]
struct Header {
    tensors: Vec<Weight>,
}

#[derive(Deserialize)]
struct Weight {
    name: String,
    shape: Vec<i64>,
    dtype: String,
    bits: u8,
    group: usize,
    axis: usize,
    /// SHA-256 of the original float bytes, retained as provenance. The graph
    /// checksum covers these digests along with the rest of the packed data.
    sha256: String,
}

fn invalid(message: impl std::fmt::Display) -> OcrError {
    OcrError::Model(format!("packed weights: {message}"))
}

fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8], OcrError> {
    let (head, tail) = bytes
        .split_at_checked(count)
        .ok_or_else(|| invalid("truncated data"))?;
    *bytes = tail;
    Ok(head)
}

fn is_sha256(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(crate) fn ensure_unpacked(model: &ModelProto) -> Result<(), OcrError> {
    if model
        .metadata_props
        .iter()
        .any(|entry| entry.key == PACK_DIGEST)
    {
        return Err(invalid("missing weights.pack for packed graph"));
    }
    Ok(())
}

/// Verify the companion checksum and restore FP32 initializers.
pub fn unpack_onnx(graph: &[u8], mut weights: &[u8]) -> Result<Vec<u8>, OcrError> {
    let mut model = ModelProto::decode(graph).map_err(invalid)?;
    let mut metadata = model
        .metadata_props
        .iter()
        .filter(|entry| entry.key == PACK_DIGEST);
    let digest = metadata
        .next()
        .ok_or_else(|| invalid("missing graph SHA-256"))?;
    if !is_sha256(&digest.value) || metadata.next().is_some() {
        return Err(invalid("invalid graph SHA-256 metadata"));
    }
    let actual = format!("{:x}", Sha256::digest(weights));
    if !digest.value.eq_ignore_ascii_case(&actual) {
        return Err(invalid("SHA-256 mismatch between graph and weights.pack"));
    }
    if take(&mut weights, MAGIC.len())? != MAGIC {
        return Err(invalid("unsupported pack format"));
    }
    let header_length = u32::from_le_bytes(take(&mut weights, 4)?.try_into().unwrap()) as usize;
    let header: Header =
        serde_json::from_slice(take(&mut weights, header_length)?).map_err(invalid)?;
    let graph = model
        .graph
        .as_mut()
        .ok_or_else(|| invalid("missing ONNX graph"))?;
    let mut names = HashSet::new();
    for weight in &header.tensors {
        if !names.insert(&weight.name) {
            return Err(invalid(format_args!(
                "duplicate initializer {}",
                weight.name
            )));
        }
        let initializer = graph
            .initializer
            .iter_mut()
            .find(|tensor| tensor.name == weight.name)
            .ok_or_else(|| invalid(format_args!("{} is missing from the graph", weight.name)))?;
        weight.restore(initializer, &mut weights)?;
    }
    if !weights.is_empty() {
        return Err(invalid("unexpected data after the last tensor"));
    }
    model
        .metadata_props
        .retain(|entry| entry.key != PACK_DIGEST);
    Ok(model.encode_to_vec())
}

impl Weight {
    fn restore(&self, tensor: &mut TensorProto, bytes: &mut &[u8]) -> Result<(), OcrError> {
        let error = |reason| invalid(format_args!("{}: {reason}", self.name));
        if tensor.dims != self.shape
            || tensor.data_type != DataType::Float as i32
            || !tensor.raw_data.is_empty()
            || !tensor.float_data.is_empty()
            || !tensor.external_data.is_empty()
            || tensor.data_location.unwrap_or_default() != 0
            || self.dtype != "float32"
        {
            return Err(error("initializer does not match the FP32 placeholder"));
        }
        if !is_sha256(&self.sha256) {
            return Err(error("invalid original FP32 SHA-256"));
        }

        let dims: Vec<usize> = self
            .shape
            .iter()
            .copied()
            .map(usize::try_from)
            .collect::<Result<_, _>>()
            .map_err(|_| error("invalid dimension"))?;
        if dims.len() < 2 || dims.contains(&0) || self.axis >= dims.len() {
            return Err(error("invalid shape or axis"));
        }
        let elements = dims
            .iter()
            .try_fold(1_usize, |total, &dim| total.checked_mul(dim))
            .ok_or_else(|| error("tensor shape overflows"))?;
        let raw_bytes = elements
            .checked_mul(4)
            .ok_or_else(|| error("FP32 size overflows"))?;
        let bit_count = elements
            .checked_mul(usize::from(self.bits))
            .ok_or_else(|| error("packed size overflows"))?;

        if self.bits == 16 && self.group == 0 {
            let values = take(bytes, bit_count / 8)?;
            reserve(&mut tensor.raw_data, raw_bytes)?;
            for value in values.chunks_exact(2) {
                let value = half_value(value);
                if !value.is_finite() {
                    return Err(error("non-finite FP16 value"));
                }
                tensor.raw_data.extend_from_slice(&value.to_le_bytes());
            }
            return Ok(());
        }
        if !matches!(
            (self.bits, self.group),
            (2 | 3 | 4 | 8, 32 | 64 | 128) | (8, 0)
        ) {
            return Err(error("unsupported bit width or group"));
        }

        let channels = dims[self.axis];
        let width = elements / channels;
        let group = if self.group == 0 { width } else { self.group };
        let groups_per_channel = width.div_ceil(group);
        let num_scales = channels * groups_per_channel;
        let scale_bytes = num_scales
            .checked_mul(2)
            .ok_or_else(|| error("scale size overflows"))?;
        let data = take(bytes, bit_count.div_ceil(8))?;
        let scales = take(bytes, scale_bytes)?;
        // Binary16 rounding can move detector boxes. The compatibility layout
        // also records the exact int8-wo scales so the restored FP32 weights agree.
        let exact_scales = if self.group == 0 {
            Some(take(
                bytes,
                num_scales
                    .checked_mul(4)
                    .ok_or_else(|| error("scale size overflows"))?,
            )?)
        } else {
            None
        };
        let stride: usize = dims[self.axis + 1..].iter().product();

        reserve(&mut tensor.raw_data, raw_bytes)?;
        tensor.raw_data.resize(raw_bytes, 0);
        for (group_index, scale) in scales.chunks_exact(2).enumerate() {
            let scale = match exact_scales {
                Some(exact) => {
                    let offset = group_index * 4;
                    f32::from_le_bytes(exact[offset..offset + 4].try_into().unwrap())
                }
                None => half_value(scale),
            };
            if !scale.is_finite() || scale <= 0.0 {
                return Err(error("invalid scale"));
            }
            let channel = group_index / groups_per_channel;
            let start = (group_index % groups_per_channel) * group;
            let end = (start + group).min(width);
            for index in start..end {
                let code = signed_code(data, channel * width + index, self.bits);
                let value = (f32::from(code) * scale).to_le_bytes();
                let original_index =
                    ((index / stride) * channels + channel) * stride + index % stride;
                let offset = original_index * 4;
                tensor.raw_data[offset..offset + 4].copy_from_slice(&value);
            }
        }
        Ok(())
    }
}

fn reserve(raw: &mut Vec<u8>, size: usize) -> Result<(), OcrError> {
    raw.try_reserve_exact(size).map_err(invalid)
}

fn half_value(bytes: &[u8]) -> f32 {
    f16::from_le_bytes(bytes.try_into().unwrap()).to_f32()
}

fn signed_code(data: &[u8], index: usize, bits: u8) -> i16 {
    let bit_index = index * usize::from(bits);
    let offset = bit_index / 8;
    let shift = (bit_index % 8) as u8;
    let mut code = u16::from(data[offset]);
    if shift + bits > 8 {
        code |= u16::from(data[offset + 1]) << 8;
    }
    let sign = 1i16 << (bits - 1);
    let code = ((code >> shift) as i16) & (2 * sign - 1);
    (code ^ sign) - sign
}

#[cfg(not(target_family = "wasm"))]
pub fn read_model(path: &Path) -> Result<Vec<u8>, OcrError> {
    read_optional_model(path)?
        .ok_or_else(|| OcrError::Model(format!("{}: model file not found", path.display())))
}

/// Read the requested model. A conventional `inference.onnx` path prefers a
/// complete packed pair and supports packed-only directories.
#[cfg(not(target_family = "wasm"))]
pub fn read_optional_model(path: &Path) -> Result<Option<Vec<u8>>, OcrError> {
    fn read(path: &Path) -> Result<Option<Vec<u8>>, OcrError> {
        match std::fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(OcrError::Model(format!("{}: {error}", path.display()))),
        }
    }
    let pack_path = path.with_file_name(PACK_FILE);
    let pack = read(&pack_path)?;
    let sibling = path.with_file_name(GRAPH_FILE);
    let (graph_path, graph) = if path
        .file_name()
        .is_some_and(|name| name == "inference.onnx")
    {
        if pack.is_some() {
            match read(&sibling)? {
                Some(graph) => (sibling.as_path(), Some(graph)),
                None => (path, read(path)?),
            }
        } else {
            match read(path)? {
                Some(graph) => (path, Some(graph)),
                None => (sibling.as_path(), read(&sibling)?),
            }
        }
    } else {
        (path, read(path)?)
    };
    match (graph, pack) {
        (Some(graph), Some(pack)) => unpack_onnx(&graph, &pack).map(Some),
        (Some(_), None)
            if graph_path
                .file_name()
                .is_some_and(|name| name == GRAPH_FILE) =>
        {
            Err(invalid(format_args!("missing {}", pack_path.display())))
        }
        (Some(graph), None) => Ok(Some(graph)),
        (None, Some(_)) => Err(invalid(format_args!("missing {}", graph_path.display()))),
        (None, None) => Ok(None),
    }
}
