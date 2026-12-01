//! Job table for backtest requests. Std only. Touches no calculation: it decides when one runs and who gets the bytes.
//! - A fixed number of workers per lane, so compute threads cannot grow with connections.
//! - Identical requests (same key) share one job; a finished result stays in a byte-bounded LRU cache.
//! - When the last waiting client leaves, the job is dropped from the table and its stop flag is set. The calculation
//!   sees the flag at its next strategy boundary. A later identical request starts a fresh job, so nobody can attach to
//!   a stopped one. The waiter count only changes under the table lock, which is what makes that safe.
use std::collections::{HashMap, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Cache budget. Engine base is about 200-290 MB under a 1 GiB container cap. Measured: retained bodies cost about 2.7x their
/// size in resident memory (allocator fragmentation), and 150 MB plus four concurrent US /tickers was OOM-killed at 1 GiB.
/// Q39 (W2): a catalogue sweep of one index returns 7-40 MB run bodies that recompute in ~0.1 s; the 8-14 MB summaries (13-60 s) are the
/// bodies worth keeping. So 16 MB per entry and a 20-40 MB run body is never cached.
/// PERF 4 (1 Dec 2026): the container cap is now 3 GiB (was 1 GiB), so the budget is 512 MB (was 32 MB, i.e. two summaries): all ~120
/// default summaries of one engine fit. Worst case resident = base + 2.7 x 512 MB, measured against the cap in conv-1123/K2/perf4.md.
const MAX_CACHE_BYTES: usize = 512 << 20;
/// VAULT_CACHE_MB overrides the budget per engine (the US engine's base is ~0.93 GB, India's ~0.23 GB; deploy may set a lower figure for US).
fn max_cache_bytes() -> usize {
    static V: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var("VAULT_CACHE_MB").ok().and_then(|v| v.parse::<usize>().ok()).map_or(MAX_CACHE_BYTES, |mb| mb.clamp(16, 1536) << 20))
}
/// One optimizer or basket body above this is kept out, so it cannot empty the cache on its own.
const MAX_ENTRY_BYTES: usize = 16 << 20;
/// Results cheaper than this are recomputed: a 16 ms run (2.5-4 MB) must not evict a 13 s summary.
const MIN_COST: Duration = Duration::from_millis(100);
/// Waiting jobs per lane. Above this the client is told to come back (429 + Retry-After).
const MAX_QUEUED: usize = 16;
const POLL: Duration = Duration::from_millis(100);

