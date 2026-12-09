# Product

<!-- impeccable:product-schema 1 -->

## Platform

Linux native desktop app built with Fastframe and egui. The UI lives in `native/` and calls the Rust domain library in `core/`.

## Users

The Sims 4 players managing local mods and custom content on Linux.

## Product purpose

Browse a local mod library by photo, organize mods with real game folders and collections, discover and install verified CurseForge downloads, and manage active mods without losing original files or metadata.

## Capabilities and constraints

- **Local management.** Folder and ZIP imports (new imports start enabled in the selected game), direct one-click On/Off toggles under core writer locks and ownership/collision checks, external file migration, grouping loose files with companions via `Review as one mod` → `Manage as one mod`, real game folder creation (`New folder`) and per-game managed mod moves (`Move to…`), named collections (`collections.json`), bulk selection (`Select`, `Select all shown`, bulk enable/disable/collection/trash), rename, explicit source attachment/removal, recoverable trash/restore, and version-1 settings backup/restore.
- **Permanent trash deletion.** Allowed only for reviewed app-managed mods already in Trash, after listing exact entries, requiring an explicit irreversible-deletion acknowledgement, and confirming. Core revalidates app ownership and unchanged contents before deletion. Unmanaged files and unrelated system trash are never deleted.
- **CurseForge Discover and project details.** Provider search across all nine content types, scoped categories, game versions, sorting, pagination with background next-page preloading, summaries, HTML-parsed author descriptions, images, per-release dependencies, and author-linked mod inspection using an API key saved in local Settings. Already-linked projects show `View in library`. Reading descriptions and inspecting dependencies save no source metadata and approve no downloads.
- **Browser-assisted installation.** Clicking `Download in browser` approves saving the real CurseForge source and installing the verified file in the selected game (disclosed inline with no extra popup). PlumCrate opens `/download/{fileId}` in an isolated browser profile window, watches Downloads for up to 10 minutes, verifies byte length and published SHA1/MD5 checksums, imports and enables the mod, closes that owned window, and moves a newly arrived unchanged download to recoverable system Trash (pre-existing verified downloads stay in Downloads, and cleanup warnings do not undo a completed install). Each dependency or resolved author-linked mod requires its own click; no dependency chains are pulled automatically.
- **Manual mod update checks.** Managed mods with explicitly attached CurseForge projects support manual update checks, installed-release confirmation (with SHA-256 content digest invalidation), in-app notices, and opening the provider project page for manual replacement. Update checks never download or replace mod files.
- **AppImage updates.** AppImages check GitHub releases on startup and every 24 hours (configurable in Settings), verify downloaded assets, require user approval to download and restart, and preserve the previous AppImage as a backup.
- **Activity and notifications.** Task progress, notices, errors, and 30-entry session history live in header `Activity` (nonmodal popup; closing never cancels work) and bottom-right toasts (5-second routine expiry; persistent deduplicated errors). Review modals suppress Activity and toasts. No operating-system notifications are sent.

## Brand and UI direction

PlumCrate uses a Sims 4 main-menu design with a full-width blue gradient top header, diagonal spotlight beams, skewed Plumbob-green active destination tabs (`YOUR MODS`, `DISCOVER`, `UPDATES`), glossy pill controls, section banners, and white cards in light mode, paired with a navy header and charcoal surfaces in dark mode. Utility controls (appearance toggle, `Help`, `Activity`, game folder selector, `Trash`, `Settings`) live in the header and adapt at narrow widths.

Library views offer photo cards (default), compact list rows, and `Folders`, with live name/filename search and `All`/`On`/`Off` plus collection filters. Discover keeps filters behind a collapsed `Filters` button and collapses its toolbar while scrolling down results, restoring on upward input, in the bottom quiet buffer (rendered toolbar height + 96 points), or via `Ctrl+F`. Saved appearance preferences and paired Light/Dark custom themes persist locally.

## Product principles

- Keep the app local-first.
- Keep management actions explicit and recoverable.
- Prioritize fast library browsing and photo recognition.
- Preserve complete file and source inspection.
- Never invent cover photos, authors, source candidates, or counts.
