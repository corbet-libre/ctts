#!/usr/bin/env bash
set -euo pipefail
exec 2>&1
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TERM_COLOR="${CARGO_TERM_COLOR:-always}"
# The model files (about 58 MiB for both languages) are downloaded once per
# runner and reused; tests that need them skip when they are absent.
export CTTS_MODEL_CACHE="${CTTS_MODEL_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/ctts}"

# Retain the exact committed graph used by all locked checks.
cp Cargo.lock "${ARTIFACT_ROOT:?}/Cargo.lock"

rustc --version
cargo fmt --all --check
cargo metadata --locked --format-version 1 > dependency-metadata.json
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
