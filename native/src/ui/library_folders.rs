use super::{Catalog, Icon, View};
use crate::controls::Controls;
use plumcrate_core::mod_scan::ModSource;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone)]
enum Row {
    Folder(PathBuf),
    Managed(usize),
    ExternalFile {
        entry: usize,
        file: usize,
        mod_file: bool,
    },
}

#[derive(Default)]
pub(super) struct LibraryFolders {
    root: Option<PathBuf>,
    scan: Option<(u64, bool)>,
    visible: Vec<usize>,
    query: String,
    children: BTreeMap<PathBuf, Vec<Row>>,
    expanded: HashSet<PathBuf>,
    rows: Vec<(usize, Row)>,
    selection: Option<FileSelection>,
}

struct FileSelection {
    entry: usize,
    files: BTreeSet<usize>,
    mod_files: usize,
}

fn parent(path: &Path) -> &Path {
    path.parent().unwrap_or(Path::new(""))
}

fn bundle_folder(files: &[String]) -> &Path {
    let Some(first) = files.first() else {
        return Path::new("");
    };
    let mut shared = parent(first.as_ref());
    for file in &files[1..] {
        while !Path::new(file).starts_with(shared) {
            shared = parent(shared);
        }
    }
    shared
}

impl LibraryFolders {
    fn add(&mut self, folder: &Path, row: Row) {
        let mut ancestor = folder;
        while !ancestor.as_os_str().is_empty() && !self.children.contains_key(ancestor) {
            self.children.insert(ancestor.to_owned(), Vec::new());
            ancestor = parent(ancestor);
        }
        self.children
            .entry(folder.to_owned())
            .or_default()
            .push(row);
    }

    fn sync(&mut self, catalog: &Catalog) {
        let scan = Some((catalog.generation(), catalog.loading));
        if self.scan == scan
            && self.visible == catalog.visible
            && self.query == catalog.query
            && self.root == catalog.root
        {
            return;
        }
        if self.root != catalog.root {
            self.expanded.clear();
            self.root.clone_from(&catalog.root);
        }
        self.children.clear();
        self.selection = None;
        self.scan = scan;
        self.visible.clone_from(&catalog.visible);
        self.query.clone_from(&catalog.query);
        let search = catalog.query.trim().to_lowercase();
        for &index in &catalog.visible {
            let entry = &catalog.mods[index];
            if entry.source == ModSource::Managed {
                self.add(bundle_folder(&entry.mod_files), Row::Managed(index));
            } else {
                let mod_files: HashSet<_> = entry.mod_files.iter().collect();
                let matches_entry =
                    search.is_empty() || entry.name.to_lowercase().contains(&search);
                for (file, path) in entry.files.iter().enumerate() {
                    if matches_entry || path.to_lowercase().contains(&search) {
                        self.add(
                            parent(path.as_ref()),
                            Row::ExternalFile {
                                entry: index,
                                file,
                                mod_file: mod_files.contains(path),
                            },
                        );
                    }
                }
            }
        }
        let folders: Vec<_> = self
            .children
            .keys()
            .filter(|p| !p.as_os_str().is_empty())
            .cloned()
            .collect();
        if !search.is_empty() {
            self.expanded.extend(folders.iter().cloned());
        }
        for folder in folders {
            self.children
                .entry(parent(&folder).to_owned())
                .or_default()
                .push(Row::Folder(folder));
        }
        for children in self.children.values_mut() {
            if let Some(first_folder) = children
                .iter()
                .position(|row| matches!(row, Row::Folder(_)))
            {
                children.rotate_left(first_folder);
            }
        }
        self.refresh_rows();
    }

    fn refresh_rows(&mut self) {
        self.rows.clear();
        let mut pending = Vec::new();
        let Some(root) = self.children.get(Path::new("")) else {
            return;
        };
        pending.extend(root.iter().rev().map(|row| (0, row)));
        while let Some((depth, row)) = pending.pop() {
            self.rows.push((depth, row.clone()));
            if let Row::Folder(path) = row
                && self.expanded.contains(path)
            {
                pending.extend(
                    self.children[path]
                        .iter()
                        .rev()
                        .map(|child| (depth + 1, child)),
                );
            }
        }
    }

    fn select_file(&mut self, entry: usize, file: usize, mod_file: bool) {
        let picked = self.selection.get_or_insert_with(|| FileSelection {
            entry,
            files: BTreeSet::new(),
            mod_files: 0,
        });
        if picked.files.remove(&file) {
            picked.mod_files -= usize::from(mod_file);
        } else {
            picked.files.insert(file);
            picked.mod_files += usize::from(mod_file);
        }
        if picked.files.is_empty() {
            self.selection = None;
        }
    }

