//! 'The Outsider Method' (X-Trader, 1 page; research share Trading Knowledge III/!PDFs/The Outsider Method.pdf). Book id `outsider`.
//! 15-minute 9-period EMA pattern rule written for GBP/USD, run here on real 1-minute bars aggregated to 15 minutes. Lane K4 (24 Nov 2026, R4 #397 I584).
//! Independent pandas reference: authors/code-1123/ref/outsider_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{fill_px, touched, Bar1, Level};
use crate::intraday_ep::Fill;

pub const BOOK: &str = "outsider";
const BAR: u16 = 15;

const NOTE: &str = "[Declared readings] The Outsider Method (X-Trader), the whole page. A 9-period EMA on a 15-minute chart. Pattern candle: body and shadows do not touch the EMA (bullish: the low is above the EMA; bearish: the high is below it), and it closes above the previous candle's high (bullish) or below the previous candle's low (bearish). Entry at the open of the next candle. Stop at the pattern candle's low (bullish) / high (bearish); target = entry +/- n x the pattern candle's body (n = 2, 'a good starting point'); once the profit reaches 20 points the stop moves to breakeven. Unstated card-specific choices (4, each one choice, #400; audit count 5, item 5 moved to engine defaults per #404, the EMA seed part of item 2 likewise): (1) the 15-minute bars are measured from the session open; (2) the 9-period EMA runs inside the session and restarts each session (no overnight carry); (3) a trade still open at the session end closes at the last close (the page names no other exit); (4) the 'at least 1 pip from the EMA' is only 'ideally' on the page and is not applied. Honest total: 4 card-specific choices. Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): the '20 points' of the GBP/USD page are scaled to 0.15% of the entry price for the breakeven trigger (point-to-percent scaling); a signal while a trade is open is ignored (one position with its stop and target live, as printed); a minute touching two live levels uses the level nearer its open (the lane's minute-path convention); the EMA is seeded with the first bar's close (standard indicator seed); stop, target and breakeven trigger are live from the entry minute on (the entry is at its open); the breakeven stop is live from the moment of the trigger: in the trigger minute the target, and the stop now at the entry, still fill when they lie farther from the open than the trigger level, and the stop also fills when that minute reaches the old stop beyond the trigger or closes at or beyond the entry; no costs. Results depend on the unknown order of prices inside one minute in SPY 9.53%, NIFTY 50 6.37%, NIFTYBANK 8.66% and SPX 5.27% of trades (data to 2026-12-24).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "outsider_ema9", name: "The Outsider Method: 15-minute candle clear of the 9 EMA that closes beyond the previous extreme, 2 x body target", group: "X-Trader · The Outsider Method", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"Place a 9-period EMA on a 15 minutes GBP/USD chart ... Body and shadows can't touch the EMA ... Close should be above the previous high (bullish case) or below the previous low (bearish case)\"",
            "E|\"Bullish case: long at the opening of the next candle. Bearish case: short at the opening of the next candle.\"",
            "X|\"Stop loss is set at the low (bullish case) or high (bearish case) of the candle pattern ... Profit target should be set to n times the size of the pattern candle body ... n = 2 ... If we have a profit of 20 points or more, move your stop loss to breakeven\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != "outsider_ema9" { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Target = n x the pattern candle body (printed: n = 2 suggested)", 2., 1., 4., 0.5),
              p("be", "Move the stop to breakeven at this profit, % of the entry price (the printed 20 pips = 0.15%)", 0.15, 0.05, 0.5, 0.05)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "outsider_ema9").then_some(("outsider_ema9", "The Outsider Method", "15-minute 9 EMA pattern, 2 x body target"))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "outsider_ema9" { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (n, be) = (g("n", 2.), g("be", 0.15) / 100.);
    let mut out = Vec::new();
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let m0 = crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date); // grid from the session open (R4 #662)
        // 15-minute candles: (first minute index, o, h, l, c)
        let mut cs: Vec<(u16, usize, f64, f64, f64, f64)> = vec![]; // (candle number, first minute index, o, h, l, c): existing candles only
        for (ix, z) in b.iter().enumerate() {
            let k = z.m.saturating_sub(m0) / BAR;
            match cs.last_mut() { Some(c) if c.0 == k => { c.3 = c.3.max(z.h); c.4 = c.4.min(z.l); c.5 = z.c; } _ => cs.push((k, ix, z.o, z.h, z.l, z.c)) }
        }
        let mut ema = f64::NAN; let a = 2. / 10.;
        let mut pos: Option<(f64, f64, f64, f64, bool, usize)> = None; // dir, entry, stop, target, be done, from minute
        let mut ci = 0usize; // next candle whose signal is evaluated
        let mut ix = 0usize;
        while ix < b.len() {
            let m = b[ix];
            // evaluate the signal of candle ci when its last minute has just passed (we are at the first minute of candle ci+1)
            while ci + 1 < cs.len() && cs[ci + 1].1 == ix {
                let c = cs[ci];
                ema = if ema.is_nan() { c.5 } else { ema + a * (c.5 - ema) };
                if ci > 0 && pos.is_none() {
                    let pv = cs[ci - 1];
                    let bull = c.4 > ema && c.5 > pv.3; let bear = c.3 < ema && c.5 < pv.4;
                    if bull || bear {
                        let dir = if bull { 1.0 } else { -1.0 };
                        let entry = m.o; let body = (c.5 - c.2).abs();
                        let (stop, tgt) = if bull { (c.4, entry + n * body) } else { (c.3, entry - n * body) };
                        if (bull && stop < entry && tgt > entry) || (bear && stop > entry && tgt < entry) { pos = Some((dir, entry, stop, tgt, false, ix)); }
                    }
                }
                ci += 1;
            }
            if let Some((dir, entry, stop, tgt, bed, f)) = pos {
                // R4 #908: entry is at a minute's open, so that minute is tested too
                let mut cand: Vec<(u8, f64, bool)> = vec![(0, stop, dir < 0.), (1, tgt, dir > 0.)];
                if !bed { cand.push((2, entry * (1. + dir * be), dir > 0.)); }
                let mut hit: Vec<&(u8, f64, bool)> = cand.iter().filter(|c| touched(&m, Level { up: c.2, px: c.1 })).collect();
                hit.sort_by(|p1, p2| (p1.1 - m.o).abs().total_cmp(&(p2.1 - m.o).abs()));
                if let Some(c) = hit.first() {
                    let lv = Level { up: c.2, px: c.1 };
                    let fp = fill_px(&m, lv);
                    match c.0 {
                        2 => {
                            pos = Some((dir, entry, entry, tgt, true, f));
                            // R4 #897 order: the levels farther from the open than the trigger are still tested, the stop now at the entry
                            let d = |px: f64| (px - m.o).abs();
                            let beyond = |px: f64, up: bool| (touched(&m, Level { up, px }) && d(px) > d(c.1)).then(|| d(px));
                            let tp = beyond(tgt, dir > 0.);
                            let sl = beyond(entry, dir < 0.).or_else(|| beyond(stop, dir < 0.));
                            let next = match (sl, tp) {
                                (Some(s), Some(t)) if s < t => Some((entry, "breakeven stop")),
                                (_, Some(_)) => Some((fill_px(&m, Level { up: dir > 0., px: tgt }), "target")),
                                (Some(_), None) => Some((entry, "breakeven stop")),
                                // a close back at the entry: the price crossed it after the trigger
                                (None, None) => (dir * (m.c - entry) <= 0.).then_some((entry, "breakeven stop")),
                            };
                            if let Some((px, why)) = next {
                                let t = Trade { dir, legs: vec![Leg { i: j, px: entry, w: 1.0 }], exit_i: j, exit_px: px, reason: why.into(), entry_kind: "open", signal_i: j, open: false, exits: vec![] };
                                out.push(crate::intraday::filled(&x.r[j].ticker, t, (b[f].m, Fill::Open), (m.m, Fill::level(&m, px)))); pos = None;
                            }
                        }
                        k => { let t = Trade { dir, legs: vec![Leg { i: j, px: entry, w: 1.0 }], exit_i: j, exit_px: fp, reason: if k == 1 { "target".into() } else if bed { "breakeven stop".into() } else { "stop".into() }, entry_kind: "open", signal_i: j, open: false, exits: vec![] };
                            out.push(crate::intraday::filled(&x.r[j].ticker, t, (b[f].m, Fill::Open), (m.m, Fill::level(&m, fp)))); pos = None; }
                    }
                }
            }
            ix += 1;
        }
        if let Some((dir, entry, _, _, _, f)) = pos { let last = b[b.len() - 1];
            let t = Trade { dir, legs: vec![Leg { i: j, px: entry, w: 1.0 }], exit_i: j, exit_px: last.c, reason: "day end".into(), entry_kind: "open", signal_i: j, open: false, exits: vec![] };
            out.push(crate::intraday::filled(&x.r[j].ticker, t, (b[f].m, Fill::Open), (last.m, Fill::Close))); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use crate::books::jbcdt::k55_tests::{line, minutes, row};
    use crate::connors::{Ctx, Params};

    /// R4 #897: the minute that arms the breakeven stop also reaches the target (second day) or falls back through the entry (first day).
    #[test]
    fn breakeven_minute_still_exits() {
        let r = vec![row("2020-01-02", 100., 102., 99., 100.), row("2020-01-03", 100., 103., 99., 100.)];
        let mut x = Ctx::new(&r, &r, &[]);
        // two 15-minute candles (100, then a bullish one 100.6-101 above the EMA), entry 101 at minute 600, stop 100.6, target 101.8, trigger 101.1515
        let day = |last: String| vec![line(570, 100., 100.2, 99.9, 100.), line(585, 100.6, 101., 100.6, 101.), line(600, 101., 101.05, 101., 101.), last];
        x.minutes = Some(minutes("outs", &[("2020-01-02", day(line(601, 101.1, 101.2, 100.9, 100.95))), ("2020-01-03", day(line(601, 101.1, 102., 101.1, 101.9)))]));
        let t = super::run("outsider_ema9", &x, 0, 1, &Params::new()).unwrap();
        let v: Vec<(f64, &str)> = t.iter().map(|z| (z.exit_px, z.reason.as_str())).collect();
        assert_eq!(v.iter().map(|z| z.1).collect::<Vec<_>>(), ["breakeven stop", "target"]);
        assert!((v[0].0 - 101.).abs() < 1e-9 && (v[1].0 - 101.8).abs() < 1e-9);
    }

    /// R4 #908: the entry is at the minute's open, so stop and target are live in that very minute.
    #[test]
    fn entry_minute_is_tested() {
        let r = vec![row("2020-01-02", 100., 102., 99., 100.), row("2020-01-03", 100., 103., 99., 100.)];
        let mut x = Ctx::new(&r, &r, &[]);
        let day = |first: String| vec![line(570, 100., 100.2, 99.9, 100.), line(585, 100.6, 101., 100.6, 101.), first, line(601, 101., 101., 101., 101.)];
        x.minutes = Some(minutes("oute", &[("2020-01-02", day(line(600, 101., 101.05, 100.5, 100.8))), ("2020-01-03", day(line(600, 101., 102., 101., 101.9)))]));
        let t = super::run("outsider_ema9", &x, 0, 1, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|z| (z.exit_i, z.reason.as_str())).collect::<Vec<_>>(), [(0, "stop"), (1, "target")]);
        assert!((t[0].exit_px - 100.6).abs() < 1e-9 && (t[1].exit_px - 101.8).abs() < 1e-9);
    }
}
