//! Colin Alexander, "The Streetsmart Guide to Timing the Stock Market" (research share copy D039296), Price Rule 6 "The Trend Continuation Rule", pdf p.144 (book Ch.14), with the reversal definitions of Ch.13 (pdf 130-131), the entry-bar stop of Ch.22 (pdf 214-224) and the higher-low trailing stop of Ch.23 (pdf 227-228, Table 23-1).
//! "Shorten the proving time to one bar when there is a single reversal bar in the direction of an established and unmistakable trend. A clear and unmistakable trend requires the 25- and 40-bar moving averages to confirm the direction on the monthly, weekly, and daily charts. ... The stop is just beyond the extremity of the price range of the entry bar" (pdf 144); a bar that closes in the top 25% of its range (Conditions for All Price Rules 1, pdf 138), buy right away on completion (condition 5).
//! Book id `csgts` (shared with the K4 OBV card in books/csgts.rs; this card is csgts_rule6 in books/csgts6.rs). Lane K5 (17 Dec 2026). Daily bars (weeks and months built from the daily rows). Independent reference authors/conv-1214/k5/csgts/csgts_ref.py (K7w harness).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "csgts"; // the same book as the OBV card of lane K4 (books/csgts.rs)
pub const ID: &str = "csgts_rule6";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule, book readings; unverified] Long: on the daily bar a single upside reversal bar that closes in the top 25% of its range (a closing price reversal: the low below the prior low and the close above the prior close; a key reversal is a special case; or a high/low reversal: the prior bar closed in the bottom 25% of its range and this bar in the top 25%), with the 25-bar and 40-bar simple moving averages of the close both pointing up on the daily, the weekly and the monthly charts. Entry at that close. Short: the mirror (a downside reversal bar closing in the bottom 25%, the averages pointing down). Initial stop at the entry bar's low (high for a short), from the next bar on. Trailing exit: the higher-low monthly stop (Table 23-1): the intramonth low of the month before the last upturn in the monthly close line, less 5%, sell at the close of the first month that closes below it (short: the lower-high mirror, plus 5%). 4 unstated choices (R4 #339), each a labelled reading: (1) the fill is the signal-bar close ('right away on completion'), not the next open; (2) 'pointing up' is the average now above its value one bar earlier, where the weekly and monthly averages include the week or month in progress at its latest close and are compared with the value at the last completed week or month; (3) 'just beyond the extremity' is the bar's low itself, the stop working when a later bar trades below it (a bar opening below fills at its open); (4) of the book's trailing stops the higher-low monthly stop is used, since the book says no single one applies all the time (pdf 227). One position at a time; a month is complete at the last trading day of the calendar month, and an open trade at the data end is marked at the last close. The checklist the book puts around its rules (pdf 252-261) is not coded; Rule 6 is the one price rule whose confirmation is written into the rule (pdf 144). IBM monthly buy August 1996 and sell July 1992 are the book's reported Rule 6 signals; no trade list or statistics are printed, so no result is reproduced.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Trend Continuation Rule (Price Rule 6): a single reversal bar closing in the top (bottom) 25% with the 25 and 40 bar averages confirming on the daily, weekly and monthly charts, stop at the bar extreme, higher-low monthly trailing stop", group: "Streetsmart Guide to Timing the Stock Market · Rule 6", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"A clear and unmistakable trend requires the 25- and 40-bar moving averages to confirm the direction on the monthly, weekly, and daily charts\" (pdf 144)",
            "E|\"Shorten the proving time to one bar when there is a single reversal bar in the direction of an established and unmistakable trend\" (pdf 144); the reversal bar closes in the top 25% of its range (pdf 138)",
            "X|\"The stop is just beyond the extremity of the price range of the entry bar\" (pdf 144); higher-low trailing stop: the intramonth low before the last upturn of the monthly closes less 5%, sell if a month closes below it (pdf 227-228)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Streetsmart Rule 6", "Trend continuation")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "trail", label: "Allowance below the intramonth low of the higher-low stop, % (printed 5)", def: 5., min: 1., max: 15., step: 0.5 }, crate::connors::fill_param()])
}

