//! Phoenix media: the playback brain. Decoders plug in behind [`VideoDecoder`]; the logic that makes
//! playback smooth (A/V clock, late-frame dropping, hardware -> software switching) is pure Rust and tested here.
//!
//! Backends (next steps): `mediacodec` (Android NDK, hardware, like MX Player) and `ffmpeg` (software, multi-thread).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecoderKind { Hardware, Software }

#[derive(Debug, Clone)]
pub struct Frame { pub pts_us: i64, pub width: u32, pub height: u32, pub data: Vec<u8> }

pub trait VideoDecoder {
    fn kind(&self) -> DecoderKind;
    fn name(&self) -> &str;
    /// Next decoded frame in presentation order, or None at the end.
    fn next_frame(&mut self) -> Option<Frame>;
    fn seek(&mut self, pts_us: i64);
}

/// What to do with a decoded frame, given where the audio clock is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameAction { Show, Wait(i64), Drop }

/// Audio is the master clock: video follows it. Frames up to `early_us` early wait, frames more than `late_us` late are dropped
/// (cheaper than showing them late and falling further behind).
#[derive(Debug, Clone, Copy)]
pub struct Sync { pub early_us: i64, pub late_us: i64 }
impl Default for Sync { fn default() -> Self { Self { early_us: 15_000, late_us: 45_000 } } }
impl Sync {
    pub fn decide(&self, frame_pts_us: i64, audio_clock_us: i64) -> FrameAction {
        let d = frame_pts_us - audio_clock_us;
        if d > self.early_us { FrameAction::Wait(d - self.early_us) } else if d < -self.late_us { FrameAction::Drop } else { FrameAction::Show }
    }
}

/// MX-Player-style ladder: stay on the hardware decoder until it keeps dropping frames, then move to software once.
#[derive(Debug)]
pub struct Governor { kind: DecoderKind, bad_windows: u32, switched: bool, pub window_drop_limit: u32, pub windows_needed: u32 }
impl Governor {
    pub fn new(start: DecoderKind) -> Self { Self { kind: start, bad_windows: 0, switched: false, window_drop_limit: 12, windows_needed: 3 } }
    pub fn kind(&self) -> DecoderKind { self.kind }
    /// Call once per measuring window (e.g. every second) with the frames dropped in it.
    /// Returns Some(new kind) when the decoder should be switched.
    pub fn report(&mut self, dropped: u32) -> Option<DecoderKind> {
        if self.kind == DecoderKind::Software || self.switched { return None; }
        self.bad_windows = if dropped >= self.window_drop_limit { self.bad_windows + 1 } else { 0 };
        if self.bad_windows >= self.windows_needed { self.switched = true; self.kind = DecoderKind::Software; Some(DecoderKind::Software) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_decisions() {
        let s = Sync::default();
        assert_eq!(s.decide(1_000_000, 1_000_000), FrameAction::Show);
        assert_eq!(s.decide(1_100_000, 1_000_000), FrameAction::Wait(85_000));
        assert_eq!(s.decide(900_000, 1_000_000), FrameAction::Drop);
        assert_eq!(s.decide(970_000, 1_000_000), FrameAction::Show);
    }
    #[test]
    fn governor_switches_once_after_three_bad_windows() {
        let mut g = Governor::new(DecoderKind::Hardware);
        assert_eq!(g.report(20), None); assert_eq!(g.report(2), None); // streak resets
        assert_eq!(g.report(20), None); assert_eq!(g.report(30), None);
        assert_eq!(g.report(15), Some(DecoderKind::Software));
        assert_eq!(g.report(99), None); assert_eq!(g.kind(), DecoderKind::Software);
    }
}
