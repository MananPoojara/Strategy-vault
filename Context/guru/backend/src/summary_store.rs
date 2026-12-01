//! PERF item 1 (user top priority, 1 Dec 2026): precomputed summaries. Std only. Touches no calculation.
//! Layout, keys and staleness rules: authors/perf-1201/item1-layout.md (K2). Summary:
//! - `VAULT_CAPTURE_DIR` (unset = feature off) is the `current` symlink itself (`<live-root>/current` -> `sets/<name>`), pointing at a set holding
//!   `STAMP.json` (binary sha256 + data stamps), `INDEX.json` (key, region, file, sha256, bytes) and `bodies/NNNN.json` (the exact bytes of
//!   a captured /api/guru/<owner>/summary response).
//! - A request whose normalized key (path + `?` + decoded parameters sorted by name, joined `name=value&...`) equals an INDEX entry of this
//!   engine's region is answered from that file. Everything else computes live through the job table, unchanged.
//! - A set is used only if its binary hash equals the hash of this executable and its data stamp for this region equals the stamp the engine
//!   took at startup, before loading the data (so the 21:00 nightly update or a new binary switches the store off at once, with no clock).
//! - `current` is resolved at request time (one readlink), a changed target is parsed once; an install therefore needs no restart.
//! Any failure (missing link, bad JSON, mismatch, unreadable or wrongly sized body) falls back to live compute.
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

// ---------------------------------------------------------------- SHA-256 (FIPS 180-4), std only
const K: [u32; 64] = [
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
pub struct Sha256 { h: [u32; 8], buf: [u8; 64], n: usize, len: u64 }
impl Sha256 {
    pub fn new() -> Self { Sha256 { h: [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19], buf: [0; 64], n: 0, len: 0 } }
    fn block(h: &mut [u32; 8], b: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([b[4*i], b[4*i+1], b[4*i+2], b[4*i+3]]); }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let [mut a, mut bb, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
        for i in 0..64 {
            let t1 = hh.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let t2 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add((a & bb) ^ (a & c) ^ (bb & c));
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = bb; bb = a; a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, bb, c, d, e, f, g, hh]) { *x = x.wrapping_add(y); }
    }
    pub fn update(&mut self, mut data: &[u8]) {
        self.len += data.len() as u64;
        if self.n > 0 {
            let take = (64 - self.n).min(data.len());
            self.buf[self.n..self.n + take].copy_from_slice(&data[..take]);
            self.n += take; data = &data[take..];
            if self.n == 64 { let b = self.buf; Self::block(&mut self.h, &b); self.n = 0; }
        }
        while data.len() >= 64 { Self::block(&mut self.h, &data[..64]); data = &data[64..]; }
        if !data.is_empty() { self.buf[..data.len()].copy_from_slice(data); self.n = data.len(); }
    }
    pub fn hex(mut self) -> String {
        let bits = self.len * 8;
        let mut pad = vec![0x80u8]; while (self.len as usize + pad.len()) % 64 != 56 { pad.push(0); }
        pad.extend_from_slice(&bits.to_be_bytes());
        let len = self.len; self.update(&pad); self.len = len;
        self.h.iter().map(|x| format!("{x:08x}")).collect()
    }
}
pub fn sha256_hex(data: &[u8]) -> String { let mut s = Sha256::new(); s.update(data); s.hex() }
fn sha256_file(path: &str) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let (mut s, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop { let n = f.read(&mut buf).ok()?; if n == 0 { break; } s.update(&buf[..n]); }
    Some(s.hex())
}

