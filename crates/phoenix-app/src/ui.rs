use crate::SafeInsets;
use eframe::egui::{self, Color32, RichText};
use phoenix_core::{library, store::Store};
use std::path::PathBuf;

const BG: Color32 = Color32::from_rgb(9, 12, 18);
const CARD: Color32 = Color32::from_rgb(19, 24, 35);
const ACCENT: Color32 = Color32::from_rgb(77, 141, 255);
const GREEN: Color32 = Color32::from_rgb(52, 199, 89);

pub fn data_file() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".phoenix")
        .join("phoenix.json")
}

#[derive(PartialEq)]
enum Tab {
    Home,
    Library,
    Storage,
    Settings,
}

pub struct App {
    store: Store,
    tab: Tab,
    episodes: Vec<library::Episode>,
    folder_input: String,
    status_msg: String,
    request_perm_cb: Option<Box<dyn Fn()>>,
    insets_cb: Option<Box<dyn Fn(f32) -> SafeInsets>>,
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        path: PathBuf,
        request_perm_cb: Option<Box<dyn Fn()>>,
        insets_cb: Option<Box<dyn Fn(f32) -> SafeInsets>>,
    ) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.selection.bg_fill = ACCENT;
        v.widgets.noninteractive.bg_fill = CARD;
        cc.egui_ctx.set_visuals(v);

        let store = Store::open(path);
        let episodes = library::scan(&store.settings.folders);
        // Open Storage Setup page automatically on first run when no folders are configured
        let initial_tab = if store.settings.folders.is_empty() {
            Tab::Storage
        } else {
            Tab::Home
        };

        Self {
            store,
            tab: initial_tab,
            episodes,
            folder_input: String::from("/sdcard/"),
            status_msg: String::new(),
            request_perm_cb,
            insets_cb,
        }
    }

    fn rescan(&mut self) {
        self.episodes = library::scan(&self.store.settings.folders);
        self.status_msg = format!("Scanned {} videos", self.episodes.len());
    }

    fn add_folder(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        let pb = PathBuf::from(trimmed);
        if !self.store.settings.folders.contains(&pb) {
            self.store.settings.folders.push(pb);
            let _ = self.store.save();
        }
        self.rescan();
    }

    fn storage_setup(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(RichText::new("STORAGE & FOLDERS").size(12.0).color(ACCENT).strong());
        ui.label(RichText::new("Video Scan Setup").size(24.0).strong());
        ui.add_space(6.0);
        ui.label(
            RichText::new("Grant storage permission and select folders where Phoenix should scan videos.")
                .weak(),
        );
        ui.add_space(12.0);

        // Permission Card
        egui::Frame::new()
            .fill(CARD)
            .corner_radius(14.0)
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("1. Storage Access Permission").strong());
                        ui.label(RichText::new("Required to read MP4/MKV files from internal storage").small().weak());
                    });
                });
                ui.add_space(8.0);
                if ui
                    .add_sized([ui.available_width(), 36.0], egui::Button::new("Grant Storage Permission"))
                    .clicked()
                {
                    if let Some(cb) = &self.request_perm_cb {
                        cb();
                    }
                    self.rescan();
                }
            });

        ui.add_space(12.0);

        // Quick Preset Folders Card
        egui::Frame::new()
            .fill(CARD)
            .corner_radius(14.0)
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("2. Quick Add Common Folders").strong());
                ui.add_space(8.0);

                let presets = [
                    ("Movies", "/sdcard/Movies"),
                    ("Download", "/sdcard/Download"),
                    ("Anime (.Anime)", "/sdcard/.Anime"),
                    ("Camera / DCIM", "/sdcard/DCIM"),
                ];

                ui.horizontal_wrapped(|ui| {
                    for (label, path_str) in presets {
                        let exists_in_list = self
                            .store
                            .settings
                            .folders
                            .iter()
                            .any(|p| p.to_string_lossy() == path_str);
                        let btn_text = if exists_in_list {
                            format!("✓ {label}")
                        } else {
                            format!("+ {label}")
                        };
                        if ui.button(btn_text).clicked() {
                            self.add_folder(path_str);
                        }
                    }
                });

                ui.add_space(10.0);
                ui.label(RichText::new("Or enter custom folder path:").small().weak());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.folder_input)
                            .desired_width(ui.available_width() - 68.0)
                            .hint_text("/sdcard/YourFolder"),
                    );
                    if ui.add_sized([60.0, 28.0], egui::Button::new("Add")).clicked() {
                        let input_copy = self.folder_input.clone();
                        self.add_folder(&input_copy);
                    }
                });
            });

        ui.add_space(12.0);

        // Active Scan Folders List
        ui.horizontal(|ui| {
            ui.label(RichText::new("Active Scan Folders").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("↻ Rescan Now").clicked() {
                    self.rescan();
                }
            });
        });
        ui.add_space(6.0);

        if self.store.settings.folders.is_empty() {
            egui::Frame::new()
                .fill(CARD)
                .corner_radius(12.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("No folders selected yet. Tap a preset above to begin.").weak());
                });
        } else {
            let mut remove = None;
            egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                for (i, f) in self.store.settings.folders.iter().enumerate() {
                    let accessible = f.exists();
                    egui::Frame::new()
                        .fill(CARD)
                        .corner_radius(10.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let badge = if accessible {
                                    RichText::new("●").color(GREEN)
                                } else {
                                    RichText::new("●").color(Color32::from_rgb(255, 149, 0))
                                };
                                ui.label(badge);
                                ui.label(f.display().to_string());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("✕").clicked() {
                                        remove = Some(i);
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
            });
            if let Some(i) = remove {
                self.store.settings.folders.remove(i);
                let _ = self.store.save();
                self.rescan();
            }
        }

        ui.add_space(10.0);
        if !self.status_msg.is_empty() {
            ui.label(RichText::new(&self.status_msg).color(GREEN).small());
        }
        if !self.episodes.is_empty() {
            ui.add_space(6.0);
            if ui
                .add_sized(
                    [ui.available_width(), 38.0],
                    egui::Button::new(format!("Open Library ({} videos found) →", self.episodes.len())),
                )
                .clicked()
            {
                self.tab = Tab::Library;
            }
        }
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(RichText::new("PHOENIX").size(13.0).color(ACCENT).strong());
        ui.label(RichText::new("Welcome back").size(26.0).strong());
        ui.add_space(12.0);
        egui::Frame::new()
            .fill(CARD)
            .corner_radius(18.0)
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.store.continue_watching() {
                    Some((p, pr)) => {
                        let e = library::parse(&p);
                        ui.label(RichText::new("CONTINUE WATCHING").size(11.0).color(ACCENT).strong());
                        ui.label(RichText::new(&e.series).size(20.0).strong());
                        if let Some(n) = e.number {
                            ui.label(format!("Episode {n}"));
                        }
                        ui.add(egui::ProgressBar::new(pr.fraction()).desired_height(6.0));
                        let _ = ui.button(format!("Resume  {}", fmt(pr.pos_ms)));
                    }
                    None => {
                        ui.label(RichText::new("Nothing in progress").size(18.0).strong());
                        ui.label("Configure video folders in Storage to start.");
                        ui.add_space(8.0);
                        if ui.button("Setup Storage Folders").clicked() {
                            self.tab = Tab::Storage;
                        }
                    }
                }
            });
        ui.add_space(14.0);
        ui.label(RichText::new(format!("{} videos in your library", self.episodes.len())).weak());
    }

    fn library(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Library").size(24.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("+ Folders").clicked() {
                    self.tab = Tab::Storage;
                }
            });
        });
        ui.add_space(8.0);
        if self.episodes.is_empty() {
            ui.label(RichText::new("No videos found. Check Storage permissions & folders.").weak());
            return;
        }
        egui::ScrollArea::vertical().show_rows(ui, 56.0, self.episodes.len(), |ui, range| {
            for e in &self.episodes[range] {
                egui::Frame::new()
                    .fill(CARD)
                    .corner_radius(12.0)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(&e.series).strong());
                        let sub = match (e.season, e.number) {
                            (Some(s), Some(n)) => format!("Season {s} · Episode {n}"),
                            (None, Some(n)) => format!("Episode {n}"),
                            _ => "Video".into(),
                        };
                        ui.label(RichText::new(sub).small().weak());
                    });
                ui.add_space(4.0);
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(RichText::new("Settings").size(24.0).strong());
        ui.add_space(10.0);
        if ui.button("Manage Storage & Scan Folders →").clicked() {
            self.tab = Tab::Storage;
        }
        ui.add_space(14.0);
        ui.label(RichText::new("Decoder").strong());
        ui.horizontal(|ui| {
            for (k, name) in [("auto", "Auto"), ("hw", "Hardware"), ("sw", "Software")] {
                if ui.selectable_label(self.store.settings.decoder == k, name).clicked() {
                    self.store.settings.decoder = k.into();
                    let _ = self.store.save();
                }
            }
        });
        ui.add_space(10.0);
        let mut b = self.store.settings.volume_boost_pct as f32;
        if ui
            .add(egui::Slider::new(&mut b, 0.0..=100.0).text("Volume boost %"))
            .changed()
        {
            self.store.settings.volume_boost_pct = b as u32;
            let _ = self.store.save();
        }
    }
}

