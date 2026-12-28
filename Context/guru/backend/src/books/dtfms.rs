//! Lane K4 (17 Dec 2026, D012204; lead order 02:16): Robert C. Miner, "High Probability Trading Strategies" (Wiley 2008), the Dual Time Frame Momentum Strategy (ch.2, printed pp.28-30, 43-46,
//! Tables 2.1 / 2.2) with the Chapter 6 trailing buy-stop / sell-stop entry (pp.155-159) and the short-term-unit exit (pp.179, 187). Book id `dtfms`. Weekly / daily, the book's position-trade pair
//! (p.163). Held after REV-1217e (R4 #339/#485) with five counted choices; R4 #1057 coded the printed 61.8 % exit branch, leaving four. Independent reference authors/catalog-1214/k4/dtfms_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;

pub const BOOK: &str = "dtfms";
/// Two lines closer than this are equal (an exact tie such as fast = (a + b) / 2 would otherwise be decided by rounding).
const EPS: f64 = 1e-9;
const ID: &str = "dtfms_weekly_daily_stoch";

const NOTE: &str = "[4 counted choices; UNVERIFIED, no backtest printed (R4 #1057; was held under #339 with the 61.8 % exit branch left out, now coded)] Miner ch.2, 6, 7: weekly / daily Stochastic setup (Table 2.2, pp.43-46, 61), trailing one-bar-high buy-stop, swing stop (p.155), short-term unit trails the one-bar low once the 61.8 % retracement is reached or after the second daily momentum reversal against the trade (pp.179, 187). Counted choices: (1) Stochastic settings, fitted per market in the book: 14 / 3; (2) swing = price extreme between daily momentum reversals: the stop swing and the start of the retraced move; no stop check on the entry bar; (3) pattern, price and time confirmations (Elliott, Fibonacci zones) left out (p.30 against p.25); (4) the printed one tick coded as tick_bp basis points (R4 #380). Weekly value = last completed week. Options from the book: MACD histogram as momentum (pp.49-50, 162-164; 12/26/9); swing entry (pp.165-169); day version on 5-minute bars with 60- and 15-minute momentum on 1-minute data, SPY / NIFTY FUT1 (pp.171-172); trail after the first reversal (p.256). Not coded: long-term unit (p.180), ch.8 case studies. Price return, no costs, no position sizing.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Miner dual time frame momentum: weekly and daily Stochastic setup, trailing buy-stop / sell-stop entry at the last bar's high / low, swing stop, trail after the second reversal", group: "Miner · Dual Time Frame Momentum Strategy",
        session: 0, dir: "Both", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|weekly Stochastic position (bull or bear, OB / OS with both lines in the zone) and a daily Stochastic reversal made below OB (long) or above OS (short): Table 2.2 (p.61)",
            "E|\"trail the buy-stop or sell-stop to enter the trade one tick above the high or below the low of the last completed bar\"; \"Place the initial protective stop one tick beyond the swing high or low made prior to entry\" (p.155)",
            "X|trail the stop at the one-bar low (high) once the 61.8 % retracement is reached or after the second daily momentum reversal against the trade (pp.179, 187)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Miner dual time frame momentum", "High Probability Trading Strategies")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("n", "Stochastic lookback (fitted per market in the book)", 14., 5., 40., 1.), pd("d", "Slow line smoothing", 3., 2., 10., 1.), pd("ob", "Overbought level (printed 75)", 75., 60., 95., 1.), pd("os", "Oversold level (printed 25)", 25., 5., 40., 1.), pd("tick_bp", "One tick as basis points of the level (printed: one tick)", 1., 0., 20., 0.5), pd("mom", "Momentum: 0 = Stochastic, 1 = MACD histogram 12/26/9 (pp.49-50)", 0., 0., 1., 1.), pd("entry", "Entry: 0 = trailing one-bar high (p.155), 1 = swing entry (pp.165-169)", 0., 0., 1., 1.), pd("trail", "Trail: 0 = after the second reversal (p.187), 1 = after the first (p.256)", 0., 0., 1., 1.), pd("tf", "Time frames: 0 = weekly / daily, 1 = 60m / 15m / 5m day trade on 1-minute data (pp.171-172)", 0., 0., 1., 1.)])
}

