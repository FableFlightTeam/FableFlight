//! What the launcher keeps between runs, in `<config>/fablegame/launcher.json`
//! beside the game's own settings: how long each stage of the last start
//! took (for the progress bar), the graphics test results and a few options.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Which GPU API the launcher asks the game to use (`WGPU_BACKEND`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphicsBackend {
    #[default]
    Auto,
    Vulkan,
    Dx12,
}

impl GraphicsBackend {
    /// Value for `WGPU_BACKEND`, or `None` to let the game choose.
    pub fn env_value(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::Vulkan => Some("vulkan"),
            #[cfg(windows)]
            Self::Dx12 => Some("dx12"),
            #[cfg(not(windows))]
            Self::Dx12 => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Vulkan => "Vulkan",
            Self::Dx12 => "DirectX 12",
        }
    }

    /// Backends a user can pick on this OS (empty when only one API is viable).
    pub fn available() -> &'static [(Self, &'static str)] {
        #[cfg(windows)]
        {
            &[(Self::Auto, "Auto"), (Self::Vulkan, "Vulkan"), (Self::Dx12, "DirectX 12")]
        }
        #[cfg(not(windows))]
        {
            &[]
        }
    }

    /// The other API to suggest if the current one crashed while starting.
    pub fn fallback(self) -> Option<Self> {
        #[cfg(windows)]
        {
            Some(match self {
                Self::Dx12 => Self::Vulkan,
                Self::Auto | Self::Vulkan => Self::Dx12,
            })
        }
        #[cfg(not(windows))]
        {
            let _ = self;
            None
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// the last finished start: each stage and the milliseconds it came at
    pub stage_ms: Vec<(String, u64)>,
    /// minimise the launcher once the game's window is drawing
    pub minimize_on_ready: bool,
    /// start the game in the experimental VR cockpit mode
    pub vr_mode: bool,
    /// graphics API override passed to the game via `WGPU_BACKEND`
    pub backend: GraphicsBackend,
    /// look for a new release when the launcher opens
    pub check_updates: bool,
    /// the release this launcher last installed into its folder
    pub installed_tag: Option<String>,
    /// the graphics test's results, newest last
    pub bench: Vec<BenchResult>,
    /// seconds the game has run, started from here
    pub play_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config { stage_ms: Vec::new(), minimize_on_ready: true, vr_mode: false, backend: GraphicsBackend::Auto, check_updates: true, installed_tag: None, bench: Vec::new(), play_secs: 0 }
    }
}

/// One run of the graphics test (the game's `--bench` line).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BenchResult {
    /// the preset tested ("Custom" for hand-tuned settings)
    pub preset: String,
    /// average frames per second
    pub fps: f64,
    /// the frame rates the slowest 1% and 0.1% of frames stay above
    pub low1: f64,
    pub low01: f64,
    pub worst_ms: f64,
    /// frames over 100 ms
    pub hitches: u32,
    pub gpu: String,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    /// seconds since 1970
    pub when: u64,
}

impl BenchResult {
    pub fn from_json(j: &serde_json::Value) -> Self {
        let mut r: BenchResult = serde_json::from_value(j.clone()).unwrap_or_default();
        r.when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        r
    }
}

/// How smooth a test run was.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// the slowest frames still above 50 fps
    Smooth,
    /// the slowest above 30
    Playable,
    /// stutters below 30
    Struggles,
}

impl Verdict {
    pub fn of(r: &BenchResult) -> Verdict {
        if r.low1 >= 50.0 && r.fps >= 60.0 {
            Verdict::Smooth
        } else if r.low1 >= 28.0 && r.fps >= 35.0 {
            Verdict::Playable
        } else {
            Verdict::Struggles
        }
    }
}

/// The hours in the air in the game's logbook (`<config>/fablegame/profile.json`).
pub fn logbook_secs() -> f64 {
    let Some(p) = dirs::config_dir().map(|d| d.join("fablegame").join("profile.json")) else { return 0.0 };
    let Some(j) = std::fs::read(p).ok().and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok()) else { return 0.0 };
    j["log"].as_array().map_or(0.0, |l| l.iter().filter_map(|e| e["air_s"].as_f64()).sum())
}

fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("fablegame").join("launcher.json"))
}

impl Config {
    pub fn load() -> Self {
        path().and_then(|p| std::fs::read(p).ok()).and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default()
    }

    /// Writes it through a temporary file, as the game does its settings.
    pub fn save(&self) {
        let Some(p) = path() else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, serde_json::to_vec_pretty(self).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
    }
}
