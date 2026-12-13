//! The approach trainer's one-shot command: a training video from as little
//! as a city's name, with no window and no questions unless the words are
//! ambiguous (`fablegame --make-approach-video "Monterey"`, `"KSFO 28R"`,
//! `"San Francisco, runway 28R"`, `"KMRY RNAV 28L"`). The AI copilot's
//! `make_approach_video` and `resolve_approach` tools (mcp/video.rs) run this
//! same command, so they answer with the same JSON.
//!
//! The words are found with approachpick.rs (`parse_query`, `resolve_ask`)
//! and the start screen's defaults; the video is made by approachvideo.rs
//! (`render`), in a run of the game of its own. What it prints, on standard
//! output, one JSON object a line:
//!
//! - `plan {json}` once the approach is found and the file's name taken (not on a dry run);
//! - `progress {json}` while it renders (approachvideo.rs `Progress`);
//! - last, the result: `status` is `ok`, `ambiguous` (the choices, each with
//!   the exact words that pick it), `not_found`, `failed` or `cancelled`.
//!
//! It exits with [`EXIT_OK`], [`EXIT_FAILED`], [`EXIT_USAGE`], [`EXIT_AMBIGUOUS`],
//! [`EXIT_NOT_FOUND`] or [`EXIT_CANCELLED`]. A line `cancel` on its standard
//! input stops a render (what the MCP bridge's `video_cancel` sends).

use crate::approachpick::{self, Resolved};
use crate::approachvideo::{self as video, Ending, Job, Opts, Overlays, Progress, Summary, View};
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub const EXIT_OK: i32 = 0;
/// The video could not be made (or the approach could not be built).
pub const EXIT_FAILED: i32 = 1;
/// The command line could not be read.
pub const EXIT_USAGE: i32 = 2;
/// The words fit several airports or runways: the choices are printed.
pub const EXIT_AMBIGUOUS: i32 = 3;
/// No airport, runway, approach or transition fits the words.
pub const EXIT_NOT_FOUND: i32 = 4;
pub const EXIT_CANCELLED: i32 = 5;

/// The aircraft a training video is flown in unless told otherwise: the
/// Cessna 172RG, the trainer's most common type and the one its speeds were
/// first written for (approachfly.rs, from its 1981 POH).
pub const DEFAULT_AIRCRAFT: &str = "c172";

/// Said with every answer.
pub const NOTICE: &str = "For familiarisation only: not for navigation, and no substitute for current charts or instruction. The procedure comes from the FAA's coded instrument procedures (CIFP), which the FAA marks not for navigation; procedures change every 28 days.";

/// The command's options, for `--help` and the errors.
pub const USAGE: &str = "fablegame --make-approach-video \"CITY, AIRPORT OR RUNWAY\" [--dry-run] [--aircraft KEY] [--transition NAME|none] [--missed | --surprise [SEED] | --ending land|missed|surprise|maybe] [--minimums FT] [--from faf|start|SECS] [--time HOUR] [--weather clear|fair|hazy|overcast|windy|storm] [--video-size WxH|720p|1080p|4k] [--video-fps N] [--video-overlays clean|default|coach,gates,profile,plate,notice] [--video-view cockpit|chase|cuts] [--video-max-seconds N] [--video-tile-timeout SECS] [--video-head-motion] [--graphics very-low|low|medium|high|ultra] [--ffmpeg PATH] [--out FOLDER_OR_FILE.mp4] [--offline] [--lang CODE]";

/// The software renderer's pace measured here (llvmpipe under xvfb, 640x360 to 1280x720), s a frame.
pub const SOFTWARE_PACE: (f64, f64) = (2.2, 3.5);

// ---------------------------------------------------------------- what is asked

/// How the flight ends, as asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EndAsk {
    Land,
    Missed,
    /// The trainer decides; with the seed if given (the same seed, the same decision).
    Surprise(Option<u64>),
}

/// Where the video starts, as asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StartAsk {
    /// At the final approach fix (the default: the whole approach is hours of rendering).
    Faf,
    /// From before the first fix.
    Start,
    /// This many seconds into the procedure.
    Secs(f64),
}

/// The words and every override: from the command line ([`parse`]) or the MCP tool's JSON.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Request {
    pub query: String,
    pub aircraft: Option<String>,
    /// `Some(None)`: no transition (from the intermediate fix).
    pub transition: Option<Option<String>>,
    pub ending: Option<EndAsk>,
    pub minimums_ft: Option<f64>,
    pub start: Option<StartAsk>,
    pub hour: Option<f64>,
    pub weather: Option<String>,
    pub size: Option<(u32, u32)>,
    pub fps: Option<u32>,
    pub overlays: Option<Overlays>,
    pub view: Option<View>,
    pub max_seconds: Option<f64>,
    pub tile_timeout_s: Option<f64>,
    pub head_motion: bool,
    pub quality: Option<String>,
    pub ffmpeg: Option<PathBuf>,
    pub out: Option<PathBuf>,
    pub offline: bool,
    pub lang: Option<String>,
    pub dry_run: bool,
}

/// The weather presets by the names `--weather` takes.
const WEATHER: [&str; 6] = ["clear", "fair", "hazy", "overcast", "windy", "storm"];

