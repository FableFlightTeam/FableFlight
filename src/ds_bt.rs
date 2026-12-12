//! DualSense over Bluetooth on macOS.
//!
//! Over Bluetooth macOS switches the DualSense to its full report (0x31) as
//! soon as the system's game controller service sees it. gilrs only reads the
//! HID elements of the basic report (0x01), which the pad then never sends, so
//! every stick, trigger and button reads 0 (gilrs issue #184). This reads the
//! 0x31 reports straight from IOKit and feeds them to gilrs as ordinary events,
//! so the rest of the input code sees a normal pad. Over USB the pad keeps
//! sending 0x01 and nothing here fires.
//!
//! ponytail: one DualSense; with two over Bluetooth both feed the first one gilrs lists.

use gilrs::{Axis, Button, Event, EventType, Gilrs};
use std::ffi::c_void;
use std::sync::{Mutex, Once};

const VID: i32 = 0x054c;
const PIDS: [i32; 2] = [0x0ce6, 0x0df2]; // DualSense, DualSense Edge

/// The latest 0x31 report: bytes 2..12 (sticks, triggers, counter, buttons).
static LATEST: Mutex<Option<[u8; 10]>> = Mutex::new(None);

/// What was last sent to gilrs, to send only changes.
static SENT: Mutex<Option<Snap>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq, Default)]
struct Snap {
    axes: [f32; 4],
    trig: [f32; 2],
    btns: u32,
}

const BUTTONS: [Button; 15] = [
    Button::West, Button::South, Button::East, Button::North, // square, cross, circle, triangle
    Button::LeftTrigger, Button::RightTrigger, Button::LeftTrigger2, Button::RightTrigger2,
    Button::Select, Button::Start, Button::LeftThumb, Button::RightThumb, Button::Mode,
    Button::DPadUp, Button::DPadDown,
];
const DPAD_LR: [Button; 2] = [Button::DPadLeft, Button::DPadRight];

fn parse(r: &[u8; 10]) -> Snap {
    let s = |v: u8| ((v as f32 - 127.5) / 127.5).clamp(-1.0, 1.0);
    // r[0..4] sticks, r[4..6] L2/R2, r[6] counter, r[7..10] buttons
    let (b0, b1, b2) = (r[7] as u32, r[8] as u32, r[9] as u32);
    let mut btns = (b0 >> 4) & 0xf; // square cross circle triangle
    btns |= (b1 & 0x0f) << 4; // L1 R1 L2 R2
    btns |= ((b1 >> 4) & 1) << 8; // create
    btns |= ((b1 >> 5) & 1) << 9; // options
    btns |= ((b1 >> 6) & 1) << 10; // L3
    btns |= ((b1 >> 7) & 1) << 11; // R3
    btns |= (b2 & 1) << 12; // PS
    // hat: 0 = up, clockwise, 8 = centred
    let (up, right, down, left) = match b0 & 0xf {
        0 => (1, 0, 0, 0), 1 => (1, 1, 0, 0), 2 => (0, 1, 0, 0), 3 => (0, 1, 1, 0),
        4 => (0, 0, 1, 0), 5 => (0, 0, 1, 1), 6 => (0, 0, 0, 1), 7 => (1, 0, 0, 1),
        _ => (0, 0, 0, 0),
    };
    btns |= up << 13 | down << 14 | left << 15 | right << 16;
    Snap { axes: [s(r[0]), -s(r[1]), s(r[2]), -s(r[3])], trig: [r[4] as f32 / 255.0, r[5] as f32 / 255.0], btns }
}

/// Queue the pad's state, if it changed, as gilrs events. Call before draining gilrs.
pub fn pump(g: &mut Gilrs) {
    let mut sent = SENT.lock().unwrap();
    {
        start();
        let Some(raw) = *LATEST.lock().unwrap() else { return };
        let Some((id, pad)) = g.gamepads().find(|(_, p)| p.vendor_id() == Some(VID as u16) && p.product_id().is_some_and(|p| PIDS.contains(&(p as i32)))) else {
            *sent = None; // gone or reopened: send everything again when it is back
            return;
        };
        let now = parse(&raw);
        let old = sent.unwrap_or_default();
        if *sent == Some(now) {
            return;
        }
        let mut evs = Vec::new();
        for (i, a) in [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY].into_iter().enumerate() {
            if let (Some(code), true) = (pad.axis_code(a), sent.is_none() || now.axes[i] != old.axes[i]) {
                evs.push(EventType::AxisChanged(a, now.axes[i], code));
            }
        }
        for (i, (b, z)) in [(Button::LeftTrigger2, Axis::LeftZ), (Button::RightTrigger2, Axis::RightZ)].into_iter().enumerate() {
            if sent.is_some() && now.trig[i] == old.trig[i] {
                continue;
            }
            if let Some(code) = pad.button_code(b) {
                evs.push(EventType::ButtonChanged(b, now.trig[i], code));
            } else if let Some(code) = pad.axis_code(z) {
                evs.push(EventType::AxisChanged(z, now.trig[i] * 2.0 - 1.0, code));
            }
        }
        for (i, b) in BUTTONS.iter().chain(DPAD_LR.iter()).enumerate() {
            let (was, is) = (old.btns >> i & 1 == 1, now.btns >> i & 1 == 1);
            if was == is {
                continue;
            }
            if let Some(code) = pad.button_code(*b) {
                evs.push(if is { EventType::ButtonPressed(*b, code) } else { EventType::ButtonReleased(*b, code) });
            }
        }
        *sent = Some(now);
        for e in evs {
            g.insert_event(Event::new(id, e));
        }
    }
}

