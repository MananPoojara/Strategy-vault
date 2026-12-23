//! /api/lab/scan: the AmiBroker Analysis window's Scan and Explore over the lab's own rule evaluation (read-only calls to
//! series::compile_with and RCond::holds; nothing here changes how a backtest runs).
//! Scan (`mode=scan`, the default) lists every bar where a raw rule signal is true — Buy, Sell, Short, Cover — for the current
//! instrument (`apply=current`) or for every admitted member of the spec's portfolio universe (`apply=all`).
//! Explore (`mode=explore`, current instrument) returns each bar's OHLCV and the four signals as 0/1.
//! Raw signals are the rules alone, like AmiBroker's Buy/Sell/Short/Cover arrays before the backtester (see NOTES).
use super::api;
use super::bars::Bars;
use super::json::esc;
use super::resample::{resample, Tf, TF_HELP};
use super::rules::{self, LabError, Spec, LABEL};
use super::series::{self, Cache, Compiled, Frames};
use super::simulate::{simulate_levels, BarLevels};
use crate::State;
use std::collections::BTreeMap;

type Query = BTreeMap<String, String>;
/// A scan publishing more signal rows than this is refused (no truncated list).
pub const MAX_ROWS: usize = 20_000;
/// Members × bars evaluated by one "all symbols" scan.
pub const MAX_CELLS: usize = 2_000_000;
const SECONDS: u64 = 90;
pub const TRADES: [&str; 4] = ["Buy", "Sell", "Short", "Cover"];
pub const NOTES: [&str; 2] = [
    "Raw rule signals, as AmiBroker's Buy/Sell/Short/Cover arrays before the backtester: no position state, edge-only entry, delay, order level, stop or re-entry rule is applied, so a signal is not a filled trade.",
    "An exit rule that reads bars held needs an open position and is never true here; an empty entry rule (rotation) gives no Buy or Short.",
];

fn inv(m: impl Into<String>) -> LabError { LabError::Invalid(m.into()) }

/// Buy, Sell, Short, Cover per bar 0..n of a compiled spec (no open position: `entry` is None).
pub fn signals(c: &Compiled, n: usize) -> [Vec<bool>; 4] {
    // setup nodes without a position: each disarms on the bar it fires (not on an entry/exit), as series::mask_in
    for s in std::iter::once(c).chain(c.other.as_deref()) {
        s.reset_setups();
        s.prime_swings(0); // entry.swing with no trades: it never resets on an exit
        for i in 0..n { s.step_setups(i, |r| r.holds(i, None), true); s.step_swings(i, false); }
    }
    let entry = |s: &Compiled, i| !s.entry.is_empty() && s.entry.iter().all(|r| r.holds(i, None));
    let exit = |s: &Compiled, i| s.exit.iter().any(|r| r.holds(i, None));
    let (long, short) = if c.exec.short { (None, Some(c)) } else { (Some(c), c.other.as_deref()) };
    let side = |s: Option<&Compiled>, f: &dyn Fn(&Compiled, usize) -> bool| (0..n).map(|i| s.is_some_and(|s| f(s, i))).collect::<Vec<_>>();
    [side(long, &entry), side(long, &exit), side(short, &entry), side(short, &exit)]
}

/// Bars whose date lies inside the optional from/to query (inclusive), as an index range.
fn dated(dates: &[String], q: &Query) -> Result<std::ops::Range<usize>, LabError> {
    let get = |k: &str| -> Result<Option<&str>, LabError> {
        match q.get(k).filter(|v| !v.is_empty()) {
            Some(v) if !crate::baskets::valid_date(v) => Err(inv(format!("{k} must be a valid YYYY-MM-DD date"))),
            v => Ok(v.map(String::as_str)),
        }
    };
    let (from, to) = (get("from")?, get("to")?);
    let a = from.map_or(0, |f| dates.partition_point(|d| d.as_str() < f));
    let b = to.map_or(dates.len(), |t| dates.partition_point(|d| d.as_str() <= t));
    Ok(a..b.max(a))
}

fn row(symbol: &str, b: &Bars, i: usize, k: usize) -> String {
    format!("[\"{}\",\"{}\",\"{}\",{}]", esc(symbol), b.date[i], TRADES[k], crate::num(b.close[i]))
}
fn push_rows(out: &mut Vec<String>, symbol: &str, b: &Bars, sig: &[Vec<bool>; 4], range: std::ops::Range<usize>) -> Result<(), LabError> {
    for i in range { for (k, s) in sig.iter().enumerate() { if s[i] {
        if out.len() == MAX_ROWS { return Err(inv(format!("the scan finds more than {MAX_ROWS} signals; narrow the From-To dates or the rules (no partial list is published)"))); }
        out.push(row(symbol, b, i, k));
    } } }
    Ok(())
}
fn notes() -> String { format!("[{}]", NOTES.iter().map(|n| format!("\"{}\"", esc(n))).collect::<Vec<_>>().join(",")) }

