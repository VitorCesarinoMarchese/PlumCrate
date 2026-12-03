use crate::{
    error::{ErrorCode, ManagerError},
    fs_scope,
    managed_storage::{read_managed_mod, ModMetadata},
    operation::Transaction,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", content = "path", rename_all = "camelCase")]
pub enum Placement {
    #[default]
    Original,
    Root,
    Folder(String),
}

impl Placement {
    fn is_original(&self) -> bool {
        *self == Self::Original
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkRecord {
    pub version: u32,
    #[serde(alias = "mod_id")]
    pub mod_id: String,
    #[serde(default)]
    pub instance_root: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Placement::is_original")]
    pub placement: Placement,
    pub links: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct InstallPath<'a> {
    pub source: &'a str,
    pub destination: String,
    pub recorded: bool,
}

pub(crate) fn project<'a>(
    files: &'a [String],
    placement: &Placement,
) -> Result<Vec<InstallPath<'a>>, ManagerError> {
    let folder = match placement {
        Placement::Original | Placement::Root => Path::new(""),
        Placement::Folder(folder) => {
            let folder = Path::new(folder);
            fs_scope::relative(folder)?;
            folder
        }
    };
    for file in files {
        fs_scope::relative(Path::new(file))?;
    }
    let mut shared = Path::new("");
    if !placement.is_original() {
        if let Some(first) = files.first() {
            shared = Path::new(first).parent().unwrap();
            for file in &files[1..] {
                while !Path::new(file).parent().unwrap().starts_with(shared) {
                    shared = shared.parent().unwrap();
                }
            }
        }
    }
    let mut destinations = HashSet::new();
    let files = files
        .iter()
        .map(|source| {
            let tail = Path::new(source).strip_prefix(shared).unwrap();
            let path: PathBuf = folder.join(tail).components().collect();
            fs_scope::relative(&path)?;
            let destination = path.to_string_lossy().into_owned();
            if !destinations.insert(destination.clone()) {
                return Err(ManagerError::new(
                    ErrorCode::PathCollision,
                    format!("Multiple bundle files map to {destination}"),
                ));
            }
            Ok(InstallPath {
                source,
                destination,
                recorded: false,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    for file in &files {
        if let Some(parent) = Path::new(&file.destination)
            .ancestors()
            .skip(1)
            .find(|parent| destinations.contains(parent.to_str().unwrap()))
        {
            return Err(ManagerError::new(
                ErrorCode::PathCollision,
                format!("Bundle file {} also maps to a directory", parent.display()),
            ));
        }
    }
    Ok(files)
}

pub fn record_path(root: &Path, id: &str, game: &Path) -> Result<PathBuf, ManagerError> {
    record_path_for_instance(
        root,
        id,
        &fs::canonicalize(game).map_err(fs_scope::io_error)?,
    )
}

pub(crate) fn record_path_for_instance(
    root: &Path,
    id: &str,
    canonical: &Path,
) -> Result<PathBuf, ManagerError> {
    fs_scope::component(id)?;
    let key = format!(
        "{:x}",
        Sha256::digest(canonical.as_os_str().as_encoded_bytes())
    );
    let rel = PathBuf::from("mods")
        .join(id)
        .join("links")
        .join(format!("{key}.json"));
    fs_scope::ensure_no_symlink_parents(root, &rel)?;
    Ok(root.join(rel))
}

pub(crate) fn read_file(path: &Path) -> Result<LinkRecord, ManagerError> {
    let kind = fs::symlink_metadata(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            ManagerError::new(ErrorCode::NotFound, "No ownership record")
        }
        _ => fs_scope::io_error(e),
    })?;
    if !kind.is_file() {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            "Ownership record must be a regular file",
        ));
    }
    serde_json::from_slice(&fs::read(path).map_err(fs_scope::io_error)?)
        .map_err(|e| ManagerError::new(ErrorCode::InvalidPath, e.to_string()))
}

pub(crate) struct Installation<'a> {
    pub record: Option<LinkRecord>,
    pub files: Vec<InstallPath<'a>>,
}

pub(crate) fn installation<'a>(
    root: &Path,
    game: &Path,
    meta: &'a ModMetadata,
) -> Result<Installation<'a>, ManagerError> {
    let canonical = fs::canonicalize(game).map_err(fs_scope::io_error)?;
    installation_for_instance(root, &canonical, meta)
}

