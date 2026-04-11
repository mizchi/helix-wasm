import { spawn } from "node:child_process";
import process from "node:process";

function prepareBridgeStdin(processLike) {
  const stdin = processLike.stdin;
  if (!stdin) {
    return () => {};
  }

  stdin.resume?.();

  let rawModeEnabled = false;
  if (stdin.isTTY && typeof stdin.setRawMode === "function") {
    stdin.setRawMode(true);
    rawModeEnabled = true;
  }

  return () => {
    if (rawModeEnabled) {
      stdin.setRawMode?.(false);
    }
    stdin.pause?.();
  };
}

async function main() {
  const [, , ...nodeArgs] = process.argv;
  if (nodeArgs.length === 0) {
    console.error("usage: node contrib/restty/hx-wasi-bridge.mjs <node-args...>");
    process.exit(1);
  }

  const cleanupStdin = prepareBridgeStdin(process);
  const child = spawn(process.execPath, nodeArgs, {
    stdio: ["pipe", "pipe", "pipe"],
    env: process.env,
  });

  process.stdin.on("data", (chunk) => {
    if (!child.stdin.destroyed) {
      child.stdin.write(chunk);
    }
  });
  process.stdin.on("end", () => {
    child.stdin.end();
  });
  process.stdin.on("error", () => {
    // ignore bridge stdin errors and let the child lifecycle decide exit
  });

  child.stdout.on("data", (chunk) => {
    process.stdout.write(chunk);
  });
  child.stderr.on("data", (chunk) => {
    process.stderr.write(chunk);
  });

  child.stdin.on("error", () => {
    // ignore write-after-close races during shutdown
  });

  for (const signal of ["SIGINT", "SIGTERM"]) {
    process.on(signal, () => {
      child.kill(signal);
    });
  }

  const exitCode = await new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code, signal) => {
      if (signal) {
        resolve(1);
        return;
      }
      resolve(code ?? 0);
    });
  });

  cleanupStdin();
  process.exit(exitCode);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
