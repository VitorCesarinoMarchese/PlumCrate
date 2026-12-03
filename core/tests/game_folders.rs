#![cfg(unix)]

use plumcrate_core::{
    error::ErrorCode,
    game_folders::{apply_move, create_folder, review_move},
    link_ownership,
    managed_storage::{create_managed_mod, read_managed_mod, ImportRequest},
    mod_scan::scan_mods,
    toggle::apply_toggle,
};
use std::{
    fs,
    os::unix::fs::{symlink, MetadataExt},
    path::{Path, PathBuf},
};
use tempfile::TempDir;

struct Fixture {
    temp: TempDir,
    game: PathBuf,
    managed: PathBuf,
    id: String,
}

impl Fixture {
    fn new(files: &[&str]) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("Mods");
        let managed = temp.path().join("managed");
        let source = temp.path().join("source");
        fs::create_dir(&game).unwrap();
        for file in files {
            let path = source.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, file.as_bytes()).unwrap();
        }
        let id = create_managed_mod(
            &managed,
            ImportRequest {
                name: "Bundle".into(),
                slug: None,
                source_dir: source,
            },
        )
        .unwrap()
        .mod_id;
        Self {
            temp,
            game,
            managed,
            id,
        }
    }

    fn enable(&self) {
        assert!(
            apply_toggle(&self.managed, &self.game, &self.id, true)
                .unwrap()
                .applied
        );
    }
}

#[test]
fn creates_empty_folders_and_moves_a_stored_bundle() {
    let fixture = Fixture::new(&["Clothes/Tops/Cardigan.package", "Clothes/Tops/preview.png"]);
    let clothes = create_folder(&fixture.game, Path::new(""), "Clothes").unwrap();
    let knitwear = create_folder(&fixture.game, &clothes, "Knitwear").unwrap();
    assert_eq!(knitwear, Path::new("Clothes/Knitwear"));
    assert_eq!(
        fs::read_dir(fixture.game.join(&knitwear)).unwrap().count(),
        0
    );
    assert_eq!(
        create_folder(&fixture.game, &clothes, "Knitwear")
            .unwrap_err()
            .code,
        ErrorCode::PathCollision
    );
    let review = review_move(&fixture.managed, &fixture.game, &fixture.id, &knitwear).unwrap();
    assert!(!review.enabled());
    let projected: Vec<_> = review.projected_paths().collect();
    assert_eq!(
        projected,
        [
            "Clothes/Knitwear/Cardigan.package",
            "Clothes/Knitwear/preview.png"
        ]
    );
    apply_move(&review).unwrap();
    assert_eq!(
        fs::read_dir(fixture.game.join(&knitwear)).unwrap().count(),
        0
    );
    let stored = scan_mods(&fixture.game, &fixture.managed)
        .unwrap()
        .remove(0);
    assert!(!stored.enabled);
    assert_eq!(stored.game_paths.unwrap(), projected);

    fixture.enable();
    assert_eq!(
        fs::read(fixture.game.join(projected[0])).unwrap(),
        b"Clothes/Tops/Cardigan.package"
    );
    assert!(fixture.game.join(projected[1]).is_file());
}

#[test]
fn moves_enabled_links_to_the_root_and_keeps_an_unchanged_owned_link() {
    let fixture = Fixture::new(&["Group/Tops/Shirt.package", "Group/Art/preview.png"]);
    fixture.enable();
    let bundle = fixture.managed.join("mods").join(&fixture.id);
    let before = read_managed_mod(&fixture.managed, &fixture.id).unwrap();
    let review = review_move(&fixture.managed, &fixture.game, &fixture.id, Path::new("")).unwrap();
    assert!(review.enabled());
    apply_move(&review).unwrap();
    assert_eq!(
        fs::read_link(fixture.game.join("Tops/Shirt.package")).unwrap(),
        bundle.join("files/Group/Tops/Shirt.package")
    );
    assert!(!fixture.game.join("Group/Tops/Shirt.package").exists());
    assert!(fixture.game.join("Art/preview.png").is_file());
    assert_eq!(
        read_managed_mod(&fixture.managed, &fixture.id).unwrap(),
        before
    );

    let link = fixture.game.join("Tops/Shirt.package");
    let inode = fs::symlink_metadata(&link).unwrap().ino();
    let review = review_move(&fixture.managed, &fixture.game, &fixture.id, Path::new("")).unwrap();
    apply_move(&review).unwrap();
    assert_eq!(fs::symlink_metadata(&link).unwrap().ino(), inode);
    assert!(scan_mods(&fixture.game, &fixture.managed).unwrap()[0].enabled);
}

