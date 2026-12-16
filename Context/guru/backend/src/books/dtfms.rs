//! Lane K4 (17 Dec 2026, D012204; lead order 02:16): Robert C. Miner, "High Probability Trading Strategies" (Wiley 2008), the Dual Time Frame Momentum Strategy (ch.2, printed pp.28-30, 43-46,
//! Tables 2.1 / 2.2) with the Chapter 6 trailing buy-stop / sell-stop entry (pp.155-159) and the short-term-unit exit (pp.179, 187). Book id `dtfms`. Weekly / daily, the book's position-trade pair
//! (p.163). HELD after REV-1217e (R4 #339/#380/#457/#485): the printed tick is coded, price-scaled, and the scaling is counted, giving five counted choices; code and reference kept, not published. Independent reference authors/catalog-1214/k4/dtfms_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::Book;

pub const BOOK: &str = "dtfms";
/// Two lines closer than this are equal (an exact tie such as fast = (a + b) / 2 would otherwise be decided by rounding).
const EPS: f64 = 1e-9;
const ID: &str = "dtfms_weekly_daily_stoch";

const NOTE: &str = "[HELD, 5 counted choices (R4 #339, REV-1217e): the four numbered below plus the price-relative tick scaling (R4 #380/#457, counted as in the other cards)] The book prints (ch.2): 'DTF Momentum Rule 1: Only trade in the direction of the larger time frame momentum trend unless the momentum position is overbought or oversold. DTF Momentum Rule 2: A trade execution may be made following a smaller time frame momentum reversal in the direction of the larger time frame momentum trend' (pp.28-29); the setup Table 2.2 for the Stochastic (OB 75, OS 25, both lines in the zone, a reversal = the fast line crossing the slow line, pp.32-34, 43-46, 61): higher time frame bull and not OB: long after a bullish reversal made below the OB zone; bull and OB: no new long, a short after a bearish reversal; bear and not OS: short after a bearish reversal made above the OS zone; bear and OS: no new short, a long after a bullish reversal. Entry (p.155): 'trail the buy-stop or sell-stop to enter the trade one tick above the high or below the low of the last completed bar. Place the initial protective stop one tick beyond the swing high or low made prior to entry'; the entry is cancelled when the smaller time frame momentum reverses back or reaches OB/OS before the fill (pp.157, 159). Exit (pp.179, 187): the trailing stop at the one-bar low (high) once the second momentum reversal against the trade has been made. Weekly / daily is the book's position-trade pair (p.163); the weekly value used on a day is that of the last completed week (no look-ahead). Counted choices: (1) the Stochastic settings (the book fits them per market): fast line = 14-bar raw %K, slow line = 3-bar simple average, on both time frames; (2) the swing low (high) = the lowest low (highest high) from the last opposite daily reversal to the bar before entry, no stop check on the entry bar; (3) the pattern, price and time confirmations (Elliott wave, Fibonacci price and time zones) are dropped, as the book allows the strategy to stand alone only in part (p.30 against p.25); (4) the 61.8 percent retracement branch of the short-term-unit exit is omitted (only the second-reversal trail is used). Counted choice (5), scaling (R4 #380/#457): the printed one tick is coded as one basis point of the level it offsets (about one cent on a 100 dollar stock; the parameter tick_bp, default 1), because the book's tick is a contract tick and a price-return series has none. Fills: a stop gapped through fills at the open. Price return, no costs, no position sizing (risk limits pp.174-177 not applied). Not coded: the long-term-unit exit (p.180) and the Chapter 8 trader case studies.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Miner dual time frame momentum: weekly and daily Stochastic setup, trailing buy-stop / sell-stop entry at the last bar's high / low, swing stop, trail after the second reversal", group: "Miner · Dual Time Frame Momentum Strategy",
        session: 0, dir: "Both", status: Status::NotTestable("Withheld (R4 #339 / #485): five counted choices (the Stochastic settings, the swing-stop definition, the dropped Elliott/Fibonacci confirmations, the omitted 61.8 percent exit branch, the one-tick price scaling); the code and the independent reference are kept, no result is published"),
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|weekly Stochastic position (bull or bear, OB / OS with both lines in the zone) and a daily Stochastic reversal made below OB (long) or above OS (short): Table 2.2 (p.61)",
            "E|\"trail the buy-stop or sell-stop to enter the trade one tick above the high or below the low of the last completed bar\"; \"Place the initial protective stop one tick beyond the swing high or low made prior to entry\" (p.155)",
            "X|trail the stop at the one-bar low (high) after the second daily momentum reversal against the trade (pp.179, 187)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Miner dual time frame momentum", "High Probability Trading Strategies")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let pd = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![pd("n", "Stochastic lookback (fitted per market in the book)", 14., 5., 40., 1.), pd("d", "Slow line smoothing", 3., 2., 10., 1.), pd("ob", "Overbought level (printed 75)", 75., 60., 95., 1.), pd("os", "Oversold level (printed 25)", 25., 5., 40., 1.), pd("tick_bp", "One tick as basis points of the level (printed: one tick)", 1., 0., 20., 0.5)])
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

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, d, ob, os) = (g("n").round() as usize, g("d").round() as usize, g("ob"), g("os"));
    let tk = g("tick_bp") / 10_000.0;
    let nn = x.c.len();
    let (fast, slow) = stoch(&x.h, &x.l, &x.c, n, d);
    // weekly bars (Monday-based weeks) and the index of each day's week
    let wk: Vec<i64> = x.r.iter().map(|r| (super::ftm::days(&r.date) + 3).div_euclid(7)).collect();
    let mut wof = vec![0usize; nn];
    let (mut wh, mut wl, mut wc): (Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![]);
    for i in 0..nn {
        if i == 0 || wk[i] != wk[i - 1] { wh.push(x.h[i]); wl.push(x.l[i]); wc.push(x.c[i]); } else { let k = wh.len() - 1; wh[k] = wh[k].max(x.h[i]); wl[k] = wl[k].min(x.l[i]); wc[k] = x.c[i]; }
        wof[i] = wh.len() - 1;
    }
    let (wf, ws) = stoch(&wh, &wl, &wc, n, d);
    let (zob, zos) = (|f: f64, s: f64| f >= ob && s >= ob, |f: f64, s: f64| f <= os && s <= os);
    let mut b = Book::new();
    let mut pending: Option<(f64, usize)> = None; // direction, reversal bar
    let mut pos: Option<(f64, usize, f64, u32)> = None; // direction, entry bar, stop, reversals against since entry
    let (mut last_bull, mut last_bear): (Option<usize>, Option<usize>) = (None, None);
    for t in 1..=to {
        // orders and stops on bar t
        if let Some((dir, ei, stop, cnt)) = pos {
            let mut stop = stop;
            if cnt >= 2 { stop = if dir > 0.0 { stop.max(x.l[t - 1] * (1.0 - tk)) } else { stop.min(x.h[t - 1] * (1.0 + tk)) }; }
            pos = Some((dir, ei, stop, cnt));
            if t > ei {
                let hit = if dir > 0.0 { if x.o[t] <= stop { Some(x.o[t]) } else if x.l[t] <= stop { Some(stop) } else { None } }
                          else if x.o[t] >= stop { Some(x.o[t]) } else if x.h[t] >= stop { Some(stop) } else { None };
                if let Some(px) = hit { b.exit(t, px, if cnt >= 2 { "trailing stop" } else { "stop" }); pos = None; }
            }
        } else if let Some((dir, rev)) = pending {
            let level = if dir > 0.0 { x.h[t - 1] * (1.0 + tk) } else { x.l[t - 1] * (1.0 - tk) };
            let fill = if dir > 0.0 { if x.o[t] >= level { Some(x.o[t]) } else if x.h[t] >= level { Some(level) } else { None } }
                       else if x.o[t] <= level { Some(x.o[t]) } else if x.l[t] <= level { Some(level) } else { None };
            if let Some(px) = fill {
                let sw = if dir > 0.0 { last_bear } else { last_bull }.unwrap_or(rev);
                let stop = if dir > 0.0 { x.l[sw..t].iter().cloned().fold(f64::MAX, f64::min) * (1.0 - tk) } else { x.h[sw..t].iter().cloned().fold(f64::MIN, f64::max) * (1.0 + tk) };
                b.enter(dir, t, px, "buy-stop");
                pos = Some((dir, t, stop, 0));
                pending = None;
            }
        }
        // signals at the close of bar t
        let ok = fast[t].is_finite() && slow[t].is_finite() && fast[t - 1].is_finite() && slow[t - 1].is_finite();
        let bull_rev = ok && fast[t] > slow[t] + EPS && fast[t - 1] <= slow[t - 1] + EPS;
        let bear_rev = ok && fast[t] < slow[t] - EPS && fast[t - 1] >= slow[t - 1] - EPS;
        if bull_rev { last_bull = Some(t); }
        if bear_rev { last_bear = Some(t); }
        if let Some((dir, ei, stop, cnt)) = pos { if t >= ei && ((dir > 0.0 && bear_rev) || (dir < 0.0 && bull_rev)) { pos = Some((dir, ei, stop, cnt + 1)); } }
        let (d_ob, d_os) = (ok && zob(fast[t], slow[t]), ok && zos(fast[t], slow[t]));
        if let Some((dir, _)) = pending { if (dir > 0.0 && (bear_rev || d_ob)) || (dir < 0.0 && (bull_rev || d_os)) { pending = None; } }
        if pos.is_none() && t >= from && wof[t] >= 1 && (bull_rev || bear_rev) {
            let w = wof[t] - 1;
            if wf[w].is_finite() && ws[w].is_finite() && (wf[w] - ws[w]).abs() > EPS {
                let (wbull, w_ob, w_os) = (wf[w] > ws[w], zob(wf[w], ws[w]), zos(wf[w], ws[w]));
                if bull_rev && ((wbull && !w_ob && !d_ob) || (!wbull && w_os)) { pending = Some((1.0, t)); }
                if bear_rev && ((!wbull && !w_os && !d_os) || (wbull && w_ob)) { pending = Some((-1.0, t)); }
            }
        }
    }
    Some(b.done(to, x.c[to]))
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
    fn the_card_is_held_and_still_trades_both_ways_on_a_synthetic_series() {
        assert!(matches!(catalogue()[0].status, Status::NotTestable(_)));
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