/// The command line (after the program's name) as a request.
pub fn parse(v: &[String]) -> Result<Request, String> {
    let mut r = Request::default();
    let mut i = 0;
    let val = |i: usize, flag: &str| v.get(i + 1).cloned().ok_or_else(|| format!("{flag} requires a value"));
    let num = |i: usize, flag: &str| -> Result<f64, String> {
        let s = val(i, flag)?;
        s.trim().parse::<f64>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("{flag}: invalid number '{s}'"))
    };
    while i < v.len() {
        let flag = v[i].as_str();
        let mut used = 2;
        match flag {
            "--make-approach-video" => {
                let q = val(i, flag)?;
                if q.trim().is_empty() || q.starts_with("--") {
                    return Err(format!("{flag} needs a city, an airport or a runway, like \"Monterey\" or \"KSFO 28R\""));
                }
                r.query = q.trim().to_string();
            }
            "--dry-run" => {
                r.dry_run = true;
                used = 1;
            }
            "--aircraft" => r.aircraft = Some(aircraft_key(&val(i, flag)?)?),
            "--transition" => {
                let t = val(i, flag)?.trim().to_ascii_uppercase();
                r.transition = Some(if t == "NONE" || t == "-" || t.is_empty() { None } else { Some(t) });
            }
            "--missed" => {
                r.ending = Some(EndAsk::Missed);
                used = 1;
            }
            "--surprise" => match v.get(i + 1).and_then(|s| s.parse::<u64>().ok()) {
                Some(seed) => r.ending = Some(EndAsk::Surprise(Some(seed))),
                None => {
                    r.ending = Some(EndAsk::Surprise(None));
                    used = 1;
                }
            },
            "--ending" => r.ending = Some(parse_ending(&val(i, flag)?)?),
            "--minimums" => {
                let s = val(i, flag)?;
                r.minimums_ft = approachpick::parse_minimums(&s).map_err(|_| format!("{flag}: expected feet MSL from the plate (like 457), got '{s}'"))?;
            }
            "--from" | "--approach-skip" => r.start = Some(parse_start(&val(i, flag)?).map_err(|e| format!("{flag}: {e}"))?),
            "--time" => {
                let h = num(i, flag)?;
                if !(0.0..24.0).contains(&h) {
                    return Err(format!("{flag}: the local hour, 0 to 24, got {h}"));
                }
                r.hour = Some(h);
            }
            "--weather" => r.weather = Some(weather(&val(i, flag)?)?),
            "--video-size" => r.size = Some(video::parse_size(&val(i, flag)?)?),
            "--video-fps" => r.fps = Some(fps(num(i, flag)?)?),
            "--video-overlays" => r.overlays = Some(Overlays::parse(&val(i, flag)?)?),
            "--video-view" => {
                let s = val(i, flag)?;
                r.view = Some(View::parse(&s).ok_or_else(|| format!("{flag}: expected cockpit, chase or cuts, got '{s}'"))?);
            }
            "--video-max-seconds" => r.max_seconds = Some(num(i, flag)?.max(0.1)),
            "--video-tile-timeout" => r.tile_timeout_s = Some(num(i, flag)?.clamp(0.0, 600.0)),
            "--video-head-motion" => {
                r.head_motion = true;
                used = 1;
            }
            "--graphics" => r.quality = Some(quality(&val(i, flag)?)?),
            "--ffmpeg" => r.ffmpeg = Some(PathBuf::from(val(i, flag)?)),
            "--out" => r.out = Some(PathBuf::from(val(i, flag)?)),
            "--offline" => {
                r.offline = true;
                used = 1;
            }
            "--lang" => {
                let s = val(i, flag)?;
                r.lang = Some(crate::i18n::Lang::parse(&s).map(|l| l.code().to_string()).ok_or_else(|| format!("{flag}: unknown language '{s}'"))?);
            }
            other => return Err(format!("{other} is not an option of --make-approach-video")),
        }
        i += used;
    }
    if r.query.is_empty() {
        return Err("--make-approach-video needs a city, an airport or a runway".into());
    }
    Ok(r)
}

fn aircraft_key(k: &str) -> Result<String, String> {
    let ok: Vec<&'static crate::aircraft::Spec> = approachpick::aircraft();
    match crate::aircraft::by_key(k.trim()).filter(|s| ok.iter().any(|o| std::ptr::eq(*o, *s))) {
        Some(s) => Ok(s.keys.first().copied().unwrap_or(k).to_string()),
        None => Err(format!("--aircraft: '{k}' is not an aircraft the trainer flies (try {})", ok.iter().filter_map(|s| s.keys.first()).copied().collect::<Vec<_>>().join(", "))),
    }
}

pub fn parse_ending(s: &str) -> Result<EndAsk, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "land" | "landing" => Ok(EndAsk::Land),
        "missed" | "go-around" | "goaround" | "missed-approach" => Ok(EndAsk::Missed),
        "surprise" | "maybe" => Ok(EndAsk::Surprise(None)),
        o => Err(format!("--ending: expected land, missed, surprise or maybe, got '{o}'")),
    }
}

pub fn parse_start(s: &str) -> Result<StartAsk, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "faf" | "final" => Ok(StartAsk::Faf),
        "start" | "begin" | "iaf" | "whole" | "all" => Ok(StartAsk::Start),
        o => o.parse::<f64>().ok().filter(|x| x.is_finite() && *x >= 0.0).map(StartAsk::Secs).ok_or_else(|| format!("expected faf, start or seconds, got '{o}'")),
    }
}

fn weather(s: &str) -> Result<String, String> {
    let w = s.trim().to_ascii_lowercase();
    let w = if w == "storms" { "storm".to_string() } else { w };
    WEATHER.iter().find(|x| **x == w).map(|x| x.to_string()).ok_or_else(|| format!("--weather: expected one of {}, got '{s}'", WEATHER.join(", ")))
}

fn fps(x: f64) -> Result<u32, String> {
    if (10.0..=120.0).contains(&x) && x.fract() == 0.0 { Ok(x as u32) } else { Err(format!("--video-fps: a whole number from 10 to 120, got {x}")) }
}

fn quality(s: &str) -> Result<String, String> {
    crate::graphics::Preset::parse(s.trim()).map(|_| s.trim().to_ascii_lowercase()).ok_or_else(|| format!("--graphics: expected very-low, low, medium, high or ultra, got '{s}'"))
}