pub fn scan_json(st: &State, q: &Query) -> Result<String, LabError> {
    if q.get("mode").is_some_and(|m| m == "screen") { return screen_json(st, q); }
    if q.get("mode").is_some_and(|m| m == "sectors") { return super::sectors::sectors_json(st, q); } // the Sectors tab (sectors.rs)
    let spec = rules::parse_spec(q.get("spec").ok_or_else(|| inv("spec is required"))?)?;
    if spec.exec.futures.is_some() { return Err(LabError::NeedsData("futures contract data is not admitted; a cash index or ETF is never used as a stand-in".into())); }
    let explore = match q.get("mode").map_or("scan", String::as_str) { "scan" | "" => false, "explore" => true, _ => return Err(inv("mode must be scan, explore or screen")) };
    match q.get("apply").map_or("current", String::as_str) {
        "current" | "" => current(st, q, &spec, explore),
        "all" if explore => Err(inv("explore runs on the current symbol; use apply=current")),
        "all" => all(st, q, &spec),
        _ => Err(inv("apply must be current or all")),
    }
}

/// The current instrument, with the run's own admission checks (type, template lineage, clean bars in the window).
fn current(st: &State, q: &Query, spec: &Spec, explore: bool) -> Result<String, LabError> {
    let ticker = q.get("ticker").filter(|t| !t.is_empty()).ok_or_else(|| inv("ticker is required for the current symbol"))?;
    let origin = api::origin_of(spec)?;
    let selected = api::select(st, q)?;
    let held = selected.context(st);
    // "Pad and align" as the run does, so the signals sit on the bars the backtest uses
    let pad = api::padded(st, spec, &selected, &held)?;
    let pad_ctx = pad.as_ref().map(|(rows, src, _)| api::padded_ctx(&held, rows, src));
    let ctx: &crate::connors::Ctx = pad_ctx.as_ref().unwrap_or(&*held);
    let (kind, instrument) = api::instrument(&selected, ticker);
    if kind == "unknown" { return Err(LabError::NeedsData(format!("{ticker}: instrument type is not established (index, ETF or catalogued stock); no lab result is published"))); }
    api::origin_admits(origin.as_ref(), kind, ticker)?;
    let (from, to, _) = api::window(ctx, q)?;
    api::bars_clean(ctx, from, to)?;
    let (others, foreign_json) = api::others_for(st, &ctx.r[0].ticker, &spec.foreign_locations(), api::close_fills(spec), false)?;
    // AmiBroker Periodicity: Explore can run on W/M/... bars (one row per period, dated its last session); Scan stays daily
    let tf = match q.get("tf").filter(|_| explore) { None => Tf::D, Some(t) => Tf::parse(t).ok_or_else(|| inv(format!("tf must be {TF_HELP}")))? };
    if tf != Tf::D && !spec.foreign_locations().is_empty() { return Err(inv("explore on weekly/monthly bars reads the traded symbol only; rules that read another symbol explore on daily bars (tf=D)")); }
    let daily = Bars::from_ctx(ctx);
    let (fr, from, to) = if tf == Tf::D { (Frames::new(daily), from, to) } else {
        let b = resample(&daily, tf);
        // the periods that overlap the daily window: last session on/after `from`, first session on/before `to`
        let first = (0..b.len()).find(|&j| b.end[j] >= from).ok_or_else(|| inv("no bar in the date range"))?;
        let last = (0..b.len()).rev().find(|&j| j == 0 || b.end[j - 1] < to).unwrap_or(0);
        (Frames::new(b), first, last)
    };
    let c = series::compile_with(spec, &fr, &others, &mut Cache::new())?;
    let sig = signals(&c, fr.d.len());
    let b = &fr.d;
    let head = format!("\"label\":\"{LABEL}\",\"apply\":\"current\",\"instrument\":{instrument}{foreign_json},\"tf\":\"{}\",\"from\":\"{}\",\"to\":\"{}\",\"notes\":{}", tf.name(), b.date[from], b.date[to], notes());
    if explore {
        let col = |v: &[f64]| format!("[{}]", v[from..=to].iter().map(|x| crate::num(*x)).collect::<Vec<_>>().join(","));
        let flags = |s: &[bool]| format!("[{}]", s[from..=to].iter().map(|x| if *x { "1" } else { "0" }).collect::<Vec<_>>().join(","));
        // Report only: the backtest loop's position and live exit levels on these bars (simulate.rs simulate_levels; the trades
        // are unchanged). shortcut: the single-instrument unit-mode loop on the explored bars — a W/M explore simulates those
        // bars while the run trades daily, and money sizing (lab/ledger.rs) or a portfolio may skip a trade shown here
        let lv = simulate_levels(&c, b, from, to);
        let position = lv.iter().map(|l| l.pos.to_string()).collect::<Vec<_>>().join(",");
        let named: [(&str, fn(&BarLevels) -> Option<f64>); 9] = [("stop", |l| l.stop), ("target", |l| l.target), ("trailing", |l| l.trailing),
            ("dual_init", |l| l.dual_init), ("dual_fav", |l| l.dual_fav), ("dual_switch", |l| l.dual_switch), ("dual_active", |l| l.dual_active),
            ("line_init", |l| l.line_init), ("line_fav", |l| l.line_fav)];
        let levels = named.iter().filter(|(_, f)| lv.iter().any(|l| f(l).is_some()))
            .map(|(k, f)| format!("\"{k}\":[{}]", lv.iter().map(|l| f(l).map_or("null".into(), crate::num)).collect::<Vec<_>>().join(",")))
            .collect::<Vec<_>>().join(",");
        return Ok(format!("{{{head},\"kind\":\"lab_explore\",\"dates\":[{}],\"open\":{},\"high\":{},\"low\":{},\"close\":{},\"volume\":{},\"signals\":{{\"buy\":{},\"sell\":{},\"short\":{},\"cover\":{}}},\"position\":[{position}],\"levels\":{{{levels}}}}}",
            b.date[from..=to].iter().map(|d| format!("\"{d}\"")).collect::<Vec<_>>().join(","), col(&b.open), col(&b.high), col(&b.low), col(&b.close),
            b.volume.as_deref().map_or("null".into(), col), flags(&sig[0]), flags(&sig[1]), flags(&sig[2]), flags(&sig[3])));
    }
    let mut rows = Vec::new();
    push_rows(&mut rows, ticker, b, &sig, from..to + 1)?;
    Ok(format!("{{{head},\"kind\":\"lab_scan\",\"symbols\":1,\"rows\":[{}],\"refused\":[]}}", rows.join(",")))
}

