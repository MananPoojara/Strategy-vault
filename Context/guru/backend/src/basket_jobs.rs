//! Q511 (A)(2): background basket jobs. A custom-setting basket run can need longer than a user should hold one HTTP request open.
//! `basket-run?...&job=start` registers the run on its own thread and answers at once; `basket-run?...&job=<id>` returns its progress
//! (HTTP 202) until it is done, then exactly the status, content type and body a synchronous request would have produced (the same
//! `compute_endpoint`, with a longer budget and a wait for the single basket slot instead of a fail-fast "busy"). Nothing here touches a calculation.
use crate::basket_portfolio::{Progress, PROGRESS};
use crate::jobs::Outcome;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Finished results stay this long so a page reload gets them without a recompute.
const KEEP: Duration = Duration::from_secs(15 * 60);
const KEEP_FINISHED: usize = 8;
const MAX_ACTIVE: usize = 8;

struct Job {
    key: String,
    started: Instant,
    progress: Arc<Progress>,
    result: Option<(Instant, Arc<Outcome>)>,
}
#[derive(Default)]
struct Registry {
    jobs: HashMap<String, Job>,
    seq: u64,
}
fn registry() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(Default::default)
}

pub enum Reply {
    Running(String),
    Finished(Arc<Outcome>),
    Unknown,
    Busy,
}

fn status_json(id: &str, job: &Job) -> String {
    let phase = ["queued behind another basket run", "checking basket members", "calculating each member's rules", "building the portfolio", "calculating every strategy", "queued behind another summary"]
        [job.progress.phase.load(Ordering::Relaxed).min(5)];
    format!(
        "{{\"state\":\"running\",\"job\":\"{id}\",\"phase\":\"{phase}\",\"done\":{},\"total\":{},\"elapsed_s\":{}}}",
        job.progress.done.load(Ordering::Relaxed),
        job.progress.total.load(Ordering::Relaxed),
        job.started.elapsed().as_secs()
    )
}
fn tidy(reg: &mut Registry) {
    reg.jobs.retain(|_, j| j.result.as_ref().is_none_or(|(at, _)| at.elapsed() < KEEP));
    let mut finished: Vec<(Instant, String)> = reg.jobs.iter().filter_map(|(id, j)| j.result.as_ref().map(|(at, _)| (*at, id.clone()))).collect();
    if finished.len() > KEEP_FINISHED {
        finished.sort();
        for (_, id) in &finished[..finished.len() - KEEP_FINISHED] {
            reg.jobs.remove(id);
        }
    }
}

/// Register (or join) the job for `key`. `run` computes the outcome; it receives the job's progress and never gets a stop request
/// (a background job is not cancelled when the page that asked for it goes away; its budget bounds it).
pub fn start(key: String, run: impl FnOnce(&AtomicBool) -> Outcome + Send + 'static) -> Reply {
    let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
    tidy(&mut reg);
    let existing = reg.jobs.iter().find(|(_, j)| j.key == key).map(|(id, j)| (id.clone(), j.result.clone()));
    if let Some((id, result)) = existing {
        match result {
            None => return Reply::Running(status_json(&id, &reg.jobs[&id])),
            // a result that depended on the moment (the time budget) is never reused
            Some((_, out)) if out.cacheable => return Reply::Finished(out),
            Some(_) => {
                reg.jobs.remove(&id);
            }
        }
    }
    if reg.jobs.values().filter(|j| j.result.is_none()).count() >= MAX_ACTIVE {
        return Reply::Busy;
    }
    reg.seq += 1;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let id = format!("{:016x}", crate::jobs::disk::fnv(key.as_bytes(), nanos ^ reg.seq.wrapping_mul(0x9e3779b97f4a7c15)));
    let progress = Arc::new(Progress::default());
    reg.jobs.insert(id.clone(), Job { key, started: Instant::now(), progress: progress.clone(), result: None });
    let (worker_id, worker_progress) = (id.clone(), progress);
    let spawned = std::thread::Builder::new().name("basket-job".into()).spawn(move || {
        PROGRESS.with(|p| *p.borrow_mut() = Some(worker_progress));
        let stop = AtomicBool::new(false);
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&stop))).unwrap_or_else(|_| Outcome {
            status: "400 Bad Request",
            ctype: "text/plain; charset=utf-8",
            body: b"Basket job failed safely; no partial result is published.".to_vec(),
            cacheable: false,
        });
        let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(job) = reg.jobs.get_mut(&worker_id) {
            job.result = Some((Instant::now(), Arc::new(out)));
        }
    });
    if spawned.is_err() {
        reg.jobs.remove(&id);
        return Reply::Busy;
    }
    Reply::Running(status_json(&id, &reg.jobs[&id]))
}

