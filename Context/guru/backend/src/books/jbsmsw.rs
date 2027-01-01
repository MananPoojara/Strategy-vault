//! Jake Bernstein & Elliott Bernstein, "Stock Market Strategies That Work" (McGraw-Hill, 2002). Book id `jbsmsw`.
//! Source copy: Books/Jake Bernstein/Stock Market Strategies That Work.pdf (printed page = PDF page - 20).
//! Transcription and checks: library/jbsmsw/. Helpers come from `jb624`.
use super::jb624::{finish, getp, limit_fill, mac, mark_open, new_trade, stop_fill, williams_ad};
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbsmsw";

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: None }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{Live, NotTestable};
    vec![
        def!("jbsmsw_mom_ma", "MOM/MA 28 · buy on the cross up, out on the cross down", "Ch.10 · Implementing Market Strategies", "Long", Live,
            &["F|\"One of our favorite indicators is the 28-period momentum moving average (MOM/MA). This indicator combines a 28-period momentum with a 28-period moving average derivative of that momentum\" (p.129)",
              "E|\"the MOM/MA method signals a buy when momentum crosses above its MA\" (p.130): buy on the close of that day",
              "X|\"and a sell when momentum crosses below its MA\" (p.130); \"Their trade ends only when momentum once again falls below its moving average\" (p.133): sell on the close"],
            "Momentum = close - close 28 bars ago; simple 28-bar MA of it. Long only (a stock book: the sell signal ends the holding). The authors' own CHINA trades added an early profit target and a delayed entry (p.130-137): options target_pct and confirm, off by default. Meant for stocks: run on NSE basket stocks or the indices."),
        def!("jbsmsw_mac_pullback", "MAC pullback buy at the channel low, out on the opposite MAC signal", "Ch.8 · Support and Resistance: the MAC", "Long/Short", Live,
            &["F|\"a 10-day moving average of the daily highs and an 8-day moving average of the daily lows\" (p.95)",
              "F|\"The trend: An uptrend develops once there have been two or more successive price bars completely above the top of the MAC. A downtrend develops when there have been two or more successive bars below the bottom of the MAC\" (p.97)",
              "E|\"In an uptrend, the trader will place an order to buy at the MAC low. In a downtrend, the trader will place an order to sell short at the MAC high\" (p.97): resting limit at yesterday's MA",
              "X|\"For more aggressive traders, a sell signal will get you out of your long position or a buy signal will get you out of your short position\" (p.97); \"you can exit if there are two consecutive bars outside the MAC\" (p.107; the printed \"MAC high\" there is a misprint for the low, p.97): exit on the close of the opposite trigger",
              "X|\"For less risk, use a 10 percent closing basis stop of the price at which you entered the stock\" (p.97): p.stop_pct=10 (non-default; 0 = off)"],
            "Book: \"Risk will be a predetermined dollar amount\" (no amount given), \"for less risk\" a 10% closing stop, or for aggressive traders the opposite signal (p.97, p.107); it names no default. [Our reading] The opposite signal is the default because it is the only exit that also ends winning trades; the 10% closing stop is the labelled option. The trailing stop below the last three bars starts only after \"a reasonable profit\" (no size given, p.107): option trail_after, off by default; channel surfing (exit at the MAC high) is jb624_mac_sr."),
        def!("jbsmsw_add", "Advance/Decline derivative (ADD): long while the A/D line is above its average, short below", "Ch.6 · Technical Approach", "Long/Short", Live,
            &["E|\"If I calculate a moving average of the A/D oscillator ... use the derivative value and the A/D value for generating signals\" (p.78): fill at the next open",
              "X|the position follows the state: it reverses when the A/D line crosses its average"],
            "[Our reading, R4 #1074] Four choices the book leaves open: the A/D line is the Williams running total (Figs 6-9 to 6-11), its average is 28 bars (the author's length in two other books), fills at the next open, and no stop (the book asks for one without a size)."),
        def!("jbsmsw_3610_parabolic", "3-6-10 day averages: buy the cross above the 10-day, trail 15% after the goal", "Ch.9 · Two Real-Time Examples", "Long", Live,
            &["E|\"The buy signal came at the end of the trading on the 9th, when the 3- and 6-day moving average lines crossed above the 10-day moving average line\" (p.124): buy the next open",
              "X|\"once I had achieved my goal for this trade (a 10- or 15-point move), I would secure my profit with the trailing stop-loss\", 15 percent from the highest price (p.125)",
              "X|before the goal: sell the next open once the 3 and 6 are both back below the 10"],
            "[Our reading, R4 #1074] One narrated trade turned into a rule with three choices: simple averages; the 10-15 point goal on a $51 stock scaled to 20 percent of price; the 15 percent taken from the highest price. The author bought before the parabolic confirmed, so the parabolic filter is an option (parabolic=1)."),
        def!("jbsmsw_dca_mom42", "MOM/MA 42 dollar-cost averaging: buy when the signal holds ten periods, never sell", "Ch.10 · Implementing Market Strategies", "Long", Live,
            &["E|\"consider a buy signal valid only if it remains bullish for ten periods in a row\" (p.136); buy at that close",
              "X|\"We hold our shares as momentum falls below its moving average\" (p.137): never sold"],
            "Accumulation plan shown as ONE open position: each purchase is an equal-money leg, valued at the last close, so the return is value over money invested. Closed-trade statistics do not describe it. The entry price shown is the plain mean of the purchase prices; the return is value / money invested - 1, so it is not exit / entry - 1; the trade count is 1 because all purchases are one position."),
        def!("jbsmsw_dca_biq", "Biquarterly dollar-cost averaging benchmark: buy every six months, never sell", "Ch.10 · Implementing Market Strategies", "Long", Live,
            &["E|\"Every half-year we invest $250, whether the price seems high or low\" (p.136)",
              "X|never sold"],
            "Accumulation plan: first purchase on the first bar of the run, then on each six-month anniversary (the nearest trading day when closed, which gives all six dates of Table 10-1, p.136). [Unstated choice, honest count 1] two trading days equally near: the later one. Shown as ONE open position of equal-money purchases, valued at the last close: the return is value over money invested. The entry price shown is the plain mean of the purchase prices; the return is value / money invested - 1, so it is not exit / entry - 1; the trade count is 1 because all purchases are one position."),
    ]
}