// --- IOKit: a run loop thread that keeps LATEST up to date ---

type CFTypeRef = *const c_void;
#[link(name = "IOKit", kind = "framework")]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFAllocatorDefault: CFTypeRef;
    static kCFRunLoopDefaultMode: CFTypeRef;
    fn IOHIDManagerCreate(alloc: CFTypeRef, opts: u32) -> CFTypeRef;
    fn IOHIDManagerSetDeviceMatching(m: CFTypeRef, dict: CFTypeRef);
    fn IOHIDManagerRegisterDeviceMatchingCallback(m: CFTypeRef, cb: extern "C" fn(*mut c_void, i32, *mut c_void, CFTypeRef), ctx: *mut c_void);
    fn IOHIDManagerScheduleWithRunLoop(m: CFTypeRef, rl: CFTypeRef, mode: CFTypeRef);
    fn IOHIDManagerOpen(m: CFTypeRef, opts: u32) -> i32;
    fn IOHIDDeviceGetProperty(d: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
    fn IOHIDDeviceRegisterInputReportCallback(d: CFTypeRef, buf: *mut u8, len: isize, cb: extern "C" fn(*mut c_void, i32, *mut c_void, u32, u32, *mut u8, isize), ctx: *mut c_void);
    fn CFRunLoopGetCurrent() -> CFTypeRef;
    fn CFRunLoopRun();
    fn CFStringCreateWithCString(alloc: CFTypeRef, s: *const u8, enc: u32) -> CFTypeRef;
    fn CFNumberGetValue(n: CFTypeRef, ty: i32, out: *mut c_void) -> bool;
}

fn cfstr(s: &str) -> CFTypeRef {
    let c = std::ffi::CString::new(s).unwrap();
    unsafe { CFStringCreateWithCString(kCFAllocatorDefault, c.as_ptr() as *const u8, 0x0800_0100) }
}

fn prop_i32(d: CFTypeRef, key: &str) -> Option<i32> {
    let n = unsafe { IOHIDDeviceGetProperty(d, cfstr(key)) };
    let mut v = 0i32;
    (!n.is_null() && unsafe { CFNumberGetValue(n, 3, &mut v as *mut i32 as *mut c_void) }).then_some(v)
}

extern "C" fn on_report(_: *mut c_void, _: i32, _: *mut c_void, _ty: u32, id: u32, rep: *mut u8, len: isize) {
    if id != 0x31 || len < 12 {
        return;
    }
    let r = unsafe { std::slice::from_raw_parts(rep, len as usize) };
    let mut b = [0u8; 10];
    b.copy_from_slice(&r[2..12]);
    *LATEST.lock().unwrap() = Some(b);
}

extern "C" fn on_device(_: *mut c_void, _: i32, _: *mut c_void, d: CFTypeRef) {
    if prop_i32(d, "VendorID") != Some(VID) || !prop_i32(d, "ProductID").is_some_and(|p| PIDS.contains(&p)) {
        return;
    }
    log::info!("dualsense: reading its Bluetooth reports directly");
    // one buffer per device, kept for the life of the process
    let buf = Box::leak(Box::new([0u8; 128]));
    unsafe { IOHIDDeviceRegisterInputReportCallback(d, buf.as_mut_ptr(), buf.len() as isize, on_report, std::ptr::null_mut()) };
}

fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = std::thread::Builder::new().name("dualsense-bt".into()).spawn(|| unsafe {
            let m = IOHIDManagerCreate(kCFAllocatorDefault, 0);
            // NULL matching = every HID device; on_device keeps the DualSense only.
            IOHIDManagerSetDeviceMatching(m, std::ptr::null());
            IOHIDManagerRegisterDeviceMatchingCallback(m, on_device, std::ptr::null_mut());
            IOHIDManagerScheduleWithRunLoop(m, CFRunLoopGetCurrent(), kCFRunLoopDefaultMode);
            let r = IOHIDManagerOpen(m, 0);
            if r != 0 {
                log::warn!("dualsense: IOHIDManagerOpen failed: {r:#x}");
            }
            CFRunLoopRun();
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_rest_and_cross_and_dpad() {
        // values seen from a pad at rest: LX 7e LY 80 RX 80 RY 7e, hat 8
        let rest = parse(&[0x7e, 0x80, 0x80, 0x7e, 0, 0, 1, 0x08, 0, 0]);
        assert!(rest.axes.iter().all(|a| a.abs() < 0.02) && rest.btns == 0);
        let s = parse(&[0, 0, 0xff, 0xff, 0xff, 0, 1, 0x20 | 0x2, 0x01, 0x01]);
        assert_eq!(s.axes[0], -1.0); // left stick full left
        assert_eq!(s.axes[1], 1.0); // pushed up reads positive
        assert_eq!(s.trig[0], 1.0);
        assert!(s.btns & 1 << 1 != 0); // cross = South
        assert!(s.btns & 1 << 4 != 0); // L1
        assert!(s.btns & 1 << 12 != 0); // PS
        assert!(s.btns & 1 << 16 != 0); // hat 2 = right
    }
}
