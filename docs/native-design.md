---
name: PlumCrate native
description: Sims 4 menu-inspired native desktop theme for managing local mods.
colors:
  accent-light: "#1263CA"
  accent-dark: "#89B4FF"
  panel-light: "#EDF4F8"
  panel-dark: "#17191E"
  surface-light: "#FFFFFF"
  surface-dark: "#22252C"
  text-light: "#113A73"
  text-dark: "#EDF0F5"
  muted-light: "#4B6987"
  muted-dark: "#ACB4C0"
  border-light: "#C6D8E7"
  border-dark: "#3D444F"
  selection-fill-light: "#DCF2D4"
  selection-fill-dark: "#244438"
  selection-stroke-light: "#145212"
  selection-stroke-dark: "#8EE69A"
  header-start-light: "#1848A8"
  header-end-light: "#2474D6"
  header-start-dark: "#18254A"
  header-end-dark: "#233A72"
  tab-active-light: "#7CE64A"
  tab-active-text-light: "#0E2A4A"
  tab-active-dark: "#68D652"
  tab-active-text-dark: "#0E2216"
  banner-left-light: "#2A6CA8"
  banner-right-light: "#207E8A"
  banner-left-dark: "#204A7C"
  banner-right-dark: "#1A5E6E"
  primary-light: "#166CD8"
  primary-dark: "#266ACE"
  primary-text: "#FFFFFF"
  switch-on-light: "#4AAC2A"
  switch-off-light: "#A6BCCE"
  switch-on-dark: "#54C454"
  switch-off-dark: "#4C5C7A"
typography:
  headline:
    fontSize: "30pt"
  title:
    fontSize: "23pt"
  brand:
    fontSize: "18pt"
  card-title:
    fontSize: "15pt"
  body:
    fontSize: "13pt"
  label:
    fontSize: "12pt"
rounded:
  pill: "18pt"
  search: "20pt"
  card: "10pt"
spacing:
  item-horizontal: "10pt"
  item-vertical: "8pt"
  card-gap: "16pt"
  panel: "24pt"
components:
  card-light:
    backgroundColor: "{colors.surface-light}"
    textColor: "{colors.text-light}"
    rounded: "{rounded.card}"
    height: "238pt"
  card-dark:
    backgroundColor: "{colors.surface-dark}"
    textColor: "{colors.text-dark}"
    rounded: "{rounded.card}"
    height: "238pt"
  button-primary-light:
    backgroundColor: "{colors.primary-light}"
    textColor: "{colors.primary-text}"
    rounded: "{rounded.pill}"
  button-primary-dark:
    backgroundColor: "{colors.primary-dark}"
    textColor: "{colors.primary-text}"
    rounded: "{rounded.pill}"
---

# Design system: PlumCrate native

## Overview

PlumCrate uses a Sims 4 main-menu visual language built in Rust with Fastframe and egui. A full-width diagonal-lit blue top header, skewed lime-green active destination tabs, pale blue panels, crisp white cards, and glossy pill controls give light mode a Sims-inspired identity. Dark mode pairs a deep navy header with charcoal panels, raised neutral surfaces, blue primary actions, and bright green active states.

`native/src/settings.rs::ThemeColors::base`, `native/src/ui.rs::base_style`, `native/src/ui.rs::chrome_colors`, and `native/src/ui/sims_style.rs` are the source of truth for all colors, radii, and widget geometry. Dimensions use egui logical points. Fresh settings start in light mode while preserving existing saved preferences and custom themes.

## Colors

### Header, primary actions, and tabs

Blue gradients with subtle diagonal spotlight beams frame the top header bar (`#1848A8` to `#2474D6` in light mode; `#18254A` to `#233A72` in dark mode). Active destination tabs (`YOUR MODS`, `DISCOVER`, `UPDATES`) fill with Plumbob green (`#7CE64A` light / `#68D652` dark) and dark ink. Primary buttons (`Add mods`, `Search`, `Download in browser`) use solid blue fills with white text.

Active custom themes carry their six user-chosen roles (Buttons & links, Page background, Cards & menus, Main text, Secondary text, Outlines) into the top header, active tabs, primary actions, section banners, and switches. Text and switch knobs automatically adjust against each actual painted fill toward 4.5:1 contrast without discarding a valid custom background. Returning to **Built-in** restores the default palette.

### Selection, switches, and neutral surfaces

Green selection fills (`#DCF2D4` light / `#244438` dark) and borders (`#145212` light / `#8EE69A` dark) mark active filters, selected cards, and enabled toggles. Cards show a crisp selection outline rather than tinting the preview artwork.

Light mode pairs pale blue-gray panels (`#EDF4F8`) with white cards (`#FFFFFF`). Dark mode pairs charcoal panels (`#17191E`) with raised dark cards (`#22252C`). Full-width teal-blue gradient section banners (`INSTALLED & STORED MODS`, `ENABLED MODS`, `DISABLED MODS`, `GAME MOD FOLDERS`) separate controls from the library list when vertical space allows (at least 260 points available).

## Typography

