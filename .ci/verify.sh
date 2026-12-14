#!/usr/bin/env bash
set -euo pipefail
exec 2>&1
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TERM_COLOR="${CARGO_TERM_COLOR:-always}"
# The model files (about 58 MiB for both languages) are downloaded once per
# runner and reused; tests that need them skip when they are absent.
export CTTS_MODEL_CACHE="${CTTS_MODEL_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/ctts}"

# bindgen runs libclang, which does not get the C library headers that the gcc
# wrapper of the check shell adds on its own: hand it the wrapper's include
# flags and clang's builtin headers.
if [ -z "${BINDGEN_EXTRA_CLANG_ARGS:-}" ] && [ -r "${NIX_CC:-/nonexistent}/nix-support/libc-cflags" ]; then
  BINDGEN_EXTRA_CLANG_ARGS="$(cat "$NIX_CC/nix-support/libc-cflags")"
  for d in "${LIBCLANG_PATH:-/nonexistent}"/clang/*/include; do
    if [ -d "$d" ]; then BINDGEN_EXTRA_CLANG_ARGS="$BINDGEN_EXTRA_CLANG_ARGS -isystem $d"; fi
  done
  export BINDGEN_EXTRA_CLANG_ARGS
fi

# espeak-ng is built from source by espeak-rs-sys, and its data directory path
# must fit the C library's buffer: `.cargo/config.toml` raises that size
# (N_PATH_HOME). cmake does not configure a build tree twice, so a tree that an
# earlier run configured without the flag keeps its old settings and the data
# tool fails again on a long target directory path: drop such a tree once.
target_dir="${CARGO_TARGET_DIR:-target}"
for cache in "$target_dir"/*/build/espeak-rs-sys/*/out/build/CMakeCache.txt; do
  if [ -e "$cache" ] && ! grep -q 'N_PATH_HOME' "$cache"; then
    cargo clean --locked -p espeak-rs-sys
    break
  fi
done

# Retain the exact committed graph used by all locked checks.
cp Cargo.lock "${ARTIFACT_ROOT:?}/Cargo.lock"

rustc --version
cargo fmt --all --check
cargo metadata --locked --format-version 1 > dependency-metadata.json
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
