// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
// Copyright 2026 Julian Y. Richard Corbet

//! ONNX Runtime as the [`Backend`](crate::select::Backend): one execution
//! provider per [`Accelerator`], each behind the Cargo feature that compiles
//! it in. This file holds every provider-specific line.

use crate::device::{Accelerator, Platform};
use crate::select::{Backend, Presence, Rendered, Runner, Utterance};
#[allow(unused_imports)]
use ort::ep::{ExecutionProvider, ExecutionProviderDispatch};
use ort::session::{Session, builder::GraphOptimizationLevel};
use ort::value::Tensor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static ENV: OnceLock<Result<ort::environment::Environment, String>> = OnceLock::new();

/// ONNX Runtime allows one environment per process; ctts creates it on first
/// use. An application that creates its own `ort` environment first must do
/// so before opening a `LocalTts` and gets an error here.
pub(crate) fn env() -> Result<&'static ort::environment::Environment, String> {
    ENV.get_or_init(|| {
        ort::environment::init()
            .with_name("ctts")
            .with_telemetry(false)
            .build()
            .map_err(|e| e.to_string())
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// The execution providers that make up `a`, or `None` when this build was
/// compiled without them. The CPU has none: it is the runtime's default.
fn providers(a: Accelerator) -> Option<Vec<ExecutionProviderDispatch>> {
    // Every provider is registered with `error_on_failure`: a provider that
    // cannot start is an error here, not a silent run on the CPU.
    match a {
        Accelerator::Cpu => Some(vec![]),
        #[cfg(feature = "webgpu")]
        Accelerator::WebGpu => Some(vec![ort::ep::WebGPU::default().build().error_on_failure()]),
        #[cfg(feature = "cuda")]
        Accelerator::Cuda => Some(vec![ort::ep::CUDA::default().build().error_on_failure()]),
        #[cfg(feature = "tensorrt")]
        Accelerator::TensorRt => Some(vec![
            ort::ep::TensorRT::default().build().error_on_failure(),
            ort::ep::CUDA::default().build(),
        ]),
        #[cfg(feature = "directml")]
        Accelerator::DirectMl => Some(vec![
            ort::ep::DirectML::default()
                .with_device_filter(ort::ep::directml::DeviceFilter::Gpu)
                .build()
                .error_on_failure(),
        ]),
        #[cfg(feature = "directml")]
        Accelerator::DirectMlNpu => Some(vec![
            ort::ep::DirectML::default()
                .with_device_filter(ort::ep::directml::DeviceFilter::Npu)
                .build()
                .error_on_failure(),
        ]),
        #[cfg(feature = "coreml")]
        Accelerator::CoreMl => Some(vec![
            ort::ep::CoreML::default()
                .with_compute_units(ort::ep::coreml::ComputeUnits::CPUAndNeuralEngine)
                .build()
                .error_on_failure(),
        ]),
        #[cfg(feature = "openvino")]
        Accelerator::OpenVinoNpu => Some(vec![
            ort::ep::OpenVINO::default()
                .with_device_type("NPU")
                .build()
                .error_on_failure(),
        ]),
        #[cfg(feature = "openvino")]
        Accelerator::OpenVinoGpu => Some(vec![
            ort::ep::OpenVINO::default()
                .with_device_type("GPU")
                .build()
                .error_on_failure(),
        ]),
        #[cfg(feature = "openvino")]
        Accelerator::OpenVinoCpu => Some(vec![
            ort::ep::OpenVINO::default()
                .with_device_type("CPU")
                .build()
                .error_on_failure(),
        ]),
        #[cfg(feature = "migraphx")]
        Accelerator::MiGraphX => Some(vec![
            ort::ep::MIGraphX::default().build().error_on_failure(),
        ]),
        #[cfg(feature = "qnn")]
        Accelerator::Qnn => Some(vec![
            ort::ep::QNN::default()
                .with_backend_path(if cfg!(windows) {
                    "QnnHtp.dll"
                } else {
                    "libQnnHtp.so"
                })
                .build()
                .error_on_failure(),
        ]),
        #[allow(unreachable_patterns)]
        _ => None,
    }
}

/// Whether the loaded ONNX Runtime was built with the provider `a` needs.
fn runtime_has(a: Accelerator) -> bool {
    match a {
        Accelerator::Cpu => true,
        #[cfg(feature = "webgpu")]
        Accelerator::WebGpu => ort::ep::WebGPU::is_available().unwrap_or(false),
        #[cfg(feature = "cuda")]
        Accelerator::Cuda => ort::ep::CUDA::is_available().unwrap_or(false),
        #[cfg(feature = "tensorrt")]
        Accelerator::TensorRt => ort::ep::TensorRT::is_available().unwrap_or(false),
        #[cfg(feature = "directml")]
        Accelerator::DirectMl | Accelerator::DirectMlNpu => {
            ort::ep::DirectML::is_available().unwrap_or(false)
        }
        #[cfg(feature = "coreml")]
        Accelerator::CoreMl => ort::ep::CoreML::is_available().unwrap_or(false),
        #[cfg(feature = "openvino")]
        Accelerator::OpenVinoNpu | Accelerator::OpenVinoGpu | Accelerator::OpenVinoCpu => {
            ort::ep::OpenVINO::is_available().unwrap_or(false)
        }
        #[cfg(feature = "migraphx")]
        Accelerator::MiGraphX => ort::ep::MIGraphX::is_available().unwrap_or(false),
        #[cfg(feature = "qnn")]
        Accelerator::Qnn => ort::ep::QNN::is_available().unwrap_or(false),
        #[allow(unreachable_patterns)]
        _ => false,
    }
}

/// A model file and how to open it.
pub(crate) struct OrtBackend {
    pub model: PathBuf,
    pub threads: usize,
    pub platform: Platform,
}

/// Open `path` on the CPU with one thread and run `f` with the session: used
/// by the letter-to-sound network, which is tiny.
pub(crate) fn cpu_session(path: &Path, threads: usize) -> Result<Session, String> {
    let env = env()?;
    let mut b = Session::builder(env).map_err(es)?;
    b = b
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(es)?;
    b = b.with_intra_threads(threads.max(1)).map_err(es)?;
    b = b.with_inter_threads(1).map_err(es)?;
    b.commit_from_file(path).map_err(es)
}

impl Backend for OrtBackend {
    fn compiled(&self, a: Accelerator) -> bool {
        if providers(a).is_none() {
            return false;
        }
        // With a dynamically loaded runtime the first call may fail to load
        // the library; that is "not available", never a crash.
        catch_unwind(AssertUnwindSafe(|| env().is_ok() && runtime_has(a))).unwrap_or(false)
    }

    fn presence(&self, a: Accelerator) -> Presence {
        crate::probe::presence(a, self.platform)
    }

    fn open(&self, a: Accelerator) -> Result<Box<dyn Runner>, String> {
        let eps = providers(a).ok_or_else(|| format!("{a} is not compiled into this build"))?;
        let env = env()?;
        let mut b = Session::builder(env).map_err(es)?;
        b = b
            .with_optimization_level(if a == Accelerator::Cpu {
                GraphOptimizationLevel::Level3
            } else {
                GraphOptimizationLevel::All
            })
            .map_err(es)?;
        if self.threads > 0 {
            b = b.with_intra_threads(self.threads).map_err(es)?;
        }
        b = b.with_inter_threads(1).map_err(es)?;
        if matches!(a, Accelerator::DirectMl | Accelerator::DirectMlNpu) {
            b = b.with_memory_pattern(false).map_err(es)?;
            b = b.with_parallel_execution(false).map_err(es)?;
        }
        if !eps.is_empty() {
            b = b.with_execution_providers(eps).map_err(es)?;
        }
        let session = b.commit_from_file(&self.model).map_err(es)?;
        Ok(Box::new(OrtRunner {
            session: Mutex::new(session),
        }))
    }
}

pub(crate) struct OrtRunner {
    session: Mutex<Session>,
}

impl Runner for OrtRunner {
    fn run(&self, u: &Utterance) -> Result<Rendered, String> {
        let n = u.tokens.len();
        if n == 0 || u.stress.len() != n {
            return Err("empty or inconsistent utterance".into());
        }
        let mut session = self
            .session
            .lock()
            .map_err(|_| "session lock poisoned".to_string())?;
        let outputs = session
            .run(ort::inputs![
                "tokens" => Tensor::from_array(([1usize, n], u.tokens.clone())).map_err(es)?,
                "stress" => Tensor::from_array(([1usize, n], u.stress.clone())).map_err(es)?,
                "voice" => Tensor::from_array(([1usize], vec![u.voice])).map_err(es)?,
                "speed" => Tensor::from_array(([1usize], vec![u.speed])).map_err(es)?,
                "pitch_shift" => Tensor::from_array(([1usize], vec![0.0f32])).map_err(es)?,
                "pitch_range" => Tensor::from_array(([1usize], vec![1.0f32])).map_err(es)?,
            ])
            .map_err(es)?;
        let (_, audio) = outputs["audio"].try_extract_tensor::<f32>().map_err(es)?;
        let (_, dur) = outputs["durations"]
            .try_extract_tensor::<i64>()
            .map_err(es)?;
        Ok(Rendered {
            samples: audio.to_vec(),
            durations: dur.to_vec(),
        })
    }

    fn end_profile(&self) -> Option<String> {
        None
    }
}

pub(crate) fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}
