//! FlightGear's scenery objects, downloaded as FlightGear's own TerraSync
//! does it (simgear `scene/tsync/terrasync.cxx`, `io/HTTPRepository.cxx`):
//! a folder per 1 x 1 degree tile, `Objects/e000n40/e002n41`, whose
//! `.dirindex` lists each file with its SHA-1 and size. Files we lack, or
//! whose SHA-1 differs, are fetched; the rest is read from the disk cache.
//!
//! The server is found as TerraSync finds it: a DNS NAPTR query (dns.rs) on
//! terrasync.flightgear.org, whose records of service `ws20` name the servers.
//! Should that fail, SourceForge's copy of the scenery is used.
//!
//! Nothing of this is in the game or its repository: the models are under the
//! GNU GPL v2 or later and are the player's own download.
use crate::dns::Naptr;
use crate::fetch::Fetcher;
use anyhow::{anyhow, Result};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const DOMAIN: &str = "terrasync.flightgear.org";
const SERVICE: &str = "ws20";
const RESERVE: &str = "https://flightgear.sourceforge.net/scenery";
/// Files fetched at once.
const FETCHES: usize = 6;
/// What a model is made of; anything else listed is left on the server.
const KINDS: [&str; 7] = ["stg", "ac", "xml", "png", "rgb", "rgba", "jpg"];
/// Largest file taken (bytes).
const MAX_FILE: u64 = 32 << 20;

/// A 1 x 1 degree tile by its south-west corner (degrees).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tile {
    pub lon: i32,
    pub lat: i32,
}

impl Tile {
    pub fn at(lat: f64, lon: f64) -> Tile {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        Tile { lon: lon.floor() as i32, lat: lat.floor().clamp(-90.0, 89.0) as i32 }
    }
    /// Its folder, as FlightGear names it: `e000n40/e002n41`, `w130n30/w123n37`.
    pub fn path(self) -> String {
        let name = |lon: i32, lat: i32| format!("{}{:03}{}{:02}", if lon < 0 { 'w' } else { 'e' }, lon.abs(), if lat < 0 { 's' } else { 'n' }, lat.abs());
        format!("{}/{}", name(self.lon.div_euclid(10) * 10, self.lat.div_euclid(10) * 10), name(self.lon, self.lat))
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    name: String,
    sha1: String,
}

/// The files of a `.dirindex` that we want (`f:name:sha1:size` lines). A name
/// that is more than a bare file name is not taken.
fn parse_index(text: &str) -> Vec<Entry> {
    let entry = |l: &str| {
        let mut w = l.trim().split(':');
        let (kind, name, sha1, size) = (w.next()?, w.next()?, w.next()?, w.next()?);
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        let ok = kind == "f"
            && w.next().is_none()
            && !name.starts_with('.')
            && !name.contains(['/', '\\'])
            && KINDS.contains(&ext.as_str())
            && sha1.len() == 40
            && sha1.bytes().all(|b| b.is_ascii_hexdigit())
            && size.parse::<u64>().is_ok_and(|s| s <= MAX_FILE);
        ok.then(|| Entry { name: name.into(), sha1: sha1.to_ascii_lowercase() })
    };
    text.lines().filter_map(entry).collect()
}

/// The server to use, of those the records name: of the lowest order, one at
/// random weighted by preference (`pick` in 0..1), as TerraSync chooses.
fn choose(records: &[Naptr], pick: f64) -> Option<String> {
    let ours: Vec<&Naptr> = records.iter().filter(|r| r.service == SERVICE && r.flags.eq_ignore_ascii_case("u")).collect();
    let order = ours.iter().map(|r| r.order).min()?;
    // (the only form TerraSync takes: the whole name replaced by an address)
    let url = |r: &Naptr| {
        let u = r.regexp.strip_prefix("!^.*$!")?.strip_suffix('!')?.trim_end_matches('/');
        (u.starts_with("https://") || u.starts_with("http://")).then(|| u.to_string())
    };
    let urls: Vec<(f64, String)> = ours.iter().filter(|r| r.order == order).filter_map(|r| Some((r.preference.max(1) as f64, url(r)?))).collect();
    let mut left = pick * urls.iter().map(|u| u.0).sum::<f64>();
    for (w, u) in &urls {
        left -= w;
        if left < 0.0 {
            return Some(u.clone());
        }
    }
    urls.last().map(|u| u.1.clone())
}

/// The servers to try in turn.
pub fn servers() -> Vec<String> {
    servers_from(&crate::dns::naptr(DOMAIN))
}

fn servers_from(records: &[Naptr]) -> Vec<String> {
    let mut out = Vec::new();
    match choose(records, fastrand()) {
        Some(s) => {
            log::info!("FlightGear scenery: {DOMAIN} names {s}");
            out.push(s);
        }
        None => log::warn!("FlightGear scenery: {DOMAIN} did not answer, using {RESERVE}"),
    }
    out.push(RESERVE.into());
    out
}

fn fastrand() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    (std::collections::hash_map::RandomState::new().build_hasher().finish() >> 11) as f64 / (1u64 << 53) as f64
}

