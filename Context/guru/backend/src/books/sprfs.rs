//! Stephen A. Pierce, "Rapid Fire Swing Trading: A Simple But Powerful Overlooked Method" (2001-2002).
//! Source copy: Books/Stephen A. Pierce/Pierce, Stephen A - Rapid Fire Swing Trading.pdf (PDF page = printed page).
//! README and oracle: library/sprfs/.
use crate::books::rcmm::{gap_stop, path_entry, ts_path};
use crate::connors::{hv, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sprfs";
/// Admitted ids (lane C, authors/pierce/admission).
pub const REVIEWED_LANEC: &[&str] = &["sprfs_nr4ib", "sprfs_hvr_nr4ib", "sprfs_hvr_nr4"];
pub fn reviewed_lanec(id: &str) -> bool { REVIEWED_LANEC.contains(&id) }

const NOTE: &str = "Futures rules run on the index (instrument swap). Range = high - low. NR4 = today's range strictly smaller than each of the 3 prior ranges (p.8 \"the smallest of the last four days\"; ties are not 'smallest') [Book silent on ties]. Inside bar (p.8): high <= prior high and low >= prior low, not both equal. Orders for the next session only: buy stop 1 tick above the setup high, sell stop 1 tick below its low (one real tick of the traded instrument: 0.05 on NSE, 0.01 on US indices, ETFs and stocks; p.tick=0.05 keeps the earlier fixed 0.05 everywhere). If the bar opens through a stop it fills at the open. Entry bar [Book silent]: TradeStation's bar path (open, the extreme nearer the open, the other extreme, close) decides which stop fills first and whether the protective stop (Rule 3) is reached after the fill on the same bar. Protective stop fills at its level, or at the open on a gap. Exit MOC on the 3rd day counting the entry day as day 1 (examples p.13, 14, 25: entry Aug 14, exit MOC Aug 16). Rule 4's optional profit objective / tightened stop is the trader's choice (\"or exit on the 3-Day Rule\"); Rule 5 applies when \"you have no pre-identified profit exit\", which is the path every worked example follows. Setups are taken only while flat.";
const FUT_NOTE: &str = "A|Adapted (R4 #340, lead 23 Nov 2026), UNVERIFIED: the book trades futures (S&P, NASDAQ, British Pound, lumber) and prints no NIFTY result. Daily bars are built from the NIFTY 50 / NIFTYBANK FUT1 1-minute series staged by lane DI (nearest-expiry continuous, NOT back-adjusted: a position carried over a contract roll includes the roll gap): open = first minute's open, high / low = the extremes of the minutes before 15:30, close = last minute's close, session 09:15-15:29 IST; days absent from the minute file are absent from the series, and a session with minutes missing is left out because its high and low cannot be trusted (24 Feb 2022: 360 of 375 NIFTY minutes). The setup (NR4 = range strictly below each of the 3 prior ranges; IB = high <= and low >= prior with not both equal; HVR 10/100 or 6/100 below 50% on futures closes) and the entry (stop one tick above the high / below the low of the setup bar, the next session only; tick = the NSE 0.05, the book's 'one tick'), protective stop one tick beyond the opposite extreme, MOC exit on the 3rd day are the book's rules (p.8, p.11, p.24) as on the index card. Same-day order of the two entry stops and the protective stop uses the daily TradeStation path (open, the extreme nearer the open, the other extreme, close; a tie: the low first); the 1-minute resolver is not used here. Readings: ties in NR4 (strictly smaller), HV formula (sample sd of daily log returns), the order convention: 3 declared, none printed in the book. No costs. No claim: the book's 12-trade S&P table is not comparable.";
const SAR_GAP: &str = "Discretionary: \"We handle this by using our own discretion, as you should too on doing a 'Stop and Reverse' (SAR) ... you can elect to initially put a SAR on the opposite side\" (p.23). The NASDAQ example then holds \"until either a new NR4/IB signal is generated while the market remained under 50% in the HVR or the HVR rose above 50%\" with no stop stated.";
const POS_GAP: &str = "One example only (British Pound, p.15): \"If you were entering short ... on a position trade and were using a protective stop at the 3-day high, you would have been stopped out on the open of September 21st\". The book does not say whether the 3-day high trails daily, includes the entry day, or replaces the NR4/IB protective stop.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, status, rules: &'static [&'static str], notes| StrategyDef {
        id, name, group: "Rapid Fire Swing Trading · HVR-NR4/IB", session: 0, dir: "Long/Short", status,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    let core: &'static [&'static str] = &[
        "F|\"(NR4) Narrow Range 4 Bar: A NR4 is a bar with the smallest range of the previous four bars to include the current bar.\" p.8",
        "F|\"(IB) Inside Bar: ... the high is equal to or lower than the prior days high and the low is equal to or higher than the prior days low ... only the high OR the low can be equal\" p.8",
        "E|\"RULE #2 - Once a NR4/IB has been identified, for the next trading session ONLY, place a buy stop order one tick above the high of the NR4/IB bar and a sell stop order one tick below the low\" p.11",
        "X|\"RULE #3 - If the entry order on either side is triggered ... IMMEDIATELY place a protective stop one tick above the high of the NR4/IB bar if short and one tick below the low of the NR4/IB bar if long.\" p.11",
        "X|\"RULE #5 - If the open position is not profitable within three trading days, or you have no pre-identified profit exit, then exit the position MOC (Market on Close) on the 3rd day.\" p.11",
    ];
    vec![
        StrategyDef { claim: crate::connors::claim("12", "75% (9 of 12)", "+$3,844 per S&P contract", "1-3 days", "S&P 500 continuation, Mar-Jul 2001 (p.10)"), ..d("sprfs_nr4ib", "NR4/IB breakout, 3-day MOC exit", Live, core, NOTE) },
        d("sprfs_hvr_nr4ib", "HVR-NR4/IB breakout (HV 10/100 or 6/100 < 50%)", Live, &[
            "F|\"The standard settings used are both a 10/100 and 6/100 HVR with a 50% ratio ... If the located NR4/IB set up has either the 10/100 and/or the 6/100 below 50%, we then have a nice trade set up. At this time we proceed to place the order as described earlier.\" p.16",
            "E|NR4/IB stop orders 1 tick beyond the setup bar, next session only (Rules 2-3, p.11)",
            "X|Protective stop at the opposite extreme; MOC exit on the 3rd day (Rules 3, 5, p.11)",
        ], HVR_NOTE),
        d("sprfs_hvr_nr4", "HVR/NR4 (no inside bar) variation", Live, &[
            "F|\"However, we do enter trades that are just the HVR/NR4 setup. This is a variation of the HVR-NR4/IB setup\" p.24",
            "E|Stop orders 1 tick beyond the NR4 bar, next session only (Rule 2 applied to the NR4 bar, p.11)",
            "X|Protective stop 1 tick beyond the opposite extreme of the NR4 bar; MOC on the 3rd day (Rules 3, 5, p.11)",
        ], HVR_NOTE),
        d("sprfs_fut_nr4ib", "NR4/IB breakout on NIFTY / BANKNIFTY futures daily bars, 3-day MOC exit", Live, core, FUT_NOTE),
        d("sprfs_fut_hvr_nr4ib", "HVR-NR4/IB breakout on futures daily bars (HV 10/100 or 6/100 < 50%)", Live, &["F|HVR-NR4/IB setup: NR4/IB with HV(10)/HV(100) or HV(6)/HV(100) below 50% (p.24)", "E|Stop orders 1 tick beyond the setup bar, next session only (Rules 2-3, p.11)", "X|Protective stop at the opposite extreme; MOC exit on the 3rd day (Rules 3, 5, p.11)", FUT_NOTE], FUT_NOTE),
        d("sprfs_fut_hvr_nr4", "HVR/NR4 (no inside bar) on futures daily bars", Live, &["F|HVR/NR4 variation: NR4 with HV(10)/HV(100) or HV(6)/HV(100) below 50% (p.24)", "E|Stop orders 1 tick beyond the NR4 bar, next session only (Rule 2, p.11)", "X|Protective stop at the opposite extreme; MOC exit on the 3rd day (Rules 3, 5, p.11)", FUT_NOTE], FUT_NOTE),
        d("sprfs_sar", "Fake-out reversal (stop and reverse)", NotTestable(SAR_GAP), &["E|\"on the day of entry ONLY if one side of the trade is triggered, you can elect to initially put a SAR on the opposite side\" p.23"], SAR_GAP),
        d("sprfs_position", "Position trade with a 3-day-high protective stop", NotTestable(POS_GAP), &["X|\"using a protective stop at the 3-day high\" p.15"], POS_GAP),
    ]
}
const HVR_NOTE: &str = concat!("Futures rules run on the index (instrument swap). Range = high - low. NR4 = today's range strictly smaller than each of the 3 prior ranges (p.8; ties are not 'smallest') [Book silent on ties]. Inside bar (p.8): high <= prior high and low >= prior low, not both equal. Orders for the next session only, 1 real tick (NSE 0.05, US 0.01) beyond the setup bar; open through a stop = open fill; on the entry bar TradeStation's bar path (open, nearer extreme, other extreme, close) decides the side and whether the protective stop is reached after the fill [Book silent]. Exit MOC on the 3rd day counting the entry day as day 1 (p.13, 14, 25). Setups taken only while flat. ",
    "HV = annualised sample standard deviation of daily log returns (engine hv()); the book gives no formula for its Dynamic Trader HVR and the ratio does not depend on the annualisation. Setup valid when HV(10)/HV(100) < 0.50 or HV(6)/HV(100) < 0.50 on the setup bar (p.16).");

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "sprfs_nr4ib" => ("sprfs", "Rapid Fire NR4/IB", "NR4/IB"),
        "sprfs_fut_nr4ib" => ("sprfs", "Rapid Fire NR4/IB", "NR4/IB · NIFTY futures"),
        "sprfs_fut_hvr_nr4ib" => ("sprfs", "Rapid Fire NR4/IB", "HVR-NR4/IB · NIFTY futures"),
        "sprfs_fut_hvr_nr4" => ("sprfs", "Rapid Fire NR4/IB", "HVR/NR4 · NIFTY futures"),
        "sprfs_hvr_nr4ib" => ("sprfs", "Rapid Fire NR4/IB", "HVR-NR4/IB"),
        "sprfs_hvr_nr4" => ("sprfs", "Rapid Fire NR4/IB", "HVR/NR4"),
        "sprfs_sar" => ("sprfs", "Rapid Fire NR4/IB", "SAR · not testable"),
        "sprfs_position" => ("sprfs", "Rapid Fire NR4/IB", "Position trade · not testable"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let mut v = vec![p("tick", "One tick in price points (-1 = the instrument's real tick: NSE 0.05, US 0.01)", -1.0, -1.0, 1.0, 0.01), p("hold", "MOC exit on day (entry day = 1)", 3.0, 1.0, 10.0, 1.0)];
    match id {
        "sprfs_nr4ib" | "sprfs_fut_nr4ib" => {}
        "sprfs_hvr_nr4ib" | "sprfs_hvr_nr4" | "sprfs_fut_hvr_nr4ib" | "sprfs_fut_hvr_nr4" => v.extend([p("hv_a", "Short HV days (1)", 10.0, 3.0, 30.0, 1.0), p("hv_b", "Short HV days (2)", 6.0, 3.0, 30.0, 1.0),
            p("hv_long", "Long HV days", 100.0, 50.0, 250.0, 10.0), p("ratio", "HVR trigger (short/long below)", 0.5, 0.2, 1.0, 0.05)]),
        _ => return None,
    }
    crate::intraday_ep6::add_param(id, &mut v); // EP6 (#243, lane K63)
    Some(v)
}

