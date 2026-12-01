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

Open http://127.0.0.1:8000 in a browser. Click the canvas to capture the mouse (the game requests pointer lock; browsers deny it without a user gesture, so click first). Esc releases the pointer lock.
In the browser build, world save/load (F5/F9) and F6 screenshot are disabled (toasts shown); click the canvas to capture the mouse.
The vendored `web/mq_js_bundle.js` is miniquad's `js/gl.js` (macroquad's own bundle throws a `register_plugin` ReferenceError). To smoke-test the build headlessly: `node scripts/webcheck.mjs http://127.0.0.1:8000/ /tmp/webcheck.png`.

Troubleshooting: if the build fails with "target 'wasm32-unknown-unknown' is not installed", run `rustup target add wasm32-unknown-unknown` and re-run the build.

