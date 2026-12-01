# voxel-game STATE

## Next
- Perf (Xvfb software GL, relative only): ~13-16 ms frame, 64-76 fps, ~290 chunks at 1280x720 after HUD tint + puffy clouds + caves; water tick max <0.1 ms (batched rebuilds via Chunks::rebuild_cells, equivalence tested). Re-measure after render changes.
- Water: sea fill, falls, side fill on break, and bounded multi-level spread (any height, max 5 cells from a source via World.water_flow distances). Save/load resets distances to 0, so a loaded flooded area can creep 5 more cells per load. Below-sea caves are flooded by generation fill.
- Demo polish ideas: water-surface shimmer, ambient occlusion, small structures, more cloud variety.
- Round workflow: `pifleet run --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit.

## Decisions waiting
- None.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; worker-db1a kept (ignored target/).
- `target/run.log` is a scratch run log; ignored via target/.

## Done (inkling rounds)
- Mouse-wheel block selection (b2dd375), FPS + chunks-drawn HUD (943b9be), centred aim wireframe (06c0934), day/night sky (db49d01), startup timing log (1555c1e), named speed/jump + sprint helper (86e5bbd), F5 save / F9 load (ac784c7), headless bench (1f853fb), Lava block id 10 + key 0 + LOD fix (a656764), pine tree variant (6e6ca61), Snow peaks at SNOW_LINE_Y=32 (12017d8), still Water to SEA_LEVEL_Y=12, non-solid (67963d4), raycast hits Water (699c2c3), placement replaces Water (7fb60f9), desert biome (c501b38; the ~17.6% share is a Python replication, not measured in Rust), one-step water fill on break (8ca100d), water flow tick capped at sea level (a8dfd73), H-toggle controls overlay (de36fed), swimming physics in water (41a92a1), sun/moon arcs + night stars (db06b16), underwater tint (b2b60ad), continent-noise terrain relief (cc31529), F-key fly mode (1755b67), desert cactus block id 13 (ccc8ead), save/load toast (91b6890), per-face directional shading (a8fe8bf), startup title overlay (aeb8ce7), water fills holes broken beside water below sea level (a24cfdb), P pause (b3b84fb), void respawn (7e00895; helper c2532a0), minimap HUD with player dot (6299445; stale after F9/edit until rebuilt), Flower id 14 grows on grass (eaf74ac; def 40067b5), drifting 3D cloud layer (2c9a99e), minimap refreshes on F9 (07fcc2c), break/place tones (d9e1447; WAV cdec26c), middle-click pick block (ccde748; helper 86b33ee), README refreshed (334f4cd), underground caves + lava veins (21b1703), F2 render-distance toggle 100/150/200 (f007a68), HUD camera fixed (ecfabf5; HUD clock + coords (23bfe9f), moon + HUD layout fixes (ceedb47), night scene tint (637ca80), F9 reset (4b0f49c; F11 fullscreen (2f85c08)), spawn clearing (ff198fd), README/CLAUDE.md accuracy pass (0c00bdd), layered cloud puffs (57f831b), F6 screenshot + compact help (8d6c5a6), batched water rebuilds (b0b8068), spawn faces high ground (64833e0), dry-land spawn search (e8cca8a), bounded multi-level water flow (bc1105b), water docs (d3c40db), player/time save state (02cca09), 12-cell hotbar (5789391), hold-to-break (4a7d03b), break debris particles (deb1707), docs refresh (7c61385).
- Xvfb installed (xorg-server-xvfb, Arch extra). Startup under xvfb-run: generate 12.2 ms, mesh 72.8 ms, 1024 chunks. Game runs 25 s without panic.
- Bench (release, headless): generate ~5 ms, Chunks::new ~70 ms, edit rebuild ~1.4 ms. Edit rebuild is not a bottleneck.
- Frame log (e071df0): stderr line every 5 s. Latest xvfb: avg ~7.8 ms, ~129 fps, 256 chunks drawn, water tick max ~0.1 ms; startup generate 20 ms, mesh 84 ms.
