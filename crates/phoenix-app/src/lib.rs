//! Rust Phoenix MediaPlayer: the app. One code base for Android (native activity) and desktop.
mod ui;

use eframe::egui;

pub fn options() -> eframe::NativeOptions {
    eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 860.0]).with_title("Phoenix"), ..Default::default() }
}

#[cfg(not(target_os = "android"))]
pub fn run() -> eframe::Result<()> {
    eframe::run_native("Phoenix", options(), Box::new(|cc| Ok(Box::new(ui::App::new(cc, ui::data_file())))))
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    use eframe::Renderer;
    let path = app.internal_data_path().map(|p| p.join("phoenix.json")).unwrap_or_else(|| "phoenix.json".into());
    let mut o = options();
    o.android_app = Some(app);
    o.renderer = Renderer::Glow;
    let _ = eframe::run_native("Phoenix", o, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, path)))));
}
