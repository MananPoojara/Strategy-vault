//! Intraday phase 1B: real 1-minute bars, read one day at a time.
//!
//! Data: `<dir>/<TICKER>.m1.csv` (Date,Time,Open,High,Low,Close; Time = start of the minute, regular session only) and
//! `<dir>/<TICKER>.m1idx.csv` (Date,offset,bytes), built offline by library/intraday/m1_normalise.py. Padded, no-open
//! (NULL) and stale-open minutes are already removed there, so no such minute can ever produce a fill. Days the builder
//! excluded (outage, late start, >5% minutes dropped, ...) are absent: a rule needing that day's path makes no trade.
//! Memory: the day index (about 6k lines per ticker), plus (PERF-1, 10 Dec 2026) the parsed bars of each day once read (`MinuteCache`).
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar1 { pub m: u16, pub o: f64, pub h: f64, pub l: f64, pub c: f64 }

pub struct Minutes { idx: BTreeMap<String, (u64, usize)>, path: std::path::PathBuf, cut: u16, range: std::collections::HashMap<String, (f64, f64)>, parsed: std::sync::Arc<MinuteCache>, px: BTreeMap<String, (u64, usize)> } // px: futures days with readable prices, volume not looked at (R4 #651). cut: 0 = every minute; else `day()` drops the minutes from this minute of the day on (lane I2)

/// PERF-1 (10 Dec 2026): the parsed text of each day block of one minute file, shared by every copy of the series (`cut_at`).
/// Scheduling only: a summary read the same day blocks ~630k times (68% of a NIFTY 50 summary's CPU was this parse). Only the
/// parse is kept; the minute cut, the FUT1 shift (`fut1::minute_shift`, set per run) and the daily-range check still run on every
/// call exactly as before, on an identical copy of the parsed bars. See `DayCache` for when a day is kept or refused.
/// Memory: at most the parsed size of the days that were read (about 40 bytes per minute bar; ~75 MB for all of NIFTY 50).
pub struct MinuteCache { bars: DayCache<[Bar1]>, vols: DayCache<[f64]> }
impl MinuteCache {
    fn new(path: &std::path::Path) -> MinuteCache { MinuteCache { bars: DayCache::new(path), vols: DayCache::new(path) } }
}
pub fn day_cache_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VAULT_DAY_CACHE").map_or(true, |v| v != "0"))
}
/// Identity of a data file when it was loaded: (device, inode, length, mtime, ctime with nanoseconds).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FileStamp(u64, u64, u64, i64, i64, i64, i64);
impl FileStamp {
    pub fn of(path: &std::path::Path) -> Option<FileStamp> {
        use std::os::unix::fs::MetadataExt;
        let m = std::fs::metadata(path).ok()?;
        Some(FileStamp(m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec()))
    }
}
/// PERF-1: the parsed value of each day block of one data file (minutes, minute volumes, option chains), keyed by date (the day
/// index maps each date to exactly one block). The file's stamp is taken when the series is loaded, together with its day index:
/// - every access first compares the file with that stamp; a changed (or vanished) file is REFUSED (the caller's existing "no data
///   for this day" value), because its day index offsets are no longer valid either; nothing cached is served for it;
/// - the stamp is compared again after a read, so a read torn by a concurrent rewrite is refused and never kept;
/// - only a successful parse is kept: an I/O error (outer None) or a parse failure (Some(None)) is returned and recomputed next time.
/// When the file did not exist at load (no stamp) nothing is kept or compared (the original read-every-time path).
/// VAULT_DAY_CACHE=0 keeps nothing; the stamp checks still apply, so cache on and off return the same values.
pub struct DayCache<T: ?Sized> { stamp: Option<FileStamp>, on: bool, map: std::sync::RwLock<std::collections::HashMap<String, std::sync::Arc<T>>> }
impl<T: ?Sized> DayCache<T> {
    pub fn new(path: &std::path::Path) -> DayCache<T> { DayCache { stamp: FileStamp::of(path), on: day_cache_on(), map: Default::default() } }
    #[cfg(test)]
    pub fn set_on(&mut self, on: bool) { self.on = on; }
    fn unchanged(&self, path: &std::path::Path) -> bool { self.stamp.is_none() || FileStamp::of(path) == self.stamp }
    /// None = refused (file changed since load or during the read) or the read failed; Some(None) = the block did not parse.
    pub fn get(&self, path: &std::path::Path, date: &str, make: impl FnOnce() -> Option<Option<std::sync::Arc<T>>>) -> Option<Option<std::sync::Arc<T>>> {
        if !self.unchanged(path) { return None; }
        let keep = self.on && self.stamp.is_some();
        if keep { if let Some(v) = self.map.read().unwrap_or_else(|e| e.into_inner()).get(date) { return Some(Some(v.clone())); } }
        let v = make()?;
        if !self.unchanged(path) { return None; }
        // concurrent first readers may both parse; the first insert wins and both values are equal (same bytes, same stamp)
        if keep { if let Some(a) = &v { self.map.write().unwrap_or_else(|e| e.into_inner()).entry(date.to_string()).or_insert_with(|| a.clone()); } }
        Some(v)
    }
}
fn read_block(path: &std::path::Path, off: u64, n: usize) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    f.seek(SeekFrom::Start(off)).ok()?;
    let mut buf = vec![0u8; n];
    f.read_exact(&mut buf).ok()?;
    Some(buf)
}

/// R4 #658: (is every minute price of the day a whole number, how far outside the daily range a bar may lie). Nine NIFTY 50 days of
/// 2009-2010 carry rounded minutes, so there 0.5 point is rounding, not a bad tick. (The FUT1 lift is taken off before the test.)
/// R4 #737 (1): a US daily bar in whole cents is a rounded print, so a minute may lie half a cent outside it.
fn slack(date: &str, m: &[Bar1], (lo, hi): (f64, f64), us: bool) -> (bool, f64) {
    let sh = crate::fut1::minute_shift(date);
    let int = |v: f64| (v - sh - (v - sh).round()).abs() < 1e-6;
    let whole = m.len() >= 300 && m.iter().all(|b| int(b.o) && int(b.h) && int(b.l) && int(b.c)); // R4 #692: a short all-integer day gets no slack
    let cent = |v: f64| (v * 100.0 - (v * 100.0).round()).abs() < 1e-6;
    let tol = if whole { 0.5 } else if us && cent(lo) && cent(hi) { 0.005 } else { 0.0 };
    (whole, tol + 1e-9 * hi.abs())
}

impl Minutes {
    /// The minute file this series was read from (R4 #416: the FUT1.days.csv expiry table sits next to it).
    pub fn file(&self) -> &std::path::Path { &self.path }
    /// None when the ticker has no minute files (every current result then stays exactly as before).
    pub fn load(dir: &str, ticker: &str) -> Option<Minutes> {
        let t = ticker.replace(' ', "_");
        let text = std::fs::read_to_string(format!("{dir}/{t}.m1idx.csv")).ok()?;
        let idx: BTreeMap<String, (u64, usize)> = text.lines().skip(1).filter_map(|l| {
            let mut f = l.split(',');
            Some((f.next()?.to_string(), (f.next()?.parse().ok()?, f.next()?.parse().ok()?)))
        }).collect();
        let path: std::path::PathBuf = format!("{dir}/{t}.m1.csv").into();
        (!idx.is_empty()).then(|| Minutes { parsed: std::sync::Arc::new(MinuteCache::new(&path)), idx, path, cut: 0, range: Default::default(), px: Default::default() })
    }
    /// Q18 (R4 #361 (2), 19 Nov 2026): read every day's minutes through the DAILY bar the engine trades on. A minute bar whose low/high lies outside the day's
    /// daily low..high is dropped (missing, never altered); a day with more than a tenth of its bars outside is rejected (None = no minutes for that day).
    pub fn with_daily(mut self, rows: &[crate::Row]) -> Minutes { self.range = rows.iter().map(|r| (r.date.clone(), (r.low, r.high))).collect(); self }
    /// True for a US minute file (SPY, SPX): everything but the NSE ones.
    fn us(&self) -> bool { !self.path.file_name().and_then(|n| n.to_str()).map_or(false, |n| n.starts_with("NIFTY") || n.starts_with("INDIA")) }
    fn read_through_daily(&self, date: &str, mut m: Vec<Bar1>) -> Option<Vec<Bar1>> {
        // R4 #737 (2): on an official NYSE early close the minutes from 13:00 are after the session; left out before the 10 % test.
        if self.us() && crate::nyse_early::early_close(date) { m.retain(|b| b.m < 13 * 60); }
        let Some(&range) = self.range.get(date) else { return Some(m) };
        self.through(date, m, range)
    }
    /// The daily-bar filter of fills and (R4 #824) MAE/MFE: bars past `lo..hi` by more than `slack` are dropped; None = over a tenth dropped.
    pub fn through(&self, date: &str, m: Vec<Bar1>, (lo, hi): (f64, f64)) -> Option<Vec<Bar1>> {
        let (whole, tol) = slack(date, &m, (lo, hi), self.us());
        let cut = |v: f64| v.max(lo).min(hi);
        let keep: Vec<Bar1> = m.iter().filter(|b| b.l >= lo - tol && b.h <= hi + tol)
            .map(|&b| if whole { Bar1 { o: cut(b.o), h: cut(b.h), l: cut(b.l), c: cut(b.c), ..b } } else { b }).collect();
        if (m.len() - keep.len()) * 10 > m.len() { None } else { Some(keep) }
    }
    pub fn first(&self) -> &str { self.idx.keys().next().map_or("", |s| s.as_str()) }
    pub fn last(&self) -> &str { self.idx.keys().next_back().map_or("", |s| s.as_str()) }
    /// The day's minutes in time order, or None (no file, day excluded, or a malformed row).
    /// The same file with `day()` stopping before minute-of-day `m` (e.g. 15:30 = 930: the futures daily bar excludes those
    /// minutes, so a walk over them would leave the bar). One shared copy per (file, cut).
    pub fn cut_at(&self, m: u16) -> &'static Minutes {
        use std::sync::{Mutex, OnceLock};
        static C: OnceLock<Mutex<std::collections::HashMap<(std::path::PathBuf, u16), &'static Minutes>>> = OnceLock::new();
        let mut g = C.get_or_init(Default::default).lock().unwrap();
        g.entry((self.path.clone(), m)).or_insert_with(|| Box::leak(Box::new(Minutes { idx: self.idx.clone(), path: self.path.clone(), cut: m, range: self.range.clone(), parsed: self.parsed.clone(), px: self.px.clone() })))
    }
    /// R4 #851: `cut_at` with the complete blank-volume sessions readable as days too, for the minute walk of a card reading no
    /// volume: such a day is a bar like any other, so the order of its levels comes from its minutes.
    pub fn cut_with_blank_days(&self, ticker: &str, m: u16) -> &'static Minutes {
        use std::sync::{Mutex, OnceLock};
        static C: OnceLock<Mutex<std::collections::HashMap<(std::path::PathBuf, u16), &'static Minutes>>> = OnceLock::new();
        let mut g = C.get_or_init(Default::default).lock().unwrap();
        g.entry((self.path.clone(), m)).or_insert_with(|| {
            let mut idx = self.idx.clone();
            for (d, &at) in &self.px {
                if !idx.contains_key(d) && self.fut_bar(ticker, d).is_some() { idx.insert(d.clone(), at); }
            }
            Box::leak(Box::new(Minutes { idx, path: self.path.clone(), cut: m, range: self.range.clone(), parsed: self.parsed.clone(), px: self.px.clone() }))
        })
    }
    /// R4 #824 / #918: how far a price may lie outside this day's daily bar.
    pub fn tolerance(&self, date: &str, bar: (f64, f64)) -> f64 { slack(date, &self.day_raw(date).unwrap_or_default(), bar, self.us()).1 }
    pub fn day(&self, date: &str) -> Option<Vec<Bar1>> { MINUTES_READ.with(|f| f.set(true)); self.day_raw(date).and_then(|m| self.read_through_daily(date, m)) }
    /// M2-1216: true when the day's FIRST minute (the session-open minute of the file) lies outside the daily low..high and `read_through_daily`
    /// therefore dropped it. The only fact the minute walk uses to treat daily open -> first kept minute as travelled, not a jump.
    pub fn opening_minute_dropped(&self, date: &str) -> bool {
        let Some(&(lo, hi)) = self.range.get(date) else { return false };
        let Some(m) = self.day_raw(date) else { return false };
        let tol = slack(date, &m, (lo, hi), self.us()).1;
        m.first().map_or(false, |b| b.l < lo - tol || b.h > hi + tol)
    }
    /// R4 #634 (1): whether `date`'s session is whole in this file (see `session_complete`).
    pub fn complete_day(&self, ticker: &str, date: &str) -> bool { self.day_raw(date).map_or(false, |m| session_complete(!ticker.starts_with("NIFTY"), date, &m)) }
    fn day_raw(&self, date: &str) -> Option<Vec<Bar1>> { self.block(*self.idx.get(date)?, date) }
    /// R4 #651: a futures day's prices (before 15:30) whatever its volume column says, for MAE/MFE only. Never for signals or fills.
    pub fn price_day(&self, date: &str) -> Option<Vec<Bar1>> {
        let mut m = self.block(*self.px.get(date)?, date)?;
        m.retain(|z| z.m < 15 * 60 + 30);
        (!m.is_empty()).then_some(m)
    }
    fn block(&self, (off, n): (u64, usize), date: &str) -> Option<Vec<Bar1>> {
        // PERF-1: outer None = refused (file changed) or the block could not be read (None before, as now); inner = the parse
        let parsed = self.parsed.bars.get(&self.path, date, || {
            let buf = read_block(&self.path, off, n)?;
            let Ok(text) = std::str::from_utf8(&buf) else { return Some(None) };
            let all: Option<Vec<Bar1>> = text.lines().map(|l| {
                let v: Vec<&str> = l.split(',').collect();
                if v.len() < 6 || v[0] != date { return None; }
                let (hh, mm) = v[1].split_once(':')?;
                let num = |s: &str| s.parse::<f64>().ok();
                Some(Bar1 { m: hh.parse::<u16>().ok()? * 60 + mm.parse::<u16>().ok()?, o: num(v[2])?, h: num(v[3])?, l: num(v[4])?, c: num(v[5])? })
            }).collect();
            Some(all.map(std::sync::Arc::from))
        })?;
        let all: Option<Vec<Bar1>> = parsed.map(|v| v.to_vec());
        let all = all.map(|v| if self.cut == 0 { v } else { v.into_iter().filter(|z| z.m < self.cut).collect() });
        // Q536: minutes of a FUT1 run of a minute-resolved card are lifted by the day's back-adjustment offset (0 outside such a run)
        let sh = crate::fut1::minute_shift(date);
        let all = all.map(|v| if sh == 0.0 { v } else { v.into_iter().map(|z| Bar1 { o: z.o + sh, h: z.h + sh, l: z.l + sh, c: z.c + sh, ..z }).collect() });
        all
    }
}


