use crate::OcrError;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Cursor;
use tract_onnx::prelude::tract_ndarray::{Array4, ArrayD};
use tract_onnx::prelude::*;

const PLAN_CACHE_CAPACITY: usize = 8;

type Plan = Arc<TypedRunnableModel>;
type PlanCache = VecDeque<(PlanKey, Plan)>;

#[derive(Debug, Clone, Copy)]
pub enum ModelKind {
    Detector,
    Recognizer,
    Classifier,
    PageOrientation,
}

pub struct Model {
    kind: ModelKind,
    graph: InferenceModel,
    plans: RefCell<Plans>,
}

enum Plans {
    Fixed(Plan),
    Symbolic(Plan),
    Concrete(PlanCache),
}

#[derive(PartialEq, Eq)]
enum PlanKey {
    Image { height: usize, width: usize },
    Width(usize),
}

impl Model {
    pub fn load(onnx_bytes: &[u8], kind: ModelKind) -> Result<Model, OcrError> {
        // The detector's intermediate shape hints refer to the original input symbols.
        let onnx = tract_onnx::onnx().with_ignore_value_info(matches!(kind, ModelKind::Detector));
        let graph = {
            let proto = onnx
                .proto_model_for_read(&mut Cursor::new(onnx_bytes))
                .map_err(model_error)?;
            crate::packed::ensure_unpacked(&proto)?;
            onnx.model_for_proto_model(&proto).map_err(model_error)?
        };
        let plans = match kind {
            ModelKind::Detector => Plans::Concrete(VecDeque::new()),
            ModelKind::Recognizer => {
                let width = graph.sym("W").to_dim();
                let fact = InferenceFact::dt_shape(
                    f32::datum_type(),
                    [1.to_dim(), 3.to_dim(), 48.to_dim(), width],
                );
                match build_plan(&graph, fact) {
                    Ok(plan) => Plans::Symbolic(plan),
                    Err(_) => Plans::Concrete(VecDeque::new()),
                }
            }
            ModelKind::Classifier | ModelKind::PageOrientation => {
                let shape = match kind {
                    ModelKind::PageOrientation => [1, 3, 224, 224],
                    _ => [1, 3, 80, 160],
                };
                let fact = InferenceFact::dt_shape(f32::datum_type(), shape);
                Plans::Fixed(build_plan(&graph, fact).map_err(model_error)?)
            }
        };
        Ok(Model {
            kind,
            graph,
            plans: RefCell::new(plans),
        })
    }

    pub fn run(&self, input: Array4<f32>) -> Result<ArrayD<f32>, OcrError> {
        let shape = input.dim();
        match (self.kind, shape) {
            (ModelKind::Detector, (1, 3, height, width)) if height > 0 && width > 0 => {}
            (ModelKind::Recognizer, (1, 3, 48, width)) if width > 0 => {}
            (ModelKind::Classifier, (1, 3, 80, 160)) => {}
            (ModelKind::PageOrientation, (1, 3, 224, 224)) => {}
            _ => {
                return Err(OcrError::Model(format!(
                    "invalid input shape {shape:?} for {:?}",
                    self.kind
                )));
            }
        }

        let input = input.into_tvalue();
        let mut plans = self.plans.borrow_mut();
        match &mut *plans {
            Plans::Fixed(plan) => run_plan(plan, input),
            Plans::Concrete(cache) => self.run_concrete(cache, input),
            Plans::Symbolic(plan) => match run_plan(plan, input.clone()) {
                Ok(output) => Ok(output),
                Err(symbolic_error) => {
                    let mut cache = VecDeque::new();
                    let output = self.run_concrete(&mut cache, input).map_err(|error| {
                        OcrError::Model(format!(
                            "symbolic recognizer failed ({symbolic_error}). Concrete width failed ({error})"
                        ))
                    })?;
                    *plans = Plans::Concrete(cache);
                    Ok(output)
                }
            },
        }
    }

    pub fn cached_plans(&self) -> usize {
        match &*self.plans.borrow() {
            Plans::Fixed(_) | Plans::Symbolic(_) => 1,
            Plans::Concrete(cache) => cache.len(),
        }
    }

    fn run_concrete(&self, cache: &mut PlanCache, input: TValue) -> Result<ArrayD<f32>, OcrError> {
        let shape = input.shape();
        let key = match self.kind {
            ModelKind::Recognizer => PlanKey::Width(shape[3]),
            _ => PlanKey::Image {
                height: shape[2],
                width: shape[3],
            },
        };

        if let Some(index) = cache.iter().position(|(cached_key, _)| *cached_key == key) {
            let entry = cache.remove(index).expect("cache entry was found");
            let output = run_plan(&entry.1, input);
            cache.push_back(entry);
            return output;
        }

        let fact = InferenceFact::dt_shape(f32::datum_type(), shape.iter().copied());
        let plan = build_plan(&self.graph, fact).map_err(model_error)?;
        let output = run_plan(&plan, input)?;
        // The front is the least recently used entry.
        if cache.len() == PLAN_CACHE_CAPACITY {
            cache.pop_front();
        }
        cache.push_back((key, plan));
        Ok(output)
    }
}

fn build_plan(graph: &InferenceModel, fact: InferenceFact) -> TractResult<Plan> {
    graph
        .clone()
        .with_input_fact(0, fact)?
        .into_optimized()?
        .into_runnable()
}

fn run_plan(plan: &Plan, input: TValue) -> Result<ArrayD<f32>, OcrError> {
    let outputs = plan.run(tvec![input]).map_err(model_error)?;
    let output = outputs
        .first()
        .ok_or_else(|| OcrError::Model("model produced no outputs".into()))?;
    Ok(output
        .to_plain_array_view::<f32>()
        .map_err(model_error)?
        .to_owned())
}

fn model_error(error: TractError) -> OcrError {
    OcrError::Model(format!("{error:#}"))
}
