# voxel-game STATE

## Next
- Public build: https://gonefishinggames.github.io/voxel-game/ (GitHub Pages from `gh-pages`; `bash scripts/deploy-github-pages.sh` rebuilds and pushes; Pages build ~1 min, CDN cache up to 10 min).
- Mobile: touch joystick + drag-look + Break/Place/Jump, palette taps, first touch sets view 100; LOD thresholds = 0.2x/0.475x of view distance; minimap hidden in touch mode. Headless phone check: `node scripts/webcheck.mjs --gpu --mobile --width=390 --height=844 <url> <shot.png>` (landscape: `--width=844 --height=390`); 60 fps, 4 screenshots. CPU throttle `--cpu-throttle=N`: 10x still 57 fps, 20x 27-42 fps at 390x844.
- Real-phone check still pending (headless emulation only). Test iOS Safari + Android Chrome in landscape and portrait.
- Perf: native bench generate 209 ms, full 3-LOD mesh 1216 ms (`cargo test bench_chunk_mesh_and_edit_rebuild -- --ignored --nocapture`). Startup builds all 3072 meshes in `Chunks::new`; lazy LOD2 is the next big win if phones load slowly.
- Wasm gaps: F5/F9 save/load and F6 screenshot disabled (toast). Audio silent (macroquad default features []). Pointer lock denied in headless checks; one manual desktop mouse-look check still open.
- Round workflow: `pifleet spawn --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit -> deploy.

## Decisions waiting
- None.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; some kept because ignored target/ or web/voxel-game.wasm blocked removal.
- `target/run.log` is a scratch run log; ignored via target/.

## Done (newest last)
- Touch controls + mobile HUD, 71 tests (5c9e321).
- Mobile touch harness in webcheck (9ac2176).
- Mobile perf pass: view 100, scaled LOD, HUD overlap/joystick fixes (49e38e9); public deploy.
- README touch + Pages docs (5e3ed7c).
- CPU-throttle harness + touch toast placement (73 tests); landscape minimap fix so Jump is visible.
- Earlier rounds: see `git log`.