pub fn validate(id: &str, p: &Params) -> Option<String> {
    let schema = params(id)?;
    for (k, &v) in p {
        let Some(d) = schema.iter().find(|d| d.key == k) else { return Some(format!("unknown parameter {k}")) };
        let int = d.def.fract() == 0.0 && d.step.fract() == 0.0;
        if !v.is_finite() || v < d.min || v > d.max || (int && v.fract() != 0.0) { return Some(format!("{k} must be in {}..{}", d.min, d.max)); }
    }
    None
}

fn rng(x: &Ctx, j: usize) -> f64 { x.h[j] - x.l[j] }
pub(crate) fn nr4(x: &Ctx, j: usize) -> bool { j >= 3 && (1..=3).all(|k| rng(x, j) < rng(x, j - k)) }
pub(crate) fn inside(x: &Ctx, j: usize) -> bool {
    j >= 1 && x.h[j] <= x.h[j - 1] && x.l[j] >= x.l[j - 1] && !(x.h[j] == x.h[j - 1] && x.l[j] == x.l[j - 1])
}

/// The entry bar's outcome: the side entered (0 = none), its fill, and the protective stop's fill if it came back the
/// same day (EP6 state, lane K63).
#[derive(Clone, Copy)]
struct E { dir: f64, fill: f64, stopped: Option<f64> }