pub(crate) fn installation_for_instance<'a>(
    root: &Path,
    canonical: &Path,
    meta: &'a ModMetadata,
) -> Result<Installation<'a>, ManagerError> {
    let path = record_path_for_instance(root, &meta.mod_id, canonical)?;
    let record = match read_file(&path) {
        Err(error) if error.code == ErrorCode::NotFound => {
            let legacy = root.join("mods").join(&meta.mod_id).join("links.json");
            match read_file(&legacy) {
                Ok(record) => Some(record),
                Err(error) if error.code == ErrorCode::NotFound => None,
                Err(error) => return Err(error),
            }
        }
        other => Some(other?),
    };

    let mut files = if let Some(record) = &record {
        let instance = record.instance_root.as_deref();
        let original = record.placement.is_original();
        let valid = match record.version {
            1 => instance.is_none() && original,
            2 => instance == Some(canonical) && original,
            3 => instance == Some(canonical) && !original,
            _ => false,
        };
        if record.mod_id != meta.mod_id || !valid {
            return Err(ManagerError::new(
                ErrorCode::InvalidPath,
                "Ownership record does not match this mod and game",
            ));
        }
        project(&meta.files, &record.placement)?
    } else {
        project(&meta.files, &Placement::Original)?
    };

    if let Some(record) = &record {
        let mut links: HashSet<&str> = record.links.iter().map(String::as_str).collect();
        for file in &mut files {
            file.recorded = links.remove(file.destination.as_str());
        }
        if !links.is_empty() {
            return Err(ManagerError::new(
                ErrorCode::InvalidPath,
                "Ownership path is absent from the game installation paths",
            ));
        }
    }
    Ok(Installation { record, files })
}

pub fn read(root: &Path, id: &str, game: &Path) -> Result<LinkRecord, ManagerError> {
    let metadata = read_managed_mod(root, id)?;
    installation(root, game, &metadata)?
        .record
        .ok_or_else(|| ManagerError::new(ErrorCode::NotFound, "No ownership record"))
}

fn record_contents(
    id: &str,
    game: &Path,
    placement: Placement,
    links: Vec<String>,
) -> Result<Vec<u8>, ManagerError> {
    let record = LinkRecord {
        version: if placement.is_original() { 2 } else { 3 },
        mod_id: id.into(),
        instance_root: Some(fs::canonicalize(game).map_err(fs_scope::io_error)?),
        placement,
        links,
    };
    serde_json::to_vec_pretty(&record)
        .map_err(|e| ManagerError::new(ErrorCode::InternalError, e.to_string()))
}

pub fn write(root: &Path, id: &str, game: &Path, links: Vec<String>) -> Result<(), ManagerError> {
    let path = record_path(root, id, game)?;
    fs_scope::create_dir_all(path.parent().unwrap())?;
    fs_scope::atomic_write(
        &path,
        &record_contents(id, game, Placement::Original, links)?,
    )
}

pub fn write_transactional(
    root: &Path,
    id: &str,
    game: &Path,
    links: Vec<String>,
    transaction: &mut Transaction,
) -> Result<(), ManagerError> {
    write_placement(root, id, game, Placement::Original, links, transaction)
}

pub(crate) fn write_placement(
    root: &Path,
    id: &str,
    game: &Path,
    placement: Placement,
    links: Vec<String>,
    transaction: &mut Transaction,
) -> Result<(), ManagerError> {
    let path = record_path(root, id, game)?;
    fs_scope::create_dir_all(path.parent().unwrap())?;
    transaction.write_file(&path, &record_contents(id, game, placement, links)?)
}

pub fn target(root: &Path, id: &str, rel: &str) -> Result<PathBuf, ManagerError> {
    fs_scope::component(id)?;
    let bundle = PathBuf::from("mods").join(id);
    let relative = bundle.join("files").join(rel);
    fs_scope::relative(Path::new(rel))?;
    fs_scope::ensure_no_symlink_parents(root, &relative)?;
    let bundle = fs::canonicalize(root.join(bundle)).map_err(fs_scope::io_error)?;
    Ok(bundle.join("files").join(rel))
}

pub(crate) fn owned_target(
    root: &Path,
    id: &str,
    game: &Path,
    file: &InstallPath<'_>,
) -> Result<Option<PathBuf>, ManagerError> {
    if !file.recorded {
        return Ok(None);
    }
    let expected = target(root, id, file.source)?;
    matching_target(game, &file.destination, &expected)
}

pub(crate) fn matching_target(
    game: &Path,
    relative: &str,
    expected: &Path,
) -> Result<Option<PathBuf>, ManagerError> {
    fs_scope::ensure_no_symlink_parents(game, Path::new(relative))?;
    let destination = game.join(relative);
    match fs::read_link(&destination) {
        Ok(actual) => {
            let resolved = destination.parent().unwrap().join(&actual);
            Ok((fs_scope::normalize(&resolved) == fs_scope::normalize(expected)).then_some(actual))
        }
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidInput
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(fs_scope::io_error(e)),
    }
}
