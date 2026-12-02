//! Jeremy J. Burns, "The One Trading Secret That Could Make You Rich: Inside Days" (TradeCashSystem.com, 2009; research share
//! Trading Knowledge I/Jeremy J.Burns - ... Inside Days, a 25-page PDF read as text: authors/conv-1123/K1/q544/inside.txt). Book id `burnsid`.
//! A daily "Narrow Inside Bar" (NIB: lower high and higher low than the day before, range about half of it): next day a stop order one
//! cent beyond the NIB high (long) or low (short), stop at the other side of the NIB -/+ one cent, profit targets 1/2/3 x the NIB range
//! from the entry, out by Day 4 (the NIB is Day 1). Stocks only. Lane K1 (2 Dec 2026, Q544 part 3). Independent reference
//! authors/conv-1123/K1/q544/burnsid_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "burnsid";
const ID: &str = "burnsid_nib";

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices] The guide (25 pages, text read) is objective for the entry, stop, targets and time exit; the only soft rule is the setup size ('50% of the previous bar's range is ideal, 60% is ok, even 70% can work ... simply eyeing the ranges is sufficient', not a strict criterion). Source-spoken: an inside day has a lower high and a higher low than the previous day; entry = one penny above the NIB high (long) or below the NIB low (short), a DAY order on the next day; stop = the NIB low minus a penny (long) / high plus a penny (short), so the largest loss is the NIB range plus a penny; targets = entry plus (long) or minus (short) 1, 2 and 3 times the NIB range; the NIB is Day 1 and the trade is closed on Day 4, or at the close of Day 3; a gap through the entry price is not chased: the order stays and fills only if the price comes back to the entry price; after Target 1 the stop moves to the entry, after Target 2 to Target 1 (scale-out reading only). Choices: (1) the setup threshold is the range of the NIB at most 50% of the previous bar (the guide's 'ideal'; p.ratio 60 or 70 are its other two figures); (2) the guide's conservative player sells 100% at Target 1 (default, p.scale = 0); p.scale = 1 is its more aggressive player: half at Target 1, half of the rest (a quarter) at Target 2, the last quarter at Target 3, the stop to the entry after Target 1 and to Target 1 after Target 2, moved for the next bar; (3) within a bar the stop is tested before the targets, and if both orders would trigger on the same day the one nearer the open fills (a tie, to 4 decimals, goes long) and the other is cancelled; (4) the exit is the close of Day 4 (p.exitday = 3 gives the close of Day 3). The 'stop at the previous day's low / high' variation of the guide is p.stopalt = 1 (the bar before the NIB, no penny). Penny = 0.01 in the currency of the data (a declared adaptation for NSE stocks). The earnings-date filter, the 'fake out' reversal trades and any trade-by-eye judgement are not coded. Stocks only (US S&P 500 and NSE Nifty 50 baskets), India a declared adaptation.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Burns Inside Days: stop entry one cent beyond a narrow inside bar, stop at its other side, targets 1/2/3 x its range, out on Day 4", group: "Burns · Inside Days (NIB)", session: 0,
        dir: "Both", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Inside days have a 'lower high' and a 'higher low' than the previous day ... the range of the bar ... relatively narrower (approximately 50% of the range of at least the immediately preceding bar is recommended)\"",
            "E|\"Use one penny above the high of the NIB to enter a LONG position and one penny below the low of the NIB to enter a SHORT position\" (DAY orders); a gap through the entry price is not chased - the order waits for price to come back",
            "X|Stop: \"the low of the NIB minus one penny\" (long), \"the high of the NIB plus one penny\" (short); targets: \"take the NIB Range and subtract/add it to your entry prices\" for 1, 2 and 3 times; \"Exit your position on Day 4 or the close of trading on Day 3\" (the NIB is Day 1)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("burnsid_nib", "Burns inside days", "narrow inside bar breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("ratio", "Inside-day range at most this % of the previous bar's range (printed: 50 ideal, 60 ok, 70 can work)", 50., 30., 100., 10.), p("scale", "Exit: 0 all at Target 1 (conservative player), 1 half at T1, a quarter at T2, a quarter at T3 with the stop raised", 0., 0., 1., 1.), p("exitday", "Time exit at the close of Day 4 (printed) or Day 3 (printed alternative)", 4., 3., 4., 1.), p("stopalt", "Stop at the NIB extreme -/+ a penny (0, printed) or at the previous bar's low / high (1, printed variation)", 0., 0., 1., 1.)])
}

