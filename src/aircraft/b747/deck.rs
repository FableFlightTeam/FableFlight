//! The flight deck of the 747-400, laid out from photographs of real ones
//! (JAL, KLM, Martinair, Lufthansa, Cathay and Air China ships on Wikimedia
//! Commons): the two-crew glass cockpit with its six 8-inch displays (PFD and
//! ND for each pilot, the two EICAS screens in the middle), the mode control
//! panel along the glareshield with an EFIS control panel at each end, the
//! three standby instruments, the gear lever, the control columns, the
//! pedestal with three CDUs, the four thrust levers, speedbrake and flap
//! levers, fuel control switches and the radio panels, the overhead panel,
//! side consoles with the tiller and oxygen masks, two observer seats and the
//! circuit breaker panels behind the pilots.
//!
//! Everything is painted Boeing's brown-grey with white legends (drawn in
//! plane.wgsl / deck747.wgsl from the `pat::LEGEND` quads placed here), the
//! knobs a cream plastic, the lining an off-white. What is shown on the
//! displays is drawn in the shader from the instrument readings.
use crate::aircraft::Hotspot;
use super::*;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The floor (body y) and how far the lining sits inside the skin.
pub const FLOOR: f32 = 2.36;
const INSET: f32 = 0.10;
/// The lining's window openings are this much larger than the skin's: the
/// trim round each window. Keep in step with plane.wgsl (`surface`).
pub const TRIM: f32 = 0.03;

// ---------------------------------------------------------------- materials

const fn panel_col() -> Vec3 {
    Vec3::new(0.150, 0.124, 0.098)
}
const PANEL: Mat = mt(mat::PLASTIC, 0.150, 0.124, 0.098).pat(pat::PANEL);
const PANEL_DK: Mat = mt(mat::PLASTIC, 0.105, 0.088, 0.072).pat(pat::PANEL);
const BEZEL: Mat = mt(mat::PLASTIC, 0.135, 0.112, 0.090).pat(pat::PANEL);
const GLARE: Mat = mt(mat::FABRIC, 0.030, 0.028, 0.027).pat(pat::LINING);
const LINER: Mat = mt(mat::PLASTIC, 0.46, 0.43, 0.38).pat(pat::LINING);
const CARPET: Mat = mt(mat::FABRIC, 0.032, 0.034, 0.040).pat(pat::CARPET);
const CREAM: Mat = mt(mat::PLASTIC, 0.60, 0.56, 0.46);
const BTN: Mat = mt(mat::PLASTIC, 0.020, 0.020, 0.022);
const COLUMN: Mat = mt(mat::PLASTIC, 0.048, 0.037, 0.031);
const FRAME: Mat = mt(mat::PLASTIC, 0.05, 0.05, 0.052);
const FLEECE: Mat = mt(mat::FABRIC, 0.36, 0.34, 0.31).pat(pat::FLEECE);
const SEAT_SIDE: Mat = mt(mat::FABRIC, 0.05, 0.05, 0.055).pat(pat::SEAT);
const SEAT_SHELL: Mat = mt(mat::PLASTIC, 0.10, 0.095, 0.09);
const CB_BLACK: Mat = mt(mat::PLASTIC, 0.012, 0.012, 0.013);

/// Legend styles (see deck747.wgsl `legend`).
pub mod style {
    pub const TEXT: u32 = 0;
    pub const TEXT2: u32 = 1;
    pub const BUTTON: u32 = 2;
    pub const BUTTON_AMBER: u32 = 3;
    pub const BUTTON_ON: u32 = 4;
    pub const SCALE: u32 = 5;
    pub const LINES: u32 = 6;
    pub const PLACARD: u32 = 7;
    pub const KEY: u32 = 8;
    pub const RED_PLACARD: u32 = 9;
    pub const BUTTON_LIT: u32 = 10;
    /// Black engraved lettering on a knob or handle (the thrust lever numbers,
    /// FLAP): 11, which only the G650's legends otherwise use (deck747.wgsl).
    pub const ENGRAVED: u32 = 11;
}

/// What the displays show (`mat::DISPLAY` extra); keep in step with deck747.wgsl.
pub mod screen {
    pub const PFD: f32 = 20.0;
    pub const ND: f32 = 21.0;
    pub const EICAS: f32 = 22.0;
    pub const EICAS2: f32 = 23.0;
    pub const CDU: f32 = 24.0;
    pub const CDU_C: f32 = 25.0;
    pub const RADIO: f32 = 26.0;
    pub const MCP_IAS: f32 = 27.0;
    pub const MCP_HDG: f32 = 28.0;
    pub const MCP_VS: f32 = 29.0;
    pub const MCP_ALT: f32 = 30.0;
    pub const XPDR: f32 = 31.0;
    pub const CLOCK: f32 = 32.0;
    pub const EFIS_MINS: f32 = 33.0;
}

// ---------------------------------------------------------------- strings

/// Every string a legend or a display can print, looked up by index. The
/// shader reads them from the aircraft font uniform; index 0 means "made-up text".
pub const STRINGS: &[&str] = &[

    "", "IAS/MACH", "HDG", "ALT", "VERT SPD", "LNAV", "VNAV", "FL CH", "HOLD", "A/T ARM", "F/D", "APP", "LOC", "BANK LIMIT", "CMD", "DISENGAGE",
    "MINS", "BARO", "MAP", "PLN", "VOR", "RANGE", "WXR", "STA", "WPT", "ARPT", "DATA", "POS", "TERR", "FUEL CONTROL", "RUN", "CUTOFF",
    "STAB TRIM", "AUTO", "ALTN", "GEAR", "UP", "DN", "OFF", "AUTOBRAKES", "RTO", "DISARM", "MAX AUTO", "GND PROX", "FLAP", "OVRD", "SOURCE", "IRS",
    "FMC", "NAV", "ON", "ARMED", "EMER LIGHTS", "ENG START", "CON", "NORM", "FLT", "FUEL JETTISON", "NOZZLE", "X FEED", "MAIN", "PUMPS", "CTR", "STAB",
    "HYD", "DEMAND", "ELEC", "GEN CONT", "BUS TIE", "DRIVE DISC", "BATTERY", "STBY POWER", "APU", "EXT PWR", "ALIGN", "ATT", "NACELLE", "WING", "ANTI-ICE", "WINDOW HEAT",
    "WIPER", "LANDING", "OUTBD", "INBD", "RWY TURNOFF", "TAXI", "BEACON", "STROBE", "LOGO", "IND LTS", "TEST", "BRT", "PACKS", "TRIM AIR", "RECIRC", "AFT CARGO",
    "HI FLOW", "OUTFLOW", "CABIN ALT", "LDG ALT", "YAW DAMPER", "UPR", "LWR", "PASS OXYGEN", "SEAT BELTS", "NO SMOKING", "CAPT", "F/O", "PUSH", "TO/GA", "REV", "SPEED BRAKE",
    "FLAPS", "CARGO FIRE", "DISCH", "ARM", "FWD", "AFT", "ENG FIRE", "1", "2", "3", "4", "CHR", "ET", "RESET", "FLOOD", "PANEL",
    "DOME", "STORM", "GLARESHIELD", "INTERPHONE", "VHF L", "VHF C", "VHF R", "HF L", "HF R", "MIC", "PA", "SAT", "AUDIO", "XPDR", "STBY", "TA/RA",
    "TILT", "GAIN", "EVAC", "COMMAND", "PARK BRAKE", "BRAKE SOURCE", "PUSH HEADREST", "PULL", "LOCK OVRD", "NOSE/BODY", "SPD", "THR", "SEL", "V/S", "ALT HOLD", "HDG SEL",
    "VALVE", "FAULT", "IGN", "BLEED", "ISLN", "DUCT", "SMOKE EVAC", "CALL", "ATC", "EICAS", "ENG", "STAT", "ELEC/HYD", "FUEL", "ECS", "DRS",
    "CANC", "RCL", "EFIS", "DSPL", "CTL", "SYS", "CDU", "EIU", "UP 1 5 10 20", "25 30", "DOWN", "EPR", "N1", "EGT", "N2", "FF",
    "OIL P", "OIL T", "OIL Q", "VIB", "TAT", "SAT", "TOTAL FUEL", "GROSS WT", "KGS X 1000", "CAB ALT", "RATE", "GS", "TAS", "MAG", "VOR L", "VOR R",
    "CARPE", "DERBY", "SFO", "OAK", "NM", "SPD", "VNAV PTH", "VNAV SPD", "STD", "MCP SPD", "IN", "HPA", "FPV", "MTRS", "ACT RTE 1 LEGS", "CARPE",
    "2219.0Z", "35.0NM", "TFC", "PACK 2 OFF", "APU RUNNING", "DUCT PRESS", "MASTER", "WARNING", "CAUTION", "RA", "DH", "WINDSHEAR", "CMD L", "CMD C", "CMD R", "DISC",
    "TO", "CRZ", "CLB", "REF", "PROG", "EXEC", "INIT", "MENU", "LEGS", "DEP ARR", "FIX", "NAV RAD", "PREV PAGE", "NEXT PAGE", "CLR", "DEL",
    "25", "30",
    // (The 747's EICAS memo; the knobs' engraved legends use the ones above.)
    "PARK BRAKE SET",
    // The Hornet's cockpit (fa18/pit.rs, pit18.wgsl).
    "DANGER", "FIRE", "MASTER CAUTION", "EXTGH", "A/A", "A/G", "MASTER ARM", "EMERG JETT", "APU FIRE", "IR COOL", "HMD", "SPIN", "NIGHT", "CONT", "5", "6", "7", "8", "9", "0", "ENT", "I/P", "ADF", "VOL", "COMM 1", "COMM 2", "EMCON", "A/P", "IFF", "TCN", "ILS", "D/L", "BCN", "ON/OFF", "DAY", "BLK LVL", "W/B", "BAL", "AOA", "INS", "LOCK", "SHOOT", "MODE", "QTY", "ZONE", "INT", "CRS", "ECM", "LDG GEAR", "NOSE", "LEFT", "RIGHT", "HALF", "FULL", "EXT LT", "FCS", "COMM", "INTR LT", "SNSR", "KY-58", "DEFOG", "IDLE", "MIL", "MAX", "CANOPY", "EJECTION SEAT", "UPPER", "RWS", "TWS", "STT", "RSET", "SIL", "AZ", "EL", "OPR", "ADI", "HSI", "SA", "STORES", "SUPT", "BIT", "FPAS", "CHKLST", "UFC", "TAC", "WYPT", "SEQ1", "SCL", "DCLTR", "MK-82", "AIM-9X", "AIM-120", "GUN", "PRGM", "T/R", "RCV", "X", "Y", "71X", "M", "RPM", "TEMP", "NOZ", "OIL", "BINGO", "T", "I", "L", "R", "G", "N", "E", "S", "W", "DIST", "RNG", "40",
    // (the Hornet's vertical consoles, caution lights and master arm panel)
    "JETT", "LAUNCH BAR", "HOOK", "EMERG", "PARK", "WING FOLD", "CK SEAT", "APU ACC", "BATT SW", "FCS HOT", "GEN TIE", "FUEL LO", "FCES", "GND PWR",
    "READY", "SAFE", "GO", "NO GO", "L BLEED", "R BLEED", "REC", "XMIT", "L BAR", "CW", "AI", "SAM", "AAA", "DISP", "RCDR ON", "ASPJ ON", "ORIDE",
    // The Blackbird's cockpits (sr71/pit.rs).
    "TEB", "OXY", "UHF", "TACAN", "LIGHTS", "DEF", "SAS", "AUTOPILOT", "SPIKE", "FWD BYPASS", "AFT BYPASS", "L UNSTART", "R UNSTART", "CIT", "FUEL LOW", "CG", "PITOT HEAT", "OIL PRESS", "SENSOR", "VIEWSIGHT", "RADAR", "MAP PROJ",
    // Concorde's flight deck (concorde/pit.rs).
    "MACH HOLD", "IAS HOLD", "IAS ACQ", "AUTOTHROTTLE", "TRK HDG", "BACK BEAM", "VOR LOC", "HDG HOLD", "TURB", "PITCH HOLD", "AUTOLAND", "MAX CLIMB", "GLIDE", "MAX CRUISE", "VERT SPEED", "ALT ACQ",
    "SPEED SELECT", "ALTITUDE SELECT", "AT1", "AT2", "FD1", "FD2", "AP1", "AP2", "AUTO LAND", "VISOR", "5°", "VISOR/NOSE", "AREA", "REHEAT", "YAW TRIM", "ROLL TRIM", "PITCH TRIM", "DME", "FEET", "THROT", "CG %", "ICOVOL", "STBY NOSE", "STBY GEAR", "TO MON", "BRAKES", "PARK BRAKE", "TCAS", "N1", "N2", "MACH",
    // The Phantom's cockpit (f4/pit.rs, f4/controls.rs).
    "APQ-120", "ARI", "CAGE", "CANOPY JETTISON", "DE-ICE", "EMER BRAKE", "ENGINE MASTER", "ENG OIL PRESS", "EXT STORES", "HOOK", "INCREASE", "JETT", "LI", "OUT", "OUT AND DOWN", "OVRHT", "PEDAL ADJUST", "PRIM", "RETICLE", "RI", "SCALE", "SLATS",
    "ALT AUTO", "FIXED PROP", "THR PROP MIX", "COWL FLAPS", "SPARE", "SUCTION", "BOTH", "MIXTURE", "THROTTLE", "IGNITION", "BOOST", "BAT", "FUEL PUMP", "PITOT HT",
    // The Blackbird's pilot panel, consoles and dial faces after its cockpit pass (sr71/pit/front.rs, plane.wgsl `sr71_gauge`).
    "ACCEL", "AFT TRANS", "AIR REFUEL", "ALT STEER", "ATT REF", "AUTO NAV", "BRG SEL", "CHUTE", "CMPTR", "DECR", "DISPLAY MODE", "DRAG",
    "EMER BRAKE", "EXH GAS TEMP", "FUEL DUMP", "FUEL QTY SEL", "FWD TRANS", "HDG HOLD", "INCR", "INC FRICTION", "INLET AFT BYP",
    "JETTISON PUSH", "KEAS", "KEAS HOLD", "LIMIT", "LIQ N2", "MACH HOLD", "MAN FUEL", "MAX A/B", "MKR", "NWS", "PITCH ROLL", "READY", "REFRIG",
    "RESTART", "RSO BAILOUT", "RSO EJECTED", "SPIKE HYD", "STAB AUG", "SURF", "SURF HYD", "SURF LIMIT", "TANK PRESS", "TEMP IND SEL",
    "TRIM POWER", "W/S DEICE", "YAW", "MACH", "CLIMB", "DIVE", "EAS-KNOTS", "ALTITUDE-FT", "PSIA", "INCHES AFT", "G UNITS", "% MAC", "LITERS",
    "°F", "ANGLE OF ATTACK", "COMP INLET", "KNOTS IAS", "CIP",
    // The G650's flight deck (g650/deck.rs).
    "10", "20", "39", "A/T", "ACRT", "AFT CABIN", "AIL", "ALTITUDE", "ALTN GEAR", "ANTI-ICE HTR", "AP", "APPR", "APU CONTROL", "BATT", "BC",
    "BLEED AIR", "BRAKE PRESS", "CABIN", "CABIN ALT FT", "CABIN PRESS CTL", "CAS", "CHART", "CHECK LDG GEAR", "CKLST", "COCKPIT", "COCKPIT LIGHTS",
    "CONT IGN", "CRS 1", "CRS 2", "DIR", "DN LOCK REL", "DSPL BRT", "ELEC POWER CTL", "EMER", "EMERGENCY POWER", "ENGINE START", "EXT",
    "EXTERIOR LIGHTS", "FIRE DETECTION", "FIRE EXT", "FLCH", "FLT CTRL RESET", "FMS", "FPLN", "FUEL RETURN", "FUEL SYSTEM", "GND SPLR ORIDE",
    "GULFSTREAM", "HEADING", "HONEYWELL", "HORN SILENCE", "HYDRAULIC", "INFO", "INTERTANK", "IRS 1", "IRS 2", "IRS 3", "IRS MODE SELECT", "L ALT",
    "L COWL", "L ENG", "L LDG", "L MAIN", "L VOLTS", "L WING", "LDG GEAR DUMP", "LIGHTING", "LOW BANK", "MAIN BATTERIES", "MAIN EMER BATT",
    "MASTERS", "MFD DSPL SWITCH", "QX-GLF", "NEXT", "OXYGEN", "PARK EMER BRAKE", "PASS WARN", "PEDAL STEERING", "PERF", "PFD", "PITCH", "PLAN",
    "PREV", "PULL TO DEPLOY", "PUSH STD", "R ALT", "R COWL", "R ENG", "R LDG", "R MAIN", "R VOLTS", "R WING", "RAAS INHB", "RADIO",
    "RAM AIR TURBINE", "RAT", "RECOG", "REMOTE FUELING", "RET", "RUD", "SEAT BELT", "SELCAL ABCD", "SMC 1", "SMC 2", "SOUND OFF", "SPEED", "STANDBY",
    "START", "STOP", "SYN", "SYNC", "SYSTEM TEST", "TAIL", "TEMP CONTROL", "TRAF", "TRIM", "VIDEO", "VS", "VS/FPA", "VSD", "WSHLD HEAT", "WX",
    "XFLOW", "YD",
    // The G650's displays (deck650.wgsl).
    "ROLL", "PTCH", "ASEL", "AP1", "VOR1", "LOC1", "ITT", "OIL TEMP", "HYD PRESS", "FUEL QTY", "TOTAL", "LB", "AIRCRAFT CONFIG", "GEAR NOT DOWN", "L-R", "OIL PRESS LOW", "GEN OFF", "FUEL LEVEL LOW", "SPEEDBRAKE EXT", "MAIN BATT DISCH", "PARKING BRAKE", "REV DEPLOYED", "PITCH TRIM", "ROLL TRIM", "RUDDER TRIM", "NU", "ND", "SPD BRK", "FLIGHT CONTROLS", "FCC 1", "FCC 2", "NAV 1", "PROGRESS", "ACTIVE FLT PLAN", "SVS", "FL", "---",
    // The G650's overhead, circuit breakers and MCDU keys: their real legends (g650/deck.rs).
    "A", "B", "C", "D", "F", "H", "J", "K", "O", "P", "Q", "U", "V", "Z", "SP", "/", ".", "+/-", "NO SMOKE", "OVHD PNL", "PED PNL", "MASTER CONTROL",
    "CB PANELS", "OVHD FLOOD", "ANTI ICE HTR", "WINDSHIELD HEAT", "EVS WSHLD HT", "CABIN WDO HT", "PROBE 1", "PROBE 2", "PROBE 3", "PROBE 4", "LF/RS",
    "RF/LS", "CRANK", "CONTROL", "PTU", "OFF/ARM", "AUX PUMP", "VOLTS/AMPS", "ELECTRICAL", "POWER CONTROL", "L BUS TIE", "R BUS TIE", "APU GEN",
    "L GEN", "GND SVC BUS", "R GEN", "FLT CTRL", "BATTERIES", "EBHA", "UPS", "GEN", "ANTI ICE", "L TANK", "R TANK", "INTER TANK", "X FLOW",
    "OFF/AUTO", "SHUTOFF", "CABIN/GALLEY", "60 HZ", "CABIN PRESSURE", "MAN", "FLIGHT", "DFRN PRESS", "RC", "FPM X 1000", "FWD CABIN", "COLD", "HOT",
    "ISOLATION", "L PACK", "RAM AIR", "R PACK", "AUTO TEMP", "SELECT", "TEMP DISPLAY", "ICE DET", "SMOKE DET", "ANN LIGHTS", "DOOR OPEN",
    "DOOR SAFETY", "FDR/CMC EVENT", "VALVES", "FIRE TEST", "LOOP A", "LOOP B", "FAULT TEST", "MFD DISPLAY", "SWITCHING", "PILOT", "COPILOT",
    "DISPLAY SYSTEM", "ICE", "PULSE", "WING TIP", "WHL WELL", "CLOCK 1", "MAGNETOMETER 1", "AHRS 1", "MAU 3B PRI", "MAU 3A PRI", "MAU 2B SEC",
    "MAU 2A SEC", "MAU 1B SEC", "MAU 1A PRI", "HUD FAN/VIDEO", "AMP", "HUD PWR 1", "DU 1", "DU 2", "DU 4 SEC", "ADS STBY CH 3B", "ADS STBY CH 4B",
    "ADS 3 CH 3A", "ADS 3 CH 4A", "MCDU 1", "CMC SHUTDOWN", "PWR", "FLT GUID PNL 1", "MAU 1 TONE GEN", "L MAIN PUMP", "L FADEC CH A", "R FADEC CH A",
    "DOOR CTRL/WARN", "AP PITCH SERVO", "AP ROLL SERVO 1", "L/R IGN 1", "L/R START A", "L HPSOV", "FIRE EXT SHOT 1", "LDG GEAR CTRL 1",
    "INBD BRAKE CTRL", "APU DOOR", "APU CTRL 1", "APU PWR 1", "APU FIRE EXT", "L GCU PWR", "ATC 1", "NAV RCVR 1", "VHF COMM 1", "L SSPC CH 1",
    "R SSPC CH 1", "TRU CTRL 1", "CLOCK 2", "MAGNETOMETER 2", "AHRS 2", "MAU 3B SEC", "MAU 3A SEC", "MAU 2B PRI", "MAU 2A PRI", "MAU 1B PRI",
    "MAU 1A SEC", "HUD PWR 2", "DU 4 PRI", "DU 3", "ADS 2 CH 2B", "ADS 2 CH 1B", "ADS 1 CH 2A", "ADS 1 CH 1A", "MCDU 3", "FLT GUID PNL 2",
    "MAU 2 TONE GEN", "R MAIN PUMP", "L FADEC CH B", "R FADEC CH B", "AP ROLL SERVO 2", "L/R IGN 2", "L/R START B", "R HPSOV", "THROT QUAD",
    "FIRE EXT SHOT 2", "LDG GEAR IND", "LDG GEAR CTRL 2", "OUTBD BRAKE", "CTRL", "APU CTRL 2", "APU PWR 2", "R GCU PWR", "ATC 2", "NAV RCVR 2",
    "VHF COMM 2", "L SSPC CH 2", "R SSPC CH 2", "BATT BUS CONT", "TRU CTRL 2", "COPILOT ACP", "OBSERVER ACP", "FLT INSTRUMENTS", "FLT CTRL/LDG",
    "ENG SYS/FUEL", "COM/NAV",
    // (the G650 cockpit pass: the autobrake selector, the engine strip's EPR/TGT/LP/HP)
    "LOW", "MED", "HIGH", "TGT", "LP", "HP",
    // The A350's flight deck and displays (a350/deck.rs, deck350.wgsl).
    "1/2", "100", "1000", "160", "2 LIFE VESTS", "320", "640", "80", "A/BRK", "A/THR", "A350", "AC ESS FEED", "ADIRS", "AGENT", "AIR", "AIR DATA",
    "ALL", "ANN LT", "ANTI SKID", "AP2", "APU BLEED", "ARC", "ATC MSG", "AVAIL", "AVNCS", "BAT 1", "BAT 2", "BAT EMER 1", "BAT EMER 2", "BOTH 1",
    "BOTH 2", "BRAKE", "BRAKING", "BRK FAN", "BULK", "C/B", "CAB", "CABIN ALT MODE", "CABIN ALT TRGT", "CABIN PRESS", "CALLS", "CAPT OIS",
    "CARGO AIR COND", "CARGO SMOKE", "CAUT", "CHECK", "CHRONO", "CKPT", "CKPT DOOR", "CKPT EQPT POWER", "CKPT LT", "CL", "COMMERCIAL", "COND",
    "CONSOLE LT", "CREW SUPPLY", "CSTR", "CTR TK L", "CTR TK R", "CVR", "CVR TEST", "DC ESS FEED", "DISPLAY CYCLE", "DITCHING", "DOOR", "EFB",
    "ELEC AC", "ELEC DC", "ELEC PUMPS", "EMER DES", "EMER EXIT LT", "ENG 1", "ENG 1   ENG 2", "ENG 1 BLEED", "ENG 1 X FEED", "ENG 2", "ENG 2 BLEED",
    "ENG 2 X FEED", "ERASE", "ESCAPE ROPE", "EXT 1", "EXT 2", "F/CTL", "F/O OIS", "FD", "FD2", "FLOW", "FLX MCT", "FOOT VENT", "FULL TO ADJUST",
    "GALLEY", "GEN 1", "GEN 2", "GREEN", "HDG V/S", "HF1", "HF2", "HORN SHUT OFF", "HOT AIR", "IFE", "IGN START", "INT LT", "IR 1", "IR 2", "IR 3",
    "JETTISON", "L TK MAIN", "L TK STBY", "L/G", "L/G GRVTY EXTN", "LAND", "LAT VENT", "LAVATORY", "LIMIT SPD", "LOUDSPEAKER", "LS", "MAILBOX",
    "MAINTENANCE", "MAP LT", "MASTER SW", "MECH", "METRIC", "MFD", "MORE", "NDB", "NO MOBILE", "NOSE DN", "NOSE UP", "OIS", "ON CENTER",
    "OVHD INTEG LT", "PACK 1", "PACK 2", "PARK BRK", "PAX SYS", "PEDALS", "PEDALS LT", "PRESS", "PRIM 1", "PRIM 2", "PRIM 3", "PRIORITY", "PTT",
    "PULL QNH", "R TK MAIN", "R TK STBY", "RAIN RPLNT", "RCDR", "RCDR GND CTL", "RUD TRIM", "RWY COND", "RWY TURN OFF", "SEC 1",
    "SEC 2", "SEC 3", "SIDESTICK", "SIGNS", "SPD MACH", "STS", "SUPPLY", "SURV", "T.O CONFIG", "TCAS", "TEL", "TOGA", "TRK FPA", "TRUE MAG", "VHF1",
    "VHF2", "VHF3", "VIEW OPPOSITE", "VOR 1", "VOR 2", "VORD", "VV", "WARN", "WHEEL", "X BLEED", "XFR", "XWB", "YELLOW", "ZOOM", "121.500",
    "121.700", "TURN", "1FD2", "ACTIVE", "AIRPORT INFO", "ALT*", "CLEAR INFO", "ENG 1+2 FAIL", "FMS 1", "FMS 2", "FOB", "FUEL LO LEVEL", "G/S", "IAS", "KG",
    "LDG LT", "POSITION", "POS MONITOR", "QNH", "RETURN", "SEC INDEX", "SPEED BRK", "STALL", "THR CLB", "UTC", "-----",
    "SRS", "RWY", "LAND3", "SINGLE", "1+F", "%", "°C", "CRUISE", "N3", "KG/H", "PSI", "F.USED", "DELTA P", "FT", "BRAKES", "ISA",
    "GW", "GWCG", "ELEV",
    // The C-130H's flight deck (c130/deck.rs) and its dials (plane.wgsl `gauge`, ids 40 and up).
    "50", "100", "AILERON TRIM", "BOOST PUMP", "CONDITION", "CROSSFEED", "DUMP", "ELEV TAB", "ENGAGE", "EXIT", "EXTEND",
    "FIRE EMERGENCY", "FLASH OVHT", "GTC", "LANDING LIGHTS", "LIGHT", "LOCK RELEASE", "MOTOR", "NACELLE OVHT", "NOSE DOWN",
    "NOSE UP", "PERCENT", "POWER", "SET ALTITUDE", "SYNCHROPHASE", "TD VALVE", "TAKEOFF", "FLIGHT IDLE", "GROUND IDLE",
    "MAX REVERSE", "GROUND STOP", "FEATHER", "KNOTS", "TORQUE", "IN LB X 1000", "TIT", "FUEL FLOW", "PPH X 1000", "PSI",
    "GEARBOX OIL", "OIL QTY", "GALS", "COOLER FLAP", "RADIO ALT", "FT X 100", "UTILITY", "BOOSTER", "AUXILIARY", "BRAKES",
    "RUDDER BOOST", "PSI X 1000", "RUDDER TAB", "LBS X 1000", "RAMP/DOOR", "OPEN", "CLOSE",
    // The Raptor's cockpit and its displays (f22/pit.rs, pit18.wgsl `display22`).
    "JETT", "MARK", "COM1", "COM2", "STPT", "OTHR", "HUD", "CANOPY JETT", "AB", "TSD", "SMS", "ASD", "DSD", "FTIT", "THRUST", "CHAFF", "FLARE", "SFG", "KCAS", "ICAWS", "BULL",
    // The B-2's engine start panel and weapons panel (b2/pit.rs).
    "ENG 3", "ENG 4", "WEAPONS", "BAY DOORS",
    // The A380's flight deck (a380/deck.rs) and its displays (deck380.wgsl).
    "DSPL CTL", "OIT", "MFD", "TABLE", "BODY ACCU", "AUTO BRK", "BTV", "LO", "HI", "A-SKID", "UTC", "RST", "LOUD SPKR", "MASK", "MACH", "TRK", "FPA",
    "SPD MACH", "HDG V/S", "METER", "TRUE", "AP2", "A/THR", "1000", "LS", "VV", "ND MODE", "CSTR", "VORD", "NDB", "WARN", "CAUT", "LAND", "<",
    "PRIORITY", "FLX MCT", "TOGA", "MASTER 1", "MASTER 2", "MASTER 3", "MASTER 4", "1/2", "PRESS", "EL/AC", "EL/DC", "WHEEL", "F/CTL", "C/B",
    "CRUISE", "DOOR", "STS", "ALL", "EMER CANC", "TO CONFIG", "ECAM", "VHF 1", "VHF 2", "VHF 3", "HF 1", "HF 2", "SQWK", "TEL", "RMP", "RUD TRIM",
    "PARK BRK", "SURV", "COCKPIT DOOR", "UNLOCK", "PRINTER", "SD", "MAILBOX", "KCCU", "AGENT", "RAIN RPLNT", "EMER EXIT LT", "NAV LOGO",
    "RWY TURN OFF", "LAND L", "LAND R", "CALLS", "MECH", "MID", "MASTER SW", "SIGNS", "INT LT", "OVHD INTEG LT", "ICE IND", "STBY COMPASS", "ANN LT",
    "CREW SUPPLY", "PASSENGER", "MASK MAN ON", "ENG 1", "ENG 2", "ENG 3", "ENG 4", "MAN START 1", "MAN START 2", "MAN START 3", "MAN START 4",
    "CARGO SMOKE", "BULK", "RCDR EVAC", "GND CTL", "AIR", "PACK 1", "HOT AIR 1", "APU BLEED", "HOT AIR 2", "PACK 2", "ENG 1 BLEED", "ENG 2 BLEED",
    "X BLEED", "ENG 3 BLEED", "ENG 4 BLEED", "VENTILATION", "AVNCS", "CAB FANS", "EMER ELEC PWR", "EMER GEN", "GEN 1 LINE", "MAN ON", "BAT 1",
    "ESS BAT", "APU BAT", "BAT 2", "EXT 1", "EXT 2", "EXT 3", "EXT 4", "GEN 1", "GEN 2", "APU GEN A", "APU GEN B", "GEN 3", "GEN 4", "ACTIVE",
    "ENG MAN START", "FLT CTL", "PRIM 1", "PRIM 2", "PRIM 3", "SEC 1", "SEC 2", "SEC 3", "ELAC", "FEED 1", "FEED 2", "FEED 3", "FEED 4", "OUTR TK",
    "MID TK", "INR TK", "TRIM TK", "X FEED 1", "X FEED 2", "X FEED 3", "X FEED 4", "ADIRS", "IR 1", "IR 3", "IR 2", "ADR 1", "ADR 3", "ADR 2",
    "GREEN", "ENG 1A", "ENG 1B", "ENG 2A", "ENG 2B", "YELLOW", "ENG 3A", "ENG 3B", "ENG 4A", "ENG 4B", "LDG ELEV", "MAN V/S", "MAINT", "BLUE SERV",
    "IGN START", "STEERING", "FLOOD LT", "CONSOLE", "PACK",
    "1+F", "1 FD 2", "ALL ENG FAIL", "ALT*", "CONFIG", "DELTA P", "FOB", "FUEL LO LVL", "F-PLN", "G/S", "KG", "LDG LT", "L/G", "N3", "QNH", "SPEED BRK",
    "UNLK", "----", "FD",
    // (the 747's CDU keys, the lights over its EICAS and the yoke's checklist)
    "ALTN FLAPS", "GEAR OVRD", "FAIL", "MSG", "OFST", "SET", "CLOSED",
];