// ---------------------------------------------------------------- finding it

/// What the words came to.
#[derive(Clone, Debug)]
pub enum Outcome {
    /// Found: the job, ready.
    Ready(Box<Plan>),
    /// A question back (`status: ambiguous`, [`EXIT_AMBIGUOUS`]).
    Ambiguous(Value),
    /// Nothing fits (`status: not_found`, [`EXIT_NOT_FOUND`]).
    NotFound(Value),
    /// The approach was found but could not be built.
    Failed(Value),
}

/// A video ready to make: the approach found and the job for it.
#[derive(Clone, Debug)]
pub struct Plan {
    pub job: Job,
    /// The answer's fields, said back (the `resolved`, `minimums`, `notes` ... of the JSON).
    pub fields: Map<String, Value>,
}

/// The words that pick a choice, with what was asked of the runway kept.
fn query_for(place: &str, said: &str) -> String {
    format!("{place} {said}").trim().to_string()
}

fn answer(status: &str, query: &str, more: Value) -> Value {
    let mut m = Map::new();
    m.insert("status".into(), json!(status));
    m.insert("query".into(), json!(query));
    if let Value::Object(o) = more {
        m.extend(o);
    }
    m.insert("notice".into(), json!(NOTICE));
    Value::Object(m)
}

/// The words found and the job made, with the defaults: the best guided approach
/// to the runway (or to the default runway), its first transition, the C172RG, from
/// the final approach fix, noon, clear, 1080p30, the training overlays, in the
/// Videos folder under a name of its own. `taken` says which files exist.
pub fn plan(r: &Request, date: &str, taken: &dyn Fn(&Path) -> bool) -> Outcome {
    let ask = approachpick::parse_query(&r.query);
    let q = r.query.as_str();
    let c = match approachpick::resolve_ask(&ask) {
        Resolved::Found(c) => c,
        Resolved::Airports(hits) => {
            let choices: Vec<Value> = hits.iter().map(|h| json!({"airport": h.ident, "name": h.name, "city": h.city, "published_procedures": h.published, "query": query_for(&h.ident, &ask.said)})).collect();
            return Outcome::Ambiguous(answer("ambiguous", q, json!({"what": "airport", "question": format!("\"{}\" fits several airports. Which one?", ask.place), "choices": choices})));
        }
        Resolved::Approaches { airport, asked, approaches } => {
            let choices: Vec<Value> = approaches.iter().map(|a| json!({"airport": airport, "approach": a.name, "title": a.title, "runway": a.runway, "query": query_for(&airport, &a.name)})).collect();
            return Outcome::Ambiguous(answer("ambiguous", q, json!({"what": "runway", "question": format!("{airport} has {asked} approaches to more than one runway. Which one?"), "airport": airport, "choices": choices})));
        }
        Resolved::Runway { airport, asked, .. } if asked.is_empty() => {
            return Outcome::NotFound(answer("not_found", q, json!({"what": "approach", "airport": airport, "message": format!("{airport} has no approach the trainer can fly."), "choices": []})));
        }
        Resolved::Runway { airport, asked, runways } => {
            let choices: Vec<Value> = runways.iter().map(|w| json!({"airport": airport, "runway": w, "query": query_for(&airport, w)})).collect();
            return Outcome::NotFound(answer("not_found", q, json!({"what": "runway", "airport": airport, "message": format!("{airport} has no instrument approach to runway {asked}. These runways have one."), "choices": choices})));
        }
        Resolved::NoApproach { airport, asked, approaches } => {
            let choices: Vec<Value> = approaches.iter().map(|a| json!({"airport": airport, "approach": a.name, "title": a.title, "runway": a.runway, "query": query_for(&airport, &a.name)})).collect();
            return Outcome::NotFound(answer("not_found", q, json!({"what": "approach", "airport": airport, "message": format!("{airport} has no approach that fits \"{asked}\". It has these."), "choices": choices})));
        }
        Resolved::Runways { airport, asked, approaches } => {
            let choices: Vec<Value> = approaches.iter().map(|a| json!({"airport": airport, "approach": a.name, "title": a.title, "runway": a.runway, "query": query_for(&airport, &a.name)})).collect();
            return Outcome::Ambiguous(answer("ambiguous", q, json!({"what": "runway", "question": format!("\"{q}\" names more than one runway ({}). Which one?", asked.join(", ")), "airport": airport, "choices": choices})));
        }
        Resolved::NoPlace => {
            return Outcome::NotFound(answer("not_found", q, json!({"what": "airport", "message": format!("\"{q}\" names no airport. Give a city, an airport's name, or its ICAO or IATA code, with the runway if you like (\"KSFO 28R\")."), "choices": []})));
        }
        Resolved::NoAirport => {
            return Outcome::NotFound(answer("not_found", q, json!({"what": "airport", "message": format!("No airport fits \"{}\". Give a city, an airport's name, or its ICAO or IATA code (KMRY, MRY).", ask.place), "choices": []})));
        }
    };
    // the approach's facts, for its transitions and its alternatives.
    let groups = crate::approachplan::list(&c.airport);
    let Some(sum) = groups.iter().flat_map(|g| &g.approaches).find(|s| s.name == c.approach).cloned() else {
        return Outcome::Failed(answer("failed", q, json!({"error": format!("{} {} is listed but could not be read", c.airport, c.approach)})));
    };
    let transition = match &r.transition {
        None => c.transition.clone(),
        Some(None) => None,
        Some(Some(t)) if sum.transitions.contains(t) => Some(t.clone()),
        Some(Some(t)) => {
            let mut choices: Vec<Value> = vec![json!({"transition": null, "query": "--transition none"})];
            choices.extend(sum.transitions.iter().map(|x| json!({"transition": x, "query": format!("--transition {x}")})));
            return Outcome::NotFound(answer("not_found", q, json!({"what": "transition", "airport": c.airport, "approach": c.approach, "message": format!("{} has no transition {t}.", sum.title), "choices": choices})));
        }
    };
    let plan = match crate::approachplan::build(&c.airport, &c.approach, transition.as_deref()) {
        Ok(p) => p,
        Err(e) => return Outcome::Failed(answer("failed", q, json!({"error": format!("{} {} could not be built: {e:?}", c.airport, c.approach)}))),
    };
    let mins = crate::approachfly::minimums_for(&plan, r.minimums_ft);
    // the job.
    let name = video::file_name(&c.airport, &c.approach, date);
    let out = match out_path(r.out.as_deref(), &name, taken) {
        Ok(p) => p,
        Err(e) => return Outcome::Failed(answer("failed", q, json!({"error": e}))),
    };
    let mut opts = Opts::new(out);
    if let Some((w, h)) = r.size {
        (opts.width, opts.height) = (w, h);
    }
    opts.fps = r.fps.unwrap_or(opts.fps);
    opts.overlays = r.overlays.unwrap_or(opts.overlays);
    opts.view = r.view.unwrap_or(opts.view);
    opts.max_seconds = r.max_seconds;
    opts.tile_timeout_s = r.tile_timeout_s.unwrap_or(opts.tile_timeout_s);
    opts.head_motion = r.head_motion;
    opts.quality = r.quality.clone().unwrap_or(opts.quality);
    opts.ffmpeg = r.ffmpeg.clone();
    let ending = match r.ending.unwrap_or(EndAsk::Land) {
        EndAsk::Land => Ending::Land,
        EndAsk::Missed => Ending::Missed,
        EndAsk::Surprise(seed) => Ending::Surprise(seed.unwrap_or_else(crate::approachhand::clock_seed)),
    };
    let start = r.start.unwrap_or(StartAsk::Faf);
    let job = Job {
        airport: c.airport.clone(),
        approach: c.approach.clone(),
        transition: transition.clone(),
        aircraft: r.aircraft.clone().unwrap_or_else(|| DEFAULT_AIRCRAFT.to_string()),
        ending,
        minimums_ft: r.minimums_ft,
        start_secs: if let StartAsk::Secs(s) = start { s } else { 0.0 },
        from_faf: start == StartAsk::Faf,
        hour: Some(r.hour.unwrap_or(12.0)),
        weather: Some(r.weather.clone().unwrap_or_else(|| "clear".into())),
        offline: r.offline,
        lang: r.lang.clone(),
        video: opts,
    };
    // what is said back.
    let db = crate::airports::Db::get();
    let apt = db.find(&c.airport).map(|i| &db.apts[i as usize]);
    let kind = if mins.kind == crate::approachfly::MinimumsKind::Decision { "DA" } else { "MDA" };
    let minimums = match mins.source {
        crate::approachfly::MinimumsSource::Entered => json!({"source": "entered", "kind": kind, "ft": mins.ft, "note": format!("{kind} {:.0} ft MSL as given (from the plate, by you). The coach calls minimums against it.", mins.ft)}),
        crate::approachfly::MinimumsSource::TrainerDefault => json!({"source": "trainer_default", "kind": kind, "ft": mins.ft.round(), "note": format!(
            "No minimums were given, so the trainer's default was used: {kind} {:.0} ft MSL, {:.0} ft above the threshold. It is NOT a published minimum{}. Read the DA or MDA off the current plate and pass it with --minimums (minimums_ft).",
            mins.ft, crate::approachfly::TRAINER_DEFAULT_FT, if c.generated { " (a generated procedure has none)" } else { "" })}),
    };
    let others: Vec<Value> = groups.iter().flat_map(|g| &g.approaches).filter(|s| s.name != c.approach).map(|s| json!({"approach": s.name, "title": s.title, "runway": s.runway, "query": query_for(&c.airport, &s.name)})).collect();
    let mut notes: Vec<String> = Vec::new();
    if c.generated {
        notes.push("This airport has no published procedure in the FAA data: the approach is the game's own, generated, not a published procedure, and the video says so.".into());
    }
    notes.push("The video is flown by the trainer's autopilot, from the pilot's seat, with the coach's captions.".into());
    if ask.runway.is_none() && ask.ident.is_none() && ask.kinds.is_empty() {
        notes.push(format!("No runway was named: the runway with the best guided approach was chosen ({}). The other approaches are listed under alternatives.", c.runway.as_deref().unwrap_or("circling")));
    }
    if video::find_ffmpeg(job.video.ffmpeg.as_deref()).is_none() {
        notes.push(video::NO_FFMPEG.into());
    }
    if !crate::atc::tts::Tts::available() {
        notes.push("The voice pack is not installed (fablegame --atc-install): the narration will be silent; the captions and subtitles carry the coach.".into());
    }
    let frames = job.video.max_seconds.map(|s| (s * job.video.fps as f64).round());
    notes.push(match frames {
        Some(n) => format!("{n:.0} frames. Every frame is drawn at full quality and waits for the scenery: with a GPU, minutes; with software rendering about {} to {} s a frame ({:.0} to {:.0} min).", SOFTWARE_PACE.0, SOFTWARE_PACE.1, n * SOFTWARE_PACE.0 / 60.0, n * SOFTWARE_PACE.1 / 60.0),
        None => format!("Every frame is drawn at full quality and waits for the scenery: with a GPU this takes minutes; with software rendering about {} to {} s a frame, hours for a whole approach.", SOFTWARE_PACE.0, SOFTWARE_PACE.1),
    });
    let ac = crate::aircraft::by_key(&job.aircraft);
    let mut fields = Map::new();
    fields.insert("resolved".into(), json!({
        "airport": c.airport, "airport_name": apt.map(|a| a.name.clone()), "city": apt.map(|a| a.city.clone()),
        "approach": c.approach, "title": c.title, "runway": c.runway, "transition": transition,
        "generated": c.generated, "vertical_guidance": format!("{:?}", sum.vertical).to_lowercase(),
        "cifp_cycle": plan.cycle.as_ref().map(|cy| json!({"ident": cy.ident, "from": cy.from, "to": cy.to})),
        "query": query_for(&c.airport, &c.approach),
    }));
    fields.insert("aircraft".into(), json!({"key": job.aircraft, "name": ac.map(|s| s.name)}));
    fields.insert("ending".into(), json!(match job.ending { Ending::Land => "land", Ending::Missed => "missed", Ending::Surprise(_) => "surprise" }));
    if let Ending::Surprise(seed) = job.ending {
        fields.insert("surprise_seed".into(), json!(seed));
    }
    fields.insert("starts".into(), match start {
        StartAsk::Faf => json!("faf"),
        StartAsk::Start => json!("start"),
        StartAsk::Secs(s) => json!(s),
    });
    fields.insert("minimums".into(), minimums);
    fields.insert("out".into(), json!(job.video.out));
    fields.insert("job".into(), serde_json::to_value(&job).unwrap_or(Value::Null));
    fields.insert("alternatives".into(), json!(others));
    fields.insert("notes".into(), json!(notes));
    Outcome::Ready(Box::new(Plan { job, fields }))
}