PlumCrate uses Fastframe's detected system fonts and rendering settings. Page titles use 30-point strong text, popup titles use 23-point text, the top-bar `PlumCrate` brand uses 18-point text beside `native/assets/plumbob.svg` (22 by 34 points), card titles use 15 points, body text uses 13 points, and secondary metadata uses 12 points. Truncated names and file paths expose their full text on hover, and icon-only controls carry native AccessKit labels.

## Layout

### Top header bar

Every view shares a full-width top header bar with 24-point horizontal padding (14 points below 900 logical points):

- **Left.** `PlumCrate` plumbob logo and uppercase skewed destination tabs (`YOUR MODS`, `DISCOVER`, `UPDATES`). Below 900 points wide, destination tabs wrap cleanly onto a second row inside the header.
- **Right.** Appearance toggle (`Light` / `Dark`, hidden while Settings is open), `Help`, `Activity` (with active issue/task/message badge), the selected game folder pill (`The Sims 4`), `Trash`, and `Settings`. Below 1260 points wide, utility pills collapse to compact icons with hover tooltips; below 900 points, `Settings` also collapses to an icon.
- **Game folder bar.** Shown below the header only when no game folder is selected or during manual folder entry.

### Library views

Content uses 24-point panel margins. **Your mods** places `Rescan mods` and `Add mods` on the right of the title row, followed by manual `Check updates` (when linked mods exist), any update summary, the pill-rounded search bar (20-point radius, 48-point height, `Ctrl+F` hint, clear button), and the filter/action row: `All` / `On` / `Off` pills, `Select` (or `Select mods`), `Collections` selector, `New collection`, `Manage collection` (when active), and the `Cards` / `List` / `Folders` view switches on the right. Below 900 points wide, the collections toolbar wraps onto its own row.

- **Cards.** 16-point gap, 10-point corner radius, 140-point cover photo and 98-point text/footer area (shrinking to an 88-point photo area and 186-point total height when no visible mod has a saved preview). Columns compute as `max(1, floor((available_width + 16) / 236))`. Below 220 points of available height, cards temporarily display as compact list rows without altering the saved view preference.
- **List rows.** 64-point height with 44-point cover thumbnails; below 64 points of available list height, rows shrink to 48 points with 40-point thumbnails so the On/Off switch stays visible.
- **Folders.** Virtualized 48-point rows showing expandable real folders inside `Mods`, managed mod rows with switches and `Move to…`, and checkable loose files with a `Review as one mod` selection bar plus a `New folder` action.

### Popups, Activity, and toasts

- **Mod details.** Centered modal over a dimmed backdrop (up to 600 points wide, 24-point margin in narrow windows, preview shrinking from 240 to 120 points in short windows). Header and footer controls stay pinned while files and source metadata scroll. `Close`, `Escape`, or backdrop click dismisses without clearing selection. `Previous` / `Next` and `Alt+Left` / `Alt+Right` follow the active filter.
- **Review and confirmation dialogs.** Centered popups with 12-point corners, 24-point padding, scrollable bodies, and a pinned action row separated by a clean divider. `Cancel`, `Escape`, and backdrop clicks apply nothing. Destructive permanent Trash deletion highlights its irreversible state and disables confirmation until the acknowledgement checkbox is checked.
- **Settings.** Occupies the central panel (up to 1120 points wide) with `Back to library`, `Discard changes`, and `Save changes` pinned above `Appearance`, `Folders`, `Connections`, `App updates`, and `Backup` tabs. Custom theme color editors sit beside a live scoped preview on wide windows and stack on narrow windows.
- **Discover.** Collapsed `Filters` pill showing active filter count and sort, wrapped inline install/source disclosure, result range left and `Previous` / `Next` right, and a virtualized project card grid. Scrolling down hides the Discover toolbar (150 ms cubic-out collapse); scrolling up, entering the bottom quiet buffer (rendered toolbar height + 96 points), focusing search, expanding filters, or pressing `Ctrl+F` restores it while keeping the global top bar fixed.
- **Activity and toasts.** Header `Activity` opens a nonmodal anchored popup showing running tasks first, then session operation history (up to 30 entries; evicts the oldest routine or dismissed entry first, including an incoming routine notice if 30 undismissed errors are already retained, and drops the oldest undismissed error only when another error arrives while full of errors). Bottom-right toasts appear at a 24-point inset (up to 360 points wide); routine notices expire after 5 seconds while deduplicated errors stay visible until dismissed. Modals suppress both Activity and toasts.

## Elevation and shapes

Cards use subtle tonal contrast and soft drop shadows (`card_shadow`). Popups use deeper elevation over a dimmed backdrop. Pills use an 18-point corner radius, search shells use 20 points, cards use 10 points, and review/toast frames use 12 points. Static loading skeletons reserve layout space without shimmer or pulsing animations.

## Interaction rules

- Managed mod On/Off switches apply immediately on click without opening details or a confirmation popup.
- Review dialogs are mandatory for imports, external migrations, `Manage as one mod`, folder creation, folder moves, renames, source attachments, trash, restore, and permanent deletion of trashed app-managed mods.
- Preview image requests omit `Referer`. Broken card photos fall back to `No Preview`; broken source-candidate and project-detail images hide.
- Never fabricate cover art, authors, candidate URLs, or catalog counts.

See the [native app guide](native-app.md) for complete feature workflows and CLI options.
