//! The A380's paint schemes: what the aircraft picker offers
//! (`aircraft::liveries`). skin380.wgsl paints them (`livery_a380` and the
//! `a380_*` functions after it), the style in `colours[0][3]`; the finish
//! over them (`skin_a380`: panel shades, door handle markings, the static
//! ports' outlines, polished leading edges, walkway and no-step lines), the
//! surface detail (`relief_a380`) and the weathering (`weather_a380`) are the
//! same under every scheme. The shader keys everything on the body-frame
//! position, with copies of the `dims` constants it needs (`A380P_*`, each
//! named after the Rust constant; `shader_mirrors_dims` below checks them).
//!
//! The schemes (colours linear RGB; the house blues are approximate, read
//! off photographs, not Airbus's paint specification):
//!
//! 0. **Airbus house colours**: the manufacturer's scheme as the prototype
//!    F-WWOW (MSN 001) has worn it since about 2007, from photographs:
//!    https://commons.wikimedia.org/wiki/File:Airbus_A380_prototype_F-WWOW_-_Hamburg_Airport_2007.jpg
//!    (side), https://commons.wikimedia.org/wiki/File:AIB_A380_F-WWOW_5jul14_LFBO-2.jpg
//!    (fin close-up), https://commons.wikimedia.org/wiki/File:F-WWOW_(52048189643).jpg
//!    (side, in flight), https://commons.wikimedia.org/wiki/File:Airbus_A380.jpg
//!    (F-WWOW at Le Bourget, front quarter) and
//!    https://commons.wikimedia.org/wiki/File:Airbus_A380_F-WWOW_(35311070991).jpg
//!    (underside). Reproduced: white fuselage; the fin dark blue (about
//!    #00205B) with a light grey leading edge strip and the lower rudder's
//!    aft corner white; ribbons of mid, light and pale blue sweeping across
//!    its upper half; "A380" in large white letters across its lower half;
//!    the dark blue wrapping down over the aft fuselage, its front edge
//!    slanting from the fin's root down and forward to the belly behind the
//!    wing, the tail cone under the tailplane left white; "AIRBUS" in mid
//!    blue with "A380" in dark blue on the forward fuselage between the
//!    decks; the registration F-WWOW (the prototype's own) small, in white
//!    on the blue ahead of the fin; grey wings and tailplane, dark blue
//!    wingtip fences, a light grey belly fairing. The NACELLES ARE WHITE: the
//!    brief asked for blue cowls, but every photograph of F-WWOW found shows
//!    white Trent 900 cowls (only a small Rolls-Royce logo, not painted
//!    here). APPROXIMATED: the ribbons are concentric circular bands, not
//!    the real swirl's free curves; the blue wrap's edges are straight
//!    lines; the letters are the game's stroke font, not Airbus's typeface.
//!    Left out: the small "AIRBUS" by the flight deck, the "50 years" and
//!    web-address stickers of some periods, the Rolls-Royce logos.
//! 1. **Orivante**: FICTIONAL, the made-up airline of the 747, G650 and
//!    C-130 (`b747::ORIVANTE`): white over a pale grey belly, the teal fin
//!    with two coral arcs, the teal wrapping down over the tail cone, teal
//!    nacelles and fences, its name between the decks. Registration OV-ORA,
//!    made up (no state uses the OV- prefix).
//! 2. **Kestralis**: FICTIONAL (`b747::KESTRALIS`): a deep blue belly rising
//!    to fill the tail behind an orange pinstripe, orange and white chevrons
//!    on the fin, blue nacelles with an orange band round the intake, orange
//!    fences, its name between the decks. Registration KS-KEA, made up (no
//!    KS- prefix).
//! 3. **Plain white**: FICTIONAL: white, grey wings and tailplane, a grey
//!    belly fairing, white nacelles; registration ZZ-WHT, made up.
//!
//! Every scheme: grey wings with polished bare-metal leading edges (the
//! fixed leading edge, droop noses and slats; the inlet lips are bare
//! metal in the geometry), black walkway outlines on the wing roots and
//! no-step lines behind the leading edge devices and ahead of the spoilers
//! [est placement], each passenger door's handle in a red outline with the
//! opening arrow below it [est, after photographs of A380 doors], a red
//! outline round the static ports. The cabin windows and the doors are
//! geometry (fuselage.rs), not paint. Not painted: "NO STEP" lettering,
//! door numbers, the emergency exit and rescue markings.
//!
//! The pictures (`still`) are rendered by the game itself with
//! `assets/aircraft/liveries/stills.sh a380` (which also renders the type's
//! own picture, `assets/aircraft/a380.png`, the house colours from higher and
//! further ahead, as the C-130's is).
use crate::aircraft::Livery;