/// Equal-money purchases never sold. The engine carries one open position, so N purchases are N legs of weight 1/N:
/// its return is value / money invested - 1.
pub(crate) fn accumulate(x: &Ctx, buys: &[usize]) -> Option<Trade> {
    let &first = buys.first()?;
    let mut t = new_trade(1.0, first, x.c[first], "close", first);
    t.legs = buys.iter().map(|&i| Leg { i, px: x.c[i], w: 1.0 / buys.len() as f64 }).collect();
    Some(t)
}

/// Admission (bernstein-g3, 2026-10-22): rules reviewed against the book with independent chronological ledgers.
pub const REVIEWED: &[&str] = &["jbsmsw_mom_ma", "jbsmsw_mac_pullback", "jbsmsw_add", "jbsmsw_3610_parabolic", "jbsmsw_dca_mom42", "jbsmsw_dca_biq"];
pub fn reviewed_daily(id: &str) -> bool {
    REVIEWED.contains(&id)
}
/// The MAC pullback's limit order fills at the open when the market gaps through it.
pub fn reads_open(id: &str) -> bool {
    // shortcut: mom_ma reads the open only for its default-off target_pct; add it here if that option ever becomes the default
    matches!(id, "jbsmsw_mac_pullback" | "jbsmsw_add" | "jbsmsw_3610_parabolic")
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jbsmsw_mom_ma" => ("jbsmsw_mom_ma", "MOM/MA 28 (stocks)", "Long only, cross down exit"),
        "jbsmsw_mac_pullback" => ("jbsmsw_mac", "MAC support/resistance (stocks)", "Buy MAL / sell MAH, opposite-signal exit"),
        "jbsmsw_add" => ("jbsmsw_add", "A/D derivative", "A/D line against its average"),
        "jbsmsw_3610_parabolic" => ("jbsmsw_3610", "3-6-10 MA + parabolic", "Cross up, 15% trail after goal"),
        "jbsmsw_dca_mom42" | "jbsmsw_dca_biq" => ("jbsmsw_dca", "Dollar-cost averaging plans", "Never sells"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jbsmsw_mom_ma" => vec![p("mom", "Momentum length", 28., 5., 60., 1.), p("ma", "MA of momentum (bars)", 28., 5., 60., 1.),
            p("confirm", "[Book, p.130] buy only after the signal holds this many further bars (0 = at the cross)", 0., 0., 10., 1.), p("target_pct", "[Book, p.133-134] profit target, % above entry (0 = off; book example 20)", 0., 0., 50., 1.)],
        "jbsmsw_mac_pullback" => vec![p("mah", "MA of highs (bars)", 10., 5., 20., 1.), p("mal", "MA of lows (bars)", 8., 4., 20., 1.), p("bars", "Successive complete bars for a trend", 2., 1., 4., 1.),
            p("stop_pct", "Closing-basis stop, % from entry (0 = off; book alternative 10)", 0., 0., 20., 1.),
            p("trail_after", "[Book, p.107] after this % profit trail a stop under the lows of the last 3 bars (0 = off; size not printed)", 0., 0., 30., 1.),
            p("far", "Take profit at the far side of the channel (0/1; Bernstein 2002 p.165-168)", 0., 0., 1., 1.)],
        "jbsmsw_add" => vec![p("ma", "Average of the A/D line (bars)", 28., 5., 60., 1.)],
        "jbsmsw_3610_parabolic" => vec![p("goal", "Profit that starts the trailing stop, %", 20., 5., 50., 1.), p("trail", "Trailing stop, % below the highest price", 15., 5., 30., 1.),
            p("parabolic", "1 = buy only while the parabolic is also on a buy", 0., 0., 1., 1.)],
        "jbsmsw_dca_mom42" => vec![p("mom", "Momentum length", 42., 5., 60., 1.), p("ma", "MA of momentum (bars)", 42., 5., 60., 1.), p("hold", "Bars the signal must stay bullish", 10., 0., 20., 1.)],
        "jbsmsw_dca_biq" => vec![p("months", "Months between purchases", 6., 1., 12., 1.)],
        _ => return None,
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("jbsmsw_") || params(id).is_none() || to >= x.c.len() || from > to {
        return None;
    }
    let g = |k: &str| getp(id, p, k);
    let u = |k: &str| g(k).round().max(1.0) as usize;
    let mut out = Vec::new();
    let mut cur: Option<Trade> = None;
    match id {
        "jbsmsw_mom_ma" => {
            let k = u("mom");
            let mom: Vec<f64> = (0..x.c.len()).map(|i| if i >= k { x.c[i] - x.c[i - k] } else { f64::NAN }).collect();
            let ma = sma(&mom, u("ma"));
            let st = |i: usize| -> i8 { let e = 1e-9 * x.c[i].abs(); if mom[i] - ma[i] > e { 1 } else if ma[i] - mom[i] > e { -1 } else { 0 } };
            let (wait, tgt) = (g("confirm").round() as usize, g("target_pct") / 100.0);
            for i in from.max(1)..=to {
                if !ma[i - 1].is_finite() {
                    continue;
                }
                let (s0, s1) = (st(i - 1), st(i));
                if let Some(t) = cur.as_ref() {
                    let lvl = t.legs[0].px * (1.0 + tgt);
                    if tgt > 0.0 && x.h[i] >= lvl {
                        out.push(finish(cur.take().unwrap(), i, x.o[i].max(lvl), i, "Profit target"));
                    } else if s1 == -1 && s0 != -1 {
                        out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Momentum crossed below its MA"));
                    }
                    continue;
                }
                if i < to && i > wait && ma[i - wait - 1].is_finite() && st(i - wait - 1) != 1 && (i - wait..=i).all(|k| st(k) == 1) {
                    cur = Some(new_trade(1.0, i, x.c[i], "close", i));
                }
            }
        }
        "jbsmsw_mac_pullback" => {
            let m = mac(x, u("mah"), u("mal"), u("bars"));
            let stop = g("stop_pct") / 100.0;
            let ta = g("trail_after") / 100.0;
            let mut trail: Option<f64> = None; // armed: the resting stop level so far
            for i in from.max(1)..=to {
                if let Some(t) = cur.as_ref() {
                    let (d, px) = (t.dir, t.legs[0].px);
                    if let Some(lv) = trail.as_mut() {
                        let w = if d > 0.0 { x.l[i - 3..i].iter().copied().fold(f64::INFINITY, f64::min) } else { x.h[i - 3..i].iter().copied().fold(f64::NEG_INFINITY, f64::max) };
                        if !lv.is_finite() || (w - *lv) * d > 0.0 {
                            *lv = w;
                        }
                        if let Some(f) = stop_fill(x, i, -d, *lv) {
                            out.push(finish(cur.take().unwrap(), i, f, i, "3-bar trailing stop"));
                            continue;
                        }
                    }
                    // R4 #1266 row 5584: resting target at yesterday's far channel line, from the bar after entry
                    if g("far") >= 0.5 {
                        let lv = if d > 0.0 { m.mah[i - 1] } else { m.mal[i - 1] };
                        if let Some(f) = limit_fill(x, i, -d, lv) {
                            out.push(finish(cur.take().unwrap(), i, f, i, "Far side of the channel"));
                            continue;
                        }
                    }
                    if trail.is_none() && ta > 0.0 && i >= 3 && (x.c[i] - px) * d >= ta * px {
                        trail = Some(f64::NAN); // live from the next bar
                    }
                    if m.trig[i] as f64 == -d {
                        out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Opposite MAC signal"));
                    } else if stop > 0.0 && (x.c[i] - t.legs[0].px) * d <= -stop * t.legs[0].px {
                        out.push(finish(cur.take().unwrap(), i, x.c[i], i, "Closing-basis stop"));
                    }
                    continue;
                }
                let d = m.trend[i - 1];
                if d == 0 {
                    continue;
                }
                let lvl = if d > 0 { m.mal[i - 1] } else { m.mah[i - 1] };
                if let Some(px) = limit_fill(x, i, d as f64, lvl) {
                    let t = new_trade(d as f64, i, px, "limit", i - 1);
                    // the entry bar's close can already be the opposite trigger or the stop
                    if m.trig[i] == -d {
                        out.push(finish(t, i, x.c[i], i, "Opposite MAC signal"));
                    } else if stop > 0.0 && (x.c[i] - px) * d as f64 <= -stop * px {
                        out.push(finish(t, i, x.c[i], i, "Closing-basis stop"));
                    } else {
                        trail = (ta > 0.0 && i >= 3 && (x.c[i] - px) * d as f64 >= ta * px).then_some(f64::NAN);
                        cur = Some(t);
                    }
                }
            }
        }
        "jbsmsw_add" => {
            let ad = williams_ad(x);
            let ma = sma(&ad, u("ma"));
            for i in from.max(1)..=to {
                if !ma[i - 1].is_finite() {
                    continue;
                }
                let e = 1e-9 * x.c[i - 1].abs();
                let want = if ad[i - 1] - ma[i - 1] > e { 1.0 } else if ma[i - 1] - ad[i - 1] > e { -1.0 } else { continue };
                if cur.as_ref().map_or(true, |t| t.dir != want) {
                    if let Some(t) = cur.take() {
                        out.push(finish(t, i, x.o[i], i - 1, "A/D crossed its average"));
                    }
                    cur = Some(new_trade(want, i, x.o[i], "open", i - 1));
                }
            }
        }
        "jbsmsw_3610_parabolic" => {
            let (a, b, c) = (sma(&x.c, 3), sma(&x.c, 6), sma(&x.c, 10));
            let up = |i: usize| a[i] - c[i] > 1e-9 * x.c[i] && b[i] - c[i] > 1e-9 * x.c[i];
            let down = |i: usize| c[i] - a[i] > 1e-9 * x.c[i] && c[i] - b[i] > 1e-9 * x.c[i];
            let sar = (g("parabolic") > 0.5).then(|| crate::books::as51ts::psar(&x.h, &x.l, &x.c, 0.02, 0.02, 0.2).1);
            let (goal, trail) = (g("goal") / 100.0, g("trail") / 100.0);
            let mut best: Option<f64> = None; // goal reached: highest price since entry
            let mut sell = false;
            for i in from.max(11)..=to {
                if sell {
                    out.push(finish(cur.take().unwrap(), i, x.o[i], i - 1, "3 and 6 back below the 10"));
                    sell = false;
                }
                if cur.is_none() && up(i - 1) && !up(i - 2) && sar.as_ref().map_or(true, |s| s[i - 1]) {
                    cur = Some(new_trade(1.0, i, x.o[i], "open", i - 1));
                    best = None;
                }
                let Some(t) = cur.as_ref() else { continue };
                if let Some(h) = best {
                    if let Some(f) = stop_fill(x, i, -1.0, h * (1.0 - trail)) {
                        out.push(finish(cur.take().unwrap(), i, f, i, "Trailing stop from the highest price"));
                    } else {
                        best = Some(h.max(x.h[i]));
                    }
                } else if x.h[i] >= t.legs[0].px * (1.0 + goal) {
                    best = Some(x.h[i]);
                } else if down(i) && i < to {
                    sell = true;
                }
            }
        }
        "jbsmsw_dca_mom42" => {
            let (k, wait) = (u("mom"), g("hold").round() as usize);
            let mom: Vec<f64> = (0..x.c.len()).map(|i| if i >= k { x.c[i] - x.c[i - k] } else { f64::NAN }).collect();
            let ma = sma(&mom, u("ma"));
            let bull = |i: usize| mom[i] - ma[i] > 1e-9 * x.c[i].abs();
            let buys: Vec<usize> = (from.max(wait + 1)..=to).filter(|&i| ma[i - wait - 1].is_finite() && !bull(i - wait - 1) && (i - wait..=i).all(bull)).collect();
            cur = accumulate(x, &buys);
        }
        "jbsmsw_dca_biq" => {
            let months = u("months");
            let first = &x.r[from].date;
            let (y, m, day): (usize, usize, &str) = (first[..4].parse().ok()?, first[5..7].parse().ok()?, &first[8..10]);
            let day: usize = day.parse().ok()?;
            // a day past the month's end (31 Aug + 6 months) is its last day
            let due = |n: usize| {
                let t = y * 12 + m - 1 + n * months;
                let (y, m) = (t / 12, t % 12 + 1);
                let end = match m { 2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29, 2 => 28, 4 | 6 | 9 | 11 => 30, _ => 31 };
                crate::books::cbpst::day_number(&format!("{y:04}-{m:02}-{:02}", day.min(end)))
            };
            let mut n = 1;
            let mut buys = vec![from];
            let at = |i: usize| crate::books::cbpst::day_number(&x.r[i].date[..10]);
            for i in from + 1..=to {
                // nearest bar to the anniversary, a tie to the later one (trading calendars are known ahead)
                let d = due(n);
                if at(i) >= d {
                    buys.push(if d - at(i - 1) < at(i) - d { i - 1 } else { i });
                    n += 1;
                }
            }
            buys.dedup();
            cur = accumulate(x, &buys);
        }
        _ => return Some(vec![]),
    }
    mark_open(&mut out, cur, x, to);
    Some(out)
}

