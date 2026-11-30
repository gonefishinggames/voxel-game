# voxel-game STATE

## Next
- Perf: frame time unmeasured. Needs Xvfb (sudo install, owner runs it), then capture `startup:` line and frame time.
- Features for demo: flowing water (still water landed), more biome variety, placing blocks into water (check player_overlaps / Air-only placement), then polish.
- Round workflow: `pifleet run --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit.

## Decisions waiting
- Install Xvfb (sudo) to measure frame time and startup. Owner to run the sudo command.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; worker-db1a kept (ignored target/).

## Done (inkling rounds)
- Mouse-wheel block selection (b2dd375), FPS + chunks-drawn HUD (943b9be), centred aim wireframe (06c0934), day/night sky (db49d01), startup timing log (1555c1e), named speed/jump + sprint helper (86e5bbd), F5 save / F9 load (ac784c7), headless bench (1f853fb), Lava block id 10 + key 0 + LOD fix (a656764), pine tree variant (6e6ca61), Snow block on peaks, SNOW_LINE_Y=32 (12017d8; only top peaks reach it), still Water to SEA_LEVEL_Y=12, non-solid (67963d4). Water is not targetable by raycast (uses solid()).
- Bench (release, headless): generate ~5 ms, Chunks::new ~70 ms, edit rebuild ~1.4 ms. Edit rebuild is not a bottleneck.
