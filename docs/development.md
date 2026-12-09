# Development and release packaging

Run commands in this guide from the repository root. For app features, controls, and CLI flags, see the [native app guide](native-app.md).

Both crates (`core` and `native`) and release archives use Cargo version `0.0.1-alpha.5`. PlumCrate is licensed under the [MIT License](../LICENSE), which is bundled inside Linux release archives alongside dependency licenses.

## Run the app

Requirements: Rust 1.98 or newer, Cargo, and a graphical Linux session. Python 3.11 or newer is needed for verification and packaging.

Install native graphics build dependencies on Ubuntu or Debian:

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```

Launch from the repository root:

```bash
cargo run --manifest-path native/Cargo.toml --locked
```

Open a specific Sims 4 folder containing `Mods`:

```bash
cargo run --manifest-path native/Cargo.toml --locked -- --root '/path/to/The Sims 4'
```

Use `--settings` to open Settings directly. See [CLI options](native-app.md#build-launch-and-cli-options) for all flags. Linux is the supported platform; other desktop OSes are not verified.

## Local storage and safety

PlumCrate uses `rfd` with the XDG desktop portal for native file and folder pickers (falling back to Zenity when the portal is unavailable). The adapter in `native/src/file_picker.rs` returns paths asynchronously on a channel while `Controls` retains the request's purpose and import identity, handles cancellation, and preserves confirmation and safety checks.

Local files live under standard XDG directories and keep their pre-rename identifiers so existing libraries remain accessible:

| Purpose | Path |
| --- | --- |
| Managed mod library | `~/.local/share/sims4-mod-manager` (override with `--managed-root`) |
| Per-mod metadata and link ownership | `~/.local/share/sims4-mod-manager/mods/<mod-id>/meta.json` and `links/<instance-key>.json` |
| App settings | `~/.config/ts4-mod-manager/settings.json` (atomic writes, `0600` on Unix) |
| Saved collections | `~/.config/ts4-mod-manager/collections.json` (locked via `collections.lock`) |
| Remote photo cache | `~/.cache/ts4-mod-manager/photos` (128 MiB cap, 8 MiB per image, 7-day refresh) |
| Recoverable trash | `~/.local/share/Trash/files` |

Key safety contracts:

- **Scanning.** Reading a game folder never creates `~/.local/share/sims4-mod-manager`. Unreadable folders, unreadable entries, or corrupt `meta.json` files report an incomplete scan instead of pretending to succeed with partial data.
- **Direct toggles.** Enabling or disabling a managed mod runs directly from its switch without a review popup, while holding the core writer lock, checking link ownership and collisions, and journaling the operation.
- **Reviewed mutations.** Folder and ZIP imports, external file migration, `Manage as one mod`, folder creation, per-game folder moves, renames, source attachment/removal, moving to trash, restoring from trash, and permanent deletion of trashed app-managed mods all require explicit review and confirmation.
- **Trash and permanent deletion.** Moving managed mods to trash keeps them recoverable. Permanent deletion is limited to reviewed app-managed mods already in Trash and requires checking an irreversible-deletion acknowledgement before confirming; PlumCrate revalidates app ownership and unchanged contents before deleting. Unmanaged files and unrelated system trash are never deleted.
- **CurseForge isolation.** Source lookup, browsing, update checks, and browser-assisted downloads run separately from local management with bounded timeouts (20-second shared budget, 5-second per-request cap). API keys live only in untracked `.env` or local `settings.json`, never in `meta.json`, operation history, or git. Settings exports omit the API key unless explicitly requested; custom themes use a separate JSON export.
- **Recovery and shutdown.** Startup recovery inspects interrupted operations and preserves ambiguous or changed user paths with an actionable issue. Closing the window waits for approved filesystem mutations to finish without blocking on read-only provider I/O.

## Validate changes

Run all eight required checks before finishing any change:

```bash
cargo test --manifest-path core/Cargo.toml --locked
cargo test --manifest-path native/Cargo.toml --locked
cargo clippy --manifest-path native/Cargo.toml --locked --all-targets -- -D warnings
cargo build --manifest-path native/Cargo.toml --release --locked
python3 -m unittest discover -s native/tests -p 'test_*.py'
python3 native/verify.py --binary native/target/release/plumcrate
native/target/release/plumcrate --verify-workflows
python3 native/verify_package.py --binary native/target/release/plumcrate
```

What each verifier covers:

- `verify.py` builds temporary 100-, 1,000-, and 10,000-group catalogs, checks Unicode and filename search plus invalid paths, and verifies that input files stay unchanged.
- `--verify-workflows` exercises folder/ZIP imports, direct enable/disable across two game instances, external migration, rename, source attachment, trash/restore, missing-key handling, and byte preservation in isolated temporary fixtures.
- `test_repository.py` verifies that the resolved dependency graph contains no Tauri, WebKit, or Wry dependencies.
- `verify_package.py` extracts the packaged Linux archive and runs the shipped binary against isolated catalog and workflow fixtures.

### Refresh screenshots and run targeted checks

To regenerate the README screenshots (`docs/images/library-light.png`, `library-dark.png`, and `settings.png`) with the release binary and the eight real creator covers listed in [docs/images/README.md](images/README.md):

```bash
python3 native/capture_readme.py
```

For isolated synthetic UI captures (light, dark, narrow windows, Settings, and custom themes):

```bash
python3 native/verify_navigation.py --capture-dir native/target/navigation-captures
```

Additional targeted verification scripts:

- `python3 native/verify_browser_links.py` checks release URL dispatch and stalled-browser non-blocking behavior.
- `python3 native/verify_download_cleanup.py` verifies real-browser download, verified installation, recoverable Trash cleanup, and owned-window closure offline.
- `python3 native/verify_hidden_download.py` checks background installation responsiveness when the window is covered on Hyprland Wayland.
- `cargo run --manifest-path native/Cargo.toml --locked --example verify_popups -- native/target/popup-captures` (and the other `verify_*` examples in `native/examples/`) renders production widgets against synthetic fixtures without modifying user files or saving settings.

## Package a Linux release

Build a portable tarball archive containing the binary, `.desktop` file, icon, and dependency license inventory:

```bash
python3 native/package.py --binary native/target/release/plumcrate
python3 native/verify_package.py --binary native/target/release/plumcrate
```

Archives write to `native/target/packages/`. CI builds on Ubuntu 24.04 and rejects binaries requiring glibc newer than 2.39; local builds inherit the host system's library versions. Before running offline metadata checks on a fresh checkout, populate the Cargo cache with `cargo fetch --manifest-path native/Cargo.toml --locked`.

For portable AppImage builds targeting the Ubuntu 22.04 (glibc 2.35) baseline, see [Build and verify an AppImage](appimage.md).

## Repository layout

```text
core/                 Rust domain library, CurseForge clients, and filesystem safety tests
native/               Fastframe/egui desktop app, UI tests, examples, and packaging scripts
native/assets/        PlumCrate wordmark, plumbob SVG, and desktop icon
native/icons/         Vendored Lucide SVGs
native/licenses/      Third-party font and icon licenses
website/              Bilingual marketing site, player guide, and Vercel release endpoint
.github/workflows/    CI validation and Linux release packaging
docs/                 App guides, technical contracts, release notes, and historical records
docs/archive/         Retired React/Tauri specifications and plans
```

Read [management safety design](native-management-design.md) for filesystem and recovery contracts, or [native design system](native-design.md) for UI tokens and layout behavior. Historical web/Tauri source remains in Git history, not in the active tree.