/// The entry bar on the daily TradeStation path (the module's convention): the first stop entry reached; the protective
/// stop counts only if the path comes back to it after the fill (at the stop level).
fn entry_bar(x: &Ctx, i: usize, up: f64, dn: f64) -> E {
    let pts = ts_path(x, i);
    let Some((dir, fill, seg)) = path_entry(&pts, up, dn) else { return E { dir: 0.0, fill: f64::NAN, stopped: None } };
    let fill = if pts[0] >= up || pts[0] <= dn {
        let Some(f) = gap_stop(x, i, dir, if dir > 0.0 { up } else { dn }, fill) else { return E { dir: 0.0, fill: f64::NAN, stopped: None } };
        f
    } else { fill };
    let stop = if dir > 0.0 { dn } else { up };
    let after = pts[seg + 1..].iter().copied().fold(dir * f64::INFINITY, |m, v| if dir > 0.0 { m.min(v) } else { m.max(v) });
    E { dir, fill, stopped: (dir * (after - stop) <= 0.0).then_some(stop) }
}

/// EP6 walk of the entry bar (no segments = the open: an entry the open is through fills at the open); a level fills where
/// the path reaches it (on a gap segment at the gap's end); after the fill only the protective stop is live.
fn entry_walk(x: &Ctx, i: usize, up: f64, dn: f64, s: &mut E, segs: &[crate::intraday_ep6::Seg]) -> Vec<crate::intraday_ep6::Ev> {
    use crate::intraday_ep6::Ev;
    let mut ev = vec![];
    if segs.is_empty() {
        let o = x.o[i];
        if s.dir == 0.0 && o >= up { if let Some(f) = gap_stop(x, i, 1.0, up, o) { *s = E { dir: 1.0, fill: f, stopped: None }; ev.push(Ev { k: 0, px: o, up: true }); } }
        else if s.dir == 0.0 && o <= dn { if let Some(f) = gap_stop(x, i, -1.0, dn, o) { *s = E { dir: -1.0, fill: f, stopped: None }; ev.push(Ev { k: 1, px: o, up: false }); } }
        return ev;
    }
    for g in segs {
        if s.stopped.is_some() { break; }
        if s.dir == 0.0 {
            if g.up() && g.inside(up) { *s = E { dir: 1.0, fill: g.fill(up), stopped: None }; ev.push(Ev { k: 0, px: s.fill, up: true }); }
            else if !g.up() && g.inside(dn) { *s = E { dir: -1.0, fill: g.fill(dn), stopped: None }; ev.push(Ev { k: 1, px: s.fill, up: false }); }
        } else {
            let stop = if s.dir > 0.0 { dn } else { up };
            if g.up() != (s.dir > 0.0) && g.inside(stop) { let px = g.fill(stop); s.stopped = Some(px); ev.push(Ev { k: 2, px, up: s.dir < 0.0 }); }
        }
    }
    ev
}

