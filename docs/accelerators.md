# Accelerators: tiny-voca voices on the hardware the device has

`ctts-local` reuses the design of `cmbd-local` (docs/accelerators.md there):
ONNX Runtime on every device, an execution provider per accelerator behind a
Cargo feature, one setting `auto | gpu | npu | cpu | <name>`, a canary check
on every accelerator that opens, a step by step fallback to the CPU and a
recorded `Selection` that says what was chosen and why. The files
`device.rs` and `probe.rs` are copies of cmbd's; `select.rs` differs only in
what a runner takes and returns (phonemes in, samples and frame durations
out). To share the code instead, `device.rs`, `probe.rs` and the generic part
of `select.rs` would move into a common crate (say `cdev`) that both depend
on, with `Runner` made generic over its input and output types; cmbd was not
changed.

## Decision: `auto` is the CPU

The voices have 4.5 M parameters and run 60 to 110 times faster than real
time on 4 CPU threads. At batch size 1 the GPU does not help:

| Model | CPU 4 threads | WebGPU (RX 6800, Vulkan) | note |
|---|---|---|---|
| English F2, six texts | 57 to 100 xRT | 51 xRT | loaded machine, same moment 57 vs 51 |
| German F2, six texts | 51 to 58 xRT | 14.5 to 19 xRT | three alternating runs |

Both opened and passed the canary (the predicted frame durations equal the
CPU's: 267 and 291 frames for the two fixed sentences). So `auto` is
`[cpu]` followed by the accelerators as a fallback only; `gpu` asks for the
GPU explicitly (`cuda`, `webgpu`, `openvino-gpu`, ...), `npu` for an NPU.
Measured numbers fluctuate by about 30 % because other jobs share the
machine and the GPU.

## What was and was not run

| Method | State |
|---|---|
| CPU (ONNX Runtime) | **measured**, default build |
| WebGPU (Dawn over Vulkan) on the RX 6800 | **measured**: initialises, passes the canary, slower than the CPU |
| CUDA, DirectML, OpenVINO NPU/GPU, Core ML, MIGraphX, QNN | compiled behind features as in cmbd (the code is cmbd's), **never ran** on real hardware here |

## Building with the WebGPU provider

```
XDG_CACHE_HOME=$PWD/target-gpu/xdg cargo build --release -p ctts-lab --features webgpu
LD_LIBRARY_PATH=target-gpu/release target-gpu/release/ctts-lab selection --device webgpu
```

The binary needs `libwebgpu_dawn.so` (12 MB, copied beside it by the `ort`
build) and the system Vulkan loader. Under the csandbox cargo shim the `ort`
build downloads into `$XDG_CACHE_HOME/dfbin`; point it inside the worktree or
the symlink beside the binary dangles when the sandbox's tmpfs home goes away.

## Browser (WebAssembly)

* `ctts` (types, normalisation, splitting, WAV, resampling, `Speaker`)
  depends on nothing but `std` and builds for `wasm32-unknown-unknown`
  (checked: `cargo check -p ctts --target wasm32-unknown-unknown`).
* The text front ends in `ctts-local/src/frontend` are pure Rust (they use
  `serde_json`); the German letter-to-sound network runs through ONNX, the
  English one is plain Rust. They would build for wasm32 once split into a
  crate without the `ort` dependency (today they sit beside it).
* The tiny-voca ONNX file is stated to run in onnxruntime-web (WebAssembly);
  the card reports the output within 0.6 % of the peak of PyTorch's. A
  browser build therefore needs: the front end crate on wasm32, onnxruntime-web
  (or `ort` with its web backend) instead of the native `ort`, and the 25 to
  32 MiB model files fetched by the page. Not built or run here.
