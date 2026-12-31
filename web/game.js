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

  let pending = 0;
  let unfocused = false;
  let lostFocus = false;
  let ready = false;
  let audioUnlocked = false;
  let phase = -1;
  let mutedState = null;
  const state = window.sunsetDrive = {
    ready: false, phase: "loading", frames: 0, score: 0, coins: 0, speed: 0, muted: false,
    engine: "off", engineRev: 0, engineLevel: 0, dpr: 1, quality: 1,
  };

  // ---------- Adaptive resolution ----------
  // Render the WASM canvas at an adaptive scaled devicePixelRatio. Phone
  // screens are sharp without shading the full 3x native pixel count, and the
  // scale steps down automatically if frames start running long.
  const nativeDpr = Math.max(1, Number(window.devicePixelRatio) || 1);
  const coarsePointer = window.matchMedia("(pointer: coarse)");
  const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
  const quality = {
    base: 1, scale: 1, ceiling: 1, dpr: 1, target: 1,
    samples: 0, windowStart: 0, lastFrame: 0, cooldownUntil: 0,
    fastWindows: 0, slowWindows: 0, resizeQueued: false,
  };
  function resolutionBase() {
    const cssW = Math.max(1, view.clientWidth || window.innerWidth);
    const cssH = Math.max(1, view.clientHeight || window.innerHeight);
    const mobile = coarsePointer.matches || Math.min(window.innerWidth, window.innerHeight) < 600;
    const budget = mobile ? 950000 : 2600000;
    const fit = Math.sqrt(budget / (cssW * cssH));
    // Never start below the CSS-pixel baseline (1x); adaptive scaling can
    // still lower the load if frames run long.
    return Math.max(1, Math.min(nativeDpr, 2, fit));
  }
  quality.base = quality.dpr = resolutionBase();
  state.dpr = quality.target = quality.dpr;
  try {
    Object.defineProperty(window, "devicePixelRatio", {
      configurable: true,
      get: () => quality.dpr,
    });
  } catch { /* Keep the browser's density if the property cannot be overridden. */ }

  function syncResolution() {
    const next = clamp(quality.base * quality.scale, 1, quality.base);
    state.quality = quality.scale;
    if (Math.abs(next - quality.target) < 0.01) return;
    quality.target = next;
    if (quality.resizeQueued) return;
    quality.resizeQueued = true;
    // Never resize re-entrantly from inside drive_report(): the WASM event
    // handler is borrowed during a frame, so resize between animation frames.
    setTimeout(() => {
      quality.resizeQueued = false;
      if (Math.abs(quality.target - quality.dpr) < 0.01) return;
      quality.dpr = quality.target;
      state.dpr = quality.dpr;
      window.dispatchEvent(new Event("resize"));
    }, 0);
  }
  function applyScale(scale) {
    const minimum = Math.min(1, 1 / quality.base);
    quality.scale = clamp(scale, minimum, 1);
    quality.samples = 0;
    quality.fastWindows = 0;
    quality.slowWindows = 0;
    quality.lastFrame = 0;
    quality.cooldownUntil = performance.now() + 1100;
    syncResolution();
  }
  function sampleFrame(now) {
    if (now < quality.cooldownUntil) {
      quality.lastFrame = now;
      quality.samples = 0;
      return;
    }
    if (!quality.lastFrame) {
      quality.lastFrame = now;
      return;
    }
    const delta = now - quality.lastFrame;
    quality.lastFrame = now;
    if (delta <= 0 || delta > 150) {
      quality.samples = 0;
      quality.fastWindows = 0;
      quality.slowWindows = 0;
      return;
    }
    if (quality.samples === 0) quality.windowStart = now - delta;
    quality.samples++;
    if (quality.samples < 45) return;
    const average = (now - quality.windowStart) / quality.samples;
    quality.samples = 0;
    if (average > 20) {
      // Below ~50 fps for two windows: drop resolution and lower the ceiling.
      quality.fastWindows = 0;
      quality.slowWindows++;
      if (quality.slowWindows >= 2) {
        quality.slowWindows = 0;
        const minimum = Math.min(1, 1 / quality.base);
        const lowered = Math.max(minimum, Math.round((quality.scale - 0.14) * 100) / 100);
        quality.ceiling = Math.min(quality.ceiling, Math.max(minimum, lowered - 0.02));
        if (lowered < quality.scale - 0.005) applyScale(lowered);
      }
    } else if (average < 17.4) {
      // Only climb back after a sustained stretch near 60 fps.
      quality.slowWindows = 0;
      quality.fastWindows++;
      if (quality.fastWindows >= 4 && quality.scale < 1) {
        const raised = Math.min(1, quality.ceiling, Math.round((quality.scale + 0.10) * 100) / 100);
        if (raised > quality.scale + 0.005) applyScale(raised);
        else quality.fastWindows = 0;
      }
    } else {
      quality.slowWindows = 0;
      quality.fastWindows = 0;
    }
  }
  let layoutWidth = view.clientWidth || window.innerWidth;
  let layoutHeight = view.clientHeight || window.innerHeight;
  window.addEventListener("resize", () => {
    const w = view.clientWidth || window.innerWidth;
    const h = view.clientHeight || window.innerHeight;
    const before = Math.max(1, layoutWidth * layoutHeight);
    if (Math.abs(w * h - before) / before < 0.12) return;
    layoutWidth = w;
    layoutHeight = h;
    const nextBase = resolutionBase();
    if (Math.abs(nextBase - quality.base) / quality.base > 0.08) {
      quality.base = nextBase;
      quality.ceiling = 1;
      quality.scale = 1;
      applyScale(1);
    }
  });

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
  const swipeThreshold = () => Math.max(18, Math.min(window.innerWidth * 0.04, 32));
  const steerSwipe = (event, released) => {
    if (!swipe || event.pointerId !== swipe.id) return false;
    const dx = event.clientX - swipe.x;
    const dy = event.clientY - swipe.y;
    if (Math.abs(dx) >= swipeThreshold() && Math.abs(dx) > Math.abs(dy)) {
      pending |= dx < 0 ? 2 : 4;
      swipe = null;
      return true;
    }
    if (released) swipe = null;
    return false;
  };
  view.addEventListener("pointerdown", event => {
    if (event.button !== 0) return;
    unlockAudio();
    view.focus({ preventScroll: true });
    if (event.pointerType === "mouse" || swipe || phase !== 1) return;
    swipe = { id: event.pointerId, x: event.clientX, y: event.clientY };
    try { view.setPointerCapture(event.pointerId); } catch {}
  });
  view.addEventListener("pointermove", event => {
    steerSwipe(event, false);
  });
  const endSwipe = event => {
    if (!swipe || event.pointerId !== swipe.id) return;
    // Accept a quick flick that ends before its last move event arrives.
    if (event.type === "pointerup") steerSwipe(event, true);
    else swipe = null;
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
        sampleFrame(performance.now());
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

  // Fullscreen is provided by the host page (CrazyGames or the browser), so
  // the game intentionally has no in-game fullscreen button.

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
