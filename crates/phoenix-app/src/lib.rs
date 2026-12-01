//! Rust Phoenix MediaPlayer: Ultra-lightweight pure Rust + Android NativeActivity media player.
mod ui;
use eframe::egui;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, Default)]
pub struct SafeInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Clone, Debug, Default)]
pub struct VideoFrameData {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub pos_ms: u64,
    pub dur_ms: u64,
    pub is_playing: bool,
    pub decoder_name: String,
}

#[derive(Clone)]
pub struct PlatformBridge {
    pub request_perm: Arc<dyn Fn() + Send + Sync>,
    pub open_all_files: Arc<dyn Fn() + Send + Sync>,
    pub load_video: Arc<dyn Fn(&Path, u64, f32, u32) + Send + Sync>,
    pub toggle_play: Arc<dyn Fn() + Send + Sync>,
    pub pause_video: Arc<dyn Fn() + Send + Sync>,
    pub seek_to: Arc<dyn Fn(u64) + Send + Sync>,
    pub set_speed: Arc<dyn Fn(f32) + Send + Sync>,
    pub set_boost: Arc<dyn Fn(u32) + Send + Sync>,
    pub poll_frame: Arc<dyn Fn() -> Option<VideoFrameData> + Send + Sync>,
    pub get_insets: Arc<dyn Fn(f32) -> SafeInsets + Send + Sync>,
}

