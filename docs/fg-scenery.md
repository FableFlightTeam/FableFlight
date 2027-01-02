# FlightGear landmarks

With **Settings › Graphics › FlightGear landmarks** on, the game downloads the
one-off models of FlightGear's TerraSync scenery (terminals, control towers,
monuments, bridges) for the region you fly over, and stands them in the world
in place of OpenStreetMap's buildings. It is off by default.

`--fg-scenery online` switches it on for one run, whatever the settings say.
`--fg-scenery DIR` reads one folder instead (a tile as FlightGear serves it,
with the shared models in `DIR/Models`), for tests.

## What is taken

- Every one-off object of the tiles within 30 km (`OBJECT_STATIC`).
- Of the shared models (`OBJECT_SHARED`), storage tanks, airport buildings and
  equipment, and ships. Trees, cars, street lamps, runway lights and jetways are
  left out: the game has its own.
- FlightGear's light and smoke effects, known by their file names. Their files
  are not downloaded: the game's own lights and smoke stand in for them.

An OpenStreetMap building gives way where a model covers 40% of it. A model over
100 m tall that stands over no building of its own height replaces the nearest
one as tall within 150 m: some landmarks are a little off their true place.

The aircraft can fly into the models.

Materials at least a tenth transparent are drawn as the game's glass, which is not
seen through.

## Lights, night and movement

These come from each model's XML file (`src/fgscenery.rs`):

| In the model | In the game |
|---|---|
| a picture turned to the viewer (`billboard`), shown at night or by turns (`timed`) | a light, steady or flashing |
| a small object called "light" | a light where it stands |
| a night `material` with `emission`, and a night picture (`textranslate`, or a `texture` of its own) | windows and walls that glow at night |
| `rotate` by `elapsed-sec` | a part that turns, as a radar |
| a smoke `particlesystem` | a plume of the game's smoke (with smoke on) |
| `select` by the date | there only if the condition holds today |
| `range` from a distance on | left out: the detailed version is drawn at any distance |

Not done: animations driven by anything else, such as doors, flags or wind.

## Limits

- At most 512 textures (256 on a GPU that takes no more), each at 512 x 512.
  Models past that are drawn without theirs, and the log says so. Barcelona uses
  about 250.
- Textures are block-compressed (BC3) where the GPU can read them: about 90 MB
  for Barcelona instead of 350.
- At most 256 of the models' lights at a time, the nearest, within 15 km.

## Files and licence

The files are kept in the game's cache, in `fgscenery/` (some 50 MB for
Barcelona), and used again offline. They are FlightGear's, under the GNU GPL v2
or later; the game is under the MIT licence, so they are never part of this
repository or of a release. The credit is shown in the game while they are on.

`FG_DIR=<folder> cargo test --release lights_of_a_folder -- --ignored --nocapture`
lists the lights the game finds in a folder's models.
