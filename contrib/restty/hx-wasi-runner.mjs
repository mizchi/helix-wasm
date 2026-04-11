import { mkdir, readFile, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { WASI } from "node:wasi";

import { prepareStdioForWasi, resolveStdioFd } from "./hx-wasi-stdio.mjs";

async function main() {
  const [, , wasmPathArg, ...programArgs] = process.argv;
  if (!wasmPathArg) {
    console.error("usage: node contrib/restty/hx-wasi-runner.mjs <hx.wasm> [args...]");
    process.exit(1);
  }

  const cwd = process.cwd();
  const wasmPath = path.resolve(cwd, wasmPathArg);
  const tmpRoot = path.join(os.tmpdir(), "helix-restty-wasi");
  const homeDir = path.join(tmpRoot, "home");
  const configDir = path.join(tmpRoot, "config");
  const cacheDir = path.join(tmpRoot, "cache");
  const dataDir = path.join(tmpRoot, "data");
  const stateDir = path.join(tmpRoot, "state");
  const helixDataDir = path.join(dataDir, "helix");

  await Promise.all([
    mkdir(homeDir, { recursive: true }),
    mkdir(configDir, { recursive: true }),
    mkdir(cacheDir, { recursive: true }),
    mkdir(dataDir, { recursive: true }),
    mkdir(stateDir, { recursive: true }),
    mkdir(helixDataDir, { recursive: true }),
  ]);

  await writeFile(path.join(helixDataDir, "trusted_workspaces"), "/\n", "utf8");

  const env = {
    ...process.env,
    TERM: process.env.TERM || "xterm-256color",
    COLORTERM: process.env.COLORTERM || "truecolor",
    HELIX_RUNTIME: "/runtime",
    HOME: "/tmp/home",
    XDG_CONFIG_HOME: "/tmp/config",
    XDG_CACHE_HOME: "/tmp/cache",
    XDG_DATA_HOME: "/tmp/data",
    XDG_STATE_HOME: "/tmp/state",
    PWD: "/",
  };

  const cleanupStdio = prepareStdioForWasi(process);
  try {
    const wasi = new WASI({
      version: "preview1",
      args: ["hx", ...programArgs],
      env,
      preopens: {
        "/": cwd,
        "/tmp": tmpRoot,
      },
      stdin: resolveStdioFd(process.stdin, 0),
      stdout: resolveStdioFd(process.stdout, 1),
      stderr: resolveStdioFd(process.stderr, 2),
      returnOnExit: true,
    });

    const wasmBytes = await readFile(wasmPath);
    const module = await WebAssembly.compile(wasmBytes);
    const instance = await WebAssembly.instantiate(module, wasi.getImportObject());
    const exitCode = wasi.start(instance);
    process.exit(exitCode);
  } finally {
    cleanupStdio();
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