/// Where the video goes: `out` a folder (or none: the Videos folder) and the
/// name made from the airport, the approach and the date, or `out` a file; in
/// either case a name not taken (`name (2).mp4` ...), never over a file.
pub fn out_path(out: Option<&Path>, name: &str, taken: &dyn Fn(&Path) -> bool) -> Result<PathBuf, String> {
    let Some(o) = out else { return Ok(video::free_path(&video::default_dir(), name, taken)) };
    let o = std::path::absolute(o).unwrap_or_else(|_| o.to_path_buf());
    let folder = o.is_dir() || o.as_os_str().to_string_lossy().ends_with(['/', '\\']) || o.extension().is_none();
    if folder {
        return Ok(video::free_path(&o, name, taken));
    }
    if !o.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) {
        return Err(format!("--out: the video is an MP4: give a folder or a file ending in .mp4, not {}", o.display()));
    }
    let file = o.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| name.to_string());
    Ok(video::free_path(o.parent().unwrap_or(Path::new(".")), &file, taken))
}

/// A video's name is taken when anything a run writes under it exists, or a video
/// is being made under it (`approachvideo::taken`).
pub fn taken(p: &Path) -> bool {
    video::taken(p)
}

// ---------------------------------------------------------------- the command

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    // (whoever reads it may have gone: the video is made all the same)
    let _ = writeln!(out, "{line}").and_then(|_| out.flush());
}

