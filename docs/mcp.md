# AI copilot over MCP

FableFlight can expose the running aircraft and its world to an AI assistant
through the [Model Context Protocol](https://modelcontextprotocol.io).  The
assistant works as a copilot: it reads the instruments and the environment,
tunes radios, handles the throttle, flaps, gear and engine state, changes weather
or time, repositions the aircraft when asked, and captures screenshots of the
view.  It does not move the stick.

The setup has two processes:

```
AI client (OpenCode, Claude Code, Claude Desktop, ...)
        │ MCP over stdio
        ▼
fableflight-mcp                    the stdio bridge
        │ JSON-RPC on 127.0.0.1:42761
        ▼
fablegame (the running simulator)
```

The bridge can be started before the game: `tools/list` works, and tool calls
answer with a clear "start the simulator" error until the game is up.  The
game's control service binds only to localhost.

## Build and run

```sh
cargo build --release
./target/release/fablegame
```

The game listens on `127.0.0.1:42761` by default and writes a per-session secret token to `<config dir>/fablegame/mcp-<port>.token` (mode `0600` on Unix).  `--mcp-port PORT` changes the port; `--no-mcp` disables the service for one run.  The bridge uses the same default port, reads the token automatically (or from `FABLEFLIGHT_MCP_TOKEN`), and reads `FABLEFLIGHT_MCP_PORT` if the port was changed, or accepts `--port PORT`.

## Client configuration

### OpenCode

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "fableflight": {
        "type": "local",
        "command": ["/absolute/path/to/fableflight-mcp"]
      }
    }
  }
}
```

or:

```sh
opencode mcp add fableflight -- /absolute/path/to/fableflight-mcp
```

### Claude Code

```sh
claude mcp add fableflight /absolute/path/to/fableflight-mcp
```

### Claude Desktop

```json
{
  "mcpServers": {
    "fableflight": {
      "command": "/absolute/path/to/fableflight-mcp",
      "args": []
    }
  }
}
```

Put `FABLEFLIGHT_MCP_PORT` in the server's environment if you changed the
game's port.

## A copilot prompt

The bridge's `initialize` instructions already tell the assistant what it can
do.  A useful first request is:

> You are my copilot. Call `get_aircraft_state`, then tell me what phase of
> flight we are in and what needs attention. Use `get_airport_info` and
> `get_navigation` for the approach; do not change weather, time or position
> unless I ask.

## Tools

Units are feet, knots, ft/min, degrees true, hPa and kg.

### Read-only

| Tool | What it returns |
|---|---|
| `get_aircraft_state` | Position, altitude and AGL, heading/pitch/roll, IAS/TAS/GS, vertical speed, Mach, angle of attack, load factor, stall/overspeed, throttle, flaps, gear, speedbrake, trim, mixture, engine, fuel and endurance, electrics, failures, damage, warnings, radios and time. |
| `get_navigation` | NAV1 and ADF stations and readings, CDI, TO/FROM, glide slope, DME, OBS, altimeter setting, nearest airports, VORs, NDBs and ILS. Optional `radius_nm` and `limit`. |
| `get_environment` | Cloud cover/base/depth/ceiling, storms, haze, visibility, wind and gusts, QNH, turbulence and updraughts, the live METAR source, UTC/local time, day and time rate. |
| `get_traffic` | Live ADS-B contacts around the aircraft: callsign, type, altitude, speed, vertical speed, distance and bearing. Optional `radius_nm` and `limit`. |
| `get_airport_info` | The loaded airport or one named by ICAO/IATA code: runways, active runway, ILS, wind, and structured approach guidance (distance, centreline offset, height above threshold, glide-path deviation, on centreline/glide path). |

### Changing the aircraft

| Tool | What it changes |
|---|---|
| `set_aircraft_config` | Throttle/power lever, flap notch or one-notch move, gear, speedbrake/braking parachute, parking brake, mixture (pistons) and pitch trim. |
| `set_engine` | Normal start/stop, ignition or fuel control, and the jet starters. |
| `set_radios` | NAV1 by ident or VOR frequency, ADF by ident or kHz, OBS, and the altimeter setting (a value, or `"qnh"`). |
| `set_autopilot` | Engage or disconnect the autopilot; lateral mode (`hdg`, `nav`, `gps` to follow the flight plan, `apr`, `roll`), vertical mode (`alt`, `vs`, `pitch`), heading bug, preselected altitude, vertical speed, autothrottle and its speed. `get_aircraft_state` reports it under `autopilot`. |
| `set_environment` | Clouds, cloud base/depth, storms, mid-level cloud, visibility, wind and gusts, time of day, day of year, clock rate, live weather and real time. Setting weather turns live weather off; setting the clock turns real time off unless asked otherwise. |
| `place_aircraft` | An airport code with an optional runway or final approach, or an airborne latitude/longitude/altitude/heading/speed. Airport placement loads the layout in the background. |

### Seeing the aircraft

`take_screenshot` captures the next rendered frame.  Optional `view` is
`current` (default), `cockpit` or `chase`; optional `hud` defaults to `true`.
The camera and HUD are restored afterwards.  The result is an MCP image (JPEG,
downscaled to at most 1600 px) plus the path of the saved PNG under the
FableFlight config folder's `screenshots` directory.

## Approach training videos

Four tools make approach training videos.  The bridge answers them itself, by
running the game's one-shot command (`fablegame --make-approach-video`) as a
process of its own: the simulator need not be running, and no window opens.
The bridge finds `fablegame` beside itself, or at `FABLEFLIGHT_GAME`.

| Tool | What it does |
|---|---|
| `resolve_approach` | Turns words into the approach and says what the video would be, without making it (a second or two). |
| `make_approach_video` | The same, then starts the video as a background job and answers at once with `status: "started"` and a `job_id`. |
| `video_status` | A job's state (`running`, `ok`, `failed`, `cancelled`), its last progress (frame, frames, seconds a frame), an estimate of the time left, and at the end the command's result. Without `job_id`, every job of the session. |
| `video_cancel` | Stops a job; what it had made is deleted. |

`resolve_approach` and `make_approach_video` take `query` (required: a city, an
airport's code or name, and optionally the runway or approach: `"Monterey"`,
`"KSFO 28R"`, `"San Francisco, runway 28R"`, `"KMRY RNAV 28L"`, `"ILS 28R at
SFO"`, `"KSFO I28R"`), and optionally `aircraft`, `transition` (or `"none"`),
`ending` (`land`; `missed`: the published missed approach flown to its end,
once round its hold where it has one; `surprise`, or `maybe`, the start screen's
name for it) and `surprise_seed`, `minimums_ft`,
`start` (`faf`, `start` or seconds), `hour`, `weather`, `size` (`720p`,
`1080p`, `4k`, `WxH`), `fps`, `overlays` (`default`, `clean` or a list of
`coach`, `gates`, `profile`, `plate`, `notice`), `view` (`cockpit`, `chase`,
`cuts`), `max_seconds`, `out` (a folder or an `.mp4` file), `offline` and
`lang`.  A render takes minutes with a GPU and hours without one (about 2.2 to
3.5 s a frame in software), so poll `video_status` about once a minute.  A job
goes on if the bridge stops; its file lands where the plan said.

