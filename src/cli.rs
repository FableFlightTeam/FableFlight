//! The command line: the options, their parsing and the usage line.

use crate::*;

/// `--cam-move`: the chase camera's yaw (deg), pitch (rad) and distance
/// eased from `from` to `to` between `t0` and `t1` (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CamMove {
    pub t0: f64,
    pub t1: f64,
    pub from: (f64, f64, f64),
    pub to: (f64, f64, f64),
}

impl CamMove {
    /// The camera at `t`, eased in and out (smoothstep).
    pub fn at(&self, t: f64) -> (f64, f64, f64) {
        let x = ((t - self.t0) / (self.t1 - self.t0)).clamp(0.0, 1.0);
        let s = x * x * (3.0 - 2.0 * x);
        let l = |a: f64, b: f64| a + (b - a) * s;
        (l(self.from.0, self.to.0), l(self.from.1, self.to.1), l(self.from.2, self.to.2))
    }
}

/// `--cam-fixed`: a camera standing still from `t0` to `t1` (s), placed
/// `at` metres (ahead along the heading, right, up) from the aircraft at `t0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CamFixed {
    pub t0: f64,
    pub t1: f64,
    pub at: [f64; 3],
}

/// A scripted mouse event (--click, --wheel), for screenshots and checks:
/// when, where the mouse goes first, and what it does (0 button up, 1 down,
/// 100 + n the wheel turned n notches).
#[derive(Clone, Copy, Debug)]
pub(crate) struct MouseScript {
    pub(crate) t: f64,
    pub(crate) at: Option<(f64, f64)>,
    pub(crate) ev: f64,
}