fn exit_for(o: &Outcome) -> i32 {
    match o {
        Outcome::Ready(_) => EXIT_OK,
        Outcome::Ambiguous(_) => EXIT_AMBIGUOUS,
        Outcome::NotFound(_) => EXIT_NOT_FOUND,
        Outcome::Failed(_) => EXIT_FAILED,
    }
}

/// The plan's answer: `status` and the fields.
pub fn plan_json(status: &str, p: &Plan, query: &str, dry_run: bool) -> Value {
    let mut m = p.fields.clone();
    m.insert("dry_run".into(), json!(dry_run));
    answer(status, query, Value::Object(m))
}

/// `--make-approach-video`: the command line read, the approach found, the
/// video made (or, with `--dry-run`, what would be made said). Returns the exit code.
pub fn main(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return EXIT_OK;
    }
    let r = match parse(args) {
        Ok(r) => r,
        Err(e) => {
            say(&json!({"status": "failed", "error": e, "usage": USAGE, "notice": NOTICE}).to_string());
            eprintln!("error: {e}");
            return EXIT_USAGE;
        }
    };
    let o = plan(&r, &video::today(), &taken);
    let code = exit_for(&o);
    let mut p = match o {
        Outcome::Ready(p) => p,
        Outcome::Ambiguous(v) | Outcome::NotFound(v) | Outcome::Failed(v) => {
            say(&v.to_string());
            return code;
        }
    };
    if r.dry_run {
        say(&plan_json("ok", &p, &r.query, true).to_string());
        return EXIT_OK;
    }
    // the name taken at once (its parts folder made), so that two runs never write one file.
    if let Err(e) = reserve(&mut p.job) {
        say(&answer("failed", &r.query, json!({"error": e})).to_string());
        return EXIT_FAILED;
    }
    p.fields.insert("out".into(), json!(p.job.video.out));
    p.fields.insert("job".into(), serde_json::to_value(&p.job).unwrap_or(Value::Null));
    say(&format!("plan {}", plan_json("ok", &p, &r.query, false)));
    // a line "cancel" on standard input stops it.
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let c2 = cancel.clone();
    let _ = std::thread::Builder::new().name("cancel".into()).spawn(move || {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            if l.trim().eq_ignore_ascii_case("cancel") {
                c2.store(true, std::sync::atomic::Ordering::SeqCst);
                break;
            }
        }
    });
    let result = video::render(&p.job, None, &cancel, |pr: &Progress| {
        say(&format!("progress {}", serde_json::to_string(pr).unwrap_or_default()));
    });
    let parts = video::parts_dir(&p.job.video.out);
    let (status, code, more) = match result {
        Ok(s) => ("ok", EXIT_OK, finished(s)),
        Err(_) if cancel.load(std::sync::atomic::Ordering::SeqCst) => {
            let _ = std::fs::remove_dir_all(&parts);
            ("cancelled", EXIT_CANCELLED, json!({"error": "cancelled; nothing was kept"}))
        }
        Err(e) => {
            // (an empty parts folder goes; one with frames in it is left to say what was made)
            let _ = std::fs::remove_dir(&parts);
            ("failed", EXIT_FAILED, json!({"error": e.to_string()}))
        }
    };
    let mut v = plan_json(status, &p, &r.query, false);
    if let (Value::Object(m), Value::Object(x)) = (&mut v, more) {
        m.extend(x);
    }
    say(&v.to_string());
    code
}

