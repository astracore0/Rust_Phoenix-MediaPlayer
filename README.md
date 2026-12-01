# Rust Phoenix MediaPlayer

A fast, offline video player written entirely in Rust: no Kotlin, no web view.
Successor to Astra Player. Android first, desktop from the same code.

## Layout
| Crate | What it is |
|---|---|
| `phoenix-core` | Library scan and episode-name parsing, watch history, settings, atomic JSON store. Pure Rust, fully tested. |
| `phoenix-media` | Playback brain: audio-master A/V sync with late-frame dropping, MX-Player-style hardware to software switching, `VideoDecoder` trait. Pure Rust, tested. Decoder backends plug in here. |
| `phoenix-app` | UI (egui, GL) for Android (native activity) and desktop. |

## Run on a PC
`cargo run -p phoenix` then add a folder in Settings.

## Tests
`cargo test -p phoenix-core -p phoenix-media`

## Build the APK
CI job `android` (cargo-apk). Locally: `cargo install cargo-apk && cargo apk build --release -p phoenix-app --lib`.

## Roadmap
1. **Done:** workspace, core logic + tests, app shell (Home, Library, Settings).
2. Decoder backends: Android MediaCodec via the NDK (hardware), then FFmpeg (software, multi-thread) behind `VideoDecoder`.
3. Audio output (AAudio/Oboe) as the master clock, video render path (GL texture), the player screen with gestures.
4. Features from Astra Player: subtitles, speed, sleep timer, A-B, bookmarks, pinch zoom, volume boost, screenshot, PiP, cast.
5. Import Astra / MX Player history.
