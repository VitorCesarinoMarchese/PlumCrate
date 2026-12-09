# Native management design

The Rust domain crate in `core/` is the authority for filesystem safety, ownership, and CurseForge provider rules. The Fastframe desktop app in `native/` calls `core/` directly through public Rust functions and serialized results. Managed metadata remains version 1 in each mod's `meta.json`.

## Module ownership

Per-instance ownership sidecars isolate each game installation while keeping legacy version-1 sidecars readable. Preserved source holdings protect cross-filesystem transfers so an original file is never discarded before verification completes. Core modules own validation, locking, and recovery; native controllers own review state and asynchronous queues.

| Boundary | Owner |
| --- | --- |
| Safe components, relative paths, containment, and atomic writes | `core::fs_scope` |
| Version-1 metadata and staged folder import | `core::managed_storage` |
| Per-instance link records, placement projection, and legacy sidecars | `core::link_ownership` |
| Game folder creation and per-game managed mod moves | `core::game_folders` |
| Shared mutation lock, durable operation journals, and startup recovery | `core::operation` |
| Bounded ZIP extraction | `core::archive_import` |
| Verified symlink creation and removal | `core::toggle` |
| External migration, preserved originals, and single-mod grouping | `core::external_migration` |
| Managed-only trash, historical restore layouts, and reviewed permanent deletion | `core::lifecycle` |
| Collections persistence (`collections.json`) and stale-write lock | `native::controls::collections` |
| Read generations, approved FIFO mutations, and UI result identity | Native controller and worker |

## Ownership, placement, and compatibility

A managed ID is a single safe path component (including older non-UUID IDs). Manifest entries in `meta.json` are nonempty relative paths without parent traversal, and metadata must match its containing bundle ID. Symlinked ancestor directories cannot authorize writes outside a selected root; dangling leaf symlinks still count for ownership and collision checks.

Per-instance ownership records live under `mods/<mod-id>/links/<instance-key>.json`, keyed by the canonical game `Mods` path. Each record binds its bundle, instance, exact live-to-managed file mappings, and per-game folder placement (original paths, game root, or a named subfolder). Moving a managed mod updates placement and owned symlinks for the selected game without altering `ModMetadata.files` or other game installations. Disabling verifies the actual symlink target before unlinking; replacement files or foreign symlinks stay untouched and raise an issue.

Legacy `modId` and `mod_id` sidecars remain readable as original placement until an instance moves or updates its record.

Trash accepts valid managed bundles only and never infers ownership from filename prefixes or shared directories. Restore handles normal managed bundles, legacy external wrappers, mixed `metadata/` wrappers, and single files, validating every destination before moving. Permanent deletion (`TrashDeletion`) applies only to reviewed app-managed mods already in Trash: before unlinking, core revalidates app ownership and verifies that the reviewed trash contents have not changed. Unmanaged files and unrelated system trash are never touched.

## Recovery and writes

All filesystem mutations serialize under one shared core writer lock (`ts4-mod-manager-writer-`). Nested helpers share that lock rather than re-acquiring it. Multi-step operations (including toggles, migrations, folder moves, trash, and restore) journal intended paths and phases before performing side effects.

- **Folder and ZIP imports.** Folder imports publish a complete staged bundle. ZIP preflight rejects duplicate normalized paths, symlinks, special files, escaping paths, and occupied targets, streaming with limits of 100,000 entries, 2 GiB per entry, and 8 GiB total. RAR and 7z stay unsupported until extraction enforces the same bounds.
- **External migration.** Migration preserves each original file or symlink before placing a managed symlink. Symlinks pointing outside the root act as read-only copy sources. Rollback restores preserved originals only to unoccupied paths.
- **Game folder moves.** Creating a folder validates a single directory name beneath a real parent in `Mods`. Moving a managed mod rechecks ownership, collisions, duplicate paths, and `.ts4script` depth (root or one directory beneath `Mods`) under the lock before updating placement and owned links in one transaction.
- **Cross-device transfers.** Cross-filesystem trash and restore verify copied contents before retiring the source into a recovery holding so no transfer can discard the only original or overwrite a newly created user file.
- **Atomic writes and recovery.** Metadata, ownership sidecars, collections, and recovery records use atomic replacement. Core startup recovery runs before further mutations, preserving ambiguous or changed user paths with an actionable issue.

## Native queue and UI contracts

The catalog scanner can coalesce overlapping reads, while approved filesystem mutations execute on a dedicated FIFO worker carrying operation ID, game root, and entry identity. Closing the window waits for approved jobs to finish. Stale scans, source lookups, and metadata replies cannot overwrite another game instance's catalog or selection.

- **Direct vs. reviewed actions.** Managed mod On/Off toggles apply directly on click under core locking, ownership checks, and journaling, reporting failures in header Activity and error toasts. Imports, external migrations, `Manage as one mod`, folder creation, folder moves, renames, source attachments, trash, restore, and permanent trash deletion all keep explicit review dialogs.
- **Truth from scans.** After any mutation, a fresh scan supplies enabled state, effective folder paths, and file membership. Metadata edits cannot overwrite scan facts.
- **Source and preview safety.** Source candidates come strictly from real CurseForge API results, weak matches display warnings, broken candidate/detail images hide, broken card images fall back to `No Preview`, and preview requests omit `Referer`.

## Settings and release

Settings persist locally to `~/.config/ts4-mod-manager/settings.json` with atomic replacement and `0600` Unix permissions. CLI overrides apply only to the current launch. Explicit JSON export/import uses version 1:

```text
{version: 1, theme: "light" | "dark" | "system", gameRoots: string[],
 selectedRoot?: string, curseforgeApiKey?: string}
```

Standard exports omit `curseforgeApiKey` and custom theme arrays (custom themes have their own JSON copy/import controls). Importing validates and previews settings before staging them into the Settings draft. API keys never enter `meta.json`, operation journals, logs, or diagnostics.

Release archives include the executable, `.desktop` file, icon, and dependency licenses. See [process-crash verification](process-crash-verification.md) for the twelve SIGKILL recovery scenarios and [development guide](development.md#validate-changes) for current validation commands.
