use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Progress {
    pub pos_ms: u64,
    pub dur_ms: u64,
    pub updated: u64,
}

impl Progress {
    pub fn fraction(&self) -> f32 { if self.dur_ms == 0 { 0.0 } else { (self.pos_ms as f32 / self.dur_ms as f32).clamp(0.0, 1.0) } }
    /// Finished = within the last 3% (credits) or last 90 seconds.
    pub fn finished(&self) -> bool { self.dur_ms > 0 && (self.fraction() >= 0.97 || self.dur_ms.saturating_sub(self.pos_ms) < 90_000) }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub folders: Vec<PathBuf>,
    pub seek_step_s: u32,
    pub auto_next: bool,
    /// "auto" | "hw" | "sw"
    pub decoder: String,
    pub volume_boost_pct: u32,
}
impl Default for Settings {
    fn default() -> Self { Self { folders: vec![], seek_step_s: 10, auto_next: true, decoder: "auto".into(), volume_boost_pct: 0 } }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub settings: Settings,
    pub history: BTreeMap<String, Progress>,
    #[serde(skip)]
    path: Option<PathBuf>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        let mut s: Store = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        s.path = Some(path);
        s
    }
    /// Atomic write: temp file + rename, so a crash never leaves a half-written file.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(p) = &self.path else { return Ok(()) };
        if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, p)
    }
    pub fn record(&mut self, file: &Path, pos_ms: u64, dur_ms: u64, now: u64) {
        self.history.insert(file.to_string_lossy().into_owned(), Progress { pos_ms, dur_ms, updated: now });
    }
    pub fn progress(&self, file: &Path) -> Option<&Progress> { self.history.get(file.to_string_lossy().as_ref()) }
    /// Most recently watched, unfinished first (the "Continue watching" card).
    pub fn continue_watching(&self) -> Option<(PathBuf, &Progress)> {
        self.history.iter().filter(|(_, p)| !p.finished() && p.pos_ms > 5_000).max_by_key(|(_, p)| p.updated).map(|(k, p)| (PathBuf::from(k), p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_continue() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("s.json");
        let mut s = Store::open(&f);
        s.record(Path::new("/a.mkv"), 600_000, 1_400_000, 10);
        s.record(Path::new("/b.mkv"), 1_399_000, 1_400_000, 20); // finished
        s.settings.volume_boost_pct = 40;
        s.save().unwrap();
        let s2 = Store::open(&f);
        assert_eq!(s2.settings.volume_boost_pct, 40);
        assert_eq!(s2.continue_watching().unwrap().0, PathBuf::from("/a.mkv"));
    }
    #[test]
    fn corrupt_file_is_ignored() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("s.json");
        std::fs::write(&f, b"{ nope").unwrap();
        assert!(Store::open(&f).history.is_empty());
    }
}