pub(crate) struct Args {
    pub(crate) lat: f64,
    pub(crate) lon: f64,
    pub(crate) alt: Option<f64>,
    /// starting height above the ground, instead of `alt` above sea level
    pub(crate) agl: Option<f64>,
    pub(crate) heading: f64,
    pub(crate) place: Option<String>,
    /// a route to start with.
    pub(crate) route: Option<String>,
    /// `--planner FROM,TO[,RWY,RWY]`: the start screen opens on the flight planner with that route made.
    pub(crate) planner: Option<String>,
    /// `--simbrief USER`: the planner imports that pilot's latest simbrief plan.
    pub(crate) simbrief: Option<String>,
    pub(crate) max_zoom: u8,
    pub(crate) hour: f64,
    pub(crate) clouds: f32,
    /// cumulonimbus storm cell amount 0..1
    pub(crate) storms: Option<f32>,
    /// storm cells placed by hand: distance (km), compass bearing (deg), tower radius (km)
    pub(crate) storm_at: Vec<(f64, f64, f64, Option<weather::CellKind>)>,
    /// --birds off|low|medium|high: birds for this run (birds.rs)
    pub(crate) birds: Option<graphics::Level>,
    /// --flock KIND,KM[,BEARING[,AGL]]: a flock that far from the start (repeatable)
    pub(crate) flocks: Vec<(birds::Kind, f64, f64, Option<f64>)>,
    /// --balloons off|low|medium|high: hot-air balloons for this run (balloons.rs)
    pub(crate) balloons: Option<graphics::Level>,
    /// --turbines off|low|medium|high: wind turbines for this run (turbines.rs)
    pub(crate) turbines: Option<graphics::Level>,
    /// --boats off|low|medium|high: boats and ships for this run (boats.rs)
    pub(crate) boats: Option<graphics::Level>,
    /// --boat-view KIND,YAW,PITCH,DIST: the outside camera on the nearest
    /// boat of a kind (boats.rs `Kind`, 0 container ship .. 7 runabout, -1
    /// any moving, 8 any moored) instead of the aircraft (degrees off its stern and above
    /// the water, metres away)
    pub(crate) boat_view: Option<[f64; 4]>,
    /// --trains off|low|medium|high: trains for this run (trains.rs)
    pub(crate) trains: Option<graphics::Level>,
    /// --train-view KIND,YAW,PITCH,DIST: the outside camera on the nearest
    /// moving train of a kind (trains.rs `KINDS`, 0 regional, 1 intercity,
    /// 2 high-speed, 3 freight, 4 metro, 5 tram, 6 light rail, 7 narrow
    /// gauge, 8 heritage; -1 any, -2 any on a bridge), from YAW degrees off its nose, PITCH up, DIST m
    pub(crate) train_view: Option<[f64; 4]>,
    /// --bird-view KIND,YAW,PITCH,DIST: the camera on the nearest flock
    /// doing something (birds.rs `view_target`: 0 gulls after a boat, 1
    /// over a harbour, 2 a murmuration, 3 a skein of geese, -1 any), from
    /// YAW degrees off its way, PITCH up, DIST m
    pub(crate) bird_view: Option<[f64; 4]>,
    /// --airlife off|low|medium|high: life at the small airfields for this run (airlife.rs)
    pub(crate) airlife: Option<graphics::Level>,
    /// --airlife-view KIND,YAW,PITCH,DIST: the outside camera on the nearest
    /// of a kind (airlife.rs `view_target`: 0 circuit traffic, 1 a glider, 2 a
    /// launch (tug or winch), 3 the jump ship, 4 a parachutist, 5 a crop
    /// duster, 6 a parked aircraft; -1 anything flying), from YAW degrees off
    /// its nose, PITCH up, DIST m; kinds 1 to 5 are made to happen near the
    /// camera if there are none
    pub(crate) airlife_view: Option<[f64; 4]>,
    /// --ramp off|low|medium|high: the ramp's vehicles at the big airports for
    /// this run (ramp.rs; otherwise as the airfield life is set)
    pub(crate) ramp: Option<graphics::Level>,
    /// --ramp-view KIND,YAW,PITCH,DIST: the outside camera on the nearest ramp
    /// vehicle of a kind (ramp.rs `Kind`: 0 fuel, 1 baggage, 2 catering, 3
    /// pushback, 4 follow-me; -1 any moving), degrees off its nose and above
    /// the ground, metres away
    pub(crate) ramp_view: Option<[f64; 4]>,
    /// --heli-view KIND,YAW,PITCH,DIST: one of the emergency helicopters
    /// (helis.rs) sent out at once and the outside camera on it: 0 an air
    /// ambulance coming in to land, 1 police orbiting, 2 an air ambulance
    /// lifting off from a hospital; from YAW degrees off its nose, PITCH up, DIST m
    pub(crate) heli_view: Option<[f64; 4]>,
    /// --details off|low|medium|high: the world's smaller touches for this
    /// run (lighthouses.rs, stadiums.rs, the cars' lights at night)
    pub(crate) details: Option<graphics::Level>,
    /// --detail-view KIND,YAW,PITCH,DIST: the outside camera on the nearest
    /// of a kind (game/details.rs: 0 a lighthouse's lamp, 1 a stadium's
    /// pitch, 2 a junction with traffic signals, 3 a chimney stack or cooling
    /// tower, 4 a smoking house chimney, 5 a bonfire, 6 a combine at work, 7 a
    /// tractor ploughing), from YAW degrees off north,
    /// PITCH up, DIST m; with kind 1 every venue is lit after dark
    pub(crate) detail_view: Option<[f64; 4]>,
    /// --power-lines off|low|medium|high: power lines for this run (power.rs)
    pub(crate) power_lines: Option<graphics::Level>,
    /// --power-data DIR_OR_URL: where the power line bundles come from
    pub(crate) power_data: Option<String>,
    /// --balloons-at KM,BEARING[,N[,AGL]]: a group of balloons up there now
    pub(crate) balloons_at: Option<(f64, f64, u32, Option<f64>)>,
    /// --balloon-view YAW,PITCH,DIST,HEIGHT: the outside camera on the
    /// nearest balloon instead of the aircraft (degrees from north and above
    /// the horizon, metres away, aimed that high above its basket floor)
    pub(crate) balloon_view: Option<[f64; 4]>,
    /// --squall-at: (km, bearing, length km) of squall lines
    pub(crate) squall_at: Vec<(f64, f64, f64)>,
    /// km,bearing: where the rain deck's area is centred, from the spawn
    pub(crate) rain_at: Option<(f64, f64)>,
    pub(crate) time_rate: Option<f64>,
    pub(crate) alto: Option<f32>,
    /// wind in knots and the direction it blows from, haze, day of year; open the F3 panel
    pub(crate) wind: Option<(f64, f64)>,
    pub(crate) haze: Option<f32>,
    pub(crate) day: Option<f64>,
    pub(crate) weather_panel: bool,
    pub(crate) challenge: Option<String>,
    /// a tutorial, checkride or mission to fly from the start (missions.rs ids)
    pub(crate) mission: Option<String>,
    /// the approach trainer, watching: an approach flown by itself from before its first fix
    /// (--fly-approach AIRPORT,APPROACH[,TRANSITION], with --missed, --minimums FT, --approach-skip SECS)
    pub(crate) fly_approach: Option<crate::approachfly::Setup>,
    trainer_missed: bool,
    trainer_minimums: Option<f64>,
    trainer_skip: f64,
    /// `--pause-menu briefing:N`: the briefing page it opens on.
    trainer_brief_page: usize,
    /// --hand: the pilot flies; --surprise SEED: "maybe", decided from the seed; --approach-student FAULTS: a scripted pilot
    trainer_hand: bool,
    trainer_surprise: Option<u64>,
    trainer_student: Option<crate::approachhand::Faults>,
    /// --trainer-overlays bare: no overlay at all, the coach's card included (for video)
    pub(crate) trainer_bare: bool,
    /// the approach trainer's start screen on an approach found from words (`--pick-approach QUERY[,RUNWAY[,TRANSITION]]`)
    pub(crate) pick_approach: Option<(String, Option<String>, Option<String>)>,
    /// the trainer's overlays for this run (`--trainer-overlays gates,profile,plate` or `none`): (gates, profile, plate)
    pub(crate) trainer_overlays: Option<(bool, bool, bool)>,
    /// `--approach-video OUT.mp4` and its `--video-*` options: the trainer flight made into a video (approachvideo.rs)
    pub(crate) video: Option<crate::approachvideo::Opts>,
    /// with `--pick-approach`: the flight's airport and approach still to be found from its words (in `main`)
    pub(crate) video_pick: bool,
    /// the `--video-*` options as they are read
    video_opts: crate::approachvideo::Opts,
    video_flags: bool,
    /// `--video-size` given (a 360 video has a size of its own otherwise)
    video_size: bool,
    /// real weather on for this run (else the saved setting, off when the command line sets the weather)
    pub(crate) live_weather: bool,
    /// print where it is storming now (weather radar) and quit
    pub(crate) find_storms: bool,
    pub(crate) vsync: bool,
    pub(crate) taa: bool,
    /// graphics preset and render resolution for this run (not saved; on a
    /// GPU without memory of its own the preset defaults to
    /// `graphics::integrated_preset` until the graphics settings are saved)
    pub(crate) graphics: Option<graphics::Preset>,
    pub(crate) storm_quality: Option<graphics::Level>,
    /// --dynamic FPS: dynamic quality on for this run, aiming for FPS (0: the display's)
    pub(crate) dynamic: Option<u16>,
    pub(crate) contrails: Option<bool>,
    /// --gusts | --no-gusts: the gusts drawn on grass, crops and water (gust.rs)
    pub(crate) gusts: Option<bool>,
    pub(crate) render_scale: Option<f32>,
    pub(crate) upscaler: Option<graphics::Upscaler>,
    /// log the frame rate once a second (average and slowest frame)
    pub(crate) fps_log: bool,
    /// --bench SECONDS: the launcher's graphics test (see `Bench`)
    pub(crate) bench: Option<f64>,
    /// draw without showing anything (benchmarks and scripted shots with the screen off)
    pub(crate) headless: bool,
    pub(crate) minimap_plan: Option<bool>,
    pub(crate) minimap_heading_up: Option<bool>,
    /// `--full-map`: start with the full-size map open (scripted screenshots)
    pub(crate) full_map: bool,
    pub(crate) offline: bool,
    /// --snow auto|off|always: snow on the ground for this run (snow.rs)
    pub(crate) snow: Option<snow::Mode>,
    pub(crate) shots: Vec<(f64, PathBuf, Option<(f64, f64, f64)>)>,
    /// record frames + audio to a directory: (dir, start, seconds), fixed 30 fps steps
    pub(crate) record: Option<(PathBuf, f64, f64)>,
    pub(crate) crash_at: Option<f64>,
    /// from this many seconds on, full throttle with the boost key held (the afterburners), for scripted screenshots and recordings
    pub(crate) boost_at: Option<f64>,
    /// --ap mode@secs: an autopilot button pressed then (ap, hdg, nav, apr, alt, vs), for scripted tests
    pub(crate) ap_script: Vec<(f64, String)>,
    /// a rocket drops its booster after this many seconds, likewise
    pub(crate) stage_at: Option<f64>,
    /// at this second, open the bays, arm, and drop one bomb (for scripted shots)
    pub(crate) drop_at: Option<f64>,
    /// at this second, switch to the bomb camera (as C does while a bomb falls)
    pub(crate) bomb_cam_at: Option<f64>,
    /// forced nuclear detonations: (at_s, km, bearing_deg) for scripted shots
    pub(crate) nuke_at: Vec<(f64, f64, f64)>,
    /// a rocket burns this engine group (0 all) once it is let go, or starts as the ship alone coming back
    pub(crate) engines: Option<usize>,
    pub(crate) ship: bool,
    /// game time stands still for this many wall-clock seconds at the start (tiles stream in)
    pub(crate) hold: f64,
    /// --warp N: time acceleration under the autopilot from the start (tests).
    pub(crate) warp: Option<u8>,
    pub(crate) size: (u32, u32),
    /// forced window or full screen.
    pub(crate) windowed: Option<bool>,
    pub(crate) imagery: String,
    /// Google Maps API key (else GOOGLE_MAPS_API_KEY, else the saved one)
    pub(crate) google_key: Option<String>,
    /// switch Google imagery on or off for good from the command line
    pub(crate) google: Option<bool>,
    /// and Google's photorealistic 3D tiles
    pub(crate) photoreal: Option<bool>,
    /// how much of the 3D tiles to stream
    pub(crate) photo_detail: Option<gmaps::Detail>,
    pub(crate) cam: Option<(f64, f64, f64)>,
    /// for scripted shots and recordings: chase camera moves (`--cam-move`)
    /// and fixed cameras by the aircraft's path (`--cam-fixed`)
    pub(crate) cam_moves: Vec<CamMove>,
    pub(crate) cam_fixed: Vec<CamFixed>,
    /// for scripted screenshots: the mouse at (x, y) window pixels, and the
    /// left button pressed and released at these times (s)
    pub(crate) cursor: Option<(f64, f64)>,
    pub(crate) clicks: Vec<MouseScript>,
    pub(crate) start_view: Option<u8>,
    /// request OpenXR headset rendering for this run
    pub(crate) vr: bool,
    /// --mp server[,name]: multiplayer on, through this relay
    pub(crate) mp: Option<(String, Option<String>)>,
    /// --mp-list URL: read the server list from there (testing a relay)
    pub(crate) mp_list: Option<String>,
    /// --mp-mirror: a copy of our own aircraft flies 25 m off the left wing as
    /// another player would be drawn (to check the drawing, no network)
    pub(crate) mp_mirror: bool,
    /// cockpit vertical field of view (deg)
    pub(crate) fov: Option<f32>,
    pub(crate) mute: bool,
    /// interface language (else the saved one, else the system's)
    pub(crate) lang: Option<i18n::Lang>,
    /// start on the start menu (default unless a place or scripted run is given):
    /// the main menu, or the screen `menu_screen` names (--menu-view and
    /// --airport open the globe, --settings and --hangar their screens)
    pub(crate) menu: Option<bool>,
    pub(crate) menu_view: Option<(f64, f64, f64)>,
    pub(crate) menu_go: Option<f64>,
    /// start already damaged (see `Damage::apply_spec`), for trying the damage model out
    pub(crate) damage: Option<String>,
    /// open the in-flight menu on this page after this many seconds, for scripted screenshots
    /// (page, settings section when the page is Settings, seconds)
    pub(crate) pause_menu: Option<(menu::Page, Option<settings_ui::Section>, f64)>,
    /// open the flight menu after this many seconds, for scripted screenshots.
    pub(crate) flight_menu: Option<f64>,
    /// `--settings SECTION`: the start screen opens with the settings screen on that section (scripted screenshots)
    pub(crate) settings: Option<settings_ui::Section>,
    /// `--hangar mine|download[:FOLDER]`: the start screen opens with the hangar on that page (scripted screenshots)
    pub(crate) hangar: Option<(hangar_ui::Tab, Option<String>)>,
    /// the start menu's screen to open on (`--menu-screen`)
    pub(crate) menu_screen: Option<menu::Screen>,
    /// the tab of that screen (`--menu-screen career:jobs`), for screenshots.
    pub(crate) menu_tab: Option<String>,
    /// --accidents: open the accident globe with these filters (`cases::Cases::apply_spec`)
    pub(crate) accidents: Option<String>,
    /// --case: an NTSB case, its reconstruction flown straight away (with
    /// --menu, its card on the accident globe; with --briefing, its briefing)
    pub(crate) case: Option<String>,
    pub(crate) briefing: bool,
    /// --end-case-at: end the reconstruction after this many seconds, for the debrief (scripted runs)
    pub(crate) end_case_at: Option<f64>,
    /// a start position was given (--lat, --lon, --place): the globe opens on it
    pub(crate) pos_set: bool,
    /// start at an airport (ICAO or IATA code), on a runway or on approach
    pub(crate) airport: Option<String>,
    pub(crate) runway: Option<String>,
    pub(crate) approach: bool,
    /// --stand: with --airport, start parked at a stand
    pub(crate) stand: bool,
    /// which aircraft to fly (`aircraft::by_key`)
    pub(crate) aircraft: Option<String>,
    /// the flown type's paint scheme (an index of `aircraft::liveries`)
    pub(crate) livery: Option<usize>,
    /// start with the HUD hidden (H), for screenshots
    pub(crate) no_hud: bool,
    /// rain 0..1 (wets the windows), and how wet the glass starts (default: settled in that rain)
    pub(crate) rain: Option<f32>,
    pub(crate) wet: Option<f32>,
    /// airborne start speed (kt) instead of the aircraft's cruise
    pub(crate) speed: Option<f64>,
    /// a weather preset by name (`--weather storm`: thunderstorms all round)
    pub(crate) weather_preset: Option<String>,
    /// lightning strikes forced at given times, for screenshots
    pub(crate) strikes: Vec<storm::Forced>,
    /// fuel to start with (fraction of full tanks), and the engine off on the ground
    pub(crate) fuel: Option<f64>,
    pub(crate) cold: bool,
    /// --arcade: arcade mode for this run
    pub(crate) arcade: bool,
    /// the AI copilot's loopback control service (on unless --no-mcp)
    pub(crate) mcp: bool,
    pub(crate) mcp_port: u16,
    /// outside control over UDP: its port, and whether other computers may use it (remote.rs)
    pub(crate) udp: Option<u16>,
    pub(crate) udp_lan: bool,
    pub(crate) udp_key: Option<String>,
}

