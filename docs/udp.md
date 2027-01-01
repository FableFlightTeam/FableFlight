# Outside control over UDP

Any program can fly FableFlight, on the same computer or on another one: read
every instrument, and work every control, the stick included. It suits remote
panels, tablets, cockpit hardware, instrument displays and scripts.

Turn it on in Settings, Network, "External control (UDP)", where the port and
access from the network are set too. Or for one run, from the command line:

```sh
fablegame --udp            # port 42762, this computer only
fablegame --udp 5000       # another port
fablegame --udp-lan        # open to the network
fablegame --udp-lan --udp-key SECRET
```

It is off unless asked for. Open to the network, anyone there can work the
aircraft unless you set a key, which every packet from another computer must
then carry. The key travels unencrypted, so still use it on a network you trust.

## Packets

Each UDP packet is one JSON object, with any of these keys:

| Key | Example | Does |
|---|---|---|
| `set` | `{"set": {"throttle": 0.6, "gear": true}}` | Puts controls where you say. Sent again, nothing changes, so a switch can simply send its position. |
| `step` | `{"step": {"ap_heading_deg": -1}}` | Moves a value by that much: a rotary encoder. |
| `do` | `{"do": ["flaps_down", "camera"]}` | Does actions, once each. |
| `hold`, `release` | `{"hold": ["atc_talk"]}` | Keeps an action's key down, and lets it go. |
| `call` | `{"call": {"set_environment": {"wind_speed_kt": 12}}}` | Uses one of the [copilot's tools](mcp.md#tools): weather, time, placing the aircraft, radios by name, traffic, airports. |
| `get` | `{"get": ["ias_kt", "gear"]}` | Answers once with those values; `"all"` for every one. |
| `subscribe` | `{"subscribe": ["ias_kt"], "rate": 20}` | Keeps sending them to you, up to 100 times a second and at most once a frame (10 if there is no `rate`). It replaces what you had; `[]` stops. |
| `timeout` | `{"timeout": 2}` | If nothing comes from your program for that many seconds, the stick, pedals, toe brakes, starter, reversers and held keys are let go, whoever set them. 0 turns it off, as it is at first. |
| `key` | `{"key": "SECRET", "get": "all"}` | The key set in the game. Only other computers need it, in every packet. |
| `discover` | `{"discover": true}` | Answers `{"game": {...}}`: name, version, aircraft, port, and whether it needs a key. Sent to the broadcast address, it finds the game on the network. It works alone and without the key. |
| `list` | `{"list": true}` | Answers with every value and action there is. |

The answers go to the address that asked, as JSON objects:
`{"values": {...}}`, `{"results": {...}}`, `{"list": {...}}`, and
`{"errors": ["unknown value altitud"]}` when something was wrong. A `set` that
worked is not answered.

## An example, in Python

It shows the airspeed and altitude as they change, and turns the autopilot's
heading bug to 270. Any language that can send a UDP packet will do.

```python
import json, socket, time

SIM = ("127.0.0.1", 42762)                      # or the address of the game's computer
sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
sock.settimeout(3)

def send(**packet):
    sock.sendto(json.dumps(packet).encode(), SIM)

send(set={"ap_heading_deg": 270})
again = 0
while True:
    try:
        values = json.loads(sock.recv(65536)).get("values")
        if values:
            print(f"{values['ias_kt']:.0f} kt  {values['altitude_ft']:.0f} ft")
    except (TimeoutError, ConnectionResetError):
        pass                                    # no game yet
    if time.time() > again:                     # keeps the subscription alive
        send(subscribe=["ias_kt", "altitude_ft"], rate=5)
        again = time.time() + 5
```

A subscription ends when nothing has come from your program for 30 seconds:
send anything now and then, an empty `{}` will do.

To find the game from another computer, broadcast and see who answers (the
game must be open to the network, and on the port you ask):

```python
sock.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
sock.sendto(b'{"discover": true}', ("255.255.255.255", 42762))
answer, (address, port) = sock.recvfrom(65536)
```

If the game starts after your program, subscribe again: send it every few
seconds while no values come.

## Values you can set (and read)

On and off are `true` and `false`, or 1 and 0; they read as 1 and 0.

| Values | Takes |
|---|---|
| `pitch`, `roll`, `rudder` | -1 to 1; + is nose up, right, nose right. `null` gives the axis back. |
| `brake_left`, `brake_right` | 0 to 1 |
| `throttle` | 0 to 1; with a real afterburner, the top 8 % is its range |
| `mixture`, `propeller`, `cowl_flaps` | 0 to 1 (the mixture on piston engines) |
| `flaps` | 0 to 1, to the nearest notch |
| `trim` | -1 nose down to 1 nose up, the whole travel |
| `gear`, `parking_brake`, `speedbrake`, `canopy`, `reverse`, `carb_heat` | on or off (down, set, out, open) |
| `battery`, `ignition`, `starter`, `fuel_pump` | on or off; the ignition is a jet's fuel control; the starter turns while it is on |
| `fuel_selector` | 0 off, 1 left, 2 right, 3 both |
| `landing_lights`, `nav_lights`, `strobes`, `pitot_heat`, `anti_ice` | on or off |
| `ap`, `autothrottle` | on or off |
| `ap_heading_deg`, `ap_altitude_ft`, `ap_vs_fpm`, `ap_speed_kt` | the autopilot's targets |
| `nav1_mhz`, `adf_khz`, `obs_deg`, `altimeter_hpa` | the radios (the nearest station on that frequency) and the altimeter setting |
| `fail_engine`, `fail_alternator`, `fail_battery`, `fail_vacuum`, `fail_pitot`, `fail_static`, `fail_fuel_leak` | failures, on or off |

## Values you can only read

- Position and attitude: `latitude_deg`, `longitude_deg`, `altitude_ft`,
  `height_ft` (above the ground), `altimeter_ft` (what the altimeter shows),
  `pitch_deg`, `roll_deg` (+ right), `heading_deg` (true), `on_ground`.
- Speeds: `ias_kt`, `tas_kt`, `ground_speed_kt`, `vertical_speed_fpm`, `mach`,
  `alpha_deg`, `load_g`, `stall`.
- Engine and systems: `running`, `rpm`, `n1_percent`, `fuel_kg`,
  `fuel_flow_kg_h`, `volts`, `flaps_position` and `gear_position` (0 to 1, as
  they move).
- NAV 1: `nav1_needle` and `nav1_slope` (-1 to 1; + is fly right, and fly up;
  0 with no signal) and `nav1_dme_nm`.
- A helicopter's engines, each: `engine1_running`, `engine1_ng_percent`,
  `engine1_torque_percent`, `engine1_tot_c`, `engine1_fuel_flow_kg_h`, and
  `engine2_running`, `engine2_ng_percent`, `engine2_torque_percent`,
  `engine2_tot_c`, `engine2_fuel_flow_kg_h` (0 where there is no such engine).
  The simulator flies an aeroplane's engines as one, so those have only the
  values above.
- The game: `paused` (also in a menu), `sim_time_s`, `utc_hours`.

`{"call": {"get_aircraft_state": {}}}` answers with much more, in one go.

## Actions

Everything the game can do from a key (`bind::ACTIONS` in
[src/bind.rs](../src/bind.rs)) or only with the mouse in the cockpit
(`MOUSE_ACTIONS` in
[src/aircraft/c172/cabin.rs](../src/aircraft/c172/cabin.rs)) can be done by its
id: `flaps_up`, `ap_nav`, `ap_apr`, `eng1_up`, `gen_1`, `sas`, `camera`,
`pause`... `list` gives them all. The ones of a key can be held.

## Good to know

- The controls stay where they were last put, also if your program stops,
  unless it set a `timeout`. The
  stick and pedals add to the keyboard, gamepad and joystick.
- With the autopilot on, a firm stick input disconnects it, as with a joystick.
  A potentiometer that rests off centre needs a dead zone in your program.
- One throttle, mixture, propeller and starter work every engine; there are
  actions for the left and right fuel and battery switches of the aircraft that
  have them.
- In a menu, while loading, in a replay or after a crash, `set` only takes the
  stick, pedals, toe brakes and reversers. Send your switches again when
  `paused` goes to 0.
- Once a program has sent a packet, the game no longer pauses when its window
  loses the focus. A key held with `hold` is let go of then.
