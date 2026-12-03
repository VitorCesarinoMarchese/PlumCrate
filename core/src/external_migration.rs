use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{ErrorCode, ManagerError};
use crate::managed_storage::{create_managed_mod_transaction, ImportRequest};
use crate::mod_scan::{is_mod_file, scan_mods, ModSource, ScannedMod};
use crate::toggle::IssueEvent;
use crate::{fs_scope, link_ownership, operation};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MigrateResult {
    pub managed_mod_id: String,
    pub issues: Vec<IssueEvent>,
}

pub fn migrate_external_selection(
    managed_root: &Path,
    game_mods_dir: &Path,
    external_mod_key: &str,
    reviewed_files: &[String],
    selected_files: &[String],
) -> Result<MigrateResult, ManagerError> {
    let _guard = operation::acquire(managed_root)?;
    let external = find_external(managed_root, game_mods_dir, external_mod_key)?;
    let current: BTreeSet<_> = external.files.iter().collect();
    let reviewed: BTreeSet<_> = reviewed_files.iter().collect();
    if current != reviewed
        || reviewed.len() != reviewed_files.len()
        || current.len() != external.files.len()
    {
        return Err(ManagerError::new(
            ErrorCode::PathCollision,
            "The external file list has changed or is ambiguous. Review the files again.",
        ));
    }
    let selected: BTreeSet<_> = selected_files.iter().collect();
    if selected.len() != selected_files.len() || !selected.is_subset(&reviewed) {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            "Choose each file once from the reviewed external group.",
        ));
    }
    let name = selection_import_name(selected_files).ok_or_else(|| {
        ManagerError::new(ErrorCode::InvalidPath, "Select at least one package or script file.")
    })?;
    migrate_files(managed_root, game_mods_dir, external_mod_key, name.to_owned(), selected_files)
}

/// The library name that a successful migration of this selection will display.
pub fn selected_mod_display_name(files: &[String]) -> Option<String> {
    let name = selection_import_name(files)?;
    let detected = crate::metadata_names::detect_display_name(name);
    Some(if detected.trim().is_empty() { name.to_owned() } else { detected })
}

fn selection_import_name(files: &[String]) -> Option<&str> {
    let name = files
        .iter()
        .filter(|file| is_mod_file(file))
        .min()
        .and_then(|file| Path::new(file).file_name())?
        .to_str()?;
    // A leading [Creator] groups loose files. Use the item title when it follows the tag.
    let item_name = name
        .trim_start()
        .strip_prefix('[')
        .and_then(|text| text.split_once(']'))
        .map(|(_, title)| title.trim_start())
        .filter(|title| Path::new(title).extension().is_some())
        .unwrap_or(name);
    Some(item_name)
}

pub fn migrate_external_mod(
    managed_root: &Path,
    game_mods_dir: &Path,
    external_mod_key: &str,
) -> Result<MigrateResult, ManagerError> {
    let _guard = operation::acquire(managed_root)?;
    let external = find_external(managed_root, game_mods_dir, external_mod_key)?;
    migrate_files(
        managed_root,
        game_mods_dir,
        external_mod_key,
        external.name,
        &external.files,
    )
}

fn find_external(
    managed_root: &Path,
    game_mods_dir: &Path,
    external_mod_key: &str,
) -> Result<ScannedMod, ManagerError> {
    fs_scope::component(external_mod_key)?;
    let scanned = scan_mods(game_mods_dir, managed_root)?;
    let mut matching = scanned
        .into_iter()
        .filter(|entry| entry.key == external_mod_key)
        .peekable();
    if matching.peek().is_none() {
        return Err(ManagerError::new(
            ErrorCode::NotFound,
            format!("External mod not found: {external_mod_key}"),
        ));
    }
    matching
        .find(|entry| entry.source == ModSource::External)
        .ok_or_else(|| {
            ManagerError::new(
                ErrorCode::ExternalLink,
                format!("Mod is not external: {external_mod_key}"),
            )
        })
}