pub(crate) const CLI_USAGE: &str = "fablegame [--version] [--menu | --no-menu] [--menu-screen main|fly|aircraft|settings|accidents] [--accidents all|FILTERS] [--case NTSB_NO [--briefing] [--end-case-at SECONDS]] [--menu-view LAT,LON,ALT_M] [--hangar mine|download[:FOLDER]] [--place \"city or address\"] [--lat D --lon D] [--alt M | --agl M] [--heading DEG] [--speed KT] [--time HOURS] [--time-rate X] [--day 0..364] [--clouds 0..1] [--storms 0..1] [--alto 0..1] [--wind KT,FROM_DEG] [--haze 0.2..40] [--rain 0..1] [--rain-at KM,BEARING] [--wet 0..1] [--birds off|low|medium|high] [--balloons off|low|medium|high] [--balloons-at KM,BEARING[,N[,AGL_M]]] [--balloon-view YAW,PITCH,DIST,HEIGHT] [--turbines off|low|medium|high] [--boats off|low|medium|high] [--boat-view KIND,YAW,PITCH,DIST] [--trains off|low|medium|high] [--train-view KIND,YAW,PITCH,DIST] [--bird-view KIND,YAW,PITCH,DIST] [--airlife off|low|medium|high] [--airlife-view KIND,YAW,PITCH,DIST] [--ramp off|low|medium|high] [--ramp-view KIND,YAW,PITCH,DIST] [--heli-view KIND,YAW,PITCH,DIST] [--details off|low|medium|high] [--detail-view KIND,YAW,PITCH,DIST] [--power-lines off|low|medium|high] [--power-data DIR_OR_URL] [--flock gull|crow|starling|buzzard|goose,KM[,BEARING[,AGL_M]]] [--snow auto|off|always] [--weather [clear|fair|hazy|overcast|windy|storm]] [--storm-at KM,BEARING[,RADIUS_KM][,shower|thunder|severe|supercell]] [--squall-at KM,BEARING[,LENGTH_KM]] [--strike cg|ic,KM,BEARING@SECONDS] [--flight-menu SECONDS] [--pause-menu flight|places|radio|weather|game|settings[:SECTION]|controls|failures|logbook|briefing[:PAGE]|debrief[@SECONDS]] [--settings general|graphics|sound|camera|vr|controls|map|multiplayer|network] [--airport CODE [--runway 28L] [--approach | --stand]] [--route \"KSFO OAK 37.9,-122.1 KSMF\"] [--simbrief USER_OR_ID] [--challenge first|crosswind|night|mountain|rain|short|jumbo|paro] [--fly-approach AIRPORT,APPROACH[,TRANSITION] [--missed | --surprise SEED] [--hand] [--approach-student clean|low,drift,fast] [--minimums FT] [--approach-skip SECS|final]] [--pick-approach QUERY[,RUNWAY[,TRANSITION]]] [--trainer-overlays gates,profile,plate|all|none|bare] [--make-approach-video \"CITY, AIRPORT OR RUNWAY\" [--dry-run] [--out FOLDER_OR_FILE.mp4] (and the trainer and --video-* options below)] [--approach-video OUT.mp4 [--video-size WxH|720p|1080p|4k] [--video-fps N] [--video-overlays clean|default|coach,gates,profile,plate,notice] [--video-view cockpit|chase|cuts|360] [--video-quality best|high|compact] [--video-narration brief|full|off] [--video-max-seconds N] [--video-tile-timeout SECS] [--video-head-motion] [--ffmpeg PATH]] [--tag-360 FILE.mp4] [--aircraft KEY] [--max-zoom 8..19] [--cockpit | --chase | --tail-view | --vr] [--fov DEG] [--windowed | --fullscreen] [--width PX --height PX] [--no-vsync] [--no-taa] [--graphics very-low|low|medium|high|ultra] [--storm-quality low|medium|high|ultra] [--contrails | --no-contrails] [--gusts | --no-gusts] [--dynamic FPS] [--render-scale 0.35..2] [--upscaler bilinear|fsr1|fsr3|fsr4] [--fsr4-install] [--atc-install] [--framegen-install] [--full-map] [--no-scenery] [--fg-scenery online|DIR] [--headless] [--minimap plan|satellite] [--minimap-up north|heading] [--fps-log] [--bench SECONDS] [--mute] [--lang CODE] [--fuel 0..1] [--cold] [--arcade] [--mcp | --no-mcp] [--mcp-port PORT] [--udp [PORT]] [--udp-lan] [--udp-key KEY] [--offline] [--imagery URL_TEMPLATE] [--google | --no-google] [--photoreal | --no-photoreal] [--photo-detail low|medium|high|ultra] [--no-pave] [--google-key KEY] [--hold SECONDS] [--livery N] [--still] [--boost-at SECONDS] [--stage-at SECONDS] [--engines GROUP] [--ship] [--damage ...] [--heli-crash rotor-strike|hard-landing|collapse|skid-tear|tail-strike|rollover|overspeed]";

pub(crate) fn parse_args() -> Args {
    let v: Vec<String> = std::env::args().skip(1).collect();
    if v.iter().any(|s| s == "--help" || s == "-h") {
        println!("{CLI_USAGE}");
        std::process::exit(0);
    }
    match parse_args_from(&v) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}\nRun with --help for usage.");
            std::process::exit(2);
        }
    }
}