/// Fast (raw %K over n bars) and slow (simple average of d fast values) lines of one series; NaN until defined.
fn stoch(h: &[f64], l: &[f64], c: &[f64], n: usize, d: usize) -> (Vec<f64>, Vec<f64>) {
    let k = h.len();
    let fast: Vec<f64> = (0..k).map(|i| {
        if i + 1 < n { return f64::NAN; }
        let hh = h[i + 1 - n..=i].iter().cloned().fold(f64::MIN, f64::max);
        let ll = l[i + 1 - n..=i].iter().cloned().fold(f64::MAX, f64::min);
        if hh > ll { 100.0 * (c[i] - ll) / (hh - ll) } else { f64::NAN }
    }).collect();
    let slow: Vec<f64> = (0..k).map(|i| if i + 1 < d { f64::NAN } else { fast[i + 1 - d..=i].iter().sum::<f64>() / d as f64 }).collect();
    (fast, slow)
}

/// Momentum of one series per bar: (up, down) turns for MACD or line crosses for the Stochastic; state (bull, OB, OS), None while undefined or tied.
struct Mom { bull_rev: Vec<bool>, bear_rev: Vec<bool>, state: Vec<Option<(Option<bool>, bool, bool)>> }

fn momentum(h: &[f64], l: &[f64], c: &[f64], n: usize, d: usize, ob: f64, os: f64, macd: bool) -> Mom {
    let k = c.len();
    let (mut bull_rev, mut bear_rev, mut state) = (vec![false; k], vec![false; k], vec![None; k]);
    if macd {
        // pp.49-50: the histogram (12, 26, 9) is the momentum; a turn of its bar is the reversal; it has no OB / OS zones.
        let (a, b) = (super::jb624::ema(c, 12), super::jb624::ema(c, 26));
        let line: Vec<f64> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
        let sig = super::jb624::ema(&line, 9);
        let hist: Vec<f64> = line.iter().zip(&sig).map(|(a, b)| a - b).collect();
        for t in 2..k {
            let (x, y, z) = (hist[t - 2], hist[t - 1], hist[t]);
            if !(x.is_finite() && y.is_finite() && z.is_finite()) { continue; }
            bull_rev[t] = z > y + EPS && y <= x + EPS;
            bear_rev[t] = z < y - EPS && y >= x - EPS;
            state[t] = Some(((z - y).abs() > EPS).then_some(z > y)).map(|bull| (bull, false, false));
        }
    } else {
        let (fast, slow) = stoch(h, l, c, n, d);
        for t in 0..k {
            if !(fast[t].is_finite() && slow[t].is_finite()) { continue; }
            let bull = ((fast[t] - slow[t]).abs() > EPS).then_some(fast[t] > slow[t]); // None = tie
            state[t] = Some((bull, fast[t] >= ob && slow[t] >= ob, fast[t] <= os && slow[t] <= os));
            if t > 0 && fast[t - 1].is_finite() && slow[t - 1].is_finite() {
                bull_rev[t] = fast[t] > slow[t] + EPS && fast[t - 1] <= slow[t - 1] + EPS;
                bear_rev[t] = fast[t] < slow[t] - EPS && fast[t - 1] >= slow[t - 1] - EPS;
            }
        }
    }
    Mom { bull_rev, bear_rev, state }
}

