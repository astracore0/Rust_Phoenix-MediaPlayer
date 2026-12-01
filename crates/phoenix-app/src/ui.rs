use eframe::egui::{self, Color32, RichText};
use phoenix_core::{library, store::Store};
use std::path::PathBuf;

const BG: Color32 = Color32::from_rgb(9, 12, 18);
const CARD: Color32 = Color32::from_rgb(19, 24, 35);
const ACCENT: Color32 = Color32::from_rgb(77, 141, 255);

pub fn data_file() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".phoenix").join("phoenix.json")
}

#[derive(PartialEq)]
enum Tab { Home, Library, Settings }

pub struct App {
    store: Store,
    tab: Tab,
    episodes: Vec<library::Episode>,
    folder_input: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, path: PathBuf) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG; v.window_fill = CARD; v.selection.bg_fill = ACCENT;
        v.widgets.noninteractive.bg_fill = CARD;
        cc.egui_ctx.set_visuals(v);
        let store = Store::open(path);
        let episodes = library::scan(&store.settings.folders);
        Self { store, tab: Tab::Home, episodes, folder_input: String::new() }
    }

    fn rescan(&mut self) { self.episodes = library::scan(&self.store.settings.folders); }

    fn home(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.label(RichText::new("PHOENIX").size(13.0).color(ACCENT).strong());
        ui.label(RichText::new("Welcome back").size(26.0).strong());
        ui.add_space(12.0);
        egui::Frame::new().fill(CARD).corner_radius(18.0).inner_margin(16.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            match self.store.continue_watching() {
                Some((p, pr)) => {
                    let e = library::parse(&p);
                    ui.label(RichText::new("CONTINUE WATCHING").size(11.0).color(ACCENT).strong());
                    ui.label(RichText::new(&e.series).size(20.0).strong());
                    if let Some(n) = e.number { ui.label(format!("Episode {n}")); }
                    ui.add(egui::ProgressBar::new(pr.fraction()).desired_height(6.0));
                    let _ = ui.button(format!("Resume  {}", fmt(pr.pos_ms)));
                }
                None => { ui.label(RichText::new("Nothing in progress").size(18.0).strong()); ui.label("Add a folder in Settings to start."); }
            }
        });
        ui.add_space(14.0);
        ui.label(RichText::new(format!("{} videos in your library", self.episodes.len())).weak());
    }

    fn library(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.label(RichText::new("Library").size(24.0).strong());
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show_rows(ui, 52.0, self.episodes.len(), |ui, range| {
            for e in &self.episodes[range] {
                egui::Frame::new().fill(CARD).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&e.series).strong());
                    let sub = match (e.season, e.number) { (Some(s), Some(n)) => format!("Season {s} · Episode {n}"), (None, Some(n)) => format!("Episode {n}"), _ => "Video".into() };
                    ui.label(RichText::new(sub).small().weak());
                });
                ui.add_space(4.0);
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.label(RichText::new("Settings").size(24.0).strong());
        ui.add_space(8.0);
        ui.label(RichText::new("Folders").strong());
        let mut remove = None;
        for (i, f) in self.store.settings.folders.iter().enumerate() {
            ui.horizontal(|ui| { ui.label(f.display().to_string()); if ui.small_button("✕").clicked() { remove = Some(i); } });
        }
        if let Some(i) = remove { self.store.settings.folders.remove(i); let _ = self.store.save(); self.rescan(); }
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.folder_input);
            if ui.button("Add").clicked() && !self.folder_input.trim().is_empty() {
                self.store.settings.folders.push(PathBuf::from(self.folder_input.trim()));
                self.folder_input.clear(); let _ = self.store.save(); self.rescan();
            }
        });
        ui.add_space(12.0);
        ui.label(RichText::new("Decoder").strong());
        ui.horizontal(|ui| {
            for (k, name) in [("auto", "Auto"), ("hw", "Hardware"), ("sw", "Software")] {
                if ui.selectable_label(self.store.settings.decoder == k, name).clicked() { self.store.settings.decoder = k.into(); let _ = self.store.save(); }
            }
        });
        ui.add_space(8.0);
        let mut b = self.store.settings.volume_boost_pct as f32;
        if ui.add(egui::Slider::new(&mut b, 0.0..=100.0).text("Volume boost %")).changed() { self.store.settings.volume_boost_pct = b as u32; let _ = self.store.save(); }
    }
}

fn fmt(ms: u64) -> String { let s = ms / 1000; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) } }

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
        egui::Panel::bottom("nav").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                for (t, n) in [(Tab::Home, "Home"), (Tab::Library, "Library"), (Tab::Settings, "Settings")] {
                    let on = self.tab == t;
                    if ui.selectable_label(on, RichText::new(n).size(16.0)).clicked() { self.tab = t; }
                }
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(16.0)).show_inside(ui, |ui| match self.tab {
            Tab::Home => self.home(ui),
            Tab::Library => self.library(ui),
            Tab::Settings => self.settings(ui),
        });
    }
}