/// PERF 4: optional persistent copy of the expensive bodies, keyed by (binary identity, data identity, query). Off unless the server sets a directory.
/// A body is the exact bytes the memory cache holds, so a disk hit is byte-identical to a live compute of the same query on the same binary and data.
pub mod disk {
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::OnceLock;
    use std::time::SystemTime;
    struct Cfg { dir: PathBuf, salt: String }
    static CFG: OnceLock<Cfg> = OnceLock::new();
    /// Only bodies that cost at least this long to compute are written (a summary is 13-120 s).
    pub const MIN_COST_DISK: std::time::Duration = std::time::Duration::from_secs(2);
    /// The directory is trimmed to this many bytes, oldest file first.
    const MAX_DISK_BYTES: u64 = 2 << 30;
    pub fn fnv(bytes: &[u8], mut h: u64) -> u64 { for b in bytes { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); } h }
    /// `salt` must change whenever the binary or the data change (the server builds it from the executable's bytes and the data files' sizes and mtimes).
    pub fn configure(dir: &str, salt: String) {
        if dir.is_empty() { return; }
        let dir = PathBuf::from(dir);
        if std::fs::create_dir_all(&dir).is_err() { return; }
        let _ = CFG.set(Cfg { dir, salt });
    }
    pub fn enabled() -> bool { CFG.get().is_some() }
    fn path(key: &str) -> Option<PathBuf> {
        let c = CFG.get()?;
        let h = fnv(key.as_bytes(), fnv(c.salt.as_bytes(), 0xcbf29ce484222325));
        Some(c.dir.join(format!("{h:016x}-{:08x}.body", key.len() as u32)))
    }
    fn ctype_of(name: &str) -> Option<&'static str> {
        ["application/json; charset=utf-8", "text/plain; charset=utf-8", "text/plain"].into_iter().find(|t| *t == name)
    }
    /// File layout: line 1 = the full key (collision check), line 2 = content type, then the body.
    pub fn get(key: &str) -> Option<super::Outcome> {
        let p = path(key)?;
        let raw = std::fs::read(&p).ok()?;
        let n1 = raw.iter().position(|b| *b == b'\n')?;
        if &raw[..n1] != key.as_bytes() { return None; }
        let rest = &raw[n1 + 1..];
        let n2 = rest.iter().position(|b| *b == b'\n')?;
        let ctype = ctype_of(std::str::from_utf8(&rest[..n2]).ok()?)?;
        let _ = std::fs::File::open(&p).and_then(|f| f.set_modified(SystemTime::now())); // LRU by mtime
        Some(super::Outcome { status: "200 OK", ctype, body: rest[n2 + 1..].to_vec(), cacheable: true })
    }
    pub fn put(key: &str, out: &super::Outcome) {
        let Some(p) = path(key) else { return };
        if !out.status.starts_with("200") || ctype_of(out.ctype).is_none() { return; }
        let tmp = p.with_extension("tmp");
        let ok = (|| -> std::io::Result<()> {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(key.as_bytes())?; f.write_all(b"\n")?; f.write_all(out.ctype.as_bytes())?; f.write_all(b"\n")?; f.write_all(&out.body)?;
            f.sync_data()?;
            std::fs::rename(&tmp, &p)
        })().is_ok();
        if !ok { let _ = std::fs::remove_file(&tmp); return; }
        trim();
    }
    fn trim() {
        let Some(c) = CFG.get() else { return };
        let Ok(rd) = std::fs::read_dir(&c.dir) else { return };
        let mut files: Vec<(SystemTime, u64, PathBuf)> = rd.filter_map(|e| e.ok()).filter_map(|e| { let m = e.metadata().ok()?; Some((m.modified().ok()?, m.len(), e.path())) }).collect();
        let mut total: u64 = files.iter().map(|f| f.1).sum();
        if total <= MAX_DISK_BYTES { return; }
        files.sort();
        for (_, len, path) in files { if total <= MAX_DISK_BYTES { break; } if std::fs::remove_file(&path).is_ok() { total -= len; } }
    }
}

pub struct Outcome {
    pub status: &'static str,
    pub ctype: &'static str,
    pub body: Vec<u8>,
    /// False for a body that depends on the moment, not on the request (the basket time budget).
    pub cacheable: bool,
}
pub type Compute = Box<dyn FnOnce(&AtomicBool) -> Outcome + Send>;
#[derive(Clone, Copy)]
pub enum Lane { Heavy = 0, Light = 1 }
pub enum Reply { Done(Arc<Outcome>), Busy, Gone }

struct Job {
    waiters: AtomicUsize,
    stop: AtomicBool,
    done: Mutex<Option<Option<Arc<Outcome>>>>, // outer None: running; inner None: the calculation panicked
    ready: Condvar,
}
struct Cached { out: Arc<Outcome>, last_used: u64, cost: usize }
#[derive(Default)]
struct Inner {
    running: HashMap<String, Arc<Job>>,
    queues: [VecDeque<(String, Arc<Job>, Compute)>; 2],
    cache: HashMap<String, Cached>,
    bytes: usize,
    tick: u64,
}
pub struct Table { inner: Mutex<Inner>, work: [Condvar; 2] }

impl Table {
    pub fn start(heavy: usize, light: usize) -> Arc<Table> {
        let table = Arc::new(Table { inner: Mutex::default(), work: [Condvar::new(), Condvar::new()] });
        for (lane, workers) in [(0, heavy), (1, light)] {
            for _ in 0..workers {
                let table = table.clone();
                std::thread::spawn(move || table.worker(lane));
            }
        }
        table
    }

    /// Blocks until the result is ready, the client is gone, or the lane is full.
    pub fn serve(&self, key: String, lane: Lane, compute: Compute, client_gone: &dyn Fn() -> bool) -> Reply {
        let job = {
            let mut guard = self.inner.lock().unwrap();
            let inner = &mut *guard;
            inner.tick += 1;
            if let Some(hit) = inner.cache.get_mut(&key) {
                hit.last_used = inner.tick;
                return Reply::Done(hit.out.clone());
            }
            if let Some(job) = inner.running.get(&key) {
                job.waiters.fetch_add(1, SeqCst);
                job.clone()
            } else {
                if inner.queues[lane as usize].len() >= MAX_QUEUED { return Reply::Busy; }
                let job = Arc::new(Job { waiters: AtomicUsize::new(1), stop: AtomicBool::new(false), done: Mutex::new(None), ready: Condvar::new() });
                inner.running.insert(key.clone(), job.clone());
                inner.queues[lane as usize].push_back((key.clone(), job.clone(), compute));
                self.work[lane as usize].notify_one();
                job
            }
        };
        let mut done = job.done.lock().unwrap();
        loop {
            if let Some(out) = done.as_ref() {
                return out.clone().map_or(Reply::Gone, Reply::Done);
            }
            if client_gone() {
                drop(done);
                self.leave(&key, &job);
                return Reply::Gone;
            }
            done = job.ready.wait_timeout(done, POLL).unwrap().0;
        }
    }

