# voxel-game STATE

## Next
- Perf: frame-time logging in flight (round 18, worker b662ve2um, not landed). Then run under `xvfb-run` and record avg frame ms and water tick max.
- Features for demo: full water flow (bounded tick landed a8dfd73, capped at sea level; no real sim), more biome variety (desert landed), then polish.
- Round workflow: `pifleet run --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit.

## Decisions waiting
- None.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; worker-db1a kept (ignored target/).
- `target/run.log` is a scratch run log; ignored via target/.

## Done (inkling rounds)
- Mouse-wheel block selection (b2dd375), FPS + chunks-drawn HUD (943b9be), centred aim wireframe (06c0934), day/night sky (db49d01), startup timing log (1555c1e), named speed/jump + sprint helper (86e5bbd), F5 save / F9 load (ac784c7), headless bench (1f853fb), Lava block id 10 + key 0 + LOD fix (a656764), pine tree variant (6e6ca61), Snow peaks at SNOW_LINE_Y=32 (12017d8), still Water to SEA_LEVEL_Y=12, non-solid (67963d4), raycast hits Water (699c2c3), placement replaces Water (7fb60f9), desert biome (c501b38; the ~17.6% share is a Python replication, not measured in Rust), one-step water fill on break (8ca100d), water flow tick capped at sea level (a8dfd73).
- Xvfb installed (xorg-server-xvfb, Arch extra). Startup under xvfb-run: generate 12.2 ms, mesh 72.8 ms, 1024 chunks. Game runs 25 s without panic.
- Bench (release, headless): generate ~5 ms, Chunks::new ~70 ms, edit rebuild ~1.4 ms. Edit rebuild is not a bottleneck.
