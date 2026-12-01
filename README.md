# Voxel Game

A Minecraft-like voxel game in Rust, built with [macroquad](https://crates.io/crates/macroquad).

## Features

- World 256×64×256 blocks, 16³ chunks (16×4×16 = 1024 chunks), greedy meshing, three LOD levels per chunk, distance + frustum culling
- 14 block types: Grass, Dirt, Stone, Sand, Wood, Leaves, Planks, Brick, Glass, Lava, Snow, Water, Cactus, Flower
- Procedural terrain: fBm heightmap with continent noise for mountains and lowlands, sand beaches, deserts with cacti, snow peaks, stone outcrops, oak and pine trees, flowers, underground caves with rare lava
- Water: sea level fill, waterfalls, side fill on break, bounded multi-level spread (water flows sideways at any height, at most five cells from a source); holes broken beside water below sea level fill in
- Day/night cycle: sky colour, sun and moon arcs, stars at night, drifting cloud layer
- Player: walking, sprinting, jumping, swimming (slower, buoyant, Space to rise), fly mode, AABB collision, respawn when leaving the world; a 12-block hotbar shows the palette
- Break and place blocks with raycast targeting; middle click picks the looked-at block; wheel and number keys cycle the palette; synthesized break/place tones; hold left mouse to keep breaking; fading debris particles on break
- Save/load with F5/F9 to world.save, on-screen toasts, minimap with player dot, FPS and chunk counters, underwater tint, startup title screen, pause, help overlay

## Run

```sh
cargo run --release
```

## Controls

| Input | Action |
|-------|--------|
| WASD | Move |
| Mouse | Look |
| Space | Jump / swim up / fly up |
| Shift | Sprint |
| F | Toggle fly mode (Space up, Ctrl down) |
| Left click | Break block |
| Right click | Place selected block |
| Middle click | Pick looked-at block |
| 1-9, 0 | Select block |
| Mouse wheel | Cycle palette |
| H | Toggle controls help |
| P | Pause |
| F2 | Cycle render distance (100 / 150 / 200) |
| F11 | Toggle fullscreen |
| F6 | Save screenshot.png |
| F5 / F9 | Save / load world (blocks, player position, time of day) |
| Esc | Quit |

Touch devices get an on-screen mode: drag the left joystick to move, drag the right side of the screen to look, and use the Break / Place / Jump buttons. Tap a palette cell to select a block.

## Test

```sh
cargo test
```

## Browser (WebAssembly)

Prerequisites: Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`).

```sh
bash scripts/build-web.sh
python3 scripts/serve-web.py
```

Open http://127.0.0.1:8000 in a browser and click the canvas to capture the mouse; Esc releases pointer lock. On phones and tablets the game starts on tap and uses touch controls. In the browser build, world save/load (F5/F9) and F6 screenshot are disabled (toasts shown).

Public build: <https://gonefishinggames.github.io/voxel-game/> (GitHub Pages). Deploy with `bash scripts/deploy-github-pages.sh`.

The vendored `web/mq_js_bundle.js` is miniquad's `js/gl.js` (macroquad's own bundle throws a `register_plugin` ReferenceError); `scripts/build-web.sh` refreshes it from the locked miniquad version.

Headless smoke tests (start the server first):

```sh
node scripts/webcheck.mjs --gpu --width=1920 --height=1080 http://127.0.0.1:8000/ /tmp/webcheck.png
node scripts/webcheck.mjs --gpu --mobile --width=390 --height=844 http://127.0.0.1:8000/ /tmp/webcheck-mobile.png
node scripts/webcheck-firefox.mjs http://127.0.0.1:8000/ /tmp/webcheck-firefox.png   # needs geckodriver
```

`webcheck.mjs` drives Chromium over CDP (60 fps on GPU at 1920x937, 24 fps on SwiftShader). The Firefox script falls back to `xvfb-run` because headless Firefox has no WebGL; it renders at ~34 fps in software (WebGL1 fallback).

Troubleshooting: if the build fails with "target 'wasm32-unknown-unknown' is not installed", run `rustup target add wasm32-unknown-unknown` and re-run the build.