fn migrate_files(
    managed_root: &Path,
    game_mods_dir: &Path,
    external_mod_key: &str,
    name: String,
    files: &[String],
) -> Result<MigrateResult, ManagerError> {
    let temporary = managed_root.join("tmp");
    fs_scope::create_dir_all(&temporary)?;
    let staging = tempfile::Builder::new()
        .prefix("migrate-")
        .tempdir_in(temporary)
        .map_err(fs_scope::io_error)?;

    copy_external_contents(game_mods_dir, staging.path(), files)?;

    let mut transaction = operation::Transaction::new(managed_root, "external_migration")?;
    let result = (|| {
        let imported = create_managed_mod_transaction(
            managed_root,
            ImportRequest {
                name,
                slug: None,
                source_dir: staging.path().to_owned(),
            },
            &mut transaction,
        )?;
        replace_live_files_with_managed_links(
            game_mods_dir,
            managed_root,
            &imported.mod_id,
            files,
            &mut transaction,
        )?;
        Ok(imported)
    })();
    let imported = match result {
        Ok(imported) => imported,
        Err(error) => {
            transaction.rollback()?;
            return Err(error);
        }
    };
    transaction.commit()?;

    Ok(MigrateResult {
        managed_mod_id: imported.mod_id,
        issues: vec![IssueEvent {
            id: format!("migrated:{}", external_mod_key),
            severity: "info".to_string(),
            message: "External mod migrated to managed storage".to_string(),
            code: None,
        }],
    })
}

fn replace_live_files_with_managed_links(
    game_mods_dir: &Path,
    managed_root: &Path,
    mod_id: &str,
    files: &[String],
    transaction: &mut operation::Transaction,
) -> Result<(), ManagerError> {
    let instance = fs::canonicalize(game_mods_dir).map_err(fs_scope::io_error)?;
    let backup = instance
        .parent()
        .ok_or_else(|| ManagerError::new(ErrorCode::InvalidPath, "Mods root has no parent"))?
        .join(format!(".ts4-originals-{}", Uuid::new_v4()));
    // Backups on the game filesystem preserve the original symlink object through rename.
    fs_scope::create_dir_all(&backup)?;
    let result = (|| {
        for rel in files {
            fs_scope::ensure_no_symlink_parents(&instance, Path::new(rel))?;
            let live = instance.join(rel);
            let preserved = backup.join(rel);
            fs_scope::create_dir_all(preserved.parent().unwrap())?;
            transaction.move_path(&live, &preserved)?;
            let target = link_ownership::target(managed_root, mod_id, rel)?;
            transaction.create_link(&instance, Path::new(rel), &target)?;
        }
        link_ownership::write_transactional(
            managed_root,
            mod_id,
            &instance,
            files.to_vec(),
            transaction,
        )?;
        // An index records where originals remain, without copying or retiring them.
        fs_scope::create_dir_all(&managed_root.join("backups"))?;
        transaction.write_file(
            &managed_root.join("backups").join(format!("{mod_id}.json")),
            &serde_json::to_vec(
                &serde_json::json!({"version":1,"modId":mod_id,"originals":backup}),
            )
            .map_err(|e| ManagerError::new(ErrorCode::InternalError, e.to_string()))?,
        )?;
        Ok(())
    })();
    result
}

fn copy_external_contents(
    game_mods_dir: &Path,
    staging: &Path,
    files: &[String],
) -> Result<(), ManagerError> {
    for rel in files {
        fs_scope::ensure_no_symlink_parents(game_mods_dir, Path::new(rel))?;
        let in_game = game_mods_dir.join(rel);
        let target = resolve_source_file(&in_game)?;
        let out = staging.join(rel);

        if let Some(parent) = out.parent() {
            fs_scope::create_dir_all(parent)?;
        }

        let mut input = fs::File::open(&target).map_err(fs_scope::io_error)?;
        let mut output = fs_scope::create_file(staging, Path::new(rel))?;
        std::io::copy(&mut input, &mut output).map_err(fs_scope::io_error)?;
        output.sync_all().map_err(fs_scope::io_error)?;
    }

    Ok(())
}