/// The finished video's part of the answer: where it is, its summary, and its debrief.
fn finished(mut s: Summary) -> Value {
    let debrief = s.debrief.take();
    let note = match &debrief {
        Some(_) => "The debrief grades the flight shown in the video, flown by the trainer's autopilot: a record of the procedure as flown, not a pilot's grade.",
        None => "No debrief: the video ended before the flight did (a --video-max-seconds limit, or it stopped early).",
    };
    json!({"path": s.path, "summary": s, "debrief": debrief, "debrief_note": note})
}

/// Takes the job's file name by making its parts folder; another name if it is taken meanwhile.
fn reserve(job: &mut Job) -> Result<(), String> {
    job.video.out = video::reserve(&job.video.out)?;
    Ok(())
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn approachplan_first_transition(apt: &str, app: &str) -> Option<String> {
        crate::approachplan::list(apt).iter().flat_map(|g| g.approaches.clone()).find(|s| s.name == app)?.transitions.first().cloned()
    }

    fn ready(q: &str) -> Box<Plan> {
        let r = Request { query: q.into(), ..Request::default() };
        match plan(&r, "2026-12-13", &|_| false) {
            Outcome::Ready(p) => p,
            o => panic!("{q}: {o:?}"),
        }
    }

    /// The natural ways of naming an approach, each to the approach it means.
    #[test]
    fn words_to_approaches() {
        let found = |q: &str| match approachpick::resolve(q, None) {
            Resolved::Found(c) => (c.airport, c.approach),
            o => panic!("{q}: {o:?}"),
        };
        let a = |x: &str, y: &str| (x.to_string(), y.to_string());
        assert_eq!(found("KSFO 28R"), a("KSFO", "I28R"));
        assert_eq!(found("San Francisco, runway 28R"), a("KSFO", "I28R"));
        assert_eq!(found("san francisco rwy 28r"), a("KSFO", "I28R"));
        assert_eq!(found("SFO ILS 28R"), a("KSFO", "I28R"));
        assert_eq!(found("ILS 28R at San Francisco"), a("KSFO", "I28R"));
        assert_eq!(found("KMRY RNAV 28L"), a("KMRY", "R28LY"));
        assert_eq!(found("KMRY R28LY"), a("KMRY", "R28LY"));
        assert_eq!(found("Monterey, RNAV (GPS) Y RWY 28L"), a("KMRY", "R28LY"));
        assert_eq!(found("KSFO RNAV Z 28R"), a("KSFO", "R28RZ"));
        assert_eq!(found("KSFO LOC 28R").1, "L28R");
        // the city alone: its airport and the best guided approach there.
        let (apt, app) = found("Monterey");
        assert_eq!(apt, "KMRY");
        assert!(app.starts_with('I'), "{app}");
        assert_eq!(found("San Francisco, CA").0, "KSFO");
        // split right.
        let k = approachpick::parse_query("San Francisco, runway 28R");
        assert_eq!((k.place.as_str(), k.runway.as_deref(), k.said.as_str()), ("San Francisco", Some("28R"), "runway 28R"));
        let k = approachpick::parse_query("KMRY RNAV (GPS) Y RWY 28L");
        assert_eq!((k.place.as_str(), k.runway.as_deref(), k.kinds.clone(), k.variant), ("KMRY", Some("28L"), vec!["RNAV".to_string(), "GPS".to_string()], Some('Y')));
        // a code that looks like an ident is a place when it is alone.
        assert_eq!(approachpick::parse_query("S50").place, "S50");
    }

    /// Several airports or runways: the choices, each with the words that pick it; unknown places and runways: not found.
    #[test]
    fn ambiguous_and_not_found() {
        let r = |q: &str| plan(&Request { query: q.into(), ..Request::default() }, "2026-12-13", &|_| false);
        match r("New York") {
            Outcome::Ambiguous(v) => {
                assert_eq!((v["status"].as_str(), v["what"].as_str()), (Some("ambiguous"), Some("airport")));
                let q: Vec<&str> = v["choices"].as_array().unwrap().iter().map(|c| c["query"].as_str().unwrap()).collect();
                assert!(q.contains(&"KJFK") && q.contains(&"KLGA"), "{q:?}");
                assert!(v["notice"].as_str().unwrap().contains("not for navigation"));
            }
            o => panic!("{o:?}"),
        }
        // with the runway kept in each choice's words.
        match r("New York 4R") {
            Outcome::Ambiguous(v) => assert!(v["choices"].as_array().unwrap().iter().any(|c| c["query"] == "KJFK 4R"), "{v}"),
            o => panic!("{o:?}"),
        }
        // a kind flown to two runways: which one.
        match r("KMRY RNAV") {
            Outcome::Ambiguous(v) => {
                assert_eq!(v["what"], "runway");
                let rw: Vec<&str> = v["choices"].as_array().unwrap().iter().filter_map(|c| c["runway"].as_str()).collect();
                assert!(rw.contains(&"28L") && rw.contains(&"10R"), "{v}");
                assert!(v["choices"].as_array().unwrap().iter().all(|c| c["query"].as_str().unwrap().starts_with("KMRY ")));
            }
            o => panic!("{o:?}"),
        }
        match r("zzzzqqq") {
            Outcome::NotFound(v) => assert_eq!((v["status"].as_str(), v["what"].as_str()), (Some("not_found"), Some("airport"))),
            o => panic!("{o:?}"),
        }
        match r("KSFO 33") {
            Outcome::NotFound(v) => {
                assert_eq!(v["what"], "runway");
                assert!(v["choices"].as_array().unwrap().iter().any(|c| c["query"] == "KSFO 28R"), "{v}");
            }
            o => panic!("{o:?}"),
        }
        match r("KSFO NDB 28R") {
            Outcome::NotFound(v) => assert!(v["what"] == "approach" && v["choices"].as_array().unwrap().iter().any(|c| c["query"] == "KSFO I28R"), "{v}"),
            o => panic!("{o:?}"),
        }
        match r("KMRY X99Q") {
            Outcome::NotFound(v) => assert_eq!(v["what"], "approach"),
            o => panic!("{o:?}"),
        }
        let t = Request { query: "KSFO 28R".into(), transition: Some(Some("NOPE".into())), ..Request::default() };
        match plan(&t, "2026-12-13", &|_| false) {
            Outcome::NotFound(v) => assert!(v["what"] == "transition" && v["choices"].as_array().unwrap().iter().any(|c| c["transition"] == "ARCHI"), "{v}"),
            o => panic!("{o:?}"),
        }
        assert_eq!((exit_for(&r("New York")), exit_for(&r("zzzzqqq")), exit_for(&r("KSFO 28R"))), (EXIT_AMBIGUOUS, EXIT_NOT_FOUND, EXIT_OK));
        // a runway and no place: no airport named, said so (not "runway" taken for a place).
        match r("runway 28R") {
            Outcome::NotFound(v) => {
                assert_eq!(v["what"], "airport");
                assert!(v["message"].as_str().unwrap().contains("names no airport"), "{v}");
            }
            o => panic!("{o:?}"),
        }
        // a runway number no runway has: the runway is what is wrong, not the airport.
        match r("KSFO 99") {
            Outcome::NotFound(v) => assert!(v["what"] == "runway" && v["airport"] == "KSFO" && v["message"].as_str().unwrap().contains("runway 99"), "{v}"),
            o => panic!("{o:?}"),
        }
        // two runways: which one, not the last one silently.
        match r("KSFO 28R 28L") {
            Outcome::Ambiguous(v) => {
                assert_eq!(v["what"], "runway");
                let q: Vec<&str> = v["choices"].as_array().unwrap().iter().map(|c| c["query"].as_str().unwrap()).collect();
                assert!(q.contains(&"KSFO I28R") && q.contains(&"KSFO I28L"), "{v}");
            }
            o => panic!("{o:?}"),
        }
    }

    /// The training video's defaults, said back plainly, the minimums' source among them.
    #[test]
    fn defaults_and_the_answer() {
        let p = ready("KSFO 28R");
        let j = &p.job;
        assert_eq!((j.airport.as_str(), j.approach.as_str(), j.aircraft.as_str(), j.ending, j.minimums_ft), ("KSFO", "I28R", DEFAULT_AIRCRAFT, Ending::Land, None));
        assert_eq!(j.transition.as_deref(), approachplan_first_transition("KSFO", "I28R").as_deref());
        assert!(j.transition.is_some());
        assert!(j.from_faf && j.start_secs == 0.0 && j.hour == Some(12.0) && j.weather.as_deref() == Some("clear"));
        assert_eq!((j.video.width, j.video.height, j.video.fps, j.video.overlays, j.video.view, j.video.max_seconds), (1920, 1080, 30, Overlays::training(), View::Cockpit, None));
        assert_eq!(j.video.out, video::default_dir().join("KSFO-I28R-2026-12-13.mp4"));
        let v = plan_json("ok", &p, "KSFO 28R", true);
        assert_eq!((v["status"].as_str(), v["dry_run"].as_bool()), (Some("ok"), Some(true)));
        assert_eq!((v["resolved"]["airport"].as_str(), v["resolved"]["approach"].as_str(), v["resolved"]["runway"].as_str()), (Some("KSFO"), Some("I28R"), Some("28R")));
        assert_eq!(v["resolved"]["vertical_guidance"], "glideslope");
        assert!(v["resolved"]["cifp_cycle"]["ident"].is_string());
        assert_eq!(v["aircraft"]["name"], "Cessna 172RG");
        // no minimums given: the trainer's default, said to be no published minimum.
        assert_eq!((v["minimums"]["source"].as_str(), v["minimums"]["kind"].as_str()), (Some("trainer_default"), Some("DA")));
        assert!(v["minimums"]["note"].as_str().unwrap().contains("NOT a published minimum"));
        assert!(v["minimums"]["ft"].as_f64().unwrap() > 200.0);
        assert!(v["notice"].as_str().unwrap().contains("not for navigation"));
        assert!(v["alternatives"].as_array().unwrap().iter().any(|a| a["query"] == "KSFO R28RZ"));
        // the job in the answer is the job (plain data both ways).
        let back: Job = serde_json::from_value(v["job"].clone()).unwrap();
        assert_eq!(&back, j);
        // minimums given: theirs.
        let r = Request { query: "KSFO 28R".into(), minimums_ft: Some(213.0), ..Request::default() };
        let Outcome::Ready(p) = plan(&r, "2026-12-13", &|_| false) else { panic!() };
        assert_eq!(p.fields["minimums"]["source"], "entered");
        assert_eq!(p.job.minimums_ft, Some(213.0));
        // a generated approach says so.
        let p = ready("EBBR");
        assert_eq!(p.fields["resolved"]["generated"], true);
        assert!(p.fields["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("generated, not a published procedure")));
    }

    /// The name from the airport, the approach and the date; never over a file.
    #[test]
    fn output_names() {
        let none = |_: &Path| false;
        let v = std::path::absolute(Path::new("/v")).unwrap();
        assert_eq!(out_path(Some(Path::new("/v/clips/")), "KSFO-I28R-2026-12-13.mp4", &none).unwrap(), v.join("clips").join("KSFO-I28R-2026-12-13.mp4"));
        assert_eq!(out_path(Some(Path::new("/v/clips")), "A.mp4", &none).unwrap(), v.join("clips").join("A.mp4"));
        assert_eq!(out_path(Some(Path::new("/v/mine.mp4")), "A.mp4", &none).unwrap(), v.join("mine.mp4"));
        assert!(out_path(Some(Path::new("/v/mine.mov")), "A.mp4", &none).is_err());
        let busy = |p: &Path| p.ends_with("mine.mp4") || p.ends_with("A.mp4") || p.ends_with("A (2).mp4");
        assert_eq!(out_path(Some(Path::new("/v/mine.mp4")), "A.mp4", &busy).unwrap(), v.join("mine (2).mp4"));
        assert_eq!(out_path(Some(Path::new("/v")), "A.mp4", &busy).unwrap(), v.join("A (3).mp4"));
        assert_eq!(out_path(None, "A.mp4", &none).unwrap(), video::default_dir().join("A.mp4"));
        // a run takes its name at once: the next one gets another.
        let dir = std::env::temp_dir().join(format!("fablegame-make-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut j = ready("KSFO 28R").job;
        j.video.out = dir.join("KSFO-I28R-2026-12-13.mp4");
        let mut k = j.clone();
        reserve(&mut j).unwrap();
        reserve(&mut k).unwrap();
        assert_eq!(j.video.out, dir.join("KSFO-I28R-2026-12-13.mp4"));
        assert_eq!(k.video.out, dir.join("KSFO-I28R-2026-12-13 (2).mp4"));
        assert!(taken(&j.video.out) && video::parts_dir(&k.video.out).is_dir());
        let r = Request { query: "KSFO 28R".into(), out: Some(dir.clone()), ..Request::default() };
        let Outcome::Ready(p) = plan(&r, "2026-12-13", &taken) else { panic!() };
        assert_eq!(p.job.video.out, dir.join("KSFO-I28R-2026-12-13 (3).mp4"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The command line read, and what it makes of it handed on to the video run's own parser.
    #[test]
    fn command_line_round_trip() {
        let a = s(&["--make-approach-video", "Monterey, RNAV 28L", "--aircraft", "bonanza", "--missed", "--minimums", "500 ft", "--time", "18.5", "--weather", "Storms", "--video-size", "640x360", "--video-fps", "24", "--video-overlays", "coach,plate", "--video-view", "cuts", "--video-max-seconds", "6", "--out", "/tmp/x/", "--offline", "--dry-run", "--transition", "none", "--from", "start", "--lang", "fr"]);
        let r = parse(&a).unwrap();
        assert_eq!((r.query.as_str(), r.aircraft.as_deref(), r.ending, r.minimums_ft, r.hour, r.weather.as_deref()), ("Monterey, RNAV 28L", Some("bonanza"), Some(EndAsk::Missed), Some(500.0), Some(18.5), Some("storm")));
        assert_eq!((r.size, r.fps, r.view, r.max_seconds, r.transition.clone(), r.start, r.lang.as_deref()), (Some((640, 360)), Some(24), Some(View::Cuts), Some(6.0), Some(None), Some(StartAsk::Start), Some("fr")));
        assert!(r.dry_run && r.offline);
        let Outcome::Ready(p) = plan(&r, "2026-12-13", &|_| false) else { panic!() };
        let j = &p.job;
        assert_eq!((j.approach.as_str(), j.transition.as_deref(), j.ending, j.from_faf), ("R28LY", None, Ending::Missed, false));
        assert_eq!(j.video.out, std::path::absolute(Path::new("/tmp/x")).unwrap().join("KMRY-R28LY-2026-12-13.mp4"));
        // the video run reads the job's arguments back as the same flight.
        let parsed = crate::cli::parse_args_from(&j.args()).unwrap();
        let f = parsed.fly_approach.unwrap();
        assert_eq!((f.airport.as_str(), f.approach.as_str(), f.transition.as_deref(), f.minimums_ft, f.ending), ("KMRY", "R28LY", None, Some(500.0), crate::approachfly::Ending::Missed));
        let v = parsed.video.unwrap();
        assert_eq!((v.width, v.height, v.fps, v.view, v.max_seconds), (640, 360, 24, View::Cuts, Some(6.0)));
        assert!(v.overlays.coach && v.overlays.plate && !v.overlays.gates);
        assert_eq!(parsed.aircraft.as_deref(), Some("bonanza"));
        // the surprise with or without its seed; the defaults' own words.
        assert_eq!(parse(&s(&["--make-approach-video", "KSFO", "--surprise", "7"])).unwrap().ending, Some(EndAsk::Surprise(Some(7))));
        assert_eq!(parse(&s(&["--make-approach-video", "KSFO", "--surprise", "--dry-run"])).unwrap(), Request { query: "KSFO".into(), ending: Some(EndAsk::Surprise(None)), dry_run: true, ..Request::default() });
        assert_eq!(parse(&s(&["--make-approach-video", "KSFO", "--from", "1150"])).unwrap().start, Some(StartAsk::Secs(1150.0)));
        // what it refuses.
        for bad in [&["--make-approach-video"][..], &["--make-approach-video", "KSFO", "--aircraft", "starship"], &["--make-approach-video", "KSFO", "--weather", "fog"], &["--make-approach-video", "KSFO", "--video-size", "big"], &["--make-approach-video", "KSFO", "--minimums", "low"], &["--make-approach-video", "KSFO", "--warp", "4"], &["--dry-run"]] {
            assert!(parse(&s(bad)).is_err(), "{bad:?}");
        }
    }
}