/// Index of a string in `STRINGS` (panics if it is missing: a typo in the layout).
pub fn sid(s: &str) -> u32 {
    STRINGS.iter().skip(1).position(|x| *x == s).map(|i| i as u32 + 1).unwrap_or_else(|| panic!("no legend string {s:?}"))
}

/// Stroke-font glyph index for a character (see `stroke_font::STARTS`).
pub fn glyph(c: char) -> u32 {
    match c {
        '0'..='9' => c as u32 - '0' as u32,
        'N' => 10,
        'E' => 11,
        'S' => 12,
        'W' => 13,
        '.' => 14,
        ' ' => 15,
        _ => {
            const REST: &str = "ABCDFGHIJKLMOPQRTUVXYZ/-+:°<>()[]*'#%";
            REST.chars().position(|x| x == c).map(|i| 16 + i as u32).unwrap_or(15)
        }
    }
}

/// Fifteen glyph indices and the length, packed into a WGSL vec4u.
pub fn packed_string(s: &str) -> [u32; 4] {
    let mut bytes = [15; 16];
    for (i, c) in s.chars().take(15).enumerate() {
        bytes[i] = glyph(c) as u8;
    }
    bytes[15] = s.chars().count().min(15) as u8;
    std::array::from_fn(|i| u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap()))
}

pub fn strings_wgsl() -> String {
    let mut out = format!("const STRING_COUNT: u32 = {}u;\n", STRINGS.len());
    // Names for the ones the displays print (the first of any repeats).
    let mut seen = std::collections::HashSet::new();
    for (k, s) in STRINGS.iter().enumerate().skip(1) {
        // ('%' and '°' spelt out: "%" and "°C" would clash with "/" and "_C")
        let name: String = s.chars().map(|c| match c {
            '%' => "PCT".to_string(),
            '°' => "DEG".to_string(),
            c if c.is_ascii_alphanumeric() => c.to_string(),
            _ => "_".to_string(),
        }).collect();
        if seen.insert(name.clone()) {
            out += &format!("const S_{name}: u32 = {k}u;\n");
        }
    }
    // (the H145's display texts, packed in place: deck145.wgsl `t5`)
    out += &crate::aircraft::h145::cockpit::text_wgsl();
    // (and the Huey's engraved words and dials': deckuh1.wgsl)
    out += &crate::aircraft::uh1::cockpit::text_wgsl();
    out
}

pub(crate) fn legend_mat(style: u32, s: u32, col: Vec3) -> Mat {
    mt(mat::PLASTIC, col.x, col.y, col.z).pat(pat::LEGEND).x((style + 16 * s) as f32)
}

// ---------------------------------------------------------------- shell geometry

/// The lining's section at station z.
fn lsec(z: f32) -> Sec {
    let mut s = sec(z);
    s.w -= INSET;
    s.top -= INSET;
    s.bot += INSET;
    s
}
/// Where a ray from (0, 0.3) at angle `th` from the vertical (toward +x) meets a section.
fn ray_pt(s: &Sec, th: f32) -> Vec2 {
    let dir = Vec2::new(th.sin(), th.cos());
    let o = Vec2::new(0.0, 0.3);
    let f = |p: Vec2| {
        let up = p.y > s.mid;
        let n = if up { s.nt } else { s.nb };
        let h = if up { s.top - s.mid } else { s.mid - s.bot };
        (p.x / s.w).abs().powf(n) + ((p.y - s.mid) / h).abs().powf(n)
    };
    let (mut a, mut b) = (0.0f32, 6.0f32);
    for _ in 0..40 {
        let m = (a + b) * 0.5;
        if f(o + dir * m) < 1.0 { a = m } else { b = m }
    }
    o + dir * ((a + b) * 0.5)
}
/// Half width of the lining at station z, height y.
pub fn lin_x(z: f32, y: f32) -> f32 {
    shell_x(z, y, true)
}
/// Height of the lining overhead at station z, lateral position x.
pub fn lin_top(z: f32, x: f32) -> f32 {
    let s = lsec(z);
    let x = x.abs().min(s.w * 0.999);
    let (mut a, mut c) = (0.0f32, FRAC_PI_2);
    for _ in 0..30 {
        let m = (a + c) * 0.5;
        if sec_pt(&s, m).x < x { a = m } else { c = m }
    }
    sec_pt(&s, (a + c) * 0.5).y
}
/// Clamp a point to stay `gap` inside the lining (at its own station).
fn inside(p: Vec3, gap: f32) -> Vec3 {
    let y = p.y.min(lin_top(p.z, p.x) - gap);
    let hx = (lin_x(p.z, y) - gap).max(0.0);
    Vec3::new(p.x.clamp(-hx, hx), y, p.z)
}

/// The lining's distance to its window cut-outs: measured on the skin
/// radially outside it, less the trim (as plane.wgsl does).
pub fn lining_window(q: Vec3) -> f32 {
    let r = Vec2::new(q.x, q.y - 0.3).normalize_or_zero();
    window(q + Vec3::new(r.x, r.y, 0.0) * INSET) - TRIM
}

/// The station where the skin (or the lining) at height y is x wide, on the nose.
fn station_at(x: f32, y: f32, lining: bool) -> f32 {
    let (mut a, mut b) = (bz(3.0), bz(6.0));
    for _ in 0..32 {
        let m = (a + b) * 0.5;
        let s = if lining { lsec(m) } else { sec(m) };
        let w = if y >= s.top { 0.0 } else {
            let (mut p, mut q) = (0.0f32, PI);
            for _ in 0..24 {
                let t = (p + q) * 0.5;
                if sec_pt(&s, t).y > y { p = t } else { q = t }
            }
            sec_pt(&s, (p + q) * 0.5).x
        };
        if w < x { a = m } else { b = m }
    }
    (a + b) * 0.5
}
/// Window k's opening as points on the skin: marched out from a point inside
/// it along rays in (distance from the nose, angle round the section scaled
/// to metres) to where `win_k` changes sign. The windows are convex.
fn window_ring(k: usize) -> Vec<Vec3> {
    let c = if k == 0 {
        let y = (WSHIELD[0][1] + WSHIELD[3][1]) * 0.5;
        Vec3::new(0.45, y, station_at(0.45, y, false))
    } else {
        let w = WIN[k];
        let (d, y) = ((w[0][0] + w[1][0] + w[2][0] + w[3][0]) * 0.25, (w[0][1] + w[2][1]) * 0.5);
        let z = bz(d);
        Vec3::new(shell_x(z, y, false), y, z)
    };
    let (d0, a0) = (c.z + ZN, polar(c));
    let f = |t: f32, dir: Vec2| win_k(k, shell_pt(bz(d0 + t * dir.x), a0 + t * dir.y / 3.4, false));
    (0..720)
        .map(|i| {
            let phi = i as f32 / 720.0 * TAU;
            let dir = Vec2::new(phi.cos(), phi.sin());
            let mut t = 0.0;
            while f(t + 0.005, dir) < 0.0 && t < 2.0 {
                t += 0.005;
            }
            let (mut lo, mut hi) = (t, t + 0.005);
            for _ in 0..24 {
                let m = (lo + hi) * 0.5;
                if f(m, dir) < 0.0 { lo = m } else { hi = m }
            }
            let t = (lo + hi) * 0.5;
            shell_pt(bz(d0 + t * dir.x), a0 + t * dir.y / 3.4, false)
        })
        .collect()
}
/// Half width of the skin (or the lining) at station z, height y.
fn shell_x(z: f32, y: f32, lining: bool) -> f32 {
    let s = if lining { lsec(z) } else { sec(z) };
    if y >= s.top {
        return 0.0;
    }
    let (mut a, mut c) = (0.0f32, PI);
    for _ in 0..30 {
        let m = (a + c) * 0.5;
        if sec_pt(&s, m).y > y { a = m } else { c = m }
    }
    sec_pt(&s, (a + c) * 0.5).x
}

// ---------------------------------------------------------------- a panel face and what sits on it

/// A flat face: origin, right and up axes; it faces `ax × ay` (toward the crew).
#[derive(Clone, Copy)]
pub(crate) struct Face {
    pub(crate) o: Vec3,
    pub(crate) ax: Vec3,
    pub(crate) ay: Vec3,
}
impl Face {
    pub(crate) fn new(o: Vec3, ax: Vec3, ay: Vec3) -> Face {
        let ax = ax.normalize();
        let ay = (ay - ax * ay.dot(ax)).normalize();
        Face { o, ax, ay }
    }
    pub(crate) fn n(&self) -> Vec3 {
        self.ax.cross(self.ay).normalize()
    }
    pub(crate) fn at(&self, u: f32, v: f32) -> Vec3 {
        self.o + self.ax * u + self.ay * v
    }
    pub(crate) fn at_h(&self, u: f32, v: f32, h: f32) -> Vec3 {
        self.at(u, v) + self.n() * h
    }
    pub(crate) fn rot(&self) -> Quat {
        Quat::from_mat3(&Mat3::from_cols(self.ax, self.ay, self.n()))
    }
    /// The same face moved to (u, v), raised by h.
    pub(crate) fn sub(&self, u: f32, v: f32, h: f32) -> Face {
        Face { o: self.at_h(u, v, h), ..*self }
    }
}

/// Quad with uv in units of its half height (u ±hx/hy, v ±1), carrying its aspect in `wear`.
pub(crate) fn rect(m: &mut Mesh, mm: &Mat, c: Vec3, ax: Vec3, ay: Vec3, hx: f32, hy: f32) {
    let n = ax.cross(ay).normalize();
    // A legend's made-up text is seeded by where it is (the fraction of its code).
    let mut mm = *mm;
    if mm.pat == pat::LEGEND {
        mm.extra = mm.extra.floor() + 0.05 + 0.9 * hash(c.x * 17.3 + c.y * 31.1 + c.z * 7.7);
    }
    let mm = &mm;
    let asp = hx / hy;
    let base = m.v.len() as u32;
    for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.push(c + ax * (u * hx) + ay * (v * hy), n, [u * asp, v], mm, asp);
    }
    m.i.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}
/// Quad with uv the local frame scaled to [-1, 1] (displays).
pub(crate) fn screen_quad(m: &mut Mesh, mm: &Mat, c: Vec3, ax: Vec3, ay: Vec3, hx: f32, hy: f32) {
    let n = ax.cross(ay).normalize();
    let base = m.v.len() as u32;
    for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.push(c + ax * (u * hx) + ay * (v * hy), n, [u, v], mm, 0.0);
    }
    m.i.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A printed legend on a face, centred at (u, v): `hw` x `hh` half size.
fn label(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, st: u32, s: u32) {
    let col = panel_col();
    rect(m, &legend_mat(st, s, col), f.at_h(u, v, 0.0004), f.ax, f.ay, hw, hh);
}
fn label_c(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, st: u32, s: u32, col: Vec3) {
    rect(m, &legend_mat(st, s, col), f.at_h(u, v, 0.0004), f.ax, f.ay, hw, hh);
}
/// A word's worth of legend sized for its text (glyph height `h`).
fn word(m: &mut Mesh, f: &Face, u: f32, v: f32, h: f32, s: &str) {
    let n = s.chars().count().max(1) as f32;
    let hw = (n * 1.45 - 0.45) * h * 0.25 + h * 0.3;
    label(m, f, u, v, hw, h * 0.72, style::TEXT, sid(s));
}

/// A Dzus fastener: the quarter-turn stud every Boeing panel is held in by.
fn dzus(m: &mut Mesh, f: &Face, u: f32, v: f32, seed: f32) {
    let c = f.at(u, v);
    m.lathe(&mt(mat::PLASTIC, 0.12, 0.10, 0.085), c, f.n(), &[[0.0042, 0.0], [0.0042, 0.0008], [0.0034, 0.0016], [0.0, 0.0018]], 10, true);
    m.rbox(&BTN, c + f.n() * 0.0017, Vec3::new(0.0032, 0.0005, 0.0003), 0.0002, f.rot() * Quat::from_rotation_z(hash(seed) * PI));
}
/// A panel plate standing proud of its face with a fastener at each corner.
fn plate(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let (cu, cv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    let (hu, hv) = ((u1 - u0) * 0.5 - 0.0008, (v1 - v0) * 0.5 - 0.0008);
    m.rbox(&PANEL, f.at_h(cu, cv, 0.0015), Vec3::new(hu, hv, 0.0028), 0.0012, f.rot());
    let g = f.sub(0.0, 0.0, 0.0043);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        dzus(m, &g, cu + du * (hu - 0.007), cv + dv * (hv - 0.0065), seed + k as f32);
    }
}

/// A Boeing rotary knob: cream skirt and grip with a pointer line, a scale round it.
fn knob(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, seed: f32, scale: bool) {
    knob_grip(m, f, u, v, r, seed);
    if scale {
        knob_scale(m, f, u, v, r, seed);
    }
}
/// A knob's grip and pointer (a piece of its own where the knob turns).
fn knob_grip(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, seed: f32) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&CREAM, c, n, &[[r * 1.25, 0.0], [r * 1.25, r * 0.25], [r * 1.05, r * 0.4], [r * 0.95, r * 0.45], [r * 0.95, r * 1.3], [r * 0.85, r * 1.4], [0.0, r * 1.42]], 14, false);
    // The pointer: a dark line across the top of the grip.
    let a = (hash(seed) - 0.5) * 2.4;
    let rot = f.rot() * Quat::from_rotation_z(a);
    m.rbox(&BTN, c + n * (r * 1.42), Vec3::new(r * 0.12, r * 0.8, 0.0004), 0.0002, rot);
}
/// The scale printed round a knob.
fn knob_scale(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, seed: f32) {
    let col = panel_col();
    rect(m, &legend_mat(style::SCALE, (hash(seed + 3.0) * 9.0) as u32, col), f.at(u, v) + f.n() * 0.0004, f.ax, f.ay, r * 2.6, r * 2.6);
}
/// Bat-handle toggle switch.
fn toggle(m: &mut Mesh, f: &Face, u: f32, v: f32, up: bool) {
    let c = f.at(u, v);
    let n = f.n();
    m.lathe(&CHROME, c, n, &[[0.0055, 0.0], [0.0055, 0.0018], [0.0042, 0.0022], [0.0042, 0.0042], [0.0, 0.0044]], 6, false);
    let tip = c + n * 0.016 + f.ay * if up { 0.006 } else { -0.006 };
    m.tube(&CHROME, &[c + n * 0.004, tip], &|t| 0.0018 + 0.0006 * t, 8, true);
    m.dome(&CHROME, tip, (tip - c).normalize(), 0.0026, 0.002, 8, 0.0);
}
/// A guarded switch: the toggle under a hinged cover (red for the ones that matter).
fn guarded(m: &mut Mesh, f: &Face, u: f32, v: f32, red: bool) {
    toggle(m, f, u, v, false);
    let col = if red { mt(mat::PAINT, 0.36, 0.025, 0.02) } else { mt(mat::PLASTIC, 0.03, 0.03, 0.032) };
    let rot = f.rot() * Quat::from_rotation_x(-0.15);
    m.rbox(&col, f.at_h(u, v - 0.002, 0.012), Vec3::new(0.009, 0.016, 0.009), 0.0025, rot);
}
/// Square push-button switch with its legend lit or dark (`st` a BUTTON style).
fn pbutton(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, st: u32, s: u32) {
    m.rbox(&BTN, f.at_h(u, v, 0.004), Vec3::new(hw + 0.0015, hh + 0.0015, 0.004), 0.0012, f.rot());
    let col = Vec3::new(0.022, 0.022, 0.024);
    rect(m, &legend_mat(st, s, col), f.at_h(u, v, 0.0082), f.ax, f.ay, hw, hh);
}
/// A small round push button (the MCP's, the CDU's line keys).
fn rbutton(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, col: &Mat) {
    m.lathe(col, f.at(u, v), f.n(), &[[r * 1.3, 0.0], [r * 1.3, r * 0.3], [r, r * 0.35], [r, r * 1.2], [0.0, r * 1.25]], 12, false);
}
/// A display unit: the bezel, the black mask, the screen under its glass and
/// the brightness knob.
fn display(m: &mut Mesh, f: &Face, u: f32, v: f32, half: f32, id: f32, seed: f32) {
    let rot = f.rot();
    m.rbox(&BEZEL, f.at_h(u, v, 0.006), Vec3::new(half, half, 0.010), 0.005, rot);
    // The bezel's chamfered inner lip and the black mask behind the glass.
    let s = half * 0.74;
    m.rbox(&FRAME, f.at_h(u, v, 0.0145), Vec3::new(s + 0.012, s + 0.012, 0.0022), 0.008, rot);
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v, 0.0168), f.ax, f.ay, s, s);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (half - 0.008), v + dv * (half - 0.008), 0.016), f.n(), 0.0024, seed + k as f32);
    }
    // Brightness knob in the lower corner.
    let g = f.sub(0.0, 0.0, 0.016);
    m.lathe(&BTN, g.at(u + half - 0.016, v - half + 0.014), f.n(), &[[0.006, 0.0], [0.006, 0.006], [0.005, 0.007], [0.0, 0.007]], 10, false);
}
/// An instrument (standby gauge) with its bezel and screws.
fn instrument(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, id: f32, seed: f32) {
    let rot = f.rot();
    m.rbox(&BEZEL, f.at_h(u, v, 0.004), Vec3::new(r + 0.009, r + 0.009, 0.006), 0.004, rot);
    let c = f.at_h(u, v, 0.0105);
    m.disc(&mt(mat::GAUGE, 0.02, 0.02, 0.02).x(id), c, f.n(), f.ay, r, 36);
    m.lathe(&BTN, c, f.n(), &[[r, 0.0], [r, 0.006], [r + 0.003, 0.0075], [r + 0.0055, 0.007]], 36, false);
    for (k, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
        m.screw(&SCREW_BLACK, f.at_h(u + du * (r + 0.004), v + dv * (r + 0.004), 0.0102), f.n(), 0.0022, seed + k as f32);
    }
}
/// A small window showing a readout (MCP counters, radio frequencies).
fn readout(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, id: f32) {
    m.rbox(&BTN, f.at_h(u, v, 0.0006), Vec3::new(hw + 0.003, hh + 0.003, 0.0012), 0.001, f.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), f.at_h(u, v, 0.0022), f.ax, f.ay, hw, hh);
}
fn annunciator(m: &mut Mesh, f: &Face, u: f32, v: f32, hw: f32, hh: f32, s: u32, lit: bool) {
    let col = Vec3::new(0.03, 0.028, 0.026);
    m.rbox(&BTN, f.at_h(u, v, 0.002), Vec3::new(hw + 0.002, hh + 0.002, 0.002), 0.001, f.rot());
    rect(m, &legend_mat(if lit { style::BUTTON_LIT } else { style::BUTTON }, s, col), f.at_h(u, v, 0.0042), f.ax, f.ay, hw, hh);
}