pub const LIVERIES: &[Livery] = &[
    // Airbus dark blue, the titles' mid blue, the ribbons' light blue, wing grey
    Livery { name: "Airbus house colours", colours: [[0.0, 0.014, 0.104, 0.0], [0.018, 0.10, 0.36, 0.0], [0.30, 0.48, 0.78, 0.0], [0.34, 0.36, 0.39, 0.0]], title: "AIRBUS", paint: None, swatch: [[0.80, 0.80, 0.78], [0.0, 0.014, 0.104]], still: include_bytes!("../../../assets/aircraft/liveries/a380_airbus.png") },
    // Orivante's teal and coral (b747::ORIVANTE), the lip grey (unused), wing grey
    Livery { name: "Orivante", colours: [[0.004, 0.10, 0.11, 1.0], [0.80, 0.24, 0.10, 0.0], [0.70, 0.71, 0.72, 0.0], [0.40, 0.42, 0.45, 0.0]], title: "ORIVANTE", paint: None, swatch: [[0.80, 0.80, 0.78], [0.004, 0.10, 0.11]], still: include_bytes!("../../../assets/aircraft/liveries/a380_orivante.png") },
    // Kestralis's blue and orange (b747::KESTRALIS), the nacelles' blue, wing grey
    Livery { name: "Kestralis", colours: [[0.006, 0.02, 0.10, 2.0], [0.85, 0.36, 0.02, 0.0], [0.006, 0.02, 0.10, 0.0], [0.38, 0.40, 0.43, 0.0]], title: "KESTRALIS", paint: None, swatch: [[0.006, 0.02, 0.10], [0.85, 0.36, 0.02]], still: include_bytes!("../../../assets/aircraft/liveries/a380_kestralis.png") },
    // white, wing grey, the nacelles' white, the belly fairing's grey
    Livery { name: "Plain white", colours: [[0.80, 0.80, 0.78, 3.0], [0.34, 0.36, 0.39, 0.0], [0.80, 0.80, 0.78, 0.0], [0.64, 0.65, 0.66, 0.0]], title: "", paint: None, swatch: [[0.80, 0.80, 0.78], [0.34, 0.36, 0.39]], still: include_bytes!("../../../assets/aircraft/liveries/a380_plain.png") },
];

#[cfg(test)]
mod tests {
    use super::super::dims::*;
    use super::*;

    /// The numbers after `const NAME = ` in skin380.wgsl (a scalar, a vecNf or an array of f32).
    fn shader_const(src: &str, name: &str) -> Vec<f32> {
        let key = format!("const {name} = ");
        let at = src.find(&key).unwrap_or_else(|| panic!("skin380.wgsl has no {name}")) + key.len();
        let body = src[at..at + src[at..].find(';').unwrap()].trim();
        let body = if body.starts_with("vec") || body.starts_with("array") { &body[body.find('(').unwrap() + 1..body.rfind(')').unwrap()] } else { body };
        body.split(',').map(|v| v.trim().trim_start_matches("vec4f(").trim_end_matches(')')).map(|v| v.parse::<f32>().unwrap_or_else(|_| panic!("{name}: {v:?}"))).collect()
    }