fn sha1(data: &[u8]) -> String {
    // (what TerraSync's indexes are written in; it guards against broken downloads)
    ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, data).as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn write(path: &Path, data: &[u8]) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    std::fs::write(&tmp, data)?;
    Ok(std::fs::rename(&tmp, path)?)
}

/// A file name in a URL: some of the models' have spaces and the like.
fn escape(name: &str) -> String {
    name.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn not_found(e: &anyhow::Error) -> bool {
    matches!(e.downcast_ref::<ureq::Error>(), Some(ureq::Error::StatusCode(404 | 410)))
}

/// Where a tile is kept in the disk cache.
pub fn folder(root: &Path, tile: Tile) -> PathBuf {
    root.join("fgscenery").join("Objects").join(tile.path())
}

/// Bring a tile's folder up to date. `Ok(true)`: complete; `Ok(false)`: given
/// up part way because `go_on` said so, or some files did not come (what is
/// there can be used, and the rest asked for again).
pub fn sync(net: &Fetcher, servers: &[String], tile: Tile, go_on: &(dyn Fn() -> bool + Sync)) -> Result<bool> {
    let dir = folder(&net.root, tile);
    let index_file = dir.join(".dirindex");
    let mut fresh = None;
    let mut gone = 0;
    let mut err = anyhow!("no server");
    for s in servers {
        let base = format!("{s}/Objects/{}", tile.path());
        match net.get(&format!("{base}/.dirindex")) {
            Ok(d) => {
                let text = String::from_utf8_lossy(&d).into_owned();
                // (a server's error page is no index)
                if text.starts_with("version:") {
                    fresh = Some((base, text));
                    break;
                }
                err = anyhow!("{s}: not an index");
            }
            Err(e) => {
                gone += not_found(&e) as usize;
                err = e;
            }
        }
    }
    let Some((base, text)) = fresh else {
        // Open sea, mostly: there is no such tile.
        if gone == servers.len() {
            return Ok(true);
        }
        return Err(err);
    };
    std::fs::create_dir_all(&dir)?;
    let want = parse_index(&text);
    // A list of objects the server has dropped must not be read again.
    for e in std::fs::read_dir(&dir)?.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".stg") && !want.iter().any(|w| w.name == name) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let (next, bad, got, bytes) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let first_err: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..FETCHES {
            s.spawn(|| {
                while let Some(w) = want.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if !go_on() {
                        bad.fetch_add(1, Ordering::Relaxed);
                        return;
                    }
                    let path = dir.join(&w.name);
                    if std::fs::read(&path).is_ok_and(|d| sha1(&d) == w.sha1) {
                        continue;
                    }
                    let res = net.get(&format!("{base}/{}", escape(&w.name))).and_then(|d| {
                        if sha1(&d) != w.sha1 {
                            return Err(anyhow!("damaged on the way"));
                        }
                        write(&path, &d)?;
                        Ok(d.len())
                    });
                    match res {
                        Ok(n) => {
                            got.fetch_add(1, Ordering::Relaxed);
                            bytes.fetch_add(n, Ordering::Relaxed);
                        }
                        Err(e) => {
                            bad.fetch_add(1, Ordering::Relaxed);
                            first_err.lock().get_or_insert_with(|| format!("{}: {e}", w.name));
                        }
                    }
                }
            });
        }
    });
    let (bad, got) = (bad.into_inner(), got.into_inner());
    if let Some(e) = first_err.into_inner() {
        log::warn!("FlightGear scenery {}: {bad} files did not come ({e})", tile.path());
    }
    let _ = write(&index_file, text.as_bytes());
    log::info!("FlightGear scenery {}: {} files, {got} downloaded ({:.1} MB)", tile.path(), want.len(), bytes.into_inner() as f64 / 1e6);
    Ok(bad == 0)
}