/// The title and legends of the panel populated from `seed`: the systems the
/// 747-400's panels carry, column by column. (Which control bears which word,
/// and the order within a column, are approximate; these controls are
/// decorative.)
fn panel_words(seed: f32) -> (&'static str, &'static [&'static str]) {
    match seed.round() as i32 {
        604 => ("ANTI-ICE", &["NACELLE", "WING", "WINDOW HEAT", "WIPER", "AUTO", "OFF"]),
        // The left column, from its forward edge aft; beside the battery switch.
        620 => ("HYD", &["DEMAND", "ENG", "PRESS", "AUTO", "AUX PUMP", "FAULT"]),
        623 => ("ELEC", &["GEN CONT", "DRIVE DISC", "BUS TIE", "UTILITY", "GALLEY"]),
        626 => ("ELEC", &["EXT PWR", "APU GEN", "BUS TIE", "GEN CONT"]),
        629 => ("IRS", &["ALIGN", "NAV", "ATT", "OFF"]),
        633 => ("ELEC", &["STBY POWER", "APU", "START", "ON"]),
        // The right column.
        682 => ("LIGHTS", &["OUTBD", "INBD", "RWY TURNOFF", "TAXI", "BEACON", "NAV", "STROBE", "WING", "LOGO"]),
        685 => ("BLEED AIR", &["ISLN", "ENG", "APU", "DUCT", "VALVE"]),
        688 => ("PACKS", &["TRIM AIR", "RECIRC", "AFT CARGO", "NORM", "RESET"]),
        691 => ("TEMP", &["CABIN", "FWD", "AFT", "AUTO", "MAN"]),
        694 => ("CABIN ALT", &["OUTFLOW", "AUTO", "MAN", "LANDING", "VALVE"]),
        // The aft overhead's centre.
        700 | 703 => ("FLT CTRL", &["WING", "TAIL", "VALVE", "NORM", "SHUTOFF"]),
        706 => ("GEN", &["ENG", "FUEL", "TEST", "RESET", "NORM"]),
        709 => ("CARGO FIRE", &["FWD", "AFT", "ARM", "DISCH", "TEST"]),
        // The aft pedestal's sides.
        572 | 592 => ("INTERPHONE", &["CALL", "PA", "MIC", "INTERPHONE", "VOL"]),
        573 => ("LIGHTS", &["DOME", "FLOOD", "PANEL", "STORM", "GLARESHIELD"]),
        593 => ("CABIN", &["SEAT BELT", "NO SMOKE", "CALL", "CAB", "DOOR"]),
        574 | 594 => ("TRIM", &["AIL", "RUD", "LEFT", "RIGHT"]),
        _ => ("LIGHTS", &["MAP", "CHART", "FLOOD", "PANEL", "OXYGEN"]),
    }
}

/// Fill a panel with controls: rows of knobs, switches and buttons laid out
/// from `seed` the way Boeing panels look, with the legends of `panel_words`.
fn populate(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let w = u1 - u0;
    let h = v1 - v0;
    let rows = ((h / 0.052).floor() as usize).max(1);
    let rh = h / rows as f32;
    let g = f.sub(0.0, 0.0, 0.0043);
    let (title, words) = panel_words(seed);
    // A title along the top.
    if h > 0.06 {
        label(m, &g, (u0 + u1) * 0.5, v1 - 0.0075, (w * 0.22).min(0.04), 0.0038, style::TEXT, sid(title));
    }
    for r in 0..rows {
        let vy = v1 - (r as f32 + 0.6) * rh - 0.003;
        let kind = (hash(seed + r as f32 * 3.1) * 6.0) as u32;
        let pitch = match kind {
            0 | 1 => 0.040,
            2 => 0.030,
            3 => 0.034,
            _ => 0.038,
        };
        let n = ((w - 0.02) / pitch).floor().max(1.0) as usize;
        let start = (u0 + u1) * 0.5 - (n as f32 - 1.0) * pitch * 0.5;
        for i in 0..n {
            let x = start + i as f32 * pitch;
            let s2 = seed + r as f32 * 13.0 + i as f32 * 1.37;
            let pick = hash(s2);
            let name = sid(words[(r * 2 + i) % words.len()]);
            if pick < 0.12 {
                continue;
            }
            match kind {
                0 | 1 => {
                    knob(m, &g, x, vy - 0.004, 0.0062, s2, true);
                    label(m, &g, x, vy + 0.016, 0.014, 0.0032, style::TEXT, name);
                }
                2 => {
                    toggle(m, &g, x, vy - 0.003, pick > 0.55);
                    label(m, &g, x, vy + 0.013, 0.012, 0.003, style::TEXT, name);
                    label(m, &g, x, vy - 0.016, 0.009, 0.0028, style::TEXT, sid("OFF"));
                }
                3 => {
                    let st = if pick > 0.93 { style::BUTTON_AMBER } else if pick > 0.88 { style::BUTTON_ON } else { style::BUTTON };
                    pbutton(m, &g, x, vy - 0.003, 0.0115, 0.0105, st, sid("AUTO"));
                    label(m, &g, x, vy + 0.0155, 0.013, 0.003, style::TEXT, name);
                }
                4 => {
                    if pick > 0.6 {
                        guarded(m, &g, x, vy - 0.003, pick > 0.85);
                    } else {
                        toggle(m, &g, x, vy - 0.003, pick > 0.35);
                    }
                    label(m, &g, x, vy + 0.016, 0.013, 0.003, style::TEXT, name);
                }
                _ => {
                    annunciator(m, &g, x, vy, 0.012, 0.0065, name, pick > 0.95);
                }
            }
        }
    }
}

/// A stretch of panel made of plates, each populated.
fn panel_run(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, cols: usize, rows: usize, seed: f32) {
    let (dw, dh) = ((u1 - u0) / cols as f32, (v1 - v0) / rows as f32);
    for i in 0..cols {
        for j in 0..rows {
            let (a, b) = (u0 + i as f32 * dw, v0 + j as f32 * dh);
            let s = seed + (i * 7 + j * 3) as f32;
            plate(m, f, a, b, a + dw, b + dh, s);
            populate(m, f, a + 0.004, b + 0.004, a + dw - 0.004, b + dh - 0.004, s);
        }
    }
}

// ---------------------------------------------------------------- the deck

pub fn build(b: &mut Builder) {
    let mut shell = Mesh::default();
    lining(&mut shell);
    floor(&mut shell);
    b.fixed("flight deck lining", G_ENGINE, shell);

    let mut m = Mesh::default();
    let mf = main_panel(&mut m);
    panel_light_knobs(b, &mf);
    glareshield(&mut m, &mf, b);
    pedestal_fixed(&mut m, b);
    b.fixed("flight deck panels", G_ENGINE, m);

    let mut o = Mesh::default();
    overhead(&mut o, b);
    b.fixed("overhead panel", G_ENGINE, o);

    let mut s = Mesh::default();
    seats(&mut s);
    side_consoles(&mut s);
    aft_deck(&mut s);
    b.fixed("flight deck furnishings", G_ENGINE, s);

    levers(b);
    columns(b);
}

// ---------------------------------------------------------------- lining, windows, floor

const D_FRONT: f32 = 3.85;
const D_BACK: f32 = 7.85;

fn lining(m: &mut Mesh) {
    let (z0, z1) = (bz(D_FRONT), bz(D_BACK));
    let nz = 120;
    let nt = 72;
    let mut side = Mesh::default();
    let rows: Vec<Vec<SP>> = (0..=nz)
        .map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / nz as f32;
            let s = lsec(z);
            // Down to just under the floor.
            let (mut a, mut c) = (0.0f32, PI);
            for _ in 0..30 {
                let mid = (a + c) * 0.5;
                if sec_pt(&s, mid).y > FLOOR - 0.02 { a = mid } else { c = mid }
            }
            let mut arc = 0.0;
            let mut prev = sec_pt(&s, 0.0);
            (0..=nt)
                .map(|k| {
                    let p = sec_pt(&s, k as f32 / nt as f32 * a);
                    arc += (p - prev).length();
                    prev = p;
                    (Vec3::new(p.x, p.y, z), [z, arc], 0.0)
                })
                .collect()
        })
        .collect();
    side.grid(&LINER, &rows, false, true);
    // Off-white overhead, a warmer grey on the walls, darker kick panels.
    for v in &mut side.v {
        let y = v.pos[1];
        let z = v.pos[2];
        let mut c = if y > EYE.y + 0.35 {
            Vec3::new(0.40, 0.38, 0.34)
        } else if y < FLOOR + 0.45 {
            Vec3::new(0.12, 0.105, 0.09)
        } else {
            Vec3::new(0.31, 0.285, 0.25)
        };
        // Ahead of the glareshield and under the windshield: anti-glare black.
        let foot = WSHIELD[0][1] - WIN_R;
        let k = smoothstep(bz(4.70), bz(4.58), z) * smoothstep(foot + 0.63, foot + 0.43, y);
        c = c.lerp(Vec3::new(0.03, 0.028, 0.027), k);
        v.col = [c.x, c.y, c.z, 1.0];
        if k > 0.5 {
            v.mat[0] = mat::FABRIC;
        }
    }
    m.append(&side.mirror_x());
    m.append(&side);

    // The window frames and the post covers between the windows.
    window_frames(m);

    // The bulkheads: in front, under the windshield; behind, round the door.
    let zf = bz(D_FRONT);
    let s = lsec(zf);
    let ring: Vec<Vec3> = (0..64)
        .map(|k| {
            let th = k as f32 / 64.0 * TAU;
            let q = sec_pt(&s, if th > PI { TAU - th } else { th });
            // (Below the floor the ring is drawn in to the lining at floor level.)
            let y = q.y.max(FLOOR - 0.02);
            let x = q.x.min(lin_x(zf, y));
            Vec3::new(if th > PI { -x } else { x }, y, zf)
        })
        .collect();
    m.fan(&mt(mat::PLASTIC, 0.10, 0.09, 0.08), Vec3::new(0.0, FLOOR + 0.5, zf), &ring, Vec3::Z);
}

// ---------------------------------------------------------------- window frames and posts

/// The moulded window surrounds, the covers over the posts between the
/// windows, and the seals where they meet the glass.
const SURROUND: Mat = mt(mat::PLASTIC, 0.285, 0.262, 0.226);
const POST: Mat = mt(mat::PLASTIC, 0.262, 0.240, 0.205);
const SEAL: Mat = mt(mat::RUBBER, 0.022, 0.022, 0.024);

/// Signed distance to one window's opening, as `window` measures it (0 the
/// right windshield, 1 and 2 the right side windows; negative inside).
fn win_k(k: usize, p: Vec3) -> f32 {
    let s = window_k(k, p);
    if p.x < 0.0 { s.max(-p.x) } else { s }
}
/// The same for the lining's cut round window k (`lining_window`).
fn lin_k(k: usize, q: Vec3) -> f32 {
    let r = Vec2::new(q.x, q.y - 0.3).normalize_or_zero();
    win_k(k, q + Vec3::new(r.x, r.y, 0.0) * INSET) - TRIM
}
/// The opening that is not window k nearest to p (the left windshield counts).
fn win_other(k: usize, p: Vec3) -> f32 {
    let mut d = win_k(0, Vec3::new(-p.x, p.y, p.z));
    for j in 0..3 {
        if j != k {
            d = d.min(win_k(j, p));
        }
    }
    d
}

/// Angle round the section (from the crown, about 0.3 m up) of a point.
fn polar(p: Vec3) -> f32 {
    p.x.atan2(p.y - 0.3)
}
/// The skin (or the lining) at station z, polar angle a.
fn shell_pt(z: f32, a: f32, lining: bool) -> Vec3 {
    let q = ray_pt(&if lining { lsec(z) } else { sec(z) }, a);
    Vec3::new(q.x, q.y, z)
}
/// The point of the skin (or the lining) radially in line with p.
fn snap(p: Vec3, lining: bool) -> Vec3 {
    shell_pt(p.z, polar(p), lining)
}
/// Outward normal of the skin (or the lining) at p.
fn shell_n(p: Vec3, lining: bool) -> Vec3 {
    let (z, a, e) = (p.z, polar(p), 0.002);
    let dz = shell_pt(z + e, a, lining) - shell_pt(z - e, a, lining);
    let da = shell_pt(z, a + e, lining) - shell_pt(z, a - e, lining);
    let n = dz.cross(da).normalize_or_zero();
    if n.dot(Vec3::new(p.x, p.y - 0.3, 0.0)) < 0.0 { -n } else { n }
}
/// Direction along a shell (normal n) in which f grows fastest.
fn grad_on(p: Vec3, n: Vec3, f: &dyn Fn(Vec3) -> f32) -> Vec3 {
    let e = 0.002;
    let g = Vec3::new(f(p + Vec3::X * e) - f(p - Vec3::X * e), f(p + Vec3::Y * e) - f(p - Vec3::Y * e), f(p + Vec3::Z * e) - f(p - Vec3::Z * e));
    (g - n * g.dot(n)).normalize_or_zero()
}
/// From p, along the shell in direction g, the point where f reaches `level`.
fn walk(p: Vec3, g: Vec3, lining: bool, f: &dyn Fn(Vec3) -> f32, level: f32) -> Vec3 {
    let at = |t: f32| snap(p + g * t, lining);
    let (mut t0, mut v0) = (0.0f32, f(p));
    let mut t1 = level - v0;
    let mut v1 = f(at(t1));
    for _ in 0..10 {
        if (v1 - level).abs() < 2e-5 || (v1 - v0).abs() < 1e-7 {
            break;
        }
        let t2 = t1 + ((level - v1) * (t1 - t0) / (v1 - v0)).clamp(-0.05, 0.05);
        (t0, v0) = (t1, v1);
        t1 = t2;
        v1 = f(at(t1));
    }
    at(t1)
}
/// Whether p is inside the lining's section (in the cabin).
fn in_cabin(p: Vec3) -> bool {
    let s = lsec(p.z);
    let up = p.y > s.mid;
    let n = if up { s.nt } else { s.nb };
    let h = if up { s.top - s.mid } else { s.mid - s.bot };
    (p.x / s.w).abs().powf(n) + ((p.y - s.mid) / h).abs().powf(n) < 1.0
}
/// A closed ring resampled every `step` metres.
fn even(ring: &[Vec3], step: f32) -> Vec<Vec3> {
    let n = ring.len();
    let mut acc = vec![0.0f32];
    for k in 0..n {
        acc.push(acc[k] + (ring[(k + 1) % n] - ring[k]).length());
    }
    let total = acc[n];
    let m = (total / step).round().max(3.0) as usize;
    let mut j = 0;
    (0..m)
        .map(|i| {
            let s = total * i as f32 / m as f32;
            while acc[j + 1] < s {
                j += 1;
            }
            let t = (s - acc[j]) / (acc[j + 1] - acc[j]).max(1e-9);
            ring[j].lerp(ring[(j + 1) % n], t)
        })
        .collect()
}
/// Window k's opening in the skin, every centimetre, exactly on its edge.
fn edge_ring(k: usize) -> Vec<Vec3> {
    let f = |p: Vec3| win_k(k, p);
    even(&window_ring(k), 0.01)
        .into_iter()
        .map(|p| {
            let p = snap(p, false);
            walk(p, grad_on(p, shell_n(p, false), &f), false, &f, 0.0)
        })
        .collect()
}
/// Moving average along an open run, ends held.
fn smooth<T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(v: &mut [T], passes: usize) {
    for _ in 0..passes {
        let o = v.to_vec();
        for i in 1..v.len().saturating_sub(1) {
            v[i] = o[i - 1] * 0.25 + o[i] * 0.5 + o[i + 1] * 0.25;
        }
    }
}

/// A post between two windows: its centre line on the skin and half width.
struct Post {
    c: Vec<Vec3>,
    half: Vec<f32>,
    /// 0 standing proud of the lining, 1 sunk behind it (the ends).
    sink: Vec<f32>,
    /// Along the line, across it, and into the cabin.
    ax: Vec<(Vec3, Vec3, Vec3)>,
    /// How far the face stands in from the skin.
    depth: Vec<f32>,
}
impl Post {
    /// Whether a point of the skin lies at least `margin` inside the cover where it stands proud.
    fn covers(&self, p: Vec3, margin: f32) -> bool {
        (0..self.c.len()).any(|i| self.sink[i] < 0.5 && (self.c[i] - p).length() + margin < self.half[i])
    }
}

/// The post where the openings `a` and `b` (edge rings) come within `maxgap`
/// of each other; the cover laps `over` onto the glass either side, at least
/// `min_half` wide, and runs on `ext` past where the gap opens up.
fn post_between(a: &[Vec3], b: &[Vec3], maxgap: f32, over: f32, min_half: f32, ext: f32) -> Post {
    let n = a.len();
    let near: Vec<(Vec3, f32)> = a
        .iter()
        .map(|&p| {
            let q = b.iter().copied().min_by(|x, y| (*x - p).length().total_cmp(&(*y - p).length())).unwrap();
            (snap((p + q) * 0.5, false), (q - p).length())
        })
        .collect();
    // The longest run (round the ring) where the openings are close.
    let start = (0..n).find(|&i| near[i].1 >= maxgap).unwrap_or(0);
    let (mut best, mut cur) = (Vec::new(), Vec::new());
    for k in 1..=n {
        let i = (start + k) % n;
        if near[i].1 < maxgap {
            cur.push(near[i]);
        } else if !cur.is_empty() {
            if cur.len() > best.len() {
                best = std::mem::take(&mut cur);
            }
            cur.clear();
        }
    }
    if cur.len() > best.len() {
        best = cur;
    }
    let mut c: Vec<Vec3> = best.iter().map(|x| x.0).collect();
    let mut gap: Vec<f32> = best.iter().map(|x| x.1).collect();
    smooth(&mut c, 12);
    smooth(&mut gap, 12);
    // Even spacing along the line, then the ends carried on.
    let mut acc = vec![0.0f32];
    for k in 1..c.len() {
        acc.push(acc[k - 1] + (c[k] - c[k - 1]).length());
    }
    let total = *acc.last().unwrap();
    let m = (total / 0.012).ceil().max(2.0) as usize;
    let mut j = 0;
    let mut line = Vec::new();
    let mut half = Vec::new();
    for i in 0..=m {
        let s = total * i as f32 / m as f32;
        while j + 2 < acc.len() && acc[j + 1] < s {
            j += 1;
        }
        let t = ((s - acc[j]) / (acc[j + 1] - acc[j]).max(1e-9)).clamp(0.0, 1.0);
        line.push(snap(c[j].lerp(c[j + 1], t), false));
        half.push((gap[j] + (gap[j + 1] - gap[j]) * t) * 0.5 + over);
    }
    // Carried on past each end, sinking into the lining as it goes.
    let mut sink = vec![0.0f32; line.len()];
    for end in [0usize, 1] {
        let (p, q) = if end == 0 { (line[0], line[3]) } else { (line[line.len() - 1], line[line.len() - 4]) };
        let d = (p - q).normalize();
        let steps = (ext / 0.012).ceil() as usize;
        for s in 1..=steps {
            let f = s as f32 / steps as f32;
            let e = snap(p + d * (ext * f), false);
            let h = if end == 0 { half[0] } else { *half.last().unwrap() };
            let k = smoothstep(0.15, 0.85, f);
            if end == 0 {
                line.insert(0, e);
                half.insert(0, h);
                sink.insert(0, k);
            } else {
                line.push(e);
                half.push(h);
                sink.push(k);
            }
        }
    }
    for h in &mut half {
        *h = h.max(min_half);
    }
    smooth(&mut half, 6);
    let n = line.len();
    let ax: Vec<(Vec3, Vec3, Vec3)> = (0..n)
        .map(|i| {
            let t = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize();
            let t = if t.y < 0.0 { -t } else { t };
            let out = shell_n(line[i], false);
            let d = (-out + t * out.dot(t)).normalize();
            (t, t.cross(d).normalize(), d)
        })
        .collect();
    // How deep the lining is along the cover's own axis: it stands 2 cm proud.
    let mut depth: Vec<f32> = (0..n)
        .map(|i| {
            let (c, d) = (line[i], ax[i].2);
            let mut t = 0.0;
            while t < 0.25 && !in_cabin(c + d * t) {
                t += 0.002;
            }
            let t = t.clamp(0.04, 0.16);
            t + 0.02 - 0.034 * sink[i]
        })
        .collect();
    smooth(&mut depth, 10);
    Post { c: line, half, sink, ax, depth }
}
impl Post {
    /// A face on the cover's crown at fraction f of its proud length, upright
    /// along the post.
    fn face(&self, f: f32) -> Face {
        let mut proud: Vec<usize> = (0..self.c.len()).filter(|&i| self.sink[i] < 0.5).collect();
        if self.c[proud[0]].y > self.c[*proud.last().unwrap()].y {
            proud.reverse();
        }
        let i = proud[((proud.len() - 1) as f32 * f.clamp(0.0, 1.0)).round() as usize];
        let (t, _, d) = self.ax[i];
        Face::new(self.c[i] + d * (self.depth[i] + 0.0048), t.cross(d), t)
    }
}

/// The moulded cover over a post: a shallow box section from the glass on
/// one side to the glass on the other, standing a little proud of the
/// lining, with a seal along each edge and its ends closed.
fn post_cover(m: &mut Mesh, p: &Post) {
    let n = p.c.len();
    let (frames, depth) = (&p.ax, &p.depth);
    let mut rows: Vec<Vec<SP>> = Vec::new();
    let mut seals = [Vec::new(), Vec::new()];
    let mut arc = 0.0;
    for i in 0..n {
        if i > 0 {
            arc += (p.c[i] - p.c[i - 1]).length();
        }
        let (c, (_, s, d), h, dd) = (p.c[i], frames[i], p.half[i], depth[i]);
        let side = [(h, 0.002), (h - 0.002, 0.008), (h - 0.009, dd * 0.45), (h - 0.018, dd - 0.011), (h - 0.025, dd - 0.003), (h - 0.036, dd), (h * 0.45, dd + 0.004)];
        let mut prof: Vec<(f32, f32)> = side.iter().map(|&(x, y)| (-x, y)).collect();
        prof.push((0.0, dd + 0.0048));
        prof.extend(side.iter().rev().copied());
        let mut u = 0.0;
        let mut row: Vec<SP> = Vec::new();
        for (j, &(x, y)) in prof.iter().enumerate() {
            if j > 0 {
                let (px, py) = prof[j - 1];
                u += Vec2::new(x - px, y - py).length();
            }
            row.push((c + s * x + d * y, [arc, u], 0.0));
        }
        rows.push(row);
        for (k, sx) in [-1.0f32, 1.0].iter().enumerate() {
            seals[k].push(c + s * (sx * (h - 0.0005)) + d * 0.0025);
        }
    }
    let start = m.v.len();
    let nc = rows[0].len();
    m.grid(&POST, &rows, false, false);
    let probe = &m.v[start + (n / 2) * nc + nc / 2];
    if Vec3::from(probe.nrm).dot(frames[n / 2].2) < 0.0 {
        for v in &mut m.v[start..] {
            v.nrm = (-Vec3::from(v.nrm)).into();
        }
    }
    for (i, sgn) in [(0usize, -1.0f32), (n - 1, 1.0)] {
        let ring: Vec<Vec3> = rows[i].iter().map(|r| r.0).collect();
        let cen = ring.iter().copied().sum::<Vec3>() / ring.len() as f32;
        m.fan(&POST, cen, &ring, frames[i].0 * sgn);
    }
    for s in &seals {
        m.tube(&SEAL, s, &|_| 0.0042, 8, true);
    }
}

/// One window's frame from inside: a rubber seal round the glass, the reveal
/// straight in from the skin to the lining, and a moulded surround whose
/// rounded lip laps over the lining's cut edge. Skips what a post covers.
/// Returns where screws go (point, normal, seed).
fn frame_window(m: &mut Mesh, k: usize, ring: &[Vec3], posts: &[&Post]) -> Vec<(Vec3, Vec3, f32)> {
    let fs = |p: Vec3| win_k(k, p);
    let fl = |p: Vec3| lin_k(k, p);
    let n = ring.len();
    // How wide the surround can be before it meets the next window's.
    let mut w: Vec<f32> = ring.iter().map(|&p| ((win_other(k, p) - 2.0 * TRIM) * 0.5 - 0.004).clamp(0.012, 0.042)).collect();
    for _ in 0..8 {
        let o = w.clone();
        for i in 0..n {
            w[i] = o[(i + n - 1) % n].min(o[i]).min(o[(i + 1) % n]) * 0.5 + (o[(i + n - 1) % n] + o[i] + o[(i + 1) % n]) / 6.0;
        }
    }
    let prof: [(f32, f32); 9] = [(-0.004, 0.0065), (-0.001, 0.0105), (0.004, 0.0125), (0.010, 0.0118), (0.30, 0.0085), (0.55, 0.0055), (0.78, 0.003), (0.93, 0.0015), (1.0, 0.0006)];
    // Where a post hides the whole frame (out to the lining's cut) leave it out;
    // where it hides only part, the frame runs on under the post's side.
    let hidden: Vec<bool> = ring.iter().map(|&p| posts.iter().any(|q| q.covers(p, TRIM + 0.006))).collect();
    // Start the loop where it is hidden, so runs don't wrap.
    let first = (0..n).find(|&i| hidden[i]).map(|i| i + 1).unwrap_or(0);
    let mut runs: Vec<(Vec<Vec<SP>>, Vec<Vec<SP>>)> = Vec::new();
    let (mut seal, mut trim): (Vec<Vec<SP>>, Vec<Vec<SP>>) = (Vec::new(), Vec::new());
    let mut screws = Vec::new();
    let mut arc = 0.0;
    let closed = !hidden.iter().any(|&h| h);
    let count = if closed { n + 1 } else { n };
    for s in 0..count {
        let i = (first + s) % n;
        let p = ring[i];
        if s > 0 {
            arc += (p - ring[(first + s - 1) % n]).length();
        }
        if hidden[i] {
            if seal.len() > 1 {
                runs.push((std::mem::take(&mut seal), std::mem::take(&mut trim)));
            }
            seal.clear();
            trim.clear();
            continue;
        }
        let ns = shell_n(p, false);
        let g = grad_on(p, ns, &fs);
        let l0 = snap(p, true);
        let nl = shell_n(l0, true);
        let gl = grad_on(l0, nl, &fl);
        seal.push(vec![
            (p - g * 0.010 - ns * 0.0012, [arc, 0.0], 0.0),
            (p - g * 0.008 - ns * 0.0042, [arc, 0.003], 0.0),
            (p - g * 0.004 - ns * 0.0065, [arc, 0.007], 0.0),
            (p + g * 0.001 - ns * 0.0075, [arc, 0.012], 0.0),
        ]);
        let on_lin = |a: f32, h: f32| walk(l0, gl, true, &fl, a) - nl * h;
        let lip = on_lin(-0.004, 0.0065);
        let a0 = p + g * 0.0005 - ns * 0.006;
        let mut row: Vec<SP> = vec![(a0, [arc, 0.0], 0.0)];
        for t in [0.33f32, 0.66] {
            row.push((a0.lerp(lip, t), [arc, 0.1 * t], 0.0));
        }
        for &(a, h) in &prof {
            let a = if a <= 0.02 { a } else { a * w[i] };
            row.push((on_lin(a, h), [arc, 0.12 + a], 0.0));
        }
        trim.push(row);
        if (arc / 0.32).fract() < (0.01 / 0.32) && arc > 0.05 {
            screws.push((on_lin(0.55 * w[i], 0.0061), -nl, arc + k as f32 * 7.0));
        }
    }
    if seal.len() > 1 {
        runs.push((seal, trim));
    }
    for (g, t) in runs {
        for (rows, mat, probe, lining) in [(g, SEAL, 2usize, false), (t, SURROUND, 5usize, true)] {
            let start = m.v.len();
            let nc = rows[0].len();
            m.grid(&mat, &rows, false, false);
            // Face the cabin.
            let v = &m.v[start + (rows.len() / 2) * nc + probe];
            let into = -shell_n(Vec3::from(v.pos), lining);
            if Vec3::from(v.nrm).dot(into) < 0.0 {
                for v in &mut m.v[start..] {
                    v.nrm = (-Vec3::from(v.nrm)).into();
                }
            }
        }
    }
    screws
}

