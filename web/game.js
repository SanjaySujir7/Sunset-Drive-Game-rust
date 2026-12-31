"use strict";
(() => {
  const view = document.querySelector("#glcanvas");
  const loading = document.querySelector("#loading");
  const message = document.querySelector("#message");
  const hint = document.querySelector("#hint");
  const ui = document.querySelector("#ui");
  const start = document.querySelector("#start");
  const startLabel = document.querySelector("#start-label");
  const pause = document.querySelector("#pause");
  const pauseLabel = document.querySelector("#pause-label");
  const sound = document.querySelector("#sound");
  const soundLabel = document.querySelector("#sound-label");
  const fullscreen = document.querySelector("#fullscreen");
  const fullscreenLabel = document.querySelector("#fullscreen-label");

  let pending = 0;
  let unfocused = false;
  let lostFocus = false;
  let ready = false;
  let audioUnlocked = false;
  let phase = -1;
  let mutedState = null;
  const state = window.sunsetDrive = {
    ready: false, phase: "loading", frames: 0, score: 0, coins: 0, speed: 0, muted: false,
    engine: "off", engineRev: 0, engineLevel: 0,
  };

  const fail = error => {
    loading.hidden = false;
    loading.classList.remove("is-leaving");
    loading.classList.add("failed");
    ui.hidden = true;
    message.textContent = "Unable to start the game.";
    hint.textContent = String(error?.message || error);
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

  // ---------- Audio ----------
  // Browsers keep WebAudio suspended until a user gesture. The game starts
  // directly in its menu, so resume tracked contexts on the first interaction.
  function resumeAudio() {
    for (const audio of window.driveAudio || []) {
      if (audio.state !== "running") audio.resume().catch(() => {});
    }
  }
  function unlockAudio() {
    audioUnlocked = true;
    resumeAudio();
  }
  for (const type of ["pointerdown", "touchstart", "keydown", "click"]) {
    window.addEventListener(type, unlockAudio, { capture: true, passive: true });
  }

  // The Rust game reports speed and phase every frame. A CC0 recording of a
  // car at idle is looped, pitched up by speed and opened up with a low-pass
  // filter so it reads as a revving engine instead of a static sample.
  const ENGINE_IDLE_RATE = 0.88;
  const ENGINE_TOP_RATE = 2.23;
  const ENGINE_IDLE_CUTOFF = 1900;
  const ENGINE_TOP_CUTOFF = 5000;
  const ENGINE_IDLE_GAIN = 0.10;
  const ENGINE_TOP_GAIN = 0.17;
  let engine = null;
  async function setupEngine() {
    if (engine || state.engine === "loading") return;
    state.engine = "unavailable";
    let audio = (window.driveAudio && [...window.driveAudio][0]) || null;
    if (!audio) {
      const NativeAudio = window.AudioContext || window.webkitAudioContext;
      if (!NativeAudio) return;
      try { audio = new NativeAudio(); } catch { return; }
    }
    state.engine = "loading";
    try {
      const response = await fetch("engine-loop.wav");
      if (!response.ok) throw new Error(`engine loop request failed (${response.status})`);
      const buffer = await audio.decodeAudioData(await response.arrayBuffer());
      const source = audio.createBufferSource();
      source.buffer = buffer;
      source.loop = true;
      const filter = audio.createBiquadFilter();
      filter.type = "lowpass";
      filter.frequency.value = ENGINE_IDLE_CUTOFF;
      filter.Q.value = 0.7;
      const gain = audio.createGain();
      gain.gain.value = 0;
      source.connect(filter);
      filter.connect(gain);
      gain.connect(audio.destination);
      source.start();
      engine = { audio, source, filter, gain };
      state.engine = "ready";
    } catch (error) {
      state.engine = "unavailable";
      console.warn("Engine audio unavailable:", error);
    }
  }
  function driveEngine(phaseCode, speed, muted, topSpeed) {
    if (!engine) return;
    const driving = phaseCode === 1 && muted === 0;
    const rev = Math.min(1, Math.max(0, (speed - 12) / (topSpeed - 12)));
    const now = engine.audio.currentTime;
    if (driving) {
      const rate = ENGINE_IDLE_RATE + (ENGINE_TOP_RATE - ENGINE_IDLE_RATE) * rev;
      const cutoff = ENGINE_IDLE_CUTOFF + (ENGINE_TOP_CUTOFF - ENGINE_IDLE_CUTOFF) * rev;
      engine.source.playbackRate.setTargetAtTime(rate, now, 0.09);
      engine.filter.frequency.setTargetAtTime(cutoff, now, 0.10);
    }
    const level = driving ? ENGINE_IDLE_GAIN + (ENGINE_TOP_GAIN - ENGINE_IDLE_GAIN) * rev : 0;
    engine.gain.gain.setTargetAtTime(level, now, driving ? 0.05 : 0.08);
    state.engineRev = driving ? rev : 0;
    state.engineLevel = level;
  }

  // ---------- Steering ----------
  // One deliberate horizontal swipe moves one lane, regardless of its length.
  let swipe = null;
  view.addEventListener("pointerdown", event => {
    if (event.button !== 0) return;
    unlockAudio();
    view.focus({ preventScroll: true });
    if (event.pointerType === "mouse" || swipe || phase !== 1) return;
    swipe = { id: event.pointerId, x: event.clientX, y: event.clientY };
    try { view.setPointerCapture(event.pointerId); } catch {}
  });
  view.addEventListener("pointermove", event => {
    if (!swipe || event.pointerId !== swipe.id) return;
    const threshold = Math.max(24, Math.min(window.innerWidth * 0.045, 36));
    const dx = event.clientX - swipe.x;
    if (Math.abs(dx) >= threshold && Math.abs(dx) > Math.abs(event.clientY - swipe.y)) {
      pending |= dx < 0 ? 2 : 4;
      swipe = null;
    }
  });
  const endSwipe = event => {
    if (swipe && event.pointerId === swipe.id) swipe = null;
  };
  view.addEventListener("pointerup", endSwipe);
  view.addEventListener("pointercancel", endSwipe);
  view.addEventListener("lostpointercapture", endSwipe);

  // ---------- Browser bridge ----------
  miniquad_add_plugin({
    name: "sunset_drive", version: 1,
    register_plugin: imports => {
      const garageKey = "sunset-drive.garage.v1";
      const tutorialKey = "sunset-drive.tutorial.v1";
      const touchControls = window.matchMedia("(pointer: coarse)");
      imports.env.drive_tutorial_seen = () => {
        try { return Number(localStorage.getItem(tutorialKey) === "1"); }
        catch { return 0; }
      };
      imports.env.drive_finish_tutorial = () => {
        try { localStorage.setItem(tutorialKey, "1"); } catch { /* Session only. */ }
      };
      imports.env.drive_load_garage = () => {
        try { return Number(localStorage.getItem(garageKey)) >>> 0; }
        catch { return 0; }
      };
      imports.env.drive_save_garage = value => {
        try { localStorage.setItem(garageKey, String(value >>> 0)); }
        catch { /* Storage may be unavailable in private browsing. */ }
      };
      imports.env.drive_commands = () => {
        const result = pending | ((document.hidden || unfocused || lostFocus) ? 32 : 0)
          | (touchControls.matches ? 64 : 0);
        pending = 0;
        lostFocus = false;
        return result;
      };
      imports.env.drive_ready = () => {
        if (ready) return;
        clearTimeout(timeout);
        ready = state.ready = true;
        message.textContent = "The road is ready.";
        ui.hidden = false;
        loading.classList.add("is-leaving");
        setTimeout(() => {
          if (ready && loading.classList.contains("is-leaving")) loading.hidden = true;
        }, 360);
        // Focus the canvas so menu keys work without an extra click.
        view.focus({ preventScroll: true });
        setupEngine();
      };
      imports.env.drive_report = (code, score, coins, speed, muted, price, wallet, topSpeed) => {
        state.phase = ["menu", "driving", "paused", "crashed"][code] || "menu";
        state.score = score;
        state.coins = coins;
        state.speed = speed;
        state.frames++;
        updatePhase(code, price, wallet, topSpeed);
        updateMuted(muted !== 0);
        driveEngine(code, speed, muted, topSpeed);
      };
    }
  });

  function updatePhase(next, price, wallet, topSpeed) {
    const disabled = price > wallet;
    const label = price ? `Buy Apex RS · ${price} coins` : next === 3 ? "Retry Drive" : "Start Drive";
    if (next === phase && startLabel.textContent === label && start.disabled === disabled) return;
    phase = next;
    start.hidden = next === 1 || next === 2;
    startLabel.textContent = label;
    start.disabled = disabled;
    if (price) start.dataset.spec = `Top speed · ${Math.round(topSpeed * 3.6)} km/h`;
    else delete start.dataset.spec;
    document.querySelector("#purchase-spec").textContent = start.dataset.spec || "";
    start.setAttribute("aria-label", price ? `${label}. ${start.dataset.spec}` : label);
    pause.hidden = next === 0 || next === 3;
    const paused = next === 2;
    pause.classList.toggle("is-paused", paused);
    pauseLabel.textContent = paused ? "Resume" : "Pause";
    pause.setAttribute("aria-label", paused ? "Resume game" : "Pause game");
    if (next !== 1) swipe = null;
  }

  function updateMuted(muted) {
    if (muted === mutedState) return;
    mutedState = muted;
    state.muted = muted;
    sound.setAttribute("aria-pressed", String(muted));
    sound.setAttribute("aria-label", muted ? "Unmute sound" : "Mute sound");
    soundLabel.textContent = muted ? "Muted" : "Sound";
  }

  // ---------- DOM controls ----------
  ui.addEventListener("click", event => {
    const button = event.target instanceof Element ? event.target.closest("[data-command]") : null;
    if (!button) return;
    unlockAudio();
    pending |= Number(button.dataset.command);
    view.focus({ preventScroll: true });
  });

  const supportsFullscreen = !!(document.documentElement.requestFullscreen ||
    document.documentElement.webkitRequestFullscreen);
  if (!supportsFullscreen) fullscreen.hidden = true;
  const syncFullscreen = () => {
    const active = !!(document.fullscreenElement || document.webkitFullscreenElement);
    fullscreenLabel.textContent = active ? "Exit full screen" : "Full screen";
    fullscreen.setAttribute("aria-label", active ? "Exit full screen" : "Enter full screen");
  };
  fullscreen.addEventListener("click", async () => {
    try {
      if (document.fullscreenElement || document.webkitFullscreenElement) {
        if (document.exitFullscreen) await document.exitFullscreen();
        else if (document.webkitExitFullscreen) await document.webkitExitFullscreen();
      } else {
        const root = document.documentElement;
        if (root.requestFullscreen) await root.requestFullscreen();
        else if (root.webkitRequestFullscreen) await root.webkitRequestFullscreen();
      }
    } catch {
      fullscreenLabel.textContent = "Unavailable";
    }
    view.focus({ preventScroll: true });
  });
  document.addEventListener("fullscreenchange", syncFullscreen);
  document.addEventListener("webkitfullscreenchange", syncFullscreen);
  syncFullscreen();

  // Long-press on touch controls should steer, not open a context menu.
  document.addEventListener("contextmenu", event => {
    if (event.target instanceof Element && event.target.closest("#app")) event.preventDefault();
  });

  // ---------- Focus and visibility ----------
  function silence() {
    lostFocus = true;
    pending = 0;
    swipe = null;
    for (const audio of window.driveAudio || []) audio.suspend().catch(() => {});
  }
  window.addEventListener("blur", () => { unfocused = true; silence(); });
  window.addEventListener("focus", () => {
    unfocused = false;
    if (audioUnlocked) resumeAudio();
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) silence();
    else if (audioUnlocked) resumeAudio();
  });

  // Loader, shaders, fonts and audio are served locally; no CDN dependency.
  load("sunset_drive.wasm");
})();