fn fmt(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
        let ppp = ui.ctx().pixels_per_point();
        let insets = self
            .insets_cb
            .as_ref()
            .map(|cb| cb(ppp))
            .unwrap_or_default();

        // Bottom bar padded above Android navigation/gesture bar
        let bottom_frame = egui::Frame::new()
            .fill(CARD)
            .inner_margin(egui::Margin {
                left: 16,
                right: 16,
                top: 10,
                bottom: (10.0 + insets.bottom) as i8,
            });

        egui::Panel::bottom("nav").frame(bottom_frame).show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                for (t, n) in [
                    (Tab::Home, "Home"),
                    (Tab::Library, "Library"),
                    (Tab::Storage, "Storage"),
                    (Tab::Settings, "Settings"),
                ] {
                    let on = self.tab == t;
                    if ui.selectable_label(on, RichText::new(n).size(15.0)).clicked() {
                        self.tab = t;
                    }
                }
            });
        });

        // Central panel padded below top notch / status bar
        let main_frame = egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin {
                left: (16.0 + insets.left) as i8,
                right: (16.0 + insets.right) as i8,
                top: (12.0 + insets.top) as i8,
                bottom: 12,
            });

        egui::CentralPanel::default().frame(main_frame).show_inside(ui, |ui| match self.tab {
            Tab::Home => self.home(ui),
            Tab::Library => self.library(ui),
            Tab::Storage => self.storage_setup(ui),
            Tab::Settings => self.settings(ui),
        });
    }
}
