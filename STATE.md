# voxel-game STATE

## Next
- Perf: frame time unmeasured. Needs Xvfb (sudo install, owner runs it), then capture `startup:` line and frame time.
- Features for demo: full water flow (only still water + one-step fill on break, 8ca100d, landed), more biome variety (desert landed), then polish.
- Round workflow: `pifleet run --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit.

## Decisions waiting
- Install Xvfb (sudo) to measure frame time and startup. Owner to run the sudo command.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; worker-db1a kept (ignored target/).

## Done (inkling rounds)
- Mouse-wheel block selection (b2dd375), FPS + chunks-drawn HUD (943b9be), centred aim wireframe (06c0934), day/night sky (db49d01), startup timing log (1555c1e), named speed/jump + sprint helper (86e5bbd), F5 save / F9 load (ac784c7), headless bench (1f853fb), Lava block id 10 + key 0 + LOD fix (a656764), pine tree variant (6e6ca61), Snow block on peaks, SNOW_LINE_Y=32 (12017d8; only top peaks reach it), still Water to SEA_LEVEL_Y=12, non-solid (67963d4). Raycast hits any non-Air block incl. Water (699c2c3). Placement may replace Water (7fb60f9). Desert biome: sand surface, no trees, desert_field > 0.6 (c501b38); the ~17.6% share came from a Python replication, not measured in Rust.
- Bench (release, headless): generate ~5 ms, Chunks::new ~70 ms, edit rebuild ~1.4 ms. Edit rebuild is not a bottleneck.