/// A screw in a cup washer, painted over with the trim.
fn trim_screw(m: &mut Mesh, p: Vec3, n: Vec3, seed: f32) {
    m.lathe(&mt(mat::PLASTIC, 0.27, 0.25, 0.215), p, n, &[[0.0048, 0.0], [0.0048, 0.0005], [0.0035, 0.0013], [0.0, 0.0013]], 14, false);
    m.screw(&mt(mat::SCREW, 0.30, 0.28, 0.25).x(1.0), p + n * 0.001, n, 0.0027, seed);
}

fn window_frames(m: &mut Mesh) {
    let rings: Vec<Vec<Vec3>> = (0..3).map(edge_ring).collect();
    let left: Vec<Vec3> = rings[0].iter().map(|p| Vec3::new(-p.x, p.y, p.z)).collect();
    // The centre post between the windshields, and on each side the post
    // between the windshield and the first side window and the one between
    // the side windows.
    let centre = post_between(&rings[0], &left, 0.17, 0.04, 0.085, 0.06);
    let fwd = post_between(&rings[0], &rings[1], 0.12, 0.045, 0.072, 0.10);
    let aft = post_between(&rings[1], &rings[2], 0.16, 0.042, 0.07, 0.14);
    post_cover(m, &centre);
    let mut side = Mesh::default();
    post_cover(&mut side, &fwd);
    post_cover(&mut side, &aft);
    let mut screws = Vec::new();
    for k in 0..3 {
        screws.extend(frame_window(&mut side, k, &rings[k], &[&centre, &fwd, &aft]));
    }
    for (p, n, seed) in screws {
        trim_screw(&mut side, p, n, seed);
    }
    window_fittings(&mut side, &rings, &fwd, &aft);
    m.append(&side.mirror_x());
    m.append(&side);
    // A deviation card under the standby compass at the top of the centre post.
    let f = centre.face(0.94);
    rect(m, &mt(mat::PLASTIC, 0.05, 0.05, 0.05), f.at_h(0.0, 0.0, 0.0008), f.ax, f.ay, 0.034, 0.026);
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.80, 0.79, 0.74)), f.at_h(0.0, 0.0, 0.0016), f.ax, f.ay, 0.030, 0.022);
    for (u, v) in [(-0.028f32, 0.020f32), (0.028, 0.020), (-0.028, -0.020), (0.028, -0.020)] {
        m.screw(&SCREW_BLACK, f.at_h(u, v, 0.0012), f.n(), 0.0018, u * 31.0 + v);
    }
}

/// The lining `a` metres out beyond window k's cut, out from its edge point
/// p, and the way into the cabin there.
fn beyond(k: usize, p: Vec3, a: f32) -> (Vec3, Vec3) {
    let fl = |q: Vec3| lin_k(k, q);
    let l0 = snap(p, true);
    let nl = shell_n(l0, true);
    let q = walk(l0, grad_on(l0, nl, &fl), true, &fl, a);
    (q, -shell_n(q, true))
}
/// A face lying on the lining at q (normal `n` into the cabin), its x axis
/// along the station (aft), raised by h.
fn lining_face(q: Vec3, n: Vec3, h: f32) -> Face {
    let ax = (Vec3::Z - n * n.z).normalize();
    Face::new(q + n * h, ax, n.cross(ax))
}

/// What hangs round the windows: flood lights along the windshield header,
/// the sun visors stowed above the side windows on their tracks, the No. 2
/// window's slide rails and its opening handle, gaspers on the posts.
fn window_fittings(m: &mut Mesh, rings: &[Vec<Vec3>], fwd: &Post, aft: &Post) {
    let black = mt(mat::PLASTIC, 0.035, 0.034, 0.033);
    // Flood lights: four swivelling cans on the header over each windshield,
    // aimed down at the glareshield and the panel.
    for (k, xt) in [0.50f32, 0.60, 0.70, 0.80].iter().enumerate() {
        let Some(&p) = rings[0].iter().filter(|p| (p.x - xt).abs() < 0.012).max_by(|a, b| a.y.total_cmp(&b.y)) else { continue };
        let (q, n) = beyond(0, p, 0.062);
        m.lathe(&black, q, n, &[[0.016, -0.002], [0.016, 0.002], [0.012, 0.005], [0.0, 0.006]], 16, false);
        let ball = q + n * 0.008;
        m.dome(&black, ball - n * 0.003, n, 0.0075, 0.0075, 10, 0.0);
        let aim = (Vec3::new(xt * 0.55, EYE.y - 0.30, EYE.z - 0.80 + k as f32 * 0.05) - ball).normalize();
        let can = ball + aim * 0.007;
        m.lathe(&black, can, aim, &[[0.0, 0.0], [0.010, 0.0], [0.012, 0.008], [0.012, 0.027], [0.0125, 0.0285], [0.0125, 0.031], [0.0102, 0.031]], 16, false);
        m.disc(&mt(mat::PLASTIC, 0.16, 0.15, 0.13), can + aim * 0.0295, aim, Vec3::Y, 0.0103, 16);
        // The cooling ribs round the back of the can.
        for r in 0..3 {
            m.lathe(&black, can + aim * (0.010 + r as f32 * 0.005), aim, &[[0.0121, 0.0], [0.0129, 0.001], [0.0121, 0.002]], 16, true);
        }
    }

    // Sun visor stowed flat against the ceiling over the No. 2 window, on a
    // track running fore and aft.
    let c1 = rings[1].iter().copied().sum::<Vec3>() / rings[1].len() as f32;
    let top = rings[1].iter().copied().filter(|p| (p.z - c1.z).abs() < 0.02 && p.y > c1.y).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    let (q, n) = beyond(1, top, 0.13);
    let f = lining_face(q, n, 0.016);
    let visor: Vec<Vec2> = outline_rr(0.15, 0.08, 0.025);
    let rim: Vec<Vec2> = outline_rr(0.156, 0.086, 0.029);
    m.slab(&black, &rim, &[visor.clone()], f.at_h(0.0, 0.0, 0.0025), f.ax, f.ay, 0.006);
    m.slab(&mt(mat::PAINT, 0.075, 0.068, 0.058), &visor, &[], f.at_h(0.0, 0.0, 0.001), f.ax, f.ay, 0.003);
    // Its arm to the carriage on the track, the track screwed to the ceiling.
    let (tq, tn) = beyond(1, top, 0.225);
    let tf = lining_face(tq, tn, 0.0);
    let rail: Vec<Vec3> = (0..=8).map(|j| {
        let p = snap(tf.at(-0.13 + j as f32 * 0.04, 0.0), true);
        p - shell_n(p, true) * 0.006
    }).collect();
    m.tube(&mt(mat::ALU, 0.36, 0.36, 0.37), &rail, &|_| 0.005, 8, true);
    for j in [1usize, 4, 7] {
        m.screw(&SCREW_STEEL, rail[j] + tf.n() * 0.0048, tf.n(), 0.0018, j as f32);
    }
    let car = tf.at_h(-0.07, 0.0, 0.010);
    m.rbox(&black, car, Vec3::new(0.02, 0.011, 0.009), 0.004, tf.rot());
    let hinge = f.at_h(-0.07, 0.083, 0.004);
    m.tube(&black, &[car, hinge], &|_| 0.004, 8, true);
    m.lathe(&CHROME, hinge, f.ax, &[[0.0055, -0.018], [0.0055, 0.018]], 10, false);

    // The No. 2 window slides aft to open: rails along its sill and head.
    let fs = |p: Vec3| win_k(1, p);
    for upper in [false, true] {
        let pts: Vec<Vec3> = rings[1]
            .iter()
            .copied()
            .filter(|p| (p.z - c1.z).abs() < 0.20 && (p.y > c1.y) == upper)
            .collect();
        let mut pts = pts;
        pts.sort_by(|a, b| a.z.total_cmp(&b.z));
        let rail: Vec<Vec3> = pts.iter().step_by(3).map(|&p| {
            let ns = shell_n(p, false);
            let g = grad_on(p, ns, &fs);
            p - ns * 0.022 - g * 0.006
        }).collect();
        if rail.len() > 2 {
            m.tube(&mt(mat::ALU, 0.42, 0.42, 0.43), &rail, &|_| 0.0045, 8, true);
        }
    }
    // Its handle low on the post ahead of it: a cast housing, the crank
    // folded down, the red-tipped lock lever and the placard.
    let pf = fwd.face(0.30);
    let side = (c1 - pf.o).dot(pf.ax).signum();
    let hf = pf.sub(side * 0.004, 0.0, 0.0);
    let at = |u: f32, v: f32, h: f32| hf.at_h(u * side, v, h);
    m.rbox(&black, at(0.0, 0.0, 0.010), Vec3::new(0.026, 0.045, 0.012), 0.008, hf.rot());
    let hub = at(0.0, 0.012, 0.024);
    m.lathe(&CHROME, hub - hf.n() * 0.004, hf.n(), &[[0.013, 0.0], [0.013, 0.006], [0.010, 0.009], [0.0, 0.009]], 14, false);
    let tip = at(0.008, -0.085, 0.030);
    m.tube(&black, &[hub + hf.n() * 0.004, at(0.004, -0.04, 0.030), tip], &|t| 0.0058 - 0.0015 * t, 8, true);
    m.lathe(&black, tip, hf.n(), &[[0.0075, 0.0], [0.0085, 0.012], [0.0078, 0.026], [0.0, 0.028]], 12, true);
    let lock = [at(-0.012, -0.02, 0.020), at(-0.026, -0.035, 0.024)];
    m.tube(&black, &lock, &|_| 0.0042, 8, true);
    m.dome(&mt(mat::PAINT, 0.55, 0.05, 0.04), lock[1], (lock[1] - lock[0]).normalize(), 0.0055, 0.008, 10, 0.0);
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.80, 0.79, 0.74)), at(0.0, 0.075, 0.0012), hf.ax, hf.ay, 0.022, 0.016);

    // Gaspers on the posts, at shoulder height.
    for (post, f) in [(fwd, 0.42f32), (aft, 0.55)] {
        let pf = post.face(f);
        let c = pf.at_h(0.0, 0.0, 0.0);
        let n = pf.n();
        m.lathe(&mt(mat::PLASTIC, 0.20, 0.19, 0.17), c, n, &[[0.026, -0.001], [0.026, 0.004], [0.022, 0.010], [0.016, 0.012]], 18, true);
        let aim = (n * 0.85 + (EYE - c).normalize() * 0.5).normalize();
        m.dome(&mt(mat::PLASTIC, 0.16, 0.155, 0.14), c + n * 0.006, aim, 0.0155, 0.012, 14, 0.0);
        m.lathe(&CHROME, c + n * 0.006 + aim * 0.010, aim, &[[0.0065, 0.0], [0.0065, 0.008], [0.0045, 0.009], [0.0, 0.009]], 12, false);
    }
}

/// A rounded rectangle outline, half sizes hx, hy and corner radius r.
fn outline_rr(hx: f32, hy: f32, r: f32) -> Vec<Vec2> {
    let mut v = Vec::new();
    for (q, (sx, sy)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].iter().enumerate() {
        let c = Vec2::new(sx * (hx - r), sy * (hy - r));
        for i in 0..=6 {
            let a = (q as f32 + i as f32 / 6.0) * FRAC_PI_2;
            v.push(c + Vec2::new(a.cos(), a.sin()) * r);
        }
    }
    v
}

fn floor(m: &mut Mesh) {
    let (z0, z1) = (bz(D_FRONT) + 0.01, bz(D_BACK));
    m.patch(&CARPET, 60, 24, false, |a, c| {
        let z = z0 + (z1 - z0) * a;
        let x = (c - 0.5) * 2.0 * (lin_x(z, FLOOR) + 0.01);
        (Vec3::new(x, FLOOR, z), [z, x], 0.0)
    });
    // Seat tracks either side of each pilot, scuff plates at the side walls.
    for sx in [-1.0f32, 1.0] {
        for dx in [-0.17f32, 0.17] {
            m.rbox(&ALU.pat(pat::KNURL), Vec3::new(sx * EYE.x.abs() + dx, FLOOR + 0.006, EYE.z - 0.05), Vec3::new(0.016, 0.006, 0.42), 0.002, Quat::IDENTITY);
        }
    }
}

// ---------------------------------------------------------------- main instrument panel

/// The main panel's face: displays centred at v = 0.
fn main_face() -> Face {
    let tilt: f32 = 0.17;
    Face::new(Vec3::new(0.0, EYE.y - 0.47, EYE.z - 0.82), Vec3::X, Vec3::new(0.0, tilt.cos(), -tilt.sin()))
}
/// Display units: half size of the bezel, and where they sit (u).
const DU: f32 = 0.11;
const PFD_U: f32 = 0.55;
const ND_U: f32 = 0.33;

/// Each pilot's PANEL light knob, outboard under the clock (`main_panel`):
/// turned clockwise from OFF (the simulator's panel lights are on or off).
fn panel_light_knobs(b: &mut Builder, f: &Face) {
    let gq = f.sub(0.0, 0.0, 0.0043);
    for sx in [-1.0f32, 1.0] {
        let (u, v, r) = (sx * 0.76 - 0.04, -0.092, 0.0055);
        let mut k = Mesh::default();
        knob_grip(&mut k, &gq, u, v, r, sx * 10.0 + 20.0);
        let i = b.add("panel light knob", G_ENGINE, k, Anim::hinge(Drive::new(Input::PanelLights, -2.0)), gq.at(u, v), gq.n(), None);
        b.pieces[i].hotspot = Some(Hotspot::click(gq.n() * (r * 1.2), 0.0085, "panel_lights"));
    }
}

fn main_panel(m: &mut Mesh) -> Face {
    let f = main_face();
    // The panel itself: a wide band behind the displays, the centre running
    // down to meet the pedestal, angled wings at the ends.
    let top = 0.175;
    let bot = -0.20;
    // The outboard top corners are cut off along the nose's wall, which closes
    // in overhead: v_lim(u) is the highest the panel may reach at u and stay
    // 1.2 cm inside the lining.
    let v_lim = |u: f32| {
        let mut v = top;
        while v > bot {
            let p = f.at(u, v);
            if lin_x(p.z, p.y) - p.x.abs() >= 0.012 {
                break;
            }
            v -= 0.002;
        }
        v
    };
    let mut u_top = 0.90f32;
    while u_top > 0.5 && v_lim(u_top) < top {
        u_top -= 0.005;
    }
    let v_out = v_lim(0.97).min(top);
    let outline: Vec<Vec2> = [(-u_top, top), (u_top, top), (0.97, v_out), (0.97, bot), (0.145, bot), (0.145, -0.43), (-0.145, -0.43), (-0.145, bot), (-0.97, bot), (-0.97, v_out)].iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    m.slab(&PANEL_DK, &outline, &[], f.o, f.ax, f.ay, 0.03);
    // A lip along the bottom edge of the outboard panels.
    for sx in [-1.0f32, 1.0] {
        let a = f.at_h(sx * 0.15, bot, 0.005);
        let c = f.at_h(sx * 0.96, bot, 0.005);
        m.tube(&PANEL, &[a, c], &|_| 0.012, 10, true);
    }

    let g = f.sub(0.0, 0.0, 0.0);
    // Six displays.
    for sx in [-1.0f32, 1.0] {
        display(m, &g, sx * PFD_U, 0.0, DU, screen::PFD, sx * 4.0);
        display(m, &g, sx * ND_U, 0.0, DU, screen::ND, sx * 8.0);
    }
    display(m, &g, 0.0, 0.0, DU, screen::EICAS, 20.0);
    display(m, &g, 0.0, -0.285, DU * 0.98, screen::EICAS2, 24.0);

    // Standby instruments between the captain's ND and the EICAS, stacked
    // as in the photographs: the standby attitude indicator on top, the
    // standby airspeed, the standby altimeter.
    let su = -0.168;
    plate(m, &g, -0.222, -0.112, -0.114, 0.112, 31.0);
    let gi = g.sub(0.0, 0.0, 0.0043);
    instrument(m, &gi, su, 0.073, 0.028, 1.0, 32.0);
    instrument(m, &gi, su, 0.0, 0.031, 0.0, 33.0);
    instrument(m, &gi, su, -0.074, 0.028, 2.0, 34.0);
    // Right of the EICAS, top to bottom as photographed: the flap limit
    // placard and the autobrakes selector, the gear lever in its slot with
    // its speed placard, the lock override button and the alternate gear
    // extension switches beside it.
    plate(m, &g, 0.114, -0.112, 0.222, 0.112, 41.0);
    let gp = g.sub(0.0, 0.0, 0.0043);
    rect(m, &mt(mat::PLASTIC, 0.012, 0.012, 0.012), gp.at_h(0.150, -0.012, 0.0005), f.ax, f.ay, 0.011, 0.062);
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.80, 0.79, 0.74)), gp.at_h(0.133, 0.090, 0.0005), f.ax, f.ay, 0.014, 0.017);
    knob(m, &gp, 0.190, 0.082, 0.0085, 91.0, true);
    label(m, &gp, 0.190, 0.104, 0.026, 0.003, style::TEXT, sid("AUTOBRAKES"));
    word(m, &gp, 0.135, 0.044, 0.0042, "UP");
    word(m, &gp, 0.135, -0.012, 0.0042, "OFF");
    word(m, &gp, 0.135, -0.068, 0.0042, "DN");
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.80, 0.79, 0.74)), gp.at_h(0.193, 0.034, 0.0005), f.ax, f.ay, 0.022, 0.011);
    rbutton(m, &gp, 0.195, 0.0, 0.006, &BTN);
    word(m, &gp, 0.195, 0.013, 0.0032, "LOCK OVRD");
    word(m, &gp, 0.195, -0.018, 0.0032, "ALTN");
    pbutton(m, &gp, 0.195, -0.038, 0.011, 0.0095, style::BUTTON, sid("NOSE/BODY"));
    pbutton(m, &gp, 0.195, -0.070, 0.011, 0.0095, style::BUTTON, sid("WING"));

    // Above the displays: heading reference and display source switches over
    // each pilot's pair, the clocks outboard, warning lights.
    for sx in [-1.0f32, 1.0] {
        let s = sx * 10.0;
        plate(m, &g, sx * 0.665 - 0.0, 0.112, sx * 0.22, 0.172, 50.0 + s);
        let gq = g.sub(0.0, 0.0, 0.0043);
        for k in 0..4 {
            let u = sx * (0.29 + k as f32 * 0.09);
            knob(m, &gq, u, 0.136, 0.0058, s + k as f32, true);
            label(m, &gq, u, 0.159, 0.017, 0.0033, style::TEXT, [sid("EIU"), sid("FMC"), sid("IRS"), sid("NAV")][k]);
        }
        // Outboard: the clock, master warning and caution, the panel light knobs.
        // (Inboard of the cut corner, as far up as it allows.)
        let oo = sx * 0.76;
        plate(m, &g, sx * 0.665, -0.19, sx * 0.80, v_lim(0.80).min(0.172) - 0.003, 60.0 + s);
        plate(m, &g, sx * 0.80, -0.19, sx * 0.88, v_lim(0.88).min(0.172) - 0.003, 62.0 + s);
        let (ua, ub) = (oo - 0.05, oo + 0.05);
        let (ua, ub) = (ua.min(ub), ua.max(ub));
        let _ = (ua, ub);
        instrument(m, &gq, oo, 0.05, 0.032, 14.0, 61.0 + s);
        readout(m, &gq.sub(0.0, 0.0, 0.011), oo, 0.037, 0.014, 0.0055, screen::CLOCK);
        pbutton(m, &gq, oo - 0.03, -0.024, 0.016, 0.011, style::BUTTON_LIT, sid("WARNING"));
        pbutton(m, &gq, oo + 0.03, -0.024, 0.016, 0.011, style::BUTTON, sid("CAUTION"));
        for k in 0..3 {
            // (the PANEL knob turns with the panel lights: `panel_light_knobs`)
            if k == 0 {
                knob_scale(m, &gq, oo - 0.04, -0.092, 0.0055, s + 20.0);
            } else {
                knob(m, &gq, oo + (k as f32 - 1.0) * 0.04, -0.092, 0.0055, s + 20.0 + k as f32, true);
            }
            label(m, &gq, oo + (k as f32 - 1.0) * 0.04, -0.069, 0.016, 0.003, style::TEXT, [sid("PANEL"), sid("FLOOD"), sid("DSPL")][k]);
        }
        pbutton(m, &gq, oo, -0.155, 0.02, 0.012, style::BUTTON, sid("GND PROX"));
        // Under each pilot's pair: the ground proximity panel and the
        // display select switches.
        plate(m, &g, sx * 0.665, -0.19, sx * 0.222, -0.112, 70.0 + s);
        for k in 0..5 {
            let u = sx * (0.27 + k as f32 * 0.085);
            if k % 2 == 0 {
                pbutton(m, &gq, u, -0.145, 0.012, 0.0105, style::BUTTON, sid("ALTN"));
            } else {
                toggle(m, &gq, u, -0.148, k == 1);
            }
            label(m, &gq, u, -0.126, 0.018, 0.003, style::TEXT, sid(["FMC", "EFIS", "EIU", "NAV", "IRS"][k]));
        }
    }
    // Over the EICAS: the EICAS event record button and the brake pressure gauge.
    plate(m, &g, -0.114, 0.112, 0.114, 0.172, 80.0);
    let gq = g.sub(0.0, 0.0, 0.0043);
    for k in 0..4 {
        let u = -0.075 + k as f32 * 0.05;
        annunciator(m, &gq, u, 0.142, 0.016, 0.009, sid(["GND PROX", "ALTN FLAPS", "ALTN GEAR", "GEAR OVRD"][k]), false);
    }
    // Under the upper EICAS: the EICAS display select buttons (the
    // autobrakes selector is over the gear lever).
    plate(m, &g, -0.145, -0.17, 0.145, -0.112, 90.0);
    pbutton(m, &gq, -0.05, -0.142, 0.013, 0.011, style::BUTTON, sid("ENG"));
    pbutton(m, &gq, 0.0, -0.142, 0.013, 0.011, style::BUTTON, sid("EICAS"));
    pbutton(m, &gq, 0.05, -0.142, 0.013, 0.011, style::BUTTON, sid("STAT"));
    // Either side of the lower EICAS: the EICAS display select panel and the
    // standby engine indicator.
    for sx in [-1.0f32, 1.0] {
        let _ = sx;
    }

    f
}

// ---------------------------------------------------------------- glareshield and the mode control panel

/// One of the mode control panel's knobs: a grey skirt, the knurled grip,
/// a smooth cap with its pointer line (the HDG knob's bank limit selector
/// is the ring under it, `ring`).
fn mcp_knob(m: &mut Mesh, f: &Face, u: f32, v: f32, r: f32, ring: bool) {
    let c = f.at(u, v);
    let n = f.n();
    let grey = mt(mat::PLASTIC, 0.50, 0.49, 0.46);
    if ring {
        m.lathe(&grey.pat(pat::KNURL), c, n, &[[r * 1.75, 0.0], [r * 1.75, r * 0.45], [r * 1.55, r * 0.55], [r * 1.2, r * 0.55]], 24, false);
    }
    let h0 = if ring { r * 0.5 } else { 0.0 };
    m.lathe(&grey, c + n * h0, n, &[[r * 1.25, 0.0], [r * 1.25, r * 0.22], [r * 1.02, r * 0.32]], 20, false);
    let g0 = m.v.len();
    m.lathe(&grey.pat(pat::KNURL), c + n * h0, n, &[[r, r * 0.32], [r, r * 1.15]], 24, false);
    m.lathe(&grey, c + n * h0, n, &[[r, r * 1.15], [r * 0.9, r * 1.3], [0.0, r * 1.34]], 20, true);
    worn(m, g0, 0.7);
    m.rbox(&mt(mat::PLASTIC, 0.85, 0.85, 0.82), c + n * (h0 + r * 1.34), Vec3::new(r * 0.09, r * 0.75, 0.0003), 0.0001, f.rot());
}

/// One of the mode control panel's controls as a piece of its own, with its target.
fn mcp_control(b: &mut Builder, name: &'static str, mesh: Mesh, h: Hotspot) {
    let i = b.fixed(name, G_ENGINE, mesh);
    b.pieces[i].hotspot = Some(h);
}

