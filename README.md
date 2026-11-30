# Voxel Game

A Minecraft-like voxel game in Rust, built with [macroquad](https://crates.io/crates/macroquad).

## Features

- Large world: 256×64×256 blocks, chunked (16³ chunks, 16×4×16 = 1024 chunks)
- Greedy meshing per chunk (face-culled, merged runs) — only exposed faces drawn
- Distance + frustum culling per chunk; chunk rebuild only on edit (+ neighbors)
- Procedural terrain (value-noise fBm heightmap, sand beaches, trees)
- 9 block types: Grass, Dirt, Stone, Sand, Wood, Leaves, Planks, Brick, Glass
- First-person controls: WASD + mouse look, Space jump, gravity + AABB collision
- Break blocks (LMB) and place blocks (RMB) with 6-block raycast selection
- Block palette (1-9), crosshair, HUD

## Run

```sh
cargo run --release
```

## Controls

| Input | Action |
|-------|--------|
| WASD | Move |
| Mouse | Look |
| Space | Jump |
| Shift | Sprint |
| Left click | Break block |
| Right click | Place selected block |
| 1-9 | Select block |
| Esc | Quit |

## Test

```sh
cargo test
```
