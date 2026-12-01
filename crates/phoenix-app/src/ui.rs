use crate::PlatformBridge;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use phoenix_core::{library, store::Store};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

const BG: Color32 = Color32::from_rgb(10, 13, 22);
const TOP_BG: Color32 = Color32::from_rgb(13, 17, 28);
const CARD: Color32 = Color32::from_rgb(20, 26, 40);
const CARD_ALT: Color32 = Color32::from_rgb(27, 34, 52);
const ACCENT: Color32 = Color32::from_rgb(82, 139, 255);
const PILL_RED: Color32 = Color32::from_rgb(220, 75, 95);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 152, 175);
const GREEN: Color32 = Color32::from_rgb(52, 199, 89);
const YELLOW: Color32 = Color32::from_rgb(255, 190, 60);

pub fn data_file() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".phoenix")
        .join("phoenix.json")
}

#[derive(Clone, Copy, PartialEq)]
enum BannerKind {
    Info,
    Done,
    Warn,
    Err,
}

#[derive(Clone)]
struct BannerToast {
    kind: BannerKind,
    title: String,
    message: String,
    created: Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum VectorIcon {
    Home,
    Play,
    Pause,
    Folder,
    Gear,
    Close,
    Info,
    Storage,
    Stats,
    Subtitles,
    Trash,
}

fn draw_vector_icon(painter: &egui::Painter, rect: Rect, icon: VectorIcon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.36;
    let stroke = Stroke::new(1.8, color);

    match icon {
        VectorIcon::Home => {
            painter.line_segment([Pos2::new(c.x - r, c.y - r * 0.1), Pos2::new(c.x, c.y - r)], stroke);
            painter.line_segment([Pos2::new(c.x, c.y - r), Pos2::new(c.x + r, c.y - r * 0.1)], stroke);
            let body = Rect::from_min_max(
                Pos2::new(c.x - r * 0.68, c.y - r * 0.15),
                Pos2::new(c.x + r * 0.68, c.y + r * 0.85),
            );
            painter.rect_stroke(body, 2.0, stroke, egui::StrokeKind::Middle);
        }
        VectorIcon::Play => {
            let pts = vec![
                Pos2::new(c.x - r * 0.55, c.y - r * 0.8),
                Pos2::new(c.x + r * 0.85, c.y),
                Pos2::new(c.x - r * 0.55, c.y + r * 0.8),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Pause => {
            let bar_w = r * 0.35;
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(c.x - r * 0.6, c.y - r * 0.75), Pos2::new(c.x - r * 0.6 + bar_w, c.y + r * 0.75)),
                1.5,
                color,
            );
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(c.x + r * 0.25, c.y - r * 0.75), Pos2::new(c.x + r * 0.25 + bar_w, c.y + r * 0.75)),
                1.5,
                color,
            );
        }
        VectorIcon::Folder => {
            let box_r = Rect::from_min_max(
                Pos2::new(c.x - r * 0.9, c.y - r * 0.5),
                Pos2::new(c.x + r * 0.9, c.y + r * 0.75),
            );
            painter.rect_stroke(box_r, 2.5, stroke, egui::StrokeKind::Middle);
            let tab = Rect::from_min_max(
                Pos2::new(c.x - r * 0.9, c.y - r * 0.78),
                Pos2::new(c.x - r * 0.1, c.y - r * 0.5),
            );
            painter.rect_filled(tab, 2.0, color);
        }
        VectorIcon::Gear => {
            painter.circle_stroke(c, r * 0.52, stroke);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p1 = Pos2::new(c.x + ang.cos() * r * 0.62, c.y + ang.sin() * r * 0.62);
                let p2 = Pos2::new(c.x + ang.cos() * r * 0.95, c.y + ang.sin() * r * 0.95);
                painter.line_segment([p1, p2], stroke);
            }
        }
        VectorIcon::Close => {
            painter.line_segment([Pos2::new(c.x - r * 0.65, c.y - r * 0.65), Pos2::new(c.x + r * 0.65, c.y + r * 0.65)], stroke);
            painter.line_segment([Pos2::new(c.x + r * 0.65, c.y - r * 0.65), Pos2::new(c.x - r * 0.65, c.y + r * 0.65)], stroke);
        }
        VectorIcon::Info => {
            painter.circle_stroke(c, r * 0.85, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - r * 0.35), 1.6, color);
            painter.line_segment([Pos2::new(c.x, c.y - r * 0.05), Pos2::new(c.x, c.y + r * 0.45)], stroke);
        }
        VectorIcon::Storage => {
            for offset in [-0.45f32, 0.0, 0.45] {
                let row = Rect::from_min_max(
                    Pos2::new(c.x - r * 0.8, c.y + r * offset - r * 0.18),
                    Pos2::new(c.x + r * 0.8, c.y + r * offset + r * 0.18),
                );
                painter.rect_stroke(row, 2.0, stroke, egui::StrokeKind::Middle);
            }
        }
        VectorIcon::Stats => {
            for (dx, h) in [(-0.55f32, 0.45f32), (0.0, 0.85), (0.55, 0.65)] {
                painter.line_segment(
                    [Pos2::new(c.x + r * dx, c.y + r * 0.7), Pos2::new(c.x + r * dx, c.y + r * (0.7 - h * 1.5))],
                    Stroke::new(2.4, color),
                );
            }
        }
        VectorIcon::Subtitles => {
            let box_r = Rect::from_min_max(
                Pos2::new(c.x - r * 0.9, c.y - r * 0.6),
                Pos2::new(c.x + r * 0.9, c.y + r * 0.6),
            );
            painter.rect_stroke(box_r, 2.5, stroke, egui::StrokeKind::Middle);
            painter.line_segment([Pos2::new(c.x - r * 0.55, c.y + r * 0.2), Pos2::new(c.x + r * 0.55, c.y + r * 0.2)], stroke);
        }
        VectorIcon::Trash => {
            let box_r = Rect::from_min_max(
                Pos2::new(c.x - r * 0.6, c.y - r * 0.45),
                Pos2::new(c.x + r * 0.6, c.y + r * 0.8),
            );
            painter.rect_stroke(box_r, 2.0, stroke, egui::StrokeKind::Middle);
            painter.line_segment([Pos2::new(c.x - r * 0.8, c.y - r * 0.45), Pos2::new(c.x + r * 0.8, c.y - r * 0.45)], stroke);
        }
    }
}

