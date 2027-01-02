<div align="center">

# FableFlight

**An open world flight simulator built in pure Rust.**

Real world weather. Live air traffic. The entire planet to explore.

<br>

[![Download](https://img.shields.io/badge/Download-Latest_Release-2ea44f?style=for-the-badge&logo=github&logoColor=white)](https://github.com/Rolandjg/fableflight/releases/latest)
[![Discord](https://img.shields.io/badge/Discord-Join_Us-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/9akYzMRBc6)
[![Rust](https://img.shields.io/badge/Rust-1.85+-CE422B?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)

<br>

https://github.com/user-attachments/assets/4f8833da-13c0-4d20-a50b-c0acf2d88df1

**[Features](#features)** &nbsp;|&nbsp; **[Download](#download)** &nbsp;|&nbsp; **[Controls](#controls)** &nbsp;|&nbsp; **[Building](#building)** &nbsp;|&nbsp; **[Multiplayer](#multiplayer)** &nbsp;|&nbsp; **[Help](#troubleshooting)**

</div>

## Features

* **Fly anywhere.** Every airport on Earth, with real navaids and radio frequencies.
* **A living sky.** Live weather and real air traffic around you.
* **A detailed world.** Power lines, wind turbines, chimneys and ships placed from OpenStreetMap.
* **Landmarks from FlightGear.** Terminals, towers and monuments downloaded where you fly, lit at night; off by default ([docs](docs/fg-scenery.md)).
* **Hands on cockpits.** Click, hold or scroll any switch, lever or knob.
* **Real systems.** Engine start, flaps, gear, reversers, afterburners and a full autopilot.
* **Helicopters.** The Airbus H145, with a blade element rotor, FADEC turbines, an AFCS, the Helionix cockpit, rotor damage and its own sound, and the Bell UH-1H Huey, with its teetering two-bladed rotor, steam gauges, a start by hand and its wop-wop ([docs](docs/helicopters.md)).
* **More aircraft.** Download extra planes from FGAddon in the hangar.
* **Multiplayer.** On by default, with relays you can host yourself.
* **AI copilot.** Connect an AI assistant through the optional `fableflight-mcp` bridge.
* **External control.** Read every instrument and work every control from your own program, on the same computer or over the network, through UDP ([docs](docs/udp.md)).
* **Approach trainer.** Watch a published instrument approach flown and explained from the plate, fly it yourself with a coach and a debrief, and save it as a training video, even headless from a city's name ([below](#approach-training-videos)).
* **Runs anywhere.** Presets down to Very Low, with FSR upscaling for laptops.

## Download

> **[Get the latest release](https://github.com/Rolandjg/fableflight/releases/latest)**, unpack it, and run **`fableflight-launcher`**.

On Windows, the setup installer needs no admin rights and adds a Start menu entry and an uninstaller.

## Controls

Every binding can be changed in **Settings > Controls**. Gamepads are supported.

<details open>
<summary><b>Flight</b></summary>
<br>

| Action | Key |
| :-- | :-- |
| Pitch | `W` `S` |
| Roll | `A` `D` |
| Rudder | `Q` `E` |
| Throttle | `Left Shift` `Left Ctrl` |
| Boost or afterburner | `Space` |
| Pitch trim | `Numpad 7` `Numpad 1` |
| Mouse yoke | `\` |

</details>

<details>
<summary><b>Aircraft and engine</b></summary>
<br>

| Action | Key |
| :-- | :-- |
| Flaps | `F` `V` |
| Landing gear | `L` |
| Brakes / Parking brake | `B` / `.` |
| Speedbrake or chute | `/` |
| Thrust reversers (hold) | `Z` |
| Canopy | `6` |
| Auto start engine | `F4` |
| Battery / Magnetos / Starter | `Insert` / `I` / `O` |
| Mixture | `Page Up` `Page Down` |
| Carb heat / Pitot heat / Anti ice | `F7` / `F8` / `Home` |

</details>

<details>
<summary><b>Autopilot</b></summary>
<br>

| Action | Key |
| :-- | :-- |
| Autopilot on or off | `F5` |
| HDG / NAV / APR / ALT | `7` / `8` / `9` / `0` |
| Heading bug | `-` `=` |
| Altitude select | `;` `'` |

</details>

<details>
<summary><b>Camera and interface</b></summary>
<br>

| Action | Key |
| :-- | :-- |
| Chase or cockpit view | `C` |
| HUD / Minimap / Full map | `H` / `` ` `` / `J` |
| Flight panel / Pause menu | `Tab` / `Esc` |
| Go to place / Respawn / Pause | `G` / `R` / `P` |
| Sound / Screenshot | `U` / `F12` |
| Full screen | `F11` or `Alt+Enter` |

</details>

<details>
<summary><b>Approach trainer</b></summary>
<br>

| Action | Key |
| :-- | :-- |
| Fix gates and profile strip on or off | `F9` |
| The approach plate | `,` |

</details>

## Building

Requires **Rust 1.85** or newer.

| Platform | Prerequisites |
| :-- | :-- |
| **Debian, Ubuntu** | `sudo apt-get install libasound2-dev libudev-dev pkg-config` |
| **Fedora** | `sudo dnf install alsa-lib-devel systemd-devel pkgconf-pkg-config` |
| **macOS** | `xcode-select --install` |
| **Windows** | MSVC C++ Build Tools with **C++ ATL for x64/x86** |

```sh
cargo run --release
```

> [!NOTE]
> The crate is named `fablegame`. Official downloads use `cargo build --profile dist`, which builds slower and runs slightly faster.

## Configuration

<details>
<summary><b>Launch options</b></summary>
<br>

| Option | Effect |
| :-- | :-- |
| `--windowed` | Start in a window |
| `--graphics very-low` | Lowest graphics preset |
| `--offline` | Fly with cached data only |
| `--mute` | Start with sound off |
| `--fly-approach KSFO,I28R[,ARCHI]` | Approach trainer: watch that approach flown (`--hand` to fly it, `--missed` or `--surprise SEED` for the missed approach, `--minimums FT` from the plate, `--approach-skip SECS\|final`, `--approach-student clean\|low,drift,fast` to watch a scripted student fly it with those mistakes while the trainer coaches) |
| `--pick-approach "Monterey"` | Approach trainer's start screen on the approach found from those words |
| `--trainer-overlays gates,profile,plate` | The trainer's overlays for this run: any of `gates`, `profile` and `plate`, or `all` or `none`; `bare` hides every overlay, the coach's card included |
| `--approach-video OUT.mp4` | With `--fly-approach` or `--pick-approach`: save that flight as a video (`--video-size`, `--video-fps`, `--video-overlays`, `--video-view cockpit\|chase\|cuts\|360` ([360°](#360-videos)), `--video-quality best\|high\|compact` for the picture's quality against the file's size, `high` by default, `--video-narration brief\|full\|off` for how much the coach says aloud, `brief` by default, `--video-max-seconds`, `--video-tile-timeout SECS` for the longest a frame waits for the scenery, 30 by default, `--video-head-motion` for a little head movement, `--ffmpeg`) |
| `--make-approach-video "KSFO 28R"` | A training video with no window, from a city, airport or runway ([below](#approach-training-videos)) |
| `FABLE_GOOGLE_KEY` | Enable Google 3D Tiles |
| `FABLE_GPU_TIMES=1` | Log GPU time per render stage |

Run `fablegame --help` for everything else.

</details>

<details>
<summary><b>File locations</b></summary>
<br>

| Platform | Settings | Cache and logs |
| :-- | :-- | :-- |
| Linux | `~/.config/fablegame/` | `~/.cache/fablegame/` |
| macOS | `~/Library/Application Support/fablegame/` | `~/Library/Caches/fablegame/` |
| Windows | `%APPDATA%\fablegame\` | `%LOCALAPPDATA%\fablegame\` |

</details>

## Approach training videos

One command makes a training video of a published instrument approach, flown from the pilot's seat with the coach's captions and narration, from as little as a city's name. No window opens.

```sh
fablegame --make-approach-video "Monterey"
fablegame --make-approach-video "KSFO 28R" --missed --minimums 213
fablegame --make-approach-video "San Francisco, runway 28R" --aircraft bonanza --video-size 720p
fablegame --make-approach-video "KMRY RNAV 28L" --dry-run
```

It finds the airport, the runway (or the one with the best guided approach), its best guided approach and first transition, and flies it in the Cessna 172RG from the final approach fix, at noon in clear weather, at 1080p and 30 frames a second. The video goes to your Videos folder under `Fable Flight`, named from the airport, the approach and the date, and never over an existing file. Every default has an option (`--help`); `--dry-run` says what would be made without making it. When the words fit several airports or runways it makes nothing and prints the choices, each with the exact words that pick it.

With an AI assistant connected through `fableflight-mcp`, ask *"make an approach training video for Monterey"*; the bridge has `resolve_approach`, `make_approach_video`, `video_status` and `video_cancel` for this, and the game need not be running. See [docs/mcp.md](docs/mcp.md#approach-training-videos) for the tools, the JSON answers and the exit codes.

You need **ffmpeg** on the PATH (without it the frames, sound and subtitles are kept with the command that joins them). A GPU is strongly recommended: every frame is drawn at full quality and waits for the scenery, and with software rendering that is about 2.2 to 3.5 seconds a frame, so hours for a whole approach. The coach's narration needs the voice pack (`fablegame --atc-install`, or Settings > Sound); without it the video has captions and subtitles but no voice. The coach says each callout as a crew would call it, and its reasons are in the caption and the subtitles; `--video-narration full` has them said as well, and `--video-narration off` has nothing said: in the caption's place a panel stays up with the coach's last callout (NOW), the next fix, restriction or minimums (NEXT) and what to have in mind there (THINK: the height, speed and configuration to hold, the stable check, the decision at minimums), over the aircraft's own sound. `--via "NAME,LAT,LON,ALT_FT; NAME,LAT,LON,ALT_FT"` flies waypoints of your own before the approach, joining it at its first fix (in place of a transition); the title card says that they are not part of the published procedure. While the coach speaks, the engine, the wind and the rain drop by 9 dB so that the voice stands clear of them, and come back up between the callouts. The captions are at the left, under the profile strip, clear of the instrument panel.

`--video-quality` sets the picture's quality against the file's size: `best` (about 48 MB a minute at 1080p), `high` (the default, about a third smaller and hard to tell apart) or `compact` (about a third of `best`'s size, for sending and uploading).

### 360° videos

`--video-view 360` (or **360°** in the Save as video window) makes a spherical video from the pilot's seat that the viewer can look around in:

```sh
fablegame --make-approach-video "KSFO 28R" --video-view 360
fablegame --make-approach-video "Monterey" --video-view 360 --video-size 5760x2880
```

Each frame is drawn six times, once for each face of a cube around the pilot's eye (ahead, right, behind, left, up, down), and the faces are joined into one 2:1 equirectangular picture with ahead at the centre. The cube turns with the aircraft, so the panel stays ahead while the world rolls and pitches around it. The size is 3840x1920 by default; 1920x960 and 5760x2880 work, as does any other size twice as wide as it is high. The head stays still, the picture is mono (not 3D), and the captions, profile strip, plate and notice are left out because they are flat pictures that would be bent out of shape: the coach is still in the narration and in the subtitles saved beside the video, and the fix gates are kept because they are drawn in the scene. Six faces make a frame about six times as slow to render as a flat one.

The file is tagged as a 360° video (Spherical Video V1 and V2 metadata), so players and YouTube show it as one. To watch it:

- **YouTube:** upload the file as it is. YouTube takes longer to process a 360° video than a flat one; until it has finished, the video plays as a flat, stretched picture. On a computer, drag the picture or press W, A, S, D to look around; on a phone, move the phone or drag with a finger; in a headset, open it in the YouTube app.
- **VLC** (3.0 or later) and most headset players open the file directly; drag with the mouse to look around.

If a video was joined without the tag (by hand, after a run without ffmpeg), `fablegame --tag-360 FILE.mp4` adds it.

Minimums are not in the FAA data: give the DA or MDA from the current plate with `--minimums`. Without it the trainer uses its own default, 200 ft above the threshold, and the video and the answer say it is not a published minimum.

> [!WARNING]
> For familiarisation only. Not for navigation, and no substitute for current charts or instruction. The procedures come from the FAA's CIFP, which the FAA marks not for navigation, and change every 28 days.

## Multiplayer

You fly online by default under a random pilot name. Change it, pick a server, or go offline in **Settings > Multiplayer**.

To host your own relay, open UDP port **7480** and run:

```sh
cd relay && docker compose up -d
```

See [docs/relay.md](docs/relay.md) for details.

## Troubleshooting

| Problem | Fix |
| :-- | :-- |
| **Will not start** | Check `last-run.log` in the cache folder and update your GPU drivers. |
| **Crashes while starting on an AMD card (Windows)** | In the launcher, open **Graphics > Display** and set **Graphics API** to **DirectX 12**. This is a temporary workaround for a driver bug ([#130](https://github.com/Rolandjg/fableflight/issues/130)). |
| **Low frame rate** | Choose the Very Low preset, turn off clouds, and lower render resolution. |
| **No sound** | Press `U` to unmute. Audio reconnects on its own. |
| **Gamepad missing on Linux** | Add your user to the `input` group and install `libudev`. |
| **No internet** | Launch with `--offline`. |

## Learning from real accidents
The start screen has an **accident globe**: every aviation accident and incident the US National Transportation Safety Board (NTSB) investigated from 1982 on, about 94,000 of them, on the planet. Open it from Career › Real accidents; the flight panel's Places page lists the ones near you.
* **Pick one**: pins are coloured by the kind of accident (from the NTSB's own coding of what happened), bunched into numbered bubbles until you zoom in. Filter by aircraft (make and model, N-number or NTSB number), cause, general aviation or commercial, what the game can fly, IMC, night, phase of flight, fatal, and with a video debrief; drag the timeline's handles to choose the years. A hollow pin is at an approximate position (the record had no coordinates, so its airport or city is used); a white ring means a video debrief has been matched to it.
* **Read the record**: the card quotes the NTSB's probable cause word for word ("investigation ongoing" while it is preliminary; most 1980s records hold it only as codes, which are listed), with the date, place, aircraft, operation, injuries, damage and the conditions as recorded. "Read the NTSB report" opens the case on the NTSB's site; the case number is on the card. What the game adds (the category, whether it can fly it) is kept apart and labelled.
* **Fly it**: for a light single-engine piston aeroplane, "Fly this" shows a briefing from the record and how the game sets the flight up. A Cessna 172, a Beech Bonanza or a Robin DR400 is flown in type (the game's 172RG, A36 or DR 400/180); any other light single in the nearest of the three, and the briefing says so. The briefing gives the date and time, the weather from the recorded observation (and which values are defaults because the record had none), and where you start: on the runway for a takeoff accident, on final for an approach or landing one, otherwise in the air a few minutes short of the site. The site is marked on the screen.
* **Debrief**: when you land, crash, or end the flight (`F9`, or the pause menu), the debrief shows the NTSB's probable cause and findings first, then what you did: time flown, how close you came to the site, how it ended, the landing. Reconstructions go in the logbook with their NTSB number. Where a YouTube debrief by Pilot Debrief or blancolirio has been matched to the case, the card and the debrief link to it.

The data is the NTSB's (https://data.ntsb.gov/avdata), as of its November 2026 release, so it mostly covers the United States. To refresh it, download `avall.zip` and `Pre2008.zip` from that page, OurAirports' `airports.csv` and the US Census places gazetteer, and run `python3 assets/mkaccidents.py avall.mdb Pre2008.mdb airports.csv 2023_Gaz_place_national.txt assets/` (it needs `mdb-export` from mdbtools; the top of the script has the exact URLs). The video matches are rebuilt with `python3 assets/mkvideos.py CACHE_DIR assets/`, which writes the matches it is sure of (an NTSB number or a registration in the video's description) to `assets/accident_videos.tsv` and the rest to `CACHE_DIR/needs_review.tsv` for a person to check.

## Contributing

Contributions are welcome. Read [AGENTS.md](AGENTS.md) first, and join the [Discord](https://discord.gg/9akYzMRBc6) to share ideas.

## License

FableFlight is released under the [MIT License](LICENSE).

<details>
<summary><b>Data and asset credits</b></summary>
<br>

| Data | Source | License |
| :-- | :-- | :-- |
| Airports, navaids, frequencies | [OurAirports](https://ourairports.com/data/) | Public Domain |
| Night lights | NASA Black Marble 2016 | Public Domain |
| Power lines, turbines, chimneys, ferries | [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors | [ODbL](https://opendatacommons.org/licenses/odbl/) |
| Map tiles | [OpenFreeMap](https://openfreemap.org) | [ODbL](https://opendatacommons.org/licenses/odbl/) |
| Balloon passengers | [MakeHuman](http://www.makehumancommunity.org) | CC0 |
| Fonts | Barlow, IBM Plex Mono | SIL OFL 1.1 |
| Upscaling shaders | AMD FidelityFX ([notice](docs/upscaling.md)) | MIT |
| Downloadable aircraft | [FGAddon](https://wiki.flightgear.org/FGAddon) | Per aircraft `source.json` |

</details>