/// Every admitted member of the portfolio universe, each on its own bars (AmiBroker "Apply to: all symbols").
fn all(st: &State, q: &Query, spec: &Spec) -> Result<String, LabError> {
    let p = spec.portfolio.as_ref().ok_or_else(|| inv("Apply to: all symbols needs a portfolio universe in the spec"))?;
    rules::validate_applied(spec)?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(SECONDS);
    let late = || if std::time::Instant::now() >= deadline { Err(inv(format!("the scan stopped after {SECONDS} s; use fewer members or a shorter range. No partial list is published."))) } else { Ok(()) };
    let loaded = super::universe::load_with_deadline(st, &p.universe, deadline, (q.get("from").map_or("", |s| s.as_str()), q.get("to").map_or("", |s| s.as_str())))?;
    let ranges = loaded.members.iter().map(|m| dated(&m.frames.d.date, q)).collect::<Result<Vec<_>, _>>()?;
    // indicators warm up on each member's whole history, so the bound counts every loaded bar
    let cells: usize = loaded.members.iter().map(|m| m.frames.d.len()).sum();
    if cells > MAX_CELLS { return Err(inv(format!("{} members × their bars is {cells}; an all-symbols scan evaluates at most {MAX_CELLS} — choose a smaller universe", loaded.members.len()))); }
    let (others, foreign_json) = api::others_for(st, &loaded.reference, &spec.foreign_locations(), api::close_fills(spec), true)?;
    let (mut rows, mut refused, mut scanned) = (Vec::new(), loaded.refused.clone(), 0);
    for (m, range) in loaded.members.iter().zip(ranges) {
        late()?;
        if range.is_empty() { refused.push((m.ticker.clone(), "no bars inside the range".into())); continue; }
        match series::compile_with(spec, &m.frames, &others.with_run(&m.ticker), &mut Cache::new()) {
            Ok(c) => { push_rows(&mut rows, &m.ticker, &m.frames.d, &signals(&c, m.frames.d.len()), range)?; scanned += 1; }
            Err(LabError::NeedsData(why)) => refused.push((m.ticker.clone(), why)),
            Err(e) => return Err(e),
        }
    }
    late()?;
    let refused = refused.iter().map(|(t, r)| format!("{{\"ticker\":\"{}\",\"reason\":\"{}\"}}", esc(t), esc(r))).collect::<Vec<_>>().join(",");
    Ok(format!("{{\"label\":\"{LABEL}\",\"kind\":\"lab_scan\",\"apply\":\"all\",\"reference\":{{\"ticker\":\"{}\"}}{foreign_json},\"from\":{},\"to\":{},\"membership\":{{\"kind\":\"{}\",\"note\":\"{}\"}},\"notes\":{},\"symbols\":{scanned},\"rows\":[{}],\"refused\":[{refused}]}}",
        esc(&loaded.reference), q.get("from").filter(|v| !v.is_empty()).map_or("null".into(), |v| format!("\"{v}\"")), q.get("to").filter(|v| !v.is_empty()).map_or("null".into(), |v| format!("\"{v}\"")),
        loaded.membership.0, esc(loaded.membership.1), notes(), rows.join(",")))
}

/// Columns one screen evaluates (the table's width).
pub const MAX_COLUMNS: usize = 40;
/// Reference sessions before the screen date whose quotes put a list's stock in the screen (about six months).
const LOOKBACK: usize = 126;
pub const SCREEN_NOTES: [&str; 2] = [
    "Each stock's values on its bar of the screen date, computed over its whole history as the chart and the backtest compute them.",
    "Filters are rule conditions evaluated on that bar as a backtest evaluates an entry rule; a crossing compares it with the bar before.",
];