/// Next-session stop entries around setup bar s, protective stop at the other extreme, MOC on day `hold`. EP6 (#243,
/// lane K63): with `on`, an entry bar whose outcome differs between its two extreme orders
/// is walked on its real 1-minute path where minutes exist (intraday_ep6::resolve_conv); later days are not order-dependent
/// (one protective stop and the close).
pub(crate) fn nr4_trades_ep6(x: &Ctx, from: usize, to: usize, tick: f64, hold: usize, setup: &dyn Fn(usize) -> bool, on: bool) -> Vec<Trade> {
    use crate::intraday_ep6::{bar_segs, mark, resolve_conv, Day, Seg};
    let mut out = vec![];
    let mut i = from.max(1);
    while i <= to {
        let s = i - 1;
        if !setup(s) { i += 1; continue; }
        let (up, dn) = (x.h[s] + x.dollars(s, tick), x.l[s] - x.dollars(s, tick));
        let mut e = E { dir: 0.0, fill: f64::NAN, stopped: None };
        let day = if on {
            let (o, h, l, c) = (x.o[i], x.h[i], x.l[i], x.c[i]);
            resolve_conv(x, i, true, &mut e, |z: &mut E| *z = entry_bar(x, i, up, dn),
                |z: &mut E, hf: bool| { let mut v = entry_walk(x, i, up, dn, z, &[]); v.extend(entry_walk(x, i, up, dn, z, &bar_segs(o, h, l, c, hf))); v },
                |z: &mut E, g: &[Seg]| entry_walk(x, i, up, dn, z, g))
        } else { e = entry_bar(x, i, up, dn); Day::Plain };
        let E { dir, fill, stopped } = e;
        if dir == 0.0 { i += 1; continue; }
        let stop = if dir > 0.0 { dn } else { up };
        let mut t = Trade { dir, legs: vec![Leg { i, px: fill, w: 1.0 }], exit_i: i, exit_px: fill, reason: String::new(),
            entry_kind: "stop", signal_i: s, open: false, exits: vec![] };
        // entry bar: the protective stop counts only if the path comes back to it after the fill
        if let Some(px) = stopped {
            t.exit_px = px; t.reason = "protective stop".into(); t.signal_i = i;
            mark(&mut t, day);
            out.push(t); i += 1; continue;
        }
        let mut j = i;
        loop {
            let adverse = if dir > 0.0 { x.l[j] } else { x.h[j] };
            if j == i { if j + 1 == i + hold { t.exit_px = x.c[j]; t.reason = format!("MOC day {hold}"); break; } if j == to { t.exit_px = x.c[j]; t.reason = "open".into(); t.open = true; break; } j += 1; continue; }
            if dir * (x.o[j] - stop) <= 0.0 { t.exit_px = x.o[j]; t.reason = "protective stop (gap)".into(); }
            else if dir * (adverse - stop) <= 0.0 { t.exit_px = stop; t.reason = "protective stop".into(); }
            else if j + 1 == i + hold { t.exit_px = x.c[j]; t.reason = format!("MOC day {hold}"); }
            else if j == to { t.exit_px = x.c[j]; t.reason = "open".into(); t.open = true; }
            else { j += 1; continue; }
            break;
        }
        t.exit_i = j; t.signal_i = j;
        mark(&mut t, day);
        out.push(t);
        i = j + 1;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let schema = params(id)?;
    if validate(id, p).is_some() || from > to || to >= x.r.len() { return None; }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (tick, hold) = (if g("tick") < 0.0 { x.market_tick() } else { g("tick") }, g("hold") as usize);
    if id.starts_with("sprfs_fut_") { return Some(fut_run(id, x, from, to, &g)); }
    let Some((from, to)) = crate::intraday_ep6::window(id, x, from, to, p) else { return Some(vec![]) }; // EP6 #243 (c)
    let on = crate::intraday_ep6::on(id, p); // EP6 (#243, lane K63)
    Some(match id {
        "sprfs_nr4ib" => nr4_trades_ep6(x, from, to, tick, hold, &|s| nr4(x, s) && inside(x, s), on),
        _ => {
            let (a, b, l) = (hv(&x.c, g("hv_a") as usize), hv(&x.c, g("hv_b") as usize), hv(&x.c, g("hv_long") as usize));
            let r = g("ratio");
            let hvr = |s: usize| l[s] > 0.0 && (a[s] / l[s] < r || b[s] / l[s] < r);
            let ib = id == "sprfs_hvr_nr4ib";
            nr4_trades_ep6(x, from, to, tick, hold, &|s| nr4(x, s) && (!ib || inside(x, s)) && hvr(s), on)
        }
    })
}

/// The daily futures cards whose rule reads the day's volume (found by blanking it: only these two change).
pub(crate) const VOLUME_CARDS: &[&str] = &["atm04_fut_vomund", "msws_hanging_man_hammer_mfi"];
/// Daily NIFTY / BANKNIFTY futures bars from the FUT1 minutes (before 15:30), then the index card's NR4 machinery on them
/// (daily TradeStation path, no minute resolver); trade indices are mapped back to `x.r`.
/// Daily futures bars (open = first minute's open, high / low = extremes, close = last close, minutes before 15:30) for the
/// days of `x.r[from..=to]` the FUT1 file holds, and each bar's index into `x.r`. A volume card keeps out the days without a
/// volume figure; every other card takes them as normal bars (R4 #851).
pub(crate) fn fut_daily_rows(id: &str, x: &Ctx, from: usize, to: usize) -> (Vec<crate::Row>, Vec<usize>) {
    let Some(f) = x.fut else { return (vec![], vec![]) };
    let (mut rows, mut map) = (vec![], vec![]);
    for i in from..=to {
        let r = &x.r[i];
        let Some((m, volume)) = f.fut_bar(&r.ticker, &r.date) else { continue };
        if volume.is_none() && VOLUME_CARDS.contains(&id) { continue; }
        rows.push(crate::Row { ticker: r.ticker.clone(), date: r.date.clone(), open: m[0].o, high: m.iter().map(|z| z.h).fold(f64::MIN, f64::max),
            low: m.iter().map(|z| z.l).fold(f64::MAX, f64::min), close: m[m.len() - 1].c, volume });
        map.push(i);
    }
    (rows, map)
}

/// R4 #605: registers the fill minutes of daily-rule trades filled on the futures series (indices already on `x.r`).
pub(crate) fn fut_fills(x: &Ctx, t: Vec<Trade>) -> Vec<Trade> {
    let Some(f) = x.fut else { return t };
    let day = |i: usize| f.fut_bar(&x.r[i].ticker, &x.r[i].date).map_or(vec![], |d| d.0);
    t.into_iter().map(|t| {
        let (i, xi) = (t.legs[0].i, t.exit_i);
        let xp = t.exits.last().map_or(t.exit_px, |p| p.1);
        let (em, other) = (day(i), if xi == i { None } else { Some(day(xi)) });
        let xm = other.as_ref().unwrap_or(&em);
        let ec = t.entry_kind == "close" && em.last().map_or(false, |z| z.c == t.legs[0].px);
        let xc = t.open || xm.last().map_or(false, |z| z.c == xp);
        crate::intraday::emit_on(&x.r[i].ticker, t, &em, ec, xm, xc)
    }).collect()
}

/// Maps a trade found on futures-daily bars back to indices of the index rows.
pub(crate) fn remap(t: Vec<Trade>, map: &[usize]) -> Vec<Trade> {
    t.into_iter().map(|mut t| {
        for l in &mut t.legs { l.i = map[l.i]; }
        for e in &mut t.exits { e.0 = map[e.0]; }
        t.exit_i = map[t.exit_i]; t.signal_i = map[t.signal_i];
        t
    }).collect()
}

fn fut_run(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (rows, map) = fut_daily_rows(id, x, from, to);
    if rows.is_empty() { return vec![]; }
    let y = Ctx::new(&rows, &rows, &[]);
    let tick = if g("tick") < 0.0 { y.market_tick() } else { g("tick") };
    let hold = g("hold") as usize;
    let tr = if id == "sprfs_fut_nr4ib" { nr4_trades_ep6(&y, 0, rows.len() - 1, tick, hold, &|s| nr4(&y, s) && inside(&y, s), false) } else {
        let (a, b, l) = (hv(&y.c, g("hv_a") as usize), hv(&y.c, g("hv_b") as usize), hv(&y.c, g("hv_long") as usize));
        let r = g("ratio");
        let ib = id == "sprfs_fut_hvr_nr4ib";
        nr4_trades_ep6(&y, 0, rows.len() - 1, tick, hold, &|s| nr4(&y, s) && (!ib || inside(&y, s)) && l[s] > 0.0 && (a[s] / l[s] < r || b[s] / l[s] < r), false)
    };
    fut_fills(x, remap(tr, &map))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: String::new(), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn lumber_style_short_exits_moc_on_day_three() {
        let mut r = vec![bar(100., 110., 90., 100.), bar(100., 108., 92., 100.), bar(100., 107., 93., 100.)];
        r.push(bar(100., 105., 95., 100.)); // NR4 + inside
        r.push(bar(96., 97., 90., 91.)); // sell stop 94.95 gapped -> fills at the 96 open? no: open 96 > 94.95, low 90 -> 94.95
        r.push(bar(91., 93., 89., 90.));
        r.push(bar(90., 92., 88., 89.)); // day 3 MOC 89
        r.push(bar(89., 120., 80., 100.));
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sprfs_nr4ib", &x, 0, r.len() - 1, &Params::from([("tick".to_string(), 0.05)])).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (-1.0, 4, 6));
        assert!((t[0].legs[0].px - 94.95).abs() < 1e-9 && t[0].exit_px == 89.0);
        // both sides on the entry bar: open equidistant -> low first (TradeStation path): short, then stopped at the high side
        r[4] = bar(100., 106., 94., 100.);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("sprfs_nr4ib", &x, 0, r.len() - 1, &Params::from([("tick".to_string(), 0.05)])).unwrap();
        assert_eq!(t[0].exit_i, 4);
        assert_eq!(t[0].dir, -1.0);
        assert!((t[0].ret(0.0) + 10.1 / 94.95).abs() < 1e-9);
    }

    /// Lane I2 hand-run dump for the pandas reference (I2_CSV=<idx_data.csv> I2_FUT_DIR=<data/intraday> I2_OUT=<file.csv>
    /// cargo test --release i2_sprfs_fut_dump -- --ignored).
    #[test]
    #[ignore]
    fn i2_sprfs_fut_dump() {
        use std::io::Write;
        let (csv, dir, out) = (std::env::var("I2_CSV").unwrap(), std::env::var("I2_FUT_DIR").unwrap(), std::env::var("I2_OUT").unwrap());
        let data = crate::load_csv(&csv).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px,reason").unwrap();
        for t in ["NIFTY 50", "NIFTYBANK"] {
            let rows = &data[t];
            let mut x = Ctx::new(rows, &[], &[]);
            x.fut = crate::intraday::Minutes::scan_fut(&format!("{dir}/{}.FUT1.m1.csv", t.replace(' ', "_"))).map(|m| &*Box::leak(Box::new(m)));
            for id in ["sprfs_fut_nr4ib", "sprfs_fut_hvr_nr4ib", "sprfs_fut_hvr_nr4"] {
                for z in run(id, &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                    writeln!(f, "{id},{t},{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.reason).unwrap();
                }
            }
        }
    }
}
