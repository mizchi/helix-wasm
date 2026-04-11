import test from "node:test";
import assert from "node:assert/strict";
import { once } from "node:events";
import { spawn } from "node:child_process";

test("hx-wasi-bridge forwards stdin into a child process pipe", async () => {
  const child = spawn(process.execPath, [
    "contrib/restty/hx-wasi-bridge.mjs",
    "-e",
    [
      "const fs = require('node:fs');",
      "const buf = Buffer.alloc(1);",
      "const n = fs.readSync(0, buf, 0, 1, null);",
      "console.log(`READ:${n}:${buf[0]}`);",
    ].join(" "),
  ]);

  let stdout = "";
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", (chunk) => {
    stdout += chunk;
  });

  child.stdin.write("A");
  child.stdin.end();

  const [code] = await once(child, "exit");
  assert.equal(code, 0);
  assert.match(stdout, /READ:1:65/);
});