#[test]
fn rejects_unsafe_folders_collisions_depth_and_stale_reviews() {
    let fixture = Fixture::new(&["Script.ts4script", "preview.png"]);
    fixture.enable();
    let record = link_ownership::record_path(&fixture.managed, &fixture.id, &fixture.game).unwrap();
    let before = fs::read(&record).unwrap();
    let game = &fixture.game;
    let outside = fixture.temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    symlink(&outside, game.join("Redirect")).unwrap();
    fs::create_dir_all(game.join("Valid/Deep")).unwrap();
    assert!(create_folder(game, Path::new("Redirect"), "Leaf").is_err());
    assert!(create_folder(game, Path::new("Valid"), "../Leaf").is_err());
    assert!(create_folder(game, Path::new("Missing"), "Leaf").is_err());
    let review = |folder: &str| review_move(&fixture.managed, game, &fixture.id, Path::new(folder));
    assert!(review("Redirect").is_err());
    let deep = review("Valid/Deep").unwrap_err();
    assert_eq!(deep.code, ErrorCode::InvalidPath);
    assert!(deep.message.contains("Valid/Deep/Script.ts4script"));
    let approved = review("Valid").unwrap();
    let occupied = game.join("Valid/preview.png");
    symlink(outside.join("missing.png"), &occupied).unwrap();
    assert_eq!(
        apply_move(&approved).unwrap_err().code,
        ErrorCode::PathCollision
    );
    assert_eq!(
        fs::read_link(&occupied).unwrap(),
        outside.join("missing.png")
    );
    fs::remove_file(occupied).unwrap();
    let preview = game.join("preview.png");
    let target = fs::read_link(&preview).unwrap();
    fs::remove_file(&preview).unwrap();
    assert!(review("Valid")
        .unwrap_err()
        .message
        .contains("partially installed"));
    assert!(apply_move(&approved).is_err());
    symlink(target, preview).unwrap();
    assert_eq!(fs::read(&record).unwrap(), before);
    assert!(game.join("Script.ts4script").is_file());
    assert!(!game.join("Valid/Script.ts4script").exists());
    assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
}

#[test]
fn rejects_duplicate_manifest_paths_and_reviews_invalidated_by_a_toggle() {
    let fixture = Fixture::new(&["Coat.package"]);
    let folder = create_folder(&fixture.game, Path::new(""), "Winter").unwrap();
    let stored = review_move(&fixture.managed, &fixture.game, &fixture.id, &folder).unwrap();
    fixture.enable();
    assert!(apply_move(&stored).unwrap_err().message.contains("changed"));
    assert!(fixture.game.join("Coat.package").is_file());
    assert_eq!(fs::read_dir(fixture.game.join(&folder)).unwrap().count(), 0);

    let mut metadata = read_managed_mod(&fixture.managed, &fixture.id).unwrap();
    metadata.files.push("Coat.package".into());
    plumcrate_core::managed_storage::write_managed_mod(&fixture.managed, &metadata).unwrap();
    let error = review_move(&fixture.managed, &fixture.game, &fixture.id, &folder).unwrap_err();
    assert_eq!(error.code, ErrorCode::PathCollision);
    assert!(error.message.contains("Coat.package"));
    assert!(fixture.game.join("Coat.package").is_file());
}
