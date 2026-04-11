# Helix WASI + restty

`hx` can now be built as `wasm32-wasip1` and launched inside `restty`'s WebContainer backend through Node's `WASI` runtime.

## Build

```sh
cargo build -p helix-term --bin hx --target wasm32-wasip1 --no-default-features --release
contrib/restty/prepare-wasi-bundle.sh
```

This creates:

- `contrib/restty/dist/hx.wasm`
- `contrib/restty/dist/hx-wasi-runner.mjs`
- `contrib/restty/dist/runtime/`

## Run From restty WebContainer

Put the bundle directory into the WebContainer workspace, then start:

```sh
node hx-wasi-runner.mjs ./hx.wasm
```

If you want a quick smoke test:

```sh
node hx-wasi-runner.mjs ./hx.wasm --version
```

Recommended environment:

```txt
TERM=xterm-256color
COLORTERM=truecolor
HELIX_RUNTIME=/runtime
```

`restty` already supplies `COLUMNS` and `LINES` to spawned commands. The current WASI port reads those values for terminal size.

## Current Gaps

- LSP and DAP are disabled on `wasi`.
- Shell commands, external URL opening, and suspend are disabled on `wasi`.
- Resize handling is currently fixed to the launch-time `COLUMNS` / `LINES` view unless the launcher updates them and restarts the process.
