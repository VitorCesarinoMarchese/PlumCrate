# Documentation

## Use the app

- [App guide](native-app.md): top navigation, library views, game folders, collections, bulk selection, CurseForge browsing, browser-assisted installation, mod update checks, trash, settings, and CLI flags.
- [Storage and safety](development.md#local-storage-and-safety): local data directories, source confirmation rules, ownership checks, and recovery behavior.
- [AppImage updates](app-updates.md): automatic checks, approved downloads and restarts, backups, and GitHub release asset rules.
- [Screenshot sources and credits](images/README.md): creator credits and how to regenerate the README screenshots.

## Technical contracts and design

- [Management safety design](native-management-design.md): filesystem ownership checks, per-instance link records, journaled recovery, game folder moves, and trash contracts.
- [Browser-assisted installation](browser-downloads.md): download verification, isolated browser profiles, cleanup, and session cancellation rules.
- [CurseForge project details](project-details.md): HTML description parsing limits, per-release dependency lookup, and author-linked mod checks.
- [Mod update checks](mod-updates.md): installed-release confirmation, digest invalidation, and provider caching.
- [Native design system](native-design.md): Sims 4 menu theme tokens, layout rules, typography, and component behavior.
- [Process-crash verification](process-crash-verification.md): twelve SIGKILL recovery scenarios, the migration regression, and test limits.

## Develop, package, and publish

- [Development guide](development.md): build requirements, running from source, validation commands, repository layout, and Linux archive packaging.
- [AppImage packaging](appimage.md): Ubuntu 22.04 glibc baseline build, bubblewrap setup, and runtime checks.
- [Website guide](../website/README.md): bilingual landing page, player guide, Vercel deployment, and search discovery.
- [Latest release notes (v0.0.1-alpha.5)](releases/v0.0.1-alpha.5.md): startup performance improvements and checksum verification.

## Historical records

These documents describe earlier revisions or completed feature plans. Use the [app guide](native-app.md) and [development guide](development.md) for current behavior and commands.

- [Game mod folders plan](game-mod-folders-plan.md)
- [Native UI polish verification](native-ui-polish.md)
- [Fastframe investigation](fastframe-investigation.md)
- [Native pilot design](native-pilot-design.md)
- [Migration plan](native-migration-plan.md), [completion report](native-migration-report.md), and [decision log](native-migration-decisions.tsv)
- [Local smoke report](local-smoke-report.md)
- [CurseForge API investigation](curseforge-api-spike.md) and [source lookup smoke report](source-lookup-live-smoke.md)
- [Retired React/Tauri documents](archive/README.md)
