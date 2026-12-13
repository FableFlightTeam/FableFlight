//! The approach trainer's flight saved as a video: an H.264 MP4 of the
//! approach (and its missed approach) from the pilot's seat, with the
//! cockpit's own sound, the coach's narration, captions, chapters and a
//! title card that says it is a simulation, not for navigation.
//!
//! How it is made, and why that way:
//!
//! - **Rendered offline, frame by frame, not captured from the screen.** A
//!   run of the game itself (`--approach-video OUT.mp4` with `--fly-approach`
//!   or `--pick-approach`) flies the approach again with the trainer's
//!   autopilot (approachfly.rs) at a fixed step of 1/fps of simulated time per
//!   frame, whatever the frame costs to draw, in a window that is never shown
//!   (`--headless`). Re-flying it is what the code makes robust: the trainer's
//!   flyer, coach and debrief are deterministic given the same setup, the
//!   flight replay (replay.rs) keeps only poses at 20 Hz (no instruments,
//!   engine state or coach), and the existing `--record` path already steps
//!   the world and the offline sound at a fixed rate. A flight the pilot flew
//!   by hand is not what is re-flown: the video shows the same approach flown
//!   by the trainer, and the screens say so.
//! - **Nothing half-loaded.** Before each frame is kept, the scenery's tiles
//!   in flight must have come in ([`TileGate`]): the moment is drawn again,
//!   with the simulation held still, until they have, or until a time limit,
//!   and what was still missing is reported.
//! - **Sound offline, in step.** The game's own synthesiser runs offline
//!   (audio.rs `Audio::offline`) and gives exactly the samples of each frame
//!   ([`samples_for_frame`]). The coach's callouts are spoken by the game's
//!   voice (atc/tts.rs, Kokoro, `af_heart` on the intercom) when the card
//!   comes up, waited for rather than dropped when late, so they land at the
//!   callout's frame; without the voice pack the video is made all the same,
//!   with silent narration, the captions and subtitles, and says so.
//! - **Encoded by ffmpeg, found on the PATH** ([`find_ffmpeg`]), fed raw
//!   frames on a pipe and given arguments as a list, never a shell string.
//!   No encoder is linked into the game: x264 is GPL, openh264 means
//!   downloading Cisco's binary, and either would weigh on every build and
//!   platform. Without ffmpeg the frames, the sound, the subtitles and the
//!   chapters are written out with a ready-made ffmpeg command.
//!
//! The run prints `progress {json}` lines and, last, the [`Summary`] as one
//! line of JSON; it exits non-zero on failure. [`render`] runs it as a child
//! process, for the game's own "Save as video" and for the headless command
//! and the AI copilot (step 7): give it a [`Job`].

use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The sizes offered (width, height).
pub const SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (3840, 2160)];
/// The frame rates offered.
pub const RATES: [u32; 5] = [24, 25, 30, 50, 60];
/// How long the title card stays up, then fades (s of video).
pub const TITLE_S: f64 = 6.0;
const TITLE_FADE_S: f64 = 1.0;
/// The chase shots of the `cuts` view: this long at each chapter change (s).
pub const CUT_S: f64 = 4.0;
/// The video goes on this long after the flight has ended (s).
pub const TAIL_S: f64 = 4.0;
/// Waiting for the scenery: at most this long for one frame (wall-clock s).
pub const TILE_TIMEOUT_S: f64 = 30.0;
/// "Nearly none": tiles still on their way that do not hold a frame back (the
/// loading screen's own figure: a few far ones are always coming).
pub const TILE_QUIET: usize = 3;
/// The sound's sample rate (the game's synthesiser).
pub const RATE: u32 = 44_100;

// ---------------------------------------------------------------- the job

/// Where the camera is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// The pilot's eye, in the cockpit.
    Cockpit,
    /// Behind the aircraft.
    Chase,
    /// The cockpit, with a short chase shot at each chapter change.
    Cuts,
}

impl View {
    pub fn parse(s: &str) -> Option<View> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cockpit" | "pilot" => Some(View::Cockpit),
            "chase" | "outside" | "exterior" => Some(View::Chase),
            "cuts" | "cut" | "mixed" => Some(View::Cuts),
            _ => None,
        }
    }

    pub fn arg(self) -> &'static str {
        match self {
            View::Cockpit => "cockpit",
            View::Chase => "chase",
            View::Cuts => "cuts",
        }
    }
}

/// What is drawn over the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Overlays {
    /// The coach's cards as captions at the bottom.
    pub coach: bool,
    /// The fixes as gates in the world.
    pub gates: bool,
    /// The plate's profile strip, live.
    pub profile: bool,
    /// The plate itself, inset.
    pub plate: bool,
    /// The "simulation, not for navigation" line throughout (it is always on the title card).
    pub notice: bool,
}

impl Default for Overlays {
    fn default() -> Overlays {
        Overlays::training()
    }
}

impl Overlays {
    /// A training video's: the captions, the gates and the profile strip.
    pub fn training() -> Overlays {
        Overlays { coach: true, gates: true, profile: true, plate: false, notice: false }
    }

    /// The cockpit alone (the title card still opens it).
    pub fn clean() -> Overlays {
        Overlays { coach: false, gates: false, profile: false, plate: false, notice: false }
    }

    /// `clean`, `default`, or a list of `coach`, `gates`, `profile`, `plate`, `notice`.
    pub fn parse(s: &str) -> Result<Overlays, String> {
        let mut o = Overlays::clean();
        for w in s.split(',').map(|w| w.trim().to_ascii_lowercase()).filter(|w| !w.is_empty()) {
            match w.as_str() {
                "clean" | "none" => {}
                "default" | "training" => {
                    let t = Overlays::training();
                    (o.coach, o.gates, o.profile) = (true, t.gates, t.profile);
                }
                "coach" | "captions" | "subtitles" => o.coach = true,
                "gates" => o.gates = true,
                "profile" | "strip" => o.profile = true,
                "plate" => o.plate = true,
                "notice" => o.notice = true,
                "all" => o = Overlays { coach: true, gates: true, profile: true, plate: true, notice: true },
                other => return Err(format!("--video-overlays: '{other}' is not one of clean, default, coach, gates, profile, plate, notice")),
            }
        }
        Ok(o)
    }

    /// As `parse` reads it back.
    pub fn arg(&self) -> String {
        let v: Vec<&str> = [(self.coach, "coach"), (self.gates, "gates"), (self.profile, "profile"), (self.plate, "plate"), (self.notice, "notice")].iter().filter(|x| x.0).map(|x| x.1).collect();
        if v.is_empty() { "clean".into() } else { v.join(",") }
    }
}

/// How the flight ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ending {
    Land,
    /// The published missed approach, and its hold.
    Missed,
    /// The trainer decides from the seed (as the "maybe" of the start screen).
    Surprise(u64),
}

/// How the video is made: everything but the flight.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opts {
    pub out: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    #[serde(default)]
    pub overlays: Overlays,
    pub view: View,
    /// A little natural head movement (off by default).
    #[serde(default)]
    pub head_motion: bool,
    /// Stop after this much video (s): for tests and short clips.
    #[serde(default)]
    pub max_seconds: Option<f64>,
    /// The graphics preset (`very-low` to `ultra`): the highest by default.
    #[serde(default = "ultra")]
    pub quality: String,
    /// Waiting for the scenery: at most this long for one frame (wall-clock s).
    #[serde(default = "tile_timeout")]
    pub tile_timeout_s: f64,
    /// ffmpeg, if not on the PATH.
    #[serde(default)]
    pub ffmpeg: Option<PathBuf>,
}

fn ultra() -> String {
    "ultra".into()
}

fn tile_timeout() -> f64 {
    TILE_TIMEOUT_S
}

impl Opts {
    pub fn new(out: PathBuf) -> Opts {
        Opts { out, width: 1920, height: 1080, fps: 30, overlays: Overlays::training(), view: View::Cockpit, head_motion: false, max_seconds: None, quality: ultra(), tile_timeout_s: TILE_TIMEOUT_S, ffmpeg: None }
    }

    pub fn dt(&self) -> f64 {
        1.0 / self.fps.max(1) as f64
    }
}

/// A video to make: the approach, how it is flown, and how it is filmed.
/// Plain data (serde): what step 7's command and the AI copilot hand to [`render`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub airport: String,
    /// The approach's CIFP ident (I28R, R28LY) or a generated one (G25L).
    pub approach: String,
    #[serde(default)]
    pub transition: Option<String>,
    /// An aircraft key (`aircraft::by_key`).
    pub aircraft: String,
    pub ending: Ending,
    /// The pilot's DA or MDA from the plate, feet MSL; never guessed (the trainer's default otherwise, said so).
    #[serde(default)]
    pub minimums_ft: Option<f64>,
    /// Seconds of the procedure flown before the video starts.
    #[serde(default)]
    pub start_secs: f64,
    /// The video starts at the final approach fix (in place of `start_secs`):
    /// the whole approach at a few seconds a frame is hours of rendering.
    #[serde(default)]
    pub from_faf: bool,
    /// Local hour; noon by default.
    #[serde(default)]
    pub hour: Option<f64>,
    /// A weather preset (clear, fair, hazy, overcast, windy, storm); clear by default.
    #[serde(default)]
    pub weather: Option<String>,
    /// No network: only what is cached.
    #[serde(default)]
    pub offline: bool,
    /// The interface language of the captions (the narration is English).
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(flatten)]
    pub video: Opts,
}

impl Job {
    /// The game's command line for this job (after the program's name), as a list.
    pub fn args(&self) -> Vec<String> {
        let mut a: Vec<String> = Vec::new();
        let mut push = |k: &str, v: String| {
            a.push(k.to_string());
            a.push(v);
        };
        let mut fly = format!("{},{}", self.airport, self.approach);
        if let Some(t) = &self.transition {
            fly.push(',');
            fly.push_str(t);
        }
        push("--approach-video", self.video.out.to_string_lossy().into_owned());
        push("--fly-approach", fly);
        push("--aircraft", self.aircraft.clone());
        match self.ending {
            Ending::Land => {}
            Ending::Missed => a.push("--missed".into()),
            Ending::Surprise(seed) => {
                a.push("--surprise".into());
                a.push(seed.to_string());
            }
        }
        let mut push = |k: &str, v: String| {
            a.push(k.to_string());
            a.push(v);
        };
        if let Some(m) = self.minimums_ft {
            push("--minimums", fmt_num(m));
        }
        if self.from_faf {
            push("--approach-skip", "final".into());
        } else if self.start_secs > 0.0 {
            push("--approach-skip", fmt_num(self.start_secs));
        }
        if let Some(h) = self.hour {
            push("--time", fmt_num(h));
        }
        if let Some(w) = &self.weather {
            push("--weather", w.to_ascii_lowercase());
        }
        if let Some(l) = &self.lang {
            push("--lang", l.clone());
        }
        let v = &self.video;
        push("--video-size", format!("{}x{}", v.width, v.height));
        push("--video-fps", v.fps.to_string());
        push("--video-overlays", v.overlays.arg());
        push("--video-view", v.view.arg().into());
        push("--graphics", v.quality.clone());
        push("--video-tile-timeout", fmt_num(v.tile_timeout_s));
        if let Some(s) = v.max_seconds {
            push("--video-max-seconds", fmt_num(s));
        }
        if let Some(f) = &v.ffmpeg {
            push("--ffmpeg", f.to_string_lossy().into_owned());
        }
        if v.head_motion {
            a.push("--video-head-motion".into());
        }
        if self.offline {
            a.push("--offline".into());
        }
        a.extend(["--headless", "--windowed", "--no-mcp"].map(String::from));
        a
    }
}

fn fmt_num(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 { format!("{}", x as i64) } else { format!("{x}") }
}

/// `1920x1080`: even sizes from 320x180 to 7680x4320.
pub fn parse_size(s: &str) -> Result<(u32, u32), String> {
    let s = s.trim().to_ascii_lowercase();
    let named = match s.as_str() {
        "720p" => Some((1280, 720)),
        "1080p" => Some((1920, 1080)),
        "1440p" => Some((2560, 1440)),
        "4k" | "2160p" | "uhd" => Some((3840, 2160)),
        _ => None,
    };
    let (w, h) = match named {
        Some(x) => x,
        None => {
            let (w, h) = s.split_once('x').ok_or_else(|| format!("--video-size: expected WIDTHxHEIGHT, got '{s}'"))?;
            (w.trim().parse::<u32>().map_err(|_| format!("--video-size: bad width in '{s}'"))?, h.trim().parse::<u32>().map_err(|_| format!("--video-size: bad height in '{s}'"))?)
        }
    };
    if !(320..=7680).contains(&w) || !(180..=4320).contains(&h) || w % 2 != 0 || h % 2 != 0 {
        return Err(format!("--video-size: {w}x{h} must be even, from 320x180 to 7680x4320"));
    }
    Ok((w, h))
}

// ---------------------------------------------------------------- names and dates

