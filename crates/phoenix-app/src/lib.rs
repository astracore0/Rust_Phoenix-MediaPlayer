//! Rust Phoenix MediaPlayer: Android NativeActivity & Desktop app.
mod ui;
use eframe::egui;

#[derive(Clone, Copy, Debug, Default)]
pub struct SafeInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Clone)]
pub struct PlatformBridge {
    pub request_perm: std::sync::Arc<dyn Fn() + Send + Sync>,
    pub open_all_files: std::sync::Arc<dyn Fn() + Send + Sync>,
    pub play_external: std::sync::Arc<dyn Fn(&std::path::Path) + Send + Sync>,
    pub get_insets: std::sync::Arc<dyn Fn(f32) -> SafeInsets + Send + Sync>,
}

impl Default for PlatformBridge {
    fn default() -> Self {
        Self {
            request_perm: std::sync::Arc::new(|| {}),
            open_all_files: std::sync::Arc::new(|| {}),
            play_external: std::sync::Arc::new(|_| {}),
            get_insets: std::sync::Arc::new(|_| SafeInsets::default()),
        }
    }
}

pub fn options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 860.0])
            .with_title("Phoenix Player"),
        ..Default::default()
    }
}

#[cfg(not(target_os = "android"))]
pub fn run() -> eframe::Result<()> {
    eframe::run_native(
        "Phoenix Player",
        options(),
        Box::new(|cc| Ok(Box::new(ui::App::new(cc, ui::data_file(), PlatformBridge::default())))),
    )
}

#[cfg(target_os = "android")]
pub fn request_android_storage_permission(app: &android_activity::AndroidApp) {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;

    let Ok(vm) = (unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }) else { return };
    let Ok(mut env) = vm.attach_current_thread() else { return };
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    let Ok(str_cls) = env.find_class("java/lang/String") else { return };
    let Ok(p1) = env.new_string("android.permission.READ_MEDIA_VIDEO") else { return };
    let Ok(p2) = env.new_string("android.permission.READ_EXTERNAL_STORAGE") else { return };
    let Ok(arr) = env.new_object_array(2, str_cls, JObject::null()) else { return };
    let _ = env.set_object_array_element(&arr, 0, p1);
    let _ = env.set_object_array_element(&arr, 1, p2);

    let _ = env.call_method(
        &activity,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[JValue::Object(&arr), JValue::Int(1001)],
    );
}

#[cfg(target_os = "android")]
pub fn open_all_files_settings(app: &android_activity::AndroidApp) {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;

    let Ok(vm) = (unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }) else { return };
    let Ok(mut env) = vm.attach_current_thread() else { return };
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    let Ok(intent_cls) = env.find_class("android/content/Intent") else { return };
    let Ok(uri_cls) = env.find_class("android/net/Uri") else { return };
    let Ok(action) = env.new_string("android.settings.MANAGE_APP_ALL_FILES_ACCESS_PERMISSION") else { return };
    let Ok(pkg_uri_str) = env.new_string("package:com.astracore.phoenix") else { return };

    let Ok(uri_val) = env.call_static_method(
        uri_cls,
        "parse",
        "(Ljava/lang/String;)Landroid/net/Uri;",
        &[JValue::Object(&pkg_uri_str)],
    ) else { return };
    let Ok(uri_obj) = uri_val.l() else { return };

    let Ok(intent) = env.new_object(
        intent_cls,
        "(Ljava/lang/String;Landroid/net/Uri;)V",
        &[JValue::Object(&action), JValue::Object(&uri_obj)],
    ) else { return };

    let _ = env.call_method(
        &activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&intent)],
    );
}

#[cfg(target_os = "android")]
pub fn launch_android_video(app: &android_activity::AndroidApp, path: &std::path::Path) {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;

    let Ok(vm) = (unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }) else { return };
    let Ok(mut env) = vm.attach_current_thread() else { return };
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    // Allow file:// URI exposure across intents on modern Android
    if let Ok(sb_cls) = env.find_class("android/os/StrictMode") {
        let _ = env.call_static_method(sb_cls, "disableDeathOnFileUriExposure", "()V", &[]);
    }

    let Ok(intent_cls) = env.find_class("android/content/Intent") else { return };
    let Ok(uri_cls) = env.find_class("android/net/Uri") else { return };
    let Ok(file_cls) = env.find_class("java/io/File") else { return };

    let Ok(action_view) = env.new_string("android.intent.action.VIEW") else { return };
    let Ok(path_jstr) = env.new_string(path.to_string_lossy().as_ref()) else { return };
    let Ok(mime_jstr) = env.new_string("video/*") else { return };

    let Ok(file_obj) = env.new_object(file_cls, "(Ljava/lang/String;)V", &[JValue::Object(&path_jstr)]) else { return };
    let Ok(uri_val) = env.call_static_method(
        uri_cls,
        "fromFile",
        "(Ljava/io/File;)Landroid/net/Uri;",
        &[JValue::Object(&file_obj)],
    ) else { return };
    let Ok(uri_obj) = uri_val.l() else { return };

    let Ok(intent) = env.new_object(intent_cls, "(Ljava/lang/String;)V", &[JValue::Object(&action_view)]) else { return };
    let _ = env.call_method(
        &intent,
        "setDataAndType",
        "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(&uri_obj), JValue::Object(&mime_jstr)],
    );
    let _ = env.call_method(
        &intent,
        "addFlags",
        "(I)Landroid/content/Intent;",
        &[JValue::Int(1)], // FLAG_GRANT_READ_URI_PERMISSION
    );

    let _ = env.call_method(
        &activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[JValue::Object(&intent)],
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

    let app_perm = app.clone();
    let app_all = app.clone();
    let app_play = app.clone();
    let app_ins = app.clone();

    let bridge = PlatformBridge {
        request_perm: std::sync::Arc::new(move || request_android_storage_permission(&app_perm)),
        open_all_files: std::sync::Arc::new(move || open_all_files_settings(&app_all)),
        play_external: std::sync::Arc::new(move |p| launch_android_video(&app_play, p)),
        get_insets: std::sync::Arc::new(move |ppp| android_insets(&app_ins, ppp)),
    };

    let mut o = options();
    o.android_app = Some(app);
    o.renderer = Renderer::Glow;

    let _ = eframe::run_native(
        "Phoenix Player",
        o,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, path, bridge)))),
    );
}
