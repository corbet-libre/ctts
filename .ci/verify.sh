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

# espeak-ng's data build runs the tool it has just compiled, and that tool
# aborts under the fortify hardening ("buffer overflow detected") that the gcc
# wrapper of the check shell enables by default: drop it for this check.
if [ -n "${NIX_HARDENING_ENABLE:-}" ]; then
  hardening=
  for h in $NIX_HARDENING_ENABLE; do
    case "$h" in fortify | fortify3) ;; *) hardening="$hardening $h" ;; esac
  done
  export NIX_HARDENING_ENABLE="${hardening# }"
fi

# A build tree of espeak-rs-sys that was configured before the hardening was
# dropped keeps the tool compiled with it, and cmake skips the configured
# project: clean that one package once per target directory.
target_dir="${CARGO_TARGET_DIR:-target}"
if [ ! -e "$target_dir/.espeak-nofortify" ]; then
  cargo clean --locked -p espeak-rs-sys
  mkdir -p "$target_dir"
  : > "$target_dir/.espeak-nofortify"
fi

# Retain the exact committed graph used by all locked checks.
cp Cargo.lock "${ARTIFACT_ROOT:?}/Cargo.lock"

rustc --version
cargo fmt --all --check
cargo metadata --locked --format-version 1 > dependency-metadata.json
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
