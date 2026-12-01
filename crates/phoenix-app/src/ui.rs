use crate::PlatformBridge;
use eframe::egui::{self, Color32, RichText, Stroke};
use phoenix_core::{library, store::{Progress, Store}};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const BG: Color32 = Color32::from_rgb(10, 13, 22);
const TOP_BG: Color32 = Color32::from_rgb(13, 17, 28);
const CARD: Color32 = Color32::from_rgb(20, 26, 40);
const CARD_ALT: Color32 = Color32::from_rgb(27, 34, 52);
const ACCENT: Color32 = Color32::from_rgb(82, 139, 255);
const PILL_RED: Color32 = Color32::from_rgb(220, 75, 95);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 152, 175);
const GREEN: Color32 = Color32::from_rgb(52, 199, 89);

pub fn data_file() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".phoenix")
        .join("phoenix.json")
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Home,
    Player,
    Files,
    Settings,
}

#[derive(PartialEq, Clone, Copy)]
enum SettingsPage {
    Menu,
    Storage,
    PlayerConfig,
    About,
}

pub struct App {
    store: Store,
    tab: Tab,
    settings_page: SettingsPage,
    episodes: Vec<library::Episode>,
    search_query: String,
    browse_dir: PathBuf,
    show_hidden: bool,
    selected_series: Option<String>,
    now_playing: Option<library::Episode>,
    is_playing: bool,
    play_pos_ms: u64,
    play_dur_ms: u64,
    auto_play: bool,
    auto_next: bool,
    folder_input: String,
    status_toast: String,
    bridge: PlatformBridge,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, path: PathBuf, bridge: PlatformBridge) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.selection.bg_fill = ACCENT;
        v.widgets.noninteractive.bg_fill = CARD;
        v.widgets.inactive.bg_fill = CARD_ALT;
        v.widgets.hovered.bg_fill = Color32::from_rgb(35, 45, 68);
        cc.egui_ctx.set_visuals(v);

        let mut store = Store::open(path);
        // Auto-seed default Android storage roots if user hasn't configured any yet
        if store.settings.folders.is_empty() {
            for default_root in ["/storage/emulated/0/.Anime", "/storage/emulated/0/Movies", "/storage/emulated/0/Download"] {
                let p = PathBuf::from(default_root);
                if p.exists() {
                    store.settings.folders.push(p);
                }
            }
            let _ = store.save();
        }

        let episodes = library::scan(&store.settings.folders);
        let initial_dir = store
            .settings
            .folders
            .first()
            .cloned()
            .unwrap_or_else(|| PathBuf::from("/storage/emulated/0"));

        let now_playing = store
            .continue_watching()
            .map(|(p, _)| library::parse(&p))
            .or_else(|| episodes.first().cloned());

        Self {
            store,
            tab: Tab::Home,
            settings_page: SettingsPage::Menu,
            episodes,
            search_query: String::new(),
            browse_dir: initial_dir,
            show_hidden: true,
            selected_series: None,
            now_playing,
            is_playing: false,
            play_pos_ms: 0,
            play_dur_ms: 1_440_000, // 24:00 default placeholder until media probe
            auto_play: true,
            auto_next: true,
            folder_input: String::from("/storage/emulated/0/"),
            status_toast: String::new(),
            bridge,
        }
    }

    fn rescan(&mut self) {
        self.episodes = library::scan(&self.store.settings.folders);
        if self.now_playing.is_none() {
            self.now_playing = self.episodes.first().cloned();
        }
        self.status_toast = format!("Found {} videos", self.episodes.len());
    }

    fn start_video(&mut self, ep: library::Episode) {
        let prev_pos = self
            .store
            .progress
            .get(&ep.path)
            .map(|p| p.pos_ms)
            .unwrap_or(0);
        self.play_pos_ms = prev_pos;
        self.is_playing = true;
        self.now_playing = Some(ep.clone());
        self.tab = Tab::Player;

        // Save initial progress entry
        self.store.progress.insert(
            ep.path.clone(),
            Progress {
                pos_ms: prev_pos.max(1000),
                dur_ms: self.play_dur_ms,
                updated_unix: 1_700_000_000,
            },
        );
        let _ = self.store.save();

        // Launch Android hardware/system video player intent on mobile
        (self.bridge.play_external)(&ep.path);
    }

    fn top_header(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(TOP_BG)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Blue rounded square logo badge "P"
                    egui::Frame::new()
                        .fill(ACCENT)
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(9, 4))
                        .show(ui, |ui| {
                            ui.label(RichText::new("P").size(16.0).color(Color32::WHITE).strong());
                        });
                    ui.add_space(6.0);
                    ui.label(RichText::new("PHOENIX").size(16.0).color(Color32::WHITE).strong());
                    ui.label(RichText::new("PLAYER").size(16.0).color(ACCENT).strong());

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Settings gear / close button
                        let gear_label = if self.tab == Tab::Settings { "✕" } else { "⚙" };
                        let gear_btn = egui::Button::new(RichText::new(gear_label).size(16.0).color(Color32::WHITE))
                            .fill(CARD_ALT)
                            .corner_radius(10.0);
                        if ui.add_sized([34.0, 32.0], gear_btn).clicked() {
                            if self.tab == Tab::Settings {
                                self.tab = Tab::Home;
                                self.settings_page = SettingsPage::Menu;
                            } else {
                                self.tab = Tab::Settings;
                                self.settings_page = SettingsPage::Menu;
                            }
                        }

                        ui.add_space(6.0);
                        // "Rust Engine" pill badge
                        egui::Frame::new()
                            .fill(Color32::from_rgb(38, 22, 34))
                            .stroke(Stroke::new(1.0, PILL_RED))
                            .corner_radius(14.0)
                            .inner_margin(egui::Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Rust Engine").size(11.0).color(Color32::from_rgb(255, 130, 145)).strong());
                            });
                    });
                });
            });
    }

    fn home_screen(&mut self, ui: &mut egui::Ui) {
        // Series detail view if user tapped a series card
        if let Some(series_name) = self.selected_series.clone() {
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new("← Back").fill(CARD_ALT).corner_radius(10.0))
                    .clicked()
                {
                    self.selected_series = None;
                }
                ui.add_space(8.0);
                ui.label(RichText::new(&series_name).size(20.0).color(Color32::WHITE).strong());
            });
            ui.add_space(10.0);

            let series_eps: Vec<library::Episode> = self
                .episodes
                .iter()
                .filter(|e| e.series == series_name)
                .cloned()
                .collect();

            if let Some(first_ep) = series_eps.first().cloned() {
                if ui
                    .add_sized(
                        [ui.available_width(), 42.0],
                        egui::Button::new(RichText::new("▶  Play Episode 1").size(15.0).color(Color32::WHITE).strong())
                            .fill(ACCENT)
                            .corner_radius(14.0),
                    )
                    .clicked()
                {
                    self.start_video(first_ep);
                }
            }

            ui.add_space(12.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for ep in series_eps {
                    let ep_label = match (ep.season, ep.number) {
                        (Some(s), Some(n)) => format!("S{:02}E{:02}", s, n),
                        (None, Some(n)) => format!("Episode {:02}", n),
                        _ => ep.path.file_stem().and_then(|s| s.to_str()).unwrap_or("Video").to_string(),
                    };
                    let size_mb = std::fs::metadata(&ep.path)
                        .map(|m| m.len() as f64 / (1024.0 * 1024.0))
                        .unwrap_or(0.0);

                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, CARD_ALT))
                        .corner_radius(14.0)
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&ep_label).size(15.0).color(Color32::WHITE).strong());
                                    ui.label(RichText::new(format!("{:.1} MB", size_mb)).size(12.0).color(TEXT_MUTED));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add(egui::Button::new("▶ Play").fill(ACCENT).corner_radius(10.0))
                                        .clicked()
                                    {
                                        self.start_video(ep);
                                    }
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
            });
            return;
        }

        // Main Astra-style Home Screen
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(RichText::new("STREAMING FOCUS").size(11.0).color(ACCENT).strong());
            ui.label(RichText::new("Welcome back to Phoenix").size(22.0).color(Color32::WHITE).strong());
            ui.add_space(10.0);

            // Search bar + Storage quick button
            ui.horizontal(|ui| {
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, CARD_ALT))
                    .corner_radius(18.0)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search_query)
                                .desired_width(ui.available_width() - 88.0)
                                .frame(false)
                                .hint_text("Search anime, episode, playlist..."),
                        );
                    });
                if ui
                    .add_sized(
                        [76.0, 34.0],
                        egui::Button::new(RichText::new("Folders").size(12.0).color(ACCENT))
                            .fill(CARD)
                            .stroke(Stroke::new(1.0, ACCENT))
                            .corner_radius(16.0),
                    )
                    .clicked()
                {
                    self.tab = Tab::Files;
                }
            });

            ui.add_space(12.0);

            // Continue Watching Hero Card
            egui::Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, Color32::from_rgb(36, 46, 70)))
                .corner_radius(18.0)
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let hero_ep = self
                        .store
                        .continue_watching()
                        .map(|(p, pr)| (library::parse(&p), pr.pos_ms, pr.dur_ms))
                        .or_else(|| self.now_playing.clone().map(|e| (e, 0, self.play_dur_ms)));

                    if let Some((ep, pos, dur)) = hero_ep {
                        ui.horizontal(|ui| {
                            egui::Frame::new()
                                .fill(CARD_ALT)
                                .corner_radius(8.0)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(RichText::new("CONTINUE WATCHING").size(10.0).color(ACCENT).strong());
                                });
                            egui::Frame::new()
                                .fill(Color32::from_rgb(22, 45, 36))
                                .corner_radius(8.0)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(RichText::new("720p • MP4/MKV").size(10.0).color(GREEN).strong());
                                });
                        });
                        ui.add_space(8.0);
                        let title = ep.path.file_stem().and_then(|s| s.to_str()).unwrap_or(&ep.series);
                        ui.label(RichText::new(title).size(18.0).color(Color32::WHITE).strong());
                        ui.label(RichText::new(&ep.series).size(13.0).color(TEXT_MUTED));
                        ui.add_space(10.0);

                        if dur > 0 && pos > 0 {
                            let frac = (pos as f32 / dur as f32).clamp(0.0, 1.0);
                            ui.add(egui::ProgressBar::new(frac).desired_height(5.0));
                            ui.add_space(8.0);
                        }

                        if ui
                            .add_sized(
                                [175.0, 38.0],
                                egui::Button::new(RichText::new("▶  Resume Playback").size(14.0).color(Color32::WHITE).strong())
                                    .fill(ACCENT)
                                    .corner_radius(12.0),
                            )
                            .clicked()
                        {
                            self.start_video(ep);
                        }
                    } else {
                        ui.label(RichText::new("No Videos Scanned Yet").size(17.0).color(Color32::WHITE).strong());
                        ui.label(
                            RichText::new("Grant storage permission or select your video folder to load your library.")
                                .size(13.0)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Grant Storage Permission").color(Color32::WHITE))
                                        .fill(ACCENT)
                                        .corner_radius(10.0),
                                )
                                .clicked()
                            {
                                (self.bridge.request_perm)();
                                (self.bridge.open_all_files)();
                                self.rescan();
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Open Files").color(Color32::WHITE))
                                        .fill(CARD_ALT)
                                        .corner_radius(10.0),
                                )
                                .clicked()
                            {
                                self.tab = Tab::Files;
                            }
                        });
                    }
                });

            ui.add_space(12.0);

            // Group episodes into Series / Playlists
            let mut series_map: BTreeMap<String, Vec<library::Episode>> = BTreeMap::new();
            let q = self.search_query.to_lowercase();
            for ep in &self.episodes {
                if !q.is_empty()
                    && !ep.series.to_lowercase().contains(&q)
                    && !ep.path.to_string_lossy().to_lowercase().contains(&q)
                {
                    continue;
                }
                series_map.entry(ep.series.clone()).or_default().push(ep.clone());
            }

            // Stats Row: PLAYLISTS & TOTAL MEDIA
            let half_w = (ui.available_width() - 10.0) / 2.0;
            ui.horizontal(|ui| {
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, CARD_ALT))
                    .corner_radius(14.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(half_w - 28.0);
                        ui.label(RichText::new("PLAYLISTS").size(11.0).color(TEXT_MUTED).strong());
                        ui.label(RichText::new(format!("{}", series_map.len())).size(24.0).color(Color32::WHITE).strong());
                    });
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, CARD_ALT))
                    .corner_radius(14.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(half_w - 28.0);
                        ui.label(RichText::new("TOTAL MEDIA").size(11.0).color(TEXT_MUTED).strong());
                        ui.label(RichText::new(format!("{}", self.episodes.len())).size(24.0).color(Color32::WHITE).strong());
                    });
            });

            ui.add_space(14.0);

            // Library & Playlists Header + Rescan Button
            ui.horizontal(|ui| {
                ui.label(RichText::new("Library & Playlists").size(17.0).color(Color32::WHITE).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("↻ Rescan").size(12.0).color(Color32::WHITE))
                                .fill(CARD)
                                .stroke(Stroke::new(1.0, CARD_ALT))
                                .corner_radius(12.0),
                        )
                        .clicked()
                    {
                        self.rescan();
                    }
                });
            });

            ui.add_space(8.0);

            // 2-Column Series Cards Grid
            let keys: Vec<String> = series_map.keys().cloned().collect();
            for chunk in keys.chunks(2) {
                ui.horizontal(|ui| {
                    for s_name in chunk {
                        let count = series_map.get(s_name).map(|v| v.len()).unwrap_or(0);
                        egui::Frame::new()
                            .fill(CARD)
                            .stroke(Stroke::new(1.0, CARD_ALT))
                            .corner_radius(14.0)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.set_width(half_w - 24.0);
                                // Cover art header block
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(28, 38, 62))
                                    .corner_radius(10.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.set_min_height(56.0);
                                        ui.label(
                                            RichText::new(format!("{count} EPS"))
                                                .size(11.0)
                                                .color(Color32::WHITE)
                                                .strong(),
                                        );
                                    });
                                ui.add_space(8.0);
                                ui.label(RichText::new(s_name).size(14.0).color(Color32::WHITE).strong());
                                ui.label(RichText::new(format!("{count} videos • Local")).size(11.0).color(TEXT_MUTED));
                                ui.add_space(6.0);
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 28.0],
                                        egui::Button::new(RichText::new("Open").size(12.0).color(Color32::WHITE))
                                            .fill(ACCENT)
                                            .corner_radius(8.0),
                                    )
                                    .clicked()
                                {
                                    self.selected_series = Some(s_name.clone());
                                }
                            });
                    }
                });
                ui.add_space(8.0);
            }
        });
    }

    fn player_screen(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // Top quick actions: Open Files | Add Subtitle
            ui.horizontal(|ui| {
                if ui
                    .add_sized(
                        [130.0, 36.0],
                        egui::Button::new(RichText::new("Open Files").color(Color32::WHITE).strong())
                            .fill(ACCENT)
                            .corner_radius(10.0),
                    )
                    .clicked()
                {
                    self.tab = Tab::Files;
                }
                ui.add_space(8.0);
                if ui
                    .add_sized(
                        [140.0, 36.0],
                        egui::Button::new(RichText::new("Select Folder").color(Color32::WHITE))
                            .fill(CARD)
                            .stroke(Stroke::new(1.0, CARD_ALT))
                            .corner_radius(10.0),
                    )
                    .clicked()
                {
                    self.tab = Tab::Settings;
                    self.settings_page = SettingsPage::Storage;
                }
            });

            ui.add_space(12.0);

            // Video Viewport Card
            egui::Frame::new()
                .fill(Color32::from_rgb(14, 18, 30))
                .stroke(Stroke::new(1.0, ACCENT))
                .corner_radius(16.0)
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(ep) = self.now_playing.clone() {
                        egui::Frame::new()
                            .fill(CARD_ALT)
                            .corner_radius(6.0)
                            .inner_margin(egui::Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.label(RichText::new(ep.series.to_uppercase()).size(10.0).color(ACCENT).strong());
                            });
                        ui.add_space(8.0);
                        let title = ep.path.file_stem().and_then(|s| s.to_str()).unwrap_or(&ep.series);
                        ui.label(RichText::new(title).size(18.0).color(Color32::WHITE).strong());
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Watched: {} / {}", fmt(self.play_pos_ms), fmt(self.play_dur_ms)))
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.add_space(10.0);
                            ui.label(RichText::new("Hardware / System Player").size(12.0).color(GREEN));
                        });
                        ui.add_space(12.0);

                        // Launch Native Player Button
                        if ui
                            .add_sized(
                                [ui.available_width(), 44.0],
                                egui::Button::new(
                                    RichText::new("▶  Launch Video Playback")
                                        .size(15.0)
                                        .color(Color32::WHITE)
                                        .strong(),
                                )
                                .fill(ACCENT)
                                .corner_radius(12.0),
                            )
                            .clicked()
                        {
                            self.start_video(ep);
                        }
                    } else {
                        ui.label(RichText::new("No video selected").size(16.0).color(Color32::WHITE).strong());
                        ui.label(RichText::new("Pick any video from Home or Files to play.").color(TEXT_MUTED));
                    }
                });

            ui.add_space(10.0);

            // Auto Play / Auto Next Card
            egui::Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, CARD_ALT))
                .corner_radius(14.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.auto_play, RichText::new("Auto Play").color(Color32::WHITE));
                        ui.add_space(24.0);
                        ui.checkbox(&mut self.auto_next, RichText::new("Auto Next").color(Color32::WHITE));
                    });
                });

            ui.add_space(14.0);
            ui.label(RichText::new("Queue / Up Next").size(16.0).color(Color32::WHITE).strong());
            ui.add_space(6.0);

            for ep in self.episodes.clone().into_iter().take(15) {
                let is_curr = self.now_playing.as_ref().map(|c| c.path == ep.path).unwrap_or(false);
                egui::Frame::new()
                    .fill(if is_curr { Color32::from_rgb(20, 44, 34) } else { CARD })
                    .stroke(Stroke::new(1.0, if is_curr { GREEN } else { CARD_ALT }))
                    .corner_radius(12.0)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let name = ep.path.file_stem().and_then(|s| s.to_str()).unwrap_or(&ep.series);
                            ui.label(RichText::new(name).size(13.0).color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("▶").clicked() {
                                    self.start_video(ep);
                                }
                            });
                        });
                    });
                ui.add_space(4.0);
            }
        });
    }

    fn files_screen(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("FILES").size(20.0).color(Color32::WHITE).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut self.show_hidden, RichText::new("Show Hidden Files").size(12.0).color(TEXT_MUTED));
            });
        });
        ui.add_space(8.0);

        // Back & Set Default Root Buttons
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [82.0, 34.0],
                    egui::Button::new(RichText::new("↩ Back").color(Color32::WHITE))
                        .fill(CARD_ALT)
                        .corner_radius(12.0),
                )
                .clicked()
            {
                if let Some(parent) = self.browse_dir.parent() {
                    if !parent.as_os_str().is_empty() {
                        self.browse_dir = parent.to_path_buf();
                    }
                }
            }
            ui.add_space(8.0);
            if ui
                .add_sized(
                    [155.0, 34.0],
                    egui::Button::new(RichText::new("📍 Set Default Root").color(Color32::WHITE).strong())
                        .fill(ACCENT)
                        .corner_radius(12.0),
                )
                .clicked()
            {
                if !self.store.settings.folders.contains(&self.browse_dir) {
                    self.store.settings.folders.push(self.browse_dir.clone());
                    let _ = self.store.save();
                }
                self.rescan();
            }
        });

        ui.add_space(6.0);
        ui.label(RichText::new(self.browse_dir.display().to_string()).size(12.0).color(TEXT_MUTED));
        ui.add_space(8.0);

        // Read directory contents
        let mut dirs: Vec<PathBuf> = Vec::new();
        let mut files: Vec<PathBuf> = Vec::new();

        if let Ok(entries) = std::fs::read_dir(&self.browse_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !self.show_hidden && name.starts_with('.') {
                    continue;
                }
                if p.is_dir() {
                    dirs.push(p);
                } else if library::is_video(&p) {
                    files.push(p);
                }
            }
        } else {
            // Permission missing card
            egui::Frame::new()
                .fill(CARD)
                .corner_radius(14.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Cannot read this folder (Permission needed)").color(Color32::WHITE).strong());
                    ui.add_space(6.0);
                    if ui
                        .add(egui::Button::new("Grant All Files Access").fill(ACCENT).corner_radius(10.0))
                        .clicked()
                    {
                        (self.bridge.request_perm)();
                        (self.bridge.open_all_files)();
                    }
                });
        }

        dirs.sort();
        files.sort();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for d in dirs {
                let d_name = d.file_name().and_then(|n| n.to_str()).unwrap_or("Folder");
                let sub_count = std::fs::read_dir(&d).map(|r| r.count()).unwrap_or(0);
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, CARD_ALT))
                    .corner_radius(14.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📁").size(18.0).color(ACCENT));
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(d_name).size(15.0).color(Color32::WHITE).strong());
                                ui.label(RichText::new(format!("{sub_count} items")).size(12.0).color(TEXT_MUTED));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Open ›").clicked() {
                                    self.browse_dir = d.clone();
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }

            for f in files {
                let f_name = f.file_name().and_then(|n| n.to_str()).unwrap_or("Video");
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, CARD_ALT))
                    .corner_radius(14.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("🎬").size(18.0).color(GREEN));
                            ui.add_space(6.0);
                            ui.label(RichText::new(f_name).size(14.0).color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new("▶ Play").fill(ACCENT).corner_radius(8.0))
                                    .clicked()
                                {
                                    self.start_video(library::parse(&f));
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }
        });
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            match self.settings_page {
                SettingsPage::Menu => {
                    // Profile Banner Card (matches Astra Settings top card)
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, CARD_ALT))
                        .corner_radius(18.0)
                        .inner_margin(16.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                egui::Frame::new()
                                    .fill(ACCENT)
                                    .corner_radius(22.0)
                                    .inner_margin(egui::Margin::symmetric(14, 10))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("P").size(18.0).color(Color32::WHITE).strong());
                                    });
                                ui.add_space(10.0);
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("Phoenix Player").size(17.0).color(Color32::WHITE).strong());
                                    ui.label(RichText::new("Version 0.1.0 • Rust Native Engine").size(12.0).color(TEXT_MUTED));
                                });
                            });
                        });

                    ui.add_space(14.0);

                    // Grouped Settings Rows Card
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, CARD_ALT))
                        .corner_radius(18.0)
                        .inner_margin(14.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let rows = [
                                ("🗄", "Storage", "Scan folders, permissions, library paths", SettingsPage::Storage),
                                ("▶", "Player", "Decoder mode, volume boost, playback", SettingsPage::PlayerConfig),
                                ("ⓘ", "App info", "Version, updates, Rust engine info", SettingsPage::About),
                            ];
                            for (icon, title, sub, target) in rows {
                                ui.horizontal(|ui| {
                                    egui::Frame::new()
                                        .fill(CARD_ALT)
                                        .corner_radius(12.0)
                                        .inner_margin(10.0)
                                        .show(ui, |ui| {
                                            ui.label(RichText::new(icon).size(16.0).color(Color32::WHITE));
                                        });
                                    ui.add_space(10.0);
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(title).size(15.0).color(Color32::WHITE).strong());
                                        ui.label(RichText::new(sub).size(12.0).color(TEXT_MUTED));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("›").clicked() {
                                            self.settings_page = target;
                                        }
                                    });
                                });
                                ui.add_space(10.0);
                            }
                        });
                }

                SettingsPage::Storage => {
                    if ui.small_button("← Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Storage & Scan Folders").size(20.0).color(Color32::WHITE).strong());
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::Button::new("1. Media Permission").fill(ACCENT).corner_radius(10.0))
                            .clicked()
                        {
                            (self.bridge.request_perm)();
                        }
                        if ui
                            .add(egui::Button::new("2. All Files Access").fill(CARD_ALT).corner_radius(10.0))
                            .clicked()
                        {
                            (self.bridge.open_all_files)();
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.folder_input)
                                .desired_width(ui.available_width() - 68.0),
                        );
                        if ui.add_sized([60.0, 28.0], egui::Button::new("Add")).clicked() {
                            let p = PathBuf::from(self.folder_input.trim());
                            if !self.folder_input.trim().is_empty() && !self.store.settings.folders.contains(&p) {
                                self.store.settings.folders.push(p);
                                let _ = self.store.save();
                                self.rescan();
                            }
                        }
                    });

                    ui.add_space(10.0);
                    let mut remove = None;
                    for (i, f) in self.store.settings.folders.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(f.display().to_string()).color(Color32::WHITE));
                            if ui.small_button("✕").clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        self.store.settings.folders.remove(i);
                        let _ = self.store.save();
                        self.rescan();
                    }
                }

                SettingsPage::PlayerConfig => {
                    if ui.small_button("← Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Player Settings").size(20.0).color(Color32::WHITE).strong());
                    ui.add_space(10.0);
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
                    if ui.add(egui::Slider::new(&mut b, 0.0..=100.0).text("Volume boost %")).changed() {
                        self.store.settings.volume_boost_pct = b as u32;
                        let _ = self.store.save();
                    }
                }

                SettingsPage::About => {
                    if ui.small_button("← Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Rust Phoenix MediaPlayer").size(20.0).color(Color32::WHITE).strong());
                    ui.label(RichText::new("Built with Rust, egui, and Android NativeActivity.").color(TEXT_MUTED));
                }
            }
        });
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
        let insets = (self.bridge.get_insets)(ppp);

        // Top Bar padded below notch / status bar
        let top_frame = egui::Frame::new()
            .fill(TOP_BG)
            .inner_margin(egui::Margin {
                left: insets.left as i8,
                right: insets.right as i8,
                top: insets.top as i8,
                bottom: 0,
            });
        egui::Panel::top("header").frame(top_frame).show_inside(ui, |ui| {
            self.top_header(ui);
        });

        // Bottom 4-Tab Bar (Home, Player, Files, Settings) padded above gesture bar
        let bottom_frame = egui::Frame::new()
            .fill(TOP_BG)
            .inner_margin(egui::Margin {
                left: 12,
                right: 12,
                top: 8,
                bottom: (8.0 + insets.bottom) as i8,
            });
        egui::Panel::bottom("nav").frame(bottom_frame).show_inside(ui, |ui| {
            let tab_w = (ui.available_width() - 24.0) / 4.0;
            ui.horizontal(|ui| {
                for (t, icon, label) in [
                    (Tab::Home, "⌂", "Home"),
                    (Tab::Player, "▶", "Player"),
                    (Tab::Files, "📁", "Files"),
                    (Tab::Settings, "⚙", "Settings"),
                ] {
                    let on = self.tab == t;
                    let col = if on { ACCENT } else { TEXT_MUTED };
                    ui.vertical(|ui| {
                        ui.set_width(tab_w);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("{icon}\n{label}")).size(12.0).color(col),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            self.tab = t;
                        }
                    });
                }
            });
        });

        // Main Content Area
        let main_frame = egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin {
                left: (14.0 + insets.left) as i8,
                right: (14.0 + insets.right) as i8,
                top: 10,
                bottom: 10,
            });
        egui::CentralPanel::default().frame(main_frame).show_inside(ui, |ui| match self.tab {
            Tab::Home => self.home_screen(ui),
            Tab::Player => self.player_screen(ui),
            Tab::Files => self.files_screen(ui),
            Tab::Settings => self.settings_screen(ui),
        });
    }
}