/// The days since 1970-01-01 as a civil date (H. Hinnant's algorithm).
pub fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Today (UTC) as `YYYY-MM-DD`.
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (y, m, d) = civil(secs.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// A file name: the airport, the approach and the date (`KSFO-I28R-2026-12-13.mp4`),
/// nothing in it a file system would refuse.
pub fn file_name(airport: &str, approach: &str, date: &str) -> String {
    let clean = |s: &str| s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_uppercase() } else { '_' }).collect::<String>();
    let mut n = format!("{}-{}", clean(airport), clean(approach));
    n = n.trim_matches('_').to_string();
    if n.is_empty() || n == "-" {
        n = "approach".into();
    }
    format!("{n}-{}.mp4", date.chars().filter(|c| c.is_ascii_digit() || *c == '-').collect::<String>())
}

/// Where videos go: the user's Videos folder, in a folder of the game's own.
pub fn default_dir() -> PathBuf {
    dirs::video_dir().or_else(|| dirs::home_dir().map(|h| h.join("Videos"))).unwrap_or_else(|| PathBuf::from(".")).join("Fable Flight")
}

/// The files a run writes beside its video, after its name's stem.
const SIDE_FILES: [&str; 4] = ["srt", "vtt", "chapters.json", "chapters.txt"];

/// Everything a run can write for the video `out`: the video, its parts folder
/// while it is made, the frames kept when there is no ffmpeg, the subtitles and the chapters.
pub fn outputs(out: &Path) -> Vec<PathBuf> {
    let stem = out.file_stem().map_or("video".into(), |s| s.to_string_lossy().into_owned());
    let mut v = vec![out.to_path_buf(), parts_dir(out), out.with_file_name(format!("{stem}_frames"))];
    v.extend(SIDE_FILES.iter().map(|e| out.with_file_name(format!("{stem}.{e}"))));
    v
}

/// A video's name is taken when anything a run writes under it exists (an earlier
/// run's video, frames or subtitles), or a video is being made under it.
pub fn taken(out: &Path) -> bool {
    outputs(out).iter().any(|p| p.symlink_metadata().is_ok())
}

/// Takes a free name for the video `out` (its own, else `name (2).mp4` ...) by
/// making its parts folder, so that two runs never write one file.
pub fn reserve(out: &Path) -> Result<PathBuf, String> {
    let dir = out.parent().filter(|d| !d.as_os_str().is_empty()).map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let name = out.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| "approach.mp4".into());
    for _ in 0..100 {
        let p = free_path(&dir, &name, taken);
        match std::fs::create_dir(parts_dir(&p)) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", parts_dir(&p).display())),
        }
    }
    Err(format!("no free name for {name} in {}", dir.display()))
}

/// Writes a new file; never over one that is there.
fn write_new(p: &Path, data: &[u8]) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    f.write_all(data).map_err(|e| format!("{}: {e}", p.display()))
}

/// The parts of a video made without ffmpeg kept as `keep`; never over an earlier run's.
fn keep_parts(parts: &Path, keep: &Path) -> Result<(), String> {
    if keep.symlink_metadata().is_ok() {
        return Err(format!("{} is there already: the frames are left in {}", keep.display(), parts.display()));
    }
    std::fs::rename(parts, keep).map_err(|e| format!("{}: {e}", keep.display()))
}

/// A path that is not taken yet: `name.mp4`, else `name (2).mp4` and so on.
pub fn free_path(dir: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let p = dir.join(name);
    if !taken(&p) {
        return p;
    }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "mp4"));
    (2..1000).map(|k| dir.join(format!("{stem} ({k}).{ext}"))).find(|p| !taken(p)).unwrap_or(p)
}

// ---------------------------------------------------------------- subtitles and chapters

/// A caption: from, to (s of video), and what it says.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// A chapter: from, to (s of video), its title.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub start: f64,
    pub end: f64,
    pub title: String,
}

/// A time on the coach's clock as a time in the video, from the coach's clock
/// at each kept frame (`clock[i]` at frame `i`), between frames in proportion,
/// before the first or after the last at the same rate as the clock. (The
/// trainer's clock runs on its autopilot's steps, which need not keep pace
/// with the frames' fixed steps: the video's own frames are what it is timed by.)
pub fn clock_to_video(clock: &[f64], fps: u32, t: f64) -> f64 {
    let f = fps.max(1) as f64;
    let (Some(&first), Some(&last)) = (clock.first(), clock.last()) else { return 0.0 };
    if t <= first {
        return t - first;
    }
    if t >= last {
        return (clock.len() - 1) as f64 / f + (t - last);
    }
    let i = clock.partition_point(|c| *c < t).max(1);
    let (a, b) = (clock[i - 1], clock[i]);
    let k = if b > a { (t - a) / (b - a) } else { 1.0 };
    (i as f64 - 1.0 + k) / f
}

/// The cues of the coach's log: each card from when it was shown (on the
/// coach's clock, `t0` at the video's first frame) until the next one, or
/// until it would have gone (`linger` s), within the video's `len`.
pub fn cues(shown: &[(f64, f64, String)], t0: f64, len: f64) -> Vec<Cue> {
    let mut out: Vec<Cue> = Vec::new();
    for (i, (t, linger, text)) in shown.iter().enumerate() {
        let start = t - t0;
        let next = shown.get(i + 1).map_or(f64::INFINITY, |n| n.0 - t0);
        let end = (start + linger).min(next).min(len);
        if end <= 0.0 || start >= len || text.trim().is_empty() {
            continue;
        }
        out.push(Cue { start: start.max(0.0), end, text: text.trim().to_string() });
    }
    out
}

/// The chapters: each from its start on the coach's clock (`t0` the video's
/// first frame) to the next; one begun before the video starts it at 0.
pub fn marks(chapters: &[(f64, String)], t0: f64, len: f64) -> Vec<Mark> {
    let mut v: Vec<(f64, String)> = Vec::new();
    for (t, title) in chapters {
        let s = (t - t0).max(0.0);
        if s >= len {
            break;
        }
        // (begun before the video: the latest of those is where it opens)
        if v.last().is_some_and(|l| l.0 >= s) {
            v.pop();
        }
        v.push((s, title.clone()));
    }
    let n = v.len();
    v.iter().enumerate().map(|(i, (s, title))| Mark { start: *s, end: if i + 1 < n { v[i + 1].0 } else { len }, title: title.clone() }).filter(|m| m.end > m.start).collect()
}

fn stamp(t: f64, sep: char) -> String {
    let ms = (t.max(0.0) * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}{sep}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// SubRip.
pub fn srt(cues: &[Cue]) -> String {
    let mut s = String::new();
    for (i, c) in cues.iter().enumerate() {
        s += &format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(c.start, ','), stamp(c.end, ','), c.text.replace("\n\n", "\n"));
    }
    s
}

/// WebVTT.
pub fn vtt(cues: &[Cue]) -> String {
    let mut s = String::from("WEBVTT\n\n");
    for c in cues {
        s += &format!("{} --> {}\n{}\n\n", stamp(c.start, '.'), stamp(c.end, '.'), c.text.replace("-->", "->").replace("\n\n", "\n"));
    }
    s
}

/// ffmpeg's metadata file: the title, the chapters (milliseconds).
pub fn ffmetadata(title: &str, comment: &str, marks: &[Mark]) -> String {
    let esc = |s: &str| s.chars().fold(String::new(), |mut o, c| {
        if matches!(c, '=' | ';' | '#' | '\\' | '\n') {
            o.push('\\');
        }
        o.push(c);
        o
    });
    let mut s = format!(";FFMETADATA1\ntitle={}\ncomment={}\n", esc(title), esc(comment));
    for m in marks {
        s += &format!("\n[CHAPTER]\nTIMEBASE=1/1000\nSTART={}\nEND={}\ntitle={}\n", (m.start * 1000.0).round() as u64, (m.end * 1000.0).round() as u64, esc(&m.title));
    }
    s
}

/// The chapters as a plain list, `0:00 Title`, as video sites read them.
pub fn chapters_text(marks: &[Mark]) -> String {
    marks.iter().map(|m| format!("{}:{:02} {}\n", (m.start / 60.0) as u64, (m.start % 60.0) as u64, m.title)).collect()
}

// ---------------------------------------------------------------- frames and sound

/// The samples that go with frame `k` at `fps` frames a second: the rounding
/// carried, so that `n` frames always have `n / fps` seconds of sound.
pub fn samples_for_frame(k: u64, fps: u32, rate: u32) -> usize {
    let at = |k: u64| (k as u128 * rate as u128 + fps as u128 / 2) / fps.max(1) as u128;
    (at(k + 1) - at(k)) as usize
}

/// Where a callout's narration starts (s of video): when it is said, or, if
/// the intercom is still busy with the one before, when that has finished
/// (the game's radio plays its messages one after another).
pub fn narration_start(said_at: f64, busy_until: f64) -> f64 {
    said_at.max(busy_until)
}

/// The shot at `t` (s of video): for `cuts`, outside for `CUT_S` from each
/// chapter change after the first, in the cockpit otherwise.
pub fn shot_at(view: View, t: f64, chapter_starts: &[f64]) -> View {
    match view {
        View::Cuts => {
            if chapter_starts.iter().any(|&s| s > 0.5 && t >= s && t < s + CUT_S) { View::Chase } else { View::Cockpit }
        }
        v => v,
    }
}

/// How much of the title card shows at `t` (s of video).
pub fn title_alpha(t: f64) -> f32 {
    (1.0 - ((t - TITLE_S) / TITLE_FADE_S).max(0.0)).clamp(0.0, 1.0) as f32
}

/// The pilot's look towards the runway on final: the runway's bearing off the
/// nose (deg, right +) and its distance (NM) give the head's turn (rad), none
/// beyond 6 NM, all of it (up to 15 deg either way: a crab angle) from 2 NM in.
pub fn runway_look(off_nose_deg: f64, dist_nm: f64) -> f64 {
    let w = ((6.0 - dist_nm) / 4.0).clamp(0.0, 1.0);
    let off = (off_nose_deg + 180.0).rem_euclid(360.0) - 180.0;
    if off.abs() > 60.0 {
        return 0.0;
    }
    (off.clamp(-15.0, 15.0) * w).to_radians()
}

/// The seat view's head a little down from straight ahead (rad, + down): the
/// runway in the upper half of the picture and the panel's flight instruments
/// in the lower, as a pilot on final sees them, rather than the cabin roof.
pub const SEAT_PITCH: f64 = 0.09;

/// A small, slow, natural head movement (yaw, pitch, rad) at `t`: a few
/// unrelated slow sways, a degree or so at most; the same at the same `t`.
pub fn head_sway(t: f64) -> (f64, f64) {
    let s = |f: f64, p: f64| (t * f * std::f64::consts::TAU + p).sin();
    let yaw = 0.006 * s(0.071, 0.3) + 0.004 * s(0.173, 1.7) + 0.002 * s(0.41, 4.1);
    let pitch = 0.004 * s(0.093, 2.2) + 0.002 * s(0.29, 0.6);
    (yaw, pitch)
}

/// 16-bit stereo WAV written as it comes, its sizes filled in at the end.
pub struct Wav {
    f: std::io::BufWriter<std::fs::File>,
    frames: u64,
    rate: u32,
}

impl Wav {
    pub fn create(path: &Path, rate: u32) -> std::io::Result<Wav> {
        let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
        f.write_all(&wav_header(0, rate))?;
        Ok(Wav { f, frames: 0, rate })
    }

    pub fn write(&mut self, x: &[[f32; 2]]) -> std::io::Result<()> {
        let mut b = Vec::with_capacity(x.len() * 4);
        for s in x {
            for c in s {
                b.extend_from_slice(&((c.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
        }
        self.frames += x.len() as u64;
        self.f.write_all(&b)
    }

    pub fn finish(mut self) -> std::io::Result<u64> {
        use std::io::Seek;
        self.f.flush()?;
        let mut f = self.f.into_inner().map_err(|e| e.into_error())?;
        f.seek(std::io::SeekFrom::Start(0))?;
        f.write_all(&wav_header(self.frames, self.rate))?;
        Ok(self.frames)
    }
}

fn wav_header(frames: u64, rate: u32) -> Vec<u8> {
    let data = (frames * 4).min(u32::MAX as u64 - 36) as u32;
    let mut w = Vec::with_capacity(44);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0002_0001, rate, rate * 4, 0x0010_0004] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&data.to_le_bytes());
    w
}

/// A 16-bit stereo WAV's samples, mono (for the narration check).
pub fn read_wav_mono(path: &Path) -> Option<(Vec<f32>, u32)> {
    let b = std::fs::read(path).ok()?;
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let rate = u32::from_le_bytes(b[24..28].try_into().ok()?);
    let ch = u16::from_le_bytes(b[22..24].try_into().ok()?) as usize;
    let data = &b[44..];
    let n = data.len() / (2 * ch.max(1));
    Some(((0..n).map(|i| (0..ch).map(|c| i16::from_le_bytes([data[(i * ch + c) * 2], data[(i * ch + c) * 2 + 1]]) as f32 / 32768.0).sum::<f32>() / ch as f32).collect(), rate))
}

/// The energy of speech in `x` from `t0` to `t1` (s): the RMS of the
/// sample-to-sample difference, which weighs the voice's band well above the
/// engine's low rumble.
pub fn speech_energy(x: &[f32], rate: u32, t0: f64, t1: f64) -> f64 {
    let a = ((t0.max(0.0) * rate as f64) as usize).min(x.len());
    let b = ((t1.max(0.0) * rate as f64) as usize).min(x.len());
    if b <= a + 1 {
        return 0.0;
    }
    let s: f64 = x[a..b].windows(2).map(|w| ((w[1] - w[0]) as f64).powi(2)).sum();
    (s / (b - a - 1) as f64).sqrt()
}

/// What a narration check found at one callout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    /// When it was said (s of video) and for how long.
    pub t: f64,
    pub secs: f64,
    /// The sound's energy while it is said over its usual energy with no
    /// narration (the median of the half-seconds clear of every line): well
    /// above 1 when the voice is in the mix. None with no such stretch to
    /// compare with (narration from end to end).
    pub ratio: Option<f64>,
    pub text: String,
}

/// Looks for each narration in the sound: the energy while it plays (its
/// first three seconds) against the sound's usual energy where nothing is said.
pub fn check_narration(x: &[f32], rate: u32, said: &[(f64, f64, String)]) -> Vec<Heard> {
    let len = x.len() as f64 / rate.max(1) as f64;
    let clear = |a: f64| said.iter().all(|(t, secs, _)| a + 0.5 <= t - 0.1 || a >= t + secs + 0.2);
    let mut quiet: Vec<f64> = (0..).map(|k| k as f64 * 0.25).take_while(|a| a + 0.5 <= len).filter(|a| clear(*a)).map(|a| speech_energy(x, rate, a, a + 0.5)).collect();
    quiet.sort_by(f64::total_cmp);
    let base = quiet.get(quiet.len() / 2).copied();
    said.iter()
        .map(|(t, secs, text)| {
            let during = speech_energy(x, rate, t + 0.05, t + secs.min(3.0));
            let ratio = base.map(|q| if q > 1e-9 { (during / q).min(99.0) } else if during > 1e-6 { 99.0 } else { 0.0 });
            Heard { t: *t, secs: *secs, ratio, text: text.clone() }
        })
        .collect()
}

// ---------------------------------------------------------------- waiting for the scenery

/// What to do with a frame, given the scenery still on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// Keep it.
    Go,
    /// Hold the moment and draw it again.
    Wait,
    /// Waited too long: keep it as it is, with this many tiles missing.
    TimedOut(usize),
}