pub(crate) fn parse_args_from(v: &[String]) -> Result<Args, String> {
    let mut a = Args {
        lat: 37.8085,
        lon: -122.4650,
        alt: None,
        agl: None,
        heading: 95.0,
        place: None,
        route: None,
        planner: None,
        simbrief: None,
        max_zoom: 17,
        hour: 16.6,
        clouds: 0.5,
        storms: None,
        storm_at: Vec::new(),
        birds: None,
        flocks: Vec::new(),
        balloons: None,
        balloons_at: None,
        turbines: None,
        boats: None,
        boat_view: None,
        trains: None,
        train_view: None,
        bird_view: None,
        airlife: None,
        airlife_view: None,
        ramp: None,
        ramp_view: None,
        heli_view: None,
        details: None,
        detail_view: None,
        power_lines: None,
        power_data: None,
        balloon_view: None,
        squall_at: Vec::new(),
        rain_at: None,
        time_rate: None,
        alto: None,
        wind: None,
        haze: None,
        day: None,
        weather_panel: false,
        challenge: None,
        mission: None,
        fly_approach: None,
        trainer_missed: false,
        trainer_minimums: None,
        trainer_skip: 0.0,
        trainer_brief_page: 0,
        trainer_hand: false,
        trainer_surprise: None,
        trainer_student: None,
        trainer_bare: false,
        pick_approach: None,
        trainer_overlays: None,
        video: None,
        video_pick: false,
        video_opts: crate::approachvideo::Opts::new(PathBuf::new()),
        video_flags: false,
        video_size: false,
        live_weather: false,
        find_storms: false,
        vsync: true,
        taa: true,
        graphics: None,
        storm_quality: None,
        dynamic: None,
        contrails: None,
        gusts: None,
        render_scale: None,
        upscaler: None,
        fps_log: false,
        bench: None,
        headless: false,
        minimap_plan: None,
        minimap_heading_up: None,
        full_map: false,
        offline: false,
        snow: None,
        shots: Vec::new(),
        record: None,
        crash_at: None,
        mp: None,
        mp_mirror: false,
        mp_list: None,
        cursor: None,
        clicks: Vec::new(),
        boost_at: None,
        ap_script: Vec::new(),
        stage_at: None,
        drop_at: None,
        bomb_cam_at: None,
        nuke_at: Vec::new(),
        engines: None,
        ship: false,
        hold: 0.0,
        warp: None,
        size: (1600, 900),
        windowed: None,
        imagery: "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}".into(),
        google_key: std::env::var("GOOGLE_MAPS_API_KEY").ok(),
        google: None,
        photoreal: None,
        photo_detail: None,
        cam: None,
        cam_moves: Vec::new(),
        cam_fixed: Vec::new(),
        start_view: None,
        vr: false,
        fov: None,
        mute: false,
        lang: None,
        menu: None,
        menu_view: None,
        menu_go: None,
        damage: None,
        pause_menu: None,
        flight_menu: None,
        settings: None,
        hangar: None,
        menu_screen: None,
        menu_tab: None,
        accidents: None,
        case: None,
        briefing: false,
        end_case_at: None,
        pos_set: false,
        airport: None,
        runway: None,
        approach: false,
        stand: false,
        aircraft: None,
        livery: None,
        no_hud: false,
        rain: None,
        wet: None,
        speed: None,
        weather_preset: None,
        strikes: Vec::new(),
        fuel: None,
        cold: false,
        arcade: false,
        mcp: true,
        mcp_port: mcp::rpc::DEFAULT_PORT,
        udp: None,
        udp_lan: false,
        udp_key: None,
    };
    let mut i = 0;
    let req = |flag: &str, i: usize| -> Result<&str, String> {
        v.get(i + 1).map(|s| s.as_str()).ok_or_else(|| format!("{flag} requires a value"))
    };
    let req_num = |flag: &str, i: usize| -> Result<f64, String> {
        let s = req(flag, i)?;
        let x: f64 = s.parse().map_err(|_| format!("{flag}: invalid number '{s}'"))?;
        if !x.is_finite() {
            return Err(format!("{flag}: number must be finite ('{s}')"));
        }
        Ok(x)
    };
    let req_nums = |flag: &str, i: usize, min: usize, max: usize| -> Result<Vec<f64>, String> {
        let s = req(flag, i)?;
        let mut out = Vec::new();
        for part in s.split(',') {
            let x: f64 = part.parse().map_err(|_| format!("{flag}: invalid number '{part}' in '{s}'"))?;
            if !x.is_finite() {
                return Err(format!("{flag}: non-finite number '{part}' in '{s}'"));
            }
            out.push(x);
        }
        if out.len() < min || out.len() > max {
            return Err(format!("{flag}: expected {} value(s), got '{}'", if min == max { min.to_string() } else { format!("{min}..={max}") }, s));
        }
        Ok(out)
    };
    while i < v.len() {
        let mut used = 2;
        let flag = v[i].as_str();
        match flag {
            "--minimap" => {
                let s = req(flag, i)?;
                a.minimap_plan = Some(match s {
                    "plan" => true,
                    "satellite" => false,
                    _ => return Err(format!("{flag} takes plan or satellite, got '{s}'")),
                });
            }
            "--full-map" => {
                a.full_map = true;
                used = 1;
            }
            "--minimap-up" => {
                let s = req(flag, i)?;
                a.minimap_heading_up = Some(match s {
                    "north" => false,
                    "heading" => true,
                    _ => return Err(format!("{flag} takes north or heading, got '{s}'")),
                });
            }
            "--lat" => {
                a.lat = req_num(flag, i)?;
                if !(-90.0..=90.0).contains(&a.lat) {
                    return Err(format!("{flag}: latitude must be within -90..=90"));
                }
                a.pos_set = true;
                a.menu.get_or_insert(false);
            }
            "--lon" => {
                a.lon = req_num(flag, i)?;
                if !(-180.0..=180.0).contains(&a.lon) {
                    return Err(format!("{flag}: longitude must be within -180..=180"));
                }
                a.pos_set = true;
                a.menu.get_or_insert(false);
            }
            "--menu-go" => a.menu_go = Some(req_num(flag, i)?),
            "--menu-view" => {
                // lat,lon,altitude of the menu camera, for scripted screenshots
                let p = req_nums(flag, i, 3, 3)?;
                a.menu_view = Some((p[0], p[1], p[2]));
            }
            // the accident globe, with filters for scripted screenshots: all, or e.g. text=cessna 172,cause=fuel+loc,fatal,from=1990,more
            "--accidents" => {
                a.accidents = Some(req(flag, i)?.to_string());
                a.menu.get_or_insert(true);
            }
            // an NTSB case number: fly its reconstruction (with --menu, open its card; with --briefing, its briefing)
            "--case" => {
                a.case = Some(req(flag, i)?.to_string());
                a.menu.get_or_insert(false);
            }
            "--briefing" => {
                a.briefing = true;
                a.menu = Some(true);
                used = 1;
            }
            "--end-case-at" => a.end_case_at = Some(req_num(flag, i)?),
            "--menu" => {
                a.menu = Some(true);
                used = 1;
            }
            "--menu-screen" => {
                // the start menu's screen: main (the default), fly (the globe), aircraft, settings
                let s = req(flag, i)?;
                let (s, tab) = s.split_once(':').map_or((s, None), |(a, b)| (a, Some(b.to_string())));
                a.menu_screen = Some(menu::Screen::parse(s).ok_or_else(|| format!("{flag}: expected main, fly, aircraft, settings, logbook, career, activities or accidents, got '{s}'"))?);
                a.menu_tab = tab;
                a.menu.get_or_insert(true);
            }
            "--no-menu" => {
                a.menu = Some(false);
                used = 1;
            }
            "--cockpit" | "--chase" | "--tail-view" => {
                a.start_view = Some(match v[i].as_str() { "--cockpit" => 1, "--chase" => 0, _ => settings::TAIL_VIEW });
                used = 1;
            }
            "--vr" => {
                a.vr = true;
                used = 1;
            }
            "--fov" => {
                a.fov = Some(req_num(flag, i)? as f32);
                used = 2;
            }
            "--airport" => {
                a.airport = Some(req(flag, i)?.to_string());
                a.menu.get_or_insert(false);
            }
            "--runway" => a.runway = Some(req(flag, i)?.to_string()),
            "--livery" => a.livery = Some(req(flag, i)?.parse().map_err(|_| format!("bad --livery"))?),
            "--aircraft" => {
                let k = req(flag, i)?;
                if aircraft::by_key(k).is_none() {
                    return Err(format!("unknown aircraft '{k}' (try {})", aircraft::list().iter().map(|s| s.keys[0]).collect::<Vec<_>>().join(", ")));
                }
                a.aircraft = Some(k.to_string());
            }
            "--stand" => {
                a.stand = true;
                used = 1;
            }
            "--approach" => {
                a.approach = true;
                used = 1;
            }
            "--alt" => a.alt = Some(req_num(flag, i)?),
            "--agl" => a.agl = Some(req_num(flag, i)?),
            "--heading" => a.heading = req_num(flag, i)?,
            "--route" => a.route = Some(req(flag, i)?.to_string()),
            "--planner" => {
                a.planner = Some(req(flag, i)?.to_string());
                a.menu.get_or_insert(true);
            }
            "--simbrief" => {
                a.simbrief = Some(req(flag, i)?.to_string());
                a.menu.get_or_insert(true);
            }
            "--place" => {
                a.place = Some(req(flag, i)?.to_string());
                a.pos_set = true;
                a.menu.get_or_insert(false);
            }
            "--max-zoom" => a.max_zoom = req_num(flag, i)?.clamp(8.0, 19.0) as u8,
            "--time" => a.hour = req_num(flag, i)?,
            "--clouds" => a.clouds = req_num(flag, i)? as f32,
            "--storms" => a.storms = Some(req_num(flag, i)? as f32),
            "--birds" => {
                let s = req(flag, i)?;
                a.birds = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--balloons" => {
                let s = req(flag, i)?;
                a.balloons = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--power-lines" => {
                let s = req(flag, i)?;
                a.power_lines = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--power-data" => {
                let s = req(flag, i)?;
                // (A folder: as an absolute path, a URL: ending with a slash.)
                a.power_data = Some(if s.starts_with("http") { if s.ends_with('/') { s.to_string() } else { format!("{s}/") } } else { std::fs::canonicalize(s).map(|p| p.display().to_string()).unwrap_or_else(|_| s.to_string()) });
            }
            "--turbines" => {
                let s = req(flag, i)?;
                a.turbines = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--boat-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.boat_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--bird-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.bird_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--train-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.train_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--details" => {
                let s = req(flag, i)?;
                a.details = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--detail-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.detail_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--heli-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.heli_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--airlife-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.airlife_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--ramp-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.ramp_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--ramp" => {
                let s = req(flag, i)?;
                a.ramp = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--airlife" => {
                let s = req(flag, i)?;
                a.airlife = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--trains" => {
                let s = req(flag, i)?;
                a.trains = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--boats" => {
                let s = req(flag, i)?;
                a.boats = Some(graphics::Level::parse(s).ok_or_else(|| format!("{flag}: invalid level '{s}'"))?);
            }
            "--balloon-view" => {
                let v = req_nums(flag, i, 4, 4)?;
                a.balloon_view = Some([v[0], v[1], v[2], v[3]]);
            }
            "--balloons-at" => {
                let v = req_nums(flag, i, 2, 4)?;
                a.balloons_at = Some((v[0], v[1], v.get(2).map_or(12, |n| n.clamp(1.0, 200.0) as u32), v.get(3).copied()));
            }
            "--flock" => {
                let s = req(flag, i)?;
                let (kind, values) = s.split_once(',').ok_or_else(|| format!("{flag}: expected kind,km[,bearing[,agl]], got '{s}'"))?;
                let kind = birds::Kind::parse(kind).ok_or_else(|| format!("{flag}: unknown bird kind '{kind}'"))?;
                let values: Vec<f64> = values.split(',').map(|part| {
                    part.parse::<f64>().ok().filter(|n| n.is_finite())
                        .ok_or_else(|| format!("{flag}: invalid number '{part}' in '{s}'"))
                }).collect::<Result<_, _>>()?;
                if values.len() > 3 {
                    return Err(format!("{flag}: expected kind,km[,bearing[,agl]], got '{s}'"));
                }
                // Without a bearing, place the flock ahead on the aircraft's path.
                a.flocks.push((kind, values[0], values.get(1).copied().unwrap_or(f64::NAN), values.get(2).copied()));
            }
            "--storm-at" => {
                // km,bearing[,radius km[,shower|thunder|severe|supercell]]: a convective cell that far
                // from the spawn, a mature cumulonimbus unless a kind says otherwise (repeatable)
                let s = req(flag, i)?;
                let f: Vec<&str> = s.split(',').collect();
                let p: Vec<f64> = f.iter().take(3).map_while(|x| x.parse::<f64>().ok().filter(|n| n.is_finite())).collect();
                let rest = &f[p.len()..];
                let kind = match rest {
                    [] => None,
                    [k] => Some(weather::CellKind::parse(k).ok_or_else(|| format!("{flag}: unknown storm kind '{k}' in '{s}'"))?),
                    _ => return Err(format!("{flag}: expected km,bearing[,radius][,kind], got '{s}'")),
                };
                if p.len() < 2 {
                    return Err(format!("{flag}: expected km,bearing[,radius][,kind], got '{s}'"));
                }
                let r = p.get(2).copied().unwrap_or(match kind {
                    Some(weather::CellKind::Shower) => 3.2,
                    Some(weather::CellKind::Thunder) => 7.5,
                    Some(weather::CellKind::Supercell) => weather::SUPER_R,
                    _ => 10.0,
                });
                a.storm_at.push((p[0], p[1], r, kind));
            }
            "--squall-at" => {
                // km,bearing[,length km]: a squall line that far from the spawn, lying
                // across that bearing (the wind aloft blows from there unless --wind says)
                let p = req_nums(flag, i, 2, 3)?;
                a.squall_at.push((p[0], p[1], p.get(2).copied().unwrap_or(100.0)));
            }
            "--rain-at" => {
                // km,bearing: centre the rain deck's area (--rain) that far from the spawn
                let p = req_nums(flag, i, 2, 2)?;
                a.rain_at = Some((p[0], p[1]));
            }
            "--time-rate" => a.time_rate = Some(req_num(flag, i)?),
            "--alto" => a.alto = Some(req_num(flag, i)? as f32),
            "--wind" => {
                // knots,from-degrees
                let p = req_nums(flag, i, 2, 2)?;
                a.wind = Some((p[0], p[1]));
            }
            "--haze" => a.haze = Some(req_num(flag, i)? as f32),
            "--day" => a.day = Some(req_num(flag, i)?),
            "--challenge" => a.challenge = Some(req(flag, i)?.to_string()),
            "--mission" => a.mission = Some(req(flag, i)?.to_string()),
            "--fly-approach" => {
                a.fly_approach = Some(crate::approachfly::Setup::parse(req(flag, i)?)?);
                a.menu.get_or_insert(false);
            }
            "--missed" => {
                a.trainer_missed = true;
                used = 1;
            }
            "--minimums" => a.trainer_minimums = Some(req_num(flag, i)?),
            // `final`: up to the final approach fix
            "--approach-skip" if v.get(i + 1).is_some_and(|v| v.eq_ignore_ascii_case("final")) => a.trainer_skip = f64::INFINITY,
            "--approach-skip" => a.trainer_skip = req_num(flag, i)?.max(0.0),
            "--hand" => {
                a.trainer_hand = true;
                used = 1;
            }
            "--surprise" => {
                let v = req(flag, i)?;
                a.trainer_surprise = Some(v.parse::<u64>().map_err(|_| format!("{flag}: expected a whole number (the seed), got '{v}'"))?);
            }
            "--approach-student" => a.trainer_student = Some(crate::approachhand::Faults::parse(req(flag, i)?)?),
            "--pick-approach" => {
                let v = req(flag, i)?;
                let mut p = v.split(',').map(|x| x.trim().to_string());
                let q = p.next().filter(|q| !q.is_empty()).ok_or_else(|| format!("{flag}: expected QUERY[,RUNWAY[,TRANSITION]], got '{v}'"))?;
                a.pick_approach = Some((q, p.next().filter(|r| !r.is_empty()), p.next().filter(|t| !t.is_empty())));
            }
            "--approach-video" => {
                a.video_opts.out = PathBuf::from(req(flag, i)?);
                a.menu.get_or_insert(false);
            }
            "--video-size" => {
                (a.video_opts.width, a.video_opts.height) = crate::approachvideo::parse_size(req(flag, i)?)?;
                a.video_flags = true;
                a.video_size = true;
            }
            "--video-fps" => {
                let v = req_num(flag, i)?;
                if !(10.0..=120.0).contains(&v) || v.fract() != 0.0 {
                    return Err(format!("{flag}: expected a whole number of frames a second from 10 to 120, got '{v}'"));
                }
                a.video_opts.fps = v as u32;
                a.video_flags = true;
            }
            "--video-overlays" => {
                a.video_opts.overlays = crate::approachvideo::Overlays::parse(req(flag, i)?)?;
                a.video_flags = true;
            }
            "--video-quality" => {
                let v = req(flag, i)?;
                a.video_opts.picture = crate::approachvideo::Picture::parse(v).ok_or_else(|| format!("{flag}: expected best, high or compact, got '{v}'"))?;
                a.video_flags = true;
            }
            "--video-narration" => {
                let v = req(flag, i)?;
                a.video_opts.talk = crate::approachvideo::Talk::parse(v).ok_or_else(|| format!("{flag}: expected brief, full or off, got '{v}'"))?;
                a.video_flags = true;
            }
            "--video-view" => {
                let v = req(flag, i)?;
                a.video_opts.view = crate::approachvideo::View::parse(v).ok_or_else(|| format!("{flag}: expected cockpit, chase, cuts or 360, got '{v}'"))?;
                a.video_flags = true;
            }
            "--video-max-seconds" => {
                a.video_opts.max_seconds = Some(req_num(flag, i)?.max(0.1));
                a.video_flags = true;
            }
            "--video-tile-timeout" => {
                a.video_opts.tile_timeout_s = req_num(flag, i)?.clamp(0.0, 600.0);
                a.video_flags = true;
            }
            "--video-head-motion" => {
                a.video_opts.head_motion = true;
                a.video_flags = true;
                used = 1;
            }
            "--ffmpeg" => {
                a.video_opts.ffmpeg = Some(PathBuf::from(req(flag, i)?));
                a.video_flags = true;
            }
            "--trainer-overlays" => {
                let v = req(flag, i)?.to_lowercase();
                let mut o = (false, false, false);
                for w in v.split(',').map(str::trim) {
                    match w {
                        "gates" => o.0 = true,
                        "profile" => o.1 = true,
                        "plate" => o.2 = true,
                        "all" => o = (true, true, true),
                        "bare" => a.trainer_bare = true,
                        "none" | "" => {}
                        _ => return Err(format!("{flag}: expected gates, profile, plate, all, none or bare, got '{w}'")),
                    }
                }
                a.trainer_overlays = Some(o);
            }
            "--weather" => {
                // a preset name (clear, fair, hazy, overcast, windy, storm), or on its own: open the weather panel
                match v.get(i + 1).filter(|s| !s.starts_with("--")) {
                    Some(p) => a.weather_preset = Some(p.clone()),
                    None => {
                        a.weather_panel = true;
                        used = 1;
                    }
                }
            }
            "--strike" => {
                // cg|ic,km,bearing@seconds: a lightning strike that far from the aircraft at that game time
                let s = req(flag, i)?;
                let (head, at_s) = s.split_once('@').ok_or_else(|| format!("{flag}: expected cg|ic,km[,bearing]@seconds, got '{s}'"))?;
                let at: f64 = at_s.parse().map_err(|_| format!("{flag}: invalid time '{at_s}' in '{s}'"))?;
                let p: Vec<&str> = head.split(',').collect();
                let kind = match p.first().copied().unwrap_or("") {
                    k if k.eq_ignore_ascii_case("ic") => storm::Kind::Cloud,
                    k if k.eq_ignore_ascii_case("cg") => storm::Kind::Ground,
                    k => return Err(format!("{flag}: expected cg or ic, got '{k}' in '{s}'")),
                };
                let km: f64 = p.get(1).ok_or_else(|| format!("{flag}: missing distance in '{s}'"))?.parse().map_err(|_| format!("{flag}: invalid distance in '{s}'"))?;
                let bearing: f64 = match p.get(2) {
                    Some(b) => b.parse().map_err(|_| format!("{flag}: invalid bearing '{b}' in '{s}'"))?,
                    None => 0.0,
                };
                a.strikes.push(storm::Forced { at, kind, km, bearing });
            }
            "--imagery" => a.imagery = req(flag, i)?.to_string(),
            "--crash-at" => a.crash_at = Some(req_num(flag, i)?),
            "--boost-at" => a.boost_at = Some(req_num(flag, i)?),
            "--ap" => {
                let s = req(flag, i)?;
                let (m, t) = s.split_once('@').ok_or_else(|| format!("{flag}: expected mode@seconds, got '{s}'"))?;
                let t: f64 = t.parse().map_err(|_| format!("{flag}: invalid time '{t}' in '{s}'"))?;
                a.ap_script.push((t, m.to_ascii_lowercase()));
            }
            "--stage-at" => a.stage_at = Some(req_num(flag, i)?),
            "--drop-at" => a.drop_at = Some(req_num(flag, i)?),
            "--bomb-cam-at" => a.bomb_cam_at = Some(req_num(flag, i)?),
            "--nuke-at" => {
                let s = req(flag, i)?;
                let (where_s, at_s) = s.split_once('@').ok_or_else(|| format!("{flag}: expected km,bearing@seconds, got '{s}'"))?;
                let at: f64 = at_s.parse().map_err(|_| format!("{flag}: invalid time '{at_s}' in '{s}'"))?;
                let p: Vec<&str> = where_s.split(',').collect();
                let km: f64 = p.first().ok_or_else(|| format!("{flag}: missing distance in '{s}'"))?.parse().map_err(|_| format!("{flag}: invalid distance in '{s}'"))?;
                let bearing: f64 = match p.get(1) {
                    Some(b) => b.parse().map_err(|_| format!("{flag}: invalid bearing '{b}' in '{s}'"))?,
                    None => 0.0,
                };
                a.nuke_at.push((at, km, bearing));
            }
            "--engines" => {
                let k = req_num(flag, i)?;
                if k < 0.0 {
                    return Err(format!("{flag}: expected non-negative integer, got {k}"));
                }
                a.engines = Some(k as usize);
            }
            "--ship" => {
                a.ship = true;
                used = 1;
            }
            "--hold" => a.hold = req_num(flag, i)?,
            "--warp" => a.warp = Some(req_num(flag, i)?.clamp(1.0, 16.0) as u8),
            "--damage" => a.damage = Some(req(flag, i)?.to_string()),
            // a helicopter crash scenario (`Plane::apply_damage`'s `crash=`): rotor-strike,
            // hard-landing, collapse, skid-tear, tail-strike, rollover, overspeed
            "--heli-crash" => {
                let n = req(flag, i)?;
                if !["rotor-strike", "hard-landing", "collapse", "skid-tear", "tail-strike", "rollover", "overspeed"].contains(&n) {
                    return Err(format!("{flag}: expected rotor-strike|hard-landing|collapse|skid-tear|tail-strike|rollover|overspeed, got {n}"));
                }
                a.damage = Some(match a.damage.take() {
                    Some(d) => format!("{d},crash={n}"),
                    None => format!("crash={n}"),
                });
            }
            "--flight-menu" => a.flight_menu = Some(req_num(flag, i)?),
            "--pause-menu" => {
                // page[@seconds]: open the flight panel (Tab) or the pause menu (Esc) on that page, for scripted screenshots.
                // `settings:SECTION` (or a section's name alone, e.g. `graphics`) opens the settings screen there.
                let s = req(flag, i)?;
                let (spec, t) = match s.split_once('@') {
                    Some((sp, ts)) => (sp, ts.parse::<f64>().map_err(|_| format!("{flag}: invalid time '{ts}' in '{s}'"))?),
                    None => (s, 0.0),
                };
                let (pg, sec) = match spec.split_once(':') {
                    // the approach trainer's briefing, on its page N (from 1)
                    Some(("briefing", n)) if n.parse::<usize>().is_ok_and(|n| n >= 1) => {
                        a.trainer_brief_page = n.parse::<usize>().unwrap() - 1;
                        ("briefing", None)
                    }
                    Some((p, sec_s)) => (p, Some(settings_ui::Section::parse(sec_s).ok_or_else(|| format!("{flag}: unknown settings section '{sec_s}'"))?)),
                    None => (spec, None),
                };
                let page = match (menu::Page::parse(pg), settings_ui::Section::parse(pg)) {
                    (Some(p), _) => (p, sec),
                    (None, Some(s)) => (menu::Page::Settings, Some(s)),
                    _ => return Err(format!("{flag}: unknown page '{pg}' in '{s}'")),
                };
                a.pause_menu = Some((page.0, page.1, t));
            }
            "--settings" => {
                // the start menu's settings screen, open on this section
                let s = req(flag, i)?;
                let sec = settings_ui::Section::parse(s).ok_or_else(|| format!("{flag}: unknown section '{s}'"))?;
                a.settings = Some(sec);
                a.menu.get_or_insert(true);
            }
            "--hangar" => {
                let f = req(flag, i)?;
                let (page, sel) = f.split_once(':').map(|(p, s)| (p, Some(s.to_string()))).unwrap_or((f, None));
                let tab = if page.starts_with('d') {
                    hangar_ui::Tab::Download
                } else if page.starts_with('m') {
                    hangar_ui::Tab::Mine
                } else {
                    return Err(format!("{flag}: expected mine or download[:FOLDER], got '{f}'"));
                };
                a.hangar = Some((tab, sel));
                a.menu.get_or_insert(true);
            }
            "--width" => {
                let w = req_num(flag, i)?;
                if w < 1.0 {
                    return Err(format!("{flag}: width must be positive"));
                }
                a.size.0 = w as u32;
                a.windowed.get_or_insert(true);
            }
            "--height" => {
                let h = req_num(flag, i)?;
                if h < 1.0 {
                    return Err(format!("{flag}: height must be positive"));
                }
                a.size.1 = h as u32;
                a.windowed.get_or_insert(true);
            }
            "--windowed" => {
                a.windowed = Some(true);
                used = 1;
            }
            "--fullscreen" => {
                a.windowed = Some(false);
                used = 1;
            }
            "--cam" => {
                // yaw,pitch,distance of the chase camera, for scripted screenshots
                let p = req_nums(flag, i, 3, 3)?;
                a.cam = Some((p[0], p[1], p[2]));
            }
            "--cam-move" => {
                // t0,t1,yaw0,pitch0,dist0,yaw1,pitch1,dist1: the chase camera
                // eases from one place to the other (as --cam) between t0 and t1 s
                let p = req_nums(flag, i, 8, 8)?;
                if p[1] <= p[0] {
                    return Err(format!("{flag}: the move must end after it starts"));
                }
                a.cam_moves.push(CamMove { t0: p[0], t1: p[1], from: (p[2], p[3], p[4]), to: (p[5], p[6], p[7]) });
                a.cam_moves.sort_by(|x, y| x.t0.total_cmp(&y.t0));
            }
            "--cam-fixed" => {
                // t0,t1,ahead,right,up: from t0 to t1 s the camera stands still
                // where the aircraft was at t0 plus these metres (along its
                // heading, to its right, up) and follows it with its eyes
                let p = req_nums(flag, i, 5, 5)?;
                if p[1] <= p[0] {
                    return Err(format!("{flag}: the shot must end after it starts"));
                }
                a.cam_fixed.push(CamFixed { t0: p[0], t1: p[1], at: [p[2], p[3], p[4]] });
            }
            "--cursor" => {
                // x,y window pixels: the mouse, for scripted screenshots
                let p = req_nums(flag, i, 2, 2)?;
                a.cursor = Some((p[0], p[1]));
            }
            "--click" | "--wheel" => {
                // --click seconds[,held seconds[,x,y]]: a left click (at --cursor, or x,y)
                // --wheel seconds,notches[,x,y]: the mouse wheel turned
                let p = req_nums(flag, i, 1, 4)?;
                let at = (p.len() >= 4).then(|| (p[2], p[3]));
                let t = p[0];
                if flag == "--click" {
                    a.clicks.push(MouseScript { t, at, ev: 1.0 });
                    a.clicks.push(MouseScript { t: t + p.get(1).copied().unwrap_or(0.1), at: None, ev: 0.0 });
                } else {
                    a.clicks.push(MouseScript { t, at, ev: 100.0 + p.get(1).copied().unwrap_or(1.0) });
                }
                a.clicks.sort_by(|x, y| x.t.total_cmp(&y.t));
            }
            "--shot" => {
                // path@seconds[@yaw,pitch,distance]
                let s = req(flag, i)?;
                let f: Vec<&str> = s.split('@').collect();
                if f.len() < 2 || f.len() > 3 {
                    return Err(format!("{flag}: expected path@seconds[@yaw,pitch,distance], got '{s}'"));
                }
                let t: f64 = f[1].parse().map_err(|_| format!("{flag}: invalid time '{}' in '{s}'", f[1]))?;
                let cam = if let Some(cs) = f.get(2) {
                    let c: Vec<f64> = cs.split(',').map(|x| x.parse::<f64>()).collect::<Result<_, _>>().map_err(|_| format!("{flag}: invalid camera '{cs}' in '{s}'"))?;
                    if c.len() != 3 {
                        return Err(format!("{flag}: camera needs yaw,pitch,distance, got '{cs}'"));
                    }
                    Some((c[0], c[1], c[2]))
                } else {
                    None
                };
                a.shots.push((t, PathBuf::from(f[0]), cam));
                a.menu.get_or_insert(false);
            }
            "--record" => {
                // dir@start@seconds: every frame steps 1/30 s; PNG frames + audio.wav
                let s = req(flag, i)?;
                let f: Vec<&str> = s.split('@').collect();
                if f.len() != 3 {
                    return Err(format!("{flag}: expected dir@start@seconds, got '{s}'"));
                }
                let start: f64 = f[1].parse().map_err(|_| format!("{flag}: invalid start '{}' in '{s}'", f[1]))?;
                let secs: f64 = f[2].parse().map_err(|_| format!("{flag}: invalid duration '{}' in '{s}'", f[2]))?;
                a.record = Some((PathBuf::from(f[0]), start, secs));
                a.menu.get_or_insert(false);
            }
            "--no-vsync" => {
                a.vsync = false;
                used = 1;
            }
            "--no-taa" => {
                a.taa = false;
                used = 1;
            }
            "--rain" => a.rain = Some(req_num(flag, i)? as f32),
            "--wet" => a.wet = Some(req_num(flag, i)? as f32),
            "--speed" => a.speed = Some(req_num(flag, i)?),
            "--graphics" => {
                let s = req(flag, i)?;
                a.graphics = Some(graphics::Preset::parse(s).ok_or_else(|| format!("{flag}: expected very-low, low, medium, high or ultra, got '{s}'"))?);
            }
            "--dynamic" => a.dynamic = Some(req_num(flag, i)?.clamp(0.0, 240.0) as u16),
            "--storm-quality" => {
                let s = req(flag, i)?;
                a.storm_quality = Some(graphics::Level::parse(s).filter(|l| *l != graphics::Level::Off).ok_or_else(|| format!("{flag}: expected low, medium, high or ultra, got '{s}'"))?);
            }
            "--contrails" => {
                a.contrails = Some(true);
                used = 1;
            }
            "--no-contrails" => {
                a.contrails = Some(false);
                used = 1;
            }
            "--gusts" | "--no-gusts" => {
                a.gusts = Some(flag == "--gusts");
                used = 1;
            }
            "--render-scale" => a.render_scale = Some((req_num(flag, i)? as f32).clamp(graphics::SCALE_MIN, graphics::SCALE_MAX)),
            "--upscaler" => {
                let s = req(flag, i)?;
                a.upscaler = Some(graphics::Upscaler::parse(s).ok_or_else(|| format!("{flag}: expected bilinear, fsr1, fsr3 or fsr4, got '{s}'"))?);
            }
            "--headless" => {
                a.headless = true;
                used = 1;
            }
            "--live-weather" => {
                a.live_weather = true;
                used = 1;
            }
            "--find-storms" => {
                a.find_storms = true;
                used = 1;
            }
            "--bench" => a.bench = Some(req_num(flag, i)?.clamp(3.0, 120.0)),
            "--fps-log" => {
                a.fps_log = true;
                used = 1;
            }
            "--no-hud" => {
                a.no_hud = true;
                used = 1;
            }
            // Without the hand-made airport scenery: the airfields as the game builds them.
            "--no-scenery" => {
                scenery::DISABLED.store(true, std::sync::atomic::Ordering::Relaxed);
                used = 1;
            }
            // FlightGear's landmarks (fgscenery.rs) whatever the settings say:
            // downloaded, or read from a TerraSync tile's folder.
            "--fg-scenery" => {
                let s = req(flag, i)?;
                if s != "online" {
                    let _ = fgscenery::DIR.set(PathBuf::from(s));
                }
                fgscenery::ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            "--still" => {
                // (read by `still_mode`): --shot pictures cut the aircraft out
                // on a transparent background, for the aircraft picker
                a.no_hud = true;
                used = 1;
            }
            "--no-aircraft" => {
                // (read by `no_aircraft`): the scenery alone in --shot pictures
                a.no_hud = true;
                used = 1;
            }
            "--fuel" => a.fuel = Some(req_num(flag, i)?.clamp(0.0, 1.0)),
            "--arcade" => {
                a.arcade = true;
                used = 1;
            }
            "--cold" => {
                a.cold = true;
                used = 1;
            }
            "--mcp" => {
                a.mcp = true;
                used = 1;
            }
            "--no-mcp" => {
                a.mcp = false;
                used = 1;
            }
            "--mcp-port" => {
                let s = req(flag, i)?;
                let p: u16 = s.parse().map_err(|_| format!("{flag}: invalid port '{s}'"))?;
                if p == 0 {
                    return Err(format!("{flag}: port must be 1..=65535"));
                }
                a.mcp_port = p;
            }
            "--udp" => {
                match v.get(i + 1).filter(|s| !s.starts_with("--")) {
                    Some(s) => a.udp = Some(s.parse().ok().filter(|p| *p != 0).ok_or_else(|| format!("{flag}: invalid port '{s}'"))?),
                    None => {
                        a.udp.get_or_insert(remote::DEFAULT_PORT);
                        used = 1;
                    }
                }
            }
            "--udp-key" => {
                a.udp_key = Some(req(flag, i)?.trim().to_string());
                a.udp.get_or_insert(remote::DEFAULT_PORT);
            }
            "--udp-lan" => {
                a.udp_lan = true;
                a.udp.get_or_insert(remote::DEFAULT_PORT);
                used = 1;
            }
            "--photo-detail" => {
                let s = req(flag, i)?;
                a.photo_detail = Some(gmaps::Detail::parse(s).ok_or_else(|| format!("{flag} takes low, medium, high or ultra, got '{s}'"))?);
            }
            "--no-pave" => {
                pave::ON.store(false, std::sync::atomic::Ordering::Relaxed);
                used = 1;
            }
            "--mute" => {
                a.mute = true;
                used = 1;
            }
            "--lang" => {
                let s = req(flag, i)?;
                a.lang = Some(i18n::Lang::parse(s).ok_or_else(|| {
                    let codes = i18n::Lang::all().iter().map(|l| l.code()).collect::<Vec<_>>().join(", ");
                    format!("{flag} takes one of: {codes}, got '{s}'")
                })?);
            }
            "--mp" => {
                let s = req(flag, i)?;
                let (server, name) = match s.split_once(',') {
                    Some((a, b)) => (a.to_string(), Some(b.to_string())),
                    None => (s.to_string(), None),
                };
                a.mp = Some((server, name));
            }
            "--mp-list" => a.mp_list = Some(req(flag, i)?.to_string()),
            "--mp-mirror" => {
                a.mp_mirror = true;
                used = 1;
            }
            "--snow" => {
                let s = req(flag, i)?;
                a.snow = Some(snow::Mode::parse(s).ok_or_else(|| format!("{flag} takes auto, off or always, got '{s}'"))?);
            }
            "--offline" => {
                a.offline = true;
                used = 1;
            }
            "--google-key" => a.google_key = Some(req(flag, i)?.to_string()),
            "--google" => {
                a.google = Some(true);
                used = 1;
            }
            "--no-google" => {
                a.google = Some(false);
                used = 1;
            }
            "--photoreal" => {
                a.photoreal = Some(true);
                used = 1;
            }
            "--no-photoreal" => {
                a.photoreal = Some(false);
                used = 1;
            }
            other => {
                return Err(format!("unknown argument '{other}'"));
            }
        }
        i += used;
    }
    a.shots.sort_by(|x, y| x.0.total_cmp(&y.0));
    if !a.video_opts.out.as_os_str().is_empty() {
        // a video of a trainer flight: shown nowhere, at the size asked, from the seat, the best quality.
        if a.fly_approach.is_none() {
            if a.pick_approach.is_none() {
                return Err("--approach-video goes with --fly-approach or --pick-approach".into());
            }
            // (its airport and approach are found from the words in `main`)
            a.fly_approach = Some(crate::approachfly::Setup::parse("PICK,PICK")?);
            a.video_pick = true;
        }
        let mut o = a.video_opts.clone();
        if let Some(g) = &a.graphics {
            o.quality = g.name().to_ascii_lowercase().replace(' ', "-");
        }
        // (a 360 video: 2:1, its head still, only the overlays that sit in the scene)
        o.settle(a.video_size)?;
        a.graphics.get_or_insert(graphics::Preset::Ultra);
        // (drawn at its size; a 360 video's views square, one after another)
        a.size = o.window();
        a.windowed = Some(true);
        a.headless = true;
        a.no_hud = true;
        // (a render run serves nobody: no MCP port)
        (a.mcp, a.udp) = (false, None);
        a.start_view = Some(if o.view == crate::approachvideo::View::Chase { 0 } else { 1 });
        a.video = Some(o);
    } else if a.video_flags {
        return Err("the --video-* options and --ffmpeg go with --approach-video".into());
    }
    if let Some(s) = a.fly_approach.as_mut() {
        s.ending = if a.trainer_missed { crate::approachfly::Ending::Missed } else { crate::approachfly::Ending::Land };
        s.minimums_ft = a.trainer_minimums;
        s.skip_secs = a.trainer_skip;
        s.brief_page = a.trainer_brief_page;
        if a.trainer_surprise.is_some() && a.trainer_missed {
            return Err("--surprise and --missed: one or the other (--surprise lets the trainer decide)".into());
        }
        s.surprise = a.trainer_surprise;
        s.mode = if a.trainer_hand || a.trainer_student.is_some() { crate::approachfly::Mode::Hand } else { crate::approachfly::Mode::Watch };
        s.student = a.trainer_student;
    } else if a.trainer_missed || a.trainer_minimums.is_some() || a.trainer_skip > 0.0 || a.trainer_hand || a.trainer_surprise.is_some() || a.trainer_student.is_some() {
        return Err("--missed, --minimums, --approach-skip, --hand, --surprise and --approach-student go with --fly-approach".into());
    }
    Ok(a)
}

/// Runs that stay off the network unless `--mp` asks: offline, and the
/// scripted ones (screenshots, recordings, benchmarks, headless checks),
/// so they neither show up to the other pilots nor depend on the relays.
pub(crate) fn mp_kept_off(a: &Args) -> bool {
    a.offline || a.bench.is_some() || !a.shots.is_empty() || a.video.is_some() || std::env::args().any(|x| matches!(x.as_str(), "--headless" | "--record" | "--still"))
}

/// `--still`: screenshots for the aircraft picker, the aircraft alone on a
/// transparent background (post.wgsl `finish` keys it out by depth, so fly it
/// clear of the ground and anything else within 150 m), saved with alpha.
pub(crate) fn still_mode() -> bool {
    static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::env::args().any(|a| a == "--still"))
}

