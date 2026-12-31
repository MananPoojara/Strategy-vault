//! Mark Boucher & Larry Connors, "Market & Mutual Fund Timing Trading Course" (TradingMarkets.com online course,
//! Nov-Dec 1999; Introduction + Weeks 1-4 on the research drive). Book id "mmft". Library notes: library/mmft/.
//! Weeks 1-2 (CVR I-VI, CHADTP, TRIN Thrusts) are already in the vault from other Connors books (see the README);
//! this module holds the course's new material: Boucher's Week 3-4 timing models.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mmft";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, status, rules, notes, claim| StrategyDef {
        id, name, group: "Week 3-4 · Boucher timing models", session: 0, dir: "Long/Short", status,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim,
    };
    vec![
        d("mmft_nasdaq79", "Nasdaq 7.9% momentum model (Model #1)", Status::Live, &[
            "E|\"goes long the Nasdaq index whenever that index closes up 7.9% or more from a trough close value. Similarly, it simply goes short whenever the Nasdaq closes down 7.9% or more from a peak value close.\" (Week 3, Model #1)",
            "E|\"if we start the index at 100 we'll go long on the first close over 107.9 or go short on the first close below 92.1, whichever happens first.\"",
            "X|\"If we go short first, then we'll exit and reverse to a long trade on any close that is up 7.9% or more from the lowest close since we initiated our short position.\"",
            "X|\"If we go long first, then we'll exit and go short on any close that is down 7.9% or more from the highest close since we initiated our long position. It's a very simple stop-and-reverse system\"",
        ], "Always in the market after the first signal; trades at the signal day's close (the rule is on closes; the course gives no other fill) [Book silent: fill at the close]. \
The start value is the first close of the selected window (the course's \"start the index at 100\" example), so results depend on the start date like the book's. \
Book: Nasdaq Composite (OTC) 8/23/63-10/27/97, no costs stated. The vault has no Nasdaq Composite history; run it on NDX (1990-) / SPX / DJI, or NIFTY 50 for India (instrument swap only, 7.9% kept). \
The 7.9% is the midpoint of the 7.6%-8.2% range the course's own optimisation found (Week 3, Steps 2-3); param pct varies it (course range 4-12% in 0.1 steps).",
          claim("-", "61% of trades", "-", "-", "Nasdaq Composite 8/23/63-10/27/97: CAR 18.2%, max DD 22.4%, 91% profitable years (buy-and-hold 11.8%, 59.5%, 70%) - Week 3 Table 1")),
        d("mmft_bond_roc", "Dow Jones 20 Bond Index rate-of-change (Model #2)",
          Status::NeedsData("Dow Jones 20 Bond Index monthly closes (1943-) - not in the vault; no Indian equivalent named by the course"), &[
            "F|\"whenever bond prices (measured by the Dow Jones 20 Bond Index) are not eroding fairly rapidly (that is, either rising or dropping at less than 1.5% over the latest year), stocks tend to move up\" (Week 3, Table 2: ROC > -1.5% vs ROC <= -1.5%)",
            "F|\"-1.5% DJ20 bond index monthly close annual return system\" (Week 3, Table 3 text)",
        ], "Table 2 (1/29/43-12/31/97): ROC > -1.5%: 52% of days invested, 17.4% annual rate; ROC <= -1.5%: 40%, -0.3%. The course does not say which stock index Table 2 holds.", None),
        d("mmft_nasdaq79_bond", "Combination: 7.9% model + DJ20 bond ROC (Models #1 + #2)",
          Status::NeedsData("Dow Jones 20 Bond Index monthly closes (see mmft_bond_roc)"), &[
            "E|\"we're only going to buy the index when both systems would be long, and we're only going to short the Nasdaq index when both systems would be short. When the systems disagree, we're going to park in T-bill money market funds.\" (Week 3)",
        ], "Week 3 Table 3, 1/29/43-10/27/97: max DD 13.25%, CAR 17.28%, 94% profitable years, 75% profitable trades. The bond model has no 'short' state defined beyond ROC <= -1.5% (read as bearish).", None),
        StrategyDef { needs_series: &["TRIN", "NYSE_ADV", "NYSE_DECL"], ..d("mmft_three_oscillators", "Boucher's overbought-oversold oscillators with price reversal (McClellan and TRIN)", Status::Live, &[
            "F|McClellan Oscillator below -70 = oversold, above +70 = overbought; TRIN > 1.5 oversold, < 0.5 overbought (Week 2)",
            "E|\"If two of these oscillators become oversold while the S&P is in a decline and the S&P makes a low day within three days\" of them lining up, buy when the high of the low day is broken; after an opening gap above it, only when the first hour's high is broken. Short side mirrored.",
            "X|\"Take half profits as soon as any one of the above three oscillators registers an overbought against a long position\" (at that close); the rest on a trailing stop",
        ], "The third oscillator, the S&P put-call premium ratio, has no history here: signals that needed it are missing. Gap signals before the 1-minute history (no first-hour high) are skipped. Entry bar: the stop counts if touched after an open on the good side of it, or if the close is beyond it. [Unstated choices, count 3 (R4 #1105c)] (1) a low day = the lowest low of the last 5 bars; (2) the trailing stop (printed as \"trailing stops\") = the low day's low, then the lowest low of the last 3 bars, only upward; (3) one position at a time (the book's limit on repeat signals).",
          None) },
        d("mmft_tpts", "TradingMarkets Proprietary Timing System (TPTS)",
          Status::NotTestable("the four component models are not disclosed (\"its exact formula will not be revealed\", Week 4)"), &[
            "E|Buy when 2 or more of the 4 models are bullish; exit long at 1 or fewer; short at 0, cover when any becomes bullish; 150% long at 4 until 3 or fewer (Week 4)",
        ], "Week 4 Table 1, OTC index 1978-1999: average annual 34% vs 20.54%, compound 32%, max DD 10% after trade, 20.60% within a profitable trade.", None),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = |v| Some(("mmft_boucher", "Boucher timing models (Market & Mutual Fund Timing)", v));
    match id {
        "mmft_nasdaq79" => f("7.9% momentum stop-and-reverse"),
        "mmft_bond_roc" => f("DJ20 bond ROC · needs data"),
        "mmft_nasdaq79_bond" => f("7.9% + bond combination · needs data"),
        "mmft_three_oscillators" => f("Oscillators with price reversal"),
        "mmft_tpts" => f("TPTS · not disclosed"),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == "mmft_three_oscillators" {
        let p = |key, label, def| ParamDef { key, label, def, min: 2.0, max: 20.0, step: 1.0 };
        return Some(vec![p("low", "Bars for a low (high) day", 5.0), p("trail", "Bars for the trailing stop", 3.0)]);
    }
    (id == "mmft_nasdaq79").then(|| vec![ParamDef { key: "pct", label: "Reversal % from the trough / peak close", def: 7.9, min: 4.0, max: 12.0, step: 0.1 }])
}

/// Stop-and-reverse on closes: long after a close >= trough x (1 + pct), short after a close <= peak x (1 - pct).
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == "mmft_three_oscillators" { return Some(oscillators(x, from, to.min(x.c.len() - 1), p)); }
    if id != "mmft_nasdaq79" { return None; }
    let k = p.get("pct").copied().unwrap_or(7.9) / 100.0;
    let c = &x.c;
    let to = to.min(c.len() - 1);
    let mut out: Vec<Trade> = vec![];
    let (mut dir, mut ext) = (0.0, c[from]); // flat: ext = the start value
    let open = |dir: f64, i: usize| Trade { dir, legs: vec![Leg { i, px: c[i], w: 1.0 }], exit_i: i, exit_px: f64::NAN,
        reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] };
    for i in from + 1..=to {
        let flip = if dir > 0.0 { c[i] <= ext * (1.0 - k) } else if dir < 0.0 { c[i] >= ext * (1.0 + k) } else { false };
        let start = if dir == 0.0 { if c[i] >= ext * (1.0 + k) { 1.0 } else if c[i] <= ext * (1.0 - k) { -1.0 } else { 0.0 } } else { 0.0 };
        if flip {
            let t = out.last_mut().unwrap();
            (t.exit_i, t.exit_px, t.signal_i) = (i, c[i], i);
            t.reason = format!("Close {}% from the {} close: stop and reverse", k * 100.0, if dir > 0.0 { "highest" } else { "lowest" });
            dir = -dir;
        } else if start != 0.0 {
            dir = start;
        } else {
            if dir > 0.0 { ext = ext.max(c[i]) } else if dir < 0.0 { ext = ext.min(c[i]) }
            continue;
        }
        out.push(open(dir, i));
        ext = c[i];
    }
    if let Some(t) = out.last_mut().filter(|t| t.exit_px.is_nan()) {
        (t.exit_i, t.exit_px, t.reason, t.signal_i, t.open) = (to, c[to], "open".into(), to, true);
    }
    Some(out)
}