/// Holds each frame back until the tiles in flight have (nearly) all come in,
/// or until `timeout` wall-clock seconds; counts what it did, for the summary.
#[derive(Clone, Debug)]
pub struct TileGate {
    pub quiet: usize,
    pub timeout: f64,
    since: Option<f64>,
    pub held: u64,
    pub timeouts: u64,
    pub max_missing: usize,
    pub waited_s: f64,
}

impl TileGate {
    pub fn new(timeout: f64) -> TileGate {
        TileGate { quiet: TILE_QUIET, timeout, since: None, held: 0, timeouts: 0, max_missing: 0, waited_s: 0.0 }
    }

    /// `pending`: tiles asked for and not in yet; `now`: wall-clock seconds.
    pub fn observe(&mut self, pending: usize, now: f64) -> Gate {
        if pending <= self.quiet {
            if let Some(s) = self.since.take() {
                self.waited_s += now - s;
            }
            return Gate::Go;
        }
        let s = *self.since.get_or_insert(now);
        if now - s >= self.timeout {
            self.since = None;
            self.waited_s += now - s;
            self.timeouts += 1;
            self.max_missing = self.max_missing.max(pending);
            return Gate::TimedOut(pending);
        }
        self.held += 1;
        Gate::Wait
    }
}

// ---------------------------------------------------------------- ffmpeg

/// An H.264 encoder ffmpeg may have, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Encoder {
    X264,
    OpenH264,
    VideoToolbox,
    MediaFoundation,
    Nvenc,
    Qsv,
    Amf,
}

const ENCODERS: [(Encoder, &str); 7] = [(Encoder::X264, "libx264"), (Encoder::OpenH264, "libopenh264"), (Encoder::VideoToolbox, "h264_videotoolbox"), (Encoder::MediaFoundation, "h264_mf"), (Encoder::Nvenc, "h264_nvenc"), (Encoder::Qsv, "h264_qsv"), (Encoder::Amf, "h264_amf")];

impl Encoder {
    pub fn name(self) -> &'static str {
        ENCODERS.iter().find(|e| e.0 == self).map_or("libx264", |e| e.1)
    }

    /// Its options: x264 by quality, the others by bit rate (about 0.15 bit a pixel).
    pub fn args(self, w: u32, h: u32, fps: u32) -> Vec<String> {
        let kbps = ((w as f64 * h as f64 * fps as f64 * 0.15) / 1000.0).round().max(1500.0) as u64;
        let mut a: Vec<String> = vec!["-c:v".into(), self.name().into()];
        match self {
            Encoder::X264 => a.extend(["-preset", "medium", "-crf", "18", "-tune", "film", "-profile:v", "high"].map(String::from)),
            _ => a.extend(["-b:v".to_string(), format!("{kbps}k"), "-maxrate".into(), format!("{}k", kbps * 3 / 2), "-bufsize".into(), format!("{}k", kbps * 2)]),
        }
        a.extend(["-g".to_string(), (fps * 2).to_string()]);
        a
    }
}

/// The best H.264 encoder in `ffmpeg -encoders`' list.
pub fn choose_encoder(list: &str) -> Option<Encoder> {
    let have: Vec<&str> = list.lines().filter_map(|l| {
        let mut w = l.split_whitespace();
        let flags = w.next()?;
        (flags.len() == 6 && flags.starts_with('V')).then(|| w.next()).flatten()
    }).collect();
    ENCODERS.iter().find(|e| have.contains(&e.1)).map(|e| e.0)
}

/// The executable in the folders of a PATH, if one is there.
pub fn find_in(path_var: &std::ffi::OsStr, names: &[&str]) -> Option<PathBuf> {
    std::env::split_paths(path_var).flat_map(|d| names.iter().map(move |n| d.join(n))).find(|p| p.is_file())
}

/// ffmpeg: the one given, else the one on the PATH.
pub fn find_ffmpeg(given: Option<&Path>) -> Option<PathBuf> {
    if let Some(g) = given {
        return g.is_file().then(|| g.to_path_buf());
    }
    let names: &[&str] = if cfg!(windows) { &["ffmpeg.exe"] } else { &["ffmpeg"] };
    std::env::var_os("PATH").and_then(|p| find_in(&p, names))
}

/// How to get ffmpeg, said plainly.
pub const NO_FFMPEG: &str = "ffmpeg was not found on the PATH. Install it (Windows: winget install ffmpeg; macOS: brew install ffmpeg; Linux: your package manager, e.g. apt install ffmpeg or dnf install ffmpeg) or pass --ffmpeg PATH.";

/// The arguments that turn raw RGB frames on standard input into an H.264 file (no sound yet).
pub fn encode_args(enc: Encoder, w: u32, h: u32, fps: u32, out: &Path) -> Vec<String> {
    let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24"].map(String::from).into();
    a.extend(["-video_size".to_string(), format!("{w}x{h}"), "-framerate".into(), fps.to_string(), "-i".into(), "-".into(), "-an".into()]);
    a.extend(enc.args(w, h, fps));
    a.extend(["-pix_fmt", "yuv420p"].map(String::from));
    a.push(out.to_string_lossy().into_owned());
    a
}

/// The inputs of the final file.
pub struct MuxIn<'a> {
    pub video: &'a Path,
    pub audio: Option<&'a Path>,
    pub subs: Option<&'a Path>,
    pub meta: &'a Path,
    /// the video's source: an encoded file (copied) or an image sequence pattern at `fps`
    pub images: Option<u32>,
    pub enc: Encoder,
    pub size: (u32, u32),
}

/// The arguments that put the picture, the sound, the subtitles and the
/// chapters together into an MP4 that plays everywhere (yuv420p, the index
/// at the front).
pub fn mux_args(m: &MuxIn, out: &Path) -> Vec<String> {
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-y"].map(String::from).into();
    if let Some(fps) = m.images {
        a.extend(["-framerate".to_string(), fps.to_string()]);
    }
    a.extend(["-i".to_string(), s(m.video)]);
    let mut k = 1;
    let audio = m.audio.map(|p| {
        a.extend(["-i".to_string(), s(p)]);
        k += 1;
        k - 1
    });
    let subs = m.subs.map(|p| {
        a.extend(["-i".to_string(), s(p)]);
        k += 1;
        k - 1
    });
    a.extend(["-f".to_string(), "ffmetadata".into(), "-i".into(), s(m.meta)]);
    let meta = k;
    a.extend(["-map".to_string(), "0:v:0".into()]);
    if let Some(i) = audio {
        a.extend(["-map".to_string(), format!("{i}:a:0")]);
    }
    if let Some(i) = subs {
        a.extend(["-map".to_string(), format!("{i}:s:0")]);
    }
    a.extend(["-map_metadata".to_string(), meta.to_string(), "-map_chapters".into(), meta.to_string()]);
    match m.images {
        Some(fps) => {
            a.extend(m.enc.args(m.size.0, m.size.1, fps));
            a.extend(["-pix_fmt", "yuv420p"].map(String::from));
        }
        None => a.extend(["-c:v", "copy"].map(String::from)),
    }
    if audio.is_some() {
        a.extend(["-c:a", "aac", "-b:a", "192k"].map(String::from));
    }
    if subs.is_some() {
        a.extend(["-c:s", "mov_text", "-metadata:s:s:0", "language=eng"].map(String::from));
    }
    // (no -shortest: the sound is exactly as long as the picture, and ffmpeg
    // counts the subtitle track too, which ends with the last caption)
    a.extend(["-movflags", "+faststart"].map(String::from));
    a.push(s(out));
    a
}

/// A command line to show (not to run: arguments with spaces quoted for a shell).
pub fn shown_command(prog: &str, args: &[String]) -> String {
    std::iter::once(prog.to_string())
        .chain(args.iter().map(|a| if a.is_empty() || a.contains(|c: char| c.is_whitespace() || "\"'$`\\&|;<>()*?!#".contains(c)) { format!("\"{}\"", a.replace('\\', "\\\\").replace('"', "\\\"")) } else { a.clone() }))
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------- the result

/// The scenery's waits, for the summary.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tiles {
    /// Frames drawn again while tiles came in.
    pub held_frames: u64,
    /// Frames kept with tiles still missing, after the time limit, and the most missing at once.
    pub timed_out_frames: u64,
    pub max_missing: usize,
    pub waited_s: f64,
}

/// The narration: whether there was a voice, and where each line landed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Narration {
    pub voice: bool,
    /// Why not, when there is none.
    pub note: Option<String>,
    pub lines: Vec<Heard>,
}

/// What a video job made.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub ok: bool,
    /// The MP4 (or, without ffmpeg, the folder of frames).
    pub path: Option<PathBuf>,
    pub bytes: u64,
    pub duration_s: f64,
    pub frames: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub encoder: Option<String>,
    pub title: String,
    pub cifp_cycle: Option<String>,
    pub subtitles: Option<PathBuf>,
    pub chapters_file: Option<PathBuf>,
    pub chapters: Vec<Mark>,
    pub narration: Narration,
    pub tiles: Tiles,
    /// Wall-clock seconds to draw a kept frame, on average, and in all.
    pub sec_per_frame: f64,
    pub wall_s: f64,
    /// What is missing or approximate (tiles, narration, the encoder), said plainly.
    pub missing: Vec<String>,
    /// Without ffmpeg: the command that makes the MP4 from what was written.
    pub ffmpeg_command: Option<String>,
    pub error: Option<String>,
    /// The flight's debrief (approachdebrief.rs), when the video lasted to the
    /// flight's end; of the trainer's own flying, as the video shows.
    #[serde(default)]
    pub debrief: Option<crate::approachdebrief::Debrief>,
}

/// One line of progress.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    /// "loading" (the flight starting), "scenery" (waiting for the first
    /// frame's tiles), "render" (frames being kept)
    pub stage: String,
    pub frame: u64,
    /// Frames in all, when known (a `max_seconds` job).
    pub frames: Option<u64>,
    pub video_s: f64,
    pub sec_per_frame: f64,
    pub phase: String,
}

// ---------------------------------------------------------------- running a job

/// How long a cancelled run has to stop before it is killed (s).
const STOP_GRACE: std::time::Duration = std::time::Duration::from_secs(3);

/// Runs a job in a run of the game of its own (this executable, or `exe`),
/// with no window shown, and reports each line of progress; `cancel` set
/// stops it. On Linux with no display it runs under `xvfb-run` when that is
/// installed.
pub fn render(job: &Job, exe: Option<&Path>, cancel: &std::sync::atomic::AtomicBool, progress: impl FnMut(&Progress)) -> anyhow::Result<Summary> {
    follow(spawn(job, exe)?, cancel, progress)
}