Asking an assistant is enough: *"Make an approach training video for
Monterey."*  If the words fit several airports, the answer is
`status: "ambiguous"` with the choices, and the assistant asks which one and
calls again with that choice's `query`.

### The command

```sh
fablegame --make-approach-video "Monterey"
fablegame --make-approach-video "KSFO 28R" --dry-run
fablegame --make-approach-video "KMRY RNAV 28L" --missed --minimums 457 --video-size 720p --out ~/Desktop/
```

Options: `--dry-run`, `--aircraft KEY`, `--transition NAME|none`, `--missed`,
`--surprise [SEED]`, `--ending land|missed|surprise|maybe`, `--minimums FT`,
`--from faf|start|SECS`, `--time HOUR`, `--weather
clear|fair|hazy|overcast|windy|storm`, `--video-size`, `--video-fps`,
`--video-overlays`, `--video-view`, `--video-max-seconds`,
`--video-tile-timeout`, `--video-head-motion`, `--graphics`, `--ffmpeg PATH`,
`--out FOLDER_OR_FILE.mp4`, `--offline`, `--lang CODE`.

Defaults, for a training video: the airport's runway with the best guided
approach unless a runway is named; on that runway the best guided approach
(glide slope, then LPV, then baro-VNAV, then none); its first transition; the
Cessna 172RG; from the final approach fix (the whole approach is hours of
rendering); landing; noon, clear; 1920x1080 at 30 frames a second; the coach's
captions, the fix gates and the profile strip; the pilot's view, held still
(`--video-head-motion` adds a little natural head movement); the best
graphics, each frame waiting at most 30 s for the scenery
(`--video-tile-timeout SECS`, 0 to 600).  The file goes to the Videos folder under `Fable Flight`, named
`AIRPORT-APPROACH-DATE.mp4`; a name in use gets ` (2)`, ` (3)` ..., and a run
takes its name as it starts, so two runs never share one.