fn glareshield(m: &mut Mesh, f: &Face, b: &mut Builder) {
    // The MCP's face: under the glareshield's lip, leaning back.
    let lip = f.at_h(0.0, 0.175, 0.0);
    // It stands on the panel's top edge, leaning back, so that from the
    // pilot's eye it hides none of the displays or the knob row over them
    // (as in the photographs: an earlier version overhung the panel by
    // 13 cm and hid the top of the PFDs and NDs).
    let mcp_t: f32 = 0.45;
    let mh = 0.058; // half height of the MCP strip
    let mcp = Face::new(lip + Vec3::new(0.0, 0.004 + mh * mcp_t.cos(), 0.012 - mh * mcp_t.sin()), Vec3::X, Vec3::new(0.0, mcp_t.cos(), -mcp_t.sin()));
    let top_edge = mcp.at(0.0, mh + 0.004);

    // The shroud: a padded top from the MCP's top edge forward to the
    // windshield, the overhang either side over the displays.
    let z_back = top_edge.z + 0.02;
    let z_front = bz(3.95);
    let y_back = top_edge.y + 0.012;
    m.patch(&GLARE, 48, 16, false, |a, c| {
        let t = c;
        let z = z_back + (z_front - z_back) * t;
        let x = (a - 0.5) * 2.0;
        // Lower toward the sides (the shroud curves down round the panel's wings) and forward.
        let y = y_back - 0.10 * t * t - 0.05 * x.powi(4) + 0.01 * (1.0 - x * x);
        let half = lin_x(z, y) - 0.012;
        let p = inside(Vec3::new(x * half.min(1.05), y, z), 0.012);
        (p, [x, z], 0.0)
    });
    // The rounded aft edge of the shroud, over the MCP and out over the panel.
    let edge: Vec<Vec3> = (0..=24)
        .map(|k| {
            let x = (k as f32 / 24.0 - 0.5) * 2.0;
            let y = y_back - 0.012 - 0.05 * x.powi(4) + 0.01 * (1.0 - x * x);
            inside(Vec3::new(x * 1.02, y, z_back + 0.005 + 0.03 * x * x), 0.025)
        })
        .collect();
    m.tube(&GLARE, &edge, &|_| 0.018, 10, true);
    // Its underside: a dark band from the edge down to the panel top.
    m.patch(&GLARE, 24, 3, true, |a, c| {
        let x = (a - 0.5) * 2.0;
        let y = y_back - 0.03 - 0.05 * x.powi(4) + 0.01 * (1.0 - x * x);
        let e = inside(Vec3::new(x * 1.02, y, z_back + 0.005 + 0.03 * x * x), 0.025);
        let p = f.at_h(x * 0.9, 0.175, 0.0);
        (e.lerp(Vec3::new(e.x, p.y.min(e.y), p.z), c), [x, c], 0.0)
    });

    // The MCP box and its face.
    m.rbox(&PANEL_DK, mcp.at_h(0.0, 0.0, -0.03), Vec3::new(0.69, mh + 0.004, 0.03), 0.004, mcp.rot());
    let g = mcp.sub(0.0, 0.0, 0.0);
    // EFIS control panels at the ends, the MCP proper in the middle.
    for sx in [-1.0f32, 1.0] {
        let c = sx * 0.375;
        plate(m, &g, c - 0.093, -mh, c + 0.093, mh, 200.0 + sx);
        let e = g.sub(0.0, 0.0, 0.0043);
        // Minimums and baro knobs (concentric), mode and range selectors, map option buttons.
        knob(m, &e, c - 0.062, 0.012, 0.0072, 201.0 + sx, false);
        readout(m, &e, c - 0.062, -0.025, 0.012, 0.0045, screen::EFIS_MINS);
        label(m, &e, c - 0.062, 0.042, 0.012, 0.0032, style::TEXT, sid("MINS"));
        knob(m, &e, c + 0.062, 0.012, 0.0072, 202.0 + sx, false);
        label(m, &e, c + 0.062, 0.042, 0.012, 0.0032, style::TEXT, sid("BARO"));
        knob(m, &e, c - 0.02, 0.008, 0.0068, 203.0 + sx, true);
        label(m, &e, c - 0.02, 0.042, 0.012, 0.0032, style::TEXT, sid("MAP"));
        knob(m, &e, c + 0.022, 0.008, 0.0068, 204.0 + sx, true);
        label(m, &e, c + 0.022, 0.042, 0.014, 0.0032, style::TEXT, sid("RANGE"));
        for (k, s) in ["WXR", "STA", "WPT", "ARPT", "DATA", "POS", "TERR"].iter().enumerate() {
            let u = c - 0.075 + k as f32 * 0.025;
            rbutton(m, &e, u, -0.037, 0.0052, &BTN);
            label(m, &e, u, -0.024, 0.011, 0.0028, style::TEXT, sid(s));
        }
    }
    plate(m, &g, -0.282, -mh, 0.282, mh, 210.0);
    let e = g.sub(0.0, 0.0, 0.0043);
    // Left to right: F/D switch, A/T arm, THR / SPD, IAS/MACH window and
    // knob, LNAV / VNAV / FL CH, HDG window, bank limit and HDG knob, HOLD,
    // V/S window and wheel, ALT window and knob, ALT HOLD, autopilot CMD
    // buttons, disengage bar, LOC / APP, F/D on the right.
    toggle(m, &e, -0.268, -0.005, true);
    label(m, &e, -0.268, 0.024, 0.008, 0.0045, style::TEXT2, sid("F/D"));
    let mut c = Mesh::default();
    toggle(&mut c, &e, -0.238, 0.014, true);
    mcp_control(b, "A/T arm switch", c, Hotspot::click(e.at_h(-0.238, 0.014, 0.012), 0.010, "ap_at"));
    label(m, &e, -0.238, 0.041, 0.012, 0.003, style::TEXT, sid("A/T ARM"));
    pbutton(m, &e, -0.238, -0.021, 0.0095, 0.0085, style::BUTTON, sid("THR"));
    pbutton(m, &e, -0.238, -0.044, 0.0095, 0.0085, style::BUTTON, sid("SPD"));
    readout(m, &e, -0.19, 0.022, 0.022, 0.0085, screen::MCP_IAS);
    label(m, &e, -0.19, 0.043, 0.017, 0.0032, style::TEXT, sid("IAS/MACH"));
    let mut c = Mesh::default();
    mcp_knob(&mut c, &e, -0.19, -0.022, 0.0088, false);
    mcp_control(b, "MCP speed knob", c, Hotspot::wheel(e.at_h(-0.19, -0.022, 0.008), 0.012, "ap_spd_up", "ap_spd_down"));
    rbutton(m, &e, -0.215, -0.004, 0.0035, &BTN);
    let mut c = Mesh::default();
    pbutton(&mut c, &e, -0.142, 0.026, 0.0095, 0.0085, style::BUTTON_LIT, sid("LNAV"));
    mcp_control(b, "LNAV button", c, Hotspot::click(e.at_h(-0.142, 0.026, 0.008), 0.0095, "ap_nav"));
    pbutton(m, &e, -0.142, 0.002, 0.0095, 0.0085, style::BUTTON_LIT, sid("VNAV"));
    pbutton(m, &e, -0.142, -0.028, 0.0095, 0.0085, style::BUTTON, sid("FL CH"));
    readout(m, &e, -0.09, 0.022, 0.02, 0.0085, screen::MCP_HDG);
    label(m, &e, -0.09, 0.043, 0.008, 0.0032, style::TEXT, sid("HDG"));
    let mut c = Mesh::default();
    mcp_knob(&mut c, &e, -0.09, -0.014, 0.0078, true);
    mcp_control(b, "MCP heading knob", c, Hotspot { click: Some("ap_hdg"), ..Hotspot::wheel(e.at_h(-0.09, -0.014, 0.012), 0.012, "ap_hdg_right", "ap_hdg_left") });
    pbutton(m, &e, -0.09, -0.044, 0.0095, 0.0075, style::BUTTON, sid("HOLD"));
    readout(m, &e, -0.03, 0.022, 0.022, 0.0085, screen::MCP_VS);
    label(m, &e, -0.03, 0.043, 0.016, 0.0032, style::TEXT, sid("VERT SPD"));
    // The V/S thumbwheel.
    let mut c = Mesh::default();
    c.rbox(&BTN, e.at_h(-0.03, -0.014, 0.0005), Vec3::new(0.009, 0.013, 0.001), 0.001, e.rot());
    c.lathe(&mt(mat::PLASTIC, 0.50, 0.49, 0.46).pat(pat::KNURL), e.at_h(-0.03, -0.014, 0.001) - Vec3::X * 0.006, Vec3::X, &[[0.0, 0.0], [0.0105, 0.0], [0.011, 0.001], [0.011, 0.011], [0.0105, 0.012], [0.0, 0.012]], 24, false);
    mcp_control(b, "MCP vertical speed wheel", c, Hotspot::wheel(e.at_h(-0.03, -0.014, 0.011), 0.011, "ap_vs_down", "ap_vs_up"));
    let mut c = Mesh::default();
    pbutton(&mut c, &e, -0.03, -0.044, 0.0095, 0.0075, style::BUTTON, sid("V/S"));
    mcp_control(b, "V/S button", c, Hotspot::click(e.at_h(-0.03, -0.044, 0.008), 0.0085, "ap_vs"));
    readout(m, &e, 0.035, 0.022, 0.026, 0.0085, screen::MCP_ALT);
    label(m, &e, 0.035, 0.043, 0.008, 0.0032, style::TEXT, sid("ALT"));
    let mut c = Mesh::default();
    mcp_knob(&mut c, &e, 0.035, -0.014, 0.0088, false);
    mcp_control(b, "MCP altitude knob", c, Hotspot::wheel(e.at_h(0.035, -0.014, 0.011), 0.012, "ap_alt_up", "ap_alt_down"));
    let mut c = Mesh::default();
    pbutton(&mut c, &e, 0.035, -0.044, 0.0095, 0.0075, style::BUTTON, sid("HOLD"));
    mcp_control(b, "ALT HOLD button", c, Hotspot::click(e.at_h(0.035, -0.044, 0.008), 0.0085, "ap_alt"));
    for (k, s) in ["CMD L", "CMD C", "CMD R"].iter().enumerate() {
        let u = 0.1 + k as f32 * 0.03;
        if k == 1 {
            // The centre autopilot's CMD button engages the simulator's one autopilot.
            let mut c = Mesh::default();
            pbutton(&mut c, &e, u, 0.018, 0.0105, 0.009, style::BUTTON_LIT, sid(s));
            mcp_control(b, "CMD button", c, Hotspot::click(e.at_h(u, 0.018, 0.008), 0.010, "ap"));
        } else {
            pbutton(m, &e, u, 0.018, 0.0105, 0.009, style::BUTTON, sid(s));
        }
    }
    label(m, &e, 0.13, 0.04, 0.02, 0.0032, style::TEXT, sid("CMD"));
    // The disengage bar.
    m.rbox(&CREAM, e.at_h(0.13, -0.022, 0.006), Vec3::new(0.04, 0.005, 0.004), 0.002, e.rot());
    label(m, &e, 0.13, -0.036, 0.022, 0.0028, style::TEXT, sid("DISENGAGE"));
    pbutton(m, &e, 0.2, 0.014, 0.0095, 0.0085, style::BUTTON, sid("LOC"));
    let mut c = Mesh::default();
    pbutton(&mut c, &e, 0.2, -0.018, 0.0095, 0.0085, style::BUTTON, sid("APP"));
    mcp_control(b, "APP button", c, Hotspot::click(e.at_h(0.2, -0.018, 0.008), 0.0095, "ap_apr"));
    toggle(m, &e, 0.248, -0.005, true);
    label(m, &e, 0.248, 0.024, 0.008, 0.0045, style::TEXT2, sid("F/D"));
    // Display select panels at the strip's ends.
    for sx in [-1.0f32, 1.0] {
        let c = sx * 0.585;
        plate(m, &g, c - 0.104, -mh, c + 0.104, mh, 220.0 + sx);
        let dd = g.sub(0.0, 0.0, 0.0043);
        for (k, s) in ["EICAS", "ENG", "STAT", "ELEC/HYD", "FUEL", "ECS"].iter().enumerate() {
            let u = c - 0.075 + k as f32 * 0.03;
            pbutton(m, &dd, u, 0.012, 0.0105, 0.0095, style::BUTTON, sid(s));
        }
        pbutton(m, &dd, c + 0.075, -0.026, 0.012, 0.009, style::BUTTON, sid("CANC"));
        pbutton(m, &dd, c + 0.045, -0.026, 0.012, 0.009, style::BUTTON, sid("RCL"));
        label(m, &dd, c - 0.04, -0.03, 0.04, 0.004, style::TEXT, sid("EICAS"));
        label(m, &dd, c, 0.043, 0.05, 0.0035, style::TEXT, sid("DSPL"));
    }
    // Sunlight round the windshield's lower frame: the standby compass on the
    // centre post, the lights under the shroud.
}

// ---------------------------------------------------------------- pedestal

/// The forward pedestal's CDU faces (right one; the left mirrors it).
fn cdu_face(sx: f32) -> Face {
    let a: f32 = 0.70;
    Face::new(Vec3::new(sx * 0.218, EYE.y - 0.775, EYE.z - 0.475), Vec3::X, Vec3::new(0.0, a.sin(), -a.cos()))
}
fn cdu(m: &mut Mesh, f: &Face, id: f32, seed: f32) {
    let (hw, hh) = (0.073, 0.114);
    m.rbox(&PANEL_DK, f.at_h(0.0, 0.0, -0.02), Vec3::new(hw, hh, 0.02), 0.004, f.rot());
    plate(m, f, -hw, -hh, hw, hh, seed);
    let g = f.sub(0.0, 0.0, 0.0043);
    // Screen, its line select keys either side, the keypad below.
    let sv = 0.052;
    m.rbox(&FRAME, g.at_h(0.0, sv, 0.001), Vec3::new(0.05, 0.044, 0.002), 0.003, g.rot());
    screen_quad(m, &mt(mat::DISPLAY, 0.0, 0.0, 0.0).x(id), g.at_h(0.0, sv, 0.0032), g.ax, g.ay, 0.044, 0.038);
    for k in 0..6 {
        let v = sv + 0.031 - k as f32 * 0.0125;
        for sx in [-1.0f32, 1.0] {
            m.rbox(&BTN, g.at_h(sx * 0.061, v, 0.002), Vec3::new(0.005, 0.0035, 0.0025), 0.001, g.rot());
            rect(m, &mt(mat::PLASTIC, 0.6, 0.6, 0.6), g.at_h(sx * 0.061, v, 0.0046), g.ax, g.ay, 0.003, 0.0006);
        }
    }
    // Function keys: three rows of five.
    let fkeys = [["INIT", "RTE", "DEP ARR", "ALTN", "VNAV"], ["FIX", "LEGS", "HOLD", "FMC", "PROG"], ["MENU", "NAV RAD", "PREV PAGE", "NEXT PAGE", "EXEC"]];
    let _ = fkeys;
    for r in 0..3 {
        for c in 0..5 {
            let u = -0.052 + c as f32 * 0.026;
            let v = 0.0 - r as f32 * 0.017;
            let s = [[sid("INIT"), sid("REF"), sid("DEP ARR"), sid("ALTN"), sid("VNAV")], [sid("FIX"), sid("LEGS"), sid("HOLD"), sid("FMC"), sid("PROG")], [sid("MENU"), sid("NAV RAD"), sid("PREV PAGE"), sid("NEXT PAGE"), sid("EXEC")]][r][c];
            m.rbox(&BTN, g.at_h(u, v, 0.0025), Vec3::new(0.011, 0.0065, 0.0028), 0.0015, g.rot());
            rect(m, &legend_mat(style::KEY, s, Vec3::new(0.025, 0.025, 0.027)), g.at_h(u, v, 0.0054), g.ax, g.ay, 0.0105, 0.006);
        }
    }
    // The alphabet and number keys.
    for r in 0..6 {
        for c in 0..5 {
            let u = -0.030 + c as f32 * 0.017;
            let v = -0.056 - r as f32 * 0.0105;
            let key = [["A", "B", "C", "D", "E"], ["F", "G", "H", "I", "J"], ["K", "L", "M", "N", "O"], ["P", "Q", "R", "S", "T"], ["U", "V", "W", "X", "Y"], ["Z", "SP", "DEL", "/", "CLR"]][r][c];
            m.rbox(&BTN, g.at_h(u, v, 0.0025), Vec3::new(0.0065, 0.0042, 0.0028), 0.0015, g.rot());
            rect(m, &legend_mat(style::KEY, sid(key), Vec3::new(0.025, 0.025, 0.027)), g.at_h(u, v, 0.0054), g.ax, g.ay, 0.006, 0.004);
        }
    }
    for r in 0..4 {
        for c in 0..3 {
            let u = -0.062 + c as f32 * 0.011;
            let v = -0.056 - r as f32 * 0.013;
            m.rbox(&mt(mat::PLASTIC, 0.5, 0.48, 0.42), g.at_h(u, v, 0.0025), Vec3::new(0.0045, 0.0052, 0.0028), 0.002, g.rot());
            let key = [["1", "2", "3"], ["4", "5", "6"], ["7", "8", "9"], [".", "0", "+/-"]][r][c];
            rect(m, &legend_mat(style::ENGRAVED, sid(key), Vec3::new(0.5, 0.48, 0.42)), g.at_h(u, v, 0.0054), g.ax, g.ay, 0.0034, 0.0034);
        }
    }
    // Annunciators down the side (EXEC, MSG, OFST...)
    for k in 0..4 {
        rect(m, &legend_mat(style::BUTTON, sid(["DSPL", "FAIL", "MSG", "OFST"][k]), Vec3::new(0.02, 0.02, 0.02)), g.at_h(0.066, -0.06 - k as f32 * 0.012, 0.0005), g.ax, g.ay, 0.004, 0.0035);
    }
}

