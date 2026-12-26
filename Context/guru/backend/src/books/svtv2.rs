//! Victor Sperandeo, "Trader Vic II: Principles of Professional Speculation" (Wiley, 1994).
//! Most trading rules in the book need chart judgement or lack an exit; only the 2B sell-stop rule (printed pp.76-78) is coded (K1, 19 Dec 2026, D037891).
//! The 200-day MA rule (p. 156) repeats svmws_200d_gordon and the 2B / 1-2-3 repeat svmws_2b / svmws_123 (noted, not re-listed
//! except where the wording adds a mechanical detail). Source: library/svtv2/.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "svtv2";
const ID_2B: &str = "svtv2_2b_stop";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID_2B,
    label: "The book shows the 2B rule on NASDAQ and futures charts (p.78); here the printed stop-order rule runs on daily bars of actual indices, ETFs and stocks (US and NSE), long and short as printed (R4 #340).",
    basis: "Victor Sperandeo, Trader Vic II pp.76-78; independent check authors/needs-data-1224/k1-973/svtv2b_cmp.py.",
};
const NOTE_2B: &str = "[8 counted unstated readings, one per item; more than four, so the card stays withheld (R4 #400, #403)] Page numbers are the pdf pages of the extracted file. (1) the previous high (low) = the highest high (lowest low) of the previous 20 days (the book: a short-term, intermediate or major swing, pdf p.76; n is a parameter); (2) 'in an uptrend' (downtrend) = the close before the penetration is above (below) its 50-day average; (3) 'immediately drop below' = within the next 2 days (the printed 1 to 2 days short-term window; 7 to 10 days is the intermediate one); (4) 'fail to carry through' = no close beyond the penetration extreme before the drop; (5) the sell stop fills at the previous high, or at the open if it gaps lower (buy stop above the previous low for the mirror); (6) the profit exit is not printed (only the buy stop at the 2B high, the highest high since the penetration day): the position is closed at the close of the 10th bar after entry (parameter); (7) the stop is tested from the bar after the entry bar, because the order of the entry and the stop inside the entry bar is unknown (R4 #175: the entry bar reaches the stop in 41.5 percent of the SPY and 44.4 percent of the QQQ trades). Long and short as printed. (8) while the sell (buy) stop order works, a new 2B setup is skipped, also after the order is cancelled or runs out; the next one is read from the close of that bar (R4 #973). The book shows one worked NASDAQ trade (sell 640, stop 644) and no result table.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, status, rules, notes| StrategyDef {
        id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false, needs_vix: false, needs_series: &[],
        book: BOOK, rules, notes, claim: None,
    };
    use Status::*;
    let g10 = "Ch. 10 The Technical Principles of Market Analysis Applied";
    vec![
        d("svtv2_2b_stop", "2B rule: sell on a stop below the previous high after a failed new high, buy stop at the 2B high", g10,
          NotTestable("Withheld (R4 #175, K1 19 Dec 2026): coded and checked, but on daily bars the entry bar itself reaches the buy stop at the 2B high in 41.5 percent of the SPY trades and 44.4 percent of the QQQ trades (limit 5 percent), so the order of the entry and the stop inside the bar cannot be known; it needs minute bars to sequence. Eight counted readings (R4 #400, more than four) are on the card."),
          &["E|\"In an uptrend, if prices penetrate the previous high, fail to carry through, and then immediately drop below the previous high, then the trend is apt to reverse\" (pdf p.76)",
            "E|\"the ideal way to capitalize on a 2B is to sell on a stop when prices break below the previous high\" (pdf p.77); the short-term 2B drops back within 1-2 days (pdf p.76); the mirror buys on a stop above the previous low",
            "X|\"After selling, you then put in a buy stop at the 2B high\" (pdf p.77); the worked NASDAQ example sells at 640 with the buy stop at 644 (pdf p.78)"],
          NOTE_2B),
        d("svtv2_line_breakout", "Trading a market that draws a line", g10,
          NotTestable("the trading range ('line') and 'heavy volume' are judged on the chart; stop only, no profit exit"),
          &["E|\"Draw horizontal lines corresponding to the highest and lowest points of the trading range\" (p. 151)",
            "E|\"If the market breaks out above the top horizontal line on heavy volume, buy the market with a sell stop at the point of the breakout\" (p. 151)"],
          "Not coded."),
        d("svtv2_four_day", "Four-day rule", g10,
          NotTestable("needs an 'intermediate move' top/bottom chosen after the fact; the only exit given is a stop at the low ('should never trade below the low of 10/9/92 for many months', p. 160)"),
          &["E|\"When the market has a reversal, in the form of a 4-day up or down sequence from a high or a low, after an intermediate move has taken place, the odds of the trend having changed is very high\" (p. 160)"],
          "Table 10.1 (DJIA 1926-1985): 25% of intermediate highs/lows immediately followed by a 4-day sequence, 41% within 6 days, 75% within 24 days, 10% none (p. 160). A frequency study, not a trade result. Not coded."),
        d("svtv2_four_day_corollary", "Four-day corollary", g10,
          NotTestable("'after a long move of intermediate proportions' is judgement; stop only ('use the high of the 5-day sequence as your stop', p. 162), no exit"),
          &["E|\"After a long move of intermediate proportions, when you have a 4day (or longer) sequence in the direction of the trend, the first day in the opposite direction often signifies the top or bottom\" (p. 161)"],
          "Not coded."),
        d("svtv2_gap_rule", "Gap rule", "Ch. 11 The Principles of Technical Analysis Applied",
          NotTestable("needs the hand-drawn trend line; no entry order or exit"),
          &["E|\"when you have a gap above or below a trend line, it indicates an important change ... The gap must break the trend line\" (p. 168)"], "Not coded."),
        d("svtv2_3day_hl", "High-low 3-day rule", "Ch. 11 The Principles of Technical Analysis Applied",
          NotTestable("entry needs 'a reversal' 'after a large move (subjective)' and a trend-line break (p. 169); 'the high or low of the third day' is not identified"),
          &["E|\"When a reversal occurs, to the extent that it goes above or below a three day high or low, you go long or short\" (p. 168)",
            "X|\"You use the high or low of the third day as your stop, and if that stop is hit, you then reverse your position\" (p. 168)"],
          "Book: lumber Jan-Jun 1993 'would have made $15,000 per contract' using it as a system (p. 194); he does not use it alone. Not coded."),
        d("svtv2_opening_range", "S&P futures opening-range day trade", "Ch. 13 A Professional Method of Day Trading",
          NotTestable("opening-range length undefined; half the position exits 1 point above the open, the other half has no exit; intraday futures"),
          &["E|\"if the market trades above the opening range today, you should buy with a stop one tick below the high of the range\" (p. 230)",
            "X|\"a key point to take a partial profit ... is one point (one 'handle') above the opening price ... you sell one-half your position\" (p. 231)"],
          "Not coded."),
        d("svtv2_life_expectancy", "Market life-expectancy profiles", "Ch. 9 The Technical Basis of Risk-Reward Analysis",
          NotTestable("a statistical description of Dow trend durations used for odds; no entry or exit"),
          &["F|Duration and extent percentiles of Dow primary/intermediate swings (Ch. 9)"], "Not coded."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id.starts_with("svtv2_") && catalogue().iter().any(|s| s.id == id) {
        return Some(("svtv2_rules", "Trader Vic II chart rules", "not testable"));
    }
    None
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID_2B).then(|| vec![p("n", "Days of the previous high (low)", 20., 5., 60., 5.), p("trend", "Days of the uptrend average", 50., 20., 200., 10.), p("win", "Days to drop back (printed 1-2; 7-10 intermediate)", 2., 1., 10., 1.), p("hold", "Profit exit: close of the nth bar after entry", 10., 2., 40., 2.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    use crate::connors::Leg;
    if id != ID_2B || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (n, tr, win, hold) = (g("n", 20.), g("trend", 50.), g("win", 2.), g("hold", 10.));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let sma = |t: usize| c[t + 1 - tr..=t].iter().sum::<f64>() / tr as f64;
    let mk = |d: f64, e: usize, px: f64, xi: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: e, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: e, open, exits: vec![] };
    let mut out = Vec::new();
    let mut t0 = from.max(n.max(tr) + 1);
    while t0 < to {
        // a 2B high: penetration of the previous n-day high in an uptrend (short), or of the previous low in a downtrend (long)
        let ph = h[t0 - n..t0].iter().cloned().fold(f64::MIN, f64::max);
        let pl = l[t0 - n..t0].iter().cloned().fold(f64::MAX, f64::min);
        let m = sma(t0 - 1);
        let side = if h[t0] > ph && c[t0 - 1] > m { -1. } else if l[t0] < pl && c[t0 - 1] < m { 1. } else { t0 += 1; continue };
        let lvl = if side < 0. { ph } else { pl };
        let (mut ext, mut found, mut end) = (if side < 0. { h[t0] } else { l[t0] }, None, t0 + win);
        for t in t0 + 1..=(t0 + win).min(to) {
            let hit = if side < 0. { l[t] < lvl } else { h[t] > lvl };
            if hit { found = Some((t, ext)); break; }
            // no carry through: a close beyond the penetration extreme cancels the setup
            if (side < 0. && c[t] > ext) || (side > 0. && c[t] < ext) { end = t; break; }
            if side < 0. { ext = ext.max(h[t]); } else { ext = ext.min(l[t]); }
        }
        // R4 #973: the older order holds; the next setup is read at the close of the bar on which it ends
        let Some((t, stop)) = found else { t0 = end.max(t0 + 1); continue };
        let px = if side < 0. { o[t].min(lvl) } else { o[t].max(lvl) };
        let last = (t + hold).min(to);
        let mut ex = None;
        for k in t + 1..=last {
            let sh = if side < 0. { h[k] >= stop } else { l[k] <= stop };
            if sh { ex = Some((k, if side < 0. { o[k].max(stop) } else { o[k].min(stop) }, "buy stop at the 2B high")); break; }
            if k == t + hold { ex = Some((k, c[k], "time exit")); break; }
        }
        match ex {
            Some((k, xp, why)) => { out.push(mk(side, t, px, k, xp, why, false)); t0 = k + 1; }
            None => { out.push(mk(side, t, px, to, c[to], "open", true)); break; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_b_trades_in_order_with_a_stop_above_the_short_entry() {
        let r = super::super::sctraub::tests::bars(1200);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID_2B, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10);
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        for z in &t {
            let e = z.legs[0].i;
            assert!(z.exit_i > e || z.open);
            // a short sells at or below the previous 20-day high, a long buys at or above the previous 20-day low
            if z.dir < 0. { assert!(z.legs[0].px <= x.h[e - 20..e].iter().cloned().fold(f64::MIN, f64::max) + 1e-9); }
            else { assert!(z.legs[0].px >= x.l[e - 20..e].iter().cloned().fold(f64::MAX, f64::min) - 1e-9); }
            if !z.open && z.reason == "buy stop at the 2B high" { assert!(if z.dir < 0. { z.exit_px >= z.legs[0].px } else { z.exit_px <= z.legs[0].px }); }
        }
        assert!(run("svtv2_x", &x, 0, 5, &Params::new()).is_none());
    }
    #[test]
    fn a_setup_that_appears_while_the_order_waits_is_not_traded_later() {
        let mut r = super::super::sctraub::tests::bars(70);
        for (i, b) in r.iter_mut().enumerate() {
            let c = if i < 60 { 100. + 0.01 * i as f64 } else { 102. };
            (b.open, b.high, b.low, b.close) = (c, c + 0.5, c - 0.5, c);
        }
        (r[60].open, r[60].high, r[60].low) = (101., 103., 101.);
        (r[61].high, r[61].low, r[61].close) = (104., 101.6, 102.5); // newer setup while the first order waits
        (r[62].high, r[62].low) = (103.5, 101.5);
        r[60].low = 101.2;
        let t = run(ID_2B, &Ctx::new(&r, &r, &[]), 0, 69, &Params::new()).unwrap();
        assert!(t.iter().all(|z| z.legs[0].i < 60), "{:?}", t.iter().map(|z| z.legs[0].i).collect::<Vec<_>>());
    }
}