fn icon_widget(ui: &mut egui::Ui, icon: VectorIcon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    draw_vector_icon(ui.painter(), rect, icon, color);
}

#[derive(Clone)]
struct SrtCue {
    start_ms: u64,
    end_ms: u64,
    text: String,
}

fn load_matching_srt(video_path: &Path) -> Vec<SrtCue> {
    let mut candidates = vec![video_path.with_extension("en.srt"), video_path.with_extension("srt")];
    if let (Some(parent), Some(stem)) = (video_path.parent(), video_path.file_stem().and_then(|s| s.to_str())) {
        candidates.push(parent.join(format!("{stem}.en.srt")));
        candidates.push(parent.join(format!("{stem}.srt")));
    }

    let Some(srt_path) = candidates.into_iter().find(|p| p.exists()) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(srt_path) else {
        return Vec::new();
    };

    let parse_ts = |s: &str| -> Option<u64> {
        let s = s.trim().replace(',', ".");
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 3 {
            return None;
        }
        let h: u64 = parts[0].parse().ok()?;
        let m: u64 = parts[1].parse().ok()?;
        let sec_parts: Vec<&str> = parts[2].split('.').collect();
        let sec: u64 = sec_parts[0].parse().ok()?;
        let ms: u64 = sec_parts.get(1).and_then(|x| x.get(..3).unwrap_or(x).parse().ok()).unwrap_or(0);
        Some(h * 3_600_000 + m * 60_000 + sec * 1000 + ms)
    };

    let mut cues = Vec::new();
    for block in raw.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        if let Some(ts_idx) = lines.iter().position(|l| l.contains("-->")) {
            let mut sp = lines[ts_idx].split("-->");
            if let (Some(a), Some(b)) = (sp.next().and_then(parse_ts), sp.next().and_then(parse_ts)) {
                let text = lines[ts_idx + 1..].join("\n");
                if !text.is_empty() {
                    cues.push(SrtCue { start_ms: a, end_ms: b, text });
                }
            }
        }
    }
    cues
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
    SubtitlesConfig,
    WatchStats,
    About,
}

