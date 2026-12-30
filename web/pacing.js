// Macroquad 0.4.16's quad_net plugin assigns this in strict mode.
// Declare the legacy global before loading the unmodified, pinned bundle.
var register_plugin;

// Pace the engine's RAF callbacks at 60 Hz without blocking input or audio.
// Retain cancellation so Miniquad's scheduled updates still work correctly.
(() => {
  // Capture the engine's audio contexts without changing the vendored loader.
  // Browsers require resume() to run directly inside an input gesture.
  window.driveAudio = new Set();
  const NativeAudio = window.AudioContext || window.webkitAudioContext;
  if (NativeAudio) {
    const TrackedAudio = class extends NativeAudio {
      constructor(...args) { super(...args); window.driveAudio.add(this); }
    };
    window.AudioContext = TrackedAudio;
    window.webkitAudioContext = TrackedAudio;
  }
  const request = window.requestAnimationFrame.bind(window);
  const cancel = window.cancelAnimationFrame.bind(window);
  const jobs = new Map();
  const interval = 1000 / 60;
  let deadline = 0, nextID = 1;
  window.requestAnimationFrame = callback => {
    const id = nextID++;
    const tick = now => {
      if (deadline && now < deadline - 0.15) {
        jobs.set(id, request(tick));
        return;
      }
      deadline = !deadline || now - deadline > interval ? now + interval : deadline + interval;
      jobs.delete(id);
      callback(now);
    };
    jobs.set(id, request(tick));
    return id;
  };
  window.cancelAnimationFrame = id => {
    if (jobs.has(id)) cancel(jobs.get(id));
    jobs.delete(id);
  };
  document.addEventListener("visibilitychange", () => { deadline = 0; });
})();
