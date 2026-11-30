# voxel-game STATE

## Next
- Perf: next target is the 246-chunk draw path; frame time is already ~7 ms under Xvfb (software GL, relative baseline only). Measure again after any render change.
- Water tick perf: now ~4.7–6.6 ms max under Xvfb (759331d, 2776c0a); budget <2 ms NOT met. Remaining cost: one full world scan per tick + rebuild_around per changed cell. Next: a water-position index in World updated on set, and batch rebuilds.
- Features for demo: full water flow (falls 1b42fe8 and bounded spread a8dfd73 landed; no real sim), more biome variety (desert landed), then polish.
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
- Frame log (e071df0): stderr line every 5 s, "perf: avg frame ... fps ... chunks drawn ... water tick max ...". Under xvfb-run: avg ~6.9 ms, ~144 fps, 246 chunks drawn, water tick max ~1.5–1.9 ms.