/// The pedestal: its forward part (CDUs and the thrust lever quadrant) and
/// the aft part with the fuel control switches and the radio panels.
fn pedestal_fixed(m: &mut Mesh, b: &mut Builder) {
    let f = main_face();
    let base = f.at(0.0, -0.43);
    // Forward pedestal body.
    let zf = base.z + 0.01;
    let zm = EYE.z - 0.33;
    let za = EYE.z + 0.86;
    let ytq = EYE.y - 0.80;
    let yaft = EYE.y - 0.86;
    // Sides and top as one shape swept from the panel to the aft end.
    let w_at = |z: f32| if z < zm - 0.06 { 0.30 } else if z < zm { 0.30 - (z - (zm - 0.06)) / 0.06 * 0.07 } else { 0.23 };
    let top_at = |z: f32| if z < zm { ytq } else { ytq + (yaft - ytq) * ((z - zm) / (za - zm)) };
    let n = 40;
    let rows: Vec<Vec<SP>> = (0..=n)
        .map(|i| {
            let z = zf + (za - zf) * i as f32 / n as f32;
            let (w, t) = (w_at(z), top_at(z));
            let pts = [Vec3::new(-w, FLOOR, z), Vec3::new(-w, t - 0.015, z), Vec3::new(-w + 0.015, t, z), Vec3::new(w - 0.015, t, z), Vec3::new(w, t - 0.015, z), Vec3::new(w, FLOOR, z)];
            pts.iter().enumerate().map(|(k, p)| (*p, [z, k as f32 * 0.2], 0.0)).collect()
        })
        .collect();
    m.grid(&PANEL_DK, &rows, false, true);
    // The aft end.
    let w = w_at(za);
    let t = top_at(za);
    m.quad(&PANEL_DK, [Vec3::new(-w, FLOOR, za), Vec3::new(w, FLOOR, za), Vec3::new(w, t, za), Vec3::new(-w, t, za)]);

    // The CDUs.
    for sx in [-1.0f32, 1.0] {
        let cf = cdu_face(sx);
        // The wedge they sit on.
        m.rbox(&PANEL_DK, cf.at_h(0.0, 0.0, -0.06), Vec3::new(0.08, 0.12, 0.06), 0.004, cf.rot());
        cdu(m, &cf, screen::CDU, 300.0 + sx);
    }

    // The thrust lever quadrant: a hump between the CDUs with the lever slots.
    let tq0 = zf + 0.03;
    let tq1 = zm + 0.02;
    let qc = Vec3::new(0.0, ytq - 0.16, (tq0 + tq1) * 0.5);
    let qr = 0.21;
    let mut arc = Vec::new();
    for k in 0..=16 {
        let a = (k as f32 / 16.0 - 0.5) * 1.15;
        arc.push(qc + Vec3::new(0.0, a.cos() * qr, a.sin() * qr));
    }
    let tqh = 0.145;
    let rows: Vec<Vec<SP>> = arc.iter().map(|p| vec![(*p + Vec3::new(-tqh, -0.25, 0.0) * Vec3::new(1.0, 0.0, 1.0) + Vec3::new(0.0, 0.0, 0.0), [p.z, 0.0], 0.0), (*p - Vec3::X * tqh, [p.z, 0.1], 0.0), (*p + Vec3::X * tqh, [p.z, 0.4], 0.0)]).collect();
    let _ = rows;
    m.patch(&mt(mat::PLASTIC, 0.27, 0.235, 0.19).pat(pat::PANEL), 16, 8, true, |a, c| {
        let ang = (a - 0.5) * 1.15;
        let x = (c - 0.5) * 2.0 * tqh;
        let p = qc + Vec3::new(x, ang.cos() * qr, ang.sin() * qr);
        (p, [x, ang], 0.0)
    });
    for sx in [-1.0f32, 1.0] {
        let ring: Vec<Vec3> = (0..=16).map(|k| { let a = (k as f32 / 16.0 - 0.5) * 1.15; qc + Vec3::new(sx * tqh, a.cos() * qr, a.sin() * qr) }).collect();
        let mut r2 = ring.clone();
        r2.push(Vec3::new(sx * tqh, ytq - 0.01, ring[16].z));
        r2.push(Vec3::new(sx * tqh, ytq - 0.01, ring[0].z));
        m.fan(&mt(mat::PLASTIC, 0.27, 0.235, 0.19), Vec3::new(sx * tqh, ytq + 0.02, qc.z), &r2, Vec3::X * sx);
    }
    // Slots for the four levers (wide for their bodies), the speedbrake and the flaps.
    for (x, w) in [(-0.075f32, 0.034f32), (-0.025, 0.034), (0.025, 0.034), (0.075, 0.034), (-0.125, 0.010), (0.125, 0.010)] {
        m.patch(&BTN, 12, 1, true, |a, c| {
            let ang = (a - 0.5) * 0.95;
            let p = qc + Vec3::new(x + (c - 0.5) * w, ang.cos() * (qr + 0.0006), ang.sin() * (qr + 0.0006));
            (p, [a, c], 0.0)
        });
    }
    // On the quadrant's crown, a point at angle `ang` (the levers' hinge
    // angle: + aft) and lateral x, with the crown's normal and the way
    // forward along it (the way a legend there reads up).
    let crown = |x: f32, ang: f32, h: f32| (qc + Vec3::new(x, ang.cos() * (qr + h), ang.sin() * (qr + h)), Vec3::new(0.0, ang.cos(), ang.sin()), Vec3::new(0.0, ang.sin(), -ang.cos()));
    let qcol = Vec3::new(0.27, 0.235, 0.19);
    // The flap gate: a detent mark and the setting beside the slot at each
    // notch, forward UP to aft 30, and the gates at 1 and 20 (a stop the
    // lever is lifted past; PPRuNe "747-400 flap gates" thread, see the audit).
    for (k, s) in ["UP", "1", "5", "10", "20", "25", "30"].iter().enumerate() {
        let a = flap_angle(k);
        let (p, _, fwd) = crown(0.1385, a, 0.001);
        rect(m, &legend_mat(style::TEXT, sid(s), qcol), p, Vec3::X, fwd, 0.0058, 0.0034);
        let (p, _, fwd) = crown(0.1315, a, 0.001);
        rect(m, &mt(mat::PLASTIC, 0.75, 0.74, 0.70), p, Vec3::X, fwd, 0.0018, 0.0007);
        if k == 1 || k == 4 {
            let (p, n, fwd) = crown(0.1185, a + 0.016, 0.0025);
            m.rbox(&STRAP, p, Vec3::new(0.0028, 0.0025, 0.0045), 0.001, Quat::from_mat3(&Mat3::from_cols(Vec3::X, n, -fwd)));
        }
    }
    // The speedbrake's: DOWN forward, ARMED, UP aft, outboard of its slot.
    for (s, v) in [("DOWN", 0.0f32), ("ARMED", 0.2), ("UP", 1.0)] {
        let (p, _, fwd) = crown(-0.1375, speedbrake_angle(v), 0.001);
        rect(m, &legend_mat(style::TEXT, sid(s), qcol), p, Vec3::X, fwd, 0.0068, 0.0030);
    }

    // Fuel control switches and the stabiliser trim cutouts behind the quadrant.
    let ft = Face::new(Vec3::new(0.0, top_at(zm + 0.08) + 0.0005, zm + 0.08), Vec3::X, Vec3::new(0.0, 0.0, -1.0));
    let ft = Face::new(ft.o, Vec3::X, Vec3::new(0.0, (yaft - ytq) / (za - zm), -1.0));
    plate(m, &ft, -0.225, -0.05, 0.225, 0.055, 400.0);
    let g = ft.sub(0.0, 0.0, 0.0043);
    label(m, &g, -0.035, 0.038, 0.05, 0.0045, style::TEXT, sid("FUEL CONTROL"));
    // The four fuel control switches (Boeing's ARFF sheet 747.6.7 and the
    // photographs): a black ball on a stem out of a chrome bezel, up RUN,
    // down CUTOFF, a lever lock the knob is pulled out against to move it.
    // Each its own target; the simulator has one fuel control (`ignition`)
    // for all four engines, so they move together.
    for k in 0..4 {
        let u = -0.11 + k as f32 * 0.05;
        let c = g.at(u, 0.0);
        // The bezel and its detent slot, fixed to the panel.
        m.lathe(&CHROME, c, g.n(), &[[0.0125, 0.0], [0.0125, 0.0012], [0.0105, 0.0026], [0.0082, 0.0030], [0.0082, 0.0010], [0.0, 0.0010]], 20, false);
        rect(m, &mt(mat::PLASTIC, 0.006, 0.006, 0.006), g.at_h(u, 0.0, 0.0031), g.ax, g.ay, 0.0024, 0.0074);
        label(m, &g, u, -0.032, 0.008, 0.005, style::TEXT, sid(["1", "2", "3", "4"][k]));
        let mut sw = Mesh::default();
        let s0 = sw.v.len();
        sw.lathe(&CHROME, c, g.n(), &[[0.0032, 0.0], [0.0032, 0.016], [0.0046, 0.0175], [0.0046, 0.0205]], 12, false);
        sw.lathe(&mt(mat::PLASTIC, 0.014, 0.014, 0.015), c + g.n() * 0.0195, g.n(), &[[0.0, 0.0], [0.0062, 0.0], [0.0098, 0.0035], [0.0112, 0.0085], [0.0105, 0.0135], [0.0075, 0.0175], [0.0, 0.0192]], 16, true);
        worn(&mut sw, s0, 0.6);
        // RUN tilts the stem forward (up the panel), CUTOFF aft.
        let piece = b.add("fuel control switch", G_ENGINE, sw, Anim::hinge(Drive::new(Input::Ignition, -0.70).smooth(0.2, 0.8).offset(0.35)), c, g.ax, None);
        b.pieces[piece].hotspot = Some(Hotspot::click(g.n() * 0.028, 0.014, "ignition"));
    }
    word(m, &g, -0.085, 0.022, 0.004, "RUN");
    word(m, &g, 0.015, 0.022, 0.004, "RUN");
    word(m, &g, -0.085, -0.044, 0.004, "CUTOFF");
    word(m, &g, 0.015, -0.044, 0.004, "CUTOFF");
    // The stabiliser trim cutout switches: red guards over AUTO / CUTOUT.
    for k in 0..2 {
        let u = 0.085 + k as f32 * 0.03;
        toggle(m, &g, u, 0.0, true);
        let guard: Vec<Vec2> = [(-0.0095, -0.022), (0.0095, -0.022), (0.0095, 0.016), (0.007, 0.021), (-0.007, 0.021), (-0.0095, 0.016)].iter().map(|&(a, c)| Vec2::new(a, c)).collect();
        rounded_slab(m, &mt(mat::PAINT, 0.40, 0.03, 0.025), &guard, g.at_h(u, 0.0, 0.022), g.ax, g.ay, 0.0035, 0.0012);
        for sx in [-1.0f32, 1.0] {
            m.rbox(&mt(mat::PAINT, 0.36, 0.025, 0.02), g.at_h(u + sx * 0.0085, -0.003, 0.010), Vec3::new(0.001, 0.017, 0.010), 0.0008, g.rot());
        }
    }
    label(m, &g, 0.10, 0.035, 0.03, 0.004, style::TEXT, sid("STAB TRIM"));
    word(m, &g, 0.10, -0.034, 0.0035, "AUTO");
    // The alternate stabiliser trim switch: a split rocker (both halves
    // together, NOSE DN forward, NOSE UP aft) in a recessed bezel.
    let mut alt = Mesh::default();
    let ac = g.at(0.170, 0.0);
    alt.rbox(&BTN, ac + g.n() * 0.001, Vec3::new(0.016, 0.020, 0.002), 0.0015, g.rot());
    for d in [-0.0065f32, 0.0065] {
        let a0 = alt.v.len();
        alt.rbox(&mt(mat::PLASTIC, 0.025, 0.025, 0.027).pat(pat::KNURL), ac + g.ax * d + g.n() * 0.0055, Vec3::new(0.0055, 0.016, 0.0035), 0.0018, g.rot() * Quat::from_rotation_x(-0.10));
        worn(&mut alt, a0, 0.5);
    }
    let piece = b.fixed("alternate stab trim switch", G_ENGINE, alt);
    b.pieces[piece].hotspot = Some(Hotspot::wheel(ac + g.n() * 0.008, 0.02, "trim_down", "trim_up"));
    label(m, &g, 0.170, 0.035, 0.02, 0.0035, style::TEXT, sid("ALTN"));
    word(m, &g, 0.170, 0.026, 0.0028, "NOSE DN");
    word(m, &g, 0.170, -0.027, 0.0028, "NOSE UP");

    // The aft electronic panels: radio tuning, audio, the third CDU, weather
    // radar, transponder, the evacuation panel.
    let z0 = zm + 0.17;
    let pa = Face::new(Vec3::new(0.0, top_at(z0) + 0.0005, z0), Vec3::X, Vec3::new(0.0, (yaft - ytq) / (za - zm), -1.0));
    let pa = Face::new(pa.o, pa.ax, pa.ay);
    // Panels are 146 mm wide in three columns; heights in the usual multiples.
    let cols = [-0.149f32, 0.0, 0.149];
    let heights = [[0.095, 0.115, 0.085, 0.095, 0.10], [0.24, 0.07, 0.095, 0.085, 0.0], [0.095, 0.115, 0.085, 0.095, 0.10]];
    for (ci, &cu) in cols.iter().enumerate() {
        let mut v = 0.0f32;
        for (k, &h) in heights[ci].iter().enumerate() {
            if h <= 0.0 {
                break;
            }
            let (v0, v1) = (-(v + h), -v);
            v += h;
            if -v0 > za - z0 + 0.0 {
                break;
            }
            plate(m, &pa, cu - 0.072, v0, cu + 0.072, v1, 500.0 + (ci * 10 + k) as f32);
            let gg = pa.sub(0.0, 0.0, 0.0043);
            let mid = (v0 + v1) * 0.5;
            match (ci, k) {
                (1, 0) => {
                    // The centre CDU, flush with the pedestal.
                    let cf = Face::new(gg.at(cu, mid), gg.ax, gg.ay);
                    cdu(m, &cf, screen::CDU_C, 520.0);
                }
                (0, 0) | (2, 0) => {
                    // Radio tuning panel: two frequency windows, transfer switch, knobs, mode buttons.
                    readout(m, &gg, cu - 0.034, v1 - 0.022, 0.026, 0.0075, screen::RADIO);
                    readout(m, &gg, cu + 0.034, v1 - 0.022, 0.026, 0.0075, screen::RADIO);
                    pbutton(m, &gg, cu, v1 - 0.022, 0.0065, 0.006, style::BUTTON, sid("XFR"));
                    knob(m, &gg, cu + 0.052, mid - 0.018, 0.0075, 530.0 + ci as f32, false);
                    for b in 0..5 {
                        pbutton(m, &gg, cu - 0.06 + b as f32 * 0.02, mid - 0.016, 0.0072, 0.0058, style::BUTTON, [sid("VHF L"), sid("VHF C"), sid("VHF R"), sid("HF L"), sid("HF R")][b]);
                    }
                }
                (0, 1) | (2, 1) => {
                    // Audio control panel: mic select buttons with their volume knobs.
                    for b in 0..6 {
                        let u = cu - 0.055 + b as f32 * 0.022;
                        pbutton(m, &gg, u, v1 - 0.02, 0.0075, 0.0065, style::BUTTON, sid(["VHF L", "VHF C", "VHF R", "FLT", "CAB", "PA"][b]));
                        m.lathe(&CREAM, gg.at(u, mid - 0.005), gg.n(), &[[0.0055, 0.0], [0.0055, 0.008], [0.004, 0.0095], [0.0, 0.0095]], 10, false);
                        m.lathe(&CREAM, gg.at(u, v0 + 0.025), gg.n(), &[[0.0055, 0.0], [0.0055, 0.008], [0.004, 0.0095], [0.0, 0.0095]], 10, false);
                    }
                    knob(m, &gg, cu + 0.05, v0 + 0.012, 0.006, 540.0 + ci as f32, true);
                }
                (1, 1) => {
                    readout(m, &gg, cu - 0.02, mid, 0.022, 0.007, screen::XPDR);
                    knob(m, &gg, cu + 0.04, mid, 0.0065, 550.0, true);
                    pbutton(m, &gg, cu - 0.06, mid, 0.0065, 0.006, style::BUTTON, sid("TEST"));
                }
                (1, 2) => {
                    // Weather radar: mode buttons, tilt and gain knobs.
                    for b in 0..5 {
                        pbutton(m, &gg, cu - 0.05 + b as f32 * 0.02, mid + 0.02, 0.0075, 0.0065, style::BUTTON, sid(["TEST", "WX", "TURB", "MAP", "STAB"][b]));
                    }
                    knob(m, &gg, cu - 0.03, mid - 0.018, 0.0075, 560.0, true);
                    knob(m, &gg, cu + 0.03, mid - 0.018, 0.0075, 561.0, true);
                    label(m, &gg, cu - 0.03, mid + 0.002, 0.01, 0.003, style::TEXT, sid("TILT"));
                    label(m, &gg, cu + 0.03, mid + 0.002, 0.01, 0.003, style::TEXT, sid("GAIN"));
                }
                (1, 3) => {
                    // Evacuation command: a red guarded switch, the horn shutoff, its light.
                    guarded(m, &gg, cu - 0.03, mid, true);
                    annunciator(m, &gg, cu + 0.015, mid + 0.01, 0.013, 0.007, sid("EVAC"), false);
                    rbutton(m, &gg, cu + 0.05, mid, 0.006, &BTN);
                }
                _ => populate(m, &gg, cu - 0.068, v0 + 0.004, cu + 0.068, v1 - 0.004, 570.0 + (ci * 10 + k) as f32),
            }
        }
    }
    // The cabin interphone handset at the very aft end.
    let hz = za - 0.06;
    let hy = top_at(hz) + 0.012;
    m.rbox(&mt(mat::PLASTIC, 0.55, 0.53, 0.5), Vec3::new(0.0, hy, hz), Vec3::new(0.10, 0.012, 0.028), 0.01, Quat::IDENTITY);
    m.tube(&BTN, &[Vec3::new(0.09, hy, hz), Vec3::new(0.12, hy - 0.03, hz + 0.02), Vec3::new(0.15, hy - 0.12, hz + 0.01)], &|_| 0.003, 6, true);
}

// ---------------------------------------------------------------- moving controls

// The controls the crew handle, shaped from photographs of 747-400 flight
// decks (see docs/cockpit-audits/b747.md for the sources): the Martinair
// close-up of the control stand (PH-MPP, Wikimedia Commons 5726053478) shows
// the four cream spool knobs numbered 1 to 4 that sit side by side like one
// bar, the thin polished straps down to the black D-shaped lever bodies,
// the knurled reverse thrust grips on the bodies' fronts, the four
// ball-knobbed fuel control switches behind them, the two red-guarded
// STAB TRIM cutout switches and the split ALTN stab trim switch; the JAL
// flight deck photograph the speedbrake lever with its long cream handle
// left of the thrust levers and the flap lever with its wing-section FLAP
// handle in a gate on the right. Sizes are estimates from those photographs
// against the 50 mm lever pitch (not surveyed).

/// Cream plastic the thrust, flap, speedbrake and parking brake handles are
/// moulded in; the black of the lever bodies; the polished lever straps.
const KNOB: Mat = mt(mat::PLASTIC, 0.66, 0.61, 0.49);
const LEVER_BODY: Mat = mt(mat::PLASTIC, 0.016, 0.015, 0.015);
const STRAP: Mat = mt(mat::STEEL, 0.62, 0.62, 0.63);
/// The control wheel's dark brown moulding.
const WHEEL_BROWN: Mat = mt(mat::PLASTIC, 0.034, 0.021, 0.016);

/// Marks the vertices added since `from` as handled, `w` 0..1: plane.wgsl
/// polishes and greys them (worn paint and plastic where hands go).
fn worn(m: &mut Mesh, from: usize, w: f32) {
    for v in &mut m.v[from..] {
        v.mat[2] = w;
    }
}

/// An outline moved in by `r` (its corners mitred).
fn inset(outline: &[Vec2], r: f32) -> Vec<Vec2> {
    let n = outline.len();
    let area: f32 = (0..n).map(|i| outline[i].perp_dot(outline[(i + 1) % n])).sum();
    let s = if area > 0.0 { 1.0 } else { -1.0 };
    let out = |a: Vec2, b: Vec2| {
        let d = (b - a).normalize_or_zero();
        Vec2::new(d.y, -d.x) * s
    };
    (0..n)
        .map(|i| {
            let (p, c, q) = (outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]);
            let (n0, n1) = (out(p, c), out(c, q));
            let nn = (n0 + n1).normalize_or_zero();
            c - nn * (r / nn.dot(n0).max(0.5))
        })
        .collect()
}

/// A flat outline in the plane of `ax`, `ay` through `o`, `t` thick (toward
/// `ay × ax`), its edges rounded over by `r`: a moulded handle or lever plate.
fn rounded_slab(m: &mut Mesh, mm: &Mat, outline: &[Vec2], o: Vec3, ax: Vec3, ay: Vec3, t: f32, r: f32) {
    let az = ax.cross(ay).normalize();
    let inner = inset(outline, r);
    m.slab(mm, &inner, &[], o, ax, ay, 0.0);
    let flipped: Vec<Vec2> = inner.iter().map(|p| Vec2::new(-p.x, p.y)).collect();
    m.slab(mm, &flipped, &[], o - az * t, -ax, ay, 0.0);
    m.slab(mm, outline, &[], o - az * r, ax, ay, t - 2.0 * r);
    for d in [r, t - r] {
        let pts: Vec<Vec3> = inner.iter().chain(std::iter::once(&inner[0])).map(|p| o + ax * p.x + ay * p.y - az * d).collect();
        m.tube(mm, &pts, &|_| r, 8, false);
    }
}

/// The flap lever's detents (UP, 1, 5, 10, 20, 25, 30): the lever's angle
/// about the quadrant's axis at notch k (`Input::FlapLever` 0..1 over them,
/// gain 0.78 from -0.38: forward is UP, as on the real stand).
fn flap_angle(k: usize) -> f32 {
    -0.38 + 0.78 * k as f32 / 6.0
}
/// The speedbrake lever's angle: DOWN forward, ARMED, UP aft.
fn speedbrake_angle(s: f32) -> f32 {
    -0.38 + 0.75 * s
}

/// The quadrant's centre of curvature (the levers' common axis).
fn quadrant_axis() -> Vec3 {
    let f = main_face();
    let base = f.at(0.0, -0.43);
    let zf = base.z + 0.01;
    let zm = EYE.z - 0.33;
    let ytq = EYE.y - 0.80;
    Vec3::new(0.0, ytq - 0.16, (zf + 0.03 + zm + 0.02) * 0.5)
}

fn levers(b: &mut Builder) {
    let qc = quadrant_axis();
    let zm = EYE.z - 0.33;
    let ytq = EYE.y - 0.80;
    // The four thrust levers, numbered 1 to 4 left to right; each piece is
    // drawn upright and hinged at the quadrant's axis (idle 0.28 rad aft).
    for k in 0..4 {
        let x = -0.075 + k as f32 * 0.05;
        let piv = Vec3::new(x, qc.y, qc.z);
        let mut m = Mesh::default();
        // The black body that rides in the slot: a D-shaped plate standing
        // about 8 cm proud of the quadrant's crown (0.21 m from the axis).
        let mut d: Vec<Vec2> = (0..=18)
            .map(|i| {
                let a = i as f32 / 18.0 * PI;
                Vec2::new(-0.010 + 0.055 * a.cos(), 0.235 + 0.055 * a.sin())
            })
            .collect();
        d.extend([Vec2::new(-0.065, 0.17), Vec2::new(0.045, 0.17)]);
        let t = 0.030;
        rounded_slab(&mut m, &LEVER_BODY, &d, piv + Vec3::new(-t * 0.5, 0.0, 0.0), Vec3::Z, Vec3::Y, t, 0.004);
        // The polished rim round its crown, either face.
        for sx in [-1.0f32, 1.0] {
            let rim: Vec<Vec3> = (1..18)
                .map(|i| {
                    let a = i as f32 / 18.0 * PI;
                    piv + Vec3::new(sx * (t * 0.5 - 0.0005), 0.235 + 0.051 * a.sin(), -0.010 + 0.051 * a.cos())
                })
                .collect();
            m.tube(&STRAP, &rim, &|_| 0.0011, 5, true);
        }
        // The strap up to the knob, a little forward of the body's crown.
        let s0 = m.v.len();
        m.rbox(&STRAP, piv + Vec3::new(0.0, 0.308, -0.002), Vec3::new(0.0026, 0.026, 0.0062), 0.0018, Quat::from_rotation_x(-0.06));
        worn(&mut m, s0, 0.3);
        // The TO/GA switch on the strap's front, under the knob.
        m.lathe(&BTN, piv + Vec3::new(0.0, 0.322, -0.0082), Vec3::NEG_Z, &[[0.0048, 0.0], [0.0048, 0.0016], [0.0040, 0.0030], [0.0, 0.0034]], 12, false);
        // The knob: a cream spool, flanged at each end, waisted, its number
        // engraved on top; side by side the four read as one bar.
        let kc = piv + Vec3::new(0.0, 0.345, 0.0);
        let k0 = m.v.len();
        m.lathe(&KNOB, kc - Vec3::X * 0.0235, Vec3::X, &[[0.0, 0.0], [0.0105, 0.0], [0.0135, 0.0012], [0.0155, 0.003], [0.016, 0.0055], [0.0138, 0.009], [0.0132, 0.012], [0.0143, 0.0235], [0.0132, 0.035], [0.0138, 0.038], [0.016, 0.0415], [0.0155, 0.044], [0.0135, 0.0458], [0.0105, 0.047], [0.0, 0.047]], 24, true);
        worn(&mut m, k0, 0.85);
        let n = Vec3::new(0.0, 0.8, 0.6).normalize();
        rect(&mut m, &legend_mat(style::ENGRAVED, sid(["1", "2", "3", "4"][k]), KNOB.col), kc + n * 0.0146, Vec3::X, n.cross(Vec3::X), 0.0042, 0.0058);
        // The autothrottle disconnect switches, on the outboard ends of 1 and 4.
        if k == 0 || k == 3 {
            let sx = if k == 0 { -1.0 } else { 1.0 };
            m.lathe(&BTN, kc + Vec3::X * (sx * 0.0235), Vec3::X * sx, &[[0.0062, 0.0], [0.0062, 0.0014], [0.0052, 0.0028], [0.0, 0.0031]], 12, false);
        }
        let piece = b.add("thrust lever", G_ENGINE, m, Anim::hinge(Drive::new(Input::Throttle, -0.55).offset(0.28)), piv, Vec3::X, None);
        b.pieces[piece].hotspot = Some(Hotspot::wheel(kc - piv, 0.018, "throttle_up", "throttle_down"));

        // The reverse thrust lever riding on the body's front: its knurled
        // grip just proud of the front face, lifted up and aft about a pivot
        // in the body (only at idle on the real aircraft). (Kept low enough
        // that from the captain's eye no knob hides it at idle or full power.)
        let rp = piv + Vec3::new(0.0, 0.240, -0.012);
        let gp = piv + Vec3::new(0.0, 0.265, -0.070);
        let mut r = Mesh::default();
        let dir = (gp - rp).normalize();
        r.rbox(&LEVER_BODY, (rp + gp) * 0.5, Vec3::new(0.0045, (gp - rp).length() * 0.5, 0.0032), 0.0015, Quat::from_rotation_arc(Vec3::Y, dir));
        let g0 = r.v.len();
        r.rbox(&BTN.pat(pat::KNURL), gp, Vec3::new(0.0125, 0.0062, 0.0092), 0.0028, Quat::from_rotation_x(-0.5));
        worn(&mut r, g0, 0.5);
        let piece = b.add("reverse lever", G_ENGINE, r, Anim::hinge(Drive::new(Input::Reverser, 0.7)), rp, Vec3::X, Some(piece));
        b.pieces[piece].hotspot = Some(Hotspot::hold(gp - rp, 0.012, "reversers"));
    }

    // The speedbrake lever, left of the thrust levers: a long cream handle
    // on a polished arm, DOWN forward, ARMED, UP aft.
    let mut s = Mesh::default();
    let sp = Vec3::new(-0.125, qc.y, qc.z);
    s.tube(&STRAP, &[sp + Vec3::Y * 0.2, sp + Vec3::new(0.0, 0.302, 0.0)], &|_| 0.0042, 10, false);
    let h0 = s.v.len();
    s.lathe(&KNOB, sp + Vec3::Y * 0.296, Vec3::Y, &[[0.0, 0.0], [0.0068, 0.0], [0.0080, 0.004], [0.0066, 0.008], [0.0074, 0.018], [0.0090, 0.045], [0.0093, 0.062], [0.0082, 0.072], [0.0052, 0.078], [0.0, 0.0795]], 16, true);
    worn(&mut s, h0, 0.9);
    let piece = b.add("speedbrake lever", G_ENGINE, s, Anim::hinge(Drive::new(Input::Speedbrake, 0.75).offset(-0.38)), sp, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::new(0.0, 0.345, 0.0), 0.020, "speedbrake"));

    // The flap lever, right of the thrust levers: the handle a cream wing
    // section (Boeing's shape code for the flaps), FLAP engraved on top.
    let mut fl = Mesh::default();
    let fp = Vec3::new(0.125, qc.y, qc.z);
    fl.tube(&STRAP, &[fp + Vec3::Y * 0.2, fp + Vec3::new(0.0, 0.316, 0.0)], &|_| 0.0045, 10, false);
    let (chord, th, vc) = (0.042f32, 0.42f32, 0.324f32);
    let yt = |xc: f32| 5.0 * th * (0.2969 * xc.sqrt() - 0.1260 * xc - 0.3516 * xc * xc + 0.2843 * xc.powi(3) - 0.1036 * xc.powi(4)) * chord;
    let xs: Vec<f32> = (0..=14).map(|i| (1.0 - (i as f32 / 14.0 * PI).cos()) * 0.5 * 0.9).collect();
    let mut foil: Vec<Vec2> = xs.iter().map(|&xc| Vec2::new(-0.022 + chord * xc, vc - yt(xc) * 0.8)).collect();
    foil.extend(xs.iter().rev().skip(1).take(xs.len() - 2).map(|&xc| Vec2::new(-0.022 + chord * xc, vc + yt(xc))));
    let f0 = fl.v.len();
    rounded_slab(&mut fl, &KNOB, &foil, fp + Vec3::new(-0.019, 0.0, 0.0), Vec3::Z, Vec3::Y, 0.038, 0.0028);
    worn(&mut fl, f0, 0.85);
    rect(&mut fl, &legend_mat(style::ENGRAVED, sid("FLAP"), KNOB.col), fp + Vec3::new(0.0, vc + yt(0.3) + 0.0004, -0.022 + chord * 0.3), Vec3::X, Vec3::NEG_Z, 0.012, 0.0042);
    let piece = b.add("flap lever", G_ENGINE, fl, Anim::hinge(Drive::new(Input::FlapLever, 0.78).offset(-0.38)), fp, Vec3::X, None);
    // (The target on the handle's upper aft part, where the No. 4 knob at
    // full power does not hide it.)
    b.pieces[piece].hotspot = Some(Hotspot::wheel(Vec3::new(0.0, vc + 0.009, 0.012), 0.018, "flaps_up", "flaps_down"));

    // The gear lever: the wheel-shaped knob (a tyre with its tread round a
    // hub, Boeing's shape code for the gear) on an arm out of its slot.
    let f2 = main_face();
    let gp = f2.at_h(0.150, 0.0, 0.03);
    let mut g = Mesh::default();
    g.tube(&STRAP, &[gp - f2.n() * 0.02, gp + f2.n() * 0.03], &|_| 0.005, 10, false);
    let wc = gp + f2.n() * 0.034;
    let g0 = g.v.len();
    // The tyre: two treads either side of a groove, the shoulders rounded.
    g.lathe(&mt(mat::PLASTIC, 0.70, 0.69, 0.64), wc - Vec3::X * 0.010, Vec3::X, &[[0.0, 0.0], [0.010, 0.0], [0.016, 0.0006], [0.0205, 0.0025], [0.0222, 0.0055], [0.0225, 0.0085], [0.0212, 0.0095], [0.0212, 0.0105], [0.0225, 0.0115], [0.0222, 0.0145], [0.0205, 0.0175], [0.016, 0.0194], [0.010, 0.020], [0.0, 0.020]], 28, true);
    worn(&mut g, g0, 0.7);
    // The hub caps each side.
    for sx in [-1.0f32, 1.0] {
        g.lathe(&STRAP, wc + Vec3::X * (sx * 0.0101), Vec3::X * sx, &[[0.0085, 0.0], [0.0085, 0.0008], [0.0060, 0.0016], [0.0, 0.0018]], 16, false);
    }
    let piece = b.add("gear lever", G_ENGINE, g, Anim::slide(Drive::new(Input::GearHandle, -0.055), f2.ay), gp, Vec3::X, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(f2.n() * 0.034, 0.021, "gear"));

    // The parking brake lever on the stand's left aft corner, behind the
    // speedbrake lever: a cream T-handle pulled up to set (its exact form
    // and height on the -400 stand are estimates).
    let pb = Vec3::new(-0.15, ytq, zm + 0.005);
    let mut p = Mesh::default();
    p.tube(&STRAP, &[pb - Vec3::Y * 0.02, pb + Vec3::Y * 0.046], &|_| 0.0035, 10, false);
    let p0 = p.v.len();
    let bar: Vec<Vec2> = [(-0.026, 0.0), (0.026, 0.0), (0.028, 0.006), (0.024, 0.012), (-0.024, 0.012), (-0.028, 0.006)].iter().map(|&(a, c)| Vec2::new(a, c)).collect();
    rounded_slab(&mut p, &KNOB, &bar, pb + Vec3::new(0.0, 0.046, 0.0075), Vec3::X, Vec3::Y, 0.015, 0.003);
    worn(&mut p, p0, 0.7);
    rect(&mut p, &legend_mat(style::ENGRAVED, sid("PARK BRAKE"), KNOB.col), pb + Vec3::new(0.0, 0.052, 0.0081), Vec3::X, Vec3::Y, 0.020, 0.0032);
    let piece = b.add("parking brake", G_ENGINE, p, Anim::slide(Drive::new(Input::ParkingBrake, 0.025), Vec3::Y), pb, Vec3::Y, None);
    b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::Y * 0.052, 0.022, "parking_brake"));
}