/// A job's run followed to its end: its progress lines handed on and its summary
/// taken. `cancel` is looked at four times a second, whether the run says
/// anything or not; once set, the run is stopped with all it started (its X
/// server and the game under `xvfb-run`: `stop_tree`).
fn follow(mut child: std::process::Child, cancel: &std::sync::atomic::AtomicBool, mut progress: impl FnMut(&Progress)) -> anyhow::Result<Summary> {
    let out = child.stdout.take().ok_or_else(|| anyhow::anyhow!("no output from the video run"))?;
    let err = child.stderr.take();
    // (the run's log, kept to say why if it fails)
    let tail = std::sync::Arc::new(parking_lot::Mutex::new(std::collections::VecDeque::<String>::new()));
    let t2 = tail.clone();
    let logger = err.map(|e| {
        std::thread::spawn(move || {
            for l in std::io::BufReader::new(e).lines().map_while(Result::ok) {
                let mut t = t2.lock();
                t.push_back(l);
                if t.len() > 40 {
                    t.pop_front();
                }
            }
        })
    });
    let (tx, rx) = crossbeam_channel::unbounded::<String>();
    std::thread::spawn(move || {
        for l in std::io::BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    let mut summary: Option<Summary> = None;
    loop {
        if cancel.load(std::sync::atomic::Ordering::SeqCst) {
            fablegame::mcp::video::stop_tree(&mut child, STOP_GRACE);
            anyhow::bail!("cancelled");
        }
        let line = match rx.recv_timeout(std::time::Duration::from_millis(250)) {
            Ok(l) => l,
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => continue,
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
        };
        if let Some(j) = line.strip_prefix("progress ") {
            if let Ok(p) = serde_json::from_str::<Progress>(j) {
                progress(&p);
            }
        } else if line.starts_with('{') {
            if let Ok(s) = serde_json::from_str::<Summary>(&line) {
                summary = Some(s);
            }
        }
    }
    let status = child.wait()?;
    if let Some(l) = logger {
        let _ = l.join();
    }
    match summary {
        Some(s) if status.success() && s.ok => Ok(s),
        Some(s) => anyhow::bail!("{}", s.error.unwrap_or_else(|| format!("the video run failed ({status})"))),
        None => {
            let t = tail.lock();
            anyhow::bail!("the video run ended without a result ({status}): {}", t.iter().rev().take(6).rev().cloned().collect::<Vec<_>>().join(" | "))
        }
    }
}

/// The child run of a job, its output piped.
pub fn spawn(job: &Job, exe: Option<&Path>) -> anyhow::Result<std::process::Child> {
    let exe = match exe {
        Some(e) => e.to_path_buf(),
        None => std::env::current_exe()?,
    };
    let args = job.args();
    let display = std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
    let xvfb = (cfg!(target_os = "linux") && !display).then(|| std::env::var_os("PATH").and_then(|p| find_in(&p, &["xvfb-run"]))).flatten();
    let mut cmd = match xvfb {
        Some(x) => {
            let mut c = Command::new(x);
            c.arg("-a").arg("-s").arg(format!("-screen 0 {}x{}x24", job.video.width, job.video.height)).arg(&exe);
            c
        }
        None => Command::new(&exe),
    };
    cmd.args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // (its own process group: a cancel stops xvfb-run's X server and the game with it)
    fablegame::mcp::video::own_group(&mut cmd);
    Ok(cmd.spawn()?)
}

// ---------------------------------------------------------------- in the game: the run that makes the video

use crate::approachfly::Phase;
use crate::i18n::{t, tr};

/// Where the run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The flight loading, the aircraft's shaders building, the scenery coming in.
    Waiting,
    /// Frames being kept.
    Rolling,
    Done,
}

/// Where the frames go.
enum Sink {
    Ffmpeg { child: std::process::Child, stdin: std::process::ChildStdin, file: PathBuf },
    Images { dir: PathBuf },
}

/// The video being made, in the run of the game that makes it (`--approach-video`).
pub(crate) struct Recorder {
    pub opts: Opts,
    stage: Stage,
    /// frames kept
    pub frame: u64,
    /// the moment is drawn again (the scenery is not in yet)
    hold: bool,
    /// this frame is kept
    grab: bool,
    gate: TileGate,
    parts: PathBuf,
    sink: Option<Sink>,
    wav: Option<Wav>,
    ffmpeg: Option<PathBuf>,
    encoder: Option<Encoder>,
    /// the coach's clock at the first frame
    /// the coach's clock at each kept frame
    clock: Vec<f64>,
    started: std::time::Instant,
    last_kept: Option<std::time::Instant>,
    /// wall-clock seconds spent on the kept frames since the first
    kept_s: f64,
    last_progress: std::time::Instant,
    /// the narration: when (s of video), how long, what
    said: Vec<(f64, f64, String)>,
    busy_until: f64,
    voice_note: Option<String>,
    /// the frame at which the flight ended
    ended_at: Option<u64>,
    missing: Vec<String>,
    /// the head's turn towards the runway, eased (rad)
    look: f64,
    shot: View,
    error: Option<String>,
}

impl Recorder {
    pub fn new(opts: Opts) -> Recorder {
        let parts = parts_dir(&opts.out);
        Recorder { gate: TileGate::new(opts.tile_timeout_s), opts, stage: Stage::Waiting, frame: 0, hold: false, grab: false, parts, sink: None, wav: None, ffmpeg: None, encoder: None, clock: Vec::new(), started: std::time::Instant::now(), last_kept: None, kept_s: 0.0, last_progress: std::time::Instant::now(), said: Vec::new(), busy_until: 0.0, voice_note: None, ended_at: None, missing: Vec::new(), look: 0.0, shot: View::Cockpit, error: None }
    }

    /// Seconds of video so far.
    pub fn video_t(&self) -> f64 {
        self.frame as f64 * self.opts.dt()
    }

    /// The scale the interface is drawn at: as on a 1080-line screen whatever the size.
    pub fn ppp(&self) -> f32 {
        self.opts.height as f32 / 1080.0
    }

    /// The parts folder, ffmpeg and its encoder, the sound file: before the first frame.
    fn begin(&mut self) -> Result<(), String> {
        if let Some(d) = self.opts.out.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        std::fs::create_dir_all(&self.parts).map_err(|e| format!("{}: {e}", self.parts.display()))?;
        self.wav = Some(Wav::create(&self.parts.join("audio.wav"), RATE).map_err(|e| e.to_string())?);
        self.ffmpeg = find_ffmpeg(self.opts.ffmpeg.as_deref());
        match &self.ffmpeg {
            Some(f) => {
                let list = Command::new(f).args(["-hide_banner", "-encoders"]).stdin(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
                self.encoder = choose_encoder(&list);
                if self.encoder.is_none() {
                    self.missing.push(format!("{} has no H.264 encoder (libx264, libopenh264 or a hardware one): the frames are saved instead", f.display()));
                }
            }
            None => self.missing.push(NO_FFMPEG.into()),
        }
        let (w, h, fps) = (self.opts.width, self.opts.height, self.opts.fps);
        self.sink = Some(match (&self.ffmpeg, self.encoder) {
            (Some(f), Some(enc)) => {
                let file = self.parts.join("video.mp4");
                let mut child = Command::new(f).args(encode_args(enc, w, h, fps, &file)).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::inherit()).spawn().map_err(|e| format!("{}: {e}", f.display()))?;
                let stdin = child.stdin.take().ok_or("ffmpeg took no input")?;
                Sink::Ffmpeg { child, stdin, file }
            }
            _ => {
                let dir = self.parts.join("frames");
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                Sink::Images { dir }
            }
        });
        Ok(())
    }

    /// One frame, kept.
    fn put(&mut self, img: &image::RgbImage) -> Result<(), String> {
        match self.sink.as_mut() {
            Some(Sink::Ffmpeg { stdin, .. }) => stdin.write_all(img.as_raw()).map_err(|e| format!("ffmpeg stopped taking frames: {e}")),
            Some(Sink::Images { dir }) => img.save(dir.join(format!("f{:06}.jpg", self.frame))).map_err(|e| e.to_string()),
            None => Err("no output".into()),
        }
    }
}

/// The folder of a video's parts while it is made (beside it, hidden).
pub fn parts_dir(out: &Path) -> PathBuf {
    let stem = out.file_stem().map_or("video".into(), |s| s.to_string_lossy().into_owned());
    out.with_file_name(format!(".{stem}.parts"))
}

/// `--approach-video` with `--pick-approach`: the flight's airport, approach and
/// transition found from the words, as the start screen would pick them.
pub(crate) fn resolve_pick(args: &mut crate::cli::Args) -> Result<(), String> {
    use crate::approachpick::{resolve, Resolved};
    let (q, rwy, trans) = args.pick_approach.take().ok_or("no words to find the approach from")?;
    let s = args.fly_approach.as_mut().ok_or("no flight")?;
    match resolve(&q, rwy.as_deref()) {
        Resolved::Found(c) => {
            s.airport = c.airport;
            s.approach = c.approach;
            s.transition = match trans.map(|t| t.to_ascii_uppercase()) {
                Some(t) if t == "NONE" || t == "-" => None,
                Some(t) => Some(t),
                None => c.transition,
            };
            args.video_pick = false;
            Ok(())
        }
        Resolved::Airports(hits) => Err(format!("\"{q}\" fits several airports: {}", hits.iter().map(|h| format!("{} ({}, {})", h.ident, h.name, h.city)).collect::<Vec<_>>().join("; "))),
        Resolved::Runway { airport, asked, runways } if asked.is_empty() => Err(format!("{airport} has no approach the trainer can fly (runways with one: {})", runways.join(", "))),
        Resolved::Runway { airport, asked, runways } => Err(format!("{airport} has no approach to runway {asked}; these runways have one: {}", runways.join(", "))),
        Resolved::Approaches { airport, asked, approaches } => Err(format!("{airport} has \"{asked}\" approaches to several runways: {}", approaches.iter().map(|a| format!("{} ({})", a.name, a.title)).collect::<Vec<_>>().join("; "))),
        Resolved::NoApproach { airport, asked, approaches } => Err(format!("{airport} has no \"{asked}\" approach; it has: {}", approaches.iter().map(|a| format!("{} ({})", a.name, a.title)).collect::<Vec<_>>().join("; "))),
        Resolved::Runways { airport, asked, approaches } => Err(format!("{airport}: more than one runway named ({}): {}", asked.join(", "), approaches.iter().map(|a| format!("{} ({})", a.name, a.title)).collect::<Vec<_>>().join("; "))),
        Resolved::NoPlace => Err(format!("\"{q}\" names no airport")),
        Resolved::NoAirport => Err(format!("no airport found for \"{q}\"")),
    }
}

/// Set by the run at its end: what the process exits with.
static EXIT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

pub fn exit_code() -> i32 {
    EXIT.load(std::sync::atomic::Ordering::SeqCst)
}

fn say_progress(p: &Progress) {
    use std::io::Write;
    if let Ok(j) = serde_json::to_string(p) {
        let mut out = std::io::stdout().lock();
        // the caller gone (its end of the pipe closed: cancelled, or the
        // xvfb-run wrapper killed): stop rather than render for nobody.
        if writeln!(out, "progress {j}").and_then(|_| out.flush()).is_err() {
            std::process::exit(3);
        }
    }
}

impl crate::Game {
    /// The coach's clock now, as the coach reads it (approachcoach.rs `coach_frame`).
    fn coach_clock(&self) -> Option<f64> {
        let ses = self.trainer.as_ref()?;
        Some(ses.flyer.time() + ses.stopped_at.map_or(0.0, |at| (self.time - at).max(0.0)))
    }

    /// The scenery still on its way: tiles asked for and not in, and the photo tiles.
    fn video_pending(&self) -> usize {
        let photo = self.world.photo();
        self.world.stats.1 + self.world.queued() + if photo.active { photo.stats.2 } else { 0 }
    }

    /// The top of a frame of the video run: the step of simulated time this
    /// frame takes (none while the flight loads or a moment is drawn again),
    /// and the camera for the frame.
    pub(crate) fn video_dt(&mut self, raw_dt: f64) -> Option<f64> {
        let v = self.video.as_ref()?;
        let dt = v.opts.dt();
        let stage = v.stage;
        let hold = v.hold;
        // the loading screen's clock runs as usual; then nothing moves until the first frame.
        let step = match stage {
            Stage::Waiting if self.loading.is_some() || self.trainer.is_none() => raw_dt.min(0.25),
            Stage::Waiting | Stage::Done => 0.0,
            Stage::Rolling if hold => 0.0,
            Stage::Rolling => dt,
        };
        self.warp = 1;
        self.video_camera(if stage == Stage::Rolling && !hold { dt } else { 0.0 });
        Some(step)
    }

    /// The camera for the frame about to be drawn: the shot (seat or chase),
    /// the head turned towards the runway on final, and its sway if asked for.
    fn video_camera(&mut self, dt: f64) {
        let Some(v) = self.video.as_ref() else { return };
        let t = v.video_t();
        let starts: Vec<f64> = self.trainer.as_ref().map(|s| s.coach.chapters().iter().map(|c| clock_to_video(&v.clock, v.opts.fps, c.t)).collect()).unwrap_or_default();
        let shot = shot_at(v.opts.view, t, &starts);
        let sway = v.opts.head_motion;
        let was = v.shot;
        // the runway: its bearing off the nose and how far, on the final.
        let mut want = 0.0;
        if let Some(ses) = self.trainer.as_ref().filter(|s| matches!(s.flyer.phase(), Phase::Final | Phase::Landing)) {
            if let Some(rw) = ses.flyer.plan.final_app.runway.as_ref() {
                let (la, lo) = rw.game_threshold.unwrap_or(rw.threshold);
                let thr = crate::geo::lla_to_pos(la.to_radians(), lo.to_radians(), crate::geo::pos_to_lla(self.plane.pos).2);
                let rel = self.plane.rot.inverse() * (thr - self.plane.pos);
                let off = rel.x.atan2(-rel.z).to_degrees();
                let nm = (thr - self.plane.pos).length() / 1852.0;
                want = runway_look(off, nm);
                if v.frame % 60 == 0 && dt > 0.0 {
                    log::info!("video frame {}: runway {off:.1} deg off the nose, {nm:.2} NM, head {:.1} deg", v.frame, v.look.to_degrees());
                }
            }
        }
        let v = self.video.as_mut().expect("video");
        // (slowly: a head that chases every wobble of the nose looks like a camera operator's)
        v.look += (want - v.look) * (1.0 - (-dt * 0.35).exp());
        v.shot = shot;
        let (sy, sp) = if sway { head_sway(t) } else { (0.0, 0.0) };
        let look = v.look;
        match shot {
            View::Chase => {
                self.cam_mode = 0;
                if was != View::Chase {
                    // a cut: the camera straight to its place behind.
                    self.cam_dir = -self.plane.forward();
                    self.cam_pos = self.plane.pos - self.plane.forward() * self.spec.cam_dist;
                    (self.cam_yaw, self.cam_pitch) = (0.0, 0.12);
                }
            }
            _ => {
                self.cam_mode = 1;
                (self.cam_yaw, self.cam_pitch) = (look + sy, SEAT_PITCH + sp);
            }
        }
    }

    /// Before the frame is drawn: whether it is kept, once the flight is up and the scenery in.
    pub(crate) fn video_grab(&mut self) -> bool {
        let pending = self.video_pending();
        let ready = self.trainer.is_some() && self.loading.is_none() && self.r.aircraft_prep().is_none() && !self.pause_open;
        let failed_start = self.trainer.is_none() && self.pending_trainer.is_none();
        let Some(v) = self.video.as_mut() else { return false };
        v.grab = false;
        let now = v.started.elapsed().as_secs_f64();
        match v.stage {
            Stage::Waiting => {
                // (said while it loads too: a caller can cancel, and a run whose caller has gone stops)
                if v.last_progress.elapsed().as_secs_f64() > 2.0 {
                    v.last_progress = std::time::Instant::now();
                    let stage = if ready { "scenery" } else { "loading" };
                    say_progress(&Progress { stage: stage.into(), frames: v.opts.max_seconds.map(|s| (s * v.opts.fps as f64).round() as u64), ..Default::default() });
                }
                if failed_start && now > 3.0 {
                    v.error = Some(if self.status.is_empty() { "the approach could not be started".into() } else { self.status.clone() });
                    v.stage = Stage::Done;
                    return false;
                }
                if !ready {
                    return false;
                }
                match v.gate.observe(pending, now) {
                    Gate::Wait => false,
                    g => {
                        if let Gate::TimedOut(n) = g {
                            v.missing.push(format!("the first frame was kept with {n} scenery tiles still loading"));
                        }
                        if let Err(e) = v.begin() {
                            v.error = Some(e);
                            v.stage = Stage::Done;
                            return false;
                        }
                        v.stage = Stage::Rolling;
                        v.grab = true;
                        true
                    }
                }
            }
            Stage::Rolling => {
                let g = v.gate.observe(pending, now);
                v.hold = g == Gate::Wait;
                v.grab = !v.hold;
                v.grab
            }
            Stage::Done => false,
        }
    }

    /// After the frame is drawn: the picture and its sound kept, the progress
    /// said, and the end of the video seen to.
    pub(crate) fn video_after(&mut self) {
        let grabbed = self.r.grabbed.take();
        let ended = self.crashed || self.trainer.as_ref().is_none_or(|s| s.ended);
        let phase = self.trainer.as_ref().map(|s| format!("{:?}", s.flyer.phase())).unwrap_or_default();
        let clock = self.coach_clock();
        let Some(v) = self.video.as_mut() else { return };
        if v.stage == Stage::Done {
            self.video_finish();
            return;
        }
        if !v.grab {
            return;
        }
        let Some(img) = grabbed else {
            v.error = Some("the frame could not be read back from the GPU".into());
            self.video_finish();
            return;
        };
        let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
        if rgb.width() != v.opts.width || rgb.height() != v.opts.height {
            v.error = Some(format!("frames came out {}x{}, not {}x{}: the window could not be made that size", rgb.width(), rgb.height(), v.opts.width, v.opts.height));
            self.video_finish();
            return;
        }
        if let Err(e) = v.put(&rgb) {
            v.error = Some(e);
            self.video_finish();
            return;
        }
        // the sound of this frame (the synth settled with a second's worth first).
        let n = samples_for_frame(v.frame, v.opts.fps, RATE);
        if let Some(a) = self.audio.as_ref() {
            if v.frame == 0 {
                let _ = a.take(RATE as usize);
            }
            let s = a.take(n);
            let s = if s.len() == n { s } else { vec![[0.0; 2]; n] };
            if let Some(w) = v.wav.as_mut() {
                if let Err(e) = w.write(&s) {
                    v.error = Some(format!("the sound could not be written: {e}"));
                }
            }
        }
        v.clock.push(clock.unwrap_or_else(|| v.clock.last().map_or(0.0, |c| c + v.opts.dt())));
        let now = std::time::Instant::now();
        if let Some(l) = v.last_kept {
            v.kept_s += (now - l).as_secs_f64();
        }
        v.last_kept = Some(now);
        v.frame += 1;
        let fps = v.opts.fps as f64;
        let total = v.opts.max_seconds.map(|s| (s * fps).round() as u64);
        if ended && v.ended_at.is_none() {
            v.ended_at = Some(v.frame);
        }
        let done = total.is_some_and(|n| v.frame >= n) || v.ended_at.is_some_and(|e| v.frame >= e + (TAIL_S * fps) as u64) || v.error.is_some();
        if done || now.duration_since(v.last_progress).as_secs_f64() > 2.0 || v.frame == 1 {
            v.last_progress = now;
            let spf = if v.frame > 1 { v.kept_s / (v.frame - 1) as f64 } else { 0.0 };
            say_progress(&Progress { stage: "render".into(), frame: v.frame, frames: total, video_s: v.video_t(), sec_per_frame: spf, phase });
        }
        if done {
            v.stage = Stage::Done;
            self.video_finish();
        }
    }

    /// The coach's callout said for the video: the voice waited for, so that it
    /// lands at the callout's frame, and put on the intercom as in the game.
    pub(crate) fn video_speak(&mut self, c: &crate::approachcoach::Callout) {
        use crate::atc::tts::{Tts, COACH_VOICE};
        let Some(v) = self.video.as_mut() else { return };
        if crate::i18n::locale() != "en" {
            v.voice_note.get_or_insert_with(|| "the coach's voice speaks English only: with captions in another language the narration is left silent".into());
            return;
        }
        if !Tts::available() {
            v.voice_note.get_or_insert_with(|| "the voice pack is not installed (Settings, Sound, ATC voices, or --atc-install): the narration is silent; the captions and subtitles carry it".into());
            return;
        }
        let text = c.spoken();
        match Tts::get().say(&text, COACH_VOICE, 1.0).recv_timeout(std::time::Duration::from_secs(90)) {
            Ok(Ok(s)) => {
                let secs = s.samples.len() as f64 / s.rate.max(1) as f64;
                let at = narration_start(v.video_t(), v.busy_until);
                v.busy_until = at + secs;
                v.said.push((at, secs, text));
                if let Some(a) = self.audio.as_ref() {
                    a.radio(crate::audio::radio::Transmission::intercom(s.samples.to_vec(), s.rate, 7));
                }
            }
            Ok(Err(e)) => v.missing.push(format!("a callout could not be spoken ({e}): \"{text}\"")),
            Err(_) => v.missing.push(format!("the voice did not answer in time for \"{text}\"")),
        }
    }

    /// The end: the encoder finished, the sound, subtitles and chapters written
    /// and put together with the picture, the summary printed, the run ended.
    fn video_finish(&mut self) {
        let Some(mut v) = self.video.take() else { return };
        let len = v.video_t();
        let debrief = self.trainer.as_ref().and_then(|s| s.debrief.clone());
        let (title, plan_cycle, shown, chapters) = match self.trainer.as_ref() {
            Some(ses) => {
                let p = &ses.flyer.plan;
                let shown: Vec<(f64, f64, String)> = ses.coach.log().iter().map(|s| (s.shown_t, crate::approachcoach::linger(&s.callout), std::iter::once(s.callout.text()).chain(s.callout.why_text()).collect::<Vec<_>>().join("\n"))).collect();
                let ch: Vec<(f64, String)> = ses.coach.chapters().iter().map(|c| (c.t, c.title.text())).collect();
                (format!("{} {} · {}", p.airport, p.title, self.spec.name), p.cycle.clone(), shown, ch)
            }
            None => (String::new(), None, Vec::new(), Vec::new()),
        };
        // (on the video's own time: see clock_to_video)
        let at = |t: f64| clock_to_video(&v.clock, v.opts.fps, t);
        let shown: Vec<(f64, f64, String)> = shown.into_iter().map(|(t, linger, text)| (at(t), at(t + linger) - at(t), text)).collect();
        let chapters: Vec<(f64, String)> = chapters.into_iter().map(|(t, title)| (at(t), title)).collect();
        let mut sum = Summary { width: v.opts.width, height: v.opts.height, fps: v.opts.fps, frames: v.frame, duration_s: len, title: title.clone(), cifp_cycle: plan_cycle.as_ref().map(|c| c.ident.clone()), wall_s: v.started.elapsed().as_secs_f64(), sec_per_frame: if v.frame > 1 { v.kept_s / (v.frame - 1) as f64 } else { 0.0 }, ..Default::default() };
        sum.debrief = debrief;
        sum.tiles = Tiles { held_frames: v.gate.held, timed_out_frames: v.gate.timeouts, max_missing: v.gate.max_missing, waited_s: v.gate.waited_s };
        if v.gate.timeouts > 0 {
            v.missing.push(format!("{} frames were kept with scenery still loading after {:.0} s (at most {} tiles)", v.gate.timeouts, v.opts.tile_timeout_s, v.gate.max_missing));
        }
        let result = (|| -> Result<(), String> {
            if let Some(e) = v.error.take() {
                return Err(e);
            }
            if v.frame == 0 {
                return Err("no frame was made".into());
            }
            let sink = v.sink.take().ok_or("no output")?;
            let audio = v.parts.join("audio.wav");
            if let Some(w) = v.wav.take() {
                w.finish().map_err(|e| format!("the sound: {e}"))?;
            }
            // the narration found in the sound.
            sum.narration.voice = !v.said.is_empty();
            sum.narration.note = v.voice_note.clone();
            // (a line begun after the last frame is not in the video, and not checked)
            let said: Vec<_> = v.said.iter().filter(|s| s.0 < len).cloned().collect();
            if let Some((x, rate)) = read_wav_mono(&audio) {
                sum.narration.lines = check_narration(&x, rate, &said);
            }
            if let Some(n) = &v.voice_note {
                v.missing.push(n.clone());
            }
            // the subtitles, the chapters.
            let c = cues(&shown, 0.0, len);
            let m = marks(&chapters, 0.0, len);
            let stem = v.opts.out.file_stem().map_or("video".into(), |s| s.to_string_lossy().into_owned());
            let side = |ext: &str| v.opts.out.with_file_name(format!("{stem}.{ext}"));
            let srt_p = side("srt");
            // (never over an earlier run's: the name was taken free of them all, `taken`)
            write_new(&srt_p, srt(&c).as_bytes())?;
            write_new(&side("vtt"), vtt(&c).as_bytes())?;
            let ch_p = side("chapters.json");
            write_new(&ch_p, serde_json::to_string_pretty(&m).unwrap_or_default().as_bytes())?;
            write_new(&side("chapters.txt"), chapters_text(&m).as_bytes())?;
            let comment = match &plan_cycle {
                Some(cy) => t!("video.notice_line", cycle = cy.ident.as_str()),
                None => tr("video.notice_line_generated").to_string(),
            };
            let meta = v.parts.join("chapters.ffmeta");
            std::fs::write(&meta, ffmetadata(&title, &comment, &m)).map_err(|e| e.to_string())?;
            sum.subtitles = Some(srt_p.clone());
            sum.chapters_file = Some(ch_p);
            sum.chapters = m;
            let subs = (!c.is_empty()).then_some(srt_p.as_path());
            match sink {
                Sink::Ffmpeg { mut child, stdin, file } => {
                    drop(stdin);
                    let st = child.wait().map_err(|e| e.to_string())?;
                    if !st.success() {
                        return Err(format!("ffmpeg could not encode the frames ({st})"));
                    }
                    let ff = v.ffmpeg.clone().ok_or("no ffmpeg")?;
                    let enc = v.encoder.unwrap_or(Encoder::X264);
                    let args = mux_args(&MuxIn { video: &file, audio: Some(&audio), subs, meta: &meta, images: None, enc, size: (v.opts.width, v.opts.height) }, &v.opts.out);
                    let st = Command::new(&ff).args(&args).stdin(Stdio::null()).status().map_err(|e| e.to_string())?;
                    if !st.success() {
                        return Err(format!("ffmpeg could not put the video together ({st})"));
                    }
                    sum.encoder = Some(enc.name().into());
                    sum.bytes = std::fs::metadata(&v.opts.out).map_or(0, |m| m.len());
                    sum.path = Some(v.opts.out.clone());
                    let _ = std::fs::remove_dir_all(&v.parts);
                }
                Sink::Images { dir } => {
                    // the frames kept, beside the video's name, with the command to make it.
                    let keep = v.opts.out.with_file_name(format!("{stem}_frames"));
                    keep_parts(&v.parts, &keep)?;
                    let rel = |p: &Path| keep.join(p.strip_prefix(&v.parts).unwrap_or(p));
                    let pattern = rel(&dir).join("f%06d.jpg");
                    let (a, s, mt) = (rel(&audio), subs.map(|_| srt_p.clone()), rel(&meta));
                    let args = mux_args(&MuxIn { video: &pattern, audio: Some(&a), subs: s.as_deref(), meta: &mt, images: Some(v.opts.fps), enc: Encoder::X264, size: (v.opts.width, v.opts.height) }, &v.opts.out);
                    let cmd = shown_command("ffmpeg", &args);
                    let _ = std::fs::write(keep.join("make-video.txt"), format!("{NO_FFMPEG}\n\nThen, to make the MP4:\n\n{cmd}\n"));
                    sum.ffmpeg_command = Some(cmd);
                    sum.path = Some(keep);
                }
            }
            Ok(())
        })();
        match result {
            Ok(()) => sum.ok = sum.path.as_ref().is_some_and(|p| p.extension().is_some_and(|e| e == "mp4")),
            Err(e) => {
                sum.error = Some(e);
                if let Some(Sink::Ffmpeg { mut child, .. }) = v.sink.take() {
                    let _ = child.kill();
                }
            }
        }
        if sum.error.is_none() && !sum.ok {
            // (no MP4, but the makings of one: where they are, said with the reason)
            sum.error = Some(match &sum.path {
                Some(p) => format!("{NO_FFMPEG} The frames, sound and subtitles are kept in {}, with make-video.txt giving the command that joins them.", p.display()),
                None => NO_FFMPEG.into(),
            });
        }
        sum.missing = v.missing;
        println!("{}", serde_json::to_string(&sum).unwrap_or_else(|_| "{}".into()));
        EXIT.store(if sum.ok { 0 } else { 1 }, std::sync::atomic::Ordering::SeqCst);
        self.quit_why = "video done";
        self.quit = true;
    }

    /// What the video draws over the picture: the title card, the captions,
    /// the standing notice. (The gates, the strip and the plate are the trainer's own.)
    pub(crate) fn video_overlays(&mut self, ctx: &egui::Context) {
        use crate::menu;
        use egui::{Align2, Color32, FontId, RichText};
        let Some(v) = self.video.as_ref() else { return };
        let Some(ses) = self.trainer.as_ref() else { return };
        let t = v.video_t();
        let o = v.opts.overlays;
        let plan = &ses.flyer.plan;
        let screen = ctx.content_rect();
        let cycle_line = match &plan.cycle {
            Some(c) => t!("video.notice_line", cycle = c.ident.as_str()),
            None => tr("video.notice_line_generated").to_string(),
        };
        // the captions: the coach's card at the bottom, as a lower third.
        if o.coach {
            if let Some((c, age)) = ses.coach.current() {
                let fade = (age / 0.3).clamp(0.0, 1.0) as f32;
                let w = (screen.width() * 0.62).min(1180.0);
                egui::Area::new(egui::Id::unique("video_caption")).anchor(Align2::CENTER_BOTTOM, [0.0, -screen.height() * 0.06]).interactable(false).show(ctx, |ui| {
                    ui.multiply_opacity(fade);
                    egui::Frame::new().fill(Color32::from_black_alpha(165)).corner_radius(8).inner_margin(egui::Margin::symmetric(22, 14)).show(ui, |ui| {
                        ui.set_max_width(w);
                        ui.spacing_mut().item_spacing.y = 6.0;
                        let col = match c.priority {
                            crate::approachcoach::Priority::Urgent => menu::ACCENT,
                            _ => Color32::WHITE,
                        };
                        ui.add(egui::Label::new(RichText::new(c.text()).font(menu::medium(30.0)).color(col)).wrap());
                        for line in c.why_text() {
                            ui.add(egui::Label::new(RichText::new(line).font(menu::medium(21.0)).color(Color32::from_gray(205))).wrap());
                        }
                    });
                });
            }
        }
        // the standing line, small, bottom left.
        if o.notice && title_alpha(t) <= 0.0 {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("video_notice")));
            let at = screen.left_bottom() + egui::vec2(16.0, -12.0);
            p.text(at + egui::vec2(1.0, 1.0), Align2::LEFT_BOTTOM, &cycle_line, FontId::proportional(15.0), Color32::from_black_alpha(200));
            p.text(at, Align2::LEFT_BOTTOM, &cycle_line, FontId::proportional(15.0), Color32::from_white_alpha(215));
        }
        // the title card: the airport, the approach, the aircraft, the data, and what this is not.
        let a = title_alpha(t);
        if a > 0.0 {
            let db = crate::airports::Db::get();
            let apt_name = db.find(&plan.airport).map(|i| db.apts[i as usize].name.clone()).unwrap_or_default();
            let via = plan.transition.as_ref().map(|tr_| t!("trainer.via", tr_.as_str()));
            let ending = match (ses.setup.surprise, ses.setup.ending) {
                (Some(_), _) => tr("video.ending_maybe"),
                (None, crate::approachfly::Ending::Missed) => tr("video.ending_missed"),
                _ => tr("video.ending_land"),
            };
            let m = ses.flyer.minimums;
            let kind = if m.kind == crate::approachfly::MinimumsKind::Decision { "DA" } else { "MDA" };
            let mins = if m.source == crate::approachfly::MinimumsSource::Entered { t!("video.min_entered", kind = kind, ft = format!("{:.0}", m.ft)) } else { t!("video.min_default", kind = kind, ft = format!("{:.0}", m.ft)) };
            let data = match &plan.cycle {
                Some(c) => t!("trainer.cycle", c.ident.as_str(), c.from.as_str(), c.to.as_str()),
                None => tr("trainer.generated").to_string(),
            };
            let rendered = t!("video.rendered", date = today(), version = env!("CARGO_PKG_VERSION"));
            egui::Area::new(egui::Id::unique("video_title")).anchor(Align2::CENTER_CENTER, [0.0, -screen.height() * 0.08]).interactable(false).order(egui::Order::Foreground).show(ctx, |ui| {
                ui.multiply_opacity(a);
                egui::Frame::new().fill(Color32::from_rgba_unmultiplied(8, 12, 18, 215)).corner_radius(10).inner_margin(egui::Margin::symmetric(40, 28)).show(ui, |ui| {
                    ui.set_width((screen.width() * 0.56).min(1060.0));
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.label(RichText::new(format!("{} · {}", plan.airport, apt_name)).font(menu::semibold(24.0)).color(menu::DIM));
                    ui.add(egui::Label::new(RichText::new(&plan.title).font(menu::bold(52.0)).color(Color32::WHITE)).wrap());
                    let mut sub = vec![self.spec.name.to_string(), ending.to_string()];
                    if let Some(v) = via {
                        sub.insert(0, v);
                    }
                    ui.label(RichText::new(sub.join(" · ")).font(menu::medium(24.0)).color(menu::TEXT));
                    ui.add_space(6.0);
                    for l in [data, mins] {
                        ui.add(egui::Label::new(RichText::new(l).font(menu::medium(19.0)).color(menu::TEXT)).wrap());
                    }
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(tr("video.notice")).font(menu::bold(26.0)).color(menu::ACCENT)).wrap());
                    ui.add(egui::Label::new(RichText::new(tr("trainer.not_nav")).font(menu::medium(18.0)).color(menu::TEXT)).wrap());
                    ui.label(RichText::new(rendered).font(menu::medium(15.0)).color(menu::DIM));
                });
            });
        }
        ctx.request_repaint();
    }
}