#[cfg(test)]
mod hand_tests {
    use super::*;
    use crate::Row;
    fn row(date: String, o: f64, c: f64) -> Row {
        Row { ticker: "T".into(), date, open: o, high: o.max(c), low: o.min(c), close: c, volume: None }
    }
    #[test]
    fn biq_buys_first_bar_then_the_bar_nearest_each_anniversary() {
        let r: Vec<Row> = [("2000-01-03", 10.), ("2000-06-30", 20.), ("2000-07-05", 10.), ("2000-12-29", 40.), ("2001-01-05", 20.)]
            .iter().map(|&(d, c)| row(d.to_string(), c, c)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jbsmsw_dca_biq", &x, 0, 4, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs.iter().map(|l| l.i).collect::<Vec<_>>()), (1, vec![0, 2, 4]));
        assert!(t[0].open && crate::trade_validation::check(&t, 0, 4, 0.).is_ok());
        assert!((t[0].ret(0.) - 2.0 / 3.0).abs() < 1e-12); // value over money invested: (20/10 + 20/10 + 20/20)/3 - 1
    }
    #[test]
    fn three_six_ten_buys_the_open_after_the_cross_and_trails_after_the_goal() {
        // flat, one up close (3 and 6 above 10), then a run to +30% and a fall through 85% of the high
        let closes = [10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 10., 11., 11., 14., 9.];
        let r: Vec<Row> = closes.iter().enumerate().map(|(i, &c)| row(format!("2000-01-{:02}", i + 1), c, c)).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("jbsmsw_3610_parabolic", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (12, 14, 9.)); // gap through 14 * 0.85 fills at the open
    }
}
