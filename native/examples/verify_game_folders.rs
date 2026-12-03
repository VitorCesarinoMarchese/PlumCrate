//! Capture the native folder dialogs and the moved mod from an isolated fixture.
use plumcrate::{
    app_update, browser_import, catalog, discovery, management, preview, project_details, settings,
    updates, worker,
};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[path = "../src/file_picker.rs"]
mod file_picker;
#[path = "../src/popup.rs"]
mod popup;
#[allow(dead_code)]
#[path = "../src/skeleton.rs"]
mod skeleton;

#[allow(dead_code)]
mod controls {
    include!("../src/controls.rs");

    pub fn stage(
        controls: &mut Controls,
        catalog: &Catalog,
        case: usize,
        managed: &std::path::Path,
    ) {
        controls.dialog = None;
        match case {
            0 => {
                controls.choose_game_mod_folder(catalog, true);
                let Some(Dialog::GameFolder {
                    folder,
                    name: Some(name),
                    ..
                }) = &mut controls.dialog
                else {
                    panic!("Folder picker did not open");
                };
                *folder = "Clothes".into();
                *name = "Knitwear".into();
            }
            1 => {
                let root = catalog.root.as_ref().unwrap().join("Mods");
                let id = catalog.selected_mod().unwrap().id.as_deref().unwrap();
                let review = plumcrate_core::game_folders::review_move(
                    managed,
                    &root,
                    id,
                    std::path::Path::new("Clothes/Knitwear"),
                )
                .unwrap();
                controls.confirm(
                    catalog,
                    Action::MoveGameMod(std::sync::Arc::new(review)),
                    "Review move",
                    Vec::new(),
                );
            }
            _ => {}
        }
    }
}

#[allow(dead_code)]
mod ui {
    include!("../src/ui.rs");

    pub fn use_folders(view: &mut View) {
        view.layout = LibraryLayout::Folders;
    }
}

const CASES: [&str; 3] = [
    "game-folders-create",
    "game-folders-review",
    "game-folders-result",
];

struct Capture {
    fixture: tempfile::TempDir,
    output: PathBuf,
    root: PathBuf,
    managed: PathBuf,
    id: String,
    controls: controls::Controls,
    catalog: catalog::Catalog,
    view: ui::View,
    case: usize,
    staged: bool,
    requested: bool,
    frames: usize,
    started: Instant,
}

impl Capture {
    fn rescan(&mut self) {
        let scan = worker::scan(&self.root, &self.managed).unwrap();
        let generation = self.catalog.begin_scan(self.root.clone());
        self.catalog.folders = scan.folders;
        self.catalog.accept_scan(generation, Ok(scan.mods));
        self.catalog.selected = Some(catalog::EntryId::Managed(self.id.clone()));
    }

    fn stage(&mut self) {
        let mods = self.root.join("Mods");
        let clothes = Path::new("Clothes");
        let destination = Path::new("Clothes/Knitwear");
        match self.case {
            1 => {
                plumcrate_core::game_folders::create_folder(&mods, clothes, "Knitwear").unwrap();
                self.rescan();
            }
            2 => {
                let review = plumcrate_core::game_folders::review_move(
                    &self.managed,
                    &mods,
                    &self.id,
                    destination,
                )
                .unwrap();
                plumcrate_core::game_folders::apply_move(&review).unwrap();
                self.rescan();
                assert!(!mods.join(destination).join("Cardigan.package").exists());
                let preview = self.catalog.selected_mod().unwrap().preview.as_deref().unwrap();
                assert!(preview.ends_with("/files/Clothes/Tops/Cardigan.png"));
                self.controls.reveal_game_folder = Some((self.root.clone(), destination.into()));
            }
            _ => self.rescan(),
        }
        controls::stage(&mut self.controls, &self.catalog, self.case, &self.managed);
    }
}

impl eframe::App for Capture {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.controls.poll(&mut self.catalog);
        if !self.staged && !self.controls.busy() {
            self.stage();
            self.staged = true;
        }
        self.view
            .show_with_controls(ui, &mut self.catalog, &mut self.controls);
        self.controls.show_dialogs(&ctx, &self.catalog);
        if let Some(image) = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let egui::Event::Screenshot { image, .. } = event {
                    Some(image.clone())
                } else {
                    None
                }
            })
        }) {
            let bytes: Vec<_> = image
                .pixels
                .iter()
                .flat_map(|pixel| pixel.to_array())
                .collect();
            image::save_buffer(
                self.output.join(format!("{}.png", CASES[self.case])),
                &bytes,
                image.size[0] as u32,
                image.size[1] as u32,
                image::ColorType::Rgba8,
            )
            .unwrap();
            assert_eq!(
                fs::read(
                    self.fixture
                        .path()
                        .join("source/Clothes/Tops/Cardigan.package")
                )
                .unwrap(),
                b"capture fixture"
            );
            self.case += 1;
            if self.case == CASES.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            self.staged = false;
            self.requested = false;
            self.frames = 0;
        } else if self.staged && !self.requested {
            self.frames += 1;
            if self.frames >= 18 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                self.requested = true;
            }
        }
        assert!(
            self.started.elapsed() < Duration::from_secs(45),
            "Folder capture timed out"
        );
        ctx.request_repaint_after(Duration::from_millis(25));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Provide an output directory")?,
    );
    fs::create_dir_all(&output)?;
    let fixture = tempfile::Builder::new()
        .prefix("PlumCrate-demo-")
        .tempdir()?;
    let root = fixture.path().join("The Sims 4");
    let managed = fixture.path().join("managed");
    let source = fixture.path().join("source");
    fs::create_dir_all(root.join("Mods/Clothes/Tops"))?;
    fs::create_dir_all(source.join("Clothes/Tops"))?;
    fs::write(
        root.join("Mods/Clothes/Tops/Shirt.package"),
        b"loose fixture",
    )?;
    fs::write(
        source.join("Clothes/Tops/Cardigan.package"),
        b"capture fixture",
    )?;
    image::RgbaImage::from_pixel(144, 144, image::Rgba([97, 115, 145, 255]))
        .save(source.join("Clothes/Tops/Cardigan.png"))?;
    let metadata = plumcrate_core::managed_storage::create_managed_mod(
        &managed,
        plumcrate_core::managed_storage::ImportRequest {
            name: "Cardigan".into(),
            slug: None,
            source_dir: source,
        },
    )
    .map_err(|error| error.message)?;
    let controls = controls::Controls::new(
        managed.clone(),
        fixture.path().into(),
        settings::Settings::default(),
        || {},
    )?;
    eframe::run_native(
        "PlumCrate folder workflow captures",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1120., 760.]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        },
        Box::new(move |cc| {
            ui::setup(&cc.egui_ctx);
            ui::apply_settings_theme(
                &cc.egui_ctx,
                &settings::Settings {
                    theme: settings::Theme::Light,
                    ..Default::default()
                },
            );
            let mut view = ui::View::default();
            ui::use_folders(&mut view);
            Ok(Box::new(Capture {
                fixture,
                output,
                root,
                managed,
                id: metadata.mod_id,
                controls,
                view,
                catalog: catalog::Catalog::default(),
                case: 0,
                staged: false,
                requested: false,
                frames: 0,
                started: Instant::now(),
            }))
        }),
    )?;
    Ok(())
}
