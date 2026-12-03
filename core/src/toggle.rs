use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{ErrorCode, ManagerError};
use crate::managed_storage::read_managed_mod;
use crate::{fs_scope, link_ownership};
use link_ownership::{Installation, Placement};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IssueEvent {
    pub id: String,
    pub severity: String,
    pub message: String,
    pub code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DryRunOp {
    pub action: String,
    pub path: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DryRunResult {
    pub can_apply: bool,
    pub operations: Vec<DryRunOp>,
    pub issues: Vec<IssueEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApplyResult {
    pub applied: bool,
    pub issues: Vec<IssueEvent>,
}

pub fn dry_run_toggle(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_id: &str,
    target_enabled: bool,
) -> Result<DryRunResult, ManagerError> {
    let metadata = read_managed_mod(managed_root, mod_id)?;
    let installation = link_ownership::installation(managed_root, game_mods_dir, &metadata)?;
    plan_toggle(
        managed_root,
        game_mods_dir,
        mod_id,
        &installation,
        target_enabled,
        &mut None,
    )
}

fn plan_toggle(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_id: &str,
    installation: &Installation<'_>,
    target_enabled: bool,
    hashes: &mut Option<HashMap<String, PathBuf>>,
) -> Result<DryRunResult, ManagerError> {
    let mut operations = vec![];
    let mut issues = vec![];
    let mut can_apply = true;

    if !game_mods_dir.is_dir() {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            format!("Game Mods dir invalid: {}", game_mods_dir.display()),
        ));
    }

    if target_enabled {
        let existing_hashes = hashes.get_or_insert_with(|| collect_hashes(game_mods_dir));

        for file in &installation.files {
            let rel_dst = file.destination.clone();
            let dst = game_mods_dir.join(&rel_dst);
            let src = link_ownership::target(managed_root, mod_id, file.source)?;
            fs_scope::ensure_no_symlink_parents(game_mods_dir, Path::new(&rel_dst))?;
            let source_meta = fs::symlink_metadata(&src).map_err(|_| {
                ManagerError::new(
                    ErrorCode::NotFound,
                    format!("Managed source missing: {}", src.display()),
                )
            })?;
            if !source_meta.is_file() || source_meta.file_type().is_symlink() {
                return Err(ManagerError::new(
                    ErrorCode::InvalidPath,
                    "Managed source must be a regular file",
                ));
            }
            if fs_scope::exists(&dst) {
                if link_ownership::owned_target(managed_root, mod_id, game_mods_dir, file)?
                    .is_some()
                {
                    operations.push(DryRunOp {
                        action: "keep_symlink".into(),
                        path: rel_dst,
                        reason: None,
                    });
                    continue;
                }
                can_apply = false;
                operations.push(DryRunOp {
                    action: "skip".to_string(),
                    path: rel_dst.clone(),
                    reason: Some("path collision".to_string()),
                });
                issues.push(IssueEvent {
                    id: format!("collision:{}", rel_dst),
                    severity: "error".to_string(),
                    message: format!("Path collision: {}", rel_dst),
                    code: Some("PATH_COLLISION".to_string()),
                });
                continue;
            }

            if let Ok(hash) = file_hash(&src) {
                if let Some(existing_path) = existing_hashes.get(&hash) {
                    issues.push(IssueEvent {
                        id: format!("dup:{}", rel_dst),
                        severity: "warning".to_string(),
                        message: format!(
                            "Duplicate content detected: {} == {}",
                            rel_dst,
                            existing_path.display()
                        ),
                        code: None,
                    });
                }
            }

            operations.push(DryRunOp {
                action: "create_symlink".to_string(),
                path: rel_dst,
                reason: None,
            });
        }
    } else {
        if installation.record.is_none() {
            return Err(ManagerError::new(
                ErrorCode::NotFound,
                "No ownership record",
            ));
        }
        for file in installation.files.iter().filter(|file| file.recorded) {
            let rel_dst = file.destination.clone();
            let dst = game_mods_dir.join(&rel_dst);

            fs_scope::ensure_no_symlink_parents(game_mods_dir, Path::new(&rel_dst))?;
            if !fs_scope::exists(&dst) {
                continue;
            }

            if link_ownership::owned_target(managed_root, mod_id, game_mods_dir, file)?.is_none() {
                operations.push(DryRunOp {
                    action: "skip".to_string(),
                    path: rel_dst.clone(),
                    reason: Some("not manager symlink".to_string()),
                });
                issues.push(IssueEvent {
                    id: format!("ext:{}", rel_dst),
                    severity: "warning".to_string(),
                    message: format!("Not manager-owned symlink: {}", rel_dst),
                    code: Some("EXTERNAL_LINK".to_string()),
                });
                continue;
            }

            operations.push(DryRunOp {
                action: "remove_symlink".to_string(),
                path: rel_dst,
                reason: None,
            });
        }
    }

    Ok(DryRunResult {
        can_apply,
        operations,
        issues,
    })
}

pub fn apply_toggle(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_id: &str,
    target_enabled: bool,
) -> Result<ApplyResult, ManagerError> {
    apply_with_hashes(managed_root, game_mods_dir, mod_id, target_enabled, &mut None)
}

pub fn apply_toggle_batch(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_ids: &[String],
    target_enabled: bool,
) -> Vec<Result<ApplyResult, ManagerError>> {
    // Toggles change symlinks only. The index covers regular files and is advisory.
    let mut hashes = None;
    mod_ids.iter().map(|id| {
        apply_with_hashes(managed_root, game_mods_dir, id, target_enabled, &mut hashes)
    }).collect()
}

fn apply_with_hashes(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_id: &str,
    target_enabled: bool,
    hashes: &mut Option<HashMap<String, PathBuf>>,
) -> Result<ApplyResult, ManagerError> {
    let _guard = crate::operation::acquire(managed_root)?;
    let metadata = read_managed_mod(managed_root, mod_id)?;
    let installation = link_ownership::installation(managed_root, game_mods_dir, &metadata)?;
    let dry = plan_toggle(
        managed_root,
        game_mods_dir,
        mod_id,
        &installation,
        target_enabled,
        hashes,
    )?;

    if !dry.can_apply {
        return Ok(ApplyResult {
            applied: false,
            issues: dry.issues,
        });
    }

    let mut transaction = crate::operation::Transaction::new(
        managed_root,
        if target_enabled { "enable" } else { "disable" },
    )?;
    if let Err(error) = apply_installation(
        managed_root,
        game_mods_dir,
        mod_id,
        installation,
        target_enabled,
        &dry,
        &mut transaction,
    ) {
        transaction.rollback()?;
        return Err(error);
    }

    transaction.commit()?;
    Ok(ApplyResult {
        applied: true,
        issues: dry.issues,
    })
}

pub(crate) fn apply_toggle_transaction(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_id: &str,
    target_enabled: bool,
    dry: &DryRunResult,
    transaction: &mut crate::operation::Transaction,
) -> Result<(), ManagerError> {
    let metadata = read_managed_mod(managed_root, mod_id)?;
    let installation = link_ownership::installation(managed_root, game_mods_dir, &metadata)?;
    apply_installation(
        managed_root,
        game_mods_dir,
        mod_id,
        installation,
        target_enabled,
        dry,
        transaction,
    )
}

fn apply_installation(
    managed_root: &Path,
    game_mods_dir: &Path,
    mod_id: &str,
    installation: Installation<'_>,
    target_enabled: bool,
    dry: &DryRunResult,
    transaction: &mut crate::operation::Transaction,
) -> Result<(), ManagerError> {
    let operations: HashMap<_, _> = dry
        .operations
        .iter()
        .map(|op| (op.path.as_str(), op.action.as_str()))
        .collect();
    let mut links = Vec::new();
    for file in installation.files {
        let rel = Path::new(&file.destination);
        match operations.get(file.destination.as_str()).copied() {
            Some("create_symlink") => {
                let source = link_ownership::target(managed_root, mod_id, file.source)?;
                transaction.create_link(game_mods_dir, rel, &source)?;
                links.push(file.destination);
            }
            Some("keep_symlink" | "remove_symlink") => {
                let raw_target =
                    link_ownership::owned_target(managed_root, mod_id, game_mods_dir, &file)?
                        .ok_or_else(|| {
                            ManagerError::new(
                                ErrorCode::ExternalLink,
                                format!("Link target changed: {}", rel.display()),
                            )
                        })?;
                if target_enabled {
                    links.push(file.destination);
                } else {
                    transaction.remove_link(game_mods_dir, rel, &raw_target)?;
                }
            }
            _ if !target_enabled && file.recorded && fs_scope::exists(&game_mods_dir.join(rel)) => {
                links.push(file.destination);
            }
            _ => {}
        }
    }

    let (is_instance, placement) = installation
        .record
        .map_or((false, Placement::Original), |record| {
            (record.instance_root.is_some(), record.placement)
        });
    if target_enabled || is_instance {
        link_ownership::write_placement(
            managed_root,
            mod_id,
            game_mods_dir,
            placement,
            links,
            transaction,
        )?;
    }
    Ok(())
}

fn file_hash(path: &Path) -> Result<String, ManagerError> {
    let mut file = fs::File::open(path).map_err(|e| {
        ManagerError::new(
            ErrorCode::IoError,
            format!("Open for hash failed {}: {e}", path.display()),
        )
    })?;

    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let read = file.read(&mut buf).map_err(|e| {
            ManagerError::new(
                ErrorCode::IoError,
                format!("Read for hash failed {}: {e}", path.display()),
            )
        })?;

        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

fn collect_hashes(root: &Path) -> HashMap<String, PathBuf> {
    let mut out = HashMap::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else {
                continue;
            };

            if meta.is_dir() {
                stack.push(p);
                continue;
            }
            if !meta.is_file() {
                continue;
            }

            if let Ok(hash) = file_hash(&p) {
                out.entry(hash).or_insert(p);
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use crate::managed_storage::{create_managed_mod, ImportRequest};

    use super::{apply_toggle, dry_run_toggle};

    fn setup_managed_mod(tmp: &TempDir) -> String {
        let import = tmp.path().join("import/modA");
        fs::create_dir_all(import.join("sub")).expect("import dir");
        fs::write(import.join("a.package"), b"AAA").expect("a");
        fs::write(import.join("sub/readme.txt"), b"TXT").expect("txt");

        let meta = create_managed_mod(
            tmp.path(),
            ImportRequest {
                name: "ModA".to_string(),
                slug: Some("moda".to_string()),
                source_dir: import,
            },
        )
        .expect("managed");

        meta.mod_id
    }

    #[test]
    fn dry_run_enable_lists_symlinks_to_create() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        fs::create_dir_all(&mods_dir).expect("mods");
        let mod_id = setup_managed_mod(&tmp);

        let dry = dry_run_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("dry");
        assert!(dry.can_apply);
        assert!(dry.operations.iter().any(|o| o.action == "create_symlink"));
    }

    #[test]
    fn dry_run_disable_lists_symlinks_to_remove() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        fs::create_dir_all(&mods_dir).expect("mods");
        let mod_id = setup_managed_mod(&tmp);

        let _ = apply_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("enable");
        let dry = dry_run_toggle(tmp.path(), &mods_dir, &mod_id, false).expect("dry");

        assert!(dry.operations.iter().any(|o| o.action == "remove_symlink"));
    }

    #[test]
    fn apply_enable_creates_links_to_managed_only() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        fs::create_dir_all(&mods_dir).expect("mods");
        let mod_id = setup_managed_mod(&tmp);

        let _ = apply_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("apply");

        let linked = mods_dir.join("a.package");
        let target = fs::read_link(linked).expect("readlink");
        assert!(target.starts_with(tmp.path().join("mods").join(&mod_id).join("files")));
    }

    #[test]
    fn apply_disable_removes_only_manager_owned_links() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&mods_dir).expect("mods");
        fs::create_dir_all(&outside).expect("outside");
        fs::write(outside.join("x.package"), b"X").expect("x");

        let mod_id = setup_managed_mod(&tmp);
        let _ = apply_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("enable");

        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.join("x.package"), mods_dir.join("external.package"))
            .expect("external link");

        let _ = apply_toggle(tmp.path(), &mods_dir, &mod_id, false).expect("disable");

        assert!(!mods_dir.join("a.package").exists());
        assert!(mods_dir.join("external.package").exists());
    }

    #[test]
    fn path_collision_blocks_apply_and_emits_issue() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        fs::create_dir_all(&mods_dir).expect("mods");
        fs::write(mods_dir.join("a.package"), b"conflict").expect("conflict");
        let mod_id = setup_managed_mod(&tmp);

        let dry = dry_run_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("dry");
        assert!(!dry.can_apply);
        assert!(dry
            .issues
            .iter()
            .any(|i| i.code.as_deref() == Some("PATH_COLLISION")));
    }

    #[test]
    fn hash_duplicate_warns_but_does_not_block() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        fs::create_dir_all(&mods_dir).expect("mods");
        fs::write(mods_dir.join("other.package"), b"AAA").expect("dup by hash");
        let mod_id = setup_managed_mod(&tmp);

        let dry = dry_run_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("dry");
        assert!(dry.can_apply);
        assert!(dry.issues.iter().any(|i| i.severity == "warning"));
    }

    #[test]
    fn disable_skips_non_symlink_entries_with_warning() {
        let tmp = TempDir::new().expect("tmp");
        let mods_dir = tmp.path().join("Game/Mods");
        fs::create_dir_all(&mods_dir).expect("mods");
        let mod_id = setup_managed_mod(&tmp);

        let _ = apply_toggle(tmp.path(), &mods_dir, &mod_id, true).expect("enable");
        fs::remove_file(mods_dir.join("a.package")).expect("remove link");
        fs::write(mods_dir.join("a.package"), b"regular file").expect("regular");

        let dry = dry_run_toggle(tmp.path(), &mods_dir, &mod_id, false).expect("dry");
        assert!(dry
            .issues
            .iter()
            .any(|i| i.code.as_deref() == Some("EXTERNAL_LINK")));
    }
}
