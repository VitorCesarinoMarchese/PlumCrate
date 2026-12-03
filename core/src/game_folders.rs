use crate::{
    error::{ErrorCode, ManagerError},
    fs_scope::{self, Directory},
    link_ownership::{self, LinkRecord, Placement},
    managed_storage::{read_managed_mod, ModMetadata},
    operation::{self, Transaction},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn create_folder(game: &Path, parent: &Path, name: &str) -> Result<PathBuf, ManagerError> {
    fs_scope::component(name)?;
    let parent = validate_folder(game, parent)?;
    let relative = parent.join(name);
    fs_scope::create_directory(&game.join(&relative))?;
    Ok(relative)
}

fn validate_folder(game: &Path, relative: &Path) -> Result<PathBuf, ManagerError> {
    if !relative.as_os_str().is_empty() {
        fs_scope::relative(relative)?;
    }
    let relative: PathBuf = relative.components().collect();
    let folder = game.join(&relative);
    Directory::open(&folder).map_err(|error| {
        ManagerError::new(
            ErrorCode::InvalidPath,
            format!(
                "Cannot open game folder {}: {}",
                folder.display(),
                error.message
            ),
        )
    })?;
    Ok(relative)
}

#[derive(Debug, PartialEq, Eq)]
struct MoveFile {
    current: String,
    projected: String,
    target: PathBuf,
    owned_link: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MoveReview {
    managed: PathBuf,
    game: PathBuf,
    folder: PathBuf,
    metadata: ModMetadata,
    record: Option<LinkRecord>,
    files: Vec<MoveFile>,
    enabled: bool,
}

impl MoveReview {
    pub fn game_mods_dir(&self) -> &Path {
        &self.game
    }

    pub fn destination(&self) -> &Path {
        &self.folder
    }

    pub fn mod_name(&self) -> &str {
        self.metadata.effective_display_name()
    }

    pub fn mod_id(&self) -> &str {
        &self.metadata.mod_id
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn projected_paths(&self) -> impl ExactSizeIterator<Item = &str> {
        self.files.iter().map(|file| file.projected.as_str())
    }
}

pub fn review_move(
    managed: &Path,
    game: &Path,
    id: &str,
    destination: &Path,
) -> Result<MoveReview, ManagerError> {
    let folder = validate_folder(game, destination)?;
    let placement = placement_for(&folder)?;
    let game = game.canonicalize().map_err(fs_scope::io_error)?;
    let metadata = read_managed_mod(managed, id)?;
    let managed = managed.canonicalize().map_err(fs_scope::io_error)?;
    let link_ownership::Installation {
        record,
        files: current,
    } = link_ownership::installation_for_instance(&managed, &game, &metadata)?;
    let next = link_ownership::project(&metadata.files, &placement)?;

    if next.is_empty() {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            "The mod has no files to move",
        ));
    }

    let mut files = Vec::with_capacity(next.len());
    for (old, new) in current.into_iter().zip(next) {
        let target = link_ownership::target(&managed, id, old.source)?;
        if !fs::symlink_metadata(&target).is_ok_and(|metadata| metadata.is_file()) {
            return Err(ManagerError::new(
                ErrorCode::InvalidPath,
                format!(
                    "Managed source must be a regular file: {}",
                    target.display()
                ),
            ));
        }
        let matching_link = link_ownership::matching_target(&game, &old.destination, &target)?;
        if matching_link.is_some() && !old.recorded {
            return Err(ManagerError::new(
                ErrorCode::ExternalLink,
                format!(
                    "Link has no ownership record: {}. Repair the installation before moving.",
                    old.destination
                ),
            ));
        }
        files.push(MoveFile {
            current: old.destination,
            projected: new.destination,
            target,
            owned_link: matching_link,
        });
    }

    let installed = files
        .iter()
        .filter(|file| file.owned_link.is_some())
        .count();
    if installed != 0 && installed != files.len() {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            "This mod is partially installed. Disable or repair it before moving.",
        ));
    }

    for file in &files {
        let relative = Path::new(&file.projected);
        if relative
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ts4script"))
            && relative.components().count() > 2
        {
            return Err(ManagerError::new(
                ErrorCode::InvalidPath,
                format!(
                    "Script is more than one folder below Mods: {}",
                    file.projected
                ),
            ));
        }
        fs_scope::ensure_no_symlink_parents(&game, relative)?;
        match fs::symlink_metadata(game.join(relative)) {
            Ok(_) if file.current == file.projected && file.owned_link.is_some() => (),
            Ok(_) => {
                return Err(ManagerError::new(
                    ErrorCode::PathCollision,
                    format!("Destination is occupied: {}", file.projected),
                ))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(fs_scope::io_error(error)),
        }
    }

    Ok(MoveReview {
        managed,
        game,
        folder,
        metadata,
        record,
        files,
        enabled: installed != 0,
    })
}

pub fn apply_move(review: &MoveReview) -> Result<(), ManagerError> {
    let _guard = operation::acquire(&review.managed)?;
    let current = review_move(
        &review.managed,
        &review.game,
        &review.metadata.mod_id,
        &review.folder,
    )?;
    if current != *review {
        return Err(ManagerError::new(
            ErrorCode::InvalidPath,
            "The mod or its installation changed. Review the move again.",
        ));
    }

    let placement = placement_for(&review.folder)?;
    let mut transaction = Transaction::new(&review.managed, "move_mod")?;
    let result = (|| {
        let mut links = Vec::new();
        for file in &review.files {
            if let Some(original) = &file.owned_link {
                if file.current != file.projected {
                    transaction.create_link(
                        &review.game,
                        Path::new(&file.projected),
                        &file.target,
                    )?;
                    transaction.remove_link(&review.game, Path::new(&file.current), original)?;
                }
                links.push(file.projected.clone());
            }
        }
        link_ownership::write_placement(
            &review.managed,
            &review.metadata.mod_id,
            &review.game,
            placement,
            links,
            &mut transaction,
        )
    })();
    if let Err(error) = result {
        transaction.rollback()?;
        return Err(error);
    }
    transaction.commit()
}

fn placement_for(folder: &Path) -> Result<Placement, ManagerError> {
    if folder.as_os_str().is_empty() {
        return Ok(Placement::Root);
    }
    folder
        .to_str()
        .map(|path| Placement::Folder(path.into()))
        .ok_or_else(|| {
            ManagerError::new(
                ErrorCode::InvalidPath,
                "Destination folder name must be valid UTF-8",
            )
        })
}