Prerequisites: `ffmpeg` on the PATH (or `--ffmpeg`); a GPU, strongly
recommended; the voice pack for the narration (`fablegame --atc-install`),
without which the video has captions and subtitles but no voice.

It prints one JSON object a line on standard output: `plan {...}` when it
starts rendering, `progress {...}` lines while it renders, and last the result.
A line `cancel` on its standard input stops it.

| Exit code | `status` | Meaning |
|---|---|---|
| 0 | `ok` | Made (or, with `--dry-run`, found). |
| 1 | `failed` | The video could not be made: `error` says why. |
| 2 | `failed` | The command line could not be read: `error` and `usage`. |
| 3 | `ambiguous` | Several airports, or one kind of approach to several runways: `question` and `choices`. |
| 4 | `not_found` | No airport, runway, approach or transition fits: `message` and the `choices` there are. |
| 5 | `cancelled` | Stopped; nothing kept. |

Every answer has `status`, `query` and `notice`.  An `ok` answer has
`resolved` (airport, its name and city, approach ident and title, runway,
transition, whether it is generated, vertical guidance, the CIFP cycle and the
`query` that picks it again), `aircraft`, `ending`, `starts`, `minimums`
(`source` `entered` or `trainer_default`, `kind` DA or MDA, `ft`, and a
`note`), `out`, `job` (the video job's settings), `alternatives` (the
airport's other approaches, each with its `query`), `notes` and `dry_run`.
After a render it also has `path`, `summary` (the file's size, length, frames,
encoder, subtitles, chapters, narration check, scenery waits, pace and what is
missing) and `debrief` (the flight's segment-by-segment debrief when the video
lasted to the flight's end, with `debrief_note`).

```json
{"status":"ambiguous","query":"New York","what":"airport","question":"\"New York\" fits several airports. Which one?",
 "choices":[{"airport":"KJFK","name":"John F Kennedy International Airport","city":"New York","published_procedures":true,"query":"KJFK"}, "..."],
 "notice":"For familiarisation only: not for navigation, ..."}
```

Minimums are not in the FAA data.  Give the DA or MDA from the current plate;
without it the trainer uses its own default, 200 ft above the threshold, and
both the answer (`minimums.source: "trainer_default"`) and the video's title
card say it is not a published minimum.

For familiarisation only: not for navigation, and no substitute for current
charts or instruction.  The procedures come from the FAA's CIFP, which the FAA
marks not for navigation, and change every 28 days.  Airports without a
published procedure get the game's generated one, labelled as such.

## Safety and behaviour

- The MCP service is on by default and binds only to `127.0.0.1`.  Use
  `--no-mcp` when you do not want it.
- The stick is deliberately not writable: the human pilot keeps positive
  control of attitude.  The copilot can set the throttle; the pilot's own
  throttle input from the keys, gamepad or a bound lever takes it back.
- The copilot can engage the autopilot (`set_autopilot`), which then flies
  the attitude; a firm input on the controls disconnects it at once, as in
  the aircraft, and the pilot's small inputs still add to it.
- A tool call is processed on the game thread at the start of the next frame,
  so reads are live rather than cached.  When the game is paused or in the
  menu, read tools still work; `place_aircraft` can start or move a flight.
- Screenshots wait for the next rendered frame and are encoded on a background
  thread, so the sim keeps running.
- The bridge speaks the tools-only legacy MCP handshake (`2025-11-25`), which
  is what OpenCode uses by default and is broadly compatible.  Protocol
  `2026-07-28` clients should be configured for the legacy handshake.
