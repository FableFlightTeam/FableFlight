//! The one DNS question the system's resolver does not put for us: NAPTR
//! records (RFC 3403), by which FlightGear's TerraSync says where its servers
//! are (fgsync.rs). Asked as FlightGear asks it (its `udns` library): straight
//! to the name servers the system is set up with, over UDP, with room for a
//! long answer (EDNS0), and over TCP if it is cut short all the same.
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

const NAPTR: u16 = 35;
const WAIT: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq)]
pub struct Naptr {
    pub order: u16,
    pub preference: u16,
    pub flags: String,
    pub service: String,
    pub regexp: String,
}

/// The name servers the system uses.
#[cfg(windows)]
fn name_servers() -> Vec<IpAddr> {
    use windows::Win32::NetworkManagement::IpHelper::{GetNetworkParams, FIXED_INFO_W2KSP1, IP_ADDR_STRING};
    let mut len = 0u32;
    // SAFETY: asked first for the size, then given a buffer of that size,
    // aligned as the struct is; the list it holds points into that buffer,
    // which outlives the walk.
    unsafe {
        let _ = GetNetworkParams(None, &mut len);
        if len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u64; (len as usize).max(size_of::<FIXED_INFO_W2KSP1>()).div_ceil(8)];
        let info = buf.as_mut_ptr().cast::<FIXED_INFO_W2KSP1>();
        if GetNetworkParams(Some(info), &mut len).0 != 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut at: *const IP_ADDR_STRING = &raw const (*info).DnsServerList;
        while !at.is_null() {
            let text: Vec<u8> = (*at).IpAddress.String.iter().map(|c| *c as u8).take_while(|c| *c != 0).collect();
            out.extend(String::from_utf8_lossy(&text).parse::<IpAddr>().ok());
            at = (*at).Next;
        }
        out
    }
}
#[cfg(not(windows))]
fn name_servers() -> Vec<IpAddr> {
    let text = std::fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    text.lines().filter_map(|l| l.trim().strip_prefix("nameserver")?.trim().parse().ok()).collect()
}

fn question(id: u16, name: &str) -> Vec<u8> {
    let mut q = Vec::new();
    // recursion wanted; one question, one additional record (EDNS0)
    for v in [id, 0x0100, 1, 0, 0, 1] {
        q.extend(v.to_be_bytes());
    }
    for label in name.split('.') {
        q.push(label.len() as u8);
        q.extend(label.as_bytes());
    }
    q.push(0);
    q.extend(NAPTR.to_be_bytes());
    q.extend(1u16.to_be_bytes());
    // OPT: root name, type 41, up to 4096 bytes over UDP, no flags, no data
    q.extend([0, 0, 41, 0x10, 0, 0, 0, 0, 0, 0, 0]);
    q
}

/// The place after a name (which may end in a pointer).
fn skip_name(d: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match *d.get(at)? {
            0 => return Some(at + 1),
            n if n & 0xc0 == 0xc0 => return Some(at + 2),
            n => at += n as usize + 1,
        }
    }
}

/// The NAPTR records of an answer, and whether it was cut short.
fn parse(id: u16, d: &[u8]) -> Option<(Vec<Naptr>, bool)> {
    let u16at = |at: usize| Some(u16::from_be_bytes([*d.get(at)?, *d.get(at + 1)?]));
    let flags = u16at(2)?;
    // (our question, an answer, no error)
    if u16at(0)? != id || flags & 0x8000 == 0 || flags & 15 != 0 {
        return None;
    }
    let cut = flags & 0x0200 != 0;
    let mut at = 12;
    for _ in 0..u16at(4)? {
        at = skip_name(d, at)? + 4;
    }
    let mut out = Vec::new();
    for _ in 0..u16at(6)? {
        let Some(h) = skip_name(d, at) else { break };
        let (Some(kind), Some(len)) = (u16at(h), u16at(h + 8)) else { break };
        let Some(r) = d.get(h + 10..h + 10 + len as usize) else { break };
        at = h + 10 + len as usize;
        if kind != NAPTR || r.len() < 4 {
            continue;
        }
        let mut p = 4;
        let mut text = || {
            let n = *r.get(p)? as usize;
            let s = r.get(p + 1..p + 1 + n)?;
            p += n + 1;
            Some(String::from_utf8_lossy(s).into_owned())
        };
        if let (Some(flags), Some(service), Some(regexp)) = (text(), text(), text()) {
            out.push(Naptr { order: u16::from_be_bytes([r[0], r[1]]), preference: u16::from_be_bytes([r[2], r[3]]), flags, service, regexp });
        }
    }
    Some((out, cut))
}

