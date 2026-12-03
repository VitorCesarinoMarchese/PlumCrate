# Game mod folders, part 2

Part 2 of [issue #4](https://github.com/VitorCesarinoMarchese/PlumCrate/issues/4) adds **New folder** and **Move to…** to the Folders view from [PR #5](https://github.com/VitorCesarinoMarchese/PlumCrate/pull/5).

## User workflow

- **New folder** creates a real directory beneath the selected game's `Mods` folder. The picker offers the root and existing folders, including empty ones. The tree opens the new folder after the app refreshes.
- **Move to…** is available on a managed mod. The review shows the selected game, the destination, and the projected paths for the whole mod, including files such as previews and configs. An enabled mod stays enabled. A stored mod appears in its new folder and installs there when turned on.
- An occupied destination or an invalid script depth explains which path caused the problem. A partially installed mod can be disabled or repaired before moving.

### Desktop screenshots

The screenshots use an isolated demo library. The Cardigan bundle includes a package and a companion file, and it stays off after the move.

| Create a folder | Review the whole bundle | Find the stored mod |
| --- | --- | --- |
| ![New folder dialog for Knitwear under Mods/Clothes](images/game-folders-create.png) | ![Move review listing the Cardigan package and preview](images/game-folders-review.png) | ![Folders view with the stored Cardigan under Knitwear](images/game-folders-result.png) |

To recapture the screenshots from the native app, run:

```bash
cargo run --manifest-path native/Cargo.toml --release --locked --example verify_game_folders -- docs/images
```

## Persist placement per game

Keep `ModMetadata.files` as the manifest of stored files. The metadata, stable mod ID, attached source, and release fingerprint travel with the bundle. Store placement in the existing per-instance ownership sidecar under `mods/<id>/links/`, keyed by the canonical game `Mods` path. Extend the sidecar format with a placement value that distinguishes original paths, the game root, and a named destination folder. Keep installed-link ownership separate from the intended placement, so an empty installed-link list can still retain a destination.

Project paths from the manifest once in core. For a chosen destination, replace the deepest shared parent of all bundle files with that destination and preserve the remaining relative tree. For example, moving `Clothes/Tops/Cardigan.package` and `Clothes/Tops/Cardigan.png` to `Clothes/Knitwear` puts both files there. A bundle that spans multiple original folders keeps those relative subfolders. Existing v1 and v2 records read as original placement. Preserve their ownership checks and upgrade the selected instance's record on its first move.

## Implementation sequence

1. **Model installation paths.** In `core/src/link_ownership.rs`, resolve each manifest file into a stored source and a game-relative destination. Validate both paths and require an ownership record and matching link target before removing an installed link. Use the same projection in enable, disable, scan, and uninstall. Preserve placement when a mod is switched off or restored from trash. Verify that a move in game A leaves the record and links in game B intact.
2. **Add create and move operations.** In core, create a single named directory beneath a validated real parent via `fs_scope`. For moves, build a review from the current placement and link state. On approval, recheck the game, bundle, ownership, destination, duplicate paths, and the per-file script depth under the operation lock. Treat ordinary files and dangling links as occupied. A `.ts4script` can install at the root or one directory below it. A stored move writes placement alone. An enabled move updates the owned symlinks and the sidecar in one `operation::Transaction`. Preserve an owned link already at its intended path. Register the new transaction kind with journal recovery.
3. **Expose game folders in the UI.** Collect real directories during the existing scan and return them even when empty. Pass effective game paths to the folder tree and destination picker while keeping manifest paths available to storage consumers. Wire both commands through the desktop mutation worker. Invalidate a review when the selected game or catalog changes, refresh only the relevant game after success, and keep loose files available for the explicit management flow from part 1.

## Acceptance tests

| Case | Expected result |
| --- | --- |
| Disable a cardigan, create `Clothes/Knitwear`, move it there, restart, then enable it | Its managed row and preview appear in Knitwear while off. Its package and preview link into Knitwear when enabled. The shirt in Tops stays enabled. |
| Move an enabled package and preview | Both links move, the original bundle and source metadata stay intact, and disabling removes only the new links. |
| Open two game installations with the same mod | Moving the mod in one game preserves the other game's paths and toggle state. |
| Destination is occupied, duplicated within the bundle, too deep for a script, or has a symlinked parent | The whole plan is rejected before any links or placement are changed. |
| Move is interrupted after each filesystem step | Startup recovery restores the old placement and owned links, or retains the new pair if the transaction committed. |
| Load older ownership records, then move, trash, restore, and enable | Legacy installs keep their original paths until moved. Moved placement survives trash and restore. |
| Create a folder with no mods, then refresh and restart | The empty directory persists and remains selectable. Existing directories are preserved on a naming collision. |

Add the core regression tests before changing ownership reads and writes. Finish with a desktop workflow fixture that creates the folder, moves the off mod, rescans, and enables it. Run the full validation commands in [AGENTS.md](../AGENTS.md).
