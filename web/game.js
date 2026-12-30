"use strict";
(() => {
  const view = document.querySelector("#glcanvas");
  const loading = document.querySelector("#loading");
  const message = document.querySelector("#message");
  const enter = document.querySelector("#enter");
  const controls = document.querySelector("#controls");
  let pending = 0, unfocused = false, lostFocus = false, ready = false;
  const state = window.sunsetDrive = { ready: false, phase: "loading", frames: 0, score: 0, coins: 0, speed: 0 };
  const fail = error => {
    loading.hidden = false;
    enter.hidden = true;
    message.textContent = "Unable to start the game.";
    document.querySelector("#hint").textContent = String(error?.message || error);
    state.error = String(error?.message || error);
  };
  window.addEventListener("error", event => fail(event.error || event.message));
  window.addEventListener("unhandledrejection", event => fail(event.reason));
  view.addEventListener("webglcontextlost", event => {
    event.preventDefault();
    fail("Graphics context lost. Reload this page to restart.");
  });
  const timeout = setTimeout(() => {
    if (!ready) fail("Loading took too long. Check the connection and reload; see the browser console for details.");
  }, 60000);
  function resumeAudio() {
    // quad-snd also resumes on keyboard/pointer gestures. This call handles
    // the accessible Enter button and touch controls directly.
    for (const audio of window.driveAudio) audio.resume().catch(console.warn);
  }
  miniquad_add_plugin({
    name: "sunset_drive", version: 1,
    register_plugin: imports => {
      imports.env.drive_commands = () => {
        const result = pending | ((document.hidden || unfocused || lostFocus) ? 32 : 0);
        pending = 0;
        lostFocus = false;
        return result;
      };
      imports.env.drive_ready = () => {
        clearTimeout(timeout);
        ready = state.ready = true;
        message.textContent = "The road is ready.";
        enter.hidden = false;
      };
      imports.env.drive_report = (phase, score, coins, speed) => {
        state.phase = ["menu", "driving", "paused", "crashed"][phase];
        state.score = score; state.coins = coins; state.speed = speed;
        state.frames++;
        document.querySelector("#start").hidden = phase === 1 || phase === 2;
        document.querySelector("#start").textContent = phase === 3 ? "Retry" : "Start";
        document.querySelector("#pause").hidden = phase === 0 || phase === 3;
        document.querySelector("#pause").textContent = phase === 2 ? "Resume" : "Pause";
      }
    }
  });
  enter.addEventListener("click", () => {
    resumeAudio();
    loading.hidden = true;
    controls.hidden = false;
    view.focus();
  });
  controls.addEventListener("click", event => {
    const button = event.target.closest("[data-command]");
    if (!button) return;
    resumeAudio();
    pending |= Number(button.dataset.command);
    view.focus();
  });
  let touchX = null;
  view.addEventListener("pointerdown", event => {
    if (event.pointerType !== "mouse") touchX = event.clientX;
    resumeAudio();
    view.focus();
  });
  view.addEventListener("pointerup", event => {
    if (touchX === null) return;
    const dx = event.clientX - touchX;
    touchX = null;
    if (Math.abs(dx) > 28) pending |= dx < 0 ? 2 : 4;
  });
  view.addEventListener("pointercancel", () => { touchX = null; });
  document.querySelector("#fullscreen").addEventListener("click", async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await document.documentElement.requestFullscreen();
      view.focus();
    } catch { document.querySelector("#fullscreen").textContent = "Unavailable"; }
  });
  function silence() {
    lostFocus = true;
    pending = 0;
    for (const audio of window.driveAudio) audio.suspend().catch(console.warn);
  }
  window.addEventListener("blur", () => { unfocused = true; silence(); });
  window.addEventListener("focus", () => { unfocused = false; });
  document.addEventListener("visibilitychange", () => { if (document.hidden) silence(); });
  document.addEventListener("keydown", resumeAudio);
  // Loader, shaders, fonts and audio are served locally; no CDN dependency.
  load("sunset_drive.wasm");
})();
