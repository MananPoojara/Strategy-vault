//! John L. Person - pivot-point books. Book ids:
//!   `jpcppt` Candlestick and Pivot Point Trading Triggers (Wiley 2007; printed page = pdf page - 16): the three-period
//!            pivot-point moving average close rule (p.167-168) and the pivot / pivot-average crossover, COMAS (p.168-174).
//!   `jpfxc`  Forex Conquered (Wiley 2007): the same two rules (p.94-95); 15-minute forex pivot systems (Ch.8, held).
//!   `jpcgt`  A Complete Guide to Technical Trading Tactics (Wiley 2004): generic moving-average rules, P3T, tactics (held).
//! Reading: claude-continuation-20261020/authors/person/agents/. The Commodity Trader's Almanac (with Hirsch) is `hcta`.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const REVIEWED: &[&str] = &["jpcppt_ppma_close", "jpcppt_comas", "jpfxc_equal_opposite", "jpfxc_line_div", "jpfxc_fib_reject"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

macro_rules! note { ($s:expr) => { concat!($s, " [Declared conventions, not from the book; each card also lists its own honest count of unstated choices above] A run starts flat and the first cross opens the first trade; history before the window builds the averages; an open trade is marked at the window's last close; one unit, no commissions. Index, ETF and stock runs (US and India) on daily bars are a declared application: the book shows forex, futures and stocks on 5-minute to daily charts. Cash-index shorts are hypothetical.") }; }

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::*;
    let live = |id, name, group, book, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Live, needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes, claim: None };
    let held = |id, name, group, book, st, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: st, needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/person/agents).", claim: None };
    vec![
        live("jpcppt_ppma_close", "Close above / below the three-period pivot-point average: long or short, stop and reverse", "Ch.6 · Pivot point moving average (p.161-168)", "jpcppt",
            &["F|\"the pivot point calculation provides the mean (average) for the session's trading range, or high, low, and close: (H + L + C)/3\"; \"Market Direction = (Pivot + Pivot + Pivot)/3 ... a three-period pivot point moving average\" (p.161-162)",
              "E|\"Closing Price > M/A = Go long or exit shorts\"; \"Closing Price < M/A = Go short or exit longs\" (p.167)",
              "X|\"there is no need to wait for the value of the moving average to start rising or falling ... A close above the moving average will trigger a long position, and a close below the moving average will trigger a short position\" (p.167-168; same text in Forex Conquered p.94-95)"],
            note!("The average is the simple 3-day mean of the daily pivot (H+L+C)/3 including today's bar, as plotted on the book's charts; p.prior = 1 uses the three previous days instead. Signals and fills at the close. A close equal to the average keeps the position. The p.167 bullets also ask for a close above the prior bar's high, a 'flat or higher-sloping' average and a stop 'below the lowest low point'; those soft conditions are not applied (the book's own summary and p.168 say a close beyond the average triggers). [Unstated choices, honest count 5 (R4 #400/#408)] (1) the average includes today's bar (p.prior = 1 excludes it); (2) fills at the close; (3) a close equal to the average keeps the position; (4) the soft p.167 conditions are not applied; (5) the first cross opens the first trade.")),
        live("jpcppt_comas", "COMAS: the daily pivot point crossing its three-period average, stop and reverse", "Ch.6 · Conditional Optimized Moving Average System (p.168-174)", "jpcppt",
            &["F|\"the one-period pivot point with the three-period moving average of the pivot point\" (p.169)",
              "E|\"as the pivot point crosses above the three-period moving averages, it alerts us that the internal market condition is changing to bullish\" (p.169); \"triggered a sell signal when the pivot point crossed beneath the three-period moving average\" (p.173)",
              "X|\"A crossover provides both the entry and the exit signals\" (p.168); \"When a crossover occurs, traders should liquidate the entire position\" (p.171)"],
            note!("Pivot = (H+L+C)/3 of each day; the average is the simple 3-day mean of the pivot including today. Signals and fills at the close; equal values are no cross. The book's further 'set of rules or conditions' (closes above both averages, higher highs, candle patterns, pivot support targets) is not stated as a rule and is not applied; the half-position exit when the averages separate 'too far' is not run. [Unstated choices, honest count 6 (R4 #400/#408)] (1) the pivot average is the simple 3-day mean including today; (2) signals and fills at the close; (3) equal values are no cross; (4) the first cross opens the first trade; (5) an open trade is marked at the window's last close; (6) the soft rules of the book are not applied.")),
        held("jpcppt_hcd", "High close doji / low close doji / jackhammer at pivot support or resistance", "Ch.7-8 (p.187-256)", "jpcppt",
            NotTestable("needs an 'extended trend' and 'oversold' context and an exit 'near a key pivot point resistance number'; the doji is defined as close = open (p.280), which rarely happens on daily index data"), &["E|Buy a close above the doji's high near pivot support; stop-close-only below the doji low (p.216)"]),
        held("jpcppt_ideas", "Back-testing ideas: three up candles after five down, 3/5-period pivot-average cross near S-1/R-1", "Ch.11 (p.279-290)", "jpcppt",
            NotTestable("offered as ideas to program ('you can program your own system'), with 'say' parameters and no fixed exit"), &["E|Ideas only"]),
        live("jpfxc_equal_opposite", "Equal-and-opposite candles at a weekly pivot level", "Ch.3 · Equal-and-opposite (printed p.119-121)", "jpfxc",
            &["E|\"We would buy on the close of the second candle's time period or the immediate opening of the next time frame\", when the pair forms \"near an important pivot point support level\" (p.119)",
              "X|\"Place a stop at least 10 PIPs ... beneath the lowest low point\" (p.119); \"look to exit if the market gives you a windfall profit that is equal to or exceeds the normal daily range\" (p.120)"],
            "Buy: a down candle, then an up candle of equal body, the pair's low near weekly S1, S2 or S3; sell mirrored at R1-R3. Target = entry plus the average daily range. The book shows 60-minute currency charts; daily bars are a declared adaptation (R4 #1233). Unstated choices, 4: (1) equal = the smaller body is at least 90% of the larger; (2) near = within 0.25 average ranges of the level; (3) average daily range = the 10 days before the pair's second bar; (4) pivots from the prior calendar week. Stop and target on one bar: the stop counts. A pip is 0.0001 on currency futures (0.000001 on the yen), one tick on other futures, 0.01 on stocks."),
        live("jpfxc_line_div", "Trend-line break after a stochastic divergence", "Ch.5 · Trend lines with stochastics (printed p.163-166)", "jpfxc",
            &["E|\"I want to see confirmation of a price change with two consecutive closes below a support line\" after a bearish stochastic divergence (p.164-165); \"you would sell at the market\" (p.166)",
              "E|\"the %K and the %D components of the stochastics have met our criteria, as they have now crossed and closed back below the 80 percent level\" (p.166)",
              "X|\"Place a hard stop above the high formed by the shooting star candle\"; or a time exit \"within two to three time periods\" (p.166)"],
            "Sell: a higher swing high with a lower fast stochastic (14; divergence read on its 3-day %D), %K and %D both above 80 at some bar since the first peak and both closed back below 80, then two closes below the line through the last two rising swing lows, the second lower than the first; buy mirrored. Daily bars are a declared adaptation (R4 #1233). Unstated choices, 4: (1) a swing needs 3 bars on each side; (2) the line runs through the last two confirmed swing lows; (3) of the printed stops the hard stop (1 tick beyond the divergence peak) is the default (option: exit after N bars); (4) otherwise the trade is held until the opposite signal."),
        live("jpfxc_fib_reject", "Rejection at the 38% retracement", "Ch.6 · Fibonacci (printed p.174-175)", "jpfxc",
            &["E|\"a sell signal as the market closes below a prior low and below the moving averages. It was the rejection of the Fibonacci 38 percent resistance\" (p.174)",
              "X|\"you should use an initial stop-close-only above the high at point C\" (p.174); Fibonacci projections as targets (p.172)"],
            "Sell: swing high A, swing low B, a rally whose high C retraces about 38.2% of A-B, then a close below the prior bar's low and below the pivot average, with the close still on C's side of B; buy mirrored. Daily bars are a declared adaptation (R4 #1233). Unstated choices, 4: (1) a swing (A, B) needs 3 bars on each side; (2) about 38.2% = within 5 points of it; (3) the average is the book's 3-day pivot-point average; (4) target = the 100% projection of A-B from C."),
        held("jpfxc_pivot_stoch", "15-minute forex pivot systems: stochastics or MACD signal within 10 pips of R1-R3 / S1-S3, 100-pip stop, 40-pip target", "Forex Conquered Ch.8 (p.199-216)", "jpfxc",
            NeedsData("re-checked under R4 #471, #486-#495 (K1, 17 Dec 2026): the system runs on 15-minute euro FX bars over a 24-hour day from the 5:05 P.M. (EST) open, with pivots calculated at the 5 P.M. (EST) Bank of New York settlement, pip stops and targets (100-pip stop, 40-pip target, signals within 10 pips of R1-R3 / S1-S3); spot EURUSD 1-minute bars are held but no FX run has been started, and the only euro futures bars held (&6E, &6E_CCB) are daily, so the printed timeframe and pivot time cannot be run, and a daily or index-minute substitute would change the rule itself"), &["E|Sell when %K/%D cross back below 72 within 10 pips of R1-R3 (code p.206-208)"]),
        held("jpfxc_defcon3", "Defcon III multidimensional system", "Forex Conquered Ch.8 (p.216-220)", "jpfxc",
            NotTestable("proprietary Genesis library; rules not disclosed"), &["E|Proprietary"]),
        held("jpcgt_tactics", "Moving-average rules, P3T pivot technique, Friday 10:30 rule, scale trading", "Complete Guide Ch.6-8, 12", "jpcgt",
            NotTestable("generic rules without periods ('favorites are 3, 9 and 18'), judgement targets and a 'casual observation' intraday rule with 'trending up' undefined"), &["E|Judgement"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jpcppt_ppma_close" => ("jpcppt_ppma_close", "Person pivot-average close", "3-day pivot average"),
        "jpcppt_comas" => ("jpcppt_comas", "Person COMAS crossover", "pivot / 3-day pivot average"),
        "jpfxc_equal_opposite" => ("jpfxc_equal_opposite", "Person equal-and-opposite candles", "weekly pivot levels"),
        "jpfxc_line_div" => ("jpfxc_line_div", "Person trend-line break after divergence", "stochastic divergence"),
        "jpfxc_fib_reject" => ("jpfxc_fib_reject", "Person 38% rejection", "Fibonacci retracement"),
        _ if id.starts_with("jpcppt_") || id.starts_with("jpfxc_") || id.starts_with("jpcgt_") => ("jp_nt", "Person (held)", "-"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jpcppt_ppma_close" | "jpcppt_comas" => vec![p("n", "Pivot average days (book: 3)", 3., 2., 50., 1.), p("prior", "Average of the previous days only (0 = includes today, book chart)", 0., 0., 1., 1.)],
        "jpfxc_equal_opposite" => vec![p("equal", "Smaller body at least this share of the larger", 0.9, 0.5, 1., 0.05), p("near", "Near a pivot level: average ranges", 0.25, 0.05, 1., 0.05), p("adr", "Average daily range, days", 10., 5., 50., 1.), p("pips", "Stop beyond the pair, pips", 10., 1., 100., 1.), p("next_open", "1 = enter at the next open", 0., 0., 1., 1.)],
        "jpfxc_line_div" => vec![p("k", "Swing: bars on each side", 3., 1., 10., 1.), p("stoch", "Stochastic length (book: 14)", 14., 5., 30., 1.), p("bars", "Time exit after N bars (0 = hard stop beyond the peak)", 0., 0., 10., 1.), p("ticks", "Ticks beyond the level", 1., 1., 10., 1.)],
        "jpfxc_fib_reject" => vec![p("k", "Swing: bars on each side", 3., 1., 10., 1.), p("tol", "Retracement within this of the ratio", 0.05, 0.01, 0.1, 0.01), p("ratio", "Retracement ratio (book: 0.382)", 0.382, 0.3, 0.7, 0.001), p("ext", "Target: projection of A-B from C", 1., 0.618, 2.618, 0.001)],
        _ => return None,
    })
}

fn trade(d: f64, i: usize, px: f64) -> Trade {
    Trade { dir: d, legs: vec![Leg { i, px, w: 1. }], exit_i: i, exit_px: px, reason: String::new(), entry_kind: "close", signal_i: i, open: false, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    if id.starts_with("jpfxc_") { return Some(forex(id, x, from, to, p)); }
    let n = p.get("n").copied().unwrap_or(3.).round().max(1.) as usize;
    let prior = p.get("prior").copied().unwrap_or(0.) >= 0.5;
    let c = &x.c;
    let pp: Vec<f64> = (0..c.len()).map(|i| (x.h[i] + x.l[i] + c[i]) / 3.).collect();
    // average of n pivots ending today (or ending yesterday with prior)
    let ma: Vec<f64> = (0..c.len()).map(|i| { let e = if prior { i } else { i + 1 }; if e < n { f64::NAN } else { pp[e - n..e].iter().sum::<f64>() / n as f64 } }).collect();
    let line: &[f64] = if id == "jpcppt_comas" { &pp } else { c };
    // +1 / -1 by line above / below the average, kept on ties; None until the first difference
    let mut st: Vec<Option<i8>> = vec![None; c.len()];
    let mut s = None;
    for i in 0..c.len() { if ma[i].is_finite() && line[i] != ma[i] { s = Some(if line[i] > ma[i] { 1 } else { -1 }); } st[i] = s; }
    let why = if id == "jpcppt_comas" { "pivot crossed its average" } else { "close crossed the pivot average" };
    let mut out = vec![];
    let mut cur: Option<Trade> = None;
    for i in from.max(1)..=to {
        let (Some(a), Some(b)) = (st[i], st[i - 1]) else { continue };
        if a == b { continue; }
        if let Some(mut t) = cur.take() { t.exit_i = i; t.exit_px = c[i]; t.signal_i = i; t.reason = why.into(); out.push(t); }
        cur = Some(trade(a as f64, i, c[i]));
    }
    if let Some(mut t) = cur { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

/// +1 where bar j is a swing low (lowest of j-k..=j+k, ties lose), -1 for a swing high; known from bar j+k on.
fn swing(v: &[f64], j: usize, k: usize, high: bool) -> bool {
    j >= k && j + k < v.len() && (j - k..=j + k).all(|m| m == j || if high { v[j] > v[m] } else { v[j] < v[m] })
}

fn forex(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let schema = params(id).unwrap();
    let g = |key: &str| p.get(key).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == key).unwrap().def);
    let (o, h, l, c, n) = (&x.o, &x.h, &x.l, &x.c, x.r.len());
    // signal[i] = (dir, stop, target) for an entry decided at the close of bar i
    let mut sig: Vec<Option<(f64, f64, f64)>> = vec![None; n];
    let k = if id == "jpfxc_equal_opposite" { 0 } else { g("k").round().max(1.) as usize };
    match id {
        "jpfxc_equal_opposite" => {
            let adr_n = g("adr").round().max(1.) as usize;
            let pip = match crate::futures::ctx_market(x) {
                Some(m) if m.sym == "&6J" => 0.000001,
                Some(m) if m.sym.starts_with("&6") => 0.0001,
                Some(m) => m.tick,
                None => 0.01,
            };
            let piv = crate::books::bdfx::weekly_pivots(x);
            for i in adr_n.max(1)..n {
                let Some(lv) = piv[i] else { continue };
                let (a, b) = (c[i - 1] - o[i - 1], c[i] - o[i]);
                if a * b >= 0. || a.abs().min(b.abs()) < g("equal") * a.abs().max(b.abs()) - 1e-9 * c[i].abs() { continue; }
                let adr = (i - adr_n..i).map(|j| h[j] - l[j]).sum::<f64>() / adr_n as f64;
                let (dir, ext, levels) = if b > 0. { (1., l[i].min(l[i - 1]), &lv[0..3]) } else { (-1., h[i].max(h[i - 1]), &lv[4..7]) };
                if levels.iter().any(|v| (ext - v).abs() <= g("near") * adr) { sig[i] = Some((dir, ext - dir * g("pips") * pip, c[i] + dir * adr)); }
            }
        }
        "jpfxc_line_div" => {
            let len = g("stoch").round().max(1.) as usize;
            let raw: Vec<f64> = (0..n).map(|i| {
                if i + 1 < len { return f64::NAN; }
                let hi = h[i + 1 - len..=i].iter().cloned().fold(f64::MIN, f64::max);
                let lo = l[i + 1 - len..=i].iter().cloned().fold(f64::MAX, f64::min);
                if hi > lo { 100. * (c[i] - lo) / (hi - lo) } else { 50. }
            }).collect();
            let st: Vec<f64> = (0..n).map(|i| if i < 2 { f64::NAN } else { (raw[i] + raw[i - 1] + raw[i - 2]) / 3. }).collect();
            for (dir, peak, trough) in [(-1., h, l), (1., l, h)] {
                let (mut peaks, mut troughs, mut used): (Vec<usize>, Vec<usize>, usize) = (vec![], vec![], usize::MAX);
                for i in k..n {
                    let j = i - k;
                    if swing(peak, j, k, dir < 0.) { peaks.push(j); }
                    if swing(trough, j, k, dir > 0.) { troughs.push(j); }
                    if i < 2 || peaks.len() < 2 || troughs.len() < 2 { continue; }
                    let (p1, p2) = (peaks[peaks.len() - 2], peaks[peaks.len() - 1]);
                    let (t1, t2) = (troughs[troughs.len() - 2], troughs[troughs.len() - 1]);
                    // higher high with a lower stochastic (sell); lower low with a higher stochastic (buy)
                    let diverge = (peak[p1] - peak[p2]) * dir > 0. && (st[p2] - st[p1]) * dir > 0.;
                    // the line must slope with the old trend
                    if !diverge || used == p2 || (trough[t1] - trough[t2]) * dir <= 0. { continue; }
                    if (p2 + 1..=i).any(|m| (peak[p2] - c[m]) * dir > 0.) { continue; }
                    let line = |m: usize| trough[t2] + (trough[t2] - trough[t1]) / (t2 - t1) as f64 * (m as f64 - t2 as f64);
                    let beyond = |m: usize| (c[m] - line(m)) * dir > 0.;
                    // p.166: %K (raw) and %D both beyond 80 (20) since the first peak, then both closed back inside
                    let level = if dir < 0. { 80. } else { 20. };
                    let out80 = |v: f64| (level - v) * dir > 0.;
                    let back = |v: f64| (v - level) * dir > 0.;
                    let turned = (p1..=i).find(|&m| out80(raw[m]) && out80(st[m])).is_some_and(|m| (m + 1..=i).any(|m2| back(raw[m2]) && back(st[m2])));
                    if turned && i > t2 + 1 && beyond(i) && beyond(i - 1) && !beyond(i - 2) && (c[i] - c[i - 1]) * dir > 0. {
                        sig[i] = Some((dir, peak[p2] - dir * g("ticks").max(1.) * x.market_tick(), f64::NAN));
                        used = p2;
                    }
                }
            }
        }
        _ => {
            let pp: Vec<f64> = (0..n).map(|i| (h[i] + l[i] + c[i]) / 3.).collect();
            for (dir, a_v, b_v) in [(-1., h, l), (1., l, h)] {
                let (mut a, mut ab, mut used): (Option<usize>, Option<(usize, usize)>, usize) = (None, None, usize::MAX);
                for i in k.max(2)..n {
                    let j = i - k;
                    if swing(a_v, j, k, dir < 0.) { a = Some(j); }
                    if swing(b_v, j, k, dir > 0.) { if let Some(a) = a { if a < j { ab = Some((a, j)); } } }
                    let Some((ia, ib)) = ab else { continue };
                    if used == ib { continue; }
                    // C = the far point of the rally since B
                    let cx = (ib + 1..=i).map(|m| a_v[m]).fold(f64::NAN, |v: f64, y| if v.is_nan() || (v - y) * dir > 0. { y } else { v });
                    let (av, bv) = (a_v[ia], b_v[ib]);
                    let ratio = (cx - bv) / (av - bv);
                    let avg = (pp[i] + pp[i - 1] + pp[i - 2]) / 3.;
                    if (ratio - g("ratio")).abs() <= g("tol") && (c[i] - b_v[i - 1]) * dir > 0. && (c[i] - avg) * dir > 0. && (bv - c[i]) * dir > 0. {
                        sig[i] = Some((dir, cx, cx + dir * g("ext") * (av - bv).abs()));
                        used = ib;
                    }
                }
            }
        }
    }
    let next_open = id == "jpfxc_equal_opposite" && g("next_open") >= 0.5;
    let bars = if id == "jpfxc_line_div" { g("bars").round().max(0.) as usize } else { 0 };
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, f64, f64)>) = (vec![], None);
    for i in from..=to {
        if let Some((mut t, stop, target)) = cur.take() {
            let d = t.dir;
            let entry = t.legs[0].i;
            let mut exit = None;
            if i > entry || t.entry_kind == "open" {
                if id == "jpfxc_fib_reject" {
                    // close-only stop, resting target
                    if (o[i] - target) * d >= 0. { exit = Some((o[i], "target (open)")); }
                    else if ((if d > 0. { h[i] } else { l[i] }) - target) * d >= 0. { exit = Some((target, "target")); }
                    else if (stop - c[i]) * d > 0. { exit = Some((c[i], "close beyond C")); }
                } else if bars == 0 {
                    let adverse = if d > 0. { l[i] } else { h[i] };
                    let far = if d > 0. { h[i] } else { l[i] };
                    if (stop - o[i]) * d >= 0. { exit = Some((o[i], "stop (open)")); }
                    else if (stop - adverse) * d >= 0. { exit = Some((stop, "stop")); }
                    else if target.is_finite() && (o[i] - target) * d >= 0. { exit = Some((o[i], "target (open)")); }
                    else if target.is_finite() && (far - target) * d >= 0. { exit = Some((target, "target")); }
                } else if i >= entry + bars { exit = Some((c[i], "time exit")); }
                if exit.is_none() && id == "jpfxc_line_div" && sig[i].is_some_and(|s| s.0 != d) { exit = Some((c[i], "opposite signal")); }
            }
            match exit {
                Some((px, why)) => { t.exit_i = i; t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(t); }
                None => cur = Some((t, stop, target)),
            }
        }
        if cur.is_none() {
            // an entry at the next open uses yesterday's signal
            let s = if next_open { if i > from { sig[i - 1] } else { None } } else { sig[i] };
            let Some((dir, stop, target)) = s else { continue };
            if next_open {
                let mut t = trade(dir, i, o[i]);
                t.entry_kind = "open";
                // the entry day can already stop out or reach the target
                let (adverse, far) = if dir > 0. { (l[i], h[i]) } else { (h[i], l[i]) };
                let hit = if (stop - adverse) * dir >= 0. { Some((if (stop - o[i]) * dir >= 0. { o[i] } else { stop }, "stop")) }
                    else if (far - target) * dir >= 0. { Some((if (o[i] - target) * dir >= 0. { o[i] } else { target }, "target")) } else { None };
                match hit { Some((px, why)) => { t.exit_px = px; t.signal_i = i; t.reason = why.into(); out.push(t); } None => cur = Some((t, stop, target)) }
            } else {
                cur = Some((trade(dir, i, c[i]), stop, target));
            }
        }
    }
    if let Some((mut t, ..)) = cur { t.exit_i = to; t.exit_px = c[to]; t.signal_i = to; t.reason = "open".into(); t.open = true; out.push(t); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogue_admits_exactly_the_reviewed_ids() {
        let live: Vec<_> = catalogue().into_iter().filter(|d| d.status == Status::Live).map(|d| d.id).collect();
        assert_eq!(live, REVIEWED);
    }

    // Expected trades of the two swing cards come from the independent reference authors/conv-1123/K1/jpfxc_ref.py.
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<crate::Row> {
        // weekdays from Monday 1990-01-01, so every five rows are one week
        b.iter().enumerate().map(|(i, &(o, h, l, c))| { let d = i / 5 * 7 + i % 5; crate::Row { ticker: "X".into(), date: format!("1990-{:02}-{:02}", d / 28 + 1, d % 28 + 1), open: o, high: h, low: l, close: c, volume: None } }).collect()
    }
    fn closes(c: &[f64]) -> Vec<crate::Row> { rows(&c.iter().map(|&c| (c, c + 1., c - 1., c)).collect::<Vec<_>>()) }
    fn trades(id: &str, r: &[crate::Row], p: &Params) -> Vec<(f64, usize, f64, usize, f64)> {
        let x = Ctx::new(r, r, &[]);
        run(id, &x, 0, r.len() - 1, p).unwrap().iter().map(|t| (t.dir, t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px)).collect()
    }
    #[test]
    fn equal_and_opposite_pair_at_weekly_s1_buys_the_close() {
        // week 1 gives P 105, S1 100; bars 6 and 7 are equal bodies with the low 100.1; the target is one average range
        let mut b = vec![(105., 110., 100., 105.); 5];
        b.extend([(105., 106., 104., 105.), (103., 103.2, 100.1, 101.), (101., 103.2, 100.2, 103.), (104., 111., 103., 108.)]);
        let t = trades("jpfxc_equal_opposite", &rows(&b), &[("adr".to_string(), 5.)].into_iter().collect());
        assert_eq!(t.len(), 1, "{t:?}");
        assert!(t[0].0 == 1. && t[0].1 == 7 && t[0].2 == 103. && t[0].3 == 8 && (t[0].4 - 110.02).abs() < 1e-9, "{t:?}");
    }
    #[test]
    fn line_break_after_divergence_sells_and_stops_at_the_peak() {
        let c = [100., 102., 104., 105., 106., 107., 108., 105., 102., 98., 94., 91., 88., 85., 88., 91., 94., 97., 95., 93., 91., 89., 86., 89., 93., 97., 101., 106., 110., 107., 104., 100., 97., 100., 103., 104., 106., 109., 112., 114., 116., 113., 110., 107., 105., 102., 98., 102., 106., 110., 114., 119., 123., 128., 132., 130., 126., 123., 119., 116.];
        assert_eq!(trades("jpfxc_line_div", &closes(&c), &Params::new()), vec![(-1., 44, 105., 51, 119.)]);
    }
    #[test]
    fn line_break_needs_stochastics_back_from_80() {
        // same swings, every high raised: %K cannot reach 80, so no sale
        let c = [100., 102., 104., 105., 106., 107., 108., 105., 102., 98., 94., 91., 88., 85., 88., 91., 94., 97., 95., 93., 91., 89., 86., 89., 93., 97., 101., 106., 110., 107., 104., 100., 97., 100., 103., 104., 106., 109., 112., 114., 116., 113., 110., 107., 105., 102., 98., 102., 106., 110., 114., 119., 123., 128., 132., 130., 126., 123., 119., 116.];
        let b: Vec<_> = c.iter().map(|&c| (c, c + 30., c - 1., c)).collect();
        assert!(trades("jpfxc_line_div", &rows(&b), &Params::new()).is_empty());
    }
    #[test]
    fn rejection_sells_only_with_the_close_still_above_b() {
        let c = [100., 97., 94., 91., 88., 85., 81., 79., 75., 77., 79., 82., 86., 83., 79., 75., 71., 67., 68., 69., 71., 74., 71., 68., 66., 63., 66., 68., 70., 72., 74., 76., 76., 76., 75., 74.];
        assert_eq!(trades("jpfxc_fib_reject", &closes(&c), &Params::new()), vec![(-1., 22, 71., 31, 76.)]);
    }
}

// Instrument admission: Person 2026-10-24 block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/person/admission/SOURCE-CONTRACT.md); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| matches!(def.book,"jpcppt"|"jpfxc"|"hcta") && (crate::books::jperson::reviewed(def.id) || crate::books::hcta::reviewed(def.id)),
    label: "John L. Person shows the pivot rules on forex, futures and stock charts, and the Commodity Trader's Almanac trades S&P 500 futures; index, ETF and stock runs (US and India) on daily bars are a declared application, not the author's test. Cash-index shorts are hypothetical exposure.",
    basis: "John L. Person, Candlestick and Pivot Point Trading Triggers (2007) p.161-174: close or pivot crossing the three-day pivot average, stop and reverse; Hirsch & Person, Commodity Trader's Almanac 2010 p.126-127: the four S&P 500 calendar trades (Nth trading day, fixed hold). Reviewed in authors/person/admission/SOURCE-CONTRACT.md with independent chronological ledgers. Close fills; no costs; the book's futures results are not reproduced.",
};
