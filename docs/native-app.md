# Native app guide

Run commands in this guide from the repository root. See the [development guide](development.md) for build dependencies, local storage paths, and full validation commands.

PlumCrate is a Linux desktop app built with Fastframe and egui on top of the Rust domain library in `core/`. A replaceable background reader handles catalog scans (overlapping with window startup so the library populates quickly), while a separate FIFO worker executes approved management operations and reports queued, running, and finished states.

## Top bar and navigation

A full-width top header bar holds navigation at every window size:

- **Brand and destinations.** The **PlumCrate** logo sits on the left beside three main tabs: **Your mods**, **Discover**, and **Updates**. Below 900 logical points wide, the tabs wrap onto a second row inside the header.
- **Utility controls.** The right side holds the Light/Dark appearance switch (hidden while Settings is open), **Help** (`F1`), **Activity**, the selected game folder button (**The Sims 4**, clicking opens the folder picker), **Trash**, and **Settings**. Below 1260 logical points, utility pills collapse to compact icon buttons with hover tooltips; below 900 points, **Settings** also collapses to an icon.
- **Game folder bar.** When no game folder is selected (or during manual path entry), a bar beneath the header offers **Choose folder**, a text field with **Open**, and a **Detected game folders** dropdown.

**Help** (`F1`) opens a scrollable reference popup covering library tasks and keyboard shortcuts:

- `Ctrl+F` focuses search (and closes open details or Help)
- `Alt+Left` / `Alt+Right` steps through open mod details in the current filtered order
- `Tab` moves focus; `Enter` / `Space` activates buttons
- `Escape` backs out one level: menus close first, then Help or review popups, then mod details or Settings (keeping unsaved Settings drafts intact). At the library, `Escape` does not quit the app.

## Browse the library

Fresh settings start in light mode. The **Your mods** header row shows the title, visible count (or folder summary in **Folders** view), a **Rescan mods** refresh button, and **Add mods**.

- **Search and filters.** Search matches display names and filenames as you type. **All**, **On**, and **Off** pills show real catalog counts and intersect the current search query without changing any files.
- **Views.** Switch between photo **Cards** (default), compact **List** rows, and **Folders** on the right side of the filter row. Switching between cards and list keeps your search and selected mod. Below 220 logical points of available content height, cards temporarily display as compact list rows without changing your saved view; below 64 points of list height, rows shrink to 48 points (40-point thumbnails) so the On/Off switch stays visible.
- **Virtualization and previews.** Cards, list rows, folder rows, and file lists render only visible rows. Saved local PNG, JPEG, WebP, and GIF images read in place; remote HTTP(S) previews load in the background without a `Referer` header and cache under `~/.cache/ts4-mod-manager/photos` (128 MiB cache limit, 8 MiB per photo, 7-day refresh with offline fallback). Missing, broken, or unsupported previews show **No Preview**. When no visible mod has a preview, cards use a shorter layout.
- **Mod details.** Click a card or list row to open a centered details popup showing a larger contain-scaled preview, saved source metadata, and the file list (**Copy** copies all paths and confirms with **Copied**). Use **Previous** / **Next** or `Alt+Left` / `Alt+Right` to step through filtered mods. Click outside, press `Escape`, or click **Close** to return without losing selection.

## Folders, collections, and bulk selection

### Game mod folders

Switch to **Folders** to inspect the real directory tree inside the selected game's `Mods` folder, including empty directories when viewing **All** mods without a collection filter.