fn ask(server: IpAddr, name: &str) -> std::io::Result<Vec<Naptr>> {
    let bad = || std::io::Error::other("no usable answer");
    let id = rand_id();
    let q = question(id, name);
    let to = SocketAddr::new(server, 53);
    let s = UdpSocket::bind(if server.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" })?;
    s.connect(to)?;
    s.set_read_timeout(Some(WAIT))?;
    s.send(&q)?;
    let mut buf = [0u8; 4096];
    let n = s.recv(&mut buf)?;
    let (found, cut) = parse(id, &buf[..n]).ok_or_else(bad)?;
    if !cut {
        return Ok(found);
    }
    let mut t = TcpStream::connect_timeout(&to, WAIT)?;
    t.set_read_timeout(Some(WAIT))?;
    t.write_all(&[&(q.len() as u16).to_be_bytes()[..], &q].concat())?;
    let mut len = [0u8; 2];
    t.read_exact(&mut len)?;
    let mut d = vec![0u8; u16::from_be_bytes(len) as usize];
    t.read_exact(&mut d)?;
    Ok(parse(id, &d).ok_or_else(bad)?.0)
}

/// A number an outsider cannot guess, so that they cannot answer for the server.
fn rand_id() -> u16 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish() as u16
}

/// The NAPTR records of a name, from the first of the system's name servers to answer.
pub fn naptr(name: &str) -> Vec<Naptr> {
    for s in name_servers() {
        match ask(s, name) {
            Ok(r) if !r.is_empty() => return r,
            Ok(_) => log::debug!("dns {s}: no NAPTR records for {name}"),
            Err(e) => log::debug!("dns {s}: {e}"),
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(id: u16, flags: u16) -> Vec<u8> {
        let mut d: Vec<u8> = [id, flags, 1, 1, 0, 0].iter().flat_map(|v| v.to_be_bytes()).collect();
        d.extend(b"\x01a\x03org\x00\x00\x23\x00\x01");
        let mut r: Vec<u8> = vec![0, 50, 0, 10];
        for t in ["U", "ws20", "!^.*$!https://x.org/!"] {
            r.push(t.len() as u8);
            r.extend(t.as_bytes());
        }
        r.push(0);
        d.extend(b"\xc0\x0c\x00\x23\x00\x01\x00\x00\x00\x3c");
        d.extend((r.len() as u16).to_be_bytes());
        d.extend(r);
        d
    }

    #[test]
    fn a_naptr_answer_is_read() {
        let (r, cut) = parse(7, &answer(7, 0x8180)).unwrap();
        assert_eq!(r, [Naptr { order: 50, preference: 10, flags: "U".into(), service: "ws20".into(), regexp: "!^.*$!https://x.org/!".into() }]);
        assert!(!cut && parse(7, &answer(7, 0x8380)).unwrap().1);
    }

    #[test]
    fn broken_or_foreign_answers_are_not_taken() {
        let d = answer(7, 0x8180);
        assert!(parse(8, &d).is_none(), "another question's");
        assert!(parse(7, &answer(7, 0x8183)).is_none(), "no such name");
        for n in 0..d.len() {
            assert!(parse(7, &d[..n]).is_none_or(|r| r.0.is_empty()), "cut at {n}");
        }
    }
}