// ---------------------------------------------------------------- startup identity: binary hash + data stamp (stamp.py definition)
/// sha256 of "csv\t<size>\t<mtime_ns>\n" for the price file, then "vix/<name>\t<size>\t<mtime_ns>\n" for each regular file directly inside
/// the volatility folder, sorted by name (metadata follows symlinks). Taken once at startup, before the data is loaded.
pub fn data_stamp(csv: &str, vix_dir: &str) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let line = |role: &str, m: &std::fs::Metadata| format!("{role}\t{}\t{}\n", m.len(), m.mtime() as i128 * 1_000_000_000 + m.mtime_nsec() as i128);
    let mut text = line("csv", &std::fs::metadata(csv).ok()?);
    let mut names: Vec<String> = std::fs::read_dir(vix_dir).map(|d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default();
    names.sort();
    for n in names { if let Ok(m) = std::fs::metadata(PathBuf::from(vix_dir).join(&n)) { if m.is_file() { text += &line(&format!("vix/{n}"), &m); } } }
    Some(sha256_hex(text.as_bytes()))
}

// ---------------------------------------------------------------- minimal JSON (objects/arrays of strings, numbers, null, bool)
#[derive(Debug, Clone, PartialEq)]
pub enum J { Str(String), Num(f64), Arr(Vec<J>), Obj(Vec<(String, J)>), Other }
impl J {
    fn get(&self, k: &str) -> Option<&J> { if let J::Obj(v) = self { v.iter().find(|(n, _)| n == k).map(|(_, x)| x) } else { None } }
    fn str(&self) -> Option<&str> { if let J::Str(s) = self { Some(s) } else { None } }
    fn num(&self) -> Option<f64> { if let J::Num(n) = self { Some(*n) } else { None } }
}
struct P<'a> { s: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn eat(&mut self, c: u8) -> Option<()> { self.ws(); if self.s.get(self.i) == Some(&c) { self.i += 1; Some(()) } else { None } }
    fn hex4(&mut self) -> Option<u32> { let h = std::str::from_utf8(self.s.get(self.i..self.i + 4)?).ok()?; self.i += 4; u32::from_str_radix(h, 16).ok() }
    fn string(&mut self) -> Option<String> {
        self.eat(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.s.get(self.i)?; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.s.get(self.i)?; self.i += 1;
                    let ch = match e {
                        b'"' => '"', b'\\' => '\\', b'/' => '/', b'b' => '\u{8}', b'f' => '\u{c}', b'n' => '\n', b'r' => '\r', b't' => '\t',
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) {
                                if self.s.get(self.i..self.i + 2) != Some(b"\\u") { return None; }
                                self.i += 2; let lo = self.hex4()?;
                                u = 0x10000 + ((u - 0xD800) << 10) + (lo.checked_sub(0xDC00)?);
                            }
                            char::from_u32(u)?
                        }
                        _ => return None,
                    };
                    let mut b = [0u8; 4]; out.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).ok()
    }
    fn value(&mut self, depth: u32) -> Option<J> {
        if depth > 16 { return None; }
        self.ws();
        match *self.s.get(self.i)? {
            b'"' => self.string().map(J::Str),
            b'[' => {
                self.i += 1; let mut v = vec![];
                if self.eat(b']').is_some() { return Some(J::Arr(v)); }
                loop { v.push(self.value(depth + 1)?); if self.eat(b',').is_some() { continue; } self.eat(b']')?; return Some(J::Arr(v)); }
            }
            b'{' => {
                self.i += 1; let mut v = vec![];
                if self.eat(b'}').is_some() { return Some(J::Obj(v)); }
                loop { let k = self.string()?; self.eat(b':')?; v.push((k, self.value(depth + 1)?)); if self.eat(b',').is_some() { continue; } self.eat(b'}')?; return Some(J::Obj(v)); }
            }
            b't' | b'f' | b'n' => { let w = if self.s[self.i..].starts_with(b"true") { 4 } else if self.s[self.i..].starts_with(b"false") { 5 } else if self.s[self.i..].starts_with(b"null") { 4 } else { return None }; self.i += w; Some(J::Other) }
            _ => {
                let st = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') { self.i += 1; }
                std::str::from_utf8(&self.s[st..self.i]).ok()?.parse().ok().map(J::Num)
            }
        }
    }
}
pub fn parse_json(text: &[u8]) -> Option<J> { let mut p = P { s: text, i: 0 }; let v = p.value(0)?; p.ws(); (p.i == text.len()).then_some(v) }

