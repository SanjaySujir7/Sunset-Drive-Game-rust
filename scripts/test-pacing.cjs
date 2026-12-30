// No dependencies: exercise browser pacing against simulated refresh clocks.
const { readFileSync } = require("node:fs");
const { runInNewContext } = require("node:vm");
const assert = require("node:assert/strict");
const source = readFileSync(require("node:path").join(__dirname, "../web/pacing.js"), "utf8");
for (const hz of [30, 60, 75, 120, 144, 240]) {
  let id = 0, count = 0;
  const queue = new Map(), listeners = {};
  const window = {
    requestAnimationFrame(fn) { queue.set(++id, fn); return id; },
    cancelAnimationFrame(key) { queue.delete(key); },
  };
  runInNewContext(source, { window, document: { addEventListener(name, fn) { listeners[name] = fn; } } });
  const frame = () => { count++; window.requestAnimationFrame(frame); };
  window.requestAnimationFrame(frame);
  for (let i = 1; i <= hz * 10; i++) {
    const callbacks = [...queue.values()];
    queue.clear();
    for (const callback of callbacks) callback(i * 1000 / hz);
  }
  assert.ok(Math.abs(count / 10 - Math.min(60, hz)) < 0.3, `${hz}Hz: ${count / 10}fps`);
  const canceled = window.requestAnimationFrame(() => assert.fail("Canceled callback ran"));
  window.cancelAnimationFrame(canceled);
  listeners.visibilitychange();
  for (const callback of [...queue.values()]) callback(60000);
  console.log(`${hz} Hz display: ${(count - 1) / 10} FPS; cancellation and tab-return OK`);
}
