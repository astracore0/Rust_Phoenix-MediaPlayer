use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const VIDEO_EXT: &[&str] = &["mkv", "mp4", "m4v", "avi", "mov", "webm", "ts", "flv", "wmv", "mpg", "mpeg", "3gp"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    pub path: PathBuf,
    /// Clean show title ("Code Geass"), used to group episodes into a series.
    pub series: String,
    pub season: Option<u32>,
    pub number: Option<u32>,
}

pub fn is_video(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).map(|e| VIDEO_EXT.contains(&e.to_ascii_lowercase().as_str())).unwrap_or(false)
}

/// Scan folders (recursively) and return every video, parsed and sorted by series, season, episode.
pub fn scan(roots: &[PathBuf]) -> Vec<Episode> {
    let mut out: Vec<Episode> = roots
        .iter()
        .flat_map(|r| WalkDir::new(r).follow_links(false).into_iter().filter_map(Result::ok))
        .filter(|e| e.file_type().is_file() && is_video(e.path()))
        .map(|e| parse(e.path()))
        .collect();
    out.sort_by(|a, b| (a.series.to_lowercase(), a.season, a.number, &a.path).cmp(&(b.series.to_lowercase(), b.season, b.number, &b.path)));
    out
}

/// Understands `Show S02E05`, `Show - 05`, `[Group] Show - 05 [1080p]`, `Show 2x05`, `Show Ep 5`.
pub fn parse(path: &Path) -> Episode {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let mut s = stem.replace(['_', '.'], " ");
    // drop [tags] and (tags) such as release groups and resolutions
    let mut clean = String::new();
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = (depth - 1).max(0),
            _ if depth == 0 => clean.push(c),
            _ => {}
        }
    }
    s = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let toks: Vec<&str> = s.split(' ').collect();

    let (mut season, mut number, mut cut) = (None, None, toks.len());
    for (i, t) in toks.iter().enumerate() {
        let l = t.to_ascii_lowercase();
        if let Some((a, b)) = l.strip_prefix('s').and_then(|r| r.split_once('e')) {
            if let (Ok(a), Ok(b)) = (a.parse(), b.trim_end_matches(|c: char| !c.is_ascii_digit()).parse()) { season = Some(a); number = Some(b); cut = i; break; }
        }
        if let Some((a, b)) = l.split_once('x') {
            if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) { if a < 100 { season = Some(a); number = Some(b); cut = i; break; } }
        }
        if (l == "ep" || l == "episode" || l == "e") && toks.get(i + 1).and_then(|n| n.parse::<u32>().ok()).is_some() {
            number = toks[i + 1].parse().ok(); cut = i; break;
        }
        if l == "-" && toks.get(i + 1).and_then(|n| n.trim_start_matches('0').parse::<u32>().ok().or(if n.chars().all(|c| c == '0') { Some(0) } else { None })).is_some() && i > 0 {
            number = toks[i + 1].parse().ok(); cut = i; break;
        }
    }
    let series = toks[..cut].join(" ").trim_matches(|c: char| c == '-' || c == ' ').to_string();
    let series = if series.is_empty() { stem } else { series };
    Episode { path: path.to_path_buf(), series, season, number }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(n: &str) -> Episode { parse(Path::new(n)) }

    #[test]
    fn season_episode() { let e = p("/x/Code.Geass.S02E05.1080p.mkv"); assert_eq!((e.series.as_str(), e.season, e.number), ("Code Geass", Some(2), Some(5))); }
    #[test]
    fn fansub_style() { let e = p("/x/[SubsPlease] Frieren - 07 (1080p) [AB12CD].mkv"); assert_eq!((e.series.as_str(), e.season, e.number), ("Frieren", None, Some(7))); }
    #[test]
    fn nxm() { let e = p("/x/Show 2x05.mp4"); assert_eq!((e.season, e.number), (Some(2), Some(5))); }
    #[test]
    fn plain_title() { let e = p("/x/Movie Night.mp4"); assert_eq!((e.series.as_str(), e.number), ("Movie Night", None)); }
    #[test]
    fn only_videos() { assert!(is_video(Path::new("a.MKV"))); assert!(!is_video(Path::new("a.srt"))); }
}