/// The 747's control wheel, in its own plane (a right, c up, toward the
/// pilot along n): the U of the rim from the hub down and out to the two
/// horns, the grips with finger rests, and on them the stabiliser trim
/// switches (outboard horn top), the autopilot disconnect (outboard horn's
/// outer face, drawn into `ap`) and the microphone switch (behind the
/// outboard grip). The switch positions follow Boeing's usual arrangement;
/// on the -400 they are estimates from photographs. Returns where the trim
/// switch and the disconnect are.
fn control_wheel(y: &mut Mesh, ap: &mut Mesh, hub: Vec3, rot: Quat, outboard: f32) -> (Vec3, Vec3) {
    let w = |a: f32, c: f32, h: f32| hub + rot * Vec3::new(a, c, h);
    // The hub housing on the column head.
    y.rbox(&WHEEL_BROWN, w(0.0, -0.01, -0.004), Vec3::new(0.05, 0.045, 0.028), 0.018, rot);
    // The spoke down to the rim and the rim's bottom bar.
    y.rbox(&WHEEL_BROWN, w(0.0, -0.05, 0.0), Vec3::new(0.022, 0.035, 0.018), 0.012, rot);
    let mut trim = Vec3::ZERO;
    let mut disc = Vec3::ZERO;
    for s in [-1.0f32, 1.0] {
        let path: Vec<Vec3> = [(0.0, -0.078), (0.06, -0.083), (0.11, -0.077), (0.148, -0.052), (0.166, -0.012), (0.170, 0.030), (0.166, 0.068), (0.158, 0.098)]
            .iter()
            .map(|&(a, c)| w(s * a, c, 0.0))
            .collect();
        let w0 = y.v.len();
        // Thicker through the grip, with four finger rests along it.
        y.tube(&WHEEL_BROWN, &path, &|t| {
            let grip = smoothstep(0.50, 0.62, t);
            let fingers = if t > 0.6 && t < 0.95 { 0.0016 * ((t - 0.6) / 0.35 * 4.0 * TAU).cos().max(0.0) } else { 0.0 };
            0.0135 + 0.0040 * grip + fingers
        }, 16, false);
        worn(y, w0 + (y.v.len() - w0) / 2, 0.6);
        // The rounded horn top.
        let top = w(s * 0.157, 0.103, 0.0);
        y.lathe(&WHEEL_BROWN, top - rot * Vec3::new(s * 0.0015, 0.008, 0.0), rot * Vec3::new(-s * 0.06, 1.0, 0.0), &[[0.0, 0.0], [0.0186, 0.0], [0.0205, 0.008], [0.0185, 0.017], [0.012, 0.0225], [0.0, 0.0245]], 16, true);
        if s == outboard {
            // The stabiliser trim switches: two thumb levers side by side
            // on the horn top, moved together (a split switch).
            let ts = w(s * 0.153, 0.124, 0.006);
            y.rbox(&BTN, ts - rot * Vec3::Y * 0.003, Vec3::new(0.011, 0.003, 0.009), 0.002, rot);
            for d in [-0.0042f32, 0.0042] {
                y.rbox(&mt(mat::PLASTIC, 0.03, 0.03, 0.032).pat(pat::KNURL), ts + rot * Vec3::new(d, 0.002, 0.0), Vec3::new(0.0032, 0.004, 0.0075), 0.0012, rot * Quat::from_rotation_x(0.25));
            }
            trim = ts;
            // The autopilot disconnect, on the horn's outer face under the top.
            let dp = w(s * 0.188, 0.070, 0.002);
            ap.lathe(&BTN, dp - rot * Vec3::X * (s * 0.003), rot * Vec3::X * s, &[[0.0075, 0.0], [0.0075, 0.003], [0.0062, 0.0045], [0.0062, 0.0065], [0.0, 0.0070]], 14, false);
            disc = dp + rot * Vec3::X * (s * 0.004);
            // The microphone (push-to-talk) switch behind the grip.
            y.rbox(&BTN, w(s * 0.166, 0.040, 0.020), Vec3::new(0.005, 0.009, 0.004), 0.002, rot);
        }
    }
    // The checklist holder clipped to the hub: an aluminium frame, the
    // clip across its top, the card hanging below the rim.
    y.rbox(&mt(mat::ALU, 0.42, 0.42, 0.43), w(0.0, -0.035, 0.034), Vec3::new(0.041, 0.085, 0.0035), 0.002, rot);
    y.rbox(&mt(mat::ALU, 0.5, 0.5, 0.51), w(0.0, 0.048, 0.040), Vec3::new(0.043, 0.008, 0.005), 0.003, rot);
    y.lathe(&BTN, w(0.034, 0.048, 0.045), rot * Vec3::Z, &[[0.004, 0.0], [0.004, 0.002], [0.0, 0.0025]], 10, false);
    y.rbox(&mt(mat::PLASTIC, 0.80, 0.74, 0.52), w(0.0, -0.038, 0.0385), Vec3::new(0.037, 0.078, 0.0008), 0.0005, rot);
    // (PLACARD with a string: the checklist itself, deck747.wgsl `checklist747`)
    rect(y, &legend_mat(style::PLACARD, sid("CHECK"), Vec3::new(0.80, 0.74, 0.52)), w(0.0, -0.038, 0.0396), rot * Vec3::X, rot * Vec3::Y, 0.035, 0.076);
    (trim, disc)
}

fn columns(b: &mut Builder) {
    for sx in [-1.0f32, 1.0] {
        let x = sx * EYE.x.abs();
        let base = Vec3::new(x, FLOOR, EYE.z - 0.62);
        // The column, hinged at the floor: the rubber boot over its foot,
        // the shaft of a rounded square section, the head under the wheel.
        let mut c = Mesh::default();
        let top = Vec3::new(x, EYE.y - 0.58, EYE.z - 0.50);
        c.lathe(&COLUMN, base, Vec3::Y, &[[0.075, 0.0], [0.075, 0.012], [0.068, 0.018], [0.068, 0.022]], 20, false);
        let boot: Vec<[f32; 2]> = (0..=12).map(|i| [if i % 2 == 0 { 0.066 - i as f32 * 0.0018 } else { 0.056 - i as f32 * 0.0018 }, 0.02 + i as f32 * 0.011]).collect();
        c.lathe(&RUBBER, base, Vec3::Y, &boot, 20, true);
        let dir = (top - base).normalize();
        let mid = base + (top - base) * 0.5 + Vec3::Y * 0.04;
        c.rbox(&COLUMN, mid, Vec3::new(0.034, (top - base).length() * 0.5 - 0.06, 0.030), 0.013, Quat::from_rotation_arc(Vec3::Y, dir));
        c.rbox(&COLUMN, top, Vec3::new(0.042, 0.036, 0.046), 0.018, Quat::from_rotation_x(-0.2));
        // A placard down the column's aft face.
        rect(&mut c, &legend_mat(style::PLACARD, 0, Vec3::new(0.72, 0.70, 0.64)), mid + Vec3::new(0.0, 0.1, 0.0301), Vec3::X, dir, 0.018, 0.03);
        let ci = b.add("control column", G_ENGINE, c, Anim::hinge(Drive::new(Input::Pitch, 0.09)), base, Vec3::X, None);
        // The wheel turns on the column head about n.
        let mut y = Mesh::default();
        let mut ap = Mesh::default();
        let hub = top + Vec3::new(0.0, 0.03, 0.04);
        let n = Vec3::new(0.0, 0.25, 1.0).normalize();
        let rot = Quat::from_rotation_arc(Vec3::Z, n);
        let (trim, disc) = control_wheel(&mut y, &mut ap, hub, rot, sx);
        let wi = b.add("yoke", G_ENGINE, y, Anim::hinge(Drive::new(Input::Roll, -0.8)), hub, n, Some(ci));
        b.pieces[wi].hotspot = Some(Hotspot::wheel(trim - hub, 0.012, "trim_down", "trim_up"));
        // The autopilot disconnect: its own piece riding on the wheel.
        let di = b.add("autopilot disconnect", G_ENGINE, ap, Anim::Fixed, hub, n, Some(wi));
        b.pieces[di].hotspot = Some(Hotspot::click(disc - hub, 0.009, "ap"));
        // Rudder pedals: a cast arm from the hinge above, the pedal plate
        // with its rubber treads (the upper part the toe brake).
        for dx in [-0.10f32, 0.10] {
            let mut p = Mesh::default();
            let pv = Vec3::new(x + dx, FLOOR + 0.42, EYE.z - 1.02);
            let pc = Vec3::new(x + dx, FLOOR + 0.18, EYE.z - 0.95);
            p.tube(&STEEL, &[pv, pv + (pc - pv) * 0.55 + Vec3::Z * 0.012, pc - Vec3::Z * 0.004], &|t| 0.012 - 0.003 * t, 10, true);
            let tilt = Quat::from_rotation_x(-0.35);
            let plate: Vec<Vec2> = [(-0.045, -0.085), (0.045, -0.085), (0.048, 0.06), (0.040, 0.088), (-0.040, 0.088), (-0.048, 0.06)].iter().map(|&(a, c)| Vec2::new(a, c)).collect();
            let (ax, ay) = (tilt * Vec3::X, tilt * Vec3::Y);
            rounded_slab(&mut p, &mt(mat::ALU, 0.30, 0.30, 0.31), &plate, pc + tilt * Vec3::new(0.0, 0.0, 0.016), ax, ay, 0.012, 0.003);
            for r in 0..9 {
                let v = -0.072 + r as f32 * 0.0175;
                p.rbox(&RUBBER, pc + tilt * Vec3::new(0.0, v, 0.0175), Vec3::new(0.038, 0.0042, 0.0018), 0.0012, tilt);
            }
            let piece = b.add("rudder pedal", G_ENGINE, p, Anim::hinge2(Drive::new(Input::Yaw, dx.signum() * 0.18), Drive::new(Input::Brake(dx.signum()), 0.14)), pv, Vec3::X, None);
            b.pieces[piece].hotspot = Some(Hotspot::hold(pc - pv, 0.038, if dx < 0.0 { "brake_left" } else { "brake_right" }));
        }
    }
    // The nose wheel tiller on the captain's side console.
    let mut t = Mesh::default();
    let tc = Vec3::new(-0.93, FLOOR + 0.62, EYE.z - 0.30);
    t.lathe(&mt(mat::PLASTIC, 0.05, 0.045, 0.04), tc, Vec3::Y, &[[0.012, 0.0], [0.012, 0.03], [0.07, 0.035], [0.075, 0.045], [0.07, 0.05], [0.0, 0.052]], 24, false);
    t.tube(&mt(mat::PLASTIC, 0.05, 0.045, 0.04), &[tc + Vec3::new(0.05, 0.05, 0.0), tc + Vec3::new(0.05, 0.09, 0.0)], &|_| 0.008, 8, true);
    b.add("tiller", G_ENGINE, t, Anim::hinge(Drive::new(Input::Steer, -1.8)), tc, Vec3::Y, None);
}

// ---------------------------------------------------------------- overhead panel

fn overhead(m: &mut Mesh, b: &mut Builder) {
    // A box hanging from the ceiling from just behind the windshield to over
    // the seats: its forward face sloping, the aft one nearly level.
    let hw = 0.40;
    let z0 = bz(5.22);
    let zk = EYE.z + 0.18;
    let z1 = EYE.z + 0.95;
    let y0 = lin_top(z0, hw) - 0.06;
    let yk = (lin_top(zk, hw) - 0.13).min(y0 + 0.30);
    let y1 = yk + 0.04;
    // Seen from the seats the panels read with their tops aft (+X right,
    // up toward the tail), so they face down and back at the crew.
    let fwd = Face::new(Vec3::new(0.0, (y0 + yk) * 0.5, (z0 + zk) * 0.5), Vec3::X, Vec3::new(0.0, yk - y0, zk - z0));
    let aft = Face::new(Vec3::new(0.0, (yk + y1) * 0.5, (zk + z1) * 0.5), Vec3::X, Vec3::new(0.0, y1 - yk, z1 - zk));
    let lf = ((zk - z0).powi(2) + (yk - y0).powi(2)).sqrt() * 0.5;
    let la = ((z1 - zk).powi(2) + (y1 - yk).powi(2)).sqrt() * 0.5;
    // The box: sides up to the ceiling.
    for sx in [-1.0f32, 1.0] {
        let x = sx * (hw + 0.012);
        let pts = [Vec3::new(x, y0, z0), Vec3::new(x, yk, zk), Vec3::new(x, y1, z1)];
        for k in 0..2 {
            let (a, c) = (pts[k], pts[k + 1]);
            let (ta, tc) = (lin_top(a.z, x) + 0.02, lin_top(c.z, x) + 0.02);
            m.quad(&PANEL_DK, [a, c, Vec3::new(x, tc, c.z), Vec3::new(x, ta, a.z)]);
        }
    }
    m.quad(&PANEL_DK, [Vec3::new(-hw - 0.012, y1, z1), Vec3::new(hw + 0.012, y1, z1), Vec3::new(hw + 0.012, lin_top(z1, hw) + 0.02, z1), Vec3::new(-hw - 0.012, lin_top(z1, hw) + 0.02, z1)]);
    m.quad(&PANEL_DK, [Vec3::new(-hw - 0.012, y0, z0), Vec3::new(hw + 0.012, y0, z0), Vec3::new(hw + 0.012, lin_top(z0, hw) + 0.02, z0), Vec3::new(-hw - 0.012, lin_top(z0, hw) + 0.02, z0)]);
    m.rbox(&PANEL_DK, fwd.at_h(0.0, 0.0, -0.01), Vec3::new(hw + 0.012, lf, 0.01), 0.004, fwd.rot());
    m.rbox(&PANEL_DK, aft.at_h(0.0, 0.0, -0.01), Vec3::new(hw + 0.012, la, 0.01), 0.004, aft.rot());

    // Forward overhead, in the three columns of the real one (seen from the
    // captain's seat: electrical and hydraulics on the left, engine start,
    // fire handles, fuel and anti-ice in the middle, air conditioning and
    // pressurisation on the right), and the lights along its forward edge.
    // u runs right as the crew see it (the face's ax points left, flipped).
    let cw = 0.255;
    for (ci, cu) in [-0.265f32, 0.0, 0.265].iter().enumerate() {
        let (u0, u1) = (cu - cw * 0.5, cu + cw * 0.5);
        if ci == 1 {
            // Fire handles across the top, engine start knobs, fuel jettison, the fuel panel.
            plate(m, &fwd, u0, lf - 0.10, u1, lf - 0.005, 600.0);
            let g = fwd.sub(0.0, 0.0, 0.0043);
            for k in 0..4 {
                let u = u0 + 0.035 + k as f32 * 0.0615;
                m.rbox(&mt(mat::PLASTIC, 0.04, 0.04, 0.042), g.at_h(u, lf - 0.045, 0.012), Vec3::new(0.011, 0.028, 0.012), 0.005, g.rot());
                rect(m, &legend_mat(style::BUTTON, sid("DISCH"), Vec3::new(0.03, 0.03, 0.03)), g.at_h(u, lf - 0.045, 0.0242), g.ax, g.ay, 0.008, 0.02);
                label(m, &g, u, lf - 0.085, 0.014, 0.005, style::TEXT, sid(["1", "2", "3", "4"][k]));
            }
            plate(m, &fwd, u0, lf - 0.20, u1, lf - 0.10, 601.0);
            // The four engine start switches, one mouse target: held, the starters turn.
            let mut st = Mesh::default();
            for k in 0..4 {
                let u = u0 + 0.035 + k as f32 * 0.0615;
                st.lathe(&BTN, g.at(u, lf - 0.125), g.n(), &[[0.011, 0.0], [0.011, 0.006], [0.009, 0.008], [0.009, 0.02], [0.0, 0.021]], 14, false);
                label(m, &g, u, lf - 0.108, 0.006, 0.0045, style::TEXT, sid(["1", "2", "3", "4"][k]));
                knob(m, &g, u, lf - 0.17, 0.0062, 610.0 + k as f32, true);
            }
            let piece = b.fixed("engine start switches", G_ENGINE, st);
            b.pieces[piece].hotspot = Some(Hotspot::hold(g.at(u0 + 0.035 + 1.5 * 0.0615, lf - 0.125) + g.n() * 0.01, 0.06, "starter"));
            label(m, &g, *cu, lf - 0.145, 0.03, 0.004, style::TEXT, sid("ENG START"));
            // Fuel panel with its flow lines.
            plate(m, &fwd, u0, -lf + 0.11, u1, lf - 0.20, 602.0);
            label(m, &g, *cu, (-lf + 0.11 + lf - 0.20) * 0.5, cw * 0.46, (2.0 * lf - 0.31) * 0.46, style::LINES, 0);
            for r in 0..3 {
                for k in 0..6 {
                    let u = u0 + 0.03 + k as f32 * 0.039;
                    let v = lf - 0.235 - r as f32 * 0.045;
                    if v < -lf + 0.13 {
                        continue;
                    }
                    pbutton(m, &g, u, v, 0.0105, 0.0095, if (r * 6 + k) % 7 == 3 { style::BUTTON_ON } else { style::BUTTON }, if r == 0 { sid("X FEED") } else { sid("PUMPS") });
                }
            }
            plate(m, &fwd, u0, -lf + 0.005, u1, -lf + 0.11, 603.0);
            populate(m, &g, u0 + 0.004, -lf + 0.009, u1 - 0.004, -lf + 0.106, 604.0);
        } else if ci == 0 {
            // The battery pushbutton is on the left electrical panel.
            let bottom = lf - 0.12;
            panel_run(m, &fwd, u0, -lf + 0.005, u1, bottom, 1, 4, 620.0);
            plate(m, &fwd, u0, bottom, u1, lf - 0.005, 632.0);
            let g = fwd.sub(0.0, 0.0, 0.0043);
            let u = u0 + 0.038;
            let v = lf - 0.064;
            label(m, &g, u, v + 0.024, 0.023, 0.005, style::TEXT, sid("BATTERY"));
            let face = g.at_h(u, v, 0.008);
            let mut button = Mesh::default();
            button.rbox(&BTN, face - g.n() * 0.004, Vec3::new(0.012, 0.014, 0.004), 0.0015, g.rot());
            let piece = b.add("battery switch", G_ENGINE, button, Anim::slide(Drive::new(Input::Master, -0.002), g.n()), face, g.n(), None);
            b.pieces[piece].hotspot = Some(Hotspot::click(Vec3::ZERO, 0.014, "master"));
            let mut on = Mesh::default();
            rect(&mut on, &legend_mat(style::TEXT, sid("ON"), Vec3::splat(0.9)), face - g.n() * 0.001, g.ax, g.ay, 0.008, 0.004);
            b.add("battery ON legend", G_ENGINE, on, Anim::slide(Drive::new(Input::Master, 0.002), g.n()), face, g.n(), Some(piece));
            populate(m, &g, u + 0.034, bottom + 0.004, u1 - 0.004, lf - 0.009, 633.0);
        } else {
            panel_run(m, &fwd, u0, -lf + 0.005, u1, lf - 0.005, 1, 5, 620.0 + ci as f32 * 31.0);
        }
    }
    // The lights strip along the forward edge.
    let g = fwd.sub(0.0, 0.0, 0.0043);
    let _ = g;
    // Aft overhead: circuit breakers and the less used panels.
    for (ci, cu) in [-0.265f32, 0.0, 0.265].iter().enumerate() {
        let (u0, u1) = (cu - cw * 0.5, cu + cw * 0.5);
        if ci == 1 {
            panel_run(m, &aft, u0, -la + 0.005, u1, la - 0.005, 1, 4, 700.0);
        } else {
            plate(m, &aft, u0, -la + 0.005, u1, la - 0.005, 710.0 + ci as f32);
            let g = aft.sub(0.0, 0.0, 0.0043);
            breakers(m, &g, u0 + 0.012, -la + 0.02, u1 - 0.012, la - 0.02, 720.0 + ci as f32);
        }
    }
    // The standby compass hanging from the top of the centre post.
    let cp = Vec3::new(0.0, y0 - 0.02, z0 - 0.025);
    m.rbox(&BTN, cp, Vec3::new(0.035, 0.028, 0.03), 0.01, Quat::IDENTITY);
    rect(m, &mt(mat::GAUGE, 0.02, 0.02, 0.02).x(17.0), cp + Vec3::new(0.0, 0.0, 0.0302), Vec3::X, Vec3::Y, 0.024, 0.016);
    m.tube(&BTN, &[cp + Vec3::Y * 0.02, cp + Vec3::new(0.0, 0.07, -0.01)], &|_| 0.006, 8, false);
    // Air outlets, flood lights and speakers beside the overhead.
    for sx in [-1.0f32, 1.0] {
        for (k, dz) in [0.0f32, 0.35, 0.7].iter().enumerate() {
            let z = zk - 0.2 + dz;
            let x = sx * (hw + 0.12);
            let y = lin_top(z, x) - 0.012;
            let p = Vec3::new(x, y, z);
            if k == 1 {
                m.lathe(&mt(mat::PLASTIC, 0.35, 0.33, 0.30), p, Vec3::NEG_Y, &[[0.032, 0.0], [0.032, 0.008], [0.026, 0.016], [0.0, 0.017]], 18, true);
                m.lathe(&CHROME, p - Vec3::Y * 0.016, Vec3::NEG_Y, &[[0.012, 0.0], [0.012, 0.01], [0.0, 0.012]], 12, true);
            } else {
                m.lathe(&mt(mat::PLASTIC, 0.30, 0.28, 0.26), p, Vec3::new(-sx * 0.3, -1.0, 0.0), &[[0.022, 0.0], [0.022, 0.012], [0.018, 0.02], [0.0, 0.02]], 16, false);
            }
        }
        // A map light and a speaker grille in the ceiling behind the side windows.
        let p = Vec3::new(sx * 0.9, lin_top(EYE.z + 0.3, 0.9) - 0.01, EYE.z + 0.3);
        let p = inside(p, 0.012);
        m.rbox(&mt(mat::PLASTIC, 0.26, 0.24, 0.22), p, Vec3::new(0.07, 0.008, 0.05), 0.006, Quat::IDENTITY);
    }
}

/// Rows of circuit breakers with their labels.
fn breakers(m: &mut Mesh, f: &Face, u0: f32, v0: f32, u1: f32, v1: f32, seed: f32) {
    let (pu, pv) = (0.0175, 0.028);
    let nu = ((u1 - u0) / pu) as usize;
    let nv = ((v1 - v0) / pv) as usize;
    for j in 0..nv {
        let v = v1 - (j as f32 + 0.6) * pv;
        // (the system each run of breakers feeds)
        const FEEDS: [&str; 14] = ["ELEC", "FUEL", "HYD", "NAV", "AUTOPILOT", "LIGHTS", "ANTI-ICE", "ENG", "INTERPHONE", "FLT CTRL", "PACKS", "FIRE", "GEAR", "EICAS"];
        for q in 0..3 {
            let s = FEEDS[(seed as usize + j * 3 + q) % FEEDS.len()];
            label(m, f, u0 + (u1 - u0) * (q as f32 + 0.5) / 3.0, v + 0.013, (u1 - u0) * 0.14, 0.0026, style::TEXT, sid(s));
        }
        for i in 0..nu {
            let u = u0 + (i as f32 + 0.5) * pu;
            if hash(seed + (j * 31 + i) as f32) < 0.08 {
                continue;
            }
            let c = f.at(u, v);
            m.lathe(&CB_BLACK, c, f.n(), &[[0.0052, 0.0], [0.0052, 0.0016], [0.0038, 0.0022], [0.0038, 0.0085], [0.0032, 0.0095], [0.0, 0.0095]], 8, false);
            // The white collar shows when a breaker has popped.
            if hash(seed * 3.3 + (j * 31 + i) as f32) < 0.015 {
                m.lathe(&PAINT_WHITE, c + f.n() * 0.004, f.n(), &[[0.0039, 0.0], [0.0039, 0.003]], 8, false);
            }
        }
    }
}

// ---------------------------------------------------------------- seats and side consoles

fn seats(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        let x = sx * EYE.x.abs();
        let zc = EYE.z;
        // Pedestal on the tracks, the pan, the cushion with its sheepskin.
        m.rbox(&SEAT_SHELL, Vec3::new(x, FLOOR + 0.13, zc + 0.05), Vec3::new(0.17, 0.12, 0.22), 0.03, Quat::IDENTITY);
        m.rbox(&SEAT_SHELL, Vec3::new(x, FLOOR + 0.30, zc + 0.02), Vec3::new(0.25, 0.05, 0.25), 0.03, Quat::IDENTITY);
        let tilt = Quat::from_rotation_x(-0.06);
        m.rbox(&FLEECE, Vec3::new(x, FLOOR + 0.415, zc - 0.02), Vec3::new(0.24, 0.06, 0.24), 0.05, tilt);
        // The back, leaning back a little, and the headrest.
        let lean = Quat::from_rotation_x(0.14);
        let bc = Vec3::new(x, FLOOR + 0.82, zc + 0.29);
        m.rbox(&SEAT_SHELL, bc + Vec3::new(0.0, 0.0, 0.055), Vec3::new(0.25, 0.37, 0.04), 0.035, lean);
        m.rbox(&FLEECE, bc, Vec3::new(0.235, 0.35, 0.05), 0.045, lean);
        m.rbox(&SEAT_SIDE, Vec3::new(x, FLOOR + 1.30, zc + 0.33), Vec3::new(0.14, 0.09, 0.05), 0.04, lean);
        // Armrests, inboard and outboard.
        for ax in [-1.0f32, 1.0] {
            let p = Vec3::new(x + ax * 0.27, FLOOR + 0.62, zc + 0.02);
            m.rbox(&SEAT_SIDE, p, Vec3::new(0.035, 0.035, 0.17), 0.03, Quat::IDENTITY);
            m.rbox(&SEAT_SHELL, p + Vec3::new(0.0, -0.08, 0.14), Vec3::new(0.025, 0.08, 0.03), 0.015, Quat::IDENTITY);
        }
        // The harness: shoulder straps over the back, the lap belts on the cushion.
        for dx in [-0.09f32, 0.09] {
            let a = bc + Vec3::new(dx, 0.36, -0.02);
            let c = Vec3::new(x + dx * 1.6, FLOOR + 0.47, zc - 0.05);
            m.tube(&mt(mat::FABRIC, 0.08, 0.07, 0.05), &[a, a + Vec3::new(0.0, -0.02, -0.06), c], &|_| 0.012, 6, true);
        }
        m.rbox(&CHROME, Vec3::new(x, FLOOR + 0.48, zc - 0.10), Vec3::new(0.05, 0.008, 0.04), 0.008, Quat::IDENTITY);
    }
}