/// Q519 item 2: at most two summary jobs compute at once (the engine's two heavy workers); the others wait here and report phase 5 (queued).
/// The guard releases the slot when the job ends or panics.
pub struct SummarySlot;
static SLOTS: (Mutex<usize>, std::sync::Condvar) = (Mutex::new(0), std::sync::Condvar::new());
const MAX_SUMMARY_JOBS: usize = 2;
pub fn summary_slot() -> SummarySlot {
    let progress = PROGRESS.with(|p| p.borrow().clone());
    if let Some(p) = &progress { p.phase.store(5, Ordering::Relaxed); }
    let mut n = SLOTS.0.lock().unwrap_or_else(|e| e.into_inner());
    while *n >= MAX_SUMMARY_JOBS { n = SLOTS.1.wait(n).unwrap_or_else(|e| e.into_inner()); }
    *n += 1;
    SummarySlot
}
impl Drop for SummarySlot {
    fn drop(&mut self) {
        let mut n = SLOTS.0.lock().unwrap_or_else(|e| e.into_inner());
        *n = n.saturating_sub(1);
        SLOTS.1.notify_one();
    }
}

pub fn poll(id: &str) -> Reply {
    let mut reg = registry().lock().unwrap_or_else(|e| e.into_inner());
    tidy(&mut reg);
    match reg.jobs.get(id) {
        None => Reply::Unknown,
        Some(job) => match &job.result {
            Some((_, out)) => Reply::Finished(out.clone()),
            None => Reply::Running(status_json(id, job)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn job_runs_in_background_and_its_outcome_is_returned_unchanged() {
        let key = format!("test-{}", std::process::id());
        let id = match start(key.clone(), |_| {
            std::thread::sleep(Duration::from_millis(150));
            Outcome { status: "200 OK", ctype: "application/json; charset=utf-8", body: b"{\"status\":\"ready\"}".to_vec(), cacheable: true }
        }) {
            Reply::Running(json) => json.split("\"job\":\"").nth(1).unwrap().split('"').next().unwrap().to_string(),
            _ => panic!("a new job must be running"),
        };
        assert!(matches!(start(key.clone(), |_| unreachable!()), Reply::Running(_)), "same key joins the running job");
        assert!(matches!(poll(&id), Reply::Running(_)));
        for _ in 0..100 {
            if matches!(poll(&id), Reply::Finished(_)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let Reply::Finished(out) = poll(&id) else { panic!("job did not finish") };
        assert_eq!((out.status, out.body.as_slice()), ("200 OK", &b"{\"status\":\"ready\"}"[..]));
        assert!(matches!(start(key, |_| unreachable!()), Reply::Finished(_)), "a finished cacheable result is reused");
        assert!(matches!(poll("nope"), Reply::Unknown));
    }
    #[test]
    fn a_moment_dependent_result_is_recomputed() {
        let key = format!("budget-{}", std::process::id());
        let Reply::Running(_) = start(key.clone(), |_| Outcome { status: "200 OK", ctype: "text/plain", body: vec![], cacheable: false }) else { panic!() };
        std::thread::sleep(Duration::from_millis(150));
        assert!(matches!(start(key, |_| Outcome { status: "200 OK", ctype: "text/plain", body: vec![], cacheable: false }), Reply::Running(_)));
    }
}
