<p align="center">
  <img src="native/assets/logo.svg" width="640" alt="PlumCrate logo">
</p>

# PlumCrate

A local-first Sims 4 mod manager for Linux.

Browse your mods and custom content by cover photo, search by name or filename, group mods into collections, organize real folders inside `Mods`, and toggle what loads in your game with one click. Everything lives in a local library with recoverable trash.

[Website](https://plumcrate.vercel.app/) · [Player guide](https://plumcrate.vercel.app/guide) · [Getting started](#getting-started) · [Documentation](docs/README.md) · [Report a bug](https://github.com/VitorCesarinoMarchese/PlumCrate/issues) · [Releases](https://github.com/VitorCesarinoMarchese/PlumCrate/releases)

![PlumCrate in light mode showing the mod library with photo cards](docs/images/library-light.png)

*PlumCrate v0.0.1-alpha.5 in light mode with real mod covers in an isolated demo library. [Cover credits and screenshot sources](docs/images/README.md).*

<details>
<summary>Dark mode</summary>

![PlumCrate in dark mode showing the mod library with cover art and on/off switches](docs/images/library-dark.png)

</details>

<details>
<summary>Settings and theme preview</summary>

![PlumCrate Settings with appearance controls and a live theme preview](docs/images/settings.png)

</details>

## What you can do

| Feature | What it does |
| --- | --- |
| Browse your library | Switch between photo cards, compact list rows, and **Folders**. Search mod names and filenames, or filter by **All**, **On**, and **Off**. |
| Manage game folders | Create real folders inside `Mods` with **New folder**, move managed mods between folders with **Move to…** per game installation, or select loose files with companions and group them with **Review as one mod**. |
| Organize with collections | Create named **Collections**, add or remove managed mods, filter the library by collection, and turn an entire collection on or off from **Manage collection**. |
| Select in bulk | Click **Select** (or **Select all shown**) to enable, disable, add to a collection, or move multiple managed mods to trash in one step. |
| Toggle directly | Turn managed mods on or off straight from their cards or rows. New folder and ZIP imports start enabled. |
| Import local files | Import a local folder or ZIP archive, or review existing unmanaged files in your game folder before bringing them into managed storage. |
| Browse CurseForge | In **Discover**, search Sims 4 mods and custom content by content type, category, game version, and sort order. Read author descriptions, inspect per-release dependencies, and view screenshots inside the app. Requires your own API key in local Settings. |
| Install from CurseForge | Click **Download in browser** to open the official release download page in an isolated browser window. PlumCrate verifies the finished download by checksum, imports and enables it automatically, moves a newly downloaded unchanged file to system Trash (pre-existing verified downloads stay in Downloads; cleanup warnings never undo an install), and closes that window. |
| Track sources and updates | Attach a manual source URL or review CurseForge suggestions before saving. On **Updates** or **Your mods**, check attached CurseForge projects for newer public releases after confirming which release you installed, then open the mod page to download manually. |
| Recover or clear trash | Open **Trash** from the header to restore removed managed mods after reviewing where they go, or permanently delete trashed app-managed mods after an explicit confirmation step. |
| Customize themes | Pick light, dark, or system appearance, flip light/dark from the header, or build and share custom paired light/dark themes in **Settings**. |
| Update the AppImage | Check GitHub releases from **Settings → App updates**, approve verified downloads, and restart with the previous AppImage preserved as a backup. |

## Alpha release

**v0.0.1-alpha.5** speeds up library startup by overlapping the catalog scan with window launch and skipping redundant rescans when nothing needs recovery. See the [v0.0.1-alpha.5 release notes](docs/releases/v0.0.1-alpha.5.md) for download and verification commands.

Linux is the supported platform. Windows and macOS are not verified. Download the x86-64 AppImage from the [releases page](https://github.com/VitorCesarinoMarchese/PlumCrate/releases), or build from source with the [development guide](docs/development.md#run-the-app).

CurseForge browsing, browser-assisted installation, source lookup, and update checks all require your own CurseForge API key saved in local **Settings → Connections**. Local mod management works without a key or an account. Suggestions and installed-release records are saved only after you confirm them, and weak matches display a warning. Update checks open the mod page so you can download and replace local files yourself.

## Getting started

1. Launch PlumCrate and pick your **The Sims 4** folder, the directory that contains `Mods`. Once selected, click the folder button in the top bar anytime to switch game folders.
2. Browse your existing mods, or click **Add mods** to run **Import folder** or **Import ZIP**.
3. Flip the switch on any managed mod card or row to turn it on or off. Click a card or row to inspect its files and source details, or right-click for rename, folder move, source, and trash actions.
4. Switch to **Folders** to browse your `Mods` directory tree, create folders with **New folder**, move managed mods with **Move to…**, or select loose `.package`/`.ts4script` files and companions and choose **Review as one mod** → **Manage as one mod**.
5. Use **Select** and **Collections** in the toolbar to group managed mods and toggle or trash multiple mods at once.
6. Open **Trash** in the top bar to restore removed managed mods or permanently delete trashed entries you no longer want. Press `F1` anytime for shortcuts and quick help.

To install a mod from CurseForge, save your API key in **Settings → Connections**, select your game folder, open **Discover**, and click **Download in browser** on a card or release. An inline note explains source saving and automatic installation. After you complete any browser save prompt, PlumCrate verifies the file, imports and enables it, and cleans up the isolated download window. Read the project's **Description** and **Dependencies** first. Each required, optional, or tool dependency has its own **Download in browser** button because PlumCrate never pulls a dependency chain automatically.

See the [app guide](docs/native-app.md) for detailed instructions on [folders and collections](docs/native-app.md#folders-collections-and-bulk-selection), [browser-assisted installation](docs/native-app.md#install-from-a-browser-download), [mod update checks](docs/native-app.md#check-for-mod-updates), [settings and custom themes](docs/native-app.md#settings-and-custom-themes), and CLI options.

## Local storage and safety

Your library, collections, and settings stay on your machine. Local browsing and management need no network access. Optional CurseForge features and remote preview images send network requests when you use them, and preview fetches omit the `Referer` header. AppImages check GitHub releases for app updates unless you turn automatic checks off in **Settings → App updates**. See [AppImage updates](docs/app-updates.md).

On/off switches apply directly under core file locks and ownership checks. Imports, folder moves, external migration, source changes, trash, restore, and permanent trash deletion all keep explicit review steps. PlumCrate verifies ownership before removing symlinks, leaves unmanaged files untouched unless you explicitly confirm an external migration (which copies their contents into managed storage, moves the originals into a `.ts4-originals-*` backup directory beside `Mods`, and replaces those paths with managed links), and keeps removed managed mods in recoverable trash until you explicitly confirm permanent deletion. Read [storage and safety](docs/development.md#local-storage-and-safety) for exact file paths and recovery rules.

## Help and contribute

[Open an issue](https://github.com/VitorCesarinoMarchese/PlumCrate/issues) with what you expected, what happened, your Linux distribution, and reproduction steps. Screenshots help. Leave API keys and private paths out of reports.

For development, validation commands, and Linux packaging, read the [development guide](docs/development.md). Architecture docs, safety contracts, release notes, and historical records live in [docs](docs/README.md).

PlumCrate is an independent project and is not affiliated with Electronic Arts or Maxis.

Licensed under the [MIT License](LICENSE).
