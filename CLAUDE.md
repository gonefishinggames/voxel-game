# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```sh
cargo run --release              # run game (release needed for playable framerate)
cargo test                       # all tests
cargo test chunk_mesh            # substring filter, e.g. chunk_mesh_* tests
cargo test raycast_hits_terrain -- --exact   # one test by exact name
```

No lint config in repo; no CI.

## Architecture

Single file: `src/main.rs` (~2130 lines, macroquad 0.4, edition 2024). Everything lives there.

- **Constants (top):** world is 256×64×256 blocks, split into 16³ chunks (16×4×16 = 1024 chunks). `VIEW_DIST` = block reach for raycast edits. `RENDER_DIST`, `LOD_NEAR`, `LOD_MID` drive chunk draw selection.
- **Block / terrain:** `Block` enum (`Air` = 0, index = `id()`, used as array index). `World::generate()` builds the voxel array from `fbm` value noise (`hash2`, `value_noise`, `fbm`): heightmap, sand beaches, trees. `World::idx/get/set` do flat indexing; out-of-bounds handling is in `in_bounds`.
- **Meshing:** `greedy_mesh` turns a voxel-getter closure into quads; `emit_quad` appends vertices/indices. `build_chunk` = full detail; `build_chunk_lod(..., scale)` = coarser LOD (scale 2 and 4). Each chunk stores three meshes (`[Mesh; 3]`, LOD 0/1/2) built up front in `Chunks::new`.
- **Chunk cache and edits:** `Chunks` holds the mesh table. Editing a block calls `rebuild_around`, which rebuilds the 3×3×3 chunk neighborhood (all three LODs) so face culling at chunk borders stays correct. Rebuild is not incremental: any voxel change re-meshes those chunks.
- **Per-frame loop (`main`, inside `macroquad::Window::from_config` async block):** input → player update (yaw/pitch from mouse, WASD, gravity, AABB collision via `Player::collides`) → raycast (`raycast`) for break/place target → render. Render picks LOD by distance (`< LOD_NEAR` → LOD 0, `< LOD_MID` → LOD 1, else LOD 2), skips chunks beyond `RENDER_DIST`, and frustum-culls before `draw_mesh`. 2D HUD drawing uses `set_default_camera()` (screen space), NOT `Camera2D::default()`.
- **Tests:** `#[cfg(test)] mod tests` at file bottom, no separate test files. 64 tests pass, 1 ignored (~5 s). The ignored one is the headless `bench_chunk_mesh_and_edit_rebuild` benchmark. They run against the real `World::generate()`.

## Gotchas

- Changing world size or `CHUNK` changes `Chunks::idx` and mesh table length together; keep `CHUNKS_*` derived from `WORLD_*`.
- Water has a `water_cells` index and a `water_flow` distance map, both kept in sync by `World::set`; any new write path to `World::blocks` must update them (or call `rebuild_water_index`). Spread is capped by `WATER_FLOW_MAX_DISTANCE` and applied through `World::flow_water_into`.
- Block placement is blocked when the player's AABB would overlap the block (`Player::player_overlaps`, checked at placement only); keep that check when changing placement logic.