// ---------------------------------------------------------------- in the game: "Save as video"

/// A job running in a run of its own, watched from the game.
pub struct Running {
    pub out: PathBuf,
    state: std::sync::Arc<parking_lot::Mutex<Progress>>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<anyhow::Result<Summary>>>,
}

/// What came of the last job.
#[derive(Clone, Debug)]
pub enum Outcome {
    Saved(Summary),
    Failed(String),
    Cancelled,
}

/// The "Save as video" window's choices, and the job it started.
pub struct Panel {
    pub open: bool,
    /// an index of `SIZES`
    pub size: usize,
    pub fps: u32,
    /// from the final approach fix, else the whole approach
    pub from_faf: bool,
    pub view: View,
    pub overlays: Overlays,
    pub running: Option<Running>,
    pub last: Option<Outcome>,
}

impl Default for Panel {
    fn default() -> Panel {
        Panel { open: false, size: 1, fps: 30, from_faf: true, view: View::Cockpit, overlays: Overlays::training(), running: None, last: None }
    }
}

impl Panel {
    /// Starts a job on a thread of its own; the game goes on.
    pub fn start(&mut self, mut job: Job) {
        // the name taken at once (its parts folder made): never an earlier run's files, nor another run's.
        match reserve(&job.video.out) {
            Ok(p) => job.video.out = p,
            Err(e) => {
                self.last = Some(Outcome::Failed(e));
                return;
            }
        }
        let state = std::sync::Arc::new(parking_lot::Mutex::new(Progress { stage: "start".into(), ..Default::default() }));
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (st, cn) = (state.clone(), cancel.clone());
        let out = job.video.out.clone();
        let handle = std::thread::Builder::new()
            .name("approach-video".into())
            .spawn(move || render(&job, None, &cn, |p| *st.lock() = p.clone()))
            .ok();
        self.last = None;
        self.running = Some(Running { out, state, cancel, handle });
    }