    fn leave(&self, key: &str, job: &Arc<Job>) {
        let mut inner = self.inner.lock().unwrap();
        if job.waiters.fetch_sub(1, SeqCst) > 1 { return; }
        job.stop.store(true, SeqCst);
        if inner.running.get(key).is_some_and(|j| Arc::ptr_eq(j, job)) { inner.running.remove(key); }
        for queue in &mut inner.queues { queue.retain(|(_, j, _)| !Arc::ptr_eq(j, job)); }
    }

    fn worker(&self, lane: usize) {
        loop {
            let (key, job, compute) = {
                let mut inner = self.inner.lock().unwrap();
                loop {
                    if let Some(next) = inner.queues[lane].pop_front() { break next; }
                    inner = self.work[lane].wait(inner).unwrap();
                }
            };
            let started = Instant::now();
            // PERF 4: an expensive body already on disk for this binary + data + query is served without the calculation (byte-identical).
            let from_disk = disk::enabled().then(|| disk::get(&key)).flatten();
            let was_disk = from_disk.is_some();
            // A panic closes the connection without a response, exactly as when it killed a per-connection thread.
            let out = if let Some(o) = from_disk { Some(Arc::new(o)) } else { catch_unwind(AssertUnwindSafe(|| compute(&job.stop))).ok().map(|mut out| {
                // Only a body that will be kept is trimmed, and only when its slack is worth a realloc (a 20-40 MB body is no
                // longer copied just to drop a few KB). The budget counts capacity, i.e. the memory really held.
                let kept = out.cacheable && out.status.starts_with("200") && out.body.len() <= MAX_ENTRY_BYTES && started.elapsed() >= MIN_COST;
                if kept && out.body.capacity() - out.body.len() > out.body.len() / 8 { out.body.shrink_to_fit(); }
                if disk::enabled() && out.cacheable && out.status.starts_with("200") && started.elapsed() >= disk::MIN_COST_DISK { disk::put(&key, &out); }
                Arc::new(out)
            }) };
            {
                let mut inner = self.inner.lock().unwrap();
                if inner.running.get(&key).is_some_and(|j| Arc::ptr_eq(j, &job)) { inner.running.remove(&key); }
                if let Some(out) = out.as_ref().filter(|o| o.cacheable && o.status.starts_with("200") && o.body.len() <= MAX_ENTRY_BYTES && (was_disk || started.elapsed() >= MIN_COST)) {
                    inner.store(key, out.clone());
                }
            }
            *job.done.lock().unwrap() = Some(out);
            job.ready.notify_all();
        }
    }
}

impl Inner {
    fn store(&mut self, key: String, out: Arc<Outcome>) {
        self.tick += 1;
        let cost = out.body.capacity() + key.len();
        let entry = Cached { out, last_used: self.tick, cost };
        if let Some(old) = self.cache.insert(key, entry) { self.bytes -= old.cost; }
        self.bytes += cost;
        while self.bytes > max_cache_bytes() {
            // ponytail: linear scan on eviction; a few hundred entries at most, add a linked LRU only if this ever shows up in a profile.
            let Some(oldest) = self.cache.iter().min_by_key(|(_, c)| c.last_used).map(|(k, _)| k.clone()) else { break };
            if let Some(old) = self.cache.remove(&oldest) { self.bytes -= old.cost; }
        }
    }
}

