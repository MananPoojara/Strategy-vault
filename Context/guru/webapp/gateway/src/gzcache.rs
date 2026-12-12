//! PERF-2 (12 Dec 2026): gzip bodies of the large /data JSON files, built once per file version.
//! The CompressionLayer gzipped library-progress.json (112 MB -> 4.5 MB) and research-share-library.json (40 MB) on every first
//! visit: 0.9 s / 0.5 s at 4 CPUs (2.9 s / 2.1 s at the old 0.5 CPU), for the same bytes each time. This keeps the gzip body per file,
//! keyed by the file's identity (device, inode, length, mtime and ctime in ns), checked on EVERY request and again after the read:
//! a replaced or rewritten file is never served from an older body (it is compressed again, or left to ServeDir if it changes
//! while being read). Same validators as ServeDir (Last-Modified, the exact-match ETag of policy::file_etag), same bytes once
//! decompressed. Range requests, HEAD, small files, non-JSON files and clients without gzip keep the ServeDir path.
use std::collections::HashMap;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// Files below this size are cheap to compress per request and stay on the ServeDir + CompressionLayer path.
pub const MIN_BYTES: u64 = 1 << 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Identity { dev: u64, ino: u64, len: u64, mtime_ns: i128, ctime_ns: i128 }
impl Identity {
    pub fn of(m: &std::fs::Metadata) -> Self {
        Identity { dev: m.dev(), ino: m.ino(), len: m.len(), mtime_ns: m.mtime() as i128 * 1_000_000_000 + m.mtime_nsec() as i128, ctime_ns: m.ctime() as i128 * 1_000_000_000 + m.ctime_nsec() as i128 }
    }
}

pub struct Body { pub identity: Identity, pub gzip: bytes::Bytes, pub last_modified: String, pub etag: String }

fn cache() -> &'static Mutex<HashMap<PathBuf, Arc<Body>>> {
    static C: OnceLock<Mutex<HashMap<PathBuf, Arc<Body>>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The client accepts gzip (a "gzip" coding without q=0).
pub fn accepts_gzip(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.split(',').any(|part| {
        let mut it = part.split(';');
        let coding = it.next().unwrap_or("").trim();
        coding.eq_ignore_ascii_case("gzip") && !it.any(|p| { let p = p.trim().replace(' ', ""); p == "q=0" || p == "q=0.0" || p == "q=0.00" || p == "q=0.000" })
    }))
}

/// /data/<plain path>.json under root, or None (anything unusual stays with ServeDir, which does its own decoding and checks).
pub fn eligible(root: &Path, url_path: &str) -> Option<PathBuf> {
    let rest = url_path.strip_prefix("/data/")?;
    if !rest.ends_with(".json") || rest.split('/').any(|s| s.is_empty() || s == "." || s == "..")
        || !rest.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b)) { return None; }
    Some(root.join("data").join(rest))
}

fn build(file: &Path, before: Identity, modified: std::time::SystemTime) -> Option<Body> {
    let raw = std::fs::read(file).ok()?;
    let after = Identity::of(&std::fs::metadata(file).ok()?);
    if after != before || raw.len() as u64 != before.len { return None; }
    let mut enc = flate2::write::GzEncoder::new(Vec::with_capacity(raw.len() / 16), flate2::Compression::new(6));
    enc.write_all(&raw).ok()?;
    let gzip = bytes::Bytes::from(enc.finish().ok()?);
    let last_modified = httpdate::fmt_http_date(modified);
    let etag = crate::policy::file_etag(&last_modified, &before.len.to_string());
    Some(Body { identity: before, gzip, last_modified, etag })
}