/// Days since 1970-01-01 of "YYYY-MM-DD" (civil calendar).
fn days(d: &str) -> Option<i64> {
    let (y, m, dd): (i64, i64, i64) = (d.get(0..4)?.parse().ok()?, d.get(5..7)?.parse().ok()?, d.get(8..10)?.parse().ok()?);
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400); let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + dd - 1; let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}
/// (current, previous) of the n-bar simple average where `done` are the closes of completed bars and `now` the close of the bar in progress.
fn sma2(done: &[f64], now: f64, n: usize) -> Option<(f64, f64)> {
    if done.len() < n { return None; }
    let prev = done[done.len() - n..].iter().sum::<f64>() / n as f64;
    let cur = (done[done.len() - (n - 1)..].iter().sum::<f64>() + now) / n as f64;
    Some((cur, prev))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    if !p.iter().all(|(k, v)| schema.iter().any(|d| d.key == k && v.is_finite() && *v >= d.min && *v <= d.max)) { return None; }
    let trail = p.get("trail").copied().unwrap_or(5.) / 100.;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let wk: Vec<i64> = x.r.iter().map(|r| days(&r.date).map_or(-1, |d| (d + 3).div_euclid(7))).collect();
    let mo: Vec<i64> = x.r.iter().map(|r| r.date.get(0..4).and_then(|y| y.parse::<i64>().ok()).zip(r.date.get(5..7).and_then(|m| m.parse::<i64>().ok())).map_or(-1, |(y, m)| y * 12 + m)).collect();
    let (mut wc, mut mcl, mut mlo, mut mhi): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![], vec![]);
    let (mut cur_lo, mut cur_hi) = (f64::MAX, f64::MIN);
    let mut out = vec![];
    let mut pos: Option<(Trade, f64, usize)> = None; // trade, stop, entry bar
    let close_fill = crate::connors::at_close(p);
    for i in 0..=to {
        if i > 0 && wk[i] != wk[i - 1] { wc.push(c[i - 1]); }
        cur_lo = cur_lo.min(l[i]); cur_hi = cur_hi.max(h[i]);
        let last_of_month = i + 1 < n && mo[i + 1] != mo[i];
        if last_of_month { mcl.push(c[i]); mlo.push(cur_lo); mhi.push(cur_hi); }
        // exits of an open position (from the bar after the entry bar)
        if let Some((t, stop, ei)) = pos.as_mut() {
            if i > *ei || (!close_fill && i == *ei) {
                let d = t.dir;
                let hit = if d > 0. { if l[i] < *stop { Some((o[i].min(*stop), "stop")) } else { None } } else if h[i] > *stop { Some((o[i].max(*stop), "stop")) } else { None };
                let mut ex = hit.map(|(px, w)| (px, w.to_string()));
                if ex.is_none() && last_of_month && mcl.len() >= 3 {
                    let cur = mcl.len() - 1;
                    let tp = (1..cur).rev().find(|&m| if d > 0. { mcl[m] < mcl[m - 1] && mcl[m + 1] > mcl[m] } else { mcl[m] > mcl[m - 1] && mcl[m + 1] < mcl[m] });
                    if let Some(m) = tp {
                        let lv = if d > 0. { mlo[m] * (1. - trail) } else { mhi[m] * (1. + trail) };
                        if (d > 0. && c[i] < lv) || (d < 0. && c[i] > lv) { ex = Some((c[i], "monthly higher-low stop".to_string())); }
                    }
                }
                if let Some((mut px, why)) = ex {
                    let mut xi = Some(i);
                    if !close_fill && why == "monthly higher-low stop" { xi = crate::connors::next_real(x, i, to); if let Some(j) = xi { px = o[j]; } }
                    if let Some(j) = xi { t.exit_i = j; t.exit_px = px; t.signal_i = i; t.reason = why; out.push(pos.take().unwrap().0); }
                }
            }
        }
        if last_of_month { cur_lo = f64::MAX; cur_hi = f64::MIN; }
        if pos.is_some() || i < from.max(1) || i >= to { continue; }
        let r = h[i] - l[i];
        if !(r > 0.) { continue; }
        let pos_in = (c[i] - l[i]) / r;
        let r1 = h[i - 1] - l[i - 1];
        let p1 = if r1 > 0. { (c[i - 1] - l[i - 1]) / r1 } else { 0.5 };
        let up_rev = pos_in >= 0.75 && ((l[i] < l[i - 1] && c[i] > c[i - 1]) || p1 <= 0.25);
        let dn_rev = pos_in <= 0.25 && ((h[i] > h[i - 1] && c[i] < c[i - 1]) || p1 >= 0.75);
        if !up_rev && !dn_rev { continue; }
        let mut ok = [true, true];
        for nn in [25usize, 40] {
            if i < nn { ok = [false, false]; break; }
            let dd = (c[i + 1 - nn..=i].iter().sum::<f64>() / nn as f64, c[i - nn..i].iter().sum::<f64>() / nn as f64);
            let w = sma2(&wc, c[i], nn);
            // completed months: months before the one in progress (a month ending today is the one in progress)
            let done_m: &[f64] = if last_of_month { &mcl[..mcl.len() - 1] } else { &mcl[..] };
            let m = sma2(done_m, c[i], nn);
            match (w, m) {
                (Some(w), Some(m)) => {
                    ok[0] &= dd.0 > dd.1 && w.0 > w.1 && m.0 > m.1;
                    ok[1] &= dd.0 < dd.1 && w.0 < w.1 && m.0 < m.1;
                }
                _ => { ok = [false, false]; }
            }
        }
        let d = if up_rev && ok[0] { 1. } else if dn_rev && ok[1] { -1. } else { continue };
        let stop = if d > 0. { l[i] } else { h[i] };
        let (e, px, kind) = if close_fill { (i, c[i], "close") } else { match crate::connors::next_real(x, i, to) { Some(j) => (j, o[j], "open"), None => continue } };
        let t = Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: e, exit_px: px, reason: String::new(), entry_kind: kind, signal_i: i, open: false, exits: vec![] };
        pos = Some((t, stop, e));
    }
    if let Some((mut t, ..)) = pos { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "csgts" && crate::books::csgts6::reviewed(def.id),
    label: "Alexander's Rule 6 is a US stock-timing rule (the book's examples are IBM and other US stocks on monthly, weekly and daily charts); runs on other indices, ETFs and stocks, US and India, are a declared application, not the author's test. The weekly and monthly charts are built from the same daily rows.",
    basis: "Colin Alexander, The Streetsmart Guide to Timing the Stock Market, Price Rule 6 (pdf 144) with the reversal definitions (pdf 130-131), the entry-bar stop (Ch.22) and the higher-low trailing stop (pdf 227-228): entry at the close of a single reversal bar closing in the top (bottom) 25% when the 25 and 40 bar averages point the same way on the daily, weekly and monthly charts.",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn days_and_params() {
        assert_eq!(days("1970-01-01"), Some(0));
        assert_eq!(days("2000-03-01"), Some(11017));
        assert_eq!((days("1970-01-05").unwrap() + 3).div_euclid(7), (days("1970-01-11").unwrap() + 3).div_euclid(7));
        assert_ne!((days("1970-01-11").unwrap() + 3).div_euclid(7), (days("1970-01-12").unwrap() + 3).div_euclid(7));
        assert_eq!(params(ID).unwrap()[0].def, 5.);
        assert!(params("x").is_none());
    }
    #[test]
    fn runs_on_a_rising_series() {
        let mut r = vec![];
        let mut d = 0i64;
        for k in 0..1400 {
            let base = 50. + k as f64 * 0.08 + 3. * (k as f64 / 9.).sin();
            let (y, m, dd) = { let z = d + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let yy = yoe + era * 400; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let dd = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (if m <= 2 { yy + 1 } else { yy }, m, dd) };
            r.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", y, m, dd), open: base - 0.1, high: base + 1.0, low: base - 1.0, close: base + if k % 3 == 0 { 0.9 } else { -0.2 }, volume: None });
            d += if k % 5 == 4 { 3 } else { 1 };
        }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty() && t.iter().all(|z| z.legs[0].i <= z.exit_i));
        assert!(run("csgts_x", &x, 0, 5, &Params::new()).is_none());
    }
}