    pub fn cancel(&mut self) {
        if let Some(r) = &self.running {
            r.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// Takes in a job that has finished.
    pub fn poll(&mut self) {
        let done = self.running.as_ref().is_some_and(|r| r.handle.as_ref().is_none_or(|h| h.is_finished()));
        if !done {
            return;
        }
        let Some(mut r) = self.running.take() else { return };
        let cancelled = r.cancel.load(std::sync::atomic::Ordering::SeqCst);
        self.last = Some(match r.handle.take().map(|h| h.join()) {
            Some(Ok(Ok(s))) => Outcome::Saved(s),
            _ if cancelled => {
                // (what the run had made so far goes)
                let _ = std::fs::remove_dir_all(parts_dir(&r.out));
                Outcome::Cancelled
            }
            Some(Ok(Err(e))) => {
                // (an empty parts folder goes; one with frames in it is left, and its name is not used again)
                let _ = std::fs::remove_dir(parts_dir(&r.out));
                Outcome::Failed(e.to_string())
            }
            _ => Outcome::Failed("the video job stopped".into()),
        });
    }

    pub fn progress(&self) -> Option<Progress> {
        self.running.as_ref().map(|r| r.state.lock().clone())
    }
}

/// Where the "Save as video" window takes its flight from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// The start screen's choices.
    Picker,
    /// The trainer flight just flown (its debrief).
    Flight,
}

impl crate::Game {
    /// The job for the flight the window is about, its file in the Videos folder.
    fn video_job(&mut self, from: From) -> Option<(Job, bool)> {
        let p = &self.trainer_ui.video;
        let (w, h) = SIZES[p.size.min(SIZES.len() - 1)];
        let (setup, aircraft, weather, hand) = match from {
            From::Picker => {
                let s = self.trainer_ui.pick.setup()?;
                let hand = s.mode == crate::approachfly::Mode::Hand;
                (s, self.trainer_ui.pick.aircraft.clone(), Some(self.trainer_ui.pick.weather.to_string()), hand)
            }
            From::Flight => {
                let ses = self.trainer.as_ref()?;
                let s = ses.setup.clone();
                let hand = s.mode == crate::approachfly::Mode::Hand || ses.flyer.is_hand();
                let weather = s.weather_given.then(|| self.trainer_ui.prefs.weather.clone());
                (s, self.spec.keys.first().copied().unwrap_or("c172").to_string(), weather, hand)
            }
        };
        let name = file_name(&setup.airport, &setup.approach, &today());
        let out = free_path(&default_dir(), &name, taken);
        let mut video = Opts::new(out);
        (video.width, video.height, video.fps, video.view, video.overlays) = (w, h, p.fps, p.view, p.overlays);
        let ending = match (setup.surprise, setup.ending) {
            (Some(seed), _) => Ending::Surprise(seed),
            (None, crate::approachfly::Ending::Missed) => Ending::Missed,
            _ => Ending::Land,
        };
        let weather = weather.map(|w| if w.eq_ignore_ascii_case("storms") { "storm".to_string() } else { w.to_ascii_lowercase() });
        let job = Job { airport: setup.airport, approach: setup.approach, transition: setup.transition, aircraft, ending, minimums_ft: setup.minimums_ft, start_secs: 0.0, from_faf: p.from_faf, hour: setup.hour, weather, offline: self.src.fetch.offline, lang: Some(crate::i18n::lang().code().to_string()), video };
        Some((job, hand))
    }