const PENNY: f64 = 0.01;

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let ratio = g("ratio", 50.) / 100.;
    let scale = g("scale", 0.) >= 0.5;
    let exitday = g("exitday", 4.).round() as usize;
    let stopalt = g("stopalt", 0.) >= 0.5;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out: Vec<Trade> = Vec::new();
    let mut i = from.max(1);
    while i + 1 <= to {
        let (pr, nib) = (h[i - 1] - l[i - 1], h[i] - l[i]);
        if !(h[i] < h[i - 1] && l[i] > l[i - 1] && nib > 0.0 && nib <= ratio * pr + 1e-12) { i += 1; continue; }
        let j = i + 1;
        let (lo_e, sh_e) = (h[i] + PENNY, l[i] - PENNY);
        // fills: a gap through the entry is not chased, the order waits for the price to come back
        let long_fill = if o[j] >= lo_e { l[j] <= lo_e } else { h[j] >= lo_e };
        let short_fill = if o[j] <= sh_e { h[j] >= sh_e } else { l[j] <= sh_e };
        let dir = match (long_fill, short_fill) {
            (false, false) => { i += 1; continue; }
            (true, false) => 1.0,
            (false, true) => -1.0,
            (true, true) => if ((o[j] - lo_e).abs() * 1e4).round() <= ((o[j] - sh_e).abs() * 1e4).round() { 1.0 } else { -1.0 },
        };
        let e = if dir > 0.0 { lo_e } else { sh_e };
        let mut stop = if stopalt { if dir > 0.0 { l[i - 1] } else { h[i - 1] } } else if dir > 0.0 { sh_e } else { lo_e };
        let tg = |k: f64| e + dir * k * nib;
        let last = i + exitday - 1;
        let mut got = 0usize; // targets taken (scale mode)
        let mut exits: Vec<(usize, f64, f64)> = Vec::new();
        let (mut xi, mut xp, mut why, mut closed) = (to, c[to], "open", false);
        let mut b = j;
        while b <= to {
            let mut rem = if scale { [1.0, 0.5, 0.25, 0.0][got] } else { 1.0 };
            // stop first
            let hit = if dir > 0.0 { l[b] <= stop } else { h[b] >= stop };
            if hit {
                let px = if b == j { stop } else if dir > 0.0 { o[b].min(stop) } else { o[b].max(stop) };
                if scale { exits.push((b, px, rem)); } xi = b; xp = px; why = "Stop"; closed = true; break;
            }
            // targets
            let mut full = false;
            let mut newstop = stop;
            let kmax = if scale { 3 } else { 1 };
            while got < kmax {
                let t = tg((got + 1) as f64);
                let reached = if dir > 0.0 { h[b] >= t } else { l[b] <= t };
                if !reached { break; }
                let px = if b > j { if dir > 0.0 { o[b].max(t) } else { o[b].min(t) } } else { t };
                if scale {
                    let frac = [0.5, 0.25, 0.25][got];
                    exits.push((b, px, frac)); rem -= frac;
                    if got == 0 { newstop = e; } else if got == 1 { newstop = tg(1.0); }
                }
                got += 1;
                if got == kmax { full = true; xi = b; xp = px; why = "Target"; break; }
            }
            if full { closed = true; break; }
            stop = newstop;
            if b >= last { if scale { exits.push((b, c[b], rem)); } xi = b; xp = c[b]; why = "Time"; closed = true; break; }
            b += 1;
        }
        if !closed { if scale { let rem = [1.0, 0.5, 0.25, 0.0][got]; exits.push((to, c[to], rem)); } }
        if scale { let tot: f64 = exits.iter().map(|z| z.2).sum(); if (tot - 1.0).abs() > 1e-9 { for z in exits.iter_mut() { z.2 /= tot; } } xp = exits.iter().map(|z| z.1 * z.2).sum::<f64>(); xi = exits.last().map(|z| z.0).unwrap_or(xi); }
        out.push(Trade { dir, legs: vec![Leg { i: j, px: e, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: i, open: !closed, exits: if scale { exits } else { vec![] } });
        if !closed { break; }
        i = xi.max(i + 1);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(d: &str, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: d.into(), open: o, high: h, low: l, close: c, volume: None } }
    #[test]
    fn burnsid_orders_are_sane() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        for s in [0.0, 1.0] {
            let mut p = Params::new(); p.insert("scale".into(), s);
            let t = run(ID, &x, 0, r.len() - 1, &p).unwrap();
            for z in &t { assert!(z.exit_i >= z.legs[0].i); }
            for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        }
    }
    #[test]
    fn printed_axp_example_levels() {
        // the guide's AXP inside day: high 44.57, low 43.71 (range .86) after a wide bar; long order 44.58, Target 1 = 45.44, Target 2 = 46.30
        let r = vec![row("2008-02-06", 45.0, 46.0, 43.2, 44.0), row("2008-02-07", 44.0, 44.57, 43.71, 44.2), row("2008-02-08", 44.3, 45.5, 44.1, 45.4), row("2008-02-11", 45.4, 46.4, 45.0, 46.3), row("2008-02-12", 46.3, 46.5, 45.9, 46.0)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 4, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i), (1.0, 2));
        assert!((t[0].legs[0].px - 44.58).abs() < 1e-9 && (t[0].exit_px - 45.44).abs() < 1e-9 && t[0].reason == "Target");
        let mut p = Params::new(); p.insert("scale".into(), 1.0);
        let t = run(ID, &x, 0, 4, &p).unwrap();
        // half at 45.44, a quarter at 46.30 (bar 3), the rest out at the Day-4 close (bar 4): 46.0
        assert_eq!(t[0].exit_i, 4);
        assert!((t[0].exit_px - (0.5 * 45.44 + 0.25 * 46.30 + 0.25 * 46.0)).abs() < 1e-9, "{}", t[0].exit_px);
    }
}