impl Default for PlatformBridge {
    fn default() -> Self {
        Self {
            request_perm: Arc::new(|| {}),
            open_all_files: Arc::new(|| {}),
            load_video: Arc::new(|_, _, _, _| {}),
            toggle_play: Arc::new(|| {}),
            pause_video: Arc::new(|| {}),
            seek_to: Arc::new(|_| {}),
            set_speed: Arc::new(|_| {}),
            set_boost: Arc::new(|_| {}),
            poll_frame: Arc::new(|| None),
            get_insets: Arc::new(|_| SafeInsets::default()),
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
mod android_player {
    use super::*;
    use jni::objects::{GlobalRef, JObject, JValue};
    use jni::JavaVM;
    use std::time::Instant;

    pub struct NativeEngine {
        vm: JavaVM,
        player: GlobalRef,
        retriever: GlobalRef,
        pub current_path: String,
        pub dur_ms: u64,
        pub is_playing: bool,
        pub last_frame: Option<VideoFrameData>,
        pub last_grab_time: Instant,
        pub last_grab_pos_ms: u64,
    }

    impl NativeEngine {
        pub fn new(app: &android_activity::AndroidApp) -> Option<Self> {
            let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
            let (player, retriever) = {
                let mut env = vm.attach_current_thread().ok()?;

                let mp_cls = env.find_class("android/media/MediaPlayer").ok()?;
                let mp_obj = env.new_object(mp_cls, "()V", &[]).ok()?;
                let player = env.new_global_ref(mp_obj).ok()?;

                let mmr_cls = env.find_class("android/media/MediaMetadataRetriever").ok()?;
                let mmr_obj = env.new_object(mmr_cls, "()V", &[]).ok()?;
                let retriever = env.new_global_ref(mmr_obj).ok()?;
                (player, retriever)
            };

            Some(Self {
                vm,
                player,
                retriever,
                current_path: String::new(),
                dur_ms: 0,
                is_playing: false,
                last_frame: None,
                last_grab_time: Instant::now(),
                last_grab_pos_ms: u64::MAX,
            })
        }

        pub fn load(&mut self, path: &Path, start_ms: u64, speed: f32, boost_pct: u32) {
            let path_str = path.to_string_lossy().to_string();
            let Ok(mut env) = self.vm.attach_current_thread() else { return };

            let _ = env.call_method(self.player.as_obj(), "reset", "()V", &[]);
            let Ok(jpath) = env.new_string(&path_str) else { return };

            if env
                .call_method(
                    self.player.as_obj(),
                    "setDataSource",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(&jpath)],
                )
                .is_err()
            {
                let _ = env.exception_clear();
                return;
            }

            if env.call_method(self.player.as_obj(), "prepare", "()V", &[]).is_err() {
                let _ = env.exception_clear();
                return;
            }

            let dur = env
                .call_method(self.player.as_obj(), "getDuration", "()I", &[])
                .ok()
                .and_then(|v| v.i().ok())
                .unwrap_or(0)
                .max(0) as u64;

            if start_ms > 0 && start_ms < dur {
                let _ = env.call_method(
                    self.player.as_obj(),
                    "seekTo",
                    "(I)V",
                    &[JValue::Int(start_ms as i32)],
                );
            }

            let _ = env.call_method(self.player.as_obj(), "start", "()V", &[]);

            // Apply initial speed & volume
            drop(env);
            self.apply_speed(speed);
            self.apply_boost(boost_pct);

            let Ok(mut env) = self.vm.attach_current_thread() else { return };
            let Ok(jpath2) = env.new_string(&path_str) else { return };
            if env
                .call_method(
                    self.retriever.as_obj(),
                    "setDataSource",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(&jpath2)],
                )
                .is_err()
            {
                let _ = env.exception_clear();
            }

            self.current_path = path_str;
            self.dur_ms = dur;
            self.is_playing = true;
            self.last_grab_pos_ms = u64::MAX;
        }

        pub fn apply_speed(&mut self, speed: f32) {
            let Ok(mut env) = self.vm.attach_current_thread() else { return };
            if let Ok(pp_val) = env.call_method(
                self.player.as_obj(),
                "getPlaybackParams",
                "()Landroid/media/PlaybackParams;",
                &[],
            ) {
                if let Ok(pp) = pp_val.l() {
                    if !pp.is_null() {
                        let clamped = speed.clamp(0.25, 3.0);
                        let _ = env.call_method(
                            &pp,
                            "setSpeed",
                            "(F)Landroid/media/PlaybackParams;",
                            &[JValue::Float(clamped)],
                        );
                        if env
                            .call_method(
                                self.player.as_obj(),
                                "setPlaybackParams",
                                "(Landroid/media/PlaybackParams;)V",
                                &[JValue::Object(&pp)],
                            )
                            .is_err()
                        {
                            let _ = env.exception_clear();
                        }
                    }
                }
            } else {
                let _ = env.exception_clear();
            }
        }

        pub fn apply_boost(&mut self, boost_pct: u32) {
            let Ok(mut env) = self.vm.attach_current_thread() else { return };
            // Standard volume 1.0 + soft gain curve
            let vol = (1.0 + (boost_pct as f32 / 100.0)).min(2.0);
            let _ = env.call_method(
                self.player.as_obj(),
                "setVolume",
                "(FF)V",
                &[JValue::Float(vol), JValue::Float(vol)],
            );
        }

        pub fn toggle(&mut self) {
            let Ok(mut env) = self.vm.attach_current_thread() else { return };
            if self.is_playing {
                let _ = env.call_method(self.player.as_obj(), "pause", "()V", &[]);
                self.is_playing = false;
            } else {
                let _ = env.call_method(self.player.as_obj(), "start", "()V", &[]);
                self.is_playing = true;
            }
        }

        pub fn pause(&mut self) {
            let Ok(mut env) = self.vm.attach_current_thread() else { return };
            let _ = env.call_method(self.player.as_obj(), "pause", "()V", &[]);
            self.is_playing = false;
        }

        pub fn seek(&mut self, pos_ms: u64) {
            let Ok(mut env) = self.vm.attach_current_thread() else { return };
            let target = pos_ms.min(self.dur_ms) as i32;
            let _ = env.call_method(
                self.player.as_obj(),
                "seekTo",
                "(I)V",
                &[JValue::Int(target)],
            );
            self.last_grab_pos_ms = u64::MAX;
        }

        pub fn poll(&mut self) -> Option<VideoFrameData> {
            if self.current_path.is_empty() {
                return None;
            }
            let Ok(mut env) = self.vm.attach_current_thread() else { return self.last_frame.clone() };

            let pos_ms = env
                .call_method(self.player.as_obj(), "getCurrentPosition", "()I", &[])
                .ok()
                .and_then(|v| v.i().ok())
                .unwrap_or(0)
                .max(0) as u64;

            let playing = env
                .call_method(self.player.as_obj(), "isPlaying", "()Z", &[])
                .ok()
                .and_then(|v| v.z().ok())
                .unwrap_or(false);
            self.is_playing = playing;

            if let Some(ref mut f) = self.last_frame {
                f.pos_ms = pos_ms;
                f.dur_ms = self.dur_ms;
                f.is_playing = playing;
            }

            // Low-end mobile optimization: grab scaled 360p preview frame every ~110ms (~9fps)
            // so CPU & RAM stay ultra-low while keeping audio 100% smooth
            let should_grab = self.last_grab_pos_ms == u64::MAX
                || (playing && self.last_grab_time.elapsed().as_millis() >= 110 && pos_ms != self.last_grab_pos_ms);

            if should_grab {
                self.last_grab_time = Instant::now();
                self.last_grab_pos_ms = pos_ms;

                let time_us = (pos_ms as i64) * 1000;
                let bmp_val = env.call_method(
                    self.retriever.as_obj(),
                    "getFrameAtTime",
                    "(JI)Landroid/graphics/Bitmap;",
                    &[JValue::Long(time_us), JValue::Int(2)],
                );

                if let Ok(val) = bmp_val {
                    if let Ok(bmp) = val.l() {
                        if !bmp.is_null() {
                            let orig_w = env.call_method(&bmp, "getWidth", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(0);
                            let orig_h = env.call_method(&bmp, "getHeight", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(0);

                            if orig_w > 0 && orig_h > 0 {
                                // 360p width for low-RAM devices (uses ~280 KB per frame)
                                let target_w = 360i32;
                                let target_h = ((orig_h as f32 / orig_w as f32) * target_w as f32).max(1.0) as i32;

                                let scaled_bmp = env
                                    .find_class("android/graphics/Bitmap")
                                    .ok()
                                    .and_then(|cls| {
                                        env.call_static_method(
                                            cls,
                                            "createScaledBitmap",
                                            "(Landroid/graphics/Bitmap;IIZ)Landroid/graphics/Bitmap;",
                                            &[
                                                JValue::Object(&bmp),
                                                JValue::Int(target_w),
                                                JValue::Int(target_h),
                                                JValue::Bool(0), // nearest-neighbor fast scale for low-end CPUs
                                            ],
                                        )
                                        .ok()
                                        .and_then(|v| v.l().ok())
                                    })
                                    .unwrap_or(JObject::null());

                                let active_bmp = if !scaled_bmp.is_null() { &scaled_bmp } else { &bmp };
                                let w = if !scaled_bmp.is_null() { target_w as usize } else { orig_w as usize };
                                let h = if !scaled_bmp.is_null() { target_h as usize } else { orig_h as usize };

                                let byte_len = (w * h * 4) as i32;
                                if let (Ok(bb_cls), Ok(jbytes)) = (
                                    env.find_class("java/nio/ByteBuffer"),
                                    env.new_byte_array(byte_len),
                                ) {
                                    if let Ok(buf_val) = env.call_static_method(
                                        bb_cls,
                                        "wrap",
                                        "([B)Ljava/nio/ByteBuffer;",
                                        &[JValue::Object(&jbytes)],
                                    ) {
                                        if let Ok(buf_obj) = buf_val.l() {
                                            let _ = env.call_method(
                                                active_bmp,
                                                "copyPixelsToBuffer",
                                                "(Ljava/nio/Buffer;)V",
                                                &[JValue::Object(&buf_obj)],
                                            );
                                            let mut raw = vec![0i8; byte_len as usize];
                                            if env.get_byte_array_region(&jbytes, 0, &mut raw).is_ok() {
                                                let rgba: Vec<u8> = raw.into_iter().map(|b| b as u8).collect();
                                                self.last_frame = Some(VideoFrameData {
                                                    width: w,
                                                    height: h,
                                                    rgba,
                                                    pos_ms,
                                                    dur_ms: self.dur_ms,
                                                    is_playing: playing,
                                                    decoder_name: "Hardware MediaCodec".into(),
                                                });
                                            }
                                        }
                                    }
                                }

                                if !scaled_bmp.is_null() {
                                    let _ = env.call_method(&scaled_bmp, "recycle", "()V", &[]);
                                }
                            }
                            let _ = env.call_method(&bmp, "recycle", "()V", &[]);
                        }
                    }
                } else {
                    let _ = env.exception_clear();
                }
            }

            self.last_frame.clone()
        }
    }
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

    let engine = Arc::new(Mutex::new(android_player::NativeEngine::new(&app)));

    let app_perm = app.clone();
    let app_all = app.clone();
    let app_ins = app.clone();

    let eng_load = engine.clone();
    let eng_tog = engine.clone();
    let eng_pause = engine.clone();
    let eng_seek = engine.clone();
    let eng_spd = engine.clone();
    let eng_bst = engine.clone();
    let eng_poll = engine.clone();

    let bridge = PlatformBridge {
        request_perm: Arc::new(move || request_android_storage_permission(&app_perm)),
        open_all_files: Arc::new(move || open_all_files_settings(&app_all)),
        load_video: Arc::new(move |p, ms, spd, bst| {
            if let Ok(mut guard) = eng_load.lock() {
                if let Some(ref mut e) = *guard {
                    e.load(p, ms, spd, bst);
                }
            }
        }),
        toggle_play: Arc::new(move || {
            if let Ok(mut guard) = eng_tog.lock() {
                if let Some(ref mut e) = *guard {
                    e.toggle();
                }
            }
        }),
        pause_video: Arc::new(move || {
            if let Ok(mut guard) = eng_pause.lock() {
                if let Some(ref mut e) = *guard {
                    e.pause();
                }
            }
        }),
        seek_to: Arc::new(move |ms| {
            if let Ok(mut guard) = eng_seek.lock() {
                if let Some(ref mut e) = *guard {
                    e.seek(ms);
                }
            }
        }),
        set_speed: Arc::new(move |spd| {
            if let Ok(mut guard) = eng_spd.lock() {
                if let Some(ref mut e) = *guard {
                    e.apply_speed(spd);
                }
            }
        }),
        set_boost: Arc::new(move |bst| {
            if let Ok(mut guard) = eng_bst.lock() {
                if let Some(ref mut e) = *guard {
                    e.apply_boost(bst);
                }
            }
        }),
        poll_frame: Arc::new(move || {
            if let Ok(mut guard) = eng_poll.lock() {
                if let Some(ref mut e) = *guard {
                    return e.poll();
                }
            }
            None
        }),
        get_insets: Arc::new(move |ppp| android_insets(&app_ins, ppp)),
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