fn resolve_source_file(path: &Path) -> Result<PathBuf, ManagerError> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        ManagerError::new(
            ErrorCode::IoError,
            format!("Metadata failed {}: {e}", path.display()),
        )
    })?;

    if meta.file_type().is_symlink() {
        let link = fs::read_link(path).map_err(|e| {
            ManagerError::new(
                ErrorCode::IoError,
                format!("Read link failed {}: {e}", path.display()),
            )
        })?;

        let resolved = if link.is_absolute() {
            link
        } else {
            path.parent().unwrap_or(path).join(link)
        };

        if !resolved.is_file() {
            return Err(ManagerError::new(
                ErrorCode::NotFound,
                format!("Link target not file: {}", resolved.display()),
            ));
        }

        return Ok(resolved);
    }

    if !meta.is_file() {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            format!("Not file for migration: {}", path.display()),
        ));
    }

    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::{migrate_external_mod, migrate_external_selection};
    use crate::managed_storage::read_managed_mod;

    #[test]
    fn migrates_only_reviewed_selection_in_shared_folder() {
        let tmp = TempDir::new().unwrap();
        let managed = tmp.path().join("managed");
        let game = tmp.path().join("Mods");
        let reviewed = [
            "Shared/Other.package",
            "Shared/Set/Summer_Dress.package",
            "Shared/Set/readme.txt",
        ]
        .map(String::from);
        fs::create_dir_all(game.join("Shared/Set")).unwrap();
        fs::create_dir_all(&managed).unwrap();
        for path in &reviewed {
            fs::write(game.join(path), path).unwrap();
        }

        let migrated =
            migrate_external_selection(&managed, &game, "Shared", &reviewed, &reviewed[1..])
                .unwrap();
        let meta = read_managed_mod(&managed, &migrated.managed_mod_id).unwrap();
        assert_eq!(meta.effective_display_name(), "Summer Dress");
        assert_eq!(meta.files, reviewed[1..]);
        for path in &reviewed[1..] {
            let target = managed
                .join("mods")
                .join(&meta.mod_id)
                .join("files")
                .join(path);
            assert_eq!(fs::read_link(game.join(path)).unwrap(), target);
            assert_eq!(fs::read_to_string(target).unwrap(), *path);
        }
        let sibling = game.join(&reviewed[0]);
        assert!(!sibling.is_symlink());
        assert_eq!(fs::read_to_string(sibling).unwrap(), reviewed[0]);
    }

    #[test]
    fn individual_creator_prefixed_packages_keep_their_item_names() {
        let tmp = TempDir::new().unwrap();
        let managed = tmp.path().join("managed");
        let game = tmp.path().join("Mods");
        let reviewed = ["[Creator] Dress.package", "[Creator] Shirt.package"].map(String::from);
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&managed).unwrap();
        for path in &reviewed {
            fs::write(game.join(path), b"package").unwrap();
        }
        for (index, expected) in ["Dress", "Shirt"].iter().enumerate() {
            let selected = &reviewed[index..=index];
            let preview = super::selected_mod_display_name(selected).unwrap();
            let migrated = migrate_external_selection(
                &managed,
                &game,
                "Creator",
                &reviewed[index..],
                selected,
            )
            .unwrap();
            let meta = read_managed_mod(&managed, &migrated.managed_mod_id).unwrap();
            assert_eq!(meta.effective_display_name(), *expected);
            assert_eq!(meta.effective_display_name(), preview);
        }
    }

    #[test]
    fn rejects_stale_reviews_and_invalid_selections_before_migration() {
        let tmp = TempDir::new().unwrap();
        let managed = tmp.path().join("managed");
        let game = tmp.path().join("Mods");
        let reviewed = ["Shared/Other.package", "Shared/readme.txt"].map(String::from);
        fs::create_dir_all(game.join("Shared")).unwrap();
        fs::create_dir_all(&managed).unwrap();
        for path in &reviewed {
            fs::write(game.join(path), path).unwrap();
        }
        fs::write(game.join("Elsewhere.package"), b"other group").unwrap();
        let invalid_selections = [
            vec![],
            vec![reviewed[1].clone()],
            vec![reviewed[0].clone(); 2],
            vec!["Elsewhere.package".to_string()],
            vec!["../outside.package".to_string()],
        ];
        for selection in invalid_selections {
            assert!(
                migrate_external_selection(&managed, &game, "Shared", &reviewed, &selection)
                    .is_err()
            );
        }
        fs::write(game.join("Shared/new.package"), b"new").unwrap();
        assert!(
            migrate_external_selection(&managed, &game, "Shared", &reviewed, &reviewed[..1])
                .is_err()
        );
        assert!(!managed.join("mods").exists());
        assert!(!game.join(&reviewed[0]).is_symlink());
    }

    #[test]
    fn migrates_external_symlink_mod_to_managed_storage() {
        let tmp = TempDir::new().expect("tmp");
        let managed = tmp.path().join("managed");
        let game_mods = tmp.path().join("Game/Mods");
        let external_root = tmp.path().join("outside");

        fs::create_dir_all(&managed).expect("managed");
        fs::create_dir_all(&game_mods).expect("mods");
        fs::create_dir_all(&external_root).expect("outside");

        fs::write(external_root.join("ExtMod_main.package"), b"PKG").expect("pkg");

        #[cfg(unix)]
        std::os::unix::fs::symlink(
            external_root.join("ExtMod_main.package"),
            game_mods.join("ExtMod_main.package"),
        )
        .expect("link");

        let migrated = migrate_external_mod(&managed, &game_mods, "ExtMod").expect("migrate");

        assert!(managed
            .join("mods")
            .join(&migrated.managed_mod_id)
            .join("files/ExtMod_main.package")
            .is_file());
    }

    #[test]
    fn migration_replaces_external_links_with_managed_links() {
        let tmp = TempDir::new().expect("tmp");
        let managed = tmp.path().join("managed");
        let game_mods = tmp.path().join("Game/Mods");
        let external_root = tmp.path().join("outside");

        fs::create_dir_all(&managed).expect("managed");
        fs::create_dir_all(&game_mods).expect("mods");
        fs::create_dir_all(&external_root).expect("outside");

        let src = external_root.join("SkinPack_main.package");
        let link = game_mods.join("SkinPack_main.package");
        fs::write(&src, b"PKG").expect("pkg");

        #[cfg(unix)]
        std::os::unix::fs::symlink(&src, &link).expect("link");

        let migrated = migrate_external_mod(&managed, &game_mods, "SkinPack").expect("migrate");

        let target = fs::read_link(&link).expect("still symlink");
        assert!(target.starts_with(
            managed
                .join("mods")
                .join(migrated.managed_mod_id)
                .join("files")
        ));
    }

    #[test]
    fn rejects_non_external_mod_keys() {
        let tmp = TempDir::new().expect("tmp");
        let managed = tmp.path().join("managed");
        let game_mods = tmp.path().join("Game/Mods");

        let managed_file = managed.join("mods/id/files/Local_main.package");
        fs::create_dir_all(managed_file.parent().expect("parent")).expect("managed");
        fs::create_dir_all(&game_mods).expect("mods");
        fs::write(&managed_file, b"PKG").expect("pkg");

        fs::write(managed.join("mods/id/meta.json"), serde_json::json!({
            "version": 1, "createdBy": "sims4-mod-manager", "modId": "id",
            "name": "Local", "displayName": "Local", "files": ["y.package"],
            "source": "local"
        }).to_string()).unwrap();

        #[cfg(unix)]
        std::os::unix::fs::symlink(&managed_file, game_mods.join("Local_main.package"))
            .expect("link");

        let err = migrate_external_mod(&managed, &game_mods, "Local").expect_err("must fail");
        assert_eq!(err.code.as_str(), "EXTERNAL_LINK");
    }
}