// ---------------------------------------------------------------- the store
/// The normalized request key: path, '?', then the decoded parameters sorted by name, `name=value` joined by '&'.
/// A parameter that does not change the calculation: an empty value (the page sends `from=&to=` for "the whole history") or a zero cost / slippage /
/// rollover (the defaults). Dropped from BOTH the request key and the stored keys, so the page's default request equals the captured default one
/// (K4 REV-1201-K1-perf1 s.2 and K1 perf7 replay: same bytes with and without these parameters).
// only the empty from/to the page sends count as "not given"; an empty cost/slippage/rollover or p.* value is a malformed request and stays a different (live) query (K2 REV-1201-K1-perf7 finding 7)
fn is_default(k: &str, v: &str) -> bool { (v.is_empty() && matches!(k, "from" | "to")) || (matches!(k, "cost" | "slippage" | "rollover") && v == "0") }
pub fn key(path: &str, q: &BTreeMap<String, String>) -> String {
    format!("{path}?{}", q.iter().filter(|(k, v)| !is_default(k, v)).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&"))
}
/// The same canonical form for a stored key string ("path?a=b&c=d", already decoded and sorted by name).
fn canon_key(raw: &str) -> String {
    match raw.split_once('?') {
        Some((path, rest)) => format!("{path}?{}", rest.split('&').filter(|kv| kv.split_once('=').is_none_or(|(k, v)| !is_default(k, v))).collect::<Vec<_>>().join("&")),
        None => raw.to_string(),
    }
}
struct Set { dir: PathBuf, entries: HashMap<String, (String, u64)>, fresh: bool, as_of: String }
struct State { region: &'static str, link: PathBuf, binary: String, stamp: String, resolved: Option<(String, Option<Arc<Set>>)> }
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
fn log(msg: &str) { eprintln!("summary store: {msg}"); }

/// Called once at startup. `stamp` is the data stamp taken before the data was loaded. Returns a one-line description for the log.
pub fn init(link: &str, region: &'static str, stamp: Option<String>) -> String {
    let binary = sha256_file("/proc/self/exe").unwrap_or_default();
    let stamp = stamp.unwrap_or_default();
    let line = format!("summary store {link} region {region} binary {} data stamp {}", binary.get(..12).unwrap_or("?"), stamp.get(..12).unwrap_or("?"));
    let _ = STATE.set(Mutex::new(State { region, link: PathBuf::from(link), binary, stamp, resolved: None }));
    line
}
fn load(st: &State, target: &std::path::Path) -> Option<Arc<Set>> {
    let dir = if target.is_absolute() { target.to_path_buf() } else { st.link.parent()?.join(target) };
    let name = dir.file_name()?.to_str()?.to_string(); let name = name.as_str();
    let stamp = parse_json(&std::fs::read(dir.join("STAMP.json")).ok()?)?;
    let (bin, data) = (stamp.get("binary_sha256")?.str()?, stamp.get("data_stamp")?.get(st.region)?.str()?);
    if st.binary.is_empty() || bin != st.binary { log(&format!("set {name}: binary hash differs from this executable; live compute")); return None; }
    // PERF follow-up 6: a set of THIS binary whose data stamp differs (the 21:00 nightly update) is kept as a STALE set: it answers only requests that opt in (`stale_ok=1`), always labelled with its date
    if st.stamp.is_empty() { return None; } // the engine could not take its own data stamp: identity unknown, never served
    let fresh = data == st.stamp;
    if !fresh { log(&format!("set {name}: {} data stamp differs from the data this engine loaded; fresh requests compute live, stale_ok requests are served labelled", st.region)); }
    let as_of = stamp.get("installed_at").and_then(|v| v.str()).unwrap_or("").chars().take(10).collect::<String>();
    let J::Arr(index) = parse_json(&std::fs::read(dir.join("INDEX.json")).ok()?)? else { return None };
    let mut entries = HashMap::new();
    for e in &index {
        if e.get("region")?.str()? != st.region { continue; }
        let file = e.get("file")?.str()?;
        if file.contains("..") || file.starts_with('/') { return None; }
        entries.insert(canon_key(e.get("key")?.str()?), (file.to_string(), e.get("bytes")?.num()? as u64));
    }
    if fresh { log(&format!("serving {} precomputed {} summaries from set {name}", entries.len(), st.region)); }
    Some(Arc::new(Set { dir, entries, fresh, as_of }))
}
/// The stored body for this request, or None (feature off, no matching set, query not captured, any read problem).
pub fn lookup(path: &str, q: &BTreeMap<String, String>) -> Option<Vec<u8>> { lookup_any(path, q, false).map(|x| x.0) }
/// The body of a STALE set (same binary, older data) with the date it describes, for a request that asked for `stale_ok`.
pub fn lookup_stale(path: &str, q: &BTreeMap<String, String>) -> Option<(Vec<u8>, String)> { lookup_any(path, q, true) }
fn lookup_any(path: &str, q: &BTreeMap<String, String>, stale: bool) -> Option<(Vec<u8>, String)> {
    if q.keys().any(|k| k.starts_with("p.__raw")) { return None; }
    let mut st = STATE.get()?.lock().ok()?;
    let target = std::fs::read_link(&st.link).ok()?.to_string_lossy().into_owned();
    if st.resolved.as_ref().map(|r| &r.0) != Some(&target) { let set = load(&st, std::path::Path::new(&target)); st.resolved = Some((target, set)); }
    let set = st.resolved.as_ref()?.1.clone()?;
    drop(st);
    if set.fresh == stale { return None; }
    let (file, bytes) = set.entries.get(&key(path, q))?;
    let body = std::fs::read(set.dir.join(file)).ok()?;
    (body.len() as u64 == *bytes).then(|| (body, set.as_of.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sha256_known_vectors() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        let mut s = Sha256::new(); for _ in 0..1000 { s.update(b"aaaaaaaaaa"); } // chunked input crosses block boundaries
        assert_eq!(s.hex(), sha256_hex(&vec![b'a'; 10000]));
    }
    #[test]
    fn json_parses_index_shape_with_escapes() {
        let j = parse_json(b"[{\"key\": \"/a?t=NIFTY 50&x=caf\\u00e9 \\ud83d\\ude00\", \"region\": \"in\", \"file\": \"bodies/0000.json\", \"bytes\": 9186541, \"ok\": true}]").unwrap();
        let J::Arr(v) = j else { panic!() };
        assert_eq!(v[0].get("key").unwrap().str().unwrap(), "/a?t=NIFTY 50&x=caf\u{e9} \u{1F600}");
        assert_eq!(v[0].get("bytes").unwrap().num().unwrap(), 9186541.0);
        assert!(parse_json(b"[1,").is_none() && parse_json(b"{} x").is_none());
    }
    #[test]
    fn default_parameters_do_not_change_the_key() {
        let q = |v: &[(&str, &str)]| -> BTreeMap<String, String> { v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
        let stored = canon_key("/api/guru/connors/summary?cost=0&rollover=0&slippage=0&ticker=NIFTY 50");
        assert_eq!(stored, "/api/guru/connors/summary?ticker=NIFTY 50");
        assert_eq!(key("/api/guru/connors/summary", &q(&[("ticker", "NIFTY 50"), ("from", ""), ("to", "")])), stored, "the page's default request");
        assert_eq!(key("/api/guru/connors/summary", &q(&[("ticker", "NIFTY 50"), ("cost", "0"), ("slippage", "0"), ("rollover", "0")])), stored);
        assert_ne!(key("/api/guru/connors/summary", &q(&[("ticker", "NIFTY 50"), ("cost", "0.1")])), stored, "a real cost is a different query");
        assert_ne!(key("/api/guru/connors/summary", &q(&[("ticker", "NIFTY 50"), ("from", "2010-01-01")])), stored);
        assert_ne!(key("/api/guru/connors/summary", &q(&[("ticker", "NIFTY 50"), ("cost", "")])), stored, "an empty cost is malformed, not the default");
        let dated = canon_key("/api/guru/connors/summary?cost=0&from=2010-01-01&rollover=0&slippage=0&ticker=NIFTY 50&to=2020-09-11");
        assert_eq!(dated, "/api/guru/connors/summary?from=2010-01-01&ticker=NIFTY 50&to=2020-09-11");
    }
    #[test]
    fn key_is_sorted_decoded_parameters() {
        let q: BTreeMap<String, String> = [("ticker", "NIFTY 50"), ("cost", "0")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(key("/api/guru/connors/summary", &q), "/api/guru/connors/summary?ticker=NIFTY 50"); // cost=0 is a default and is dropped
    }
    #[test]
    fn data_stamp_matches_the_reference_definition() {
        let d = std::env::temp_dir().join(format!("stamp-test-{}", std::process::id()));
        std::fs::create_dir_all(d.join("vix")).unwrap();
        std::fs::write(d.join("p.csv"), b"x").unwrap(); std::fs::write(d.join("vix/B.csv"), b"yy").unwrap(); std::fs::write(d.join("vix/A.csv"), b"z").unwrap();
        std::fs::create_dir_all(d.join("vix/sub")).unwrap(); // not a regular file: ignored
        use std::os::unix::fs::MetadataExt;
        let ns = |p: &str| { let m = std::fs::metadata(d.join(p)).unwrap(); m.mtime() as i128 * 1_000_000_000 + m.mtime_nsec() as i128 };
        let want = sha256_hex(format!("csv\t1\t{}\nvix/A.csv\t1\t{}\nvix/B.csv\t2\t{}\n", ns("p.csv"), ns("vix/A.csv"), ns("vix/B.csv")).as_bytes());
        assert_eq!(data_stamp(d.join("p.csv").to_str().unwrap(), d.join("vix").to_str().unwrap()).unwrap(), want);
        std::fs::remove_dir_all(&d).ok();
    }
    #[test]
    fn set_is_served_only_while_binary_and_stamp_match() {
        let d = std::env::temp_dir().join(format!("set-test-{}", std::process::id()));
        let set = d.join("sets/s1"); std::fs::create_dir_all(set.join("bodies")).unwrap();
        std::fs::write(set.join("bodies/0000.json"), b"{\"a\":1}").unwrap();
        std::fs::write(set.join("STAMP.json"), r#"{"format":1,"binary_sha256":"B","data_stamp":{"in":"D1","us":"D2"}}"#).unwrap();
        std::fs::write(set.join("INDEX.json"), r#"[{"key":"/api/guru/connors/summary?cost=0&ticker=SPY","region":"us","file":"bodies/0000.json","bytes":7},{"key":"/api/guru/connors/summary?cost=0&ticker=NIFTY 50","region":"in","file":"bodies/0000.json","bytes":7}]"#).unwrap();
        let mk = |bin: &str, stamp: &str| State { region: "us", link: d.join("current"), binary: bin.into(), stamp: stamp.into(), resolved: None };
        let s = load(&mk("B", "D2"), std::path::Path::new("sets/s1")).unwrap();
        assert!(s.fresh);
        assert_eq!(s.entries.len(), 1, "only this engine's region");
        assert!(s.entries.contains_key("/api/guru/connors/summary?ticker=SPY"));
        let stale = load(&mk("B", "D3"), std::path::Path::new("sets/s1")).expect("same binary, other data: kept as a stale set");
        assert!(!stale.fresh, "data changed (the nightly): not served as fresh");
        assert!(load(&mk("C", "D2"), std::path::Path::new("sets/s1")).is_none(), "other binary -> off");
        assert!(load(&mk("", "D2"), std::path::Path::new("sets/s1")).is_none() && load(&mk("B", ""), std::path::Path::new("sets/s1")).is_none(), "unknown identity -> off");
        std::fs::remove_dir_all(&d).ok();
    }
}