/// `--no-aircraft`: frames of the scenery alone (the menu's pictures), the aircraft not drawn.
pub(crate) fn no_aircraft() -> bool {
    static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::env::args().any(|a| a == "--no-aircraft"))
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    fn s(args: &[&str]) -> Vec<String> {
        args.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn cli_rejects_bad_values_and_unknown_flags() {
        assert!(parse_args_from(&s(&["--lat", "abc"])).is_err());
        assert!(parse_args_from(&s(&["--lat"])).is_err());
        assert!(parse_args_from(&s(&["--lat", "95"])).is_err());
        assert!(parse_args_from(&s(&["--unknown-flag"])).is_err());
        assert!(parse_args_from(&s(&["--lang", "zz"])).is_err());
        assert!(parse_args_from(&s(&["--cam", "1,2"])).is_err());
        let a = parse_args_from(&s(&["--cam-move", "10,20,0,0.2,30,180,0.5,60", "--cam-fixed", "5,9,200,-30,10"])).unwrap();
        let m = a.cam_moves[0];
        assert_eq!(m.at(5.0), (0.0, 0.2, 30.0));
        assert_eq!(m.at(25.0), (180.0, 0.5, 60.0));
        let mid = m.at(15.0);
        assert!((mid.0 - 90.0).abs() < 1e-9 && (mid.2 - 45.0).abs() < 1e-9);
        assert_eq!(a.cam_fixed[0], CamFixed { t0: 5.0, t1: 9.0, at: [200.0, -30.0, 10.0] });
        assert!(parse_args_from(&s(&["--cam-move", "20,10,0,0,30,0,0,30"])).is_err());
        assert!(parse_args_from(&s(&["--cam-fixed", "1,2,3"])).is_err());
        assert!(parse_args_from(&s(&["--mcp-port", "0"])).is_err());
        assert_eq!(parse_args_from(&s(&["--udp", "--mute"])).unwrap().udp, Some(42762));
        let a = parse_args_from(&s(&["--udp", "49010", "--udp-lan"])).unwrap();
        assert_eq!((a.udp, a.udp_lan), (Some(49010), true));
        assert!(parse_args_from(&s(&["--udp", "0"])).is_err());
        let a = parse_args_from(&s(&["--udp-key", "abc"])).unwrap();
        assert_eq!((a.udp, a.udp_key.as_deref()), (Some(42762), Some("abc")));
    }

    #[test]
    fn cli_fly_approach() {
        use crate::approachfly::Ending;
        let a = parse_args_from(&s(&["--minimums", "213", "--fly-approach", "ksfo,i28r,archi", "--missed", "--approach-skip", "120"])).unwrap();
        let f = a.fly_approach.unwrap();
        assert_eq!((f.airport.as_str(), f.approach.as_str(), f.transition.as_deref()), ("KSFO", "I28R", Some("ARCHI")));
        assert_eq!((f.ending, f.minimums_ft, f.skip_secs), (Ending::Missed, Some(213.0), 120.0));
        assert_eq!(a.menu, Some(false));
        let f = parse_args_from(&s(&["--fly-approach", "KMRY,R28LY"])).unwrap().fly_approach.unwrap();
        assert_eq!((f.transition, f.ending, f.minimums_ft), (None, Ending::Land, None));
        assert!(parse_args_from(&s(&["--fly-approach", "KMRY"])).is_err());
        assert!(parse_args_from(&s(&["--fly-approach", "KMRY,,X"])).is_err());
        assert!(parse_args_from(&s(&["--missed"])).is_err());
        let b = parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--pause-menu", "briefing:3@2"])).unwrap();
        assert_eq!((b.pause_menu.map(|p| (p.0, p.2)), b.fly_approach.unwrap().brief_page), (Some((menu::Page::Briefing, 2.0)), 2));
        assert!(parse_args_from(&s(&["--fly-approach", "KMRY,R28LY", "--minimums", "low"])).is_err());
        // the start screen on words, and the overlays for a run.
        let a = parse_args_from(&s(&["--pick-approach", "San Francisco, 28R", "--trainer-overlays", "gates,plate"])).unwrap();
        assert_eq!(a.pick_approach, Some(("San Francisco".to_string(), Some("28R".to_string()), None)));
        assert_eq!(a.trainer_overlays, Some((true, false, true)));
        assert_eq!(parse_args_from(&s(&["--trainer-overlays", "none"])).unwrap().trainer_overlays, Some((false, false, false)));
        assert_eq!(parse_args_from(&s(&["--pick-approach", "KMRY,R28LY,SNS"])).unwrap().pick_approach.unwrap().2.as_deref(), Some("SNS"));
        assert!(parse_args_from(&s(&["--trainer-overlays", "hud"])).is_err());
        assert!(parse_args_from(&s(&["--trainer-overlays", "bare"])).unwrap().trainer_bare);
        // flown by hand, "maybe" from a seed, a scripted student; the debrief page.
        use crate::approachfly::Mode;
        let f = parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--hand", "--surprise", "42"])).unwrap().fly_approach.unwrap();
        assert_eq!((f.mode, f.surprise, f.ending, f.student), (Mode::Hand, Some(42), Ending::Land, None));
        assert_eq!(parse_args_from(&s(&["--fly-approach", "KSFO,I28R"])).unwrap().fly_approach.unwrap().mode, Mode::Watch);
        let f = parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--missed", "--approach-student", "low,fast"])).unwrap().fly_approach.unwrap();
        assert!(f.mode == Mode::Hand && f.student.is_some_and(|x| x.low.is_some() && x.fast_final_kt > 0.0));
        assert!(parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--missed", "--surprise", "1"])).is_err());
        assert!(parse_args_from(&s(&["--surprise", "1"])).is_err());
        assert!(parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--surprise", "x"])).is_err());
        assert!(parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--approach-student", "sleepy"])).is_err());
        assert_eq!(parse_args_from(&s(&["--fly-approach", "KSFO,I28R", "--pause-menu", "debrief@40"])).unwrap().pause_menu.map(|p| (p.0, p.2)), Some((menu::Page::Debrief, 40.0)));
        assert!(parse_args_from(&s(&["--pick-approach", ",28R"])).is_err());
    }

    #[test]
    fn cli_accepts_valid_flags() {
        let a = parse_args_from(&s(&["--lat", "37.6", "--lon", "-122.37", "--lang", "ko", "--weather", "--no-mcp", "--vr"])).unwrap();
        assert!((a.lat - 37.6).abs() < 1e-9);
        assert!((a.lon + 122.37).abs() < 1e-9);
        assert_eq!(a.lang.map(|lang| lang.code()), Some("ko"));
        assert!(a.weather_panel);
        assert!(!a.mcp);
        assert!(a.vr);
    }
}