    /// The "Save as video" window, while it is open: the size, the camera and
    /// the overlays, then the job's progress with a cancel, and where it went.
    pub(crate) fn video_window(&mut self, ctx: &egui::Context, from: From) {
        use crate::menu;
        use egui::{Align2, RichText};
        self.trainer_ui.video.poll();
        if !self.trainer_ui.video.open {
            return;
        }
        let job = self.video_job(from);
        let mut open = true;
        let mut go = false;
        let mut cancel = false;
        let mut folder: Option<PathBuf> = None;
        let voice = crate::atc::tts::Tts::available();
        let pnl = &mut self.trainer_ui.video;
        let busy = pnl.running.is_some();
        // (on the tooltips' layer: above the pause menu's debrief panel, which is in the foreground)
        egui::Window::new(tr("video.title")).id(egui::Id::unique("approach_video_window")).collapsible(false).resizable(false).open(&mut open).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).order(egui::Order::Tooltip).frame(egui::Frame::window(&ctx.global_style()).fill(menu::SURFACE)).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            let note = |ui: &mut egui::Ui, s: &str| {
                ui.add(egui::Label::new(RichText::new(s).font(menu::caption()).color(menu::DIM)).wrap());
            };
            match &job {
                Some((j, _)) => {
                    ui.label(RichText::new(format!("{} {} · {}", j.airport, j.approach, crate::aircraft::by_key(&j.aircraft).map_or(j.aircraft.as_str(), |s| s.name))).font(menu::medium(16.0)).color(menu::TEXT));
                }
                None => note(ui, tr("trainer.choose")),
            }
            ui.add_enabled_ui(!busy, |ui| {
                menu::heading(ui, tr("video.size"));
                menu::segments(ui, |ui| {
                    for (i, label) in ["720p", "1080p", "4K"].iter().enumerate() {
                        menu::seg(ui, &mut pnl.size, i, label);
                    }
                });
                menu::heading(ui, tr("video.rate"));
                menu::segments(ui, |ui| {
                    for r in RATES {
                        menu::seg(ui, &mut pnl.fps, r, &format!("{r}"));
                    }
                });
                menu::heading(ui, tr("video.start_from"));
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut pnl.from_faf, true, tr("video.from_faf"));
                    menu::seg(ui, &mut pnl.from_faf, false, tr("video.from_start"));
                });
                menu::heading(ui, tr("video.view"));
                menu::segments(ui, |ui| {
                    menu::seg(ui, &mut pnl.view, View::Cockpit, tr("video.view_cockpit"));
                    menu::seg(ui, &mut pnl.view, View::Chase, tr("video.view_chase"));
                    menu::seg(ui, &mut pnl.view, View::Cuts, tr("video.view_cuts"));
                });
                menu::heading(ui, tr("video.overlays"));
                let o = &mut pnl.overlays;
                menu::toggle(ui, &mut o.coach, tr("video.ov_coach"));
                menu::toggle(ui, &mut o.gates, tr("video.ov_gates"));
                menu::toggle(ui, &mut o.profile, tr("video.ov_profile"));
                menu::toggle(ui, &mut o.plate, tr("video.ov_plate"));
                menu::toggle(ui, &mut o.notice, tr("video.ov_notice"));
            });
            ui.add_space(4.0);
            if job.as_ref().is_some_and(|j| j.1) {
                note(ui, tr("video.hand_note"));
            }
            note(ui, tr("video.slow_note"));
            if !voice {
                note(ui, tr("video.no_voice"));
            }
            if crate::approachvideo::find_ffmpeg(None).is_none() {
                note(ui, tr("video.no_ffmpeg"));
            }
            // (the file being made, while it is; else the one the next would make)
            let file = pnl.running.as_ref().map(|r| r.out.clone()).or_else(|| job.as_ref().map(|(j, _)| j.video.out.clone()));
            if let Some(f) = &file {
                note(ui, &t!("video.folder", f.display().to_string()));
            }
            ui.add_space(6.0);
            match (pnl.progress(), &pnl.last) {
                (Some(p), _) => {
                    let line = match (p.frames, p.frame) {
                        (_, 0) => tr("video.preparing").to_string(),
                        (Some(n), k) => t!("video.rendering_of", n = k, of = n),
                        (None, k) => t!("video.rendering", n = k, secs = format!("{:.0}", p.video_s)),
                    };
                    ui.label(RichText::new(line).font(menu::label()).color(menu::TEXT));
                    if p.frame > 1 && p.sec_per_frame > 0.0 {
                        let pace = t!("video.pace", secs = format!("{:.1}", p.sec_per_frame));
                        let left = p.frames.map(|n| t!("video.left", mins = format!("{:.0}", (n.saturating_sub(p.frame) as f64 * p.sec_per_frame / 60.0).ceil())));
                        note(ui, &left.map_or(pace.clone(), |l| format!("{pace} · {l}")));
                    }
                    if menu::button(ui, tr("video.cancel")).clicked() {
                        cancel = true;
                    }
                }
                (None, last) => {
                    match last {
                        Some(Outcome::Saved(s)) => {
                            let path = s.path.clone().unwrap_or_default();
                            ui.add(egui::Label::new(RichText::new(t!("video.done", path.display().to_string())).font(menu::label()).color(menu::OK)).wrap());
                            for m in &s.missing {
                                note(ui, m);
                            }
                            if menu::button(ui, tr("video.open_folder")).clicked() {
                                folder = path.parent().map(Path::to_path_buf);
                            }
                        }
                        Some(Outcome::Failed(e)) => {
                            ui.add(egui::Label::new(RichText::new(t!("video.failed", e.as_str())).font(menu::label()).color(menu::BAD)).wrap());
                        }
                        Some(Outcome::Cancelled) => note(ui, tr("video.cancelled")),
                        None => {}
                    }
                    if crate::widgets::action(ui, tr("video.start"), true, job.is_some(), 220.0, 40.0).clicked() {
                        go = true;
                    }
                }
            }
        });
        if cancel {
            self.trainer_ui.video.cancel();
        }
        if go {
            if let Some((j, _)) = job {
                self.trainer_ui.video.start(j);
            }
        }
        if let Some(d) = folder {
            crate::simbrief::open_in_browser(&d.to_string_lossy());
        }
        // (closed while it runs: it goes on, and the window shows it again when opened)
        self.trainer_ui.video.open = open;
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> Job {
        let mut v = Opts::new(PathBuf::from("/tmp/out dir/KSFO I28R.mp4"));
        v.max_seconds = Some(12.0);
        Job { airport: "KSFO".into(), approach: "I28R".into(), transition: Some("ARCHI".into()), aircraft: "c172".into(), ending: Ending::Surprise(7), minimums_ft: Some(213.0), start_secs: 1150.0, from_faf: false, hour: Some(9.5), weather: Some("Hazy".into()), offline: true, lang: Some("en".into()), video: v }
    }

    #[test]
    fn job_args_are_a_list_the_command_line_reads_back() {
        let j = job();
        let a = j.args();
        // the path with its space stays one argument.
        let i = a.iter().position(|x| x == "--approach-video").unwrap();
        assert_eq!(a[i + 1], "/tmp/out dir/KSFO I28R.mp4");
        let has = |k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
        assert!(has("--fly-approach", "KSFO,I28R,ARCHI") && has("--surprise", "7") && has("--minimums", "213") && has("--approach-skip", "1150"));
        assert!(has("--time", "9.5") && has("--weather", "hazy") && has("--video-size", "1920x1080") && has("--video-fps", "30"));
        assert!(has("--video-overlays", "coach,gates,profile") && has("--video-view", "cockpit") && has("--graphics", "ultra") && has("--video-max-seconds", "12"));
        assert!(a.contains(&"--offline".to_string()) && a.contains(&"--headless".to_string()) && !a.contains(&"--missed".to_string()));
        // and the game's parser takes every one of them.
        let parsed = crate::cli::parse_args_from(&a).unwrap();
        let v = parsed.video.clone().unwrap();
        assert_eq!((v.width, v.height, v.fps, v.overlays, v.view, v.max_seconds), (1920, 1080, 30, Overlays::training(), View::Cockpit, Some(12.0)));
        let f = parsed.fly_approach.unwrap();
        assert_eq!((f.airport.as_str(), f.surprise, f.minimums_ft, f.skip_secs, f.brief), ("KSFO", Some(7), Some(213.0), 1150.0, true));
        assert!(parsed.headless && parsed.offline && parsed.start_view == Some(1));
        // plain data both ways.
        let back: Job = serde_json::from_str(&serde_json::to_string(&j).unwrap()).unwrap();
        assert_eq!(back, j);
        let missed = Job { ending: Ending::Missed, ..j.clone() };
        assert!(missed.args().contains(&"--missed".to_string()));
        // from the final approach fix: an infinite skip the trainer stops at the fix.
        let faf = Job { from_faf: true, ..j.clone() };
        let fa = faf.args();
        assert!(fa.windows(2).any(|w| w[0] == "--approach-skip" && w[1] == "final") && !fa.iter().any(|x| x == "1150"));
        assert!(crate::cli::parse_args_from(&fa).unwrap().fly_approach.unwrap().skip_secs.is_infinite());
        // a job from step 7's JSON with only what it must say.
        let min: Job = serde_json::from_str(r#"{"airport":"KSFO","approach":"I28R","aircraft":"747","ending":"land","out":"a.mp4","width":1280,"height":720,"fps":30,"view":"cuts"}"#).unwrap();
        assert_eq!((min.video.quality.as_str(), min.video.overlays, min.video.tile_timeout_s, min.video.view), ("ultra", Overlays::training(), TILE_TIMEOUT_S, View::Cuts));
    }

    #[test]
    fn sizes_overlays_views() {
        assert_eq!(parse_size("1280x720"), Ok((1280, 720)));
        assert_eq!(parse_size("4k"), Ok((3840, 2160)));
        assert_eq!(parse_size("1080p"), Ok((1920, 1080)));
        assert!(parse_size("1281x720").is_err() && parse_size("100x100").is_err() && parse_size("big").is_err());
        assert_eq!(Overlays::parse("clean"), Ok(Overlays::clean()));
        assert_eq!(Overlays::parse("default"), Ok(Overlays::training()));
        let o = Overlays::parse("coach,plate").unwrap();
        assert!(o.coach && o.plate && !o.gates && !o.profile && !o.notice);
        assert_eq!(Overlays::parse(&o.arg()), Ok(o));
        assert_eq!(Overlays::clean().arg(), "clean");
        assert!(Overlays::parse("coach,hud").is_err());
        assert_eq!(View::parse("Cuts"), Some(View::Cuts));
        assert_eq!(View::parse("drone"), None);
    }

    #[test]
    fn names_and_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_800), (2026, 12, 13));
        assert_eq!(civil(11_016), (2000, 2, 29));
        assert_eq!(file_name("KSFO", "I28R", "2026-12-13"), "KSFO-I28R-2026-12-13.mp4");
        assert_eq!(file_name("k/../sfo", "R28L Y", "2026-12-13"), "K____SFO-R28L_Y-2026-12-13.mp4");
        assert_eq!(file_name("", "", "x"), "approach-.mp4");
        let taken = |p: &Path| p.ends_with("A.mp4") || p.ends_with("A (2).mp4");
        assert_eq!(free_path(Path::new("/v"), "A.mp4", taken), Path::new("/v/A (3).mp4"));
        assert_eq!(free_path(Path::new("/v"), "B.mp4", taken), Path::new("/v/B.mp4"));
        assert!(default_dir().ends_with("Fable Flight"));
    }

    /// A cancel stops the run at once, though it says nothing, and everything it started: a
    /// stand-in for `xvfb-run` that starts two more processes (its X server, the game) and is silent.
    #[cfg(unix)]
    #[test]
    fn cancel_stops_the_whole_run() {
        let dir = std::env::temp_dir().join(format!("fablegame-video-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pids = dir.join("pids");
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(format!("sleep 300 & echo $! > '{p}'; sleep 300 & echo $! >> '{p}'; wait", p = pids.display())).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        fablegame::mcp::video::own_group(&mut cmd);
        let child = cmd.spawn().unwrap();
        let leader = child.id();
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let c2 = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(600));
            c2.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        let t0 = std::time::Instant::now();
        let r = follow(child, &cancel, |_| {});
        assert!(r.is_err_and(|e| e.to_string() == "cancelled"));
        assert!(t0.elapsed() < std::time::Duration::from_secs(6), "{:?}", t0.elapsed());
        // gone, or at most a zombie for whoever adopted it to reap: none left running.
        let alive = |pid: &str| std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|st| st.rsplit(')').next().is_some_and(|r| !r.trim_start().starts_with('Z')));
        let started: Vec<String> = std::fs::read_to_string(&pids).unwrap().lines().map(str::to_string).collect();
        assert_eq!(started.len(), 2);
        let t1 = std::time::Instant::now();
        while started.iter().any(|p| alive(p)) && t1.elapsed() < std::time::Duration::from_secs(3) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(started.iter().all(|p| !alive(p)), "left running: {started:?}");
        // and the run itself reaped: no zombie of ours.
        assert!(!std::path::Path::new(&format!("/proc/{leader}")).exists() || !alive(&leader.to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An earlier run's output, whatever it left (frames without ffmpeg, subtitles,
    /// chapters, its parts), is never written over nor deleted: the next run takes another name.
    #[test]
    fn earlier_output_kept() {
        let dir = std::env::temp_dir().join(format!("fablegame-video-keep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("A.mp4");
        for left in ["A_frames/f000000.jpg", "A.srt", "A.vtt", "A.chapters.json", "A.chapters.txt", ".A.parts/audio.wav", "A.mp4"] {
            let _ = std::fs::remove_dir_all(&dir);
            let p = dir.join(left);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "earlier").unwrap();
            assert!(taken(&out), "{left}");
            assert_eq!(reserve(&out).unwrap(), dir.join("A (2).mp4"), "{left}");
            assert!(parts_dir(&dir.join("A (2).mp4")).is_dir());
        }
        // and the frames kept, or a side file written, never over one that is there.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("A_frames")).unwrap();
        std::fs::write(dir.join("A_frames/f000000.jpg"), "earlier").unwrap();
        std::fs::create_dir_all(dir.join(".A.parts/frames")).unwrap();
        assert!(keep_parts(&dir.join(".A.parts"), &dir.join("A_frames")).is_err());
        assert_eq!(std::fs::read_to_string(dir.join("A_frames/f000000.jpg")).unwrap(), "earlier");
        assert!(dir.join(".A.parts/frames").is_dir());
        std::fs::write(dir.join("A.srt"), "earlier").unwrap();
        assert!(write_new(&dir.join("A.srt"), b"new").is_err());
        assert_eq!(std::fs::read_to_string(dir.join("A.srt")).unwrap(), "earlier");
        keep_parts(&dir.join(".A.parts"), &dir.join("B_frames")).unwrap();
        assert!(dir.join("B_frames/frames").is_dir() && !dir.join(".A.parts").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The coach's clock running half as fast again as the frames (as the
    /// trainer's can): its times put on the video's frames, not its own seconds.
    #[test]
    fn the_coach_clock_on_the_video_frames() {
        let clock: Vec<f64> = (0..300).map(|i| 1130.0 + i as f64 * 0.05).collect();
        let v = |t: f64| clock_to_video(&clock, 30, t);
        assert!(v(1130.0).abs() < 1e-9);
        assert!((v(1130.15) - 0.1).abs() < 1e-9);
        assert!((v(1130.175) - 3.5 / 30.0).abs() < 1e-9);
        assert!((v(1129.0) + 1.0).abs() < 1e-9);
        assert!((v(1130.0 + 299.0 * 0.05 + 2.0) - (299.0 / 30.0 + 2.0)).abs() < 1e-9);
        assert_eq!(clock_to_video(&[], 30, 5.0), 0.0);
    }

    #[test]
    fn subtitles_and_chapters() {
        // the coach's clock: the video starts at 100 s.
        let shown = vec![(95.0, 10.0, "Before".to_string()), (101.0, 6.0, "Cross CEPIN at 3000".to_string()), (104.0, 16.0, "Glide slope alive".to_string()), (130.0, 8.0, "Minimums".to_string()), (200.0, 6.0, "Too late".to_string())];
        let c = cues(&shown, 100.0, 40.0);
        assert_eq!(c.len(), 4, "{c:?}");
        // the one shown before the video: what is left of it.
        assert_eq!((c[0].start, c[0].end, c[0].text.as_str()), (0.0, 1.0, "Before"));
        // cut short by the next.
        assert_eq!((c[1].start, c[1].end), (1.0, 4.0));
        assert_eq!((c[2].start, c[2].end), (4.0, 20.0));
        // cut at the video's end.
        assert_eq!((c[3].start, c[3].end), (30.0, 38.0));
        let s = srt(&c);
        assert!(s.starts_with("1\n00:00:00,000 --> 00:00:01,000\nBefore\n\n2\n00:00:01,000 --> 00:00:04,000\n"), "{s}");
        let v = vtt(&c);
        assert!(v.starts_with("WEBVTT\n\n00:00:00.000 --> 00:00:01.000\nBefore\n"), "{v}");
        assert_eq!(stamp(3725.5, ','), "01:02:05,500");

        let ch = vec![(0.0, "Start".to_string()), (80.0, "Intermediate".to_string()), (110.0, "Final".to_string()), (125.0, "Missed approach".to_string()), (300.0, "Hold".to_string())];
        let m = marks(&ch, 100.0, 40.0);
        let got: Vec<(f64, f64, &str)> = m.iter().map(|m| (m.start, m.end, m.title.as_str())).collect();
        assert_eq!(got, [(0.0, 10.0, "Intermediate"), (10.0, 25.0, "Final"), (25.0, 40.0, "Missed approach")]);
        let meta = ffmetadata("KSFO; ILS=28R", "Simulation", &m);
        assert!(meta.starts_with(";FFMETADATA1\ntitle=KSFO\\; ILS\\=28R\n"), "{meta}");
        assert!(meta.contains("[CHAPTER]\nTIMEBASE=1/1000\nSTART=10000\nEND=25000\ntitle=Final\n"));
        assert_eq!(chapters_text(&m), "0:00 Intermediate\n0:10 Final\n0:25 Missed approach\n");
        // nothing at all: no chapters.
        assert!(marks(&[], 0.0, 10.0).is_empty());
    }

    #[test]
    fn sound_in_step_with_the_frames() {
        // 44.1 kHz at 30 fps: 1470 a frame; at 24, 1837.5: the halves carried.
        assert!((0..30).all(|k| samples_for_frame(k, 30, RATE) == 1470));
        let n24: usize = (0..24).map(|k| samples_for_frame(k, 24, RATE)).sum();
        assert_eq!(n24, 44_100);
        assert!((0..24).all(|k| (1837..=1838).contains(&samples_for_frame(k, 24, RATE))));
        // a long video drifts by nothing.
        let n: usize = (0..30 * 600).map(|k| samples_for_frame(k, 60, RATE)).sum();
        assert_eq!(n, 44_100 * 300);
        assert_eq!(narration_start(10.0, 8.0), 10.0);
        assert_eq!(narration_start(10.0, 12.5), 12.5);
    }

    #[test]
    fn wav_round_trip_and_the_narration_found() {
        let dir = std::env::temp_dir().join(format!("fablegame-video-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.wav");
        // an engine's low hum throughout, a voice-like 900 Hz burst from 2.0 to 3.5 s.
        let mut w = Wav::create(&p, RATE).unwrap();
        let x: Vec<[f32; 2]> = (0..RATE as usize * 5)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let hum = 0.3 * (std::f32::consts::TAU * 70.0 * t).sin();
                let v = if (2.0..3.5).contains(&t) { 0.15 * (std::f32::consts::TAU * 900.0 * t).sin() } else { 0.0 };
                [hum + v, hum + v]
            })
            .collect();
        w.write(&x).unwrap();
        assert_eq!(w.finish().unwrap(), x.len() as u64);
        let (m, rate) = read_wav_mono(&p).unwrap();
        assert_eq!((m.len(), rate), (x.len(), RATE));
        assert!((m[1000] - x[1000][0]).abs() < 1e-3);
        let h = check_narration(&m, rate, &[(2.0, 1.5, "a".into()), (4.2, 0.5, "silence".into())]);
        assert!(h[0].ratio.unwrap() > 3.0, "{h:?}");
        assert!(h[1].ratio.unwrap() < 1.5, "{h:?}");
        // narration from end to end: nothing to compare with.
        assert_eq!(check_narration(&m, rate, &[(0.0, 5.0, "all".into())])[0].ratio, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A fake loader: tiles come in over time; the gate holds until nearly none are left, or times out.
    #[test]
    fn tile_gate_waits_for_the_scenery() {
        let mut g = TileGate::new(10.0);
        // 20 tiles, 4 arriving a second, checked every half second.
        let mut pending = 20usize;
        let mut t = 0.0;
        let mut out = Vec::new();
        loop {
            let r = g.observe(pending, t);
            out.push(r);
            if r != Gate::Wait {
                break;
            }
            t += 0.5;
            pending = pending.saturating_sub(2);
        }
        assert_eq!(out.last(), Some(&Gate::Go));
        assert_eq!(g.held, 9);
        assert!((g.waited_s - 4.5).abs() < 1e-9 && g.timeouts == 0);
        // a tile that never comes: held to the limit, then kept, said so.
        let mut g = TileGate::new(10.0);
        let mut t = 0.0;
        let r = loop {
            match g.observe(7, t) {
                Gate::Wait => t += 1.0,
                r => break r,
            }
        };
        assert_eq!(r, Gate::TimedOut(7));
        assert_eq!((g.timeouts, g.max_missing, g.held), (1, 7, 10));
        // and the next frame waits afresh.
        assert_eq!(g.observe(7, t + 0.1), Gate::Wait);
        assert_eq!(g.observe(0, t + 0.2), Gate::Go);
    }

    #[test]
    fn shots_title_and_look() {
        let ch = [0.0, 30.0, 90.0];
        assert_eq!(shot_at(View::Cockpit, 31.0, &ch), View::Cockpit);
        assert_eq!(shot_at(View::Chase, 1.0, &ch), View::Chase);
        assert_eq!(shot_at(View::Cuts, 0.2, &ch), View::Cockpit);
        assert_eq!(shot_at(View::Cuts, 31.0, &ch), View::Chase);
        assert_eq!(shot_at(View::Cuts, 34.5, &ch), View::Cockpit);
        assert_eq!(shot_at(View::Cuts, 92.0, &ch), View::Chase);
        assert_eq!((title_alpha(0.0), title_alpha(TITLE_S + 0.5), title_alpha(TITLE_S + 2.0)), (1.0, 0.5, 0.0));
        assert_eq!(runway_look(10.0, 12.0), 0.0);
        assert!((runway_look(10.0, 2.0) - 10f64.to_radians()).abs() < 1e-12);
        assert!((runway_look(-40.0, 1.0) + 15f64.to_radians()).abs() < 1e-12);
        assert!((runway_look(350.0, 4.0) + 5f64.to_radians()).abs() < 1e-12);
        assert_eq!(runway_look(120.0, 2.0), 0.0);
        let (y, p) = head_sway(12.3);
        assert!(y.abs() < 0.013 && p.abs() < 0.007 && head_sway(12.3) == (y, p));
    }

    #[test]
    fn encoders_and_ffmpeg_arguments() {
        let list = " V....D libopenh264          OpenH264 H.264 / AVC\n V....D libx264              libx264 H.264 / AVC\n A....D aac                  AAC\n V....D h264_vaapi          H.264/AVC (VAAPI)";
        assert_eq!(choose_encoder(list), Some(Encoder::X264));
        assert_eq!(choose_encoder(" V....D h264_mf   H264 via MediaFoundation\n"), Some(Encoder::MediaFoundation));
        assert_eq!(choose_encoder(" A....D aac  AAC\n V....D libx264rgb  x264 RGB"), None);
        let a = encode_args(Encoder::X264, 1280, 720, 30, Path::new("/t/v.mp4"));
        let has = |a: &[String], k: &str, v: &str| a.windows(2).any(|w| w[0] == k && w[1] == v);
        assert!(has(&a, "-video_size", "1280x720") && has(&a, "-pix_fmt", "yuv420p") && has(&a, "-c:v", "libx264") && has(&a, "-i", "-"));
        assert_eq!(a.last().unwrap(), "/t/v.mp4");
        let b = Encoder::OpenH264.args(1920, 1080, 30);
        assert!(has(&b, "-b:v", "9331k"), "{b:?}");
        let m = mux_args(&MuxIn { video: Path::new("/t/v.mp4"), audio: Some(Path::new("/t/a.wav")), subs: Some(Path::new("/t/s.srt")), meta: Path::new("/t/m.txt"), images: None, enc: Encoder::X264, size: (1280, 720) }, Path::new("/o/K S.mp4"));
        assert!(has(&m, "-map", "1:a:0") && has(&m, "-map", "2:s:0") && has(&m, "-map_chapters", "3") && has(&m, "-c:v", "copy") && has(&m, "-c:s", "mov_text") && has(&m, "-movflags", "+faststart"));
        let fi = m.iter().position(|x| x == "ffmetadata").unwrap();
        assert_eq!((m[fi - 1].as_str(), m[fi + 1].as_str(), m[fi + 2].as_str()), ("-f", "-i", "/t/m.txt"));
        assert_eq!(m.last().unwrap(), "/o/K S.mp4");
        // the video not cut short where the captions end
        assert!(!m.iter().any(|x| x == "-shortest"));
        // from images, with no sound: encoded here, chapters still.
        let m = mux_args(&MuxIn { video: Path::new("f%06d.jpg"), audio: None, subs: None, meta: Path::new("m.txt"), images: Some(24), enc: Encoder::X264, size: (1280, 720) }, Path::new("o.mp4"));
        assert!(has(&m, "-framerate", "24") && has(&m, "-map_chapters", "1") && has(&m, "-crf", "18") && !m.contains(&"aac".to_string()));
        assert_eq!(shown_command("ffmpeg", &["-i".into(), "a b.wav".into(), "x".into()]), "ffmpeg -i \"a b.wav\" x");
        let p = std::ffi::OsString::from("/nonexistent-a:/nonexistent-b");
        assert_eq!(find_in(&p, &["ffmpeg"]), None);
    }
}
