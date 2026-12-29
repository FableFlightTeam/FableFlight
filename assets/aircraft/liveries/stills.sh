#!/bin/sh
# Renders the aircraft picker's picture of every paint scheme (aircraft::Livery::still):
#
#   cargo build --release && sh assets/aircraft/liveries/stills.sh [key ...]
#
# Each is shot with --still (the aircraft held in the air, gear down, engines
# stopped, cut out of its surroundings by its body-frame box, post.wgsl
# `still_alpha`) at three times the picture's size, then cropped to the
# aircraft and fitted to 680 x 392 (fit.py). Keys: c172 dr400 pa28 h145 uh1 bonanza 747 g650 c130 a320 a350 a380.
# FABLEGAME names the binary to use if it is not ./target/release/fablegame (a
# build kept elsewhere with CARGO_TARGET_DIR).
# EXTRA adds flags to every shot (e.g. EXTRA="--graphics high"); the a380
# key also renders the type's own picture, assets/aircraft/a380.png (the
# house colours from higher and further ahead, as c130.png was shot).
set -e
cd "$(dirname "$0")/../../.."
OUT=assets/aircraft/liveries
DEST=$OUT
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
shoot() { # key, camera yaw,pitch,distance, then one picture name per scheme in order
    key=$1; cam=$2; shift 2
    i=0
    for name in "$@"; do
        "${FABLEGAME:-./target/release/fablegame}" --headless --still --chase --no-menu --offline --mute --aircraft "$key" --livery $i \
            --agl 1500 --speed 0 --clouds 0 --time 13 --no-taa --render-scale 1 --width 2040 --height 1176 \
            --hold 60 $EXTRA --shot "$TMP/$name.png@8@$cam" > "$TMP/log" 2>&1
        python3 "$OUT/fit.py" "$TMP/$name.png" "$DEST/$name.png"
        echo "$DEST/$name.png"
        i=$((i + 1))
    done
}
want() { [ $# -eq 0 ] || echo " $ARGS " | grep -q " $1 "; }
ARGS="$*"
if [ -z "$ARGS" ] || want c172; then shoot c172 130,0.45,9 c172_none c172_navy c172_royal c172_green c172_burgundy; fi
if [ -z "$ARGS" ] || want dr400; then shoot dr400 130,0.45,9 dr400_classic dr400_sunburst dr400_aeroclub dr400_green; fi
if [ -z "$ARGS" ] || want pa28; then shoot pa28 130,0.45,9 pa28_n343mm pa28_red pa28_green pa28_white; (DEST=assets/aircraft; shoot pa28 130,0.45,9 pa28); fi
if [ -z "$ARGS" ] || want h145; then shoot h145 130,0.30,10 h145_rescue h145_police h145_executive h145_white; (DEST=assets/aircraft; shoot h145 130,0.30,10 h145); fi
if [ -z "$ARGS" ] || want uh1; then shoot uh1 130,0.30,9 uh1_olive uh1_fire uh1_highline uh1_gloss; (DEST=assets/aircraft; shoot uh1 130,0.30,9 uh1); fi
if [ -z "$ARGS" ] || want bonanza; then shoot bonanza 130,0.45,9 bonanza_tan bonanza_blue bonanza_maroon bonanza_green bonanza_white; fi
if [ -z "$ARGS" ] || want 747; then shoot 747 130,0.45,9 b747_classic b747_orivante b747_kestralis; fi
if [ -z "$ARGS" ] || want g650; then shoot g650 130,0.45,9 g650_private g650_orivante g650_kestralis; fi
if [ -z "$ARGS" ] || want c130; then shoot c130 130,0.45,9 c130_amc c130_euro1 c130_cargo c130_rescue; fi
if [ -z "$ARGS" ] || want a320; then shoot a320 130,0.45,9 a320_house a320_orivante a320_kestralis a320_pikolo a320_tamarisso a320_nerevia; fi
if [ -z "$ARGS" ] || want a350; then shoot a350 130,0.45,9 a350_orivante a350_borealis a350_caldera a350_pelagic a350_sunbird a350_glacier; fi
if [ -z "$ARGS" ] || want a380; then
    # (the High preset: the default on integrated graphics is Low, which leaves out the panel lines)
    EXTRA="${EXTRA:---graphics high}"
    shoot a380 130,0.45,9 a380_airbus a380_orivante a380_kestralis a380_plain
    DEST=assets/aircraft shoot a380 145,0.6,9.5 a380
fi
