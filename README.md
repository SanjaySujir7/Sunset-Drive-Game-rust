# Sunset Drive

Rust / Macroquad driving game. One codebase supports Linux desktop and a
WebAssembly + WebGL browser build. Fonts, models, synthesized music/SFX and a
bundled CC0 engine recording are part of the build; the web package needs no
external CDN or asset server.

## Desktop

```sh
cargo run --release
```

## Build and play in a browser

Requires Rust, Python 3 and the WebAssembly Rust target:

```sh
rustup target add wasm32-unknown-unknown
python3 scripts/build-web.py
python3 -m http.server 8000 --directory target/web
```

Open **http://localhost:8000**. The game loads directly into its menu; the
first tap, click or key press enables sound. Use a local HTTP server, not a
`file://` URL.

The build script copies the exact JavaScript loader from the locked Macroquad
package, the WASM binary, HTML/CSS/JS and license notices into **`target/web/`**.
Re-run it after source changes. The entire folder can be uploaded to a static
host; serve `.wasm` as `application/wasm`. HTTPS is recommended for deployment.
The browser build is packaged for CrazyGames Basic Launch (no SDK yet) with
`python3 scripts/package-crazygames.py`, which writes an upload folder and ZIP
under `dist/crazygames/`.

### Controls

| Action | Keyboard | On-screen |
| --- | --- | --- |
| Start / retry | Space | Start Drive / Retry Drive |
| Steer | A / D, left / right arrows | Swipe horizontally on the road |
| Pause / resume | P | Pause / Resume |
| Toggle audio | M | Sound |

On phones, play upright or in landscape and swipe once per lane change. The browser version uses `requestAnimationFrame`
pacing at up to 60 FPS, not thread sleeping. It renders the canvas at an adaptive
pixel density to stay sharp without shading every physical phone pixel, and
lowers resolution automatically if frames run long. Hiding the tab or leaving
the window pauses the game and suspends audio. Resume explicitly after returning.
High scores are currently session-only. Fullscreen is provided by the browser
or host page (CrazyGames), so there is no in-game fullscreen button.

## Verification

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
node scripts/test-pacing.cjs
```

`cargo run --release -- --benchmark` remains an uncapped native benchmark.
The browser exposes read-only-by-convention status at `window.sunsetDrive`
(phase, score, coins, speed, frame count, dpr, quality) for smoke testing.

### Browser-specific files

- `src/platform.rs`: JavaScript imports; native implementations are no-ops.
- `web/pacing.js`: frame pacing, audio context tracking, loader compatibility.
- `web/game.js`: input bridge, audio unlock, focus handling and loading UI.
- `web/engine-loop.wav`: bundled CC0 Ferrari idle-engine recording (jtvdb,
  Freesound #857147), looped and pitched by road speed in the browser. The
  desktop build uses pre-rendered, crossfaded engine loops instead. Source
  and processing notes are in `src/EngineLoop-CC0.txt`.
- `.cargo/config.toml`: imports for Macroquad's audio and browser bridge.
- `scripts/build-web.py`: reproducible web packaging using `Cargo.lock`.

Barlow Condensed fonts are used under the SIL Open Font License; see
`src/BarlowCondensed-OFL.txt`. Runtime license notices are copied to
`target/web/licenses/`.