/// Where the shared models are kept in the disk cache.
pub fn models(root: &Path) -> PathBuf {
    root.join("fgscenery").join("Models")
}

/// The indexes of the shared models' folders read so far, by folder: each
/// file's SHA-1, and the address of the folder it came from.
#[derive(Default)]
pub struct Shared {
    index: HashMap<String, (String, HashMap<String, String>)>,
    done: HashSet<String>,
}

impl Shared {
    /// Bring these shared models (`Industrial/tank.xml`) up to date, each with
    /// the mesh and the textures it names: their folders hold hundreds of
    /// others, which stay on the server. `parts` says what a file names.
    /// Returns whether anything new is there to be read, and whether all is.
    pub fn sync(&mut self, net: &Fetcher, servers: &[String], files: &[String], go_on: &(dyn Fn() -> bool + Sync), parts: &(dyn Fn(&str, &[u8]) -> Vec<String> + Sync)) -> (bool, bool) {
        let todo: Vec<&String> = files.iter().filter(|f| !self.done.contains(*f)).collect();
        let mut whole = true;
        for folder in todo.iter().filter_map(|f| Some(f.rsplit_once('/')?.0)).collect::<HashSet<_>>() {
            if self.index.contains_key(folder) || !go_on() {
                continue;
            }
            let found = servers.iter().find_map(|s| {
                let base = format!("{s}/Models/{folder}");
                let text = String::from_utf8_lossy(&net.get(&format!("{base}/.dirindex")).ok()?).into_owned();
                text.starts_with("version:").then(|| (base, parse_index(&text).into_iter().map(|e| (e.name, e.sha1)).collect()))
            });
            match found {
                Some(i) => _ = self.index.insert(folder.into(), i),
                None => {
                    log::warn!("FlightGear scenery: no index of Models/{folder}");
                    whole = false;
                }
            }
        }
        let (next, bytes, index) = (AtomicUsize::new(0), AtomicUsize::new(0), &self.index);
        // (two models may share a texture: the first to ask fetches it)
        let taken: Mutex<HashSet<String>> = Mutex::default();
        let (got, bad): (Mutex<Vec<String>>, Mutex<Vec<String>>) = Default::default();
        let bring = |file: &str| -> Result<()> {
            let (folder, name) = file.rsplit_once('/').ok_or_else(|| anyhow!("no folder"))?;
            let (base, sums) = index.get(folder).ok_or_else(|| anyhow!("no index"))?;
            let dir = models(&net.root).join(folder);
            std::fs::create_dir_all(&dir)?;
            let mut left = vec![name.to_string()];
            while let Some(n) = left.pop() {
                // (one the server lacks is missed when the model is read)
                let Some(sum) = sums.get(&n) else { continue };
                if !taken.lock().insert(format!("{folder}/{n}")) {
                    continue;
                }
                let path = dir.join(&n);
                let data = match std::fs::read(&path) {
                    Ok(d) if sha1(&d) == *sum => d,
                    _ => {
                        let d = net.get(&format!("{base}/{}", escape(&n)))?;
                        if sha1(&d) != *sum {
                            return Err(anyhow!("{n}: damaged on the way"));
                        }
                        write(&path, &d)?;
                        bytes.fetch_add(d.len(), Ordering::Relaxed);
                        d
                    }
                };
                left.extend(parts(&n, &data));
            }
            Ok(())
        };
        std::thread::scope(|s| {
            for _ in 0..FETCHES {
                s.spawn(|| {
                    while let Some(f) = todo.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| go_on()) {
                        match bring(f) {
                            Ok(()) => got.lock().push(f.to_string()),
                            Err(e) => bad.lock().push(format!("{f}: {e}")),
                        }
                    }
                });
            }
        });
        let (got, bad) = (got.into_inner(), bad.into_inner());
        if let Some(b) = bad.first() {
            log::warn!("FlightGear scenery: {} shared models did not come ({b})", bad.len());
        }
        whole &= got.len() == todo.len();
        if !todo.is_empty() {
            log::info!("FlightGear scenery: {} of {} shared models ready, {:.1} MB downloaded", got.len(), todo.len(), bytes.into_inner() as f64 / 1e6);
        }
        let news = !got.is_empty();
        // (a file that failed may be a texture another model counted on: with
        // any failure all are gone over again, which costs only reading)
        if bad.is_empty() {
            self.done.extend(got);
        }
        (news, whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_are_named_as_flightgear_names_them() {
        assert_eq!(Tile::at(41.40, 2.17).path(), "e000n40/e002n41");
        assert_eq!(Tile::at(37.62, -122.38).path(), "w130n30/w123n37");
        assert_eq!(Tile::at(-33.95, 151.18).path(), "e150s40/e151s34");
        assert_eq!(Tile::at(51.47, -0.45).path(), "w010n50/w001n51");
        assert_eq!(Tile::at(0.5, 180.5).path(), "w180n00/w180n00");
    }

    #[test]
    fn an_index_cannot_name_a_file_outside_the_folder() {
        let h = "1fd0532b4b0986afaa146b2e066bb4d378d207a5";
        let t = format!("version:1\npath:Objects/e000n40/e002n41\nf:a.stg:{h}:27\nf:../b.ac:{h}:1\nf:c\\d.ac:{h}:1\nf:.x.ac:{h}:1\nf:run.exe:{h}:1\nf:e.ac:nothash:1\nf:big.png:{h}:99999999999\nd:sub:{h}\nf:Mapa 1.PNG:{h}:5\r\n");
        let names: Vec<String> = parse_index(&t).into_iter().map(|e| e.name).collect();
        assert_eq!(names, ["a.stg", "Mapa 1.PNG"]);
        assert_eq!(escape("Mapa 1.PNG"), "Mapa%201.PNG");
    }

    #[test]
    fn the_server_is_chosen_as_terrasync_does() {
        let r = |order, preference, service: &str, regexp: &str| Naptr { order, preference, flags: "U".into(), service: service.into(), regexp: regexp.into() };
        let all = [r(100, 50, "ws20", "!^.*$!https://late.org/!"), r(50, 10, "ws20", "!^.*$!https://a.org/!"), r(50, 30, "ws20", "!^.*$!https://b.org//!"), r(10, 50, "o2c", "!^.*$!https://other.org/!")];
        assert_eq!(choose(&all, 0.1).as_deref(), Some("https://a.org"));
        assert_eq!(choose(&all, 0.9).as_deref(), Some("https://b.org"));
        assert_eq!(choose(&all[3..], 0.5), None);
        assert_eq!(choose(&[r(1, 1, "ws20", "!x!file:///c!")], 0.5), None);
    }

    /// Downloads: `cargo test the_reserve_serves -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn the_reserve_serves_when_the_domain_does_not_answer() {
        let servers = servers_from(&[]);
        assert_eq!(servers, [RESERVE]);
        let root = std::env::temp_dir().join(format!("fgsync-test-{}", std::process::id()));
        let net = Fetcher::new(root.clone(), false);
        let tile = Tile { lon: 1, lat: 41 };
        assert!(sync(&net, &servers, tile, &|| true).unwrap());
        assert!(std::fs::read_dir(folder(&root, tile)).unwrap().count() > 10);
        let file = ["Industrial/HC-Tank.ac".to_string()];
        assert_eq!(Shared::default().sync(&net, &servers, &file, &|| true, &|_, _| Vec::new()), (true, true));
        assert!(models(&root).join(&file[0]).is_file());
        // (this test's own folder, made above)
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sha1_is_the_usual_one() {
        assert_eq!(sha1(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
