import test from "node:test";
import assert from "node:assert/strict";

import { prepareStdioForWasi, resolveStdioFd } from "./hx-wasi-stdio.mjs";

test("resolveStdioFd prefers stream fd when present", () => {
  assert.equal(resolveStdioFd({ fd: 9 }, 0), 9);
  assert.equal(resolveStdioFd({}, 1), 1);
});

test("prepareStdioForWasi resumes stdin and toggles raw mode for TTY streams", () => {
  const calls = [];
  const cleanup = prepareStdioForWasi({
    stdin: {
      fd: 0,
      isTTY: true,
      resume() {
        calls.push("resume");
      },
      setRawMode(value) {
        calls.push(`raw:${value}`);
      },
      pause() {
        calls.push("pause");
      },
    },
  });

  cleanup();

  assert.deepEqual(calls, ["resume", "raw:true", "raw:false", "pause"]);
});

test("prepareStdioForWasi tolerates missing stdin methods", () => {
  const cleanup = prepareStdioForWasi({
    stdin: {
      isTTY: false,
    },
  });

  assert.doesNotThrow(() => cleanup());
});