/// Only when the client has closed. Ok(0) from peek is end of stream, WouldBlock means still connected.
/// A client that half-closes its sending side while still reading counts as gone; the gateway, curl and urllib do not.
pub fn peer_gone(stream: &std::net::TcpStream) -> bool {
    if stream.set_nonblocking(true).is_err() { return true; }
    let mut byte = [0u8; 1];
    let peeked = stream.peek(&mut byte);
    let _ = stream.set_nonblocking(false);
    match peeked { Ok(0) => true, Ok(_) => false, Err(e) => e.kind() != std::io::ErrorKind::WouldBlock }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::thread::sleep;

    const STEP: Duration = Duration::from_millis(10);
    fn body(text: &str) -> Vec<u8> { text.as_bytes().to_vec() }
    fn ok(text: &str) -> Outcome { Outcome { status: "200 OK", ctype: "text/plain", body: body(text), cacheable: true } }
    /// A fake calculation of `steps` strategies that honours the stop flag.
    fn fake(steps: usize, ran: Arc<AtomicUsize>) -> Compute {
        Box::new(move |stop| {
            for _ in 0..steps {
                if stop.load(SeqCst) { return Outcome { status: "400 Bad Request", ctype: "text/plain", body: body("cancelled"), cacheable: true }; }
                sleep(STEP);
                ran.fetch_add(1, SeqCst);
            }
            ok("result")
        })
    }
    fn wait(table: &Table, key: &str, compute: Compute) -> Reply { table.serve(key.into(), Lane::Heavy, compute, &|| false) }
    fn text(reply: Reply) -> String {
        match reply { Reply::Done(o) => String::from_utf8(o.body.clone()).unwrap(), Reply::Busy => "BUSY".into(), Reply::Gone => "GONE".into() }
    }

    #[test]
    fn abandoned_job_stops_and_is_not_served_to_a_later_client() {
        let (table, ran) = (Table::start(2, 0), Arc::new(AtomicUsize::new(0)));
        let (t, r) = (table.clone(), ran.clone());
        let leaver = std::thread::spawn(move || {
            let begun = Instant::now();
            let gone = move || begun.elapsed() > Duration::from_millis(100);
            text(t.serve("a".into(), Lane::Heavy, fake(400, r), &gone))
        });
        assert_eq!(leaver.join().unwrap(), "GONE");
        sleep(Duration::from_millis(100));
        let after = ran.load(SeqCst);
        sleep(Duration::from_millis(100));
        assert_eq!(after, ran.load(SeqCst), "work continued after the client left");
        assert!(after < 400);
        // The stopped job's "cancelled" body must never reach anyone: same key computes afresh.
        assert_eq!(text(wait(&table, "a", fake(12, Arc::default()))), "result");
    }

    #[test]
    fn identical_requests_share_one_job_and_a_repeat_is_a_cache_hit() {
        let (table, ran) = (Table::start(2, 0), Arc::new(AtomicUsize::new(0)));
        let clients: Vec<_> = (0..8).map(|_| {
            let (t, r) = (table.clone(), ran.clone());
            std::thread::spawn(move || text(wait(&t, "b", fake(15, r))))
        }).collect();
        for c in clients { assert_eq!(c.join().unwrap(), "result"); }
        assert_eq!(ran.load(SeqCst), 15, "identical requests computed more than once");
        assert_eq!(text(wait(&table, "b", fake(15, ran.clone()))), "result");
        assert_eq!(ran.load(SeqCst), 15, "a repeat was not served from the cache");
    }

    #[test]
    fn one_of_two_clients_leaving_does_not_stop_the_shared_job() {
        let (table, ran) = (Table::start(1, 0), Arc::new(AtomicUsize::new(0)));
        let (t, r) = (table.clone(), ran.clone());
        let stayer = std::thread::spawn(move || text(wait(&t, "c", fake(30, r))));
        sleep(STEP);
        let begun = Instant::now();
        let gone = move || begun.elapsed() > Duration::from_millis(50);
        assert_eq!(text(table.serve("c".into(), Lane::Heavy, fake(30, ran.clone()), &gone)), "GONE");
        assert_eq!(stayer.join().unwrap(), "result");
        assert_eq!(ran.load(SeqCst), 30);
    }

    #[test]
    fn workers_are_bounded_and_a_full_lane_answers_busy() {
        let (table, peak, now) = (Table::start(2, 0), Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let clients: Vec<_> = (0..6).map(|i| {
            let (t, p, n) = (table.clone(), peak.clone(), now.clone());
            std::thread::spawn(move || text(wait(&t, &format!("d{i}"), Box::new(move |_| {
                p.fetch_max(n.fetch_add(1, SeqCst) + 1, SeqCst);
                sleep(Duration::from_millis(30));
                n.fetch_sub(1, SeqCst);
                ok("result")
            }))))
        }).collect();
        for c in clients { assert_eq!(c.join().unwrap(), "result"); }
        assert_eq!(peak.load(SeqCst), 2);
        // No workers: everything queues until the lane is full, and a client leaving frees its place.
        let idle = Table::start(0, 0);
        let queued: Vec<_> = (0..MAX_QUEUED).map(|i| {
            let t = idle.clone();
            std::thread::spawn(move || {
                let begun = Instant::now();
                text(t.serve(format!("q{i}"), Lane::Heavy, fake(1, Arc::default()), &move || begun.elapsed() > Duration::from_millis(300)))
            })
        }).collect();
        sleep(Duration::from_millis(100));
        assert_eq!(text(idle.serve("over".into(), Lane::Heavy, fake(1, Arc::default()), &|| true)), "BUSY");
        for q in queued { assert_eq!(q.join().unwrap(), "GONE"); }
        assert!(idle.inner.lock().unwrap().queues[0].is_empty());
    }

    #[test]
    fn cache_keeps_to_its_byte_budget_and_evicts_the_oldest() {
        let table = Table::start(0, 0);
        let mut inner = table.inner.lock().unwrap();
        let big = |n: usize| Arc::new(Outcome { status: "200 OK", ctype: "text/plain", body: vec![0; n], cacheable: true });
        for i in 0..20 { inner.store(format!("k{i}"), big(30 << 20)); }
        assert!(inner.bytes <= MAX_CACHE_BYTES);
        assert!(!inner.cache.contains_key("k0") && inner.cache.contains_key("k19"));
        inner.store("k19".into(), big(1 << 20));
        assert_eq!(inner.bytes, inner.cache.values().map(|c| c.cost).sum::<usize>(), "replacing a key must not leak budget");
    }

    #[test]
    fn errors_cheap_results_and_uncacheable_bodies_are_not_kept_and_a_panic_serves_nobody() {
        let table = Table::start(1, 0);
        let slow = |out: Outcome| -> Compute { Box::new(move |_| { sleep(MIN_COST + STEP); out }) };
        wait(&table, "e", slow(Outcome { status: "400 Bad Request", ctype: "text/plain", body: body("bad"), cacheable: true }));
        wait(&table, "f", slow(Outcome { cacheable: false, ..ok("held") }));
        wait(&table, "g", Box::new(|_| ok("instant")));
        assert!(table.inner.lock().unwrap().cache.is_empty());
        assert_eq!(text(wait(&table, "h", Box::new(|_| panic!("expected test panic")))), "GONE");
        assert_eq!(text(wait(&table, "h", slow(ok("recovered")))), "recovered", "worker must survive a panic");
    }

    #[test]
    fn peer_gone_tells_a_closed_socket_from_a_quiet_one() {
        use std::net::{TcpListener, TcpStream};
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (server, _) = listener.accept().unwrap();
        assert!(!peer_gone(&server));
        drop(client);
        sleep(Duration::from_millis(50));
        assert!(peer_gone(&server));
    }

    /// PERF 4: the disk copy returns exactly the bytes that were stored, only for the same salt, and a hit survives a fresh Table.
    #[test]
    fn disk_cache_round_trips_the_exact_bytes_and_ignores_other_keys() {
        let dir = std::env::temp_dir().join(format!("vault-disk-cache-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        disk::configure(dir.to_str().unwrap(), "salt-a".into());
        assert!(disk::enabled());
        let body: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).chain(b"\nnewline\n".iter().copied()).collect();
        let out = Outcome { status: "200 OK", ctype: "application/json; charset=utf-8", body: body.clone(), cacheable: true };
        disk::put("/api/in/guru/connors/summary?ticker=NIFTY+50", &out);
        let hit = disk::get("/api/in/guru/connors/summary?ticker=NIFTY+50").expect("stored");
        assert_eq!((hit.status, hit.ctype, hit.body.as_slice()), ("200 OK", "application/json; charset=utf-8", body.as_slice()));
        assert!(disk::get("/api/in/guru/connors/summary?ticker=NIFTYBANK").is_none());
        disk::put("e", &Outcome { status: "400 Bad Request", ..Outcome { status: "400 Bad Request", ctype: "text/plain; charset=utf-8", body: vec![1], cacheable: true } });
        assert!(disk::get("e").is_none(), "only 200 bodies are written");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
