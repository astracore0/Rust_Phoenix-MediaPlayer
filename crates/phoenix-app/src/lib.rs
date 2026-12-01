//! Rust Phoenix MediaPlayer: the app. One code base for Android (native activity) and desktop.
mod ui;
use eframe::egui;

#[derive(Clone, Copy, Debug, Default)]
pub struct SafeInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

pub fn options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 860.0])
            .with_title("Phoenix"),
        ..Default::default()
    }
}

#[cfg(not(target_os = "android"))]
pub fn run() -> eframe::Result<()> {
    eframe::run_native(
        "Phoenix",
        options(),
        Box::new(|cc| Ok(Box::new(ui::App::new(cc, ui::data_file(), None, None)))),
    )
}

#[cfg(target_os = "android")]
pub fn request_android_storage_permission(app: &android_activity::AndroidApp) {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;

    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let Ok(vm) = vm else { return };
    let Ok(mut env) = vm.attach_current_thread() else { return };
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    // Build String[] permissions = { READ_MEDIA_VIDEO, READ_EXTERNAL_STORAGE }
    let Ok(str_cls) = env.find_class("java/lang/String") else { return };
    let Ok(p1) = env.new_string("android.permission.READ_MEDIA_VIDEO") else { return };
    let Ok(p2) = env.new_string("android.permission.READ_EXTERNAL_STORAGE") else { return };
    let Ok(arr) = env.new_object_array(2, str_cls, JObject::null()) else { return };
    let _ = env.set_object_array_element(&arr, 0, p1);
    let _ = env.set_object_array_element(&arr, 1, p2);

    // Call Activity.requestPermissions(permissions, 1001) on API 23+
    let _ = env.call_method(
        &activity,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[JValue::Object(&arr), JValue::Int(1001)],
    );
}

#[cfg(target_os = "android")]
pub fn android_insets(app: &android_activity::AndroidApp, ppp: f32) -> SafeInsets {
    let rect = app.content_rect();
    let Some(win) = app.native_window() else {
        return SafeInsets { top: 34.0, bottom: 24.0, left: 0.0, right: 0.0 };
    };
    let scale = if ppp > 0.0 { ppp } else { 2.75 };
    let win_w = win.width() as f32;
    let win_h = win.height() as f32;

    let top = (rect.top as f32 / scale).max(28.0);
    let bottom = if rect.bottom > 0 && (win_h - rect.bottom as f32) > 0.0 {
        ((win_h - rect.bottom as f32) / scale).max(18.0)
    } else {
        22.0
    };
    let left = (rect.left as f32 / scale).max(0.0);
    let right = if rect.right > 0 && (win_w - rect.right as f32) > 0.0 {
        (win_w - rect.right as f32) / scale
    } else {
        0.0
    };
    SafeInsets { top, bottom, left, right }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    use eframe::Renderer;
    request_android_storage_permission(&app);

    let path = app
        .internal_data_path()
        .map(|p| p.join("phoenix.json"))
        .unwrap_or_else(|| "phoenix.json".into());

    let app_for_perm = app.clone();
    let app_for_insets = app.clone();

    let mut o = options();
    o.android_app = Some(app);
    o.renderer = Renderer::Glow;

    let _ = eframe::run_native(
        "Phoenix",
        o,
        Box::new(move |cc| {
            let perm_cb: Box<dyn Fn()> = Box::new(move || {
                request_android_storage_permission(&app_for_perm);
            });
            let inset_cb: Box<dyn Fn(f32) -> SafeInsets> = Box::new(move |ppp| {
                android_insets(&app_for_insets, ppp)
            });
            Ok(Box::new(ui::App::new(cc, path, Some(perm_cb), Some(inset_cb))))
        }),
    );
}
