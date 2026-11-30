# voxel-game STATE

## Next
- Perf: measure startup (`startup:` stderr line from main) under a display; needs Xvfb (sudo install, not done).
- Perf: edit rebuild re-meshes 3x3x3 chunks x 3 LODs; consider LOD0-only for edit neighbourhood.
- Features: water/transparency, save/load of edits (round 7 in flight, not landed).
- Round workflow: `pifleet run --profile inkling --worktree` -> review `pifleet diff` -> `pifleet land` -> test -> commit.

## Decisions waiting
- Install Xvfb (sudo) to capture real frame and startup numbers. Owner to run the sudo command.

## Blocked
- None.

## Don't touch
- Worktrees under ~/.local/state/pifleet/worktrees: pifleet-owned; worker-db1a kept (ignored target/).

## Done (rounds via inkling worker)
- Mouse-wheel block selection (b2dd375), FPS + chunks-drawn HUD (943b9be), centred aim wireframe (06c0934), day/night sky (db49d01), startup timing log (1555c1e), named speed/jump constants + sprint helper (86e5bbd).