/// The strategy on one bar series. `higher`: per higher time frame, a non-decreasing group number for every bar (the value used is that of the last completed group).
/// `flat`: bars that close the position and drop the order (day trade). Returns trades in bar indices.
fn core(id: &str, o: &[f64], h: &[f64], l: &[f64], c: &[f64], higher: &[Vec<usize>], flat: &[bool], from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, d, ob, os) = (g("n").round() as usize, g("d").round() as usize, g("ob"), g("os"));
    let (macd, swing_entry, need) = (g("mom") > 0.5, g("entry") > 0.5, if g("trail") > 0.5 { 1 } else { 2 });
    let tk = g("tick_bp") / 10_000.0;
    let low = momentum(h, l, c, n, d, ob, os, macd);
    let up: Vec<Mom> = higher.iter().map(|g| {
        let (mut uh, mut ul, mut uc): (Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![]);
        for i in 0..c.len() {
            if i == 0 || g[i] != g[i - 1] { uh.push(h[i]); ul.push(l[i]); uc.push(c[i]); } else { let k = uh.len() - 1; uh[k] = uh[k].max(h[i]); ul[k] = ul[k].min(l[i]); uc[k] = c[i]; }
        }
        momentum(&uh, &ul, &uc, n, d, ob, os, macd)
    }).collect();
    let max = |a: usize, b: usize| h[a..=b].iter().cloned().fold(f64::MIN, f64::max);
    let min = |a: usize, b: usize| l[a..=b].iter().cloned().fold(f64::MAX, f64::min);
    let mut b = Book::new();
    let mut pending: Option<(f64, usize)> = None; // direction, reversal bar
    let mut pos: Option<(f64, usize, f64, u32, f64, bool)> = None; // direction, entry bar, stop, reversals against, 61.8 % level, reached
    // bar of the last reversal each way, and the last opposite reversal before it (start of the move now being retraced)
    let (mut last_bull, mut last_bear): (Option<(usize, Option<usize>)>, Option<(usize, Option<usize>)>) = (None, None);
    for t in 1..=to {
        // orders and stops on bar t
        if let Some((dir, ei, stop, cnt, lv, hit618)) = pos {
            let trailing = cnt >= need || hit618;
            let mut stop = stop;
            if trailing { stop = if dir > 0.0 { stop.max(l[t - 1] * (1.0 - tk)) } else { stop.min(h[t - 1] * (1.0 + tk)) }; }
            pos = Some((dir, ei, stop, cnt, lv, hit618));
            if t > ei {
                let hit = if dir > 0.0 { if o[t] <= stop { Some(o[t]) } else if l[t] <= stop { Some(stop) } else { None } }
                          else if o[t] >= stop { Some(o[t]) } else if h[t] >= stop { Some(stop) } else { None };
                if let Some(px) = hit { b.exit(t, px, if trailing { "trailing stop" } else { "stop" }); pos = None; }
            }
        } else if let Some((dir, rev)) = pending {
            let other = if dir > 0.0 { last_bear } else { last_bull };
            let sw = other.map_or(rev, |v| v.0);
            let level = match (swing_entry, dir > 0.0) {
                (false, true) => h[t - 1] * (1.0 + tk), (false, false) => l[t - 1] * (1.0 - tk),
                (true, true) => max(sw, rev) * (1.0 + tk), (true, false) => min(sw, rev) * (1.0 - tk),
            };
            let fill = if dir > 0.0 { if o[t] >= level { Some(o[t]) } else if h[t] >= level { Some(level) } else { None } }
                       else if o[t] <= level { Some(o[t]) } else if l[t] <= level { Some(level) } else { None };
            if let Some(px) = fill {
                let (lo, hi) = (min(sw, t - 1), max(sw, t - 1));
                let stop = if dir > 0.0 { lo * (1.0 - tk) } else { hi * (1.0 + tk) };
                // pp.179, 187: the 61.8 % retracement of the move that ran into this swing
                let lv = match other.and_then(|v| v.1.map(|a| (a, v.0))) {
                    Some((a, z)) if dir > 0.0 => lo + 0.618 * (max(a, z) - lo),
                    Some((a, z)) => hi - 0.618 * (hi - min(a, z)),
                    None => f64::NAN,
                };
                b.enter(dir, t, px, "buy-stop");
                pos = Some((dir, t, stop, 0, lv, false));
                pending = None;
            }
        }
        // signals at the close of bar t
        let (bull_rev, bear_rev) = (low.bull_rev[t], low.bear_rev[t]);
        if bull_rev { last_bull = Some((t, last_bear.map(|v| v.0))); }
        if bear_rev { last_bear = Some((t, last_bull.map(|v| v.0))); }
        if let Some((dir, ei, stop, cnt, lv, hit618)) = pos {
            if t >= ei {
                let against = (dir > 0.0 && bear_rev) || (dir < 0.0 && bull_rev);
                let reached = hit618 || if dir > 0.0 { h[t] >= lv } else { l[t] <= lv };
                pos = Some((dir, ei, stop, cnt + against as u32, lv, reached));
            }
        }
        let (d_ob, d_os) = low.state[t].map_or((false, false), |s| (s.1, s.2));
        if let Some((dir, _)) = pending { if (dir > 0.0 && (bear_rev || d_ob)) || (dir < 0.0 && (bull_rev || d_os)) { pending = None; } }
        if flat[t] {
            if pos.is_some() { b.exit(t, c[t], "square-off"); pos = None; }
            pending = None;
        } else if pos.is_none() && t >= from && (bull_rev || bear_rev) {
            // every higher time frame must allow the direction
            let allows = |buy: bool| up.iter().zip(higher).all(|(m, g)| {
                g[t] >= 1 && m.state[g[t] - 1].and_then(|s| Some((s.0?, s.1, s.2))).is_some_and(|(wbull, w_ob, w_os)| if buy { (wbull && !w_ob && !d_ob) || (!wbull && w_os) } else { (!wbull && !w_os && !d_os) || (wbull && w_ob) })
            });
            if bull_rev && allows(true) { pending = Some((1.0, t)); }
            if bear_rev && allows(false) { pending = Some((-1.0, t)); }
        }
    }
    b.done(to, c[to])
}

