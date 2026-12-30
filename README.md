# Sunset Drive

Rust / Macroquad driving game. One codebase supports Linux desktop and a
WebAssembly + WebGL browser build. Fonts, models and synthesized audio are
embedded; the web package needs no external CDN or asset server.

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

Open **http://localhost:8000**, then click **Enter game · enable sound**.
Use a local HTTP server, not a `file://` URL.

The build script copies the exact JavaScript loader from the locked Macroquad
package, the WASM binary, HTML/CSS/JS and license notices into **`target/web/`**.
Re-run it after source changes. The entire folder can be uploaded to a static
host; serve `.wasm` as `application/wasm`. HTTPS is recommended for deployment.
This is a standalone browser build, not yet a Poki/CrazyGames SDK integration.

### Controls

| Action | Keyboard | On-screen |
| --- | --- | --- |
| Start / retry | Space | Start / Retry |
| Steer | A / D, left / right arrows | Arrow buttons or horizontal swipe |
| Pause / resume | P; Escape also pauses on web | Pause / Resume |
| Toggle audio | M | Sound |
| Full screen | Browser controls | Full screen (where supported) |

Landscape is recommended on phones. The browser version uses `requestAnimationFrame`
pacing at up to 60 FPS, not thread sleeping. Hiding the tab or leaving the window
pauses the game and suspends audio. Resume explicitly after returning.
High scores are currently session-only.

## Verification

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
node scripts/test-pacing.cjs
```

`cargo run --release -- --benchmark` remains an uncapped native benchmark.
The browser exposes read-only-by-convention status at `window.sunsetDrive`
(phase, score, coins, speed, frame count) for smoke testing.

### Browser-specific files

- `src/platform.rs`: JavaScript imports; native implementations are no-ops.
- `web/pacing.js`: frame pacing, audio context tracking, loader compatibility.
- `web/game.js`: input bridge, audio unlock, focus handling and loading UI.
- `.cargo/config.toml`: imports for Macroquad's audio and browser bridge.
- `scripts/build-web.py`: reproducible web packaging using `Cargo.lock`.

Barlow Condensed fonts are used under the SIL Open Font License; see
`src/BarlowCondensed-OFL.txt`. Runtime license notices are copied to
`target/web/licenses/`.
