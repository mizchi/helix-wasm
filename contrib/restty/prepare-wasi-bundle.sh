#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
OUT_DIR=${1:-"$ROOT/contrib/restty/dist"}
WASM_PATH=${WASM_PATH:-"$ROOT/target/wasm32-wasip1/release/hx.wasm"}

mkdir -p "$OUT_DIR"

cp "$WASM_PATH" "$OUT_DIR/hx.wasm"
cp "$ROOT/contrib/restty/hx-wasi-bridge.mjs" "$OUT_DIR/hx-wasi-bridge.mjs"
cp "$ROOT/contrib/restty/hx-wasi-stdio.mjs" "$OUT_DIR/hx-wasi-stdio.mjs"
cp "$ROOT/contrib/restty/hx-wasi-runner.mjs" "$OUT_DIR/hx-wasi-runner.mjs"

if [ "${INCLUDE_RUNTIME:-0}" = "1" ]; then
  mkdir -p "$OUT_DIR/runtime"
  cp -R "$ROOT/runtime/themes" "$OUT_DIR/runtime/themes"
  cp -R "$ROOT/runtime/queries" "$OUT_DIR/runtime/queries"
  cp "$ROOT/runtime/tutor" "$OUT_DIR/runtime/tutor"

  if [ "${INCLUDE_GRAMMARS:-0}" = "1" ]; then
    cp -R "$ROOT/runtime/grammars" "$OUT_DIR/runtime/grammars"
  fi
fi

printf 'prepared restty bundle: %s\n' "$OUT_DIR"