/// /api/lab/scan?mode=screen: a stock screener on a watchlist (TradingView's Screener, AmiBroker's Exploration on the last
/// bar). Each member's bar on the screen date — the latest quote on or before `to`, blank for the latest — with its `columns`
/// values, listed when every entry rule of `spec` (the filters; its exit is not read) holds on that bar. A dated list screens
/// the stocks in it on that date. On the scan route, the gateway bounds the spec as it bounds a run's.
pub fn screen_json(st: &State, q: &Query) -> Result<String, LabError> {
    let id = q.get("universe").filter(|v| !v.is_empty()).ok_or_else(|| inv("universe (a watchlist id) is required"))?;
    let columns = match q.get("columns").filter(|v| !v.is_empty()) { Some(t) => rules::parse_operands(t, "columns")?, None => Vec::new() };
    if columns.len() > MAX_COLUMNS { return Err(inv(format!("{} columns; a screen shows at most {MAX_COLUMNS}", columns.len()))); }
    // the filters are the spec's entry rules; none (or no spec) screens every stock in the list
    let spec = match q.get("spec").filter(|t| !t.is_empty()) {
        None => None,
        Some(t) => {
            let root = super::json::parse(t).map_err(|e| inv(format!("spec is not valid JSON: {e}")))?;
            match root.get("entry").and_then(|e| e.get("all")) {
                Some(super::json::Json::Arr(a)) if a.is_empty() => None,
                _ => Some(rules::parse_spec(t).map_err(|e| match e { LabError::Invalid(m) => inv(m.replace("entry.all", "filters")), e => e })?),
            }
        }
    };
    let to = match q.get("to").filter(|v| !v.is_empty()) {
        Some(t) if !crate::baskets::valid_date(t) => return Err(inv("to must be a valid YYYY-MM-DD date")),
        t => t.cloned(),
    };
    // scan history (Chartink's scan backtest): `from` screens every session from it to the screen date, each as on that day
    let from = match q.get("from").filter(|v| !v.is_empty()) {
        Some(f) if !crate::baskets::valid_date(f) => return Err(inv("from must be a valid YYYY-MM-DD date")),
        Some(f) if to.as_ref().is_some_and(|t| f > t) => return Err(inv("from must be on or before the screen date")),
        f => f.cloned(),
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(SECONDS);
    let late = || if std::time::Instant::now() >= deadline { Err(inv(format!("the screen stopped after {SECONDS} s; choose a smaller watchlist or a shorter history. No partial list is published."))) } else { Ok(()) };
    // read only the list's stocks quoted in the half-year before the first screened day (long-gone names are skipped)
    let lo = st.ctxs.get(crate::native_benchmark(crate::baskets::Market::India)).map_or(String::new(), |c| {
        let end = from.as_deref().or(to.as_deref()).map_or(c.r.len(), |t| c.r.partition_point(|r| r.date.as_str() <= t));
        c.r.get(end.saturating_sub(LOOKBACK)).map_or(String::new(), |r| r.date.clone())
    });
    let loaded = super::universe::load_with_deadline(st, &rules::Universe::Basket(id.clone()), deadline, (&lo, to.as_deref().unwrap_or("")))?;
    let end = to.as_deref().map_or(loaded.dates.len(), |t| loaded.dates.partition_point(|d| d.as_str() <= t));
    // the screen date: the latest session up to `to` on which a member has a quote (a database ending before the reference
    // calendar screens on its own last day)
    let r = loaded.members.iter().filter_map(|m| m.at[..end].iter().rposition(Option::is_some)).max()
        .ok_or_else(|| LabError::NeedsData(format!("{id}: no member has a quote on or before {}", to.as_deref().unwrap_or("the latest date"))))?;
    let (others, foreign_json) = match &spec { Some(s) => api::others_for(st, &loaded.reference, &s.foreign_locations(), api::close_fills(s), true)?, None => Default::default() };
    let days: Vec<usize> = match &from { None => vec![r], Some(f) => (loaded.dates.partition_point(|d| d.as_str() < f.as_str())..=r).collect() };
    let (mut rows, mut missing, mut refused, mut screened) = (Vec::new(), Vec::new(), loaded.refused.clone(), 0usize);
    for m in &loaded.members {
        late()?;
        if from.is_none() && m.at[r].is_none() {
            // no session that day: reported only when the stock was in the list at its last quote before it
            if m.at[..r].iter().rev().find_map(|x| *x).is_some_and(|last| m.can_enter(last)) { missing.push(format!("\"{}\"", esc(&m.ticker))); }
            continue;
        }
        // its bar on each screened day while it is in the list (a dated list screens only the days it was a member)
        let bars: Vec<(usize, usize)> = days.iter().filter_map(|&d| m.at[d].map(|k| (d, k))).filter(|&(_, k)| m.can_enter(k)).collect();
        if bars.is_empty() { continue; }
        let (o, mut cache) = (others.with_run(&m.ticker), Cache::new());
        let hits: Vec<(usize, usize)> = match &spec {
            Some(s) => match series::compile_with(s, &m.frames, &o, &mut cache) {
                Ok(c) => { let sig = signals(&c, m.frames.d.len()); bars.into_iter().filter(|&(_, k)| sig[0][k]).collect() }
                Err(LabError::NeedsData(why)) => { refused.push((m.ticker.clone(), why)); continue; }
                Err(e) => return Err(e),
            },
            None => bars,
        };
        screened += 1;
        if hits.is_empty() { continue; }
        let values = columns.iter().map(|c| match series::operand_values(&m.frames, &o, &mut cache, c) {
            Ok(v) => Ok(Some(v)),
            Err(LabError::NeedsData(_)) => Ok(None),
            Err(e) => Err(e),
        }).collect::<Result<Vec<_>, _>>()?;
        for (d, k) in hits {
            if rows.len() == MAX_ROWS { return Err(inv(format!("the history finds more than {MAX_ROWS} matches; shorten it or narrow the filters (no partial list is published)"))); }
            let mut cells = if from.is_some() { vec![format!("\"{}\"", loaded.dates[d])] } else { Vec::new() };
            cells.push(format!("\"{}\"", esc(&m.ticker)));
            cells.extend(values.iter().map(|v| v.as_ref().map_or("null".into(), |v| crate::num(v.get(k).copied().unwrap_or(f64::NAN)))));
            rows.push(format!("[{}]", cells.join(",")));
        }
    }
    late()?;
    if from.is_some() { rows.sort(); } // by date, then symbol: each row starts ["YYYY-MM-DD","SYMBOL"
    let list = |v: Vec<String>| v.iter().map(|n| format!("\"{}\"", esc(n))).collect::<Vec<_>>().join(",");
    let refused = refused.iter().map(|(t, why)| format!("{{\"ticker\":\"{}\",\"reason\":\"{}\"}}", esc(t), esc(why))).collect::<Vec<_>>().join(",");
    Ok(format!("{{\"label\":\"{LABEL}\",\"kind\":\"lab_screen\",\"universe\":\"{}\",\"reference\":{{\"ticker\":\"{}\"}}{foreign_json},\"date\":\"{}\",\"from\":{},\"days\":{},\"membership\":{{\"kind\":\"{}\",\"note\":\"{}\"}},\"notes\":[{}],\"columns\":[{}],\"symbols\":{screened},\"rows\":[{}],\"missing\":[{}],\"refused\":[{refused}]}}",
        esc(id), esc(&loaded.reference), loaded.dates[r], from.as_ref().map_or("null".into(), |f| format!("\"{f}\"")), days.len(), loaded.membership.0, esc(loaded.membership.1), list(SCREEN_NOTES.map(String::from).to_vec()),
        list(columns.iter().map(series::operand_text).collect()), rows.join(","), missing.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::json::{self, Json};
    use crate::{connors::Ctx, Row};

    fn state(n: usize) -> State {
        let rows: &'static [Row] = Box::leak((0..n).map(|i| {
            let c = 100. + (i as f64 * 0.3).sin() * 8.;
            Row { ticker: "SPX".into(), date: format!("{}-{:02}-{:02}", 2015 + i / 336, 1 + (i / 28) % 12, 1 + i % 28), open: c - 0.2, high: c + 1., low: c - 1., close: c, volume: Some(1000.) }
        }).collect::<Vec<_>>().into_boxed_slice());
        State { ctxs: BTreeMap::from([("SPX".into(), Ctx::new(rows, rows, &[]))]), baskets: Default::default(), vix: vec![], market_extra: Default::default() }
    }
    const SPEC: &str = r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":"crosses_above","rhs":{"s":"sma","p":{"length":5}}}]},"exit":{"any":[{"lhs":{"s":"close"},"op":"crosses_below","rhs":{"s":"sma","p":{"length":5}}},{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":3}}]}}"#;
    fn q(extra: &[(&str, &str)]) -> Query {
        let mut q: Query = [("ticker", "SPX"), ("spec", SPEC)].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        for (k, v) in extra { q.insert(k.to_string(), v.to_string()); }
        q
    }
    fn arr(v: &Json, k: &str) -> Vec<Json> { match v.get(k) { Some(Json::Arr(a)) => a.clone(), x => panic!("{k}: {x:?}") } }
    fn flags(v: &Json, k: &str) -> Vec<bool> { arr(v.get("signals").unwrap(), k).iter().map(|x| x.as_f64() == Some(1.)).collect() }

    #[test] fn scan_lists_exactly_the_bars_where_a_raw_signal_holds() {
        let st = state(200);
        let v = json::parse(&scan_json(&st, &q(&[])).unwrap()).unwrap();
        assert_eq!((v.get("kind").and_then(Json::as_str), v.get("label").and_then(Json::as_str)), (Some("lab_scan"), Some(LABEL)));
        let rows = arr(&v, "rows");
        // independent oracle: crosses of close over its own 5-bar SMA
        let c: Vec<f64> = st.ctxs["SPX"].r.iter().map(|r| r.close).collect();
        let sma = |i: usize| if i < 4 { f64::NAN } else { c[i - 4..=i].iter().sum::<f64>() / 5. };
        let (mut buy, mut sell) = (vec![], vec![]);
        for i in 1..c.len() {
            if c[i] > sma(i) && c[i - 1] <= sma(i - 1) { buy.push(i); }
            if c[i] < sma(i) && c[i - 1] >= sma(i - 1) { sell.push(i); }
        }
        let got = |t: &str| rows.iter().filter(|r| matches!(r, Json::Arr(x) if x[2].as_str() == Some(t))).count();
        assert_eq!((got("Buy"), got("Sell"), got("Short"), got("Cover")), (buy.len(), sell.len(), 0, 0));
        assert!(!buy.is_empty() && rows.len() == buy.len() + sell.len(), "bars_held never fires without a position");
        let Json::Arr(first) = &rows[0] else { panic!() };
        let i0 = *buy.first().unwrap().min(sell.first().unwrap());
        assert_eq!((first[0].as_str(), first[1].as_str(), first[3].as_f64()), (Some("SPX"), Some(st.ctxs["SPX"].r[i0].date.as_str()), Some((c[i0] * 1e6).round() / 1e6)));
        assert_eq!(arr(&v, "notes").len(), NOTES.len());
    }
    #[test] fn explore_columns_match_the_bars_and_the_scan() {
        let st = state(200);
        let (from, to) = (st.ctxs["SPX"].r[50].date.clone(), st.ctxs["SPX"].r[120].date.clone());
        let v = json::parse(&scan_json(&st, &q(&[("mode", "explore"), ("from", &from), ("to", &to)])).unwrap()).unwrap();
        assert_eq!(v.get("kind").and_then(Json::as_str), Some("lab_explore"));
        let dates = arr(&v, "dates");
        assert_eq!((dates.len(), dates[0].as_str(), arr(&v, "volume")[0].as_f64()), (71, Some(from.as_str()), Some(1000.)));
        assert_eq!(arr(&v, "close")[3].as_f64(), Some((st.ctxs["SPX"].r[53].close * 1e6).round() / 1e6));
        let s = json::parse(&scan_json(&st, &q(&[("from", &from), ("to", &to)])).unwrap()).unwrap();
        let buys = flags(&v, "buy").iter().filter(|b| **b).count();
        assert_eq!(buys, arr(&s, "rows").iter().filter(|r| matches!(r, Json::Arr(x) if x[2].as_str() == Some("Buy"))).count());
        assert!(flags(&v, "short").iter().all(|b| !b));
    }
    #[test] fn explore_reports_the_backtest_position_and_its_live_levels() {
        let st = state(200);
        let (from, to) = (st.ctxs["SPX"].r[50].date.clone(), st.ctxs["SPX"].r[120].date.clone());
        let keys = |v: &Json| match v { Json::Obj(kv) => kv.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(), _ => panic!() };
        let old = ["label", "apply", "instrument", "tf", "from", "to", "notes", "kind", "dates", "open", "high", "low", "close", "volume", "signals"];
        let v = json::parse(&scan_json(&st, &q(&[("mode", "explore"), ("from", &from), ("to", &to)])).unwrap()).unwrap();
        // the existing fields keep their order; position and levels are appended; no price exit configured: no level
        assert_eq!(keys(&v), old.iter().chain(&["position", "levels"]).map(|k| k.to_string()).collect::<Vec<_>>());
        assert_eq!((arr(&v, "position").len(), keys(v.get("levels").unwrap()).len()), (71, 0));
        // a 2% stop: known on every held row; a position that starts on a row entered at that row's open (next-open fill)
        let spec = SPEC.replace(r#"{"value":3}}]}"#, r#"{"value":3}}],"stop_loss":{"pct":2}}"#);
        let v = json::parse(&scan_json(&st, &q(&[("mode", "explore"), ("from", &from), ("to", &to), ("spec", &spec)])).unwrap()).unwrap();
        assert_eq!(keys(v.get("levels").unwrap()), ["stop"]);
        let pos: Vec<f64> = arr(&v, "position").iter().map(|x| x.as_f64().unwrap()).collect();
        let stop = arr(v.get("levels").unwrap(), "stop");
        let open = arr(&v, "open");
        assert!(pos.iter().all(|p| [0., 1.].contains(p)) && pos.contains(&1.) && pos.contains(&0.));
        for (k, p) in pos.iter().enumerate() {
            assert_eq!(*p != 0., stop[k].as_f64().is_some(), "row {k}");
            if *p == 1. && (k == 0 || pos[k - 1] == 0.) { assert!((stop[k].as_f64().unwrap() - open[k].as_f64().unwrap() * 0.98).abs() < 1e-5, "row {k}"); }
        }
    }
    #[test] fn explore_on_monthly_bars_gives_one_row_per_month_and_evaluates_the_rules_there() {
        let st = state(1200);
        let r = &st.ctxs["SPX"].r;
        // independent oracle: group the daily rows by "YYYY-MM"; a month is dated on its last session
        let mut months: Vec<(String, f64, f64, f64)> = vec![]; // (date, high, close, volume)
        for x in r.iter() {
            match months.last_mut() {
                Some(m) if m.0[..7] == x.date[..7] => { m.0 = x.date.clone(); m.1 = m.1.max(x.high); m.2 = x.close; m.3 += 1000.; }
                _ => months.push((x.date.clone(), x.high, x.close, 1000.)),
            }
        }
        let v = json::parse(&scan_json(&st, &q(&[("mode", "explore"), ("tf", "M")])).unwrap()).unwrap();
        assert_eq!(v.get("tf").and_then(Json::as_str), Some("M"));
        let dates: Vec<String> = arr(&v, "dates").iter().map(|d| d.as_str().unwrap().to_string()).collect();
        assert_eq!(dates, months.iter().map(|m| m.0.clone()).collect::<Vec<_>>());
        let r6 = |x: f64| (x * 1e6).round() / 1e6;
        assert_eq!(arr(&v, "close").iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>(), months.iter().map(|m| r6(m.2)).collect::<Vec<_>>());
        assert_eq!(arr(&v, "high")[2].as_f64(), Some(r6(months[2].1)));
        assert_eq!(arr(&v, "volume")[2].as_f64(), Some(months[2].3));
        // the rule runs on monthly closes: close crosses above its 5-month SMA
        let c: Vec<f64> = months.iter().map(|m| m.2).collect();
        let sma = |i: usize| if i < 4 { f64::NAN } else { c[i - 4..=i].iter().sum::<f64>() / 5. };
        let want: Vec<bool> = (0..c.len()).map(|i| i > 0 && c[i] > sma(i) && c[i - 1] <= sma(i - 1)).collect();
        assert!(want.iter().any(|b| *b));
        assert_eq!(flags(&v, "buy"), want);
        // a From–To window keeps the months it touches; Scan ignores tf and stays daily
        let w = json::parse(&scan_json(&st, &q(&[("mode", "explore"), ("tf", "M"), ("from", &r[100].date), ("to", &r[200].date)])).unwrap()).unwrap();
        assert_eq!((arr(&w, "dates").first().and_then(Json::as_str), arr(&w, "dates").last().and_then(Json::as_str)), (Some(months[3].0.as_str()), Some(months[7].0.as_str())));
        assert_eq!(scan_json(&st, &q(&[("tf", "M")])).unwrap(), scan_json(&st, &q(&[])).unwrap());
        assert!(scan_json(&st, &q(&[("mode", "explore"), ("tf", "H")])).unwrap_err().message().contains("tf must be"));
    }
    #[test] fn short_side_signals_are_short_and_cover() {
        let st = state(200);
        let both = SPEC.replace(r#"}]}}"#, r#"}]},"short_side":{"entry":{"all":[{"lhs":{"s":"close"},"op":"crosses_below","rhs":{"s":"sma","p":{"length":5}}}]},"exit":{"any":[{"lhs":{"s":"close"},"op":"crosses_above","rhs":{"s":"sma","p":{"length":5}}}]}},"direction":"both"}"#);
        let v = json::parse(&scan_json(&st, &q(&[("spec", &both), ("mode", "explore")])).unwrap()).unwrap();
        assert_eq!(flags(&v, "short"), flags(&v, "sell"));
        assert_eq!(flags(&v, "cover"), flags(&v, "buy"));
        assert!(flags(&v, "short").iter().any(|b| *b));
    }
    #[test] fn refusals_are_typed() {
        let st = state(200);
        let msg = |extra: &[(&str, &str)]| scan_json(&st, &q(extra)).unwrap_err().message().to_string();
        assert!(msg(&[("mode", "list")]).contains("mode must be"));
        assert!(msg(&[("apply", "some")]).contains("apply must be"));
        assert!(msg(&[("apply", "all")]).contains("needs a portfolio universe"));
        assert!(msg(&[("apply", "all"), ("mode", "explore")]).contains("current symbol"));
        assert!(msg(&[("ticker", "")]).contains("ticker is required"));
        assert!(msg(&[("to", "2099-01-01")]).contains("exceeds admitted data"), "the range is not silently shortened");
        assert!(msg(&[("from", "bad")]).contains("YYYY-MM-DD"));
        assert_eq!(scan_json(&st, &q(&[("ticker", "NOPE")])).unwrap_err().status(), "invalid");
        // a rule that is true on every bar overflows the row cap rather than publishing a cut list
        let always = SPEC.replace(r#""op":"crosses_above""#, r#""op":">""#).replace(r#"{"s":"sma","p":{"length":5}}}]},"exit""#, r#"{"value":0}}]},"exit""#);
        let big = state(MAX_ROWS + 50);
        assert!(scan_json(&big, &q(&[("spec", &always)])).unwrap_err().message().contains("more than 20000 signals"));
    }
    #[test] fn all_symbols_scans_each_universe_member() {
        let (_d, st) = super::super::universe::tests::india("scan-all");
        let spec = r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":5}}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":3}}]},"execution":{"capital":100000},"portfolio":{"universe":{"basket":"nifty50"},"score":{"s":"roc","p":{"length":3}},"max_open":2}}"#;
        let v = json::parse(&scan_json(&st, &[("spec".to_string(), spec.to_string()), ("apply".into(), "all".into())].into()).unwrap()).unwrap();
        assert_eq!((v.get("apply").and_then(Json::as_str), v.get("symbols").and_then(Json::as_f64)), (Some("all"), Some(2.)));
        let rows = arr(&v, "rows");
        let syms: std::collections::BTreeSet<_> = rows.iter().map(|r| match r { Json::Arr(x) => x[0].as_str().unwrap().to_string(), _ => panic!() }).collect();
        assert_eq!(syms.len(), 2, "{syms:?}");
        // closes rise by 1 a bar: close > SMA(5) from the fifth bar on every member
        assert!(rows.iter().all(|r| matches!(r, Json::Arr(x) if x[2].as_str() == Some("Buy"))));
        assert!(v.get("membership").is_some());
        let ranged = json::parse(&scan_json(&st, &[("spec".to_string(), spec.to_string()), ("apply".into(), "all".into()), ("from".into(), "2024-02-01".into()), ("to".into(), "2024-02-05".into())].into()).unwrap()).unwrap();
        assert!(arr(&ranged, "rows").iter().all(|r| matches!(r, Json::Arr(x) if x[1].as_str().is_some_and(|d| ("2024-02-01"..="2024-02-05").contains(&d)))));
    }

    #[test] fn screen_lists_each_member_on_the_screen_date_with_its_columns_and_filters() {
        let (_d, st) = super::super::universe::tests::india("screen");
        let go = |extra: &[(&str, &str)]| { let mut q: Query = [("mode", "screen"), ("universe", "nifty50")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(); for (k, v) in extra { q.insert(k.to_string(), v.to_string()); } scan_json(&st, &q) };
        let filters = |f: &str| format!(r#"{{"v":1,"entry":{{"all":{f}}},"exit":{{"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":1}}}}]}}}}"#);
        let cols = r#"[{"s":"close"},{"s":"sma","p":{"length":5}}]"#;
        let v = json::parse(&go(&[("columns", cols)]).unwrap()).unwrap();
        // closes rise by 1 a bar from 100: the last bar (2024-03-04) closes 159, its SMA(5) is 157
        assert_eq!((v.get("date").and_then(Json::as_str), v.get("symbols").and_then(Json::as_f64)), (Some("2024-03-04"), Some(2.)));
        let rows = arr(&v, "rows");
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| matches!(r, Json::Arr(x) if x[1].as_f64() == Some(159.) && x[2].as_f64() == Some(157.))), "{rows:?}");
        assert_eq!(arr(&v, "columns").len(), 2);
        // a filter keeps only the members whose rule holds on that bar
        let none = json::parse(&go(&[("columns", cols), ("spec", &filters(r#"[{"lhs":{"s":"close"},"op":">","rhs":{"value":1000}}]"#))]).unwrap()).unwrap();
        assert_eq!((arr(&none, "rows").len(), none.get("symbols").and_then(Json::as_f64)), (0, Some(2.)));
        let all = json::parse(&go(&[("spec", &filters(r#"[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":5}}}]"#))]).unwrap()).unwrap();
        assert_eq!(arr(&all, "rows").len(), 2);
        // a spec with no entry rule screens the whole list
        assert_eq!(arr(&json::parse(&go(&[("spec", &filters("[]"))]).unwrap()).unwrap(), "rows").len(), 2);
        // an earlier date: B has no quote on 2024-01-11 (its skipped bar) and is reported, not screened
        let early = json::parse(&go(&[("columns", cols), ("to", "2024-01-11")]).unwrap()).unwrap();
        assert_eq!((early.get("date").and_then(Json::as_str), arr(&early, "rows").len(), arr(&early, "missing").len()), (Some("2024-01-11"), 1, 1));
        assert!(matches!(&arr(&early, "rows")[0], Json::Arr(x) if x[1].as_f64() == Some(110.)));
        // history: every session from `from` to the screen date, one row per day a stock matched, dated, oldest first
        let hist = json::parse(&go(&[("columns", r#"[{"s":"close"}]"#), ("from", "2024-02-28"), ("spec", &filters(r#"[{"lhs":{"s":"close"},"op":">","rhs":{"s":"sma","p":{"length":5}}}]"#))]).unwrap()).unwrap();
        let (hr, days) = (arr(&hist, "rows"), hist.get("days").and_then(Json::as_f64).unwrap() as usize);
        assert_eq!((hist.get("from").and_then(Json::as_str), hr.len()), (Some("2024-02-28"), 2 * days), "{hr:?}");
        assert!(hr.windows(2).all(|w| matches!((&w[0], &w[1]), (Json::Arr(a), Json::Arr(b)) if a[0].as_str() <= b[0].as_str())));
        let last = match hr.last() { Some(Json::Arr(x)) => x.clone(), _ => panic!() };
        assert_eq!((last[0].as_str(), last[2].as_f64()), (Some("2024-03-04"), Some(159.)));
        assert_eq!(go(&[("from", "2024-03-05"), ("to", "2024-03-01")]).unwrap_err().message(), "from must be on or before the screen date");
    }
    #[test] fn screen_refusals_are_typed() {
        let (_d, st) = super::super::universe::tests::india("screen-bad");
        let go = |q: &[(&str, &str)]| { let mut m: Query = q.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(); m.insert("mode".into(), "screen".into()); scan_json(&st, &m).unwrap_err() };
        assert!(go(&[]).message().contains("universe"));
        assert!(go(&[("universe", "nifty50"), ("columns", "{")]).message().contains("columns is not valid JSON"));
        assert!(go(&[("universe", "nifty50"), ("columns", r#"[{"s":"nope"}]"#)]).message().contains("columns[0]"));
        assert!(go(&[("universe", "nifty50"), ("spec", "{")]).message().contains("spec is not valid JSON"));
        assert!(go(&[("universe", "nifty50"), ("spec", r#"{"v":1,"entry":{"all":[{"lhs":{"s":"close"},"op":"?","rhs":{"value":1}}]},"exit":{"any":[{"lhs":{"s":"bars_held"},"op":">=","rhs":{"value":1}}]}}"#)]).message().contains("filters[0]"));
        assert!(go(&[("universe", "nifty50"), ("to", "2024-13-01")]).message().contains("YYYY-MM-DD"));
        assert_eq!(go(&[("universe", "nifty50"), ("to", "2023-01-01")]).status(), "needs_data");
    }
}