/// Option tf=1 (pp.171-172): 5-minute bars, the 60-minute and 15-minute momentum both allow the trade, flat at the day's last bar.
fn intraday(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let (mut o, mut h, mut l, mut c): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![], vec![]);
    let (mut day_of, mut g60, mut g15): (Vec<usize>, Vec<usize>, Vec<usize>) = (vec![], vec![], vec![]);
    let (mut n60, mut n15) = (0usize, 0usize);
    let mut start = None;
    for i in from.saturating_sub(30)..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let mut key = None;
        for q in &m {
            let s = (q.m - m[0].m) / 5;
            if key == Some(s) {
                let k = c.len() - 1; h[k] = h[k].max(q.h); l[k] = l[k].min(q.l); c[k] = q.c;
                continue;
            }
            if key.is_none_or(|a| a / 12 != s / 12) { n60 += 1; }
            if key.is_none_or(|a| a / 3 != s / 3) { n15 += 1; }
            key = Some(s);
            o.push(q.o); h.push(q.h); l.push(q.l); c.push(q.c); day_of.push(i); g60.push(n60 - 1); g15.push(n15 - 1);
            if start.is_none() && i >= from { start = Some(c.len() - 1); }
        }
    }
    let Some(start) = start else { return vec![] };
    let n = c.len();
    let flat: Vec<bool> = (0..n).map(|t| t + 1 == n || day_of[t + 1] != day_of[t]).collect();
    core(id, &o, &h, &l, &c, &[g60, g15], &flat, start, n - 1, p).into_iter()
        .map(|t| crate::intraday::day_trade(t.dir, day_of[t.legs[0].i], t.legs[0].px, day_of[t.exit_i], t.exit_px, &t.reason, "stop", false))
        .collect()
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    if super::jb624::getp(id, p, "tf") > 0.5 { return Some(intraday(id, x, from, to, p)); }
    // weekly bars (Monday-based weeks) and the index of each day's week
    let wk: Vec<i64> = x.r.iter().map(|r| (super::ftm::days(&r.date) + 3).div_euclid(7)).collect();
    let mut wof = vec![0usize; x.c.len()];
    for i in 1..x.c.len() { wof[i] = wof[i - 1] + (wk[i] != wk[i - 1]) as usize; }
    Some(core(id, &x.o, &x.h, &x.l, &x.c, &[wof], &vec![false; x.c.len()], from, to, p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(n: usize) -> Vec<Row> {
        (0..n).map(|i| { let f = i as f64; let c = 100.0 + 12.0 * (f / 9.0).sin() + 5.0 * (f / 3.1).cos() + 0.05 * f;
            let d = 18262 + i as i64 + 2 * (i as i64 / 5); // 2020-01-01 + weekdays only
            let (y, m, dd) = civil(d);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{dd:02}"), open: c - 0.7 * (f / 2.3).sin(), high: c + 1.4, low: c - 1.2, close: c, volume: None } }).collect()
    }
    fn civil(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (if m <= 2 { y + 1 } else { y }, m, d) }
    #[test]
    fn the_card_is_live_and_trades_both_ways_on_a_synthetic_series() {
        assert!(matches!(catalogue()[0].status, Status::Live));
        let r = rows(900);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("other", &x, 0, 899, &Params::new()).is_none());
        let t = run(ID, &x, 0, 899, &Params::new()).unwrap();
        assert!(t.len() > 5, "{}", t.len());
        // the mirrored series (price -> 400 - price, highs and lows swapped) trades the short side the same way
        let m: Vec<Row> = r.iter().map(|z| Row { open: 400.0 - z.open, high: 400.0 - z.low, low: 400.0 - z.high, close: 400.0 - z.close, ..z.clone() }).collect();
        let xm = Ctx::new(&m, &m, &[]);
        let tm = run(ID, &xm, 0, 899, &Params::new()).unwrap();
        assert_eq!(tm.len(), t.len());
        assert!(tm.iter().zip(&t).all(|(a, b)| a.dir == -b.dir && a.legs[0].i == b.legs[0].i && a.exit_i == b.exit_i), "mirror");
        assert!(t.iter().any(|z| z.dir < 0.0) && tm.iter().any(|z| z.dir > 0.0));
        for k in ["mom", "entry", "trail"] {
            let mut p = Params::new();
            p.insert(k.into(), 1.0);
            assert!(!run(ID, &x, 0, 899, &p).unwrap().is_empty(), "{k}");
        }
        // one position at a time, entries in order, every exit after its entry
        for w in t.windows(2) { assert!(w[0].exit_i <= w[1].legs[0].i); }
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
    }
    #[test]
    fn stochastic_lines_are_bounded() {
        let r = rows(60);
        let x = Ctx::new(&r, &r, &[]);
        let (f, s) = stoch(&x.h, &x.l, &x.c, 14, 3);
        assert!(f[12].is_nan() && f[13].is_finite() && s[15].is_finite() && f.iter().filter(|v| v.is_finite()).all(|v| (0.0..=100.0).contains(v)));
    }
    /// DTFMS_CSV=<us_data.csv style file> DTFMS_T=<ticker> DTFMS_DUMP=<out>: both-way trades of the card on one ticker, for authors/catalog-1214/k4/dtfms_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("DTFMS_CSV"), std::env::var("DTFMS_T"), std::env::var("DTFMS_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|n=8", "n=8"), ("|tick_bp=0", "tick_bp=0")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.reason, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}

// Instrument admission: Miner, High Probability Trading Strategies ch.2 / 6 / 7 (lane K4, 17 Dec 2026): a weekly / daily rule on stocks, ETFs and indices, US and India, as a declared application.
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Miner's worked examples are on gold, the S&P e-mini and EUR/USD; the rule runs on stocks, ETFs and indices (weekly and daily bars), US and India, as a declared application.",
    basis: "Miner, High Probability Trading Strategies pp.28-30, 43-46, 155-159, 179, 187; independent check authors/catalog-1214/k4/dtfms_ref.py",
};