fn side_consoles(m: &mut Mesh) {
    for sx in [-1.0f32, 1.0] {
        let (z0, z1) = (EYE.z - 0.60, EYE.z + 0.55);
        let x0 = sx * 0.82;
        let x1 = sx * 1.14;
        let yt = FLOOR + 0.58;
        let ys = FLOOR + 0.64;
        // The console's top, its inboard face, the wall behind it up to the
        // window sill and the sill out to the lining.
        m.quad(&PANEL, [Vec3::new(x0, yt, z0), Vec3::new(x1, yt, z0), Vec3::new(x1, yt, z1), Vec3::new(x0, yt, z1)]);
        m.quad(&PANEL_DK, [Vec3::new(x0, FLOOR, z0), Vec3::new(x0, FLOOR, z1), Vec3::new(x0, yt, z1), Vec3::new(x0, yt, z0)]);
        m.quad(&PANEL_DK, [Vec3::new(x0, FLOOR, z0), Vec3::new(x1, FLOOR, z0), Vec3::new(x1, yt, z0), Vec3::new(x0, yt, z0)]);
        m.tube(&PANEL, &[Vec3::new(x0, yt - 0.01, z0), Vec3::new(x0, yt - 0.01, z1)], &|_| 0.012, 8, true);
        let wall = mt(mat::PLASTIC, 0.26, 0.245, 0.225).pat(pat::PANEL);
        m.quad(&wall, [Vec3::new(x1, yt, z0), Vec3::new(x1, ys, z0), Vec3::new(x1, ys, z1), Vec3::new(x1, yt, z1)]);
        m.patch(&wall, 24, 4, sx < 0.0, |a, c| {
            let z = z0 - 0.15 + (z1 - z0 + 0.35) * a;
            let xw = lin_x(z, ys) - 0.004;
            let x = x1 + (sx * xw - x1) * c;
            (Vec3::new(x, ys, z), [z, x], 0.0)
        });
        m.tube(&wall, &[Vec3::new(x1, ys, z0 - 0.15), Vec3::new(x1, ys, z1 + 0.2)], &|_| 0.012, 8, true);
        // On it: the oxygen mask box with its doors, the hand mic, the chart
        // holder, a cup holder; the flight deck light controls.
        let f = Face::new(Vec3::new(x0 + sx * 0.16, yt, EYE.z), Vec3::new(0.0, 0.0, -sx), Vec3::new(sx, 0.0, 0.0));
        let f = if f.n().y < 0.0 { Face::new(f.o, -f.ax, f.ay) } else { f };
        m.rbox(&mt(mat::PLASTIC, 0.12, 0.10, 0.085), f.at_h(-0.33, 0.0, 0.04), Vec3::new(0.10, 0.08, 0.04), 0.008, f.rot());
        label_c(m, &f, -0.33, 0.0, 0.05, 0.012, style::RED_PLACARD, sid("PUSH"), Vec3::new(0.12, 0.10, 0.085));
        rect(m, &legend_mat(style::BUTTON, sid("TEST"), Vec3::new(0.02, 0.02, 0.02)), f.at_h(-0.33, -0.05, 0.0804), f.ax, f.ay, 0.014, 0.008);
        plate(m, &f, 0.05, -0.08, 0.25, 0.08, 800.0 + sx);
        populate(m, &f.sub(0.0, 0.0, 0.0043), 0.054, -0.076, 0.246, 0.076, 801.0 + sx);
        m.lathe(&BTN, f.at(-0.15, 0.06), f.n(), &[[0.035, 0.0], [0.035, 0.06], [0.03, 0.06], [0.03, 0.005], [0.0, 0.005]], 18, false);
        m.rbox(&BTN, f.at_h(-0.10, -0.05, 0.02), Vec3::new(0.025, 0.04, 0.02), 0.012, f.rot());
    }
}

// ---------------------------------------------------------------- behind the seats

fn aft_deck(m: &mut Mesh) {
    let zb = bz(D_BACK);
    // The bulkhead at the back with the door to the upper deck.
    let s = lsec(zb);
    let ring: Vec<Vec3> = (0..64)
        .map(|k| {
            let th = k as f32 / 64.0 * TAU;
            let q = sec_pt(&s, if th > PI { TAU - th } else { th });
            let y = q.y.max(FLOOR - 0.01);
            let x = q.x.min(lin_x(zb, y));
            Vec3::new(if th > PI { -x } else { x }, y, zb)
        })
        .collect();
    m.fan(&mt(mat::PLASTIC, 0.40, 0.38, 0.34), Vec3::new(0.0, FLOOR + 1.0, zb), &ring, Vec3::NEG_Z);
    let door = Face::new(Vec3::new(0.25, FLOOR + 0.98, zb - 0.004), Vec3::NEG_X, Vec3::Y);
    m.rbox(&mt(mat::PLASTIC, 0.30, 0.28, 0.25), door.at_h(0.0, 0.0, 0.01), Vec3::new(0.40, 0.96, 0.012), 0.01, door.rot());
    m.rbox(&CHROME, door.at_h(0.32, 0.0, 0.03), Vec3::new(0.012, 0.06, 0.012), 0.008, door.rot());
    m.disc(&mt(mat::GLASS, 0.0, 0.0, 0.0), door.at_h(0.0, 0.45, 0.023), door.n(), Vec3::Y, 0.03, 16);
    m.lathe(&CHROME, door.at_h(0.0, 0.45, 0.022), door.n(), &[[0.035, 0.0], [0.035, 0.003], [0.03, 0.004]], 16, false);

    // Observer seats: the first behind the pedestal, the second against the right wall.
    for (k, p) in [Vec3::new(-0.05, FLOOR, EYE.z + 1.12), Vec3::new(0.95, FLOOR, EYE.z + 1.35)].iter().enumerate() {
        let q = if k == 1 { Quat::from_rotation_y(-0.9) } else { Quat::IDENTITY };
        m.rbox(&SEAT_SHELL, *p + q * Vec3::new(0.0, 0.22, 0.0), Vec3::new(0.12, 0.2, 0.12), 0.02, q);
        m.rbox(&SEAT_SIDE, *p + q * Vec3::new(0.0, 0.46, 0.0), Vec3::new(0.22, 0.05, 0.21), 0.04, q);
        m.rbox(&SEAT_SIDE, *p + q * Vec3::new(0.0, 0.85, 0.2), Vec3::new(0.21, 0.32, 0.05), 0.04, q * Quat::from_rotation_x(0.1));
        m.rbox(&SEAT_SIDE, *p + q * Vec3::new(0.0, 1.25, 0.24), Vec3::new(0.12, 0.08, 0.05), 0.035, q);
    }
    // The circuit breaker panels on the walls behind each pilot.
    for sx in [-1.0f32, 1.0] {
        // From behind the No. 3 window aft, leaning in with the wall (which
        // closes in steeply up here): 3 cm inside the lining where it is
        // narrowest, at the front end. (Upright, their tops came out through the skin.)
        let za = (EYE.z + 0.62).max(bz(WIN[2][1][0] + WIN_R + TRIM + 0.06));
        let zb2 = EYE.z + 1.55;
        let y0 = FLOOR + 0.55;
        let y1 = FLOOR + 1.45;
        let zc = (za + zb2) * 0.5;
        let (xb, xt) = (lin_x(za, y0) - 0.03, lin_x(za, y1) - 0.03);
        let up = Vec3::new(sx * (xt - xb), y1 - y0, 0.0);
        let f = Face::new(Vec3::new(sx * (xb + xt) * 0.5, (y0 + y1) * 0.5, zc), Vec3::new(0.0, 0.0, -sx), up.normalize());
        let f = if f.n().x * sx > 0.0 { Face::new(f.o, -f.ax, f.ay) } else { f };
        let hz = (zb2 - za) * 0.5;
        let hy = up.length() * 0.5;
        m.rbox(&PANEL_DK, f.at_h(0.0, 0.0, -0.02), Vec3::new(hz, hy, 0.025), 0.006, f.rot());
        for r in 0..3 {
            let (v0, v1) = (-hy + r as f32 * hy * 2.0 / 3.0, -hy + (r + 1) as f32 * hy * 2.0 / 3.0);
            plate(m, &f, -hz, v0, hz, v1, 900.0 + sx * 10.0 + r as f32);
            breakers(m, &f.sub(0.0, 0.0, 0.0043), -hz + 0.015, v0 + 0.012, hz - 0.015, v1 - 0.012, 910.0 + sx + r as f32);
        }
    }
    // On the bulkhead: a halon extinguisher in its bracket, the crash axe,
    // a portable oxygen bottle, smoke goggles; placards by the door.
    let zf = zb - 0.06;
    let ext = Vec3::new(-0.55, FLOOR + 0.55, zf);
    m.tube(&mt(mat::PAINT, 0.42, 0.03, 0.02), &[ext, ext + Vec3::Y * 0.32], &|t| if t > 0.9 { 0.04 } else { 0.055 }, 18, true);
    m.lathe(&BTN, ext + Vec3::Y * 0.32, Vec3::Y, &[[0.03, 0.0], [0.02, 0.05], [0.012, 0.06]], 12, true);
    m.rbox(&BTN, ext + Vec3::new(0.02, 0.39, 0.0), Vec3::new(0.04, 0.008, 0.012), 0.004, Quat::IDENTITY);
    for t in [0.08f32, 0.24] {
        m.rbox(&ALU, ext + Vec3::new(0.0, t, 0.03), Vec3::new(0.065, 0.012, 0.012), 0.004, Quat::IDENTITY);
    }
    rect(m, &legend_mat(style::PLACARD, 0, Vec3::new(0.85, 0.83, 0.75)), ext + Vec3::new(0.0, 0.17, -0.057), Vec3::NEG_X, Vec3::Y, 0.03, 0.05);
    let axe = Vec3::new(-0.80, FLOOR + 0.9, zf + 0.01);
    m.tube(&mt(mat::PAINT, 0.6, 0.45, 0.05), &[axe, axe + Vec3::new(0.0, 0.38, 0.0)], &|_| 0.014, 10, true);
    m.rbox(&mt(mat::PAINT, 0.45, 0.03, 0.02), axe + Vec3::new(0.05, 0.36, 0.0), Vec3::new(0.06, 0.035, 0.006), 0.004, Quat::IDENTITY);
    let ox = Vec3::new(0.62, FLOOR + 0.5, zf);
    m.tube(&mt(mat::PAINT, 0.12, 0.35, 0.12), &[ox, ox + Vec3::Y * 0.36], &|t| if t > 0.92 { 0.03 } else { 0.05 }, 18, true);
    m.lathe(&CHROME, ox + Vec3::Y * 0.36, Vec3::Y, &[[0.022, 0.0], [0.022, 0.03], [0.0, 0.035]], 10, true);
    for (k, y) in [1.55f32, 1.45].iter().enumerate() {
        rect(m, &legend_mat(if k == 0 { style::RED_PLACARD } else { style::TEXT }, 0, Vec3::new(0.82, 0.8, 0.74)), Vec3::new(0.25, FLOOR + y, zb - 0.02), Vec3::NEG_X, Vec3::Y, 0.09, 0.025);
    }
    // Door frame trim.
    let dz = zb - 0.004;
    for (a, b) in [(Vec3::new(-0.17, FLOOR, dz), Vec3::new(-0.17, FLOOR + 1.96, dz)), (Vec3::new(0.67, FLOOR, dz), Vec3::new(0.67, FLOOR + 1.96, dz)), (Vec3::new(-0.17, FLOOR + 1.96, dz), Vec3::new(0.67, FLOOR + 1.96, dz))] {
        m.tube(&mt(mat::PLASTIC, 0.22, 0.21, 0.19), &[a, b], &|_| 0.02, 8, true);
    }
    // Life vests and flashlights in pouches under the observer seats.
    m.rbox(&mt(mat::FABRIC, 0.55, 0.42, 0.05), Vec3::new(-0.05, FLOOR + 0.06, EYE.z + 1.12), Vec3::new(0.12, 0.05, 0.08), 0.03, Quat::IDENTITY);
    // Coat hooks and a flashlight on the left wall behind the captain.
    let z = EYE.z + 0.75;
    let x = -(lin_x(z, FLOOR + 1.6) - 0.02);
    m.tube(&mt(mat::PAINT, 0.4, 0.38, 0.05), &[Vec3::new(x + 0.03, FLOOR + 1.55, z), Vec3::new(x + 0.03, FLOOR + 1.75, z)], &|_| 0.02, 12, true);
}

// ---------------------------------------------------------------- outside

/// The windshield wipers, parked along the bottom of each windshield.
pub fn wipers(m: &mut Mesh) {
    // Along the foot of the outline, from the centre post out to where the
    // post to the No. 2 window meets it (the outline runs on past the skin).
    let a = Vec2::new(WSHIELD[0][0], WSHIELD[0][1]);
    let foot = a.y - WIN_R;
    let x_out = shell_x(bz(WS_AFT[0] + WS_AFT[2] * (foot - WS_AFT[1])), foot, false);
    let b = Vec2::new(x_out - WIN_R - 0.02, a.y);
    let on_skin = |t: f32, lift: f32| {
        let p = a.lerp(b, t) - Vec2::new(0.0, 0.085);
        let z = station_at(p.x, p.y, false);
        let s = sec(z);
        // Outward normal of the section there.
        let th = {
            let (mut lo, mut hi) = (0.0f32, PI);
            for _ in 0..24 {
                let m = (lo + hi) * 0.5;
                if sec_pt(&s, m).y > p.y { lo = m } else { hi = m }
            }
            (lo + hi) * 0.5
        };
        let n = fuse_n(z, th);
        Vec3::new(p.x, p.y, z) + n * lift
    };
    let mut w = Mesh::default();
    let piv = on_skin(0.86, 0.0);
    let n = (on_skin(0.86, 0.1) - piv).normalize();
    w.lathe(&BLACK, piv, n, &[[0.035, 0.0], [0.035, 0.03], [0.025, 0.045], [0.0, 0.05]], 14, false);
    let arm: Vec<Vec3> = [0.84, 0.6, 0.35, 0.18].iter().map(|&t| on_skin(t, 0.045)).collect();
    w.tube(&BLACK, &arm, &|t| 0.012 - 0.004 * t, 8, true);
    let blade: Vec<Vec3> = [0.66, 0.4, 0.14, 0.06].iter().map(|&t| on_skin(t, 0.022)).collect();
    w.tube(&RUBBER, &blade, &|_| 0.009, 6, true);
    m.append(&w.mirror_x());
    m.append(&w);
}

// ---------------------------------------------------------------- what the eye sees

/// Whether a look from `eye` along `d` (body frame) ends on something on the
/// flight deck (true) or goes out through a window (false).
pub fn sees_inside(eye: Vec3, d: Vec3) -> bool {
    let f = main_face();
    let n = f.n();
    let mut t = 0.02;
    while t < 4.0 {
        let p = eye + d * t;
        if p.y < FLOOR + 0.01 {
            return true;
        }
        // The panel and the glareshield, the pedestal.
        let top = EYE.y - 0.17 - 0.2 * (EYE.z - 0.70 - p.z).max(0.0);
        if (p - f.o).dot(n) < 0.02 && p.y < top {
            return true;
        }
        if p.x.abs() < 0.30 && p.z < EYE.z + 0.86 && p.y < EYE.y - 0.78 {
            return true;
        }
        // The overhead panel.
        if p.x.abs() < 0.41 && p.z > bz(5.22) && p.z < EYE.z + 0.95 && p.y > EYE.y + 0.42 {
            return true;
        }
        let s = lsec(p.z);
        if p.y >= s.top || p.x.abs() >= lin_x(p.z, p.y) || p.z < bz(D_FRONT) || p.z > bz(D_BACK) {
            return window(p) >= TRIM * 0.5;
        }
        t += 0.02 + t * 0.012;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far p lies inside the skin: across (at its height) or down (at its
    /// x, in the upper half), whichever is less, so near the crown it is not
    /// overstated; negative outside.
    fn margin(q: Vec3) -> f32 {
        let s = sec(q.z);
        if q.y >= s.top {
            return s.top - q.y;
        }
        let across = shell_x(q.z, q.y, false) - q.x.abs();
        if q.y < s.mid || q.x.abs() >= s.w {
            return across;
        }
        let (mut a, mut c) = (0.0f32, FRAC_PI_2);
        for _ in 0..30 {
            let m = (a + c) * 0.5;
            if sec_pt(&s, m).x < q.x.abs() { a = m } else { c = m }
        }
        let down = sec_pt(&s, (a + c) * 0.5).y - q.y;
        if across.abs() < down.abs() { across } else { down }
    }

    /// Nothing on the flight deck reaches out through the nose's skin. (The
    /// seals and trims that meet the skin at the openings' edges are left
    /// out.) Raising the deck to Boeing's eye height once pushed the panel's
    /// corners, the breaker panels and the front bulkhead through it.
    #[test]
    fn deck_fits_inside_the_skin() {
        let mut b = Builder::default();
        build(&mut b);
        let mut worst: Vec<(f32, &str, Vec3)> = Vec::new();
        for pc in &b.pieces {
            let mut w = (1.0f32, Vec3::ZERO);
            for v in &pc.mesh.v {
                let q = Vec3::from(v.pos);
                let m = if window(q) < 0.03 { 1.0 } else { margin(q) };
                if m < w.0 {
                    w = (m, q);
                }
            }
            worst.push((w.0, pc.name, w.1));
        }
        if std::env::var("DECK_OUT").is_ok() {
            for pc in &b.pieces {
                let mut out: Vec<(f32, Vec3)> = Vec::new();
                for v in &pc.mesh.v {
                    let q = Vec3::from(v.pos);
                    let m = if window(q) < 0.03 { 1.0 } else { margin(q) };
                    if m < -0.002 && !out.iter().any(|o| (o.1 - q).length() < 0.15) {
                        out.push((m, q));
                    }
                }
                for (m, q) in out.iter().take(12) {
                    println!("  {}: {m:.3} at d {:.2} x {:.2} y {:.2}", pc.name, q.z + ZN, q.x, q.y);
                }
            }
        }
        worst.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (m, name, q) in worst.iter().take(6) {
            println!("{name}: {m:.4} m in at d {:.2}, x {:.2}, y {:.2}", q.z + ZN, q.x, q.y);
        }
        let (m, name, q) = worst[0];
        // (The post covers are flat across and bridge the curved skin at their
        // ends: they may graze it by a few millimetres.)
        assert!(m > -0.008, "{name} sticks out of the skin by {:.3} m at d {:.2}, x {:.2}, y {:.2}", -m, q.z + ZN, q.x, q.y);
    }

    #[test]
    fn strings_resolve() {
        for s in STRINGS.iter().skip(1) {
            assert!(s.chars().count() <= 15, "{s} too long");
            for c in s.chars() {
                assert!(glyph(c) != 15 || c == ' ', "no glyph for {c:?} in {s}");
            }
        }
        assert_eq!(packed_string("12")[0], 0x0f0f0201);
        assert_eq!(packed_string("12")[3] >> 24, 2);
    }

    #[test]
    fn plane_shader_validates() {
        use naga::back::msl;
        let src = format!("{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}", include_str!("../../shaders/common.wgsl"), include_str!("../../shaders/plane.wgsl"), strings_wgsl(), concat!(include_str!("../../shaders/deck747.wgsl"), "\n", include_str!("../../shaders/skin747.wgsl"), "\n", include_str!("../../shaders/skindr400.wgsl"), "\n", include_str!("../../shaders/skinpa28.wgsl"), "\n", include_str!("../../shaders/skinbonanza.wgsl"), "\n", include_str!("../../shaders/skinc130.wgsl"), "\n", include_str!("../../shaders/skinb2.wgsl"), "\n", include_str!("../../shaders/skinstarship.wgsl"), "\n", include_str!("../../shaders/skinconcorde.wgsl"), "\n", include_str!("../../shaders/skinsr71.wgsl")), include_str!("../../shaders/pit18.wgsl"), include_str!("../../shaders/deck650.wgsl"), include_str!("../../shaders/deck350.wgsl"), include_str!("../../shaders/skin320.wgsl"), include_str!("../../shaders/deck380.wgsl"), include_str!("../../shaders/skin380.wgsl"), include_str!("../../shaders/deck145.wgsl"), include_str!("../../shaders/deckuh1.wgsl"), include_str!("../../shaders/skinuh1.wgsl"));
        // the generic shader, and each kind's specialised one (render.rs `specialise`).
        let mut all = vec![("plane (generic)".to_string(), src.clone())];
        all.extend((0..20).map(|k| (format!("plane #{k}"), crate::render::specialise(&src, k))));
        all.extend((0..20).map(|k| (format!("plane whole #{k}"), crate::render::specialise_whole(&src, k))));
        assert!(all[1].1.contains("const KIND: u32 = 0u;") && all[1].1.contains("const INSTR: u32 = 0u;"), "specialise found nothing to rewrite");
        for (label, src) in &all {
            let m = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{label}:\n{}", e.emit_to_string(src)));
            let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
                .validate(&m)
                .unwrap_or_else(|e| panic!("{label}:\n{}", e.emit_to_string(src)));
            let mut resources = msl::BindingMap::default();
            let (mut buf, mut tex, mut samp) = (0u8, 0u8, 0u8);
            for (_, var) in m.global_variables.iter() {
                let Some(binding) = var.binding else { continue };
                let target = match m.types[var.ty].inner {
                    naga::TypeInner::Image { .. } => { let t = msl::BindTarget { texture: Some(tex), ..Default::default() }; tex = tex.wrapping_add(1); t }
                    naga::TypeInner::Sampler { .. } => { let t = msl::BindTarget { sampler: Some(msl::BindSamplerTarget::Resource(samp)), ..Default::default() }; samp = samp.wrapping_add(1); t }
                    _ => {
                        let mutable = matches!(var.space, naga::AddressSpace::Storage { access } if access.contains(naga::StorageAccess::STORE));
                        let t = msl::BindTarget { buffer: Some(buf), mutable, ..Default::default() }; buf = buf.wrapping_add(1); t
                    }
                };
                resources.insert(binding, target);
            }
            let mut per_entry_point_map = msl::EntryPointResourceMap::default();
            for ep in &m.entry_points {
                per_entry_point_map.insert(ep.name.clone(), msl::EntryPointResources { resources: resources.clone(), immediates_buffer: None, sizes_buffer: Some(30) });
            }
            let options = msl::Options { lang_version: (2, 4), per_entry_point_map, fake_missing_bindings: false, ..Default::default() };
            for ep in &m.entry_points {
                let pipe = msl::PipelineOptions { entry_point: Some((ep.stage, ep.name.clone())), vertex_pulling_transform: false, ..Default::default() };
                let (msl_src, _) = msl::write_string(&m, &info, &options, &pipe).unwrap_or_else(|e| panic!("{label} ({}) MSL: {e}", ep.name));
                #[cfg(target_os = "macos")]
                {
                    use std::io::Write;
                    use std::process::{Command, Stdio};
                    let mut child = Command::new("xcrun")
                        .args(["-sdk", "macosx", "metal", "-x", "metal", "-std=macos-metal2.4", "-c", "-", "-o", "/dev/null"])
                        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
                        .spawn().expect("xcrun metal");
                    if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(msl_src.as_bytes()); }
                    let out = child.wait_with_output().expect("wait metal");
                    assert!(out.status.success(), "{label} ({}): Metal refuses the translated shader:\n{}", ep.name, String::from_utf8_lossy(&out.stderr));
                }
                #[cfg(not(target_os = "macos"))]
                let _ = msl_src;
            }
        }
    }

    /// The skin's paint finds the window frames by the distance its cut was
    /// made with, not by working `window747` out again: with that second
    /// evaluation in the pixel shader, its Metal build stopped discarding the
    /// skin over the windshields, and from the flight deck they were a dark
    /// sheet (b73037c; the cut's own logic was right, the rendering wasn't).
    #[test]
    fn skin_paint_reuses_the_window_cut() {
        let src = include_str!("../../shaders/plane.wgsl");
        let start = src.find("fn skin747(").expect("skin747 in plane.wgsl");
        // (The next function's start ends this one: a closing brace on its own
        // line would not be found in a checkout with CRLF line endings.)
        let len = src[start + 3..].find("\nfn ").expect("end of skin747") + 3;
        let body = &src[start..start + len];
        assert!(body.contains("wd: f32"), "skin747 takes the cut's distance");
        assert!(!body.contains("window747("), "skin747 evaluates window747 again");
    }

    #[test]
    fn flight_deck_triangle_budget() {
        // The flight deck is drawn every frame: keep its size in check, and
        // print it (`cargo test --release flight_deck_triangle -- --nocapture`).
        let mut b = Builder::default();
        build(&mut b);
        let (mut v, mut t) = (0usize, 0usize);
        for p in &b.pieces {
            v += p.mesh.v.len();
            t += p.mesh.i.len() / 3;
        }
        let ctl = ["thrust lever", "reverse lever", "speedbrake lever", "flap lever", "gear lever", "parking brake", "control column", "yoke", "autopilot disconnect", "rudder pedal", "fuel control switch"];
        let tc: usize = b.pieces.iter().filter(|p| ctl.contains(&p.name)).map(|p| p.mesh.i.len() / 3).sum();
        println!("747 flight deck: {} pieces, {v} vertices, {t} triangles ({tc} in the handled controls)", b.pieces.len());
        assert!(t < 1_500_000);
    }

    #[test]
    fn view_over_the_nose() {
        // Straight ahead from the captain's eye: the windshield, and below it
        // the glareshield; the over-the-nose view.
        let mut down = 0.0f32;
        for k in 0..400 {
            let a = -(k as f32) * 0.001;
            let d = Vec3::new(0.0, a.sin(), -a.cos());
            if sees_inside(EYE, d) {
                down = a;
                break;
            }
        }
        let mut up = 0.0f32;
        for k in 0..900 {
            let a = k as f32 * 0.001;
            let d = Vec3::new(0.0, a.sin(), -a.cos());
            if sees_inside(EYE, d) {
                up = a;
                break;
            }
        }
        println!("captain sees out from {:.1} to {:.1} deg", down.to_degrees(), up.to_degrees());
        assert!(!sees_inside(EYE, Vec3::NEG_Z), "straight ahead is not out the windshield");
        assert!(down.to_degrees() < -10.0);
    }
}