/// The gzip body of this file version: the cached one when its identity still matches, else a fresh build (cached when the file
/// did not change while it was read). None = serve through ServeDir.
pub async fn get(file: PathBuf) -> Option<Arc<Body>> {
    let meta = std::fs::metadata(&file).ok()?;
    if !meta.is_file() || meta.len() < MIN_BYTES { return None; }
    let id = Identity::of(&meta);
    if let Some(b) = cache().lock().ok()?.get(&file).filter(|b| b.identity == id).cloned() { return Some(b); }
    let modified = meta.modified().ok()?;
    let f = file.clone();
    let body = Arc::new(tokio::task::spawn_blocking(move || build(&f, id, modified)).await.ok()??);
    // still the same file now? (a rewrite during compression must not be cached or served)
    if Identity::of(&std::fs::metadata(&file).ok()?) != id { return None; }
    cache().lock().ok()?.insert(file, body.clone());
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    fn gunzip(b: &[u8]) -> Vec<u8> { let mut out = Vec::new(); flate2::read::GzDecoder::new(b).read_to_end(&mut out).unwrap(); out }
    fn tmp(name: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("gzcache-{}-{name}", std::process::id())); std::fs::create_dir_all(d.join("data")).unwrap(); d }

    #[test]
    fn accept_encoding_parsing() {
        assert!(accepts_gzip(Some("gzip, deflate, br, zstd")));
        assert!(accepts_gzip(Some("br;q=1.0, GZIP;q=0.5")));
        assert!(!accepts_gzip(Some("gzip;q=0, br")));
        assert!(!accepts_gzip(Some("br, zstd")));
        assert!(!accepts_gzip(Some("x-gzip-like")));
        assert!(!accepts_gzip(None));
    }
    #[test]
    fn only_plain_data_json_paths() {
        let r = Path::new("/srv/front");
        assert_eq!(eligible(r, "/data/library-progress.json"), Some(PathBuf::from("/srv/front/data/library-progress.json")));
        assert_eq!(eligible(r, "/data/covers/covers.json"), Some(PathBuf::from("/srv/front/data/covers/covers.json")));
        for p in ["/data/../secret.json", "/data/a/../../b.json", "/data//x.json", "/data/x.xlsx", "/assets/x.json", "/data/%2e%2e/x.json", "/data/x y.json", "/data/"] {
            assert_eq!(eligible(r, p), None, "{p}");
        }
    }
    #[tokio::test]
    async fn body_round_trips_and_follows_every_file_change() {
        let d = tmp("rt"); let f = d.join("data/big.json");
        let a: Vec<u8> = (0..(MIN_BYTES as usize + 5000)).map(|i| b"{\"k\":[1,2,3]}"[i % 13]).collect();
        std::fs::write(&f, &a).unwrap();
        let b1 = get(f.clone()).await.expect("built");
        assert_eq!(gunzip(&b1.gzip), a);
        let b2 = get(f.clone()).await.unwrap();
        assert!(Arc::ptr_eq(&b1, &b2), "second request is served from the cache");
        // same length, different content, rewritten in place: ctime/mtime move, so the cached body must not be served
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut c = a.clone(); c[7] = b'9'; std::fs::write(&f, &c).unwrap();
        let b3 = get(f.clone()).await.unwrap();
        assert!(!Arc::ptr_eq(&b1, &b3));
        assert_eq!(gunzip(&b3.gzip), c);
        // replaced by rename (new inode, older mtime: a rollback) -> rebuilt, and the validator differs
        let tmpf = d.join("data/big.json.tmp"); std::fs::write(&tmpf, &a).unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        std::fs::File::options().write(true).open(&tmpf).unwrap().set_modified(old).unwrap();
        std::fs::rename(&tmpf, &f).unwrap();
        let b4 = get(f.clone()).await.unwrap();
        assert_eq!(gunzip(&b4.gzip), a);
        assert_ne!(b4.etag, b3.etag);
        assert_eq!(b4.last_modified, httpdate::fmt_http_date(old));
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[tokio::test]
    async fn small_or_missing_files_stay_with_servedir() {
        let d = tmp("small"); let f = d.join("data/small.json");
        std::fs::write(&f, b"{}").unwrap();
        assert!(get(f).await.is_none());
        assert!(get(d.join("data/none.json")).await.is_none());
        assert!(get(d.join("data")).await.is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn etag_matches_the_servedir_path() {
        // the ServeDir path builds file_etag(Last-Modified header, Content-Length header of the raw file)
        let d = tmp("etag"); let f = d.join("data/e.json");
        std::fs::write(&f, vec![b' '; MIN_BYTES as usize]).unwrap();
        let m = std::fs::metadata(&f).unwrap();
        let b = build(&f, Identity::of(&m), m.modified().unwrap()).unwrap();
        assert_eq!(b.etag, crate::policy::file_etag(&httpdate::fmt_http_date(m.modified().unwrap()), &m.len().to_string()));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
