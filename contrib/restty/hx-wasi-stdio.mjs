export function resolveStdioFd(stream, fallback) {
  return typeof stream?.fd === "number" ? stream.fd : fallback;
}

export function prepareStdioForWasi(processLike) {
  const stdin = processLike?.stdin;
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