- **Create a folder.** Click **New folder** to create a real directory beneath `Mods` (at the root or inside any existing subfolder). The tree expands and scrolls to the new folder after refresh.
- **Move a managed mod.** Choose **Move to…** in **Folders** (or **Move to folder…** from a managed mod's menu or details). The review popup lists the selected game, destination, and projected paths for every file in the bundle, including previews and configs. Enabled mods stay enabled at their new path; disabled mods remember their placement and install there when enabled later. Placement is stored per game installation, so moving a mod in one game leaves other game installations unchanged. Occupied destinations and `.ts4script` files placed deeper than one subfolder beneath `Mods` are rejected before anything changes.
- **Manage loose files together.** Unmanaged files appear in their folders with checkboxes. Select a `.package` or `.ts4script` file along with any companion files it needs, click **Review as one mod**, check the name and paths, and confirm **Manage as one mod**. PlumCrate groups those files under one managed bundle and switch while preserving their locations in the game.

### Collections

Collections group managed mods across your library without moving files on disk. They are saved in `~/.config/ts4-mod-manager/collections.json` using an atomic write and file lock (`collections.lock`) that rejects stale edits from another window.

- **Create and filter.** Click **New collection** to create a named collection (1 to 80 characters, unique case-insensitively). Pick a collection from the **Collections** dropdown to filter the library, or choose **Entire library** to clear the filter.
- **Manage an active collection.** With a collection selected, **Manage collection** offers **Rename…**, **Enable collection**, **Disable collection**, and **Delete collection…**. Deleting a collection removes only the grouping; its mods stay in your library.
- **Add or remove mods.** Enter **Select** mode, pick one or more managed mods, and use **Add to collection** (into an existing collection or **New collection…**) or **Remove from collection** while viewing a collection. External mods must be moved into managed storage before joining a collection.

### Bulk selection

Click **Select** (labeled **Select mods** in **Folders** view) to enter selection mode. Click **Done** to exit and clear the selection.

While selecting, the toolbar shows the selected count alongside **Select all shown**, **Clear selection**, **Enable selected**, **Disable selected**, collection membership actions, and **Move selected to trash**. Bulk enable, disable, collection, and trash actions apply only to managed mods; external mods are skipped and stay untouched.

## Import, manage, and trash mods

- **Import folder and Import ZIP.** Open **Add mods** to launch your desktop file picker (starting in Downloads when present, otherwise your home folder, and remembering the last location for the session). After picking a folder or ZIP archive, review the path and edit the suggested mod name before clicking **Import**. Originals stay untouched. New imports start enabled in the selected game; if an enable conflict blocks installation, the imported bundle remains stored in your library and PlumCrate shows a warning so you can resolve the conflict and toggle it on afterward.
- **Direct On/Off switches.** Flipping the switch on a managed mod card, list row, folder row, details popup, or context menu enables or disables it immediately without a confirmation dialog. Core locking, ownership verification, collision checks, and operation journaling still run on every toggle. Failures appear as persistent error notices in **Activity**.
- **Context menu and external migration.** Right-click a card or row (or use **More actions** in details) for rename, **Move to folder…**, source lookup/attachment/removal, and **Move to trash**. Unmanaged external mods always go through an explicit file review before moving into managed storage.
- **Review popups.** Imports, renames, folder moves, source attachments, settings imports, and destructive confirmations share a centered modal layout over a dimmed library. Long paths wrap, long bodies scroll, and action buttons stay visible. `Cancel`, `Escape`, or clicking the backdrop dismisses a review without applying changes.
- **Trash and permanent deletion.** Click **Trash** in the top bar to list removed managed mods. **Restore** opens a destination review before moving files back. For app-managed mods in Trash, **Delete permanently…** opens a confirmation review listing the exact entries; you must check the irreversible-deletion acknowledgement before **Delete permanently** becomes active. PlumCrate revalidates app ownership and unchanged contents before deleting and never touches unmanaged files or unrelated system trash.
- **Header Activity and toasts.** **Activity** in the top bar shows running tasks, warnings, errors, and operation history (up to 30 in-memory entries per session; evicts the oldest routine or dismissed entry first, including an incoming routine notice if 30 undismissed errors are already retained, and drops the oldest undismissed error only when another error arrives while full of errors). Its `X` button, outside click, and `Escape` close the panel without cancelling work. Routine bottom-right toast notifications expire after 5 seconds; errors stay visible until dismissed. Confirmation modals suppress Activity and toasts.
- **Startup recovery.** On startup, core recovery checks for interrupted operations and reports any ambiguous or changed paths without overwriting user files. Closing the window waits for approved management operations to finish.

## Browse CurseForge

**Discover** provides a Sims 4 CurseForge browser that works even before you pick a game folder. It uses the API key saved in local **Settings → Connections**; unsaved draft edits do not affect requests. When no key is saved or the key is rejected, **Open Settings** appears.

- **Search and filters.** Enter a query and click **Search** or press `Enter` (`Ctrl+F` focuses the search field). Click **Filters** (collapsed by default, displaying active filter count and current sort) to choose **Browse by** (Mods, Create a Sim, Build / Buy, Rooms / Lots, Sims / Households, Pets, Save Files, Worlds, or Translations), a scoped **Category**, **Game Version** (newest first), and **Sort by** (Relevancy, Popularity, Latest update, Date released, Total Downloads, or A-Z). **Clear filters** resets content type, category, and game version while keeping your query and sort. Below 600 logical points of window height, expanded filters scroll independently so **Clear filters** stays reachable.
- **Pagination and preloading.** Results display 24 projects per page (within CurseForge's 10,000-result cap). PlumCrate preloads the next page in the background and caches recent pages for **Previous** and **Next**. A new search, filter change, or saved key change clears the cache.
- **Auto-hiding toolbar.** Scrolling down through results collapses the Discover heading, search bar, filters, disclosure note, and pagination so more cards fit on screen. Scrolling up, reaching the bottom quiet buffer, pressing `Ctrl+F`, opening filters, or focusing search restores the toolbar. The global top bar always stays visible.
- **Library recognition.** Projects already linked via a user-confirmed CurseForge source attachment display a checkmarked **View in library** button on their card (and **In your library** in project details), including disabled mods or mods hidden by search, status, or collection filters. Clicking **View in library** clears active library filters and opens that mod's details in **Your mods**. Name matches alone never count.
- **Worker isolation.** Provider requests run on a separate read-only worker with bounded timeouts and request coalescing so late responses cannot overwrite newer searches. Normal shutdown does not wait for provider I/O.

## Read a project and review its dependencies

Click a CurseForge card's photo or body to open its details page (**Back to results** or `Escape` returns to search results). Wide windows show the author's description beside the release selector and dependencies; narrow windows stack the description first. **Description** and **Dependencies** buttons jump to each section.

- **Author document.** Descriptions keep headings, paragraphs, lists, quotes, preformatted blocks, table rows, images, and safe HTTPS links as native widgets. Website scripts and styles never run. Broken detail images hide; preview fetches omit `Referer`. Description and release lookups fail and retry independently.
- **Per-release dependencies.** Under **Dependencies for this release**, choose the release you want. Dependency rows describe that specific file. Required, optional, and tool dependencies each offer their own **Download in browser** action; incompatible, embedded, included, and unknown relations stay visible without a download button.
- **Author-linked mods.** Valid CurseForge Sims 4 project links found inside the author's description appear separately. Clicking **Inspect linked mod** verifies an exact provider match before offering **Download in browser**.
- **Read-only inspection.** Reading descriptions and inspecting dependencies never saves source metadata, approves downloads, or pulls dependency chains automatically. Static placeholders reserve layout space while sections load.

See [CurseForge project-details contracts](project-details.md) for HTML parsing bounds and lookup validation rules.

## Install from a browser download

Browser-assisted installation handles CurseForge releases when direct API downloads are unavailable. Save your API key in **Settings → Connections** and choose your Sims 4 folder first.

1. Optionally change **Settings → Folders → Browser download folder** if your browser saves outside your default XDG Downloads directory (`~/Downloads`). This override lasts for the current session.
2. In **Discover**, click **Download in browser** on a card (uses the latest eligible release) or choose a specific release inside project details and click **Download in browser**.
3. The inline disclosure explains that clicking approves saving the selected source and installing verified files in your selected game. PlumCrate opens the official `/download/{fileId}` page in a separate browser window with an isolated temporary profile so your normal browser windows and sessions stay untouched.
4. Complete any browser download or save prompt. PlumCrate watches the download folder for up to 10 minutes, verifies the finished file by exact byte length and published SHA1 or MD5 checksum, imports it, enables it in the selected game, moves a newly downloaded unchanged file to recoverable system Trash (`gio trash`), and closes the isolated browser window.

Only stable public ZIP, `.package`, and `.ts4script` releases up to 2 GiB with published length and checksums qualify. Matching checks file contents rather than filenames; symlinks and temporary browser files are ignored. A matching download that already existed in Downloads before the watch started can still be installed and stays untouched in Downloads. Changed files and failed downloads are never moved to Trash, and if moving to Trash fails after installation, PlumCrate keeps the installed mod and reports a cleanup warning in Activity. Existing game files are never overwritten, and an intact managed copy of the same project and release is reused instead of duplicated.

Track progress, cancel (**Cancel download import**), or retry from header **Activity**. Cancelling, switching game folders, changing the saved API key, or closing the app revokes pending work before publication starts. This workflow installs releases without replacing an older managed version automatically. See [browser-assisted installation](browser-downloads.md) for full contracts.

## Check for mod updates

**Check updates** (on **Your mods** or **Updates**) checks managed mods that have an explicitly attached CurseForge project. Manual URLs alone are not eligible. Checks use your saved local API key, run only when you request them, and never download or replace mod files automatically.

Browser-assisted imports already save their verified installed-release baseline. For other managed mods:

1. Use **Find source** and confirm the real CurseForge project if none is attached.
2. Click **Check updates**, then open the mod's details (**Review**). Until you confirm a release, PlumCrate reports an unknown installed version.
3. Under **Record installed release**, pick the release matching your local files, click **Review installed release**, and confirm **Record installed release**.
4. Click **Check this mod** to compare your recorded release against current public releases.
5. If **Update available** appears, click **Open mod page** to download the update in your browser and replace your local files yourself. Afterward, check again and record the newly installed release.

Update records store a SHA-256 digest of the managed `files` directory in `meta.json`. Editing, adding, renaming, or removing files inside the mod invalidates the recorded version until you confirm again. Changing or removing the attached source clears the record. See [mod update checks](mod-updates.md) for release comparison rules.

## Settings and custom themes

Click **Settings** in the top bar (or launch with `--settings`) to open the settings page. **Appearance**, **Folders**, **Connections**, **App updates**, and **Backup** organize preferences. **Save changes**, **Discard changes**, and a **Saved** / **Not saved** status indicator stay pinned above the scrolling content. Leaving Settings via **Back to library**, a top destination tab, or `Escape` keeps your unsaved draft intact; **Discard changes** reverts all draft edits and restores staged theme deletions.

- **Appearance.** Pick **Light**, **Dark**, or **System** window mode, stay on **Built-in**, or create and edit custom themes (**New theme** / **Edit colors**). Each custom theme holds separate **Light colors** and **Dark colors** palettes with six `#RRGGBB` roles (Buttons & links, Page background, Cards & menus, Main text, Secondary text, Outlines) and a live production-widget preview. Invalid hex values or empty/duplicate names block saving; low-contrast combinations keep your chosen fills while adjusting text and links toward 4.5:1 readability. Use **Copy theme JSON** and **Preview imported theme** to export or import paired (or legacy single-palette) theme JSON. Outside Settings, the header Light/Dark button immediately saves only the color mode without applying unsaved Settings drafts.
- **Folders.** Manage remembered Sims 4 game folders, pick the startup folder, and set a session override for **Browser download folder**.
- **Connections.** Save or clear your local CurseForge API key. Provider requests keep using the saved key until you click **Save changes**.
- **App updates.** Check GitHub releases manually (**Check for app updates**) or toggle **Automatically check for app updates** (runs on startup and every 24 hours in AppImage builds). Downloads and restarts always require approval. See [AppImage updates](app-updates.md).
- **Backup.** Export saved settings to an unused JSON path (default suggestion `plumcrate-settings.json`, omitting the API key unless **Include API key in export** is checked, and omitting custom themes for version-1 compatibility) or import a version-1 JSON file up to 1 MiB with preview and confirmation. Confirmed imports stage into the Settings draft until **Save changes**.

Settings save atomically with `0600` Unix permissions to `~/.config/ts4-mod-manager/settings.json`. API keys never enter mod metadata or operation history.

## Build, launch, and CLI options

Requires Rust 1.98 or newer, Cargo, and native Linux graphics libraries. `native/Cargo.toml` and `native/Cargo.lock` pin Fastframe (`bb79dbddef01e660f9cfc37ccd9dff1c299a8d47`) together with matched egui/eframe 0.36.1 (`ba6790fe7cf46e58e8d27ce1524cbfdee745e938`) and winit 0.30.13 (`ed7caa9023f10b397f5b6ec8284a840cbd8a6f65`) revisions for Wayland frame pacing and hidden-window responsiveness.

Launch from source:

```bash
cargo run --manifest-path native/Cargo.toml --locked
```

Supported CLI flags (`plumcrate --help`):

| Flag | Purpose |
| --- | --- |
| `--root PATH` | Open a specific `The Sims 4` folder containing `Mods` |
| `--managed-root PATH` | Override managed library directory (default: `~/.local/share/sims4-mod-manager`) |
| `--home PATH` | Override home directory used for detection, settings, collections, and default managed root |
| `--query TEXT` | Set an initial name/filename search query |
| `--settings` | Open directly on the Settings page |
| `--dark` | Launch in dark mode for this run |
| `--size WIDTHxHEIGHT` | Initial window size from `640x480` to `3840x2160` (default: `1200x800`) |
| `--inspect` | Print catalog JSON to stdout and exit (requires `--root`) |
| `--screenshot PATH` | Render a fixed-size PNG screenshot and exit (requires `--root`) |
| `--verify-workflows` | Run the self-contained management workflow suite on temporary fixtures and print JSON |
| `--version`, `-V` | Print the binary version and exit |
| `--help`, `-h` | Print CLI usage and exit |

CLI overrides apply only to that launch and do not overwrite saved settings. Scanning never creates `~/.local/share/sims4-mod-manager`; unreadable entries or corrupt `meta.json` report an incomplete scan while keeping the previous successful catalog visible.

Example headless catalog inspection:

```bash
native/target/release/plumcrate --root '/path/to/The Sims 4' --inspect --query 'filename'
```

## Verification and capture helpers

See the [development guide](development.md#validate-changes) for the eight required repository validation commands. Additional targeted scripts live in `native/`:

- `python3 native/capture_readme.py` regenerates the README screenshots (`docs/images/library-light.png`, `library-dark.png`, `settings.png`) at 1440x1000 using the release binary and the eight public creator covers listed in [docs/images/README.md](images/README.md).
- `python3 native/verify_navigation.py --capture-dir native/target/navigation-captures` captures 15 isolated synthetic library, Settings, and custom-theme PNGs.
- `python3 native/verify_browser_links.py` checks exact release URL dispatch and verifies that a stalled default-browser lookup does not block the window event loop.
- `python3 native/verify_download_cleanup.py` exercises real-browser download, verified installation, recoverable system Trash cleanup, and owned-window closure offline.
- `python3 native/verify_hidden_download.py` verifies covered-window background installation and compositor responsiveness on Hyprland Wayland.
- `python3 native/benchmark.py --native native/target/release/plumcrate --mods 1000 --runs 3 --output native/target/benchmark.json` measures window mapping and process memory on Hyprland without touching real game data.
- `cargo run --manifest-path native/Cargo.toml --locked --example <name> -- <output-dir>` runs fixture-only widget capture examples (`verify_activity`, `verify_browser_import`, `verify_discovery`, `verify_game_folders`, `verify_popups`, `verify_preferences`, `verify_project_details`, `verify_selection`, `verify_toggles`, `verify_trash`, `verify_updates`).

Navigation, layout, folder, and file icons are vendored from [Lucide](https://github.com/lucide-icons/lucide/tree/main/icons) under `native/licenses/Lucide-LICENSE.txt`.
