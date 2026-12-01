#![cfg(target_os = "android")]

use crate::{library, store::Store};
use jni::objects::{JClass, JString};
use jni::sys::{jlong, jstring};
use jni::JNIEnv;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
struct EpisodeDto {
    path: String,
    series: String,
    season: Option<u32>,
    number: Option<u32>,
    pos_ms: u64,
    dur_ms: u64,
}

#[no_mangle]
pub extern "system" fn Java_com_astracore_phoenix_RustBridge_scanFolders<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    roots_csv: JString<'local>,
    db_path: JString<'local>,
) -> jstring {
    let roots_str: String = env.get_string(&roots_csv).map(Into::into).unwrap_or_default();
    let db_str: String = env.get_string(&db_path).map(Into::into).unwrap_or_default();

    let roots: Vec<PathBuf> = roots_str
        .split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();

    let store = Store::open(&db_str);
    let episodes = library::scan(&roots);

    let list: Vec<EpisodeDto> = episodes
        .into_iter()
        .map(|ep| {
            let (pos_ms, dur_ms) = store
                .progress(&ep.path)
                .map(|p| (p.pos_ms, p.dur_ms))
                .unwrap_or((0, 0));
            EpisodeDto {
                path: ep.path.to_string_lossy().into_owned(),
                series: ep.series,
                season: ep.season,
                number: ep.number,
                pos_ms,
                dur_ms,
            }
        })
        .collect();

    let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_astracore_phoenix_RustBridge_recordProgress<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    db_path: JString<'local>,
    video_path: JString<'local>,
    pos_ms: jlong,
    dur_ms: jlong,
    now_unix: jlong,
) {
    let db_str: String = env.get_string(&db_path).map(Into::into).unwrap_or_default();
    let vid_str: String = env.get_string(&video_path).map(Into::into).unwrap_or_default();

    let mut store = Store::open(&db_str);
    store.record(
        Path::new(&vid_str),
        pos_ms.max(0) as u64,
        dur_ms.max(0) as u64,
        now_unix.max(0) as u64,
    );
    let _ = store.save();
}