    /// skin380.wgsl's copies of the dimensions its paint and relief follow.
    #[test]
    fn shader_mirrors_dims() {
        let src = include_str!("../../shaders/skin380.wgsl");
        let c = |v: [f32; 4]| v;
        let cargo: Vec<f32> = [FWD_CARGO_DOOR, AFT_CARGO_DOOR, BULK_CARGO_DOOR].iter().flat_map(|v| c(*v)).collect();
        let want: &[(&str, Vec<f32>)] = &[
            ("A380_ZN", vec![ZN]),
            ("A380_YG", vec![YG]),
            ("A380P_D", vec![D_RADOME, D_DECK, D_CONE, D_TAIL]),
            ("A380P_PLAN", vec![PLAN[1][1], PLAN[1][2], PLAN[2][1], PLAN[2][2]]),
            ("A380P_PLAN_TIP", vec![Y_SOB, Y_KINK, SPAN, PLAN[3][1]]),
            ("A380P_TIP_C", vec![PLAN[3][2]]),
            ("A380P_GULL", vec![WING_ROOT_H, GULL_RISE, GULL_L, GULL_P]),
            ("A380P_INC", WING_INC_DEG.to_vec()),
            ("A380P_ENG0", ENG[0].to_vec()),
            ("A380P_ENG1", ENG[1].to_vec()),
            ("A380P_NAC", vec![NAC_R, FAN_EXIT, CORE_EXIT]),
            ("A380P_FIN", vec![FIN_LE[0], FIN_LE[1], FIN_TE[0], FIN_TE[1]]),
            ("A380P_FIN_H", vec![FIN_ROOT_H, FIN_H]),
            ("A380P_STAB", vec![STAB_LE[0], STAB_LE[1], STAB_TE[0], STAB_TE[1]]),
            ("A380P_STAB_H", vec![STAB_SPAN, STAB_ROOT_H, STAB_DIHEDRAL]),
            ("A380P_FAIR", vec![FAIRING_D[0], FAIRING_D[1], super::super::fuselage::J_H, FAIRING_BOT_H]),
            ("A380P_DOOR", vec![DOOR_W, DOOR_H, MAIN_DECK_H, UPPER_DECK_H]),
            ("A380P_MAIN_DOORS", MAIN_DOORS.to_vec()),
            ("A380P_UPPER_DOORS", UPPER_DOORS.to_vec()),
            ("A380P_CARGO", cargo),
            ("A380P_WIN", vec![MAIN_WIN_H, UPPER_WIN_H, WIN_PITCH, WIN_SIZE[0]]),
            ("A380P_WIN_D", vec![MAIN_WIN_D[0], MAIN_WIN_D[1], UPPER_WIN_D[0], UPPER_WIN_D[1]]),
        ];
        let mut bad = Vec::new();
        for (name, v) in want {
            let got = shader_const(src, name);
            if got.len() != v.len() || got.iter().zip(v.iter()).any(|(a, b)| (a - b).abs() > 1e-4) {
                bad.push(format!("{name}: skin380.wgsl {got:?}, dims {v:?}"));
            }
        }
        assert!(bad.is_empty(), "skin380.wgsl's A380 paint and relief are out of step with a380::dims:\n{}", bad.join("\n"));
    }

    #[test]
    fn schemes_are_drawable() {
        for (i, l) in LIVERIES.iter().enumerate() {
            assert_eq!(l.colours[0][3], i as f32, "{}: style", l.name);
            assert!(l.title.chars().count() <= 15 && l.title.chars().all(|c| c == ' ' || crate::aircraft::b747::deck::glyph(c) != 15), "{}: title {:?}", l.name, l.title);
            assert!(image::load_from_memory(l.still).is_ok(), "{}: picture", l.name);
        }
    }

    /// The registrations and the fin's "A380" skin380.wgsl spells (8-bit glyphs, A380_REGS, A380_STR_A380).
    #[test]
    fn shader_strings_spell() {
        let src = include_str!("../../shaders/skin380.wgsl");
        let pack = |s: &str| -> String {
            let g: Vec<u32> = s.chars().map(crate::aircraft::b747::deck::glyph).collect();
            let word = |k: usize| g.iter().skip(k).take(4).enumerate().fold(0u32, |a, (i, v)| a | (v << (8 * i)));
            format!("vec2u(0x{:08X}u, {})", word(0), if g.len() > 4 { format!("0x{:04X}u", word(4)) } else { "0u".into() })
        };
        for s in ["F-WWOW", "OV-ORA", "KS-KEA", "ZZ-WHT", "A380"] {
            assert!(s.chars().all(|c| crate::aircraft::b747::deck::glyph(c) != 15));
            assert!(src.contains(&pack(s)), "skin380.wgsl does not spell {s} as {}", pack(s));
        }
    }
}