/// Lane M1 (17 Nov 2026, R4 #346 (4)): NIFTY / BANKNIFTY futures 1-minute with volume, staged by lane DI
/// (`<dir>/<TICKER>.FUT1.m1.csv`: Date,Time,Open,High,Low,Close,Volume,OI). One pass builds the day index in memory; a day
/// with any empty or unreadable (or negative) Volume (DI blanked flagged days) or a malformed row is left OUT, never filled; a minute with Volume 0 is
/// a quiet minute and is kept (P19, R4 #443; a day with no volume at all is left out). The minute
/// stamped 15:30 (auction-time bar, after the 15:30 session close the engine uses) is dropped by `fut_day`.
impl Minutes {
    pub fn scan_fut(path: &str) -> Option<Minutes> {
        use std::io::BufRead;
        let parsed = std::sync::Arc::new(MinuteCache::new(std::path::Path::new(path))); // PERF-1: stamped before the day index is built
        let mut r = std::io::BufReader::new(std::fs::File::open(path).ok()?);
        let mut idx: BTreeMap<String, (u64, usize)> = BTreeMap::new();
        let mut px: BTreeMap<String, (u64, usize)> = BTreeMap::new();
        let mut priced = true;
        let (mut line, mut pos) = (String::new(), 0u64);
        let (mut cur, mut start, mut ok, mut pos_vol): (String, u64, bool, bool) = (String::new(), 0, true, false); // Q462 scratch: pos_vol = some minute has volume > 0
        let mut head = true;
        loop {
            line.clear();
            let n = r.read_line(&mut line).ok()?;
            let end = n == 0;
            let f: Vec<&str> = line.trim_end().split(',').collect();
            let date = if end || head { "" } else { f[0] };
            if date != cur {
                if !cur.is_empty() && ok && pos_vol { idx.insert(cur.clone(), (start, (pos - start) as usize)); }
                if !cur.is_empty() && priced { px.insert(cur.clone(), (start, (pos - start) as usize)); }
                cur = date.to_string(); start = pos; ok = true; pos_vol = false; priced = true;
            }
            if end { break; }
            if !head && ok { ok = f.len() >= 8 && !f[6].is_empty() && f[6].parse::<f64>().is_ok_and(|v| v >= 0.0) && f[2..6].iter().all(|v| v.parse::<f64>().is_ok()); if ok && f[6].parse::<f64>().is_ok_and(|v| v > 0.0) { pos_vol = true; } }
            if !head && priced { priced = f.len() >= 8 && f[2..6].iter().all(|v| v.parse::<f64>().is_ok()); }
            head = false;
            pos += n as u64;
        }
        (!idx.is_empty()).then(|| Minutes { parsed, idx, path: path.into(), cut: 0, range: Default::default(), px })
    }
    /// R4 #851: the minutes (before 15:30) of a day that is a daily bar of a card reading no volume, with the day's volume: every
    /// `fut_day`, plus a complete session with valid prices whose volume column is blank (volume None, never filled).
    pub fn fut_bar(&self, ticker: &str, date: &str) -> Option<(Vec<Bar1>, Option<f64>)> {
        if let Some((m, v)) = self.fut_day(date) { return Some((m, Some(v.iter().sum()))); }
        let m = self.price_day(date)?; // not `day`: a blank volume column keeps the date out of its index
        // REV-1225: new days arrive every night, so a minute with impossible prices refuses the whole blank-volume day
        let valid = |b: &Bar1| [b.o, b.h, b.l, b.c].iter().all(|v| v.is_finite() && *v > 0.0) && b.l <= b.o.min(b.c) && b.h >= b.o.max(b.c);
        (session_complete(!ticker.starts_with("NIFTY"), date, &m) && m.iter().all(valid)).then_some((m, None))
    }
    /// The day's minutes with their volumes (before 15:30), or None.
    pub fn fut_day(&self, date: &str) -> Option<(Vec<Bar1>, Vec<f64>)> {
        let m = self.day(date)?;
        let &(off, n) = self.idx.get(date)?;
        // PERF-1: the day's volume column, parsed once (same rules as `day`)
        let vols = self.parsed.vols.get(&self.path, date, || {
            let buf = read_block(&self.path, off, n)?;
            let Ok(text) = std::str::from_utf8(&buf) else { return Some(None) };
            Some(text.lines().map(|l| l.split(',').nth(6)?.parse::<f64>().ok()).collect::<Option<Vec<f64>>>().map(std::sync::Arc::from))
        })??;
        let v: Vec<f64> = vols.to_vec();
        if v.len() != m.len() { return None; }
        let k = m.iter().position(|z| z.m >= 15 * 60 + 30).unwrap_or(m.len());
        let (m, v) = (m[..k].to_vec(), v[..k].to_vec());
        (!m.is_empty()).then_some((m, v))
    }
}

/// Lane IN2 (17 Nov 2026, R4 #340): daily NIFTY / BANKNIFTY futures volume as the volume proxy of a price-only index. Sum of every
/// minute's Volume of the day in `<dir>/<TICKER>.FUT1.m1.csv` (the 15:30-15:39 minutes included: DI's volume gate compares the
/// whole day with bhavcopy). A day with any empty or unreadable Volume (DI blanked it) is OMITTED, never estimated.
pub fn fut_daily_volume(path: &str) -> BTreeMap<String, f64> {
    use std::io::BufRead;
    let mut out: BTreeMap<String, f64> = BTreeMap::new();
    let Ok(f) = std::fs::File::open(path) else { return out };
    let (mut cur, mut sum, mut ok) = (String::new(), 0.0f64, true);
    let mut flush = |cur: &str, sum: f64, ok: bool, out: &mut BTreeMap<String, f64>| { if ok && !cur.is_empty() && sum > 0.0 { out.insert(cur.to_string(), sum); } };
    for l in std::io::BufReader::new(f).lines().skip(1).map_while(Result::ok) {
        let v: Vec<&str> = l.split(',').collect();
        if v.len() < 8 { continue; }
        if v[0] != cur { flush(&cur, sum, ok, &mut out); cur = v[0].to_string(); sum = 0.0; ok = true; }
        match v[6].parse::<f64>() { Ok(x) if x.is_finite() && x >= 0.0 => sum += x, _ => ok = false }
    }
    flush(&cur, sum, ok, &mut out);
    out
}

/// Regular-session opening minute (start-stamped exchange clock): US 09:30 ET; NSE 09:55 before 2010-01-04,
/// 09:00 until the pre-open call auction began on 2010-10-18, 09:15 since.
pub fn session_open(ticker: &str, date: &str) -> u16 {
    if !ticker.starts_with("NIFTY") { return 9 * 60 + 30; }
    if date < "2010-01-04" { 9 * 60 + 55 } else if date < "2010-10-18" { 9 * 60 } else { 9 * 60 + 15 }
}

/// A resting stop order level: `up` = buy stop (touched when high >= level), else sell stop (low <= level).
#[derive(Clone, Copy, Debug)]
pub struct Level { pub up: bool, pub px: f64 }

#[derive(Debug, PartialEq)]
pub enum Touch {
    /// Level `k` was touched first, in bar `bar`; fill = the level, or the bar's open when the bar opened through it
    /// (fills price at the minute's open, never its close: the store README's rule).
    Hit { k: usize, bar: usize, px: f64 },
    /// One minute reached two levels and did not open through either, so their order is unknown from 1-minute OHLC.
    /// The caller applies its declared convention and the case is listed in the verification report.
    Ambiguous { bar: usize },
    None,
}

/// R4 #923: a price within 1e-9 relative of a level IS that level (float sums: 128.02 + 0.02 > 128.04).
/// `at or through` rules use px_ge / px_le, `through / beyond` rules use px_gt / px_lt.
pub fn same_px(px: f64, lv: f64) -> bool { (px - lv).abs() <= 1e-9 * px.abs() }
pub fn px_ge(px: f64, lv: f64) -> bool { px >= lv || same_px(px, lv) }
pub fn px_le(px: f64, lv: f64) -> bool { px <= lv || same_px(px, lv) }
pub fn px_gt(px: f64, lv: f64) -> bool { px > lv && !same_px(px, lv) }
pub fn px_lt(px: f64, lv: f64) -> bool { px < lv && !same_px(px, lv) }
pub fn touched(b: &Bar1, lv: Level) -> bool { if lv.up { px_ge(b.h, lv.px) } else { px_le(b.l, lv.px) } }
pub fn fill_px(b: &Bar1, lv: Level) -> f64 { if lv.up { b.o.max(lv.px) } else { b.o.min(lv.px) } }

/// First level touched in bars[from..].
pub fn first_touch(bars: &[Bar1], from: usize, levels: &[Level]) -> Touch {
    for (bar, b) in bars.iter().enumerate().skip(from) {
        let hit: Vec<usize> = (0..levels.len()).filter(|&k| touched(b, levels[k])).collect();
        match hit.len() {
            0 => continue,
            1 => return Touch::Hit { k: hit[0], bar, px: fill_px(b, levels[hit[0]]) },
            _ => {
                let at_open: Vec<usize> = hit.iter().copied().filter(|&k| if levels[k].up { px_ge(b.o, levels[k].px) } else { px_le(b.o, levels[k].px) }).collect();
                return if at_open.len() == 1 { Touch::Hit { k: at_open[0], bar, px: b.o } } else { Touch::Ambiguous { bar } };
            }
        }
    }
    Touch::None
}

/// One day of the 15-Minute ADX Breakout (ATS Ch 20 / PTJ Day Trading) in one direction on 1-minute bars.
/// Window = the first 15 minutes from the session's opening clock. Entry stop one tick beyond the window extreme,
/// protective stop at the opposite extreme -/+ `stop_tick`; after a stop-out the same entry stop is live again from the
/// next minute ("it is correct to re-enter"), at most `cap` entries a day. A minute that both fills and reaches the stop:
/// the extreme nearer the minute's open came first [convention of the ptjdt module, fitted to the book's Examples 5 and
/// 11]; a stop-level touch while flat is ignored. Returns (fill, Some(stop exit) | None = held to the close, ambiguous).
pub fn adx15_day(b: &[Bar1], open: u16, up: bool, tick: f64, stop_tick: f64, cap: usize) -> Vec<(f64, Option<f64>, bool)> {
    adx15_day_at(b, open, up, tick, stop_tick, cap).into_iter().map(|(px, xs, amb, ..)| (px, xs, amb)).collect()
}
/// R4 #600: adx15_day plus where each entry and exit sit (held = the close of the last bar).
pub fn adx15_day_at(b: &[Bar1], open: u16, up: bool, tick: f64, stop_tick: f64, cap: usize) -> Vec<(f64, Option<f64>, bool, At, At)> {
    use crate::intraday_ep::Fill;
    let k0 = b.iter().position(|z| z.m >= open + 15).unwrap_or(b.len());
    if k0 == 0 || k0 == b.len() { return vec![]; }
    let h15 = b[..k0].iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
    let l15 = b[..k0].iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
    let entry = Level { up, px: if up { h15 + tick } else { l15 - tick } };
    let stop = Level { up: !up, px: if up { l15 - stop_tick } else { h15 + stop_tick } };
    let mut out: Vec<(f64, Option<f64>, bool, At, At)> = vec![];
    let mut pos: Option<(f64, bool, At)> = None;
    for z in &b[k0..] {
        if let Some((px, amb, at)) = pos {
            if touched(z, stop) {
                let xp = fill_px(z, stop);
                out.push((px, Some(xp), amb, at, (z.m, Fill::level(z, xp))));
                pos = None;
            }
            continue; // a minute that stops a position never re-enters
        }
        if out.len() >= cap || !touched(z, entry) { continue; }
        let px = fill_px(z, entry);
        let at = (z.m, Fill::level(z, px));
        if touched(z, stop) {
            let stop_first = if up { crate::intraday_ep6::open_side(z.o, z.h, z.l).is_gt() } else { crate::intraday_ep6::open_side(z.o, z.h, z.l).is_lt() };
            if stop_first { pos = Some((px, true, at)); } else { out.push((px, Some(stop.px), true, at, (z.m, Fill::Touch))); }
        } else {
            pos = Some((px, false, at));
        }
    }
    if let Some((px, amb, at)) = pos { out.push((px, None, amb, at, (b[b.len() - 1].m, Fill::Close))); }
    out
}

// ---- intraday wave 1 (claude/intraday-w1): one stop-entry day trade, shared by the wave-1 book modules
/// Entry levels live from bar `from`: the first one touched fills (at the level, or the minute's open when it opened
/// through it); two touched in one minute without opening through exactly one = unknown order: no trade. `stop(k, fill)`
/// = the protective stop for entry k (None = no stop). In the fill minute [convention]: if that minute opened beyond the
/// stop (its extreme there may have come before the fill), the stop counts only if the minute closed beyond it; otherwise
/// a touch of the stop counts as filled then stopped (as Pinball / 80-20). Both exit at the stop level. Later minutes fill
/// the stop at its level or at the minute's open. Returns (entry k, fill, Some(stop exit) | None = not stopped).
pub fn stop_entry_day(b: &[Bar1], from: usize, entries: &[Level], stop: &dyn Fn(usize, f64) -> Option<Level>) -> Option<(usize, f64, Option<f64>)> {
    stop_entry_day_at(b, from, entries, stop).map(|(k, px, xs, ..)| (k, px, xs))
}
/// (start of the minute, how the fill sits in it), as `filled` takes it.
pub type At = (u16, crate::intraday_ep::Fill);
/// R4 #600: stop_entry_day plus where the entry and the exit sit; not stopped = the close of the last bar.
pub fn stop_entry_day_at(b: &[Bar1], from: usize, entries: &[Level], stop: &dyn Fn(usize, f64) -> Option<Level>) -> Option<(usize, f64, Option<f64>, At, At)> {
    use crate::intraday_ep::Fill;
    let Touch::Hit { k, bar, px } = first_touch(b, from, entries) else { return None };
    let z = &b[bar];
    let at = (z.m, Fill::level(z, px));
    let held = b.last().map(|l| (l.m, Fill::Close))?;
    let Some(s) = stop(k, px) else { return Some((k, px, None, at, held)) };
    let beyond = |v: f64| if s.up { px_ge(v, s.px) } else { px_le(v, s.px) };
    if if beyond(z.o) { beyond(z.c) } else { touched(z, s) } { return Some((k, px, Some(s.px), at, (z.m, Fill::Touch))); }
    Some(match first_touch(b, bar + 1, &[s]) { Touch::Hit { px: xp, bar: xb, .. } => (k, px, Some(xp), at, (b[xb].m, Fill::level(&b[xb], xp))), _ => (k, px, None, at, held) })
}