#[derive(PartialEq, Clone, Copy)]
enum SleepTimer {
    Off,
    Min15,
    Min30,
    Min45,
    Min60,
    EndOfEpisode,
}

impl SleepTimer {
    fn label(&self) -> &'static str {
        match self {
            SleepTimer::Off => "Off",
            SleepTimer::Min15 => "15 min",
            SleepTimer::Min30 => "30 min",
            SleepTimer::Min45 => "45 min",
            SleepTimer::Min60 => "60 min",
            SleepTimer::EndOfEpisode => "End of episode",
        }
    }
    fn duration_secs(&self) -> Option<u64> {
        match self {
            SleepTimer::Min15 => Some(15 * 60),
            SleepTimer::Min30 => Some(30 * 60),
            SleepTimer::Min45 => Some(45 * 60),
            SleepTimer::Min60 => Some(60 * 60),
            _ => None,
        }
    }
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
    video_tex: Option<egui::TextureHandle>,
    is_playing: bool,
    play_pos_ms: u64,
    play_dur_ms: u64,
    decoder_label: String,
    playback_speed: f32,
    sub_delay_ms: i64,
    sub_font_size: f32,
    sleep_timer: SleepTimer,
    sleep_started: Option<Instant>,
    srt_cues: Vec<SrtCue>,
    auto_play: bool,
    auto_next: bool,
    low_end_saver: bool,
    folder_input: String,
    last_saved_sec: u64,
    banner: Option<BannerToast>,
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
        if store.settings.folders.is_empty() {
            for default_root in [
                "/storage/emulated/0/.Anime",
                "/storage/emulated/0/.anime",
                "/storage/emulated/0/Movies",
                "/storage/emulated/0/Download",
            ] {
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
            video_tex: None,
            is_playing: false,
            play_pos_ms: 0,
            play_dur_ms: 0,
            decoder_label: "Hardware MediaCodec".into(),
            playback_speed: 1.0,
            sub_delay_ms: 0,
            sub_font_size: 14.0,
            sleep_timer: SleepTimer::Off,
            sleep_started: None,
            srt_cues: Vec::new(),
            auto_play: true,
            auto_next: true,
            low_end_saver: true,
            folder_input: String::from("/storage/emulated/0/"),
            last_saved_sec: 0,
            banner: None,
            bridge,
        }
    }

    fn notify(&mut self, kind: BannerKind, title: &str, message: &str) {
        self.banner = Some(BannerToast {
            kind,
            title: title.to_string(),
            message: message.to_string(),
            created: Instant::now(),
        });
    }

    fn rescan(&mut self) {
        self.episodes = library::scan(&self.store.settings.folders);
        if self.now_playing.is_none() {
            self.now_playing = self.episodes.first().cloned();
        }
        let count = self.episodes.len();
        self.notify(BannerKind::Done, "Library Scanned", &format!("Found {count} videos across active folders."));
    }

    fn start_video(&mut self, ep: library::Episode) {
        let prev_pos = self.store.progress(&ep.path).map(|p| p.pos_ms).unwrap_or(0);
        self.play_pos_ms = prev_pos;
        self.is_playing = true;
        self.srt_cues = load_matching_srt(&ep.path);
        self.now_playing = Some(ep.clone());
        self.tab = Tab::Player;

        let boost = self.store.settings.volume_boost_pct;
        (self.bridge.load_video)(&ep.path, prev_pos, self.playback_speed, boost);
    }

    fn play_adjacent(&mut self, delta: isize) {
        let Some(curr) = &self.now_playing else { return };
        let Some(idx) = self.episodes.iter().position(|e| e.path == curr.path) else { return };
        let next_idx = idx as isize + delta;
        if next_idx >= 0 && (next_idx as usize) < self.episodes.len() {
            let ep = self.episodes[next_idx as usize].clone();
            self.start_video(ep);
        } else {
            self.notify(BannerKind::Info, "End of Queue", "No more episodes in this direction.");
        }
    }

    fn render_banner(&mut self, ui: &mut egui::Ui) {
        let Some(b) = self.banner.clone() else { return };
        if b.created.elapsed().as_secs() >= 4 {
            self.banner = None;
            return;
        }
        let accent = match b.kind {
            BannerKind::Info => ACCENT,
            BannerKind::Done => GREEN,
            BannerKind::Warn => YELLOW,
            BannerKind::Err => PILL_RED,
        };
        egui::Frame::new()
            .fill(CARD_ALT)
            .stroke(Stroke::new(1.0, accent))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (bar_r, _) = ui.allocate_exact_size(Vec2::new(4.0, 30.0), Sense::hover());
                    ui.painter().rect_filled(bar_r, 2.0, accent);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&b.title).size(13.0).color(accent).strong());
                        ui.label(RichText::new(&b.message).size(12.0).color(Color32::WHITE));
                    });
                });
            });
        ui.add_space(8.0);
    }

    fn top_header(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(TOP_BG)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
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
                        let (btn_rect, btn_resp) = ui.allocate_exact_size(Vec2::new(34.0, 32.0), Sense::click());
                        ui.painter().rect_filled(btn_rect, 10.0, CARD_ALT);
                        let ic = if self.tab == Tab::Settings {
                            VectorIcon::Close
                        } else {
                            VectorIcon::Gear
                        };
                        draw_vector_icon(ui.painter(), btn_rect, ic, Color32::WHITE);
                        if btn_resp.clicked() {
                            if self.tab == Tab::Settings {
                                self.tab = Tab::Home;
                                self.settings_page = SettingsPage::Menu;
                            } else {
                                self.tab = Tab::Settings;
                                self.settings_page = SettingsPage::Menu;
                            }
                        }

                        ui.add_space(6.0);
                        egui::Frame::new()
                            .fill(Color32::from_rgb(38, 22, 34))
                            .stroke(Stroke::new(1.0, PILL_RED))
                            .corner_radius(14.0)
                            .inner_margin(egui::Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("Lite Rust")
                                        .size(11.0)
                                        .color(Color32::from_rgb(255, 130, 145))
                                        .strong(),
                                );
                            });
                    });
                });
            });
    }

    fn home_screen(&mut self, ui: &mut egui::Ui) {
        if let Some(series_name) = self.selected_series.clone() {
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new("Back").fill(CARD_ALT).corner_radius(10.0))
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
                        egui::Button::new(RichText::new("Resume / Play S01E01").size(15.0).color(Color32::WHITE).strong())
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
                                        .add(egui::Button::new("Play").fill(ACCENT).corner_radius(10.0))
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

        egui::ScrollArea::vertical().show(ui, |ui| {
            self.render_banner(ui);

            ui.label(RichText::new("STREAMING FOCUS").size(11.0).color(ACCENT).strong());
            ui.label(RichText::new("Welcome back to Phoenix").size(22.0).color(Color32::WHITE).strong());
            ui.add_space(10.0);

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
                                .frame(egui::Frame::NONE)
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
                                    ui.label(RichText::new("Hardware Chip").size(10.0).color(GREEN).strong());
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
                                egui::Button::new(RichText::new("Resume Playback").size(14.0).color(Color32::WHITE).strong())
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
                            RichText::new("Grant All Files Access or open Folders to scan your videos.")
                                .size(13.0)
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Grant Permission").color(Color32::WHITE))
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

            ui.horizontal(|ui| {
                icon_widget(ui, VectorIcon::Folder, 18.0, ACCENT);
                ui.label(RichText::new("Library & Playlists").size(17.0).color(Color32::WHITE).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Rescan").size(12.0).color(Color32::WHITE))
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
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(28, 38, 62))
                                    .corner_radius(10.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.set_min_height(52.0);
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
        // Sleep timer check
        if let (Some(limit), Some(started)) = (self.sleep_timer.duration_secs(), self.sleep_started) {
            if started.elapsed().as_secs() >= limit && self.is_playing {
                (self.bridge.pause_video)();
                self.is_playing = false;
                self.sleep_timer = SleepTimer::Off;
                self.sleep_started = None;
                self.notify(BannerKind::Info, "Sleep Timer", "Playback paused by sleep timer.");
            }
        }

        if let Some(frame) = (self.bridge.poll_frame)() {
            let was_playing = self.is_playing;
            self.play_pos_ms = frame.pos_ms;
            self.play_dur_ms = frame.dur_ms;
            self.is_playing = frame.is_playing;
            if !frame.decoder_name.is_empty() {
                self.decoder_label = frame.decoder_name;
            }

            // Detect episode completion for Auto Next or End-of-episode Sleep Timer
            if was_playing && !self.is_playing && self.play_dur_ms > 2000 && self.play_pos_ms + 800 >= self.play_dur_ms {
                if self.sleep_timer == SleepTimer::EndOfEpisode {
                    self.sleep_timer = SleepTimer::Off;
                    self.notify(BannerKind::Info, "Sleep Timer", "Stopped at end of episode.");
                } else if self.auto_next {
                    self.play_adjacent(1);
                }
            }

            if frame.width > 0 && frame.height > 0 && frame.rgba.len() == frame.width * frame.height * 4 {
                let img = egui::ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
                match &mut self.video_tex {
                    Some(tex) => tex.set(img, egui::TextureOptions::LINEAR),
                    None => {
                        self.video_tex = Some(ui.ctx().load_texture(
                            "phoenix_video_frame",
                            img,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                }
            }

            let sec = self.play_pos_ms / 5000;
            if sec > self.last_saved_sec {
                self.last_saved_sec = sec;
                if let Some(ref ep) = self.now_playing {
                    self.store.record(&ep.path, self.play_pos_ms, self.play_dur_ms, 1_700_000_000 + sec);
                    let _ = self.store.save();
                }
            }
        }

        // Low-end battery/CPU optimization: repaint only during active playback
        if self.is_playing {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(90));
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            self.render_banner(ui);

            ui.horizontal(|ui| {
                if ui
                    .add_sized(
                        [110.0, 32.0],
                        egui::Button::new(RichText::new("Open Files").color(Color32::WHITE).strong())
                            .fill(ACCENT)
                            .corner_radius(10.0),
                    )
                    .clicked()
                {
                    self.tab = Tab::Files;
                }
                ui.add_space(6.0);
                // Sleep timer selector pill (Astra v2.21.0)
                let next_sleep = match self.sleep_timer {
                    SleepTimer::Off => SleepTimer::Min15,
                    SleepTimer::Min15 => SleepTimer::Min30,
                    SleepTimer::Min30 => SleepTimer::Min45,
                    SleepTimer::Min45 => SleepTimer::Min60,
                    SleepTimer::Min60 => SleepTimer::EndOfEpisode,
                    SleepTimer::EndOfEpisode => SleepTimer::Off,
                };
                if ui
                    .add_sized(
                        [135.0, 32.0],
                        egui::Button::new(RichText::new(format!("Sleep: {}", self.sleep_timer.label())).size(12.0).color(Color32::WHITE))
                            .fill(CARD)
                            .stroke(Stroke::new(1.0, CARD_ALT))
                            .corner_radius(10.0),
                    )
                    .clicked()
                {
                    self.sleep_timer = next_sleep;
                    self.sleep_started = if next_sleep == SleepTimer::Off { None } else { Some(Instant::now()) };
                }
            });

            ui.add_space(10.0);

            // In-App Video Player Canvas
            let video_w = ui.available_width();
            let video_h = (video_w * 9.0 / 16.0).max(195.0);
            let (vrect, vresp) = ui.allocate_exact_size(Vec2::new(video_w, video_h), Sense::click());
            ui.painter().rect_filled(vrect, 14.0, Color32::BLACK);

            if let Some(ref tex) = self.video_tex {
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                ui.painter().image(tex.id(), vrect, uv, Color32::WHITE);
            } else {
                draw_vector_icon(ui.painter(), vrect, VectorIcon::Play, ACCENT);
            }

            // Subtitle overlay adjusted by sub_delay_ms
            let effective_pos = (self.play_pos_ms as i64 + self.sub_delay_ms).max(0) as u64;
            if let Some(cue) = self
                .srt_cues
                .iter()
                .find(|c| effective_pos >= c.start_ms && effective_pos <= c.end_ms)
            {
                let sub_rect = Rect::from_min_max(
                    Pos2::new(vrect.min.x + 10.0, vrect.max.y - 44.0),
                    Pos2::new(vrect.max.x - 10.0, vrect.max.y - 8.0),
                );
                ui.painter().rect_filled(sub_rect, 6.0, Color32::from_rgba_unmultiplied(0, 0, 0, 190));
                ui.painter().text(
                    sub_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &cue.text,
                    egui::FontId::proportional(self.sub_font_size),
                    Color32::WHITE,
                );
            }

            if vresp.clicked() && self.now_playing.is_some() {
                (self.bridge.toggle_play)();
                self.is_playing = !self.is_playing;
            }

            ui.add_space(10.0);

            // Scrubber + Playback Controls Card
            egui::Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, CARD_ALT))
                .corner_radius(14.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(ep) = self.now_playing.clone() {
                        let title = ep.path.file_stem().and_then(|s| s.to_str()).unwrap_or(&ep.series);
                        ui.label(RichText::new(title).size(15.0).color(Color32::WHITE).strong());
                        ui.label(RichText::new(&self.decoder_label).size(11.0).color(GREEN));
                        ui.add_space(6.0);

                        let max_ms = self.play_dur_ms.max(1) as f64;
                        let mut slider_ms = self.play_pos_ms as f64;
                        if ui.add(egui::Slider::new(&mut slider_ms, 0.0..=max_ms).show_value(false)).changed() {
                            self.play_pos_ms = slider_ms as u64;
                            (self.bridge.seek_to)(self.play_pos_ms);
                        }

                        ui.horizontal(|ui| {
                            ui.label(RichText::new(fmt(self.play_pos_ms)).size(12.0).color(TEXT_MUTED));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(fmt(self.play_dur_ms)).size(12.0).color(TEXT_MUTED));
                            });
                        });

                        ui.add_space(8.0);

                        // Transport Controls: Prev | -10s | Play/Pause | +10s | Next
                        ui.horizontal(|ui| {
                            if ui.add_sized([44.0, 36.0], egui::Button::new("Prev").fill(CARD_ALT).corner_radius(8.0)).clicked() {
                                self.play_adjacent(-1);
                            }
                            if ui.add_sized([50.0, 36.0], egui::Button::new("-10s").fill(CARD_ALT).corner_radius(8.0)).clicked() {
                                (self.bridge.seek_to)(self.play_pos_ms.saturating_sub(10_000));
                            }
                            let main_lbl = if self.is_playing { "Pause" } else { "Play" };
                            if ui
                                .add_sized(
                                    [86.0, 36.0],
                                    egui::Button::new(RichText::new(main_lbl).color(Color32::WHITE).strong())
                                        .fill(ACCENT)
                                        .corner_radius(8.0),
                                )
                                .clicked()
                            {
                                if self.play_dur_ms == 0 {
                                    self.start_video(ep);
                                } else {
                                    (self.bridge.toggle_play)();
                                    self.is_playing = !self.is_playing;
                                }
                            }
                            if ui.add_sized([50.0, 36.0], egui::Button::new("+10s").fill(CARD_ALT).corner_radius(8.0)).clicked() {
                                (self.bridge.seek_to)((self.play_pos_ms + 10_000).min(self.play_dur_ms));
                            }
                            if ui.add_sized([44.0, 36.0], egui::Button::new("Next").fill(CARD_ALT).corner_radius(8.0)).clicked() {
                                self.play_adjacent(1);
                            }
                        });

                        ui.add_space(10.0);

                        // Astra v2.15/v2.19 Speed & Volume Boost Sliders
                        if ui
                            .add(egui::Slider::new(&mut self.playback_speed, 0.25..=3.0).text("Speed (x)"))
                            .changed()
                        {
                            (self.bridge.set_speed)(self.playback_speed);
                        }
                        let mut boost_f = self.store.settings.volume_boost_pct as f32;
                        if ui
                            .add(egui::Slider::new(&mut boost_f, 0.0..=100.0).text("Volume Boost %"))
                            .changed()
                        {
                            self.store.settings.volume_boost_pct = boost_f as u32;
                            (self.bridge.set_boost)(self.store.settings.volume_boost_pct);
                            let _ = self.store.save();
                        }
                    } else {
                        ui.label(RichText::new("Select any video from Home or Files to play here.").color(TEXT_MUTED));
                    }
                });

            ui.add_space(10.0);

            egui::Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, CARD_ALT))
                .corner_radius(14.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.auto_play, RichText::new("Auto Play").color(Color32::WHITE));
                        ui.add_space(16.0);
                        ui.checkbox(&mut self.auto_next, RichText::new("Auto Next").color(Color32::WHITE));
                    });
                });

            ui.add_space(12.0);
            ui.label(RichText::new("Playlist Queue").size(16.0).color(Color32::WHITE).strong());
            ui.add_space(6.0);

            for ep in self.episodes.clone().into_iter().take(20) {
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
                                if ui.add(egui::Button::new("Play").fill(ACCENT).corner_radius(8.0)).clicked() {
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

        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [82.0, 34.0],
                    egui::Button::new(RichText::new("Back").color(Color32::WHITE))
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
                    egui::Button::new(RichText::new("Set Default Root").color(Color32::WHITE).strong())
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
            egui::Frame::new()
                .fill(CARD)
                .corner_radius(14.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Permission required to read folders").color(Color32::WHITE).strong());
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
                            icon_widget(ui, VectorIcon::Folder, 22.0, ACCENT);
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(d_name).size(15.0).color(Color32::WHITE).strong());
                                ui.label(RichText::new(format!("{sub_count} items")).size(12.0).color(TEXT_MUTED));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Open").clicked() {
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
                            icon_widget(ui, VectorIcon::Play, 20.0, GREEN);
                            ui.add_space(6.0);
                            ui.label(RichText::new(f_name).size(14.0).color(Color32::WHITE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add(egui::Button::new("Play").fill(ACCENT).corner_radius(8.0))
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
                    // Astra v2.20.0 Top Profile Card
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
                                    ui.label(RichText::new("v0.1.0 • Low-End Optimized Rust Engine").size(12.0).color(TEXT_MUTED));
                                });
                            });
                        });

                    ui.add_space(14.0);

                    // Astra v2.20.0 Single Rounded Menu Card
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, CARD_ALT))
                        .corner_radius(18.0)
                        .inner_margin(14.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let rows = [
                                (VectorIcon::Play, "Player", "Seek step, decoder, speed, low-RAM mode", SettingsPage::PlayerConfig),
                                (VectorIcon::Subtitles, "Subtitles", "Subtitle delay, font size, .srt auto-load", SettingsPage::SubtitlesConfig),
                                (VectorIcon::Storage, "Storage", "Scan folders, permissions, library roots", SettingsPage::Storage),
                                (VectorIcon::Stats, "Watch stats", "Total watched videos, library size", SettingsPage::WatchStats),
                                (VectorIcon::Info, "App info", "Version, updates, Rust engine info", SettingsPage::About),
                            ];
                            for (icon, title, sub, target) in rows {
                                ui.horizontal(|ui| {
                                    egui::Frame::new()
                                        .fill(CARD_ALT)
                                        .corner_radius(12.0)
                                        .inner_margin(10.0)
                                        .show(ui, |ui| {
                                            icon_widget(ui, icon, 18.0, Color32::WHITE);
                                        });
                                    ui.add_space(10.0);
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(title).size(15.0).color(Color32::WHITE).strong());
                                        ui.label(RichText::new(sub).size(12.0).color(TEXT_MUTED));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("Open").clicked() {
                                            self.settings_page = target;
                                        }
                                    });
                                });
                                ui.add_space(10.0);
                            }
                        });
                }

                SettingsPage::Storage => {
                    if ui.small_button("Back to Settings").clicked() {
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
                            if ui.small_button("Remove").clicked() {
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
                    if ui.small_button("Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Player & Low-End Performance").size(20.0).color(Color32::WHITE).strong());
                    ui.add_space(10.0);
                    ui.checkbox(&mut self.low_end_saver, RichText::new("Low-RAM Battery Saver Mode (360p preview buffer)").color(Color32::WHITE));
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
                        (self.bridge.set_boost)(self.store.settings.volume_boost_pct);
                        let _ = self.store.save();
                    }
                }

                SettingsPage::SubtitlesConfig => {
                    if ui.small_button("Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Subtitle Appearance & Sync").size(20.0).color(Color32::WHITE).strong());
                    ui.add_space(10.0);
                    let mut delay_sec = self.sub_delay_ms as f32 / 1000.0;
                    if ui.add(egui::Slider::new(&mut delay_sec, -5.0..=5.0).text("Subtitle delay (s)")).changed() {
                        self.sub_delay_ms = (delay_sec * 1000.0) as i64;
                    }
                    ui.add_space(8.0);
                    ui.add(egui::Slider::new(&mut self.sub_font_size, 11.0..=22.0).text("Subtitle size"));
                }

                SettingsPage::WatchStats => {
                    if ui.small_button("Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Watch Stats").size(20.0).color(Color32::WHITE).strong());
                    ui.add_space(10.0);
                    let total_watched_ms: u64 = self.store.history.values().map(|p| p.pos_ms).sum();
                    ui.label(RichText::new(format!("Total Watch Time: {}", fmt(total_watched_ms))).size(16.0).color(ACCENT).strong());
                    ui.label(RichText::new(format!("Tracked Videos: {}", self.store.history.len())).color(Color32::WHITE));
                    ui.label(RichText::new(format!("Indexed Library Videos: {}", self.episodes.len())).color(TEXT_MUTED));
                }

                SettingsPage::About => {
                    if ui.small_button("Back to Settings").clicked() {
                        self.settings_page = SettingsPage::Menu;
                    }
                    ui.add_space(10.0);
                    ui.label(RichText::new("Rust Phoenix MediaPlayer").size(20.0).color(Color32::WHITE).strong());
                    ui.label(RichText::new("Ported from Astra Player v2.23.0 into pure Rust for ultra-low RAM and fast startup on low-end Android phones.").color(TEXT_MUTED));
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

        let top_frame = egui::Frame::new()
            .fill(TOP_BG)
            .inner_margin(egui::Margin {
                left: insets.left as i8,
                right: insets.right as i8,
                top: insets.top as i8,
                bottom: 0,
            });
        egui::Panel::top("header").frame(top_frame).show(ui, |ui| {
            self.top_header(ui);
        });

        let bottom_frame = egui::Frame::new()
            .fill(TOP_BG)
            .inner_margin(egui::Margin {
                left: 12,
                right: 12,
                top: 8,
                bottom: (8.0 + insets.bottom) as i8,
            });
        egui::Panel::bottom("nav").frame(bottom_frame).show(ui, |ui| {
            let tab_w = (ui.available_width() - 24.0) / 4.0;
            ui.horizontal(|ui| {
                for (t, icon, label) in [
                    (Tab::Home, VectorIcon::Home, "Home"),
                    (Tab::Player, VectorIcon::Play, "Player"),
                    (Tab::Files, VectorIcon::Folder, "Files"),
                    (Tab::Settings, VectorIcon::Gear, "Settings"),
                ] {
                    let on = self.tab == t;
                    let col = if on { ACCENT } else { TEXT_MUTED };
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tab_w, 42.0), Sense::click());
                    let icon_rect = Rect::from_center_size(
                        Pos2::new(rect.center().x, rect.min.y + 13.0),
                        Vec2::splat(20.0),
                    );
                    draw_vector_icon(ui.painter(), icon_rect, icon, col);
                    ui.painter().text(
                        Pos2::new(rect.center().x, rect.max.y - 8.0),
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::proportional(11.5),
                        col,
                    );
                    if resp.clicked() {
                        self.tab = t;
                    }
                }
            });
        });

        let main_frame = egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin {
                left: (14.0 + insets.left) as i8,
                right: (14.0 + insets.right) as i8,
                top: 10,
                bottom: 10,
            });
        egui::CentralPanel::default().frame(main_frame).show(ui, |ui| match self.tab {
            Tab::Home => self.home_screen(ui),
            Tab::Player => self.player_screen(ui),
            Tab::Files => self.files_screen(ui),
            Tab::Settings => self.settings_screen(ui),
        });
    }
}