/// McClellan oscillator (19-day minus 39-day exponential average of NYSE advances - declines); NaN until 39 counts.
fn mcclellan(adv: &[f64], dec: &[f64]) -> Vec<f64> {
    let (mut a, mut b, mut seen) = (0.0, 0.0, 0usize);
    adv.iter().zip(dec).map(|(u, d)| {
        let v = u - d;
        if !v.is_finite() { return f64::NAN; }
        a += 0.1 * (v - a);
        b += 0.05 * (v - b);
        seen += 1;
        if seen < 39 { f64::NAN } else { a - b }
    }).collect()
}

fn oscillators(x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let (Some(trin), Some(adv), Some(dec)) = (x.series("TRIN"), x.series("NYSE_ADV"), x.series("NYSE_DECL")) else { return vec![] };
    let get = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.0) as usize;
    let (n_low, n_trail) = (get("low", 5.0), get("trail", 3.0));
    let (first_h, first_l) = (x.series("OPEN60_HIGH"), x.series("OPEN60_LOW"));
    let m = mcclellan(adv, dec);
    let tick = x.market_tick();
    let neg = |v: &[f64]| v.iter().map(|z| -z).collect::<Vec<_>>();
    // the short side runs on negated prices with the oscillator tests swapped
    let (no, nh, nl, nc) = (neg(&x.o), neg(&x.l), neg(&x.h), neg(&x.c));
    let mut ps = vec![];
    for dir in [1.0, -1.0] {
        let (o, h, l, c): (&[f64], &[f64], &[f64], &[f64]) = if dir > 0.0 { (&x.o, &x.h, &x.l, &x.c) } else { (&no, &nh, &nl, &nc) };
        let first = if dir > 0.0 { first_h.map(|v| v.to_vec()) } else { first_l.map(neg) };
        let (stretched, against): (Vec<[bool; 2]>, Vec<bool>) = (0..=to).map(|i| {
            let (low, high) = ([m[i] < -70.0, trin[i] > 1.5], [m[i] > 70.0, trin[i] < 0.5]);
            let (own, other) = if dir > 0.0 { (low, high) } else { (high, low) };
            (own, other[0] || other[1])
        }).unzip();
        let lined = |k: usize| (0..2).all(|z| (k.saturating_sub(2)..=k).any(|j| stretched[j][z]));
        let mut low_day: Option<usize> = None;
        let mut signal: Option<usize> = None; // last bar with both lined up
        let mut pos: Option<(usize, f64, f64, bool)> = None; // (entry bar, fill, stop, half already out)
        let push = |ps: &mut Vec<super::atm03::Pos>, i: usize, px: f64, w: f64, xi: usize, xpx: f64, why: &str, open: bool|
            ps.push(super::atm03::Pos { dir, i, px: dir * px, w, xi, xpx: dir * xpx, why: why.into(), open });
        for i in 1..=to {
            if let Some((e, px, stop, half)) = pos {
                if l[i] <= stop {
                    push(&mut ps, e, px, if half { 0.5 } else { 1.0 }, i, stop.min(o[i]), "trailing stop", false);
                    pos = None;
                }
            } else if let Some(d) = low_day.filter(|_| i >= from) {
                let level = h[d] + x.dollars(d, tick);
                let fill = if o[i] <= level { (h[i] >= level).then_some(level) } else {
                    // opened above the level: only a break of the first hour's high counts
                    first.as_ref().map(|v| v[i] + x.dollars(i, tick)).filter(|lv| h[i] >= *lv)
                };
                if let Some(px) = fill {
                    let stop = l[d] - x.dollars(d, tick);
                    if if o[i] <= stop { c[i] <= stop } else { l[i] <= stop } { push(&mut ps, i, px, 1.0, i, stop, "stop", false); }
                    else { pos = Some((i, px, stop, false)); }
                    low_day = None;
                }
            }
            // at the close
            if let Some((e, px, stop, mut half)) = pos {
                if !half && against[i] { push(&mut ps, e, px, 0.5, i, c[i], "half out: oscillator stretched the other way", false); half = true; }
                let trail = l[i.saturating_sub(n_trail - 1)..=i].iter().copied().fold(f64::MAX, f64::min) - x.dollars(i, tick);
                pos = Some((e, px, stop.max(trail), half));
            }
            if lined(i) { signal = Some(i); }
            let newest = l[i] <= l[i.saturating_sub(n_low - 1)..=i].iter().copied().fold(f64::MAX, f64::min);
            // a low day counts when the line-up is within three days of it; a newer low day replaces it
            if newest { low_day = None; }
            let candidate = (i.saturating_sub(3)..=i).rev().find(|&d| l[d] <= l[d.saturating_sub(n_low - 1)..=i].iter().copied().fold(f64::MAX, f64::min));
            if let (Some(d), Some(s), None) = (candidate, signal, pos) {
                if s.abs_diff(d) <= 3 && (newest || lined(i)) { low_day = Some(d); }
            }
        }
        if let Some((e, px, _, half)) = pos { push(&mut ps, e, px, if half { 0.5 } else { 1.0 }, to, c[to], "open", true); }
    }
    super::atm03::fold(ps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn mcclellan_needs_39_counts_and_turns_negative() {
        let (adv, dec) = (vec![1000.0; 45], (0..45).map(|i| if i < 40 { 1000.0 } else { 1800.0 }).collect::<Vec<_>>());
        let m = mcclellan(&adv, &dec);
        assert!(m[37].is_nan() && m[38] == 0.0 && m[44] < -70.0, "{m:?}");
    }

    #[test]
    fn hand_checked_stop_and_reverse() {
        let cl = [100.0, 104.0, 108.0, 112.0, 103.0, 101.0, 109.5];
        let r: Vec<Row> = cl.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("d{i}"), open: c, high: c, low: c, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("mmft_nasdaq79", &x, 0, 6, &Params::new()).unwrap();
        // long at 108 (>= 107.9), peak 112, short at 103 (<= 112 x 0.921 = 103.152), trough 101, long at 109.5 (>= 108.979)
        let got: Vec<(f64, usize, usize, bool)> = t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i, t.open)).collect();
        assert_eq!(got, vec![(1.0, 2, 4, false), (-1.0, 4, 6, false), (1.0, 6, 6, true)]);
    }
}