    fn selection_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &mut Catalog,
        controls: Option<&mut Controls>,
    ) {
        let Some(picked) = &self.selection else {
            return;
        };
        let mut clear = false;
        ui.horizontal_wrapped(|ui| {
            let count = picked.files.len();
            ui.label(if count == 1 {
                "1 file selected".to_owned()
            } else {
                format!("{count} files selected")
            });
            let ready = picked.mod_files != 0
                && !catalog.loading
                && controls.as_ref().is_some_and(|c| !c.busy());
            let review = ui.add_enabled(ready, egui::Button::new("Review selected files"));
            if picked.mod_files == 0 {
                review.clone().on_disabled_hover_text(
                    "Select a package or script to manage with these files.",
                );
            }
            if review.clicked()
                && let Some(c) = controls
            {
                let files = picked
                    .files
                    .iter()
                    .map(|&i| catalog.mods[picked.entry].files[i].clone())
                    .collect();
                c.review_selected_files(catalog, picked.entry, files);
            }
            clear = ui.button("Clear").clicked();
        });
        if clear {
            self.selection = None;
        }
    }
}

impl View {
    pub(super) fn library_folders(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &mut Catalog,
        mut controls: Option<&mut Controls>,
    ) {
        const HEIGHT: f32 = 48.0;
        let mut folders = std::mem::take(&mut self.folders);
        folders.sync(catalog);
        if self.selecting {
            folders.selection = None;
        } else {
            folders.selection_toolbar(ui, catalog, controls.as_deref_mut());
        }
        let mut change_folder = None;
        let mut change_file = None;
        egui::ScrollArea::vertical()
            .id_salt(("library-folders", &folders.root))
            .auto_shrink([false, false])
            .show_rows(ui, HEIGHT, folders.rows.len(), |ui, range| {
                for i in range {
                    let (depth, row) = &folders.rows[i];
                    let indent = (*depth as f32 * 20.0).min(ui.available_width() * 0.25);
                    let size = egui::vec2(ui.available_width(), HEIGHT);
                    let layout = egui::Layout::left_to_right(egui::Align::Center);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        ui.add_space(indent);
                        match row {
                            Row::Folder(path) => {
                                let name = path.file_name().unwrap_or_default().to_string_lossy();
                                let open = folders.expanded.contains(path);
                                let button = egui::Button::image_and_text(Icon::Folder.image(ui.visuals().hyperlink_color, 18.0), name.as_ref())
                                    .right_text(if open { "▾" } else { "▸" }).frame(false).truncate();
                                if ui.add_sized([ui.available_width(), HEIGHT], button).on_hover_text(path.display().to_string()).clicked() {
                                    change_folder = Some(path.clone());
                                }
                            }
                            Row::Managed(index) => {
                                self.library_row(ui, catalog, controls.as_deref_mut(), *index, HEIGHT);
                            }
                            Row::ExternalFile { entry, file, mod_file } => {
                                let (entry, file, mod_file) = (*entry, *file, *mod_file);
                                let path = &catalog.mods[entry].files[file];
                                let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy();
                                if self.selecting {
                                    ui.add(Icon::File.image(ui.visuals().weak_text_color(), 16.0));
                                    ui.add(egui::Label::new(name.as_ref()).truncate());
                                } else {
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                                    let available = folders.selection.as_ref().is_none_or(|picked| picked.entry == entry);
                                    let mut checked = folders.selection.as_ref().is_some_and(|picked| picked.entry == entry && picked.files.contains(&file));
                                    let check = ui.add_enabled(!catalog.loading && available, egui::Checkbox::new(&mut checked, name.as_ref()))
                                        .on_hover_text(path)
                                        .on_disabled_hover_text("Clear the current selection to choose files from another external mod.");
                                    if check.changed() { change_file = Some((entry, file, mod_file)); }
                                }
                            }
                        }
                    });
                }
            });
        if let Some((entry, file, mod_file)) = change_file {
            folders.select_file(entry, file, mod_file);
            ui.ctx().request_repaint();
        }
        if let Some(folder) = change_folder {
            if !folders.expanded.remove(&folder) {
                folders.expanded.insert(folder);
            }
            folders.refresh_rows();
            ui.ctx().request_repaint();
        }
        self.folders = folders;
    }
}
