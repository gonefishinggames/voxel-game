# voxel-game STATE

## Next
- Browser build playable: `bash scripts/build-web.sh`, `python3 scripts/serve-web.py`, open http://127.0.0.1:8000. Headless check: `node scripts/webcheck.mjs --gpu --width=1920 --height=1080 --hold-ms=800 <url> <shot.png>`. Measured 60 fps at 1920x937 real GPU, 24 fps swiftshader 1280x577, zero console errors; hold-to-break and W movement verified by screenshot.
- Wasm gaps: F5/F9 save/load and F6 screenshot disabled (toast). Audio silent: macroquad default features are [] (would need "audio" feature + quad-snd JS section). Pointer lock (mouse look) from web/index.html click handler; startup grab skipped on wasm. Headless Chromium and Firefox-xvfb both deny pointer lock, so mouse look still needs one manual check in a normal browser window.
- `web/mq_js_bundle.js` = miniquad js/gl.js (macroquad's bundled mq_js_bundle.js throws `register_plugin` ReferenceError); build script refreshes it from the locked miniquad version.
- Desktop perf: ~13-16 ms frame, 64-76 fps at 1280x720 under Xvfb after clouds/caves; water tick max <0.1 ms. Re-measure after render changes.
- Water: sea fill, falls, side fill on break, bounded multi-level spread (max 5 cells from source). Save/load resets flow distances, so a loaded flooded area can creep 5 more cells per load.
- Demo polish ideas: water shimmer, ambient occlusion, structures, cloud variety, browser localStorage save.
- Round workflow: `pifleet run --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit.

## Decisions waiting
- None.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; some kept because ignored target/ or web/voxel-game.wasm blocked removal.
- `target/run.log` is a scratch run log; ignored via target/.

## Done (browser rounds, newest last)
- Scaffolding + serve scripts (d5efdfa), wasm timing/fs gating (e4cc14f), miniquad gl.js loader + thin LTO 755->656 KB + CDP webcheck (4a60aed), F6/pointer-lock wasm gating (0f10dfb), webcheck GPU/flags + favicon (8a52068).
- Earlier desktop rounds: see `git log`.