/// A same-day (or carried) trade on the minute path.
pub fn day_trade(dir: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str, open: bool) -> crate::connors::Trade {
    crate::connors::Trade { dir, legs: vec![crate::connors::Leg { i, px, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: xi, open, exits: Vec::new() }
}

/// R4 #600: a day_trade that registers its fill minutes: (start of the 1-minute bar, how the fill sits in it) for the first entry and the last exit.
/// Call it on the finished trade: the key holds its entry and exit prices.
pub fn filled(ticker: &str, t: crate::connors::Trade, (em, eh): (u16, crate::intraday_ep::Fill), (xm, xh): (u16, crate::intraday_ep::Fill)) -> crate::connors::Trade {
    use crate::intraday_ep::Fill;
    note_fill(ticker, &t, (if matches!(eh, Fill::Open) { em.saturating_sub(1) } else { em }, xm, matches!(xh, Fill::Close)));
    t
}

/// R4 #634 (1): a session is complete when at most 5 of its minutes are missing and it starts within 5 minutes of the open and reaches the
/// close. US 09:30-15:59, a half day (last minute 12:59-13:17) at its own length; NSE 09:15-15:29, opening 09:55 before 2010.
pub fn session_complete(us: bool, date: &str, m: &[Bar1]) -> bool {
    let (open, mut close) = if us { (570, 959) } else { (if date < "2010-01-04" { 595 } else { 555 }, 929) };
    let (Some(first), Some(last)) = (m.first(), m.last()) else { return false };
    if us && (779..=797).contains(&last.m) { close = 779; }
    first.m <= open + 5 && last.m + 2 >= close && m.iter().filter(|b| (open..=close).contains(&b.m)).count() + 5 > (close - open) as usize
}

/// W3 17 Nov (R4 #349): the entry and exit minute of trades that fill at an N-minute bar close or inside a minute (kftsm_zones), so
/// MAE/MFE stop at the fill. A Trade carries no minute and has 400+ construction sites, so the card registers each trade here under
/// (ticker, entry bar, entry price, exit bar, exit price, direction); accounting::path_points looks it up. (entry minute, exit minute,
/// exit at that minute's close). Minute = start of the 1-minute bar. Trades with the same prices on one day share a key, so the registrations
/// are kept in order (R4 #907 (2)); `set_twin` says which of them the ledger is reading (its place holds for a trade list cut after the run), else the last one counts.
type FillKey = (String, usize, u64, usize, u64, i8);
// REV-1224-k3fix2: per thread and per run (the key has no card id). A run and its ledger are on one thread.
thread_local! {
    static FILLS: std::cell::RefCell<std::collections::HashMap<FillKey, Vec<(u16, u16, bool)>>> = Default::default();
    static TWIN: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    static FILL_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}
/// Held for the duration of a card run: the outermost one empties the map, a nested run (fut1::reopen) keeps it.
pub struct FillScope;
impl Drop for FillScope { fn drop(&mut self) { FILL_DEPTH.with(|d| d.set(d.get() - 1)); } }
pub fn fill_scope() -> FillScope {
    if FILL_DEPTH.with(|d| d.replace(d.get() + 1)) == 0 { clear_fills(); }
    FillScope
}
pub fn clear_fills() { REVERSALS.with(|f| f.borrow_mut().clear()); CLOSE_LOTS.with(|f| f.borrow_mut().clear()); FILLS.with(|f| f.borrow_mut().clear()); FUT_FILLS.with(|f| f.borrow_mut().clear()); CLOSE_EXITS.with(|f| f.borrow_mut().clear()); PIECE_MIN.with(|f| f.borrow_mut().clear()); }
thread_local! { static CLOSE_EXITS: std::cell::RefCell<std::collections::HashSet<FillKey>> = Default::default(); }
/// R4 #634 (2): a trade that leaves at the close by the card's rule registers it, so path_points reads the whole exit day even when
/// the signal day is earlier. Call it on the finished trade.
pub fn at_close(ticker: &str, t: crate::connors::Trade) -> crate::connors::Trade { CLOSE_EXITS.with(|f| f.borrow_mut().insert(fill_key(ticker, &t))); t }
pub fn left_at_close(ticker: &str, t: &crate::connors::Trade) -> bool { CLOSE_EXITS.with(|f| f.borrow().contains(&fill_key(ticker, t))) }
thread_local! { static REVERSALS: std::cell::RefCell<std::collections::HashMap<FillKey, bool>> = Default::default(); }
/// R4 #916: notes each trade whose exit is the opposite entry of the same run (same bar, same price) when that entry was a resting order
/// (true = a stop). bwntd's "fractal" and bwtc2's "super AO" entries are stops under their signal names.
pub fn note_reversals(ticker: &str, trades: &[crate::connors::Trade]) {
    let mut entries: std::collections::HashMap<(usize, i8), Vec<(f64, bool)>> = Default::default();
    for u in trades {
        let k = u.entry_kind;
        let stop = k.contains("stop") || k == "fractal" || k == "super AO";
        if stop || k.contains("limit") { entries.entry((u.legs[0].i, u.dir as i8)).or_default().push((u.legs[0].px, stop)); }
    }
    for t in trades.iter().filter(|t| !t.open) {
        let x = t.exits.last().map_or(t.exit_px, |p| p.1);
        let hit = entries.get(&(t.exit_i, -(t.dir as i8))).and_then(|v| v.iter().find(|e| (e.0 - x).abs() <= 1e-9 * x.abs()));
        if let Some(&(_, stop)) = hit { REVERSALS.with(|f| f.borrow_mut().insert(fill_key(ticker, t), stop)); }
    }
}
pub fn reversed_by_stop(ticker: &str, t: &crate::connors::Trade) -> Option<bool> { REVERSALS.with(|f| f.borrow().get(&fill_key(ticker, t)).copied()) }
thread_local! { static CLOSE_LOTS: std::cell::RefCell<std::collections::HashMap<FillKey, usize>> = Default::default(); }
/// R4 #754.1: a card that lists one exit piece per lot says how many of the trailing pieces left at the close (1 when it says nothing).
pub fn note_close_lots(ticker: &str, t: &crate::connors::Trade, n: usize) { CLOSE_LOTS.with(|f| f.borrow_mut().insert(fill_key(ticker, t), n)); }
pub fn close_lots(ticker: &str, t: &crate::connors::Trade) -> usize { CLOSE_LOTS.with(|f| f.borrow().get(&fill_key(ticker, t)).copied()).unwrap_or(1) }
thread_local! { static PIECE_MIN: std::cell::RefCell<std::collections::HashMap<FillKey, u16>> = Default::default(); }
/// MAE/MFE: the first minute at which a scale-out's FIRST piece could leave (its order did not exist before). Call it on the finished trade.
pub fn note_piece_minute(ticker: &str, t: &crate::connors::Trade, m: u16) { PIECE_MIN.with(|f| f.borrow_mut().insert(fill_key(ticker, t), m)); }
pub fn piece_minute(ticker: &str, t: &crate::connors::Trade) -> Option<u16> { PIECE_MIN.with(|f| f.borrow().get(&fill_key(ticker, t)).copied()) }
thread_local! { static FUT_FILLS: std::cell::RefCell<std::collections::HashSet<FillKey>> = Default::default(); }
/// R4 #605: `filled` for a trade whose prices come from the futures series (`fut`): path_points then reads Ctx::fut.
pub fn filled_on(fut: bool, ticker: &str, t: crate::connors::Trade, e: At, x: At) -> crate::connors::Trade {
    if fut { FUT_FILLS.with(|f| f.borrow_mut().insert(fill_key(ticker, &t))); }
    filled(ticker, t, e, x)
}
/// A futures trade filled inside the minutes `em` (`ec` = at their last close) and left inside `xm` (`xc`), registered.
pub fn emit_on(ticker: &str, t: crate::connors::Trade, em: &[Bar1], ec: bool, xm: &[Bar1], xc: bool) -> crate::connors::Trade {
    let e = bar_at(em, t.legs[0].px, ec);
    // an exit in the entry bar is looked for from the entry minute on
    let from = if std::ptr::eq(em.as_ptr(), xm.as_ptr()) { xm.iter().position(|z| z.m >= e.0).unwrap_or(0) } else { 0 };
    let x = bar_at(&xm[from..], t.exits.last().map_or(t.exit_px, |p| p.1), xc);
    filled_on(true, ticker, t, e, x)
}
/// For a book whose fill minutes are already noted: they belong to the futures series.
pub fn mark_fut(ticker: &str, t: &crate::connors::Trade) { FUT_FILLS.with(|f| f.borrow_mut().insert(fill_key(ticker, t))); }
pub fn on_fut(ticker: &str, t: &crate::connors::Trade) -> bool { FUT_FILLS.with(|f| f.borrow().contains(&fill_key(ticker, t))) }
/// Where a fill at `px` sits inside the minutes `m` of the bar (or day) it was made on; `close` = at the close of the last one.
/// shortcut: a level fill takes the first minute that reaches px; pass `m` from the entry minute on for an exit in the entry bar.
pub fn bar_at(m: &[Bar1], px: f64, close: bool) -> At {
    use crate::intraday_ep::Fill;
    let (Some(first), Some(last)) = (m.first(), m.last()) else { return (0, Fill::Open) };
    if close { return (last.m, Fill::Close); }
    if px == first.o { return (first.m, Fill::Open); }
    if let Some(z) = m.iter().find(|z| z.l <= px && px <= z.h) { return (z.m, Fill::level(z, px)); }
    m.windows(2).find(|w| (w[0].c - px) * (w[1].o - px) < 0.).map_or((last.m, Fill::Touch), |w| (w[1].m, Fill::Open))
}
/// R4 #725: register a trade whose entry minute the card named (`e`) and whose exit was settled on the daily bar `i` (open `o`):
/// an exit at that open sits in the first minute, else in the first minute that reaches it. No minutes that day = unregistered.
pub fn filled_daily_exit(x: &crate::connors::Ctx, t: crate::connors::Trade, e: At, o: f64) -> crate::connors::Trade {
    let Some(m) = crate::intraday_w2b::day(x, t.exit_i).filter(|m| !m.is_empty()) else { return t };
    let px = t.exit_px;
    let xat = if px == o { (m[0].m, crate::intraday_ep::Fill::Open) } else { bar_at(&m, px, false) };
    filled(&x.r[t.exit_i].ticker, t, e, xat)
}
fn fill_key(ticker: &str, t: &crate::connors::Trade) -> FillKey { (ticker.to_string(), t.legs[0].i, t.legs[0].px.to_bits(), t.exit_i, t.exit_px.to_bits(), t.dir as i8) }
pub fn note_fill(ticker: &str, t: &crate::connors::Trade, v: (u16, u16, bool)) {
    FILLS.with(|f| f.borrow_mut().entry(fill_key(ticker, t)).or_default().push(v));
}
/// A wrapper that re-prices or re-indexes a card's trade (fut1::reopen) carries its registered fill minutes to the new key.
pub fn move_fill(ticker: &str, from: &crate::connors::Trade, to: &crate::connors::Trade) {
    let all = FILLS.with(|f| f.borrow().get(&fill_key(ticker, from)).cloned());
    if let Some(v) = all { FILLS.with(|f| f.borrow_mut().insert(fill_key(ticker, to), v)); }
    if let Some(m) = piece_minute(ticker, from) { note_piece_minute(ticker, to, m); }
    if close_lots(ticker, from) > 1 { note_close_lots(ticker, to, close_lots(ticker, from)); }
    if left_at_close(ticker, from) { CLOSE_EXITS.with(|f| f.borrow_mut().insert(fill_key(ticker, to))); }
}
pub fn fill_minutes(ticker: &str, t: &crate::connors::Trade) -> Option<(u16, u16, bool)> {
    let (n, of) = TWIN.with(|t| t.get());
    FILLS.with(|f| f.borrow().get(&fill_key(ticker, t)).and_then(|v| v.get(if of == 0 { v.len() } else { n }).or(v.last()).copied()))
}
/// For each trade of one run: (its place among the trades with the same fill key, how many share it).
pub fn twins(trades: &[crate::connors::Trade]) -> Vec<(usize, usize)> {
    let mut seen = std::collections::HashMap::new();
    let keys: Vec<_> = trades.iter().map(|t| fill_key("", t)).collect();
    let place: Vec<usize> = keys.iter().map(|k| { let n = seen.entry(k).or_insert(0); *n += 1; *n - 1 }).collect();
    keys.iter().zip(place).map(|(k, n)| (n, seen[k])).collect()
}
/// Which of the trades sharing a key the next lookups are for; (0, 0) = none.
pub fn set_twin(t: (usize, usize)) { TWIN.with(|c| c.set(t)); }

thread_local! { static MINUTES_READ: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Was any minute day read on this thread since the last call? (R4 #988: a run that reads minutes is a minute-bar run.)
pub fn take_minutes_read() -> bool { MINUTES_READ.with(|f| f.replace(false)) }
/// R4 #988 (4): the cards whose SPX trades the late open changes.
pub const FIRST_OPEN_CARDS: &[&str] = &[
    "acbff_3rd_fade", "acbff_contract", "acbff_cup_3day", "acbff_fade_rev", "acbff_forever_long", "atm00_gold_digger",
    "ats_1234", "ats_8day_hl_reversal", "ats_gipsons", "ats_two_for_one", "axsym_gap_breakout", "bab80_daytrade",
    "bfmm_mm2_es", "bfmm_mm2_nq", "bfmmx_esl4", "bfmmx_s4", "btp2_1234_long", "btp2_1234_short",
    "btp2_8day_hl_reversal_long", "btp2_8day_hl_reversal_short", "btp2_gipsons_long", "btp2_momentum_ma_long", "btp2_momentum_ma_short", "btp2_smtp_long",
    "btp2_smtp_short", "btp2_wide_range_exhaustion_gap_long", "btp_dvmtm_short", "btp_turtle_thrust", "ch_bta2_bottom_fish_generic", "ch_bta2_xopp",
    "ch_bta2_xopp_trail", "cov_turtle_s1", "cov_turtle_s2", "cwin_double_window", "cwin_first_window", "dbnotp_abc_currency",
    "dbnotp_abc_index", "dbnotp_abc_stock", "dbnotp_abc_trail", "dl10b_egp", "dlost_bow_tie", "dlost_simple_pb",
    "dlost_tko", "dlost_tpp", "fot08_fib_pivots", "fxfs_weekly", "fxgap_m", "fxim_h4",
    "gfstsb_channel", "gfstsb_perfect_order", "j9s1_long", "j9s1_short", "jbcdt_gap_go", "jbeft_oc_osc",
    "jbid_inside_day", "jcmtt_propulsion", "jkppnt_code", "jnits_impact", "jr_zulu", "jrfsp_weekly_breakout",
    "kftsm_zones", "klhpt_cci_right", "klhpt_rsi_coaster", "kzmzn_hv_nr4_or_ib", "lcttr_minor", "lgtt30_tt30", "lgvp_volpat",
    "lpgap_fade_spx", "ltcoat_coat_tails", "lwdg2_0105", "lwicw_oops_tdom_buy", "lwicw_oops_tdom_sell", "lwlts_hh1",
    "lwlts_hh10", "lwlts_hh15", "lwlts_mon_gap_t500", "lwlts_oops_buy", "lwlts_oops_sell_ma9", "lwlts_vb_sp_40_200",
    "lwnl_nov97_td6_buy_30d", "lwnl_proj_contra", "lwnl_pullback", "mhp_ftse_12_20041015", "mhs_sp830120_1", "mhs_sp830330_1",
    "mhs_sp830825_1", "mtenl_dx2", "prime9_long", "prime9_short", "rcmm_20", "rcmm_55",
    "rdhft_ema3_turn", "rwmts_2h_cb15_8", "rwmts_2h_rsi400", "rwmts_2h_stoch_cci", "rwmts_30m_rsi100h", "rwmts_60m_rsi_cross",
    "rwtlc_adx_hivol_ct", "scluisi_nr", "sflot_otf", "sprfs_hvr_nr4", "sprfs_hvr_nr4ib", "sprfs_nr4ib",
    "ss_hist_vol_crabel", "ss_holy_grail", "ss_id_nr4", "ss_momentum_pinball", "ss_three_day_unfilled_gap", "stad13_volex",
    "stad2_adxdiff", "stad5_stochob", "stad7_fibret",
    "stkch_gap_fgd_long", "stkch_gap_fgd_short", "stkch_gap_fgu_long", "stkch_gap_fgu_short", "strtw_meander1_long", "strtw_meander1_short",
    "tbabc_micro_m", "tbabc_micro_w", "tcdt_ctl_p300", "tcdt_ctl_p600", "tcdt_id_m160", "tcdt_idnr4_m160",
    "tcdt_idnr4_m80", "tcdt_nr4_p160", "tcdt_nr7_m160", "tcdt_nr7_m80", "tcdt_triseg_orb", "tcdt_ws4_p160",
    "tcdt_ws4_p80", "tcdt_ws7_p160", "tcdt_ws7_p80", "upg18_traders_dream", "wwnc_rt", "wwnc_tbp",
];
/// R4 #988 (a): the cards whose level is set from the entry price: their own engine fills late (`open_entry`), and the
/// after-run pass only checks that it left no entry behind.
pub const ENTRY_LEVEL_CARDS: &[&str] = &[
    "acbff_contract", "acbff_fade_rev", "acbff_forever_long", "atm00_gold_digger", "ats_1234", "ats_8day_hl_reversal", "ats_gipsons", "ats_two_for_one", "bab80_daytrade",
    "bfmm_mm2_es", "bfmm_mm2_nq", "bfmmx_esl4", "bfmmx_s4", "btp2_1234_long", "btp2_1234_short", "btp2_8day_hl_reversal_long", "btp2_8day_hl_reversal_short", "btp2_gipsons_long",
    "btp2_momentum_ma_long", "btp2_momentum_ma_short", "btp2_smtp_long", "btp2_smtp_short", "btp2_wide_range_exhaustion_gap_long", "btp_dvmtm_short", "btp_turtle_thrust",
    "ch_bta2_bottom_fish_generic", "ch_bta2_xopp", "ch_bta2_xopp_trail", "cov_turtle_s1", "cov_turtle_s2", "cwin_double_window", "cwin_first_window", "dbnotp_abc_currency",
    "dbnotp_abc_index", "dbnotp_abc_stock", "dbnotp_abc_trail", "dl10b_egp", "dlost_bow_tie", "dlost_simple_pb", "dlost_tko", "dlost_tpp", "fot08_fib_pivots", "fxfs_weekly",
    "fxgap_m", "fxim_h4", "j9s1_long", "j9s1_short", "jbcdt_gap_go", "jbeft_oc_osc", "jbid_inside_day", "jcmtt_propulsion", "jnits_impact", "jr_zulu", "klhpt_cci_right",
    "klhpt_rsi_coaster", "lcttr_minor", "lgtt30_tt30", "lpgap_fade_spx", "lwicw_oops_tdom_buy", "lwicw_oops_tdom_sell", "lwlts_hh1", "lwlts_hh10", "lwlts_hh15", "lwlts_mon_gap_t500",
    "lwlts_oops_buy", "lwlts_oops_sell_ma9", "lwlts_vb_sp_40_200", "lwnl_nov97_td6_buy_30d", "lwnl_proj_contra", "lwnl_pullback", "mhp_ftse_12_20041015", "mhs_sp830120_1",
    "mhs_sp830330_1", "mhs_sp830825_1", "mtenl_dx2", "rcmm_20", "rcmm_55", "rdhft_ema3_turn", "rwmts_2h_cb15_8", "rwmts_2h_rsi400", "rwmts_2h_stoch_cci", "rwmts_30m_rsi100h",
    "rwmts_60m_rsi_cross", "rwtlc_adx_hivol_ct", "ss_hist_vol_crabel", "ss_holy_grail", "ss_id_nr4", "stad13_volex", "stad5_stochob", "stad7_fibret", "stkch_gap_fgd_long", "stkch_gap_fgd_short",
    "stkch_gap_fgu_long", "stkch_gap_fgu_short", "strtw_meander1_long", "strtw_meander1_short", "tbabc_micro_m", "tbabc_micro_w", "upg18_traders_dream",
];
pub const LATE_OPEN_NOTE: &str = " Fills at the open: the S&P 500 cash index's first prints are stale, so on its 1-minute bars an order due at the first open fills at the open of the 2nd minute (6th before 2017); NIFTY 50 and NIFTY Bank fill at the first open, and before 18 Oct 2010 no future is held to measure that print.";
pub fn late_open_notes(v: &mut [crate::connors::StrategyDef]) {
    for d in v.iter_mut().filter(|d| FIRST_OPEN_CARDS.contains(&d.id)) { d.notes = Box::leak(format!("{}{LATE_OPEN_NOTE}", d.notes).into_boxed_str()); }
}

/// (minutes of bar i, index of the late minute), counted from the session's open (the first minute may be missing).
fn late_minute(x: &crate::connors::Ctx, ticker: &str, i: usize) -> Option<(Vec<Bar1>, usize)> {
    let date = &x.r[i].date;
    let m = x.minutes?.day(date)?;
    let from = session_open(ticker, date) + if date.as_str() >= "2017" { 1 } else { 5 };
    let at = m.iter().position(|b| b.m >= from)?;
    Some((m, at))
}

thread_local! { static LATE: std::cell::Cell<Option<(usize, u16)>> = const { std::cell::Cell::new(None) }; }
/// The late minute, when `open_entry` moved an entry of bar i: that day's minute walk starts there (nothing fills before the entry).
pub fn late_bar(i: usize) -> Option<u16> { LATE.get().filter(|l| l.0 == i).map(|l| l.1).or_else(|| FORCED.with(|f| f.borrow().get(&i).copied())) }
/// R4 #1077 (2), #1096: days (bar -> late minute) on which an SPX stop or limit level was touched in the excluded first
/// minutes. The order works from the late minute only: already beyond there, it fills at that open, else at the next touch.
pub type Forced = std::collections::HashMap<usize, u16>;
thread_local! { static FORCED: std::cell::RefCell<Forced> = Default::default(); }
/// Returns the previous set, for connors::run to restore (a card may run another one).
pub fn force_late(f: Forced) -> Forced { FORCED.with(|c| c.replace(f)) }
pub fn forced(i: usize) -> bool { FORCED.with(|f| f.borrow().contains_key(&i)) }
/// The days of the stop and limit fills (entries and adds) in `trades` whose level an excluded minute reached.
pub fn excluded_fills(x: &crate::connors::Ctx, trades: &[crate::connors::Trade]) -> Forced {
    let mut out = Forced::new();
    let Some(ticker) = x.r.first().map(|r| r.ticker.as_str()).filter(|t| *t == "SPX") else { return out };
    for t in trades.iter().filter(|t| matches!(t.entry_kind, "stop" | "limit")) {
        let reg = fill_minutes(ticker, t);
        for (n, l) in t.legs.iter().enumerate() {
            let Some((m, at)) = late_minute(x, ticker, l.i) else { continue };
            // an order the card itself places later in the day is not one of these
            if n == 0 && reg.is_some_and(|v| v.0 >= m[at].m) { continue; }
            // which way the price travels to the level: by the order type, and by the side of the open it sits on (some tables
            // sell on the way up). Either one marks the day: a marked day is only walked from the late minute, so that is safe.
            let by_type = (t.entry_kind == "stop") == (t.dir > 0.0);
            let o = x.o[l.i];
            let ups = [by_type, if same_px(l.px, o) { by_type } else { l.px > o }];
            // or the market is already past it there without having touched it before (a gap inside the excluded minutes)
            let hit = ups.iter().any(|&up| {
                (if up { m[at].o > l.px } else { m[at].o < l.px }) && !same_px(m[at].o, l.px) || m[..at].iter().any(|b| if up { px_ge(b.h, l.px) } else { px_le(b.l, l.px) })
            });
            if hit { out.insert(l.i, m[at].m); }
        }
    }
    out
}
thread_local! { static LISTED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
/// R4 #988 ADDENDUM 4 (a): (open, high, low) a card may use on bar i: after a late entry that day, from the late minute on.
pub fn entry_bar(x: &crate::connors::Ctx, i: usize) -> (f64, f64, f64) {
    let day = late_bar(i).and_then(|at| {
        let m = x.minutes?.day(&x.r[i].date)?;
        let m = from_entry(&m, Some(at));
        Some((m.first()?.o, m.iter().fold(f64::MIN, |a, b| a.max(b.h)), m.iter().fold(f64::MAX, |a, b| a.min(b.l))))
    });
    day.unwrap_or((x.o[i], x.h[i], x.l[i]))
}
/// connors::run, per card: a shared engine moves an entry only for the listed cards (R4 #988 (d): the rest stay under #996).
pub fn start_card(id: &str) { LATE.set(None); LISTED.set(FIRST_OPEN_CARDS.contains(&id)); }

/// R4 #988 (a): the late price and minute of an entry stop (side `d`, level `lv`) that the session's first print is already through.
pub fn late_through(x: &crate::connors::Ctx, i: usize, d: f64, lv: f64) -> Option<(f64, u16)> {
    let first = late_minute(x, &x.r.get(i)?.ticker, i)?.0.first()?.o;
    // the daily open, or the first minute's print where the two feeds differ
    [x.o[i], first].into_iter().filter(|o| d * (o - lv) >= 0.0 || same_px(*o, lv)).find_map(|o| match open_entry(x, i, o) { (p, Some(m)) => Some((p, m)), _ => None })
}
/// R4 #988 (a): an entry stop already through at the open fills at the late price, and its day is walked from that minute.
pub fn gapped_entry<'a>(x: &crate::connors::Ctx, i: usize, b: &'a [Bar1], d: f64, lv: f64) -> (&'a [Bar1], f64) {
    if let Some((p, m)) = late_through(x, i, d, lv) { return (from_entry(b, Some(m)), p); }
    (b, lv)
}

/// R4 #988 (a): for a card whose level is set from the entry price. Call it on the fill of an entry order working at bar i's
/// open (market at the open, or a resting order the open passed): on SPX the late price and its minute, so the card takes its
/// levels from the price really paid and walks from that minute. A level fill, another market or a day without minutes: (px, None).
pub fn open_entry(x: &crate::connors::Ctx, i: usize, px: f64) -> (f64, Option<u16>) {
    let late = x.r.get(i).filter(|r| r.ticker == "SPX" && LISTED.get()).and_then(|r| {
        let (m, at) = late_minute(x, &r.ticker, i)?;
        let first = same_px(px, r.open) || (!x.minutes?.opening_minute_dropped(&r.date) && same_px(px, m[0].o));
        first.then(|| (m[at].o, Some(m[at].m)))
    });
    if let Some((_, Some(m))) = late { LATE.set(Some((i, m))); }
    late.unwrap_or((px, None))
}
/// R4 #988 ADDENDUM 4 (b): call on `open_entry`'s price for a limit entry (side d, limit lv). A limit never fills worse than
/// its limit: it then rests from the late minute on and fills at lv when a minute reaches it; None = no trade that day.
pub fn limit_fill(x: &crate::connors::Ctx, i: usize, d: f64, lv: f64, p: f64) -> Option<f64> {
    let Some(at) = late_bar(i) else { return Some(p) };
    if d * (p - lv) <= 0.0 || same_px(p, lv) { return Some(p); }
    let m = x.minutes?.day(&x.r[i].date)?;
    let touch = from_entry(&m, Some(at)).iter().find(|b| if d > 0.0 { b.l <= lv } else { b.h >= lv }).map(|b| b.m);
    LATE.set(touch.map(|m| (i, m)));
    touch.map(|_| lv)
}
/// R4 #1096 (A): `limit_fill` for a stop entry. The late price counts only if it is at or beyond `lv`; else the next touch.
pub fn stop_fill(x: &crate::connors::Ctx, i: usize, d: f64, lv: f64, p: f64) -> Option<f64> { limit_fill(x, i, -d, lv, p) }
/// The minutes of an entry day from the late entry's minute on (all of them for any other fill).
pub fn from_entry(m: &[Bar1], at: Option<u16>) -> &[Bar1] {
    at.and_then(|a| m.iter().position(|b| b.m >= a)).map_or(m, |k| &m[k..])
}

/// R4 #988: the first prints of the cash S&P 500 are stale, so an order due at the session's first open fills at the open of the
/// 2nd minute (from 2017) or the 6th (before). One place for every minute-bar card: prices equal to that open are replaced after
/// the run; levels and windows are left as read. A same-day exit that the minutes reach only before the entry fill moves to the
/// entry price's side of it: at the later open when already beyond, else at the next touch, else at the close.
// shortcut: a level the card set from the stale entry price (stop = entry - x) keeps its value; re-derive per card if a ruling asks.
pub fn late_open_fill(x: &crate::connors::Ctx, trades: &mut [crate::connors::Trade], entry_level: bool) -> usize {
    let Some(ticker) = x.r.first().map(|r| r.ticker.as_str()).filter(|t| *t == "SPX") else { return 0 };
    let Some(min) = x.minutes else { return 0 };
    let mut left = 0; // entries of an entry-level card still at the first print
    for t in trades {
        let before = t.clone();
        // the minutes the run's card registered for this trade: (entry, exit, exit at the close)
        let reg = fill_minutes(ticker, t);
        let day = |i: usize| late_minute(x, ticker, i);
        // the late minute when `px` is the day's first print and the order (registered at `when`) was filled there
        let late = |i: usize, px: f64, when: Option<u16>| {
            let (m, at) = day(i)?;
            let first = same_px(px, x.r[i].open) || (!min.opening_minute_dropped(&x.r[i].date) && same_px(px, m[0].o));
            (first && when.is_none_or(|w| w <= m[0].m)).then_some((m, at))
        };
        let kind = t.entry_kind;
        let mut entry_at = None;
        for (n, l) in t.legs.iter_mut().enumerate() {
            if kind == "close" { break; }
            if let Some((m, at)) = late(l.i, l.px, if n == 0 { reg.map(|v| v.0) } else { None }) {
                // moving it here would leave the card's levels on the old price: count it instead
                if entry_level { left += 1; continue; }
                l.px = m[at].o;
                if n == 0 { entry_at = Some((l.i, m, at)); }
            }
        }
        // an exit on bar `i` at `px`: at that day's first open the late open; reached only before a late entry that day, moved after it
        let first_leg = t.legs[0].i;
        let exit = |i: usize, px: f64| {
            if i != first_leg {
                // a later bar: an order working from the day's start; never a close order
                let at_close = reg.is_some_and(|v| v.2) || same_px(px, x.r[i].close);
                return match late(i, px, reg.map(|v| v.1)) { Some((m, at)) if !at_close => m[at].o, _ => px };
            }
            // the entry bar: only an exit the late entry overtakes
            let Some((_, m, at)) = entry_at.as_ref().filter(|e| e.0 == i) else { return px };
            let reached = |b: &Bar1| px_ge(px, b.l) && px_le(px, b.h);
            if same_px(px, x.r[i].close) || !m[..*at].iter().any(reached) || m[*at..].iter().any(reached) { return px; }
            // a stop sits below a long's entry (above a short's), a target on the other side
            let stop = (px - before.legs[0].px) * before.dir < 0.;
            if (m[*at].o - px) * before.dir * if stop { -1. } else { 1. } >= 0. { m[*at].o } else { m[m.len() - 1].c }
        };
        if t.exits.is_empty() {
            if !t.open { t.exit_px = exit(t.exit_i, t.exit_px); }
        } else {
            let mut moved = false;
            for e in &mut t.exits { let p = exit(e.0, e.1); moved |= p != e.1; e.1 = p; }
            // the ledger's exit price is the weighted average of the pieces
            if moved { t.exit_px = t.exits.iter().map(|e| e.1 * e.2).sum(); }
        }
        if t.legs[0].px != before.legs[0].px || t.exit_px != before.exit_px {
            move_fill(ticker, &before, t);
            if let (Some(v), Some((_, m, at))) = (fill_minutes(ticker, t), entry_at) {
                note_fill(ticker, t, (v.0.max(m[at].m - 1), v.1.max(m[at].m), v.2));
            }
        }
    }
    left
}
// ---- end intraday wave 1

// ---- intraday wave 2a block (claude/intraday-w2a, 2026-10-29)
/// Minute days known to be wrong (data-verification-20261027): NIFTY 50 from 2026-08-11 has frozen 15:15-15:19 minutes and
/// a 15:20 spike outside NSE's official day range on every day. Wave-2a rules make no trade on such a day.
// ponytail: one hard-coded range; move to a rejected-days list in the minute builder when the file is re-sourced.
pub fn rejected_day(ticker: &str, date: &str) -> bool { ticker == "NIFTY 50" && date >= "2026-08-11" }
// ---- end intraday wave 2a block ----

// ---- lane K75 block (11 Nov 2026, R4 #279 (2)): first-hour / last-hour daily series from the real 1-minute bars
/// Same definition as library/intraday/build_session_series.py: OPEN60 = the minutes [open, open + 60) from the session's
/// opening minute (no value when the day lacks that minute); OPEN60_CLOSE = the close of the last minute in it (the price
/// at the end of the first hour); LAST60_OPEN = the open of the first minute at or after the day's last minute - 59 (the
/// price 60 minutes before the close). NaN on days without minutes (before / after the file, excluded days).
pub const SESSION_SERIES: [&str; 4] = ["OPEN60_HIGH", "OPEN60_LOW", "OPEN60_CLOSE", "LAST60_OPEN"];
pub fn session_series(m: &Minutes, ticker: &str, dates: &[&str]) -> [Vec<f64>; 4] {
    let mut out: [Vec<f64>; 4] = std::array::from_fn(|_| vec![f64::NAN; dates.len()]);
    for (i, d) in dates.iter().enumerate() {
        // the rejected NIFTY 50 minutes (R4 #285; intraday_w2b::day applies the same rule to every other minute rule)
        // only for LAST60_OPEN: the bad minutes are at 15:15-15:20, so the first-hour series stay good (lead 25 Dec 2026)
        let bad = ticker == "NIFTY 50" && *d >= crate::intraday_w2b::NIFTY_BAD_FROM;
        let Some(b) = m.day(d) else { continue };
        let Some(last) = b.last().map(|z| z.m) else { continue };
        if let Some(z) = b.iter().find(|z| !bad && z.m + 59 >= last) { out[3][i] = z.o; }
        let so = session_open(ticker, d);
        if !b.iter().any(|z| z.m == so) { continue; }
        let w: Vec<&Bar1> = b.iter().filter(|z| z.m < so + 60).collect();
        out[0][i] = w.iter().map(|z| z.h).fold(f64::NEG_INFINITY, f64::max);
        out[1][i] = w.iter().map(|z| z.l).fold(f64::INFINITY, f64::min);
        out[2][i] = w[w.len() - 1].c;
    }
    out
}
// ---- end lane K75 block

#[cfg(test)]
mod tests {
    #[test]
    fn r4_737_half_cent_and_early_close() {
        let bars = [b(570, 100., 101.005, 99.995, 100.), b(779, 100., 100.5, 100., 100.), b(780, 100., 105., 99., 100.), b(781, 100., 105., 99., 100.)];
        let at = |file: &str, date: &str, hi: f64| {
            let mut m = Minutes { idx: Default::default(), path: file.into(), cut: 0, range: Default::default(), parsed: std::sync::Arc::new(MinuteCache::new(file.as_ref())), px: Default::default() };
            m.range.insert(date.into(), (100.0, hi));
            m.read_through_daily(date, bars.to_vec()).map(|v| v.len())
        };
        assert_eq!(at("SPY.m1.csv", "2024-11-29", 101.0), Some(2)); // early close: the two 13:00+ minutes left out first
        assert_eq!(at("SPY.m1.csv", "2024-11-27", 101.0), None); // full day: they are bad prints, more than a tenth
        assert_eq!(at("NIFTY_50.m1.csv", "2024-11-29", 101.0), None); // India untouched
        assert_eq!(at("SPY.m1.csv", "2024-11-29", 101.0001), None); // 4-decimal daily bar: no half cent, the 570 bar stays out
    }

    use super::*;
    fn b(m: u16, o: f64, h: f64, l: f64, c: f64) -> Bar1 { Bar1 { m, o, h, l, c } }
    // intraday wave 1
    #[test]
    fn entry_minute_open_equal_to_the_stop_counts_as_beyond_it() {
        // #923: the minute opens at the protective stop (equal within 1e-9), rallies into the entry and closes beyond the stop's other side
        let v = [b(0, 100., 101.5, 100., 101.2), b(1, 101.2, 101.3, 101.0, 101.1)];
        let buy = [Level { up: true, px: 101.0 }];
        for stop in [100.0, 100.0 * (1.0 - 1e-12), 100.0 * (1.0 + 1e-12)] {
            assert_eq!(stop_entry_day(&v, 0, &buy, &|_, _| Some(Level { up: false, px: stop })), Some((0, 101.0, None)));
        }
    }

    #[test]
    fn stop_entry_day_conventions() {
        let buy = [Level { up: true, px: 101.0 }];
        let st = |_: usize, px: f64| Some(Level { up: false, px: px - 1.0 }); // stop 100
        // fill, then stopped two minutes later at the level
        let v = [b(0, 100.5, 100.8, 100.4, 100.6), b(1, 100.6, 101.2, 100.5, 101.1), b(2, 101.1, 101.3, 99.8, 100.)];
        assert_eq!(stop_entry_day(&v, 0, &buy, &st), Some((0, 101.0, Some(100.0))));
        // fill minute also reaches the stop after opening between them: filled then stopped
        let w = [b(0, 100.5, 101.5, 99.9, 100.2)];
        assert_eq!(stop_entry_day(&w, 0, &buy, &st), Some((0, 101.0, Some(100.0))));
        // fill minute opened under the stop: stopped only if it closed under it
        let u = [b(0, 99.5, 101.5, 99.4, 100.8)];
        assert_eq!(stop_entry_day(&u, 0, &buy, &st), Some((0, 101.0, None)));
        let u2 = [b(0, 99.5, 101.5, 99.4, 99.9)];
        assert_eq!(stop_entry_day(&u2, 0, &buy, &st), Some((0, 101.0, Some(100.0))));
        // two entry levels in one minute: unknown order, no trade; no stop given: held
        let two = [Level { up: true, px: 101.0 }, Level { up: false, px: 99.0 }];
        assert_eq!(stop_entry_day(&[b(0, 100., 101.5, 98.5, 100.)], 0, &two, &|_, _| None), None);
        assert_eq!(stop_entry_day(&v, 0, &two, &|_, _| None), Some((0, 101.0, None)));
    }
    #[test]
    fn exact_touch_is_equal_despite_float_noise() {
        let day = [Bar1 { m: 0, o: 10.0, h: 12.0, l: 8.0, c: 10.0 }];
        let t = first_touch(&day, 0, &[Level { up: true, px: 10.0 + 1e-10 }, Level { up: false, px: 9.0 }]);
        assert_eq!(t, Touch::Hit { k: 0, bar: 0, px: 10.0 });
        let lv = 128.02 + 0.02; // 128.04000000000002
        assert!(128.04 < lv && same_px(128.04, lv));
        assert!(px_ge(128.04, lv) && px_le(128.04, lv) && !px_gt(128.04, lv) && !px_lt(128.04, lv));
        assert!(!px_ge(128.03, lv) && px_le(128.03, lv) && px_lt(128.03, lv) && px_gt(128.05, lv));
        assert!(touched(&b(0, 128., 128.04, 127.9, 128.), Level { up: true, px: lv }));
        assert!(!px_ge(f64::NAN, lv) && !px_le(128.04, f64::NAN) && px_gt(1.0, f64::NEG_INFINITY));
    }

    #[test]
    fn first_touch_orders_levels_and_fills_at_open_on_gaps() {
        let up = Level { up: true, px: 101.0 };
        let dn = Level { up: false, px: 99.0 };
        let bars = [b(0, 100., 100.5, 99.5, 100.), b(1, 100., 101.2, 99.8, 101.), b(2, 98., 98.5, 97., 98.)];
        assert_eq!(first_touch(&bars, 0, &[up, dn]), Touch::Hit { k: 0, bar: 1, px: 101.0 });
        assert_eq!(first_touch(&bars, 2, &[up, dn]), Touch::Hit { k: 1, bar: 2, px: 98.0 }); // gapped through: the open
        let both = [b(0, 100., 101.5, 98.5, 100.)];
        assert_eq!(first_touch(&both, 0, &[up, dn]), Touch::Ambiguous { bar: 0 });
        let gap = [b(0, 101.5, 101.6, 98.5, 100.)];
        assert_eq!(first_touch(&gap, 0, &[up, dn]), Touch::Hit { k: 0, bar: 0, px: 101.5 });
        assert_eq!(first_touch(&bars[..1], 0, &[up, dn]), Touch::None);
    }
    #[test]
    fn adx15_reenters_after_a_stop_and_caps_entries() {
        // window 09:30-09:44 high 101 low 99; tick 0.1 -> buy 101.1, stop 98.9
        let mut v: Vec<Bar1> = (0..15).map(|k| b(570 + k, 100., 101., 99., 100.)).collect();
        v.push(b(585, 100., 101.2, 100., 101.)); // fill 101.1
        v.push(b(586, 101., 101., 98.5, 98.6)); // stopped 98.9
        v.push(b(587, 99.5, 101.5, 99.5, 101.4)); // re-entry 101.1
        v.push(b(588, 101.4, 102., 101., 101.8)); // held to the close
        assert_eq!(adx15_day(&v, 570, true, 0.1, 0.1, 2), vec![(101.1, Some(98.9), false), (101.1, None, false)]);
        assert_eq!(adx15_day(&v, 570, true, 0.1, 0.1, 1), vec![(101.1, Some(98.9), false)]);
        // same-minute fill and stop, open nearer the high: fill then stop
        let mut w: Vec<Bar1> = (0..15).map(|k| b(570 + k, 100., 101., 99., 100.)).collect();
        w.push(b(585, 101., 101.5, 98.0, 98.2));
        assert_eq!(adx15_day(&w, 570, true, 0.1, 0.1, 1), vec![(101.1, Some(98.9), true)]);
    }
    #[test]
    fn reads_one_day_by_byte_range() {
        let dir = std::env::temp_dir().join(format!("m1test{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let body = "Date,Time,Open,High,Low,Close\n2020-01-02,09:30,1,2,0.5,1.5\n2020-01-02,09:31,1.5,2,1,1.75\n2020-01-03,09:30,3,3,3,3\n";
        std::fs::write(dir.join("NIFTY_50.m1.csv"), body).unwrap();
        std::fs::write(dir.join("NIFTY_50.m1idx.csv"), "Date,offset,bytes\n2020-01-02,30,59\n2020-01-03,89,25\n").unwrap();
        let m = Minutes::load(dir.to_str().unwrap(), "NIFTY 50").unwrap();
        assert_eq!(m.day("2020-01-02").unwrap(), vec![b(570, 1., 2., 0.5, 1.5), b(571, 1.5, 2., 1., 1.75)]);
        assert_eq!(m.day("2020-01-03").unwrap(), vec![b(570, 3., 3., 3., 3.)]);
        assert!(m.day("2020-01-06").is_none());
        assert_eq!((m.first(), m.last()), ("2020-01-02", "2020-01-03"));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn session_series_first_and_last_hour() {
        // lane K75: 09:30..09:31 then 10:29, 10:30, 15:00, 15:59; day 2 lacks its 09:30 minute (no OPEN60, LAST60 still)
        let dir = std::env::temp_dir().join(format!("m1k75{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let rows = ["2020-01-02,09:30,10,12,9,11", "2020-01-02,09:31,11,13,10.5,12", "2020-01-02,10:29,12,12.5,8,8.5", "2020-01-02,10:30,8.5,20,1,9",
            "2020-01-02,15:00,9,9,9,9", "2020-01-02,15:59,9,10,8,9.5", "2020-01-03,09:31,5,6,4,5", "2020-01-03,15:59,5,5,5,5"];
        let mut body = String::from("Date,Time,Open,High,Low,Close\n");
        let mut idx = String::from("Date,offset,bytes\n");
        for d in ["2020-01-02", "2020-01-03"] {
            let off = body.len();
            for r in rows.iter().filter(|r| r.starts_with(d)) { body.push_str(r); body.push('\n'); }
            idx.push_str(&format!("{d},{off},{}\n", body.len() - off));
        }
        std::fs::write(dir.join("SPY.m1.csv"), body).unwrap();
        std::fs::write(dir.join("SPY.m1idx.csv"), idx).unwrap();
        let m = Minutes::load(dir.to_str().unwrap(), "SPY").unwrap();
        let s = session_series(&m, "SPY", &["2019-12-31", "2020-01-02", "2020-01-03"]);
        assert_eq!((s[0][1], s[1][1], s[2][1], s[3][1]), (13., 8., 8.5, 9.)); // 10:30 is not in the first hour
        assert!(s.iter().all(|v| v[0].is_nan()) && s[0][2].is_nan() && s[2][2].is_nan() && s[3][2] == 5.);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn session_series_skips_rejected_nifty_days() {
        // R4 #285 with the lead's exemption: from NIFTY_BAD_FROM only the first-hour series are built
        let dir = std::env::temp_dir().join(format!("m1r285{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for d in ["2026-08-10", "2026-08-11"] {
            let off = body.len();
            body.push_str(&format!("{d},09:15,10,12,9,11\n{d},15:29,11,11,11,11\n"));
            idx.push_str(&format!("{d},{off},{}\n", body.len() - off));
        }
        std::fs::write(dir.join("SPY.m1.csv"), body).unwrap();
        std::fs::write(dir.join("SPY.m1idx.csv"), idx).unwrap();
        let m = Minutes::load(dir.to_str().unwrap(), "SPY").unwrap();
        let s = session_series(&m, "NIFTY 50", &["2026-08-10", "2026-08-11"]);
        assert_eq!(s[0][0], 12.);
        assert_eq!((s[0][1], s[1][1], s[2][1]), (12., 9., 11.));
        assert!(s[3][1].is_nan());
        std::fs::remove_dir_all(dir).unwrap();
    }
    /// K75 check against the real files (by hand; K75w/series_cmp.py compares with library/intraday/build_session_series.py):
    /// VAULT_M1_DIR=<data/intraday> K75_OUT=<dir> cargo test --release k75_series_dump -- --ignored
    #[test]
    #[ignore]
    fn k75_series_dump() {
        let (dir, out) = (std::env::var("VAULT_M1_DIR").unwrap(), std::env::var("K75_OUT").unwrap());
        for t in ["SPY", "SPX", "NIFTY 50", "NIFTYBANK"] {
            let m = Minutes::load(&dir, t).unwrap();
            let text = std::fs::read_to_string(format!("{dir}/{}.m1idx.csv", t.replace(' ', "_"))).unwrap();
            let dates: Vec<&str> = text.lines().skip(1).filter_map(|l| l.split(',').next()).collect();
            let s = session_series(&m, t, &dates);
            let body: String = dates.iter().enumerate().map(|(i, d)| format!("{d},{:?},{:?},{:?},{:?}\n", s[0][i], s[1][i], s[2][i], s[3][i])).collect();
            std::fs::write(format!("{out}/{}.rust.csv", t.replace(' ', "_")), body).unwrap();
        }
    }


    #[test]
    fn m1_fut_minutes_scan_blank_volume_day_absent_and_1530_dropped() {
        let dir = std::env::temp_dir().join(format!("m1fut{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("T.FUT1.m1.csv");
        std::fs::write(&f, "Date,Time,Open,High,Low,Close,Volume,OI\n2024-01-02,09:15,100,101,99,100.5,10,5\n2024-01-02,15:30,100,100,100,100,3,5\n2024-01-03,09:15,100,101,99,100,,5\n2024-01-03,09:16,100,101,99,100,7,5\n2024-01-04,09:15,1,2,0.5,1.5,4,5\n").unwrap();
        let m = Minutes::scan_fut(f.to_str().unwrap()).unwrap();
        assert!(m.fut_day("2024-01-03").is_none(), "blank volume: day absent, never filled");
        let (b, v) = m.fut_day("2024-01-02").unwrap();
        assert_eq!((b.len(), v), (1, vec![10.0])); // the 15:30 minute is dropped
        assert_eq!(m.fut_day("2024-01-04").unwrap().1, vec![4.0]);
        assert_eq!((m.first(), m.last()), ("2024-01-02", "2024-01-04"));
    }
    #[test]
    fn m1_fut_minutes_scan_zero_volume_minute_kept_all_zero_day_absent() {
        let dir = std::env::temp_dir().join(format!("m1futz{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("T.FUT1.m1.csv");
        std::fs::write(&f, "Date,Time,Open,High,Low,Close,Volume,OI\n2024-01-02,09:15,100,101,99,100.5,10,5\n2024-01-02,09:16,100,101,99,100.5,0,5\n2024-01-03,09:15,100,101,99,100,0,5\n2024-01-03,09:16,100,101,99,100,0,5\n2024-01-04,09:15,1,2,0.5,1.5,4,5\n").unwrap();
        let m = Minutes::scan_fut(f.to_str().unwrap()).unwrap();
        assert_eq!(m.fut_day("2024-01-02").unwrap().1, vec![10.0, 0.0], "P19: a zero-volume minute does not void the day");
        assert!(m.fut_day("2024-01-03").is_none(), "P19: a day with no volume at all stays absent");
        assert_eq!(m.fut_day("2024-01-04").unwrap().1, vec![4.0]);
    }
    /// Lane M1: hand-run dump of the two futures-volume cards on the real files for the pandas reference
    /// (M1_CSV=<idx_data.csv> M1_FUT_DIR=<staged/india> M1_OUT=<dir> cargo test --release m1_dump -- --ignored).
    #[test]
    #[ignore]
    fn m1_dump() {
        use std::io::Write;
        let (csv, dir, out) = (std::env::var("M1_CSV").unwrap(), std::env::var("M1_FUT_DIR").unwrap(), std::env::var("M1_OUT").unwrap());
        let data = crate::load_csv(&csv).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(format!("{out}/rust_trades.csv")).unwrap());
        writeln!(f, "id,ticker,variant,dir,entry_date,entry_px,exit_date,exit_px,reason").unwrap();
        for t in ["NIFTY 50", "NIFTYBANK"] {
            let rows = &data[t];
            let mut x = crate::connors::Ctx::new(rows, &[], &[]);
            x.fut = Minutes::scan_fut(&format!("{dir}/{}.FUT1.m1.csv", t.replace(' ', "_"))).map(|m| &*Box::leak(Box::new(m)));
            for (id, var, p) in [("as51_vwap_sd", "tgt1", vec![("tgt", 1.0)]), ("as51_vwap_sd", "tgt2", vec![("tgt", 2.0)]), ("jbudt_volspike", "bar10", vec![]), ("jbudt_volspike", "bar5", vec![("bar", 5.0)]), ("aanto_trend_one", "bar15", vec![]), ("dmpub_poly4", "d", vec![]), ("dmpub_fm4", "d", vec![]), ("tmem_bounce", "d", vec![]), ("tmem_escalator", "d", vec![]), ("tmem_opening", "d", vec![]), ("tmem_wider", "d", vec![]), ("tmem_modesc", "d", vec![]), ("pvbs_cam_h4", "d", vec![]), ("tdscal_scalper", "bar5", vec![])] {
                let p: crate::connors::Params = p.into_iter().map(|(k, v): (&str, f64)| (k.to_string(), v)).collect();
                let tr = if id.starts_with("as51") { Some(crate::books::as51ts::vwap_sd(&x, 0, rows.len() - 1, 2.0, p.get("tgt") == Some(&2.0))) } else if id.starts_with("aanto") { crate::books::aanto::run(id, &x, 0, rows.len() - 1, &p) } else if id.starts_with("tdscal") { crate::books::tdscal::run(id, &x, 0, rows.len() - 1, &p) } else if id.starts_with("dmpub") { crate::books::dmpub::run(id, &x, 0, rows.len() - 1, &p) } else if id.starts_with("pvbs") { crate::books::pvbs::run(id, &x, 0, rows.len() - 1, &p) } else if id.starts_with("tmem") { crate::books::tmem::run(id, &x, 0, rows.len() - 1, &p) } else { crate::books::jbudt::run(id, &x, 0, rows.len() - 1, &p) }.unwrap();
                for z in tr {
                    writeln!(f, "{id},{t},{var},{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason).unwrap();
                }
            }
        }
    }
}

#[cfg(test)]
mod in2_fut_volume_tests {
    #[test]
    fn day_sum_skips_a_day_with_any_empty_volume_and_never_fills() {
        let p = std::env::temp_dir().join(format!("in2_fut_{}.csv", std::process::id()));
        std::fs::write(&p, "Date,Time,Open,High,Low,Close,Volume,OI\n2020-01-01,09:15,1,1,1,1,10,5\n2020-01-01,15:30,1,1,1,1,5,5\n2020-01-02,09:15,1,1,1,1,,5\n2020-01-02,09:16,1,1,1,1,7,5\n2020-01-03,09:15,1,1,1,1,3,5\n").unwrap();
        let v = super::fut_daily_volume(p.to_str().unwrap());
        std::fs::remove_file(&p).ok();
        assert_eq!(v.len(), 2);
        assert_eq!((v["2020-01-01"], v["2020-01-03"]), (15.0, 3.0)); // 15:30 minute counted; 2020-01-02 (one empty field) is a gap
        assert!(super::fut_daily_volume("/nonexistent/none.csv").is_empty());
    }
}

#[cfg(test)]
mod q18_daily_range_tests {
    use super::*;
    fn load(name: &str, days: &[(&str, &[&str])]) -> Minutes {
        let dir = std::env::temp_dir().join(format!("{name}{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in days {
            let start = body.len();
            for l in *lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        Minutes::load(dir.to_str().unwrap(), "T").unwrap()
    }
    fn row(d: &str, lo: f64, hi: f64) -> crate::Row { crate::Row { ticker: "T".into(), date: d.into(), open: lo, high: hi, low: lo, close: hi, volume: None } }
    #[test]
    fn r4_988_connors_run_moves_an_open_exit_only() { // through run(), so removing the call there fails it
        let row = |d: &str, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "SPX".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        let r = vec![row("2020-01-02", 100., 101., 99., 100.), row("2020-01-03", 100., 101., 99., 100.), row("2020-01-06", 95., 100., 90., 99.8), row("2020-01-07", 105., 108., 104., 107.)];
        let dir = std::env::temp_dir().join(format!("r988-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (d, lines) in [("2020-01-06", ["09:30,95,95.5,90,91.5", "09:31,91.5,100,91.5,99.8"]), ("2020-01-07", ["09:30,105,105.5,104,105", "09:31,106,108,106,107"])] {
            let start = body.len();
            for l in lines { body.push_str(&format!("{d},{l}\n")); }
            idx.push_str(&format!("{d},{start},{}\n", body.len() - start));
        }
        std::fs::write(dir.join("T.m1.csv"), &body).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), &idx).unwrap();
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        let t = crate::connors::run("lwlts_oops_buy", &x, 0, 3, &Default::default()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        // entry: the stop at Friday's low, reached after the open: stays. Exit: the next open (105), moved to the 2nd-minute open.
        assert!(t.len() == 1 && t[0].legs[0].px == 99.0 && t[0].exit_px == 106.0, "{t:?}");
    }
    /// lpgap_fade_spx through run(): prior close 100, the minutes of `date` with daily open 80.
    fn fade(name: &str, date: &str, lines: &[&str], o: f64) -> crate::connors::Trade {
        let row = |d: &str, o: f64, h: f64, l: f64, c: f64| crate::Row { ticker: "SPX".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None };
        let r = vec![row("2000-01-03", 100., 101., 99., 100.), row(date, o, 90., 60., 70.)];
        let m = load(name, &[(date, lines)]).with_daily(&r);
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(m)));
        let t = crate::connors::run("lpgap_fade_spx", &x, 0, 1, &Default::default()).unwrap();
        assert_eq!(t.len(), 1, "{t:?}");
        t[0].clone()
    }
    #[test]
    fn r4_988_entry_level_card_takes_its_stop_from_the_late_entry() {
        let t = fade("fade_stop", "2020-01-06", &["09:30,80,85,80,84", "09:31,84,85,80,82", "09:32,82,83,63,70"], 80.);
        // entry at the 2nd minute (84), stop 95 % of the 20-point gap below it: 65, which 80 - 19 = 61 would not have reached
        assert_eq!((t.legs[0].px, t.exit_px), (84., 65.), "{t:?}");
    }
    #[test]
    fn r4_988_nothing_exits_before_a_late_entry() {
        let m: &'static Minutes = Box::leak(Box::new(load("late_exit", &[("2017-01-03", &["09:30,110,110,109,109", "09:31,100,101,95,100"])])));
        let rows = vec![crate::Row { ticker: "SPX".into(), date: "2017-01-03".into(), open: 110., high: 110., low: 95., close: 100., volume: None }];
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.minutes = Some(m);
        start_card("mhs_sp830825_1");
        assert_eq!(open_entry(&x, 0, 110.), (100., Some(571)));
        assert_eq!(entry_bar(&x, 0), (100., 101., 95.));
        // the 108 target was passed only before the entry: no "opened through" exit at 110; the stop is hit afterwards
        let (fill, _) = crate::intraday_ep6::stop_target(&x, 0, 1., 98., 108., true, ("stop", "target"), || Some((110., "opened through")));
        assert_eq!(fill, Some((98., "stop")));
        // limits (4 (b)): 100 is within a buy limit of 105; a buy limit of 98 waits for its own price; a sell limit of 105 is never reached
        let limit = |d, lv| { let p = open_entry(&x, 0, 110.).0; limit_fill(&x, 0, d, lv, p) };
        assert_eq!((limit(1., 105.), limit(1., 98.), limit(-1., 105.)), (Some(100.), Some(98.), None));
        // stops (R4 #1096 (A)): the late 100 is beyond a buy stop of 99, short of one of 101 (next touch) and of 105 (none)
        let stop = |d, lv| { let p = open_entry(&x, 0, 110.).0; stop_fill(&x, 0, d, lv, p) };
        assert_eq!((stop(1., 99.), stop(1., 101.), stop(1., 105.)), (Some(100.), Some(101.), None));
    }
    #[test]
    fn r4_988_a_dropped_first_minute_is_not_replaced_by_the_next_one() {
        // 09:30 lies outside the daily range and is dropped: 09:31's print is not stale, although it is the first one left
        let mut lines = vec!["09:30,200,200,200,200".to_string()];
        lines.extend((31..45).map(|k| format!("09:{k},{0},{0},{0},{0}", k + 40)));
        let t = fade("fade_drop", "2016-01-04", &lines.iter().map(|s| s.as_str()).collect::<Vec<_>>(), 80.);
        assert_eq!(t.legs[0].px, 71., "{t:?}");
    }
    #[test]
    fn r4_988_a_close_equal_to_the_open_stays() {
        let m: &'static Minutes = Box::leak(Box::new(load("close_open", &[("2017-01-03", &["09:30,100,101,99,100", "09:31,101,102,100,101"])])));
        let rows: Vec<crate::Row> = ["2017-01-02", "2017-01-03"].iter().map(|d| crate::Row { ticker: "SPX".into(), date: d.to_string(), open: 100., high: 102., low: 99., close: 100., volume: None }).collect();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.minutes = Some(m);
        let mut t = [day_trade(1., 0, 99.5, 1, 100., "r", "stop", false)];
        late_open_fill(&x, &mut t, false);
        assert_eq!(t[0].exit_px, 100.);
    }
    #[test]
    fn r4_988_spx_first_open_fills_at_the_late_open() {
        let day: &[&str] = &["09:30,100,100,90,95", "09:31,101,102,101,102", "09:32,102,103,102,103", "09:33,103,104,103,104",
            "09:34,104,105,104,105", "09:35,105,106,105,106", "09:36,106,107,106,107"];
        let m: &'static Minutes = Box::leak(Box::new(load("late_open", &[("2016-01-04", day), ("2017-01-03", day)])));
        let rows: Vec<crate::Row> = ["2016-01-04", "2017-01-03"].iter().map(|d| crate::Row { ticker: "SPX".into(), date: d.to_string(), open: 100., high: 107., low: 90., close: 107., volume: None }).collect();
        let mut x = crate::connors::Ctx::new(&rows, &rows, &[]);
        x.minutes = Some(m);
        let tr = |i, px, xp| day_trade(1., i, px, i, xp, "r", "open", false);
        let mut t = vec![tr(0, 100., 107.), tr(1, 100., 107.), tr(1, 100., 92.), tr(1, 103., 100.)];
        let mut held = tr(0, 100., 100.);
        held.exit_i = 1;
        t.push(held);
        let mut pieces = tr(1, 100., 100.5);
        pieces.exits = vec![(1, 100., 0.5), (1, 101., 0.5)];
        t.push(pieces);
        assert_eq!(late_open_fill(&x, &mut t.clone(), true), 5); // for an entry-level card these would be left over
        assert_eq!(late_open_fill(&x, &mut t, false), 0);
        let p = t.pop().unwrap();
        assert_eq!((p.exits[0].1, p.exit_px), (101., 101.));
        let got: Vec<(f64, f64)> = t.iter().map(|t| (t.legs[0].px, t.exit_px)).collect();
        // the card-side helper: the first open is replaced and the walk starts there; a level fill is left alone
        assert_eq!(open_entry(&x, 0, 100.), (105., Some(575)));
        assert_eq!(open_entry(&x, 1, 100.), (101., Some(571)));
        assert_eq!(open_entry(&x, 1, 103.), (103., None));
        assert_eq!(from_entry(&m.day("2017-01-03").unwrap(), Some(571)).len(), 6);
        // 6th minute before 2017, 2nd from it; a stop at 92 reached only before the late entry stays untouched above it: out at the close;
        // an exit at a later day's open is moved too; a level entry and a later touch of the open price on the entry bar are not.
        assert_eq!(got, vec![(105., 107.), (101., 107.), (101., 107.), (103., 100.), (105., 101.)]);
    }
    #[test]
    fn minute_outside_the_daily_range_is_dropped_and_a_mismatched_day_rejected() {
        let ten: Vec<String> = (0..10).map(|k| format!("09:{:02},100,101,99,100", 30 + k)).collect();
        let mut d1: Vec<&str> = ten.iter().map(|s| s.as_str()).collect();
        d1.push("09:40,100,150,99,100"); // one bar above the daily high of 101: 1 of 11 is not more than a tenth... 
        let d2: Vec<&str> = ten.iter().map(|s| s.as_str()).chain(["09:40,100,150,99,100", "09:41,100,100,60,100"]).collect(); // 2 of 12 outside: rejected
        let d3: Vec<&str> = ten.iter().map(|s| s.as_str()).collect();
        let m = load("q18", &[("2026-01-02", &d1), ("2026-01-05", &d2), ("2026-01-06", &d3)]);
        // without the daily rows nothing changes
        assert_eq!(m.day("2026-01-02").unwrap().len(), 11);
        let m = m.with_daily(&[row("2026-01-02", 99., 101.), row("2026-01-05", 99., 101.), row("2026-01-06", 99., 101.)]);
        let a = m.day("2026-01-02").unwrap(); // 1 of 11 outside: 11 > 10 -> 1*10 <= 11, kept without the bad bar, never altered
        assert_eq!((a.len(), a.iter().all(|b| b.h <= 101.)), (10, true));
        assert!(m.day("2026-01-05").is_none()); // 2 of 12 outside: more than a tenth
        assert_eq!(m.day("2026-01-06").unwrap().len(), 10);
        assert!(m.day("2026-01-07").is_none());
    }
    #[test]
    fn whole_number_days_allow_half_a_point_of_rounding() { // R4 #658, #692
        // n bars from 09:55, the first one `first`, the rest flat at 5200
        let day = |n: usize, first: &str| -> Vec<String> {
            (0..n).map(|k| { let t = 595 + k; format!("{:02}:{:02},{}", t / 60, t % 60, if k == 0 { first } else { "5200,5201,5200,5200" }) }).collect()
        };
        let (whole, paise, short) = (day(300, "5200,5222,5199,5200"), day(300, "5200.05,5222,5199,5200"), day(299, "5200,5222,5199,5200"));
        let v = |d: &'static str, x: &[String]| (d, x.iter().map(|l| &*Box::leak(l.clone().into_boxed_str())).collect::<Vec<&'static str>>());
        let days = [v("2009-12-31", &whole), v("2010-01-04", &paise), v("2010-01-05", &whole), v("2010-01-06", &whole), v("2010-01-07", &short)];
        let days: Vec<(&str, &[&str])> = days.iter().map(|(d, l)| (*d, &l[..])).collect();
        let m = load("q658", &days).with_daily(&[row("2009-12-31", 5199., 5221.85), row("2010-01-04", 5199., 5221.85),
            row("2010-01-05", 5199., 5221.5), row("2010-01-06", 5199., 5221.49999), row("2010-01-07", 5199., 5221.85)]);
        let d = m.day("2009-12-31").unwrap();
        assert!(d.len() == 300 && d[0].h == 5221.85 && d[0].o == 5200. && !m.opening_minute_dropped("2009-12-31"));
        assert!(m.day("2010-01-04").unwrap().len() == 299 && m.opening_minute_dropped("2010-01-04")); // paise day: no slack
        assert!(m.day("2010-01-05").unwrap()[0].h == 5221.5); // exactly 0.5 above: kept
        assert!(m.day("2010-01-06").unwrap().len() == 299); // 0.50001 above: dropped (the float allowance is 1e-9 of the high, about 0.000005)
        assert!(m.day("2010-01-07").unwrap().len() == 298); // 299 bars: not a whole-number day
    }
    #[test]
    fn opening_minute_dropped_only_when_the_first_minute_is_outside_the_daily_range() {
        // M2-1216: the walk treats daily open -> first kept minute as travelled ONLY for this fact
        let first_bad = ["09:30,100,150,99,100", "09:31,100,101,99,100", "09:32,100,101,99,100", "09:33,100,101,99,100", "09:34,100,101,99,100", "09:35,100,101,99,100", "09:36,100,101,99,100", "09:37,100,101,99,100", "09:38,100,101,99,100", "09:39,100,101,99,100", "09:40,100,101,99,100"];
        let mid_bad = ["09:30,100,101,99,100", "09:31,100,150,99,100", "09:32,100,101,99,100", "09:33,100,101,99,100", "09:34,100,101,99,100", "09:35,100,101,99,100", "09:36,100,101,99,100", "09:37,100,101,99,100", "09:38,100,101,99,100", "09:39,100,101,99,100", "09:40,100,101,99,100"];
        let late_start = ["09:55,100,101,99,100", "09:56,100,101,99,100"];
        let m = load("m2open", &[("2026-01-02", &first_bad), ("2026-01-05", &mid_bad), ("2026-01-06", &late_start)])
            .with_daily(&[row("2026-01-02", 99., 101.), row("2026-01-05", 99., 101.), row("2026-01-06", 99., 101.)]);
        assert!(m.opening_minute_dropped("2026-01-02") && m.day("2026-01-02").unwrap().len() == 10);
        assert!(!m.opening_minute_dropped("2026-01-05")); // a dropped mid-day minute: still a gap after it
        assert!(!m.opening_minute_dropped("2026-01-06")); // a file that simply starts late: a gap
        assert!(!m.opening_minute_dropped("2026-01-07")); // no minutes
    }
}

#[cfg(test)]
mod perf1_cache_tests {
    //! PERF-1 (review): the parsed-day cache never changes a value: cache on = cache off, a failed read or parse is not kept, and a
    //! data file rewritten after load is refused, never answered from the cache.
    use super::*;
    use std::sync::Arc;
    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("perf1_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    /// writes T.m1.csv + T.m1idx.csv; returns the minute file's path
    fn write_m1(d: &std::path::Path, days: &[(&str, &[&str])]) -> std::path::PathBuf {
        let (mut body, mut idx) = (String::from("Date,Time,Open,High,Low,Close\n"), String::from("Date,offset,bytes\n"));
        for (day, lines) in days {
            let start = body.len();
            for l in *lines { body.push_str(&format!("{day},{l}\n")); }
            idx.push_str(&format!("{day},{start},{}\n", body.len() - start));
        }
        std::fs::write(d.join("T.m1.csv"), &body).unwrap();
        std::fs::write(d.join("T.m1idx.csv"), &idx).unwrap();
        d.join("T.m1.csv")
    }
    fn set_on(m: &mut Minutes, on: bool) {
        let c = Arc::get_mut(&mut m.parsed).unwrap();
        c.bars.set_on(on);
        c.vols.set_on(on);
    }
    const DATES: [&str; 5] = ["2026-01-02", "2026-01-05", "2026-01-06", "2026-01-07", "2026-01-08"];
    fn sample(d: &std::path::Path) -> std::path::PathBuf {
        write_m1(d, &[
            ("2026-01-02", &["09:15,100.25,101,99.5,100.5", "09:16,100.5,100.75,100,100.25"]),
            ("2026-01-05", &["09:15,100,101,99,100", "09:16,x,101,99,100"]), // malformed minute: the day does not parse
            ("2026-01-06", &["09:15,100,101,99,100", "15:31,100,150,99,100"]),
            ("2026-01-07", &[]),
        ])
    }

    #[test]
    fn a_failed_read_or_parse_is_not_kept_and_a_parsed_day_is() {
        let d = dir("keep");
        let p = d.join("f.csv");
        std::fs::write(&p, "x\n").unwrap();
        let mut c: DayCache<[f64]> = DayCache::new(&p);
        c.set_on(true);
        assert!(c.get(&p, "d1", || None).is_none()); // I/O failure: returned, not kept
        assert_eq!(c.get(&p, "d1", || Some(Some(Arc::from(vec![1.0])))).unwrap().as_deref(), Some(&[1.0][..]));
        assert!(c.get(&p, "d2", || Some(None)).unwrap().is_none()); // parse failure: returned, not kept
        assert_eq!(c.get(&p, "d2", || Some(Some(Arc::from(vec![2.0])))).unwrap().as_deref(), Some(&[2.0][..]));
        // a parsed day is kept: the reader is not called again
        assert_eq!(c.get(&p, "d1", || panic!("kept day re-read")).unwrap().as_deref(), Some(&[1.0][..]));
        // a read torn by a rewrite (the file changes while the day is read) is refused and not kept
        let q = d.join("g.csv");
        std::fs::write(&q, "aaaa\n").unwrap();
        let mut t: DayCache<[f64]> = DayCache::new(&q);
        t.set_on(true);
        let torn = t.get(&q, "d1", || { std::thread::sleep(std::time::Duration::from_millis(20)); std::fs::write(&q, "bbbb\n").unwrap(); Some(Some(Arc::from(vec![9.0]))) });
        assert!(torn.is_none());
        assert!(t.map.read().unwrap().is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn cache_on_and_off_return_the_same_minutes() {
        let d = dir("onoff");
        sample(&d);
        let rows: Vec<crate::Row> = DATES.iter().map(|day| crate::Row { ticker: "T".into(), date: day.to_string(), open: 99., high: 101., low: 99., close: 100., volume: None }).collect();
        let mut on = Minutes::load(d.to_str().unwrap(), "T").unwrap().with_daily(&rows);
        let mut off = Minutes::load(d.to_str().unwrap(), "T").unwrap().with_daily(&rows);
        set_on(&mut on, true);
        set_on(&mut off, false);
        for _pass in 0..3 { // first pass fills the cache, later passes are hits
            for day in DATES { assert_eq!(on.day(day), off.day(day), "{day}"); }
        }
        assert!(on.day("2026-01-02").is_some() && on.day("2026-01-05").is_none());
        assert_eq!(on.parsed.bars.map.read().unwrap().len(), 3); // 01-02, 01-06 and the empty 01-07 parsed; the malformed 01-05 is not kept
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn cache_on_and_off_return_the_same_futures_minutes_and_volumes() {
        let d = dir("fut");
        let p = d.join("T.FUT1.m1.csv");
        std::fs::write(&p, "Date,Time,Open,High,Low,Close,Volume,OI\n\
            2026-01-02,09:15,100,101,99,100,10,5\n2026-01-02,15:29,100,101,99,100.5,7,5\n2026-01-02,15:30,100,101,99,100,3,5\n\
            2026-01-05,09:15,200,201,199,200,0,5\n2026-01-05,09:16,200,202,199,201,4,5\n").unwrap();
        let mut on = Minutes::scan_fut(p.to_str().unwrap()).unwrap();
        let mut off = Minutes::scan_fut(p.to_str().unwrap()).unwrap();
        set_on(&mut on, true);
        set_on(&mut off, false);
        for _pass in 0..3 { for day in ["2026-01-02", "2026-01-05", "2026-01-06"] { assert_eq!(on.fut_day(day), off.fut_day(day), "{day}"); assert_eq!(on.day(day), off.day(day)); } }
        let (m, v) = on.fut_day("2026-01-02").unwrap();
        assert_eq!((m.len(), v), (2, vec![10.0, 7.0])); // the 15:30 minute is outside, as before
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn a_minute_file_rewritten_after_load_is_refused_never_served_from_the_cache() {
        for cache in [true, false] {
            let d = dir(if cache { "stale_on" } else { "stale_off" });
            let p = sample(&d);
            let mut m = Minutes::load(d.to_str().unwrap(), "T").unwrap();
            set_on(&mut m, cache);
            let old = m.day("2026-01-02").unwrap();
            assert_eq!(old[0].c, 100.5);
            assert_eq!(m.fut_day("2026-01-02"), None); // not a futures file (no volume column): unchanged behaviour
            std::thread::sleep(std::time::Duration::from_millis(30)); // past the file system's timestamp granularity
            let text = std::fs::read_to_string(&p).unwrap();
            let new = text.replacen("09:15,100.25,101,99.5,100.5", "09:15,100.25,101,99.5,100.7", 1);
            assert_eq!((new.len(), new != text), (text.len(), true)); // same length, a different close, rewritten in place
            std::fs::write(&p, new).unwrap();
            let again = m.day("2026-01-02");
            assert_ne!(again.as_ref(), Some(&old), "cache={cache}: the old value was served after the file changed");
            assert!(again.is_none(), "cache={cache}: a changed file is refused (its day offsets are no longer trusted)");
            assert!(m.day("2026-01-06").is_none()); // every day of the changed file, cached or not
            std::fs::remove_dir_all(&d).ok();
        }
    }
}

#[cfg(test)]
mod fill_tests {
    use super::*;
    use crate::intraday_ep::{Book, Fill};
    fn mins(t: &crate::connors::Trade) -> Option<(u16, u16, bool)> { fill_minutes("T", t) }
    #[test]
    fn book_registers_open_close_touch_reversal_and_open_at_end() {
        let _s = fill_scope();
        let mut b = Book::default();
        b.at("T", 600, Fill::Open); b.enter(1.0, 0, 10.0, "open", "in");
        b.at("T", 610, Fill::Close); b.exit(0, 11.0, "out");
        b.at("T", 620, Fill::Touch); b.enter(1.0, 1, 12.0, "stop", "in");
        b.at_touch("T", &Bar1 { m: 630, o: 9.0, h: 13.0, l: 8.0, c: 10.0 }, 11.5);
        b.enter(-1.0, 2, 11.5, "stop", "reversal");
        b.at_touch("T", &Bar1 { m: 640, o: 7.0, h: 8.0, l: 6.0, c: 7.0 }, 7.0);
        b.exit(2, 7.0, "gap");
        b.at("T", 650, Fill::Close); b.enter(1.0, 3, 6.0, "close", "in");
        let got: Vec<_> = b.finish(4, 6.5).iter().map(mins).collect();
        assert_eq!(got, vec![Some((599, 610, true)), Some((620, 630, false)), Some((630, 640, false)), Some((650, u16::MAX, true))]);
    }
    #[test]
    fn filled_registers_the_minutes_the_way_book_does() {
        let _s = fill_scope();
        let t = |px| day_trade(1.0, 5, px, 5, 11.0, "x", "stop", false);
        let a = filled("T", t(10.0), (600, Fill::Open), (610, Fill::Close));
        let b = filled("T", t(10.5), (620, Fill::Touch), (630, Fill::Open));
        assert_eq!((mins(&a), mins(&b)), (Some((599, 610, true)), Some((620, 630, false))));
    }
    #[test]
    fn trades_with_equal_prices_keep_their_own_minutes() {
        let _s = fill_scope();
        let t = day_trade(1.0, 5, 10.0, 5, 10.0, "x", "stop", false);
        note_fill("T", &t, (600, 610, false));
        note_fill("T", &t, (700, 710, false));
        let both = [t.clone(), t];
        let got: Vec<_> = twins(&both).into_iter().zip(&both).map(|(w, t)| { set_twin(w); mins(t) }).collect();
        set_twin((0, 0));
        assert_eq!(got, [Some((600, 610, false)), Some((700, 710, false))]);
        set_twin((0, 1)); // the list was cut after the run: the second twin is gone
        assert_eq!(mins(&both[0]), Some((600, 610, false)));
        set_twin((0, 0));
        assert_eq!(mins(&both[0]), Some((700, 710, false)), "without a place: the last one, as before");
    }
    #[test]
    fn move_fill_keeps_the_minutes_and_each_outer_run_starts_empty() {
        let t = day_trade(1.0, 5, 10.0, 6, 11.0, "x", "close", false);
        let u = day_trade(1.0, 105, 10.0, 106, 11.0, "x", "close", false);
        {
            let _a = fill_scope();
            note_fill("T", &t, (600, 610, true));
            let _nested = fill_scope(); // fut1::reopen runs the card inside the outer run
            move_fill("T", &t, &u);
            assert_eq!((mins(&t), mins(&u)), (Some((600, 610, true)), Some((600, 610, true))));
        }
        assert_eq!(mins(&u), Some((600, 610, true)), "the ledger reads after the run");
        { let _b = fill_scope(); assert_eq!(mins(&t), None); note_fill("T", &t, (700, 710, false)); }
        assert_eq!(mins(&t), Some((700, 710, false)), "a second card with the same trade key gets its own minutes");
        let _c = fill_scope(); // a run that registers nothing
        assert!(FILLS.with(|f| f.borrow().is_empty()));
    }
}

#[cfg(test)]
mod session_tests {
    #[test]
    fn whole_half_and_broken_sessions() {
        let m = |a: u16, b: u16| (a..=b).map(|m| super::Bar1 { m, o: 1.0, h: 1.0, l: 1.0, c: 1.0 }).collect::<Vec<_>>();
        let ok = |us, d, a, b| super::session_complete(us, d, &m(a, b));
        assert!(ok(true, "2020-01-02", 570, 959) && ok(true, "2020-11-27", 570, 779) && ok(true, "2020-01-02", 575, 959));
        assert!(!ok(true, "2020-01-02", 570, 900) && !ok(true, "2020-01-02", 576, 959));
        assert!(ok(false, "2020-01-02", 555, 929) && ok(false, "2009-01-02", 595, 929) && !ok(false, "2020-01-02", 595, 929));
    }
}

/// R4 #1087: every FIRST_OPEN_CARDS card (the only cards late_open_fill can move) stands in exactly one of the two tables below,
/// with a line of its code. A new card in neither fails here.
#[cfg(test)]
mod r4_1087_order_start_tests {
    use super::*;

    /// An order can start after the day's first print: the card registers its fill minute. (cards, file, the registering line)
    const REGISTERS: &[(&str, &str, &str)] = &[
        ("sflot_otf", "sflot", "note_fill(ticker, &t, (mins[f].m, 0, false))"),
        ("ss_momentum_pinball", "ss", "(b[kf].m, 0, false)"),
        ("fxim_h4", "fxim", "(em, minute_of(k + 1), false)"),
        ("fxgap_m", "fxgapm", "(0, be_late, false)"),
        ("stkch_gap_fgd_long stkch_gap_fgd_short stkch_gap_fgu_long stkch_gap_fgu_short", "stkch", "(a.0, 0, false)"),
        ("bab80_daytrade", "bab80", "use crate::intraday::{filled, stop_entry_day_at, Level};"),
        ("lwdg2_0105", "lwdg2", "out.push(filled(&x.r[i].ticker, day_trade("),
        ("j9s1_long j9s1_short", "j9s1", "crate::intraday::filled(&x.r[ed].ticker"),
        ("jbcdt_gap_go", "jbcdt", "crate::intraday::filled(&x.r[i].ticker, t, at, xat)"),
        ("jbeft_oc_osc", "jbeft", "crate::intraday::filled(tk,"),
        ("kftsm_zones fot08_fib_pivots", "n1intra2", "st.flush_fm(x, &mut out)"),
        ("rwmts_2h_cb15_8 rwmts_2h_rsi400 rwmts_2h_stoch_cci rwmts_30m_rsi100h rwmts_60m_rsi_cross stad7_fibret", "k53intra", "st.flush(&x.r[0].ticker, &mut out);"),
        ("gfstsb_channel gfstsb_perfect_order", "gfstsb", "bk.at(&x.r[i].ticker, om[k], crate::intraday_ep::Fill::Open);"),
    ];

    /// Every entry order works from the day's start, so an equal price there is an open fill. An empty line: the file reads no
    /// minute at all.
    const DAY_START: &[(&str, &str, &str)] = &[
        ("atm00_gold_digger", "atm00", ""),
        ("axsym_gap_breakout", "axsym", ""),
        ("bfmm_mm2_es bfmm_mm2_nq", "bfmm", ""),
        ("bfmmx_esl4 bfmmx_s4", "bfmmx", ""),
        ("cwin_double_window cwin_first_window", "cwin", ""),
        ("dbnotp_abc_currency dbnotp_abc_index dbnotp_abc_stock dbnotp_abc_trail", "dbnotp", ""),
        ("dl10b_egp", "dl10b", ""),
        ("dlost_bow_tie dlost_simple_pb dlost_tko dlost_tpp", "dlost", ""),
        ("jbid_inside_day", "jbid", ""),
        ("jcmtt_propulsion", "jcarter", "crate::intraday::entry_bar(x, i); // R4 #1096"), // daily bars; the file's minute cards are SPY ones
        ("jkppnt_code", "jkppnt", ""),
        ("jnits_impact", "jnits", ""),
        ("jr_zulu", "joe_ross_rules", ""),
        ("jrfsp_weekly_breakout", "jrfsp", ""),
        ("klhpt_cci_right klhpt_rsi_coaster", "kllien", ""),
        ("kzmzn_hv_nr4_or_ib", "kzmzn", ""),
        ("lcttr_minor", "lcttr", ""),
        ("lgtt30_tt30", "lgtt30", ""),
        ("ltcoat_coat_tails", "ltcoat", ""),
        ("lwicw_oops_tdom_buy lwicw_oops_tdom_sell", "lwicw", ""),
        ("lwnl_nov97_td6_buy_30d lwnl_proj_contra lwnl_pullback", "lwnl", ""),
        ("mtenl_dx2", "mtenl", ""),
        ("prime9_long prime9_short", "prime9", ""),
        ("rcmm_20 rcmm_55", "rcmm", ""),
        ("rdhft_ema3_turn", "rdhft", ""),
        ("scluisi_nr", "scluisi", ""),
        ("sprfs_hvr_nr4 sprfs_hvr_nr4ib sprfs_nr4ib", "sprfs", ""),
        ("strtw_meander1_long strtw_meander1_short", "strtw", ""),
        ("tbabc_micro_m tbabc_micro_w", "tbabc", ""),
        ("wwnc_rt wwnc_tbp", "wwnc", ""),
        ("acbff_3rd_fade acbff_contract acbff_cup_3day acbff_fade_rev acbff_forever_long", "acbff", "T::Stop(p) if up == buy_side(od.a) => p,"),
        ("ats_1234 ats_8day_hl_reversal ats_gipsons ats_two_for_one", "ats", "(h[i] >= px).then(|| o[i].max(px))"),
        ("btp2_1234_long btp2_1234_short btp2_8day_hl_reversal_long btp2_8day_hl_reversal_short btp2_gipsons_long btp2_momentum_ma_long btp2_momentum_ma_short btp2_smtp_long btp2_smtp_short btp2_wide_range_exhaustion_gap_long btp_dvmtm_short btp_turtle_thrust", "btp", "let late = crate::intraday::late_bar(j);"),
        ("ch_bta2_bottom_fish_generic ch_bta2_xopp ch_bta2_xopp_trail", "chbta2", "stop_entry_day(bars, 0, &entry,"),
        ("cov_turtle_s1 cov_turtle_s2", "covel", "x.o[i].max(px)"),
        ("fxfs_weekly", "fxfs", "(a..=e).map(|d| crate::intraday_w2b::day(x, d)).collect();"),
        ("lgvp_volpat", "lgvp", "stop_entry_day(crate::intraday::from_entry(&m, at), 0, &lvls,"),
        ("lpgap_fade_spx", "lpgap", "let Some(m) = crate::intraday_w2b::day(x, i) else { continue };"),
        ("lwlts_hh1 lwlts_hh10 lwlts_hh15 lwlts_mon_gap_t500 lwlts_oops_buy lwlts_oops_sell_ma9", "lwlts", "pub(crate) fn simulate("),
        ("lwlts_vb_sp_40_200", "lwlts", "stop_entry_day_at(crate::intraday::from_entry(&b, at), 0,"),
        ("mhp_ftse_12_20041015", "mhpst", "return exit_on(x, i, dir, tp, sp)"),
        ("mhs_sp830120_1 mhs_sp830330_1 mhs_sp830825_1", "mhstp", "|| exit_on(x, i, dir, *tp, *sp)"),
        ("ss_hist_vol_crabel ss_holy_grail ss_id_nr4 ss_three_day_unfilled_gap", "ss", "Fill::Stop(lv) if phase <= 1 => {"),
        ("rwtlc_adx_hivol_ct", "rwtlc", "sim_ep6(x, from, to, &|i| {"),
        ("stad2_adxdiff", "stad", "run_ts_ep6(x, from, to, 3 * u(\"adx\")"),
        ("stad5_stochob", "stad2", "run_ts(x, from, to, u(\"len\") + 1"),
        ("stad13_volex", "stad2", "cf.minute = g(\"path\") >= 0.5;"),
        ("tcdt_ctl_p300 tcdt_ctl_p600 tcdt_id_m160 tcdt_idnr4_m160 tcdt_idnr4_m80 tcdt_nr4_p160 tcdt_nr7_m160 tcdt_nr7_m80 tcdt_triseg_orb tcdt_ws4_p160 tcdt_ws4_p80 tcdt_ws7_p160 tcdt_ws7_p80", "tcdt", "crate::intraday::stop_entry_day(crate::intraday::from_entry(&b, at), 0, &[lv]"),
        ("upg18_traders_dream", "upg18", "stop_entry_day(b, 0, &[Level { up: d > 0.0, px: lv }]"),
    ];

    #[test]
    fn every_first_open_card_is_in_one_table() {
        let mut seen = std::collections::HashMap::new();
        for (cards, file, line) in REGISTERS.iter().chain(DAY_START) {
            let src = std::fs::read_to_string(format!("{}/src/books/{file}.rs", env!("CARGO_MANIFEST_DIR"))).unwrap();
            if line.is_empty() {
                for p in [".minutes", "intraday_w2b::day", "intraday_ep::Book", "first_touch", "stop_entry_day"] { assert!(!src.contains(p), "{file} reads minutes ({p})"); }
            } else {
                assert!(src.contains(line), "{file}: line gone: {line}");
            }
            for c in cards.split(' ') { assert!(seen.insert(c, file).is_none(), "{c} is listed twice"); }
        }
        for c in FIRST_OPEN_CARDS { assert!(seen.remove(c).is_some(), "{c}: register its fill minute or list it in DAY_START"); }
        assert!(seen.is_empty(), "not in FIRST_OPEN_CARDS: {seen:?}");
    }

    fn row(d: &str, o: f64, h: f64, l: f64, c: f64) -> crate::Row { crate::Row { ticker: "SPX".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }
    fn minutes(name: &str, day: &str, lines: &[&str]) -> &'static Minutes {
        let dir = std::env::temp_dir().join(format!("r1087{name}{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let body: String = lines.iter().map(|l| format!("{day},{l}\n")).collect();
        let head = "Date,Time,Open,High,Low,Close\n";
        std::fs::write(dir.join("T.m1.csv"), format!("{head}{body}")).unwrap();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n{day},{},{}\n", head.len(), body.len())).unwrap();
        Box::leak(Box::new(Minutes::load(dir.to_str().unwrap(), "T").unwrap()))
    }

    /// The order starts later (after the first hour, stkch), its level is the day's open price: the fill stays, through run().
    #[test]
    fn a_later_fill_at_the_open_price_stays() {
        let r = vec![row("2020-01-02", 100., 101., 99., 100.), row("2020-01-03", 102., 106., 101.5, 105.), row("2020-01-06", 105., 107., 104., 106.)];
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        x.extra.insert("OPEN60_HIGH".into(), vec![f64::NAN, 102., f64::NAN]);
        x.extra.insert("OPEN60_LOW".into(), vec![f64::NAN, 101.5, f64::NAN]);
        x.minutes = Some(minutes("stkch", "2020-01-03", &["09:30,102,102,101.5,101.8", "09:31,101.8,102,101.6,101.9", "10:30,101.9,103,101.8,102.5"]));
        let p = crate::connors::Params::from([("ticks".to_string(), 0.)]);
        let t = crate::connors::run("stkch_gap_fgu_long", &x, 0, 2, &p).unwrap();
        assert_eq!(t[0].legs[0].px, 102.);
    }

    /// Named case sflot_otf 2016-10-12 (its shape): a limit entry of a later half-hour bar at the day's open price, registered
    /// at its minute, stays; the same trade unregistered was filled by the first print and moves.
    #[test]
    fn sflot_otf_2016_10_12_stays_unmoved() {
        let r = vec![row("2016-10-11", 100., 101., 99., 100.), row("2016-10-12", 100., 101., 99., 100.5)];
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        x.minutes = Some(minutes("sflot", "2016-10-12", &["09:30,100,101,99,100", "09:31,100.1,101,99,100", "09:32,100.2,101,99,100", "09:33,100.3,101,99,100", "09:34,100.4,101,99,100", "09:35,100.5,101,99,100", "11:00,100.2,100.6,99.9,100.5"]));
        let trade = || [day_trade(-1., 1, 100., 1, 100.5, "session close", "limit", false)];
        let _s = fill_scope();
        let mut t = trade();
        late_open_fill(&x, &mut t, false);
        assert_eq!(t[0].legs[0].px, 100.5);
        let mut t = trade();
        note_fill("SPX", &t[0], (660, 0, false));
        late_open_fill(&x, &mut t, false);
        assert_eq!(t[0].legs[0].px, 100.);
    }
}

#[cfg(test)]
mod r4_1096_excluded_minute_tests {
    use super::*;

    // minute 09:30 reaches both levels; `later` are the usable minutes
    fn fill(name: &str, later: &str, lv: Level, kind: &'static str) -> (Forced, Option<f64>) {
        let dir = std::env::temp_dir().join(format!("r1096{name}{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let body = format!("2020-03-02,09:30,100,105,95,100\n{later}");
        std::fs::write(dir.join("SPX.m1.csv"), format!("{head}{body}")).unwrap();
        std::fs::write(dir.join("SPX.m1idx.csv"), format!("Date,offset,bytes\n2020-03-02,{},{}\n", head.len(), body.len())).unwrap();
        let r = vec![crate::Row { date: "2020-03-02".into(), ticker: "SPX".into(), open: 100.0, high: 108.0, low: 92.0, close: 100.0, volume: None }];
        let mut x = crate::connors::Ctx::new(&r, &r, &[]);
        x.minutes = Some(Box::leak(Box::new(Minutes::load(dir.to_str().unwrap(), "SPX").unwrap())));
        let mut t = day_trade(1.0, 0, lv.px, 0, 100.0, "x", kind, false);
        t.legs[0].px = lv.px;
        let f = excluded_fills(&x, &[t]);
        let m = x.minutes.unwrap().day("2020-03-02").unwrap();
        let px = stop_entry_day(from_entry(&m, f.get(&0).copied()), 0, &[lv], &|_, _| None).map(|v| v.1);
        std::fs::remove_dir_all(dir).ok();
        (f, px)
    }

    #[test]
    fn a_buy_stop_touched_in_the_excluded_minute_fills_the_same_or_worse() {
        let lv = Level { up: true, px: 103.0 };
        let (f, px) = fill("sb", "2020-03-02,09:31,104,106,103,105\n", lv, "stop");
        assert_eq!((f.get(&0), px), (Some(&571), Some(104.0))); // already beyond: the late open
        assert_eq!(fill("sn", "2020-03-02,09:31,101,104,100,101\n", lv, "stop").1, Some(103.0)); // next touch
        assert_eq!(fill("s0", "2020-03-02,09:31,101,102,100,101\n", lv, "stop").1, None);
    }

    #[test]
    fn a_buy_limit_touched_in_the_excluded_minute_fills_the_same_or_better() {
        let lv = Level { up: false, px: 97.0 };
        assert_eq!(fill("lb", "2020-03-02,09:31,96,98,95,96\n", lv, "limit").1, Some(96.0));
        assert_eq!(fill("ln", "2020-03-02,09:31,99,100,96,99\n", lv, "limit").1, Some(97.0));
        assert_eq!(fill("l0", "2020-03-02,09:31,99,100,98,99\n", lv, "limit").1, None);
    }
}
