use super::{Catalog, Icon, View};
use crate::controls::Controls;
use crate::catalog::{ModFilter, bundle_folder};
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
    children: BTreeMap<PathBuf, Directory>,
    summary: String,
    has_loose_files: bool,
    expanded: HashSet<PathBuf>,
    revealed: Option<PathBuf>,
    show_empty: bool,
    rows: Vec<(usize, Row)>,
    selection: Option<FileSelection>,
}

#[derive(Default)]
struct Directory {
    rows: Vec<Row>,
    summary: String,
}

fn quantity(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

struct FileSelection {
    entry: usize,
    files: BTreeSet<usize>,
    mod_files: usize,
}

fn parent(path: &Path) -> &Path {
    path.parent().unwrap_or(Path::new(""))
}

impl LibraryFolders {
    fn add_directory(&mut self, folder: &Path) {
        let mut ancestor = folder;
        while !ancestor.as_os_str().is_empty() && !self.children.contains_key(ancestor) {
            self.children.insert(ancestor.to_owned(), Directory::default());
            ancestor = parent(ancestor);
        }
    }

    fn add(&mut self, folder: &Path, row: Row) {
        self.add_directory(folder);
        self.children
            .entry(folder.to_owned())
            .or_default()
            .rows.push(row);
    }

    pub(super) fn summary(&mut self, catalog: &Catalog) -> String {
        self.sync(catalog);
        self.summary.clone()
    }

    fn sync(&mut self, catalog: &Catalog) {
        let scan = Some((catalog.generation(), catalog.loading));
        let show_empty = catalog.installation_filter == ModFilter::All && !catalog.collection_filtered();
        if self.scan == scan
            && self.visible == catalog.visible
            && self.query == catalog.query
            && self.root == catalog.root
            && self.show_empty == show_empty
        {
            return;
        }
        if self.root != catalog.root {
            self.expanded.clear();
            self.root.clone_from(&catalog.root);
            self.revealed = None;
        }
        if self.query != catalog.query {
            self.revealed = None;
        }
        self.children.clear();
        self.selection = None;
        self.scan = scan;
        self.show_empty = show_empty;
        self.visible.clone_from(&catalog.visible);
        self.query.clone_from(&catalog.query);
        let search = catalog.query.trim().to_lowercase();
        if show_empty {
            for folder in &catalog.folders {
                if search.is_empty() || folder.to_string_lossy().to_lowercase().contains(&search) {
                    self.add_directory(folder);
                }
            }
        }
        if let Some(folder) = self.revealed.clone().filter(|folder| catalog.folders.contains(folder)) {
            self.add_directory(&folder);
        }
        let mut managed = 0;
        let mut loose = 0;
        for &index in &catalog.visible {
            let entry = &catalog.mods[index];
            if entry.source == ModSource::Managed {
                managed += 1;
                let files = entry.game_paths.as_deref().unwrap_or(&entry.mod_files);
                self.add(bundle_folder(files), Row::Managed(index));
            } else {
                let mod_files: HashSet<_> = entry.mod_files.iter().collect();
                let matches_entry =
                    search.is_empty() || entry.name.to_lowercase().contains(&search);
                for (file, path) in entry.files.iter().enumerate() {
                    if matches_entry || path.to_lowercase().contains(&search) {
                        loose += 1;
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
        self.summary = format!("{} · {}", quantity(managed, "managed mod"), quantity(loose, "loose file"));
        self.has_loose_files = loose > 0;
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
                .rows.push(Row::Folder(folder));
        }
        for directory in self.children.values_mut() {
            let mut counts = [0; 3];
            let kind = |row: &Row| match row {
                Row::Folder(_) => 0,
                Row::Managed(_) => 1,
                Row::ExternalFile { .. } => 2,
            };
            directory.rows.sort_by_key(kind);
            for row in &directory.rows {
                counts[kind(row)] += 1;
            }
            directory.summary = if directory.rows.is_empty() {
                "Empty".into()
            } else {
                counts.into_iter().zip(["folder", "mod", "loose file"])
                    .filter(|(count, _)| *count > 0)
                    .map(|(count, noun)| quantity(count, noun)).collect::<Vec<_>>().join(" · ")
            };
        }
        self.refresh_rows();
    }

    fn refresh_rows(&mut self) {
        self.rows.clear();
        let mut pending = Vec::new();
        let Some(root) = self.children.get(Path::new("")) else {
            return;
        };
        pending.extend(root.rows.iter().rev().map(|row| (0, row)));
        while let Some((depth, row)) = pending.pop() {
            self.rows.push((depth, row.clone()));
            if let Row::Folder(path) = row
                && self.expanded.contains(path)
            {
                pending.extend(
                    self.children[path]
                        .rows.iter()
                        .rev()
                        .map(|child| (depth + 1, child)),
                );
            }
        }
    }

    fn reveal(&mut self, catalog: &Catalog, folder: &Path) {
        self.expanded.extend(folder.ancestors().filter(|path| !path.as_os_str().is_empty()).map(Path::to_owned));
        self.revealed = Some(folder.to_owned());
        self.scan = None;
        self.sync(catalog);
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
            if self.has_loose_files {
                ui.horizontal_wrapped(|ui| {
                    ui.set_min_height(34.0);
                    ui.label("Select loose files to manage them together as one mod.");
                });
            }
            return;
        };
        let mut clear = false;
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(34.0);
            let count = picked.files.len();
            ui.label(if count == 1 {
                "1 file selected".to_owned()
            } else {
                format!("{count} files selected")
            });
            let ready = picked.mod_files != 0
                && !catalog.loading
                && controls.as_ref().is_some_and(|c| !c.busy());
            let colors = super::chrome_colors(ui);
            let review_style = super::sims_style::primary_pill_style(colors);
            let review = ui
                .add_enabled_ui(ready, |ui| {
                    super::sims_style::glossy_pill_button(
                        ui,
                        None,
                        "Review as one mod",
                        34.0,
                        review_style,
                    )
                })
                .inner;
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
            clear = ui.link("Clear selection").clicked();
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
            if let Some(controls) = controls.as_deref_mut() {
                let ready = catalog.root.is_some() && catalog.error.is_none()
                    && !catalog.loading && !controls.busy();
                let colors = super::chrome_colors(ui);
                let style = super::sims_style::surface_pill_style(ui, false, colors);
                if ui
                    .add_enabled_ui(ready, |ui| {
                        super::sims_style::glossy_pill_button(
                            ui,
                            Some(Icon::Plus),
                            "New folder",
                            34.0,
                            style,
                        )
                    })
                    .inner
                    .clicked()
                {
                    controls.choose_game_mod_folder(catalog, true);
                }
                ui.add_space(4.0);
            }
            folders.selection_toolbar(ui, catalog, controls.as_deref_mut());
        }
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt(("library-folders", &folders.root))
            .auto_shrink([false, false]);
        if let Some(controls) = controls.as_deref_mut()
            && !catalog.loading
            && let Some((root, folder)) = controls.reveal_game_folder.take()
            && catalog.root.as_ref() == Some(&root)
        {
            folders.reveal(catalog, &folder);
            if let Some(index) = folders.rows.iter().position(|(_, row)| matches!(row, Row::Folder(path) if *path == folder)) {
                scroll = scroll.vertical_scroll_offset(index as f32 * (HEIGHT + ui.spacing().item_spacing.y));
            }
        }
        let mut change_folder = None;
        let mut change_file = None;
        if folders.rows.is_empty() {
            ui.add_space(12.0);
            ui.label(if catalog.query.trim().is_empty() {
                "No folders or mods to show"
            } else {
                "No matching folders or mods"
            });
        }
        scroll.show_rows(ui, HEIGHT, folders.rows.len(), |ui, range| {
                for i in range {
                    let (depth, row) = &folders.rows[i];
                    let indent = (*depth as f32 * 20.0).min(ui.available_width() * 0.25);
                    let size = egui::vec2(ui.available_width(), HEIGHT);
                    let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_align(egui::Align::Min);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        ui.add_space(indent);
                        match row {
                            Row::Folder(path) => {
                                let name = path.file_name().unwrap_or_default().to_string_lossy();
                                let open = folders.expanded.contains(path);
                                let ink = ui.visuals().hyperlink_color;
                                let summary = &folders.children[path].summary;
                                let colors = super::chrome_colors(ui);
                                let row_rect_size = egui::vec2(ui.available_width(), 38.0);
                                let (rect, response) = ui.allocate_exact_size(row_rect_size, egui::Sense::click());
                                let fill = if response.hovered() {
                                    ui.visuals().widgets.hovered.weak_bg_fill
                                } else {
                                    ui.visuals().extreme_bg_color
                                };
                                let stroke = if response.has_focus() || response.hovered() {
                                    egui::Stroke::new(1.5, ink)
                                } else {
                                    ui.visuals().widgets.noninteractive.bg_stroke
                                };
                                super::sims_style::paint_card_surface(
                                    ui.painter(),
                                    rect,
                                    fill,
                                    stroke,
                                    colors.card_shadow,
                                );
                                let inner_rect = rect.shrink2(egui::vec2(12.0, 4.0));
                                let mut row_ui = ui.new_child(
                                    egui::UiBuilder::new()
                                        .max_rect(inner_rect)
                                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                );
                                row_ui.style_mut().interaction.selectable_labels = false;
                                super::text_on_fill(&mut row_ui, fill);
                                row_ui.spacing_mut().item_spacing.x = 8.0;
                                row_ui.add(egui::Label::new(egui::RichText::new(if open { "▾" } else { "▸" }).size(17.0).color(ink)).selectable(false));
                                row_ui.add(Icon::Folder.image(ink, 18.0));
                                row_ui.add(egui::Label::new(egui::RichText::new(name.as_ref()).strong()).truncate().selectable(false));
                                row_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add(egui::Label::new(egui::RichText::new(summary).size(12.0).weak()).selectable(false));
                                });
                                let response = response.on_hover_text(path.display().to_string());
                                response.widget_info(|| egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    ui.is_enabled(),
                                    format!("{} {name}, {summary}", if open { "Collapse" } else { "Expand" }),
                                ));
                                if response.clicked() {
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
                                ui.add_space(12.0);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new("Loose file").size(12.0).weak());
                                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        if self.selecting {
                                            ui.add(Icon::File.image(ui.visuals().weak_text_color(), 16.0));
                                            ui.add(egui::Label::new(name.as_ref()).truncate());
                                            return;
                                        }
                                        let picked = folders.selection.as_ref();
                                        let available = picked.is_none_or(|picked| picked.entry == entry);
                                        let mut checked = picked.is_some_and(|picked| picked.entry == entry && picked.files.contains(&file));
                                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                                        ui.spacing_mut().icon_width = 17.0;
                                        let colors = super::chrome_colors(ui);
                                        let border = egui::Stroke::new(1.0, ui.visuals().text_color());
                                        let widgets = &mut ui.visuals_mut().widgets;
                                        for style in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
                                            style.bg_stroke = border;
                                            style.corner_radius = egui::CornerRadius::same(3);
                                            if checked {
                                                style.bg_fill = colors.primary;
                                                style.fg_stroke.color = colors.primary_text;
                                            }
                                        }
                                        let check = ui.add_enabled(!catalog.loading && available, egui::Checkbox::new(&mut checked, name.as_ref()))
                                            .on_hover_text(path)
                                            .on_disabled_hover_text("Clear the current selection to choose files from another external mod.");
                                        if check.changed() { change_file = Some((entry, file, mod_file)); }
                                    });
                                });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_managed_row_explains_why_it_cannot_move() {
        let fixture = tempfile::tempdir().unwrap();
        let mut catalog = Catalog::default();
        let generation = catalog.begin_scan(fixture.path().join("game"));
        let entry = serde_json::from_value(serde_json::json!({
            "key":"Coat", "id":"coat", "name":"Coat", "files":["Coat.package"],
            "mod_files":["Coat.package"], "source":"managed", "enabled":true,
            "has_unowned_links":true, "group_path":["Coat"], "preview":null
        })).unwrap();
        catalog.accept_scan(generation, Ok(vec![entry]));
        catalog.select(0);
        let ctx = egui::Context::default();
        super::super::setup(&ctx);
        let mut controls = Controls::new(
            fixture.path().join("managed"), fixture.path().into(),
            crate::settings::Settings::default(), || {},
        ).unwrap();
        let mut view = View { layout: super::super::LibraryLayout::Folders, ..Default::default() };
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            controls.mod_menu(ui, &catalog);
            view.library_folders(ui, &mut catalog, Some(&mut controls));
        });
        output.textures_delta.clear();
        let has_label = |label: &str| output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::epaint::Shape::Text(text) if text.galley.text() == label)
        });
        assert!(has_label("Move unavailable"));
        assert!(has_label("Resolve unmanaged links in Mods and refresh before moving."));
        assert!(!has_label("Move to…"));
        assert!(!has_label("Move to folder…"));
    }

    #[test]
    fn reveals_a_new_empty_folder_during_a_search() {
        let mut catalog = Catalog::default();
        let generation = catalog.begin_scan("/fixture".into());
        let folder = PathBuf::from("Clothes/Knitwear");
        catalog.folders = vec![PathBuf::from("Clothes"), folder.clone(), PathBuf::from("Hair")];
        catalog.accept_scan(generation, Ok(vec![]));
        catalog.search("Cardigan".into());
        let mut folders = LibraryFolders::default();
        folders.sync(&catalog);
        assert!(folders.rows.is_empty());

        folders.reveal(&catalog, &folder);
        assert!(folders.rows.iter().any(|(_, row)| matches!(row, Row::Folder(path) if *path == folder)));
        assert_eq!(folders.children[&folder].summary, "Empty");
        assert!(!folders.children.contains_key(Path::new("Hair")));
        assert_eq!(catalog.query, "Cardigan");
    }

    #[test]
    fn folders_explain_grouping_and_expose_direct_contents() {
        let ctx = egui::Context::default();
        super::super::setup(&ctx);
        let mut catalog = Catalog::default();
        let generation = catalog.begin_scan("/fixture".into());
        let files = ["Wear/boots.package", "Wear/photo.png", "Wear/Hats/cap.package"];
        let external = serde_json::from_value(serde_json::json!({
            "key": "Wear", "name":"Wear", "files":files, "source":"external", "enabled":true,
            "mod_files":[files[0],files[2]], "group_path":["Wear"]
        })).unwrap();
        catalog.accept_scan(generation, Ok(vec![external]));
        let mut counts = LibraryFolders::default();
        assert_eq!(counts.summary(&catalog), "0 managed mods · 3 loose files");
        catalog.search("cap.package".into());
        assert_eq!(counts.summary(&catalog), "0 managed mods · 1 loose file");
        catalog.search(String::new());
        let mut view = View::default();
        let mut frame = |events| {
            let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                view.library_folders(ui, &mut catalog, None);
            });
            output.textures_delta.clear();
            output
        };
        let locate = |frame: &egui::FullOutput, label: &str| frame.shapes.iter().find_map(|shape| match &shape.shape {
            egui::epaint::Shape::Text(text) if text.galley.text() == label => Some(text.visual_bounding_rect()),
            _ => None,
        });
        let _ = frame(vec![]);
        let collapsed = frame(vec![]);
        assert!(locate(&collapsed, "1 folder · 2 loose files").is_some(), "show direct contents while collapsed");
        assert!(locate(&collapsed, "Select loose files to manage them together as one mod.").is_some());
        let folder = locate(&collapsed, "Wear").unwrap();
        assert!(folder.left() < 100.0, "align folder headers to the left");
        let pos = folder.center();
        frame(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() },
            egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() },
        ]);
        let expanded = frame(vec![]);
        assert!(locate(&expanded, "1 loose file").is_some());
        assert!(locate(&expanded, "Loose file").is_some());
        let name = locate(&expanded, "boots.package").unwrap();
        assert!(expanded.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::epaint::Shape::Rect(r) if r.rect.right() < name.left() && r.rect.y_range().contains(name.center().y)
                && r.rect.width() >= 14.0 && (r.rect.width() - r.rect.height()).abs() < 1.0
                && r.stroke.width >= 1.0 && r.corner_radius.nw <= 3)), "draw an outlined, square checkbox");
    }
}
