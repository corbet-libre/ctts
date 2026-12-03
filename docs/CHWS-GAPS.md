# What ctts needed from chws and cnnx and did not find

Found while porting ctts-local onto chws and cnnx at `8a4a2a0` (neither was
changed). Each item says what, why, a proposed signature, and the local
workaround that is in place.

## 1. A model's own `auto` order

**What.** `chws::plan(Auto, ..)` always puts the accelerators before the CPU.
For the 4.5 M parameter voices of ctts that is the wrong order: measured on the
RX 6800 the WebGPU path is 2 to 4 times slower than the CPU at batch size 1
(docs/accelerators.md), and it takes a share of a GPU other workloads use.

**Why it belongs in chws.** Any small model has this property; cstt's VAD
will too. A library should say "the CPU is enough for this model" without
reimplementing selection.

**Proposed.** A field on the open options or a `select` variant:

```rust
pub enum AutoOrder { AcceleratorsFirst /* default */, CpuFirst }
pub struct SelectOptions { pub auto: AutoOrder }
pub fn select_with(request, platform, backend, model, opts, select_opts, verify) -> ...
// or: pub fn plan_with(request: DeviceRequest, p: Platform, auto: AutoOrder) -> Vec<Accelerator>
```
`CpuFirst` is `[Cpu, <the accelerators>]`, so a failing CPU provider still
falls back.

**Workaround.** `choose_device` in `crates/ctts-local/src/lib.rs`: for `auto`
it selects `Only(Cpu)` first and, only if that fails, runs chws's own `auto`;
it then sets `selection.request = Auto` (a public field) so the record keeps
what the caller asked. The attempt list of an `auto` run therefore shows the
CPU only, not the accelerators that were never tried.

## 2. Integer outputs compare exactly; no per-output sanity check

**What.** `conformance::compare` requires integer tensors to be equal
(`"values differ"`), and a `Case` can only compare an output with a recorded
one. The voice model returns `durations` (int64 frames per token, deterministic
but possibly one frame different on another device after rounding) and `audio`
(random noise in the waveform, so it can never equal a recording).

**Why.** Every model with a sampling or noise output, and every one with an
integer output that a device may round differently, needs a bound instead of
equality.

**Proposed.**
```rust
pub struct Tolerance { pub min_cosine: f32, pub max_abs: Option<f32>, pub max_abs_int: i64 /* default 0 */ }
pub struct Case { /* ... */ pub sanity: Vec<(String, fn(&Tensor) -> Result<(), String>)> }
```
`sanity` runs on named outputs that have no `expected` (finite, not silent,
length equals the sum of `durations` times the hop).

**Workaround.** `canary.rs` keeps its own check: finite and not silent audio,
`samples = frames * 256` within two frames, total frames within 3 % of the CPU
reference (267 for the English canary text, 291 for the German one). It does
not use `Case` or `verifier`. The recorded per-token baseline
(`crates/ctts-local/tests/frames-baseline.tsv`) is compared in a test instead.

## 3. Nothing else blocked the port

Observations that are not gaps:

* `Session::run` takes `&Tensor` and cnnx copies the data into ONNX Runtime on
  every call. For ctts (at most 480 tokens per call) the cost is not
  measurable: 104 to 114 times real time after the port against 100 before.
* `Store`/`Pack` cover everything `fetch.rs` did; the directory layout
  (`<cache>/tinyvoca-en/model.onnx`, ...) is unchanged, so existing caches work.
* `chws::select::fake` is public, which made the selection tests possible
  without a runtime.
