//! George Angell, Small Stocks for Big Profits (Wiley 2008), D044738. Long side only ("you are better off sticking with the long side", ch.3), US and Indian stocks.
//! Lane K2, R4 #1269, READ2 rows 5712-5736 marked CODE/VARIANT. Page numbers are the PDF pages of the share copy. The held catalogue entry gassp_strategies stays in gangell.rs.
use crate::connors::{dm_gt, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gassp";
const GROUP: &str = "Angell · Small Stocks for Big Profits";
const FAMILY: &str = "Angell small stocks";

const CARDS: [(&str, &str, bool, &[&str], &str); 8] = [
    ("gassp_new_low_close_high", "New 52-week low closing near the high of the day: buy", false,
        &["E|\"The stock makes a one-day new low and closes at the top of the day's range\" (p.115); the same at a 52-week low (p.60); \"closed near the higher end of its range\" (selling climax, p.96)",
          "E|Option vol_mult: \"the volume on the bottom day typically doubles or even triples normal daily volume\" (p.59)",
          "X|\"That low must hold\" (p.74): stop at the signal day's low; otherwise out at the close after the holding time"],
        "[4 counted unstated choices; UNVERIFIED] (1) 'top of the range' = close in the upper quarter (top, 75%); (2) the stop at the signal day's low (printed for the key reversal, p.74); (3) holding time 63 sessions (no profit exit printed; 'within three months' p.58); (4) 'new low' = below the lowest low of the previous 252 sessions. Entry at the next open (no fill printed). Volume option: at least vol_mult times the previous 50-day average (0 = off, default). One position at a time."),
    ("gassp_key_reversal", "Key reversal: run of lower lows, close on the high, 2x volume: buy", true,
        &["E|\"New lows occurring day after day and then, finally, one last killer move to the downside ... If the stock can close on its high after a sharp run to new low ground, you have ... a key reversal day\" (p.74)",
          "E|Volume 2 to 3 times normal (p.74, p.59)",
          "X|\"That low must hold\" (p.74): stop at the signal day's low; otherwise out at the close after the holding time"],
        "[4 counted unstated choices; UNVERIFIED] (1) run = 3 lower lows in a row, the signal day included; (2) 'close on its high' = close in the top tenth of the range; (3) holding time 63 sessions (no profit exit printed); (4) normal volume = the previous 50-day average. Volume multiple 2 (printed 2 to 3). Entry at the next open. One position at a time."),
    ("gassp_seasonal_low_price", "Low-priced stock near its 52-week low, bought mid-October to mid-December, sold in January", false,
        &["E|Buy low-priced stocks near their 52-week lows between mid-October and mid-December (pp.120-122)",
          "X|\"Sell in January\" (p.122)"],
        "[4 counted unstated choices; UNVERIFIED] (1) low-priced = close under 10 in the stock's currency (the price is split-adjusted, so a later split makes an old price look low: a bias in favour of the card; for Indian stocks set max_price yourself); (2) near the low = within 10% of the lowest low of 252 sessions; (3) 'sell in January' = the last close of January; (4) mid-month = the 15th. The first qualifying close of a season buys at the next open."),
    ("gassp_osc5", "5-day oscillator: buy above 70, sell below 30", false,
        &["E|X = highest high of 5 days - open 5 days back; Y = last close - lowest low of 5 days; (X+Y) x 100 / ((HH - LL) x 2); \"readings above 70 are considered bullish\" (p.127)",
          "X|\"below 30 are considered bearish\" (p.127): sell (the opposite level as the exit, R4 #1269)"],
        "[1 counted unstated choice; UNVERIFIED] The bearish reading is the exit (the book calls it bearish, not an exit order). Long only. Both orders at the next open (no fill printed)."),
    ("gassp_pivot_breakout", "Pivot breakout numbers: buy stop at 2X - low, sell stop at 2X - high", false,
        &["E|X = (high + low + close) / 3; buy above 2X - day's low (p.128)", "X|Sell below 2X - day's high (p.128), the numbers renewed every day"],
        "[1 counted unstated choice; UNVERIFIED] Numbers from the previous day, resting stop orders, a gap fills at the open. If the entry day also trades to the sell level the daily bar does not give the order: counted as stopped that day."),
    ("gassp_strength_climax", "One-day strength below 25: selling-climax buy, 5-day range stops", false,
        &["E|(close - low) x 100 / (high - low); a selling climax is \"when the 1-day strength number falls under 25 percent\" (p.129)",
          "X|Stop 50% of the 5-day average range below the low of the day; trailing stop about 65% of the range, only raised (p.136)"],
        "[3 counted unstated choices; UNVERIFIED] (1) entry at the next open; (2) 'the low of the day' for the first stop = the signal day's low; (3) the trail is set 65% of the 5-day average range under each completed day's low."),
    ("gassp_weekday_strength", "Weekday filter on one-day strength (Mon <10 ... Fri <17.5), 5-day range stops", false,
        &["E|Buy day Monday: prior 1-day strength below 10; Tuesday 25; Wednesday 12.5; Thursday 14; Friday 17.5 (p.131)", "E|Option: \"purchase at the prior day's lows\" (p.132)",
          "X|Stop 50% of the 5-day average range below the low of the day; trailing about 65%, only raised (p.136)"],
        "[3 counted unstated choices; UNVERIFIED] (1) entry at the next open (option limit = 1: day limit at the prior low); (2) first stop under the signal day's low; (3) trail 65% of the 5-day average range under each completed day's low. With the limit order a day that also reaches the stop is counted as stopped."),
    ("gassp_weekday_osc", "Weekday filter on the 5-day oscillator, 5-day range stops", false,
        &["E|Buy day Monday: any reading; Tuesday below 50; Wednesday below 42; Thursday below 42; Friday above 42 (p.131)",
          "X|Stop 50% of the 5-day average range below the low of the day; trailing about 65%, only raised (p.136)"],
        "[3 counted unstated choices; UNVERIFIED] (1) entry at the next open; (2) first stop under the signal day's low; (3) trail 65% of the 5-day average range under each completed day's low."),
];

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|&(id, name, vol, rules, notes)| StrategyDef { id, name, group: GROUP, session: 0, dir: "Long", status: Status::Live,
        needs_volume: vol, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None }).collect()
}
fn mine(id: &str) -> bool { CARDS.iter().any(|c| c.0 == id) }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { mine(id).then_some(("gassp", FAMILY, "daily stock rules")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !mine(id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let top = |d| p("top", "Close at least this high in the day's range (%)", d, 50., 100., 5.);
    let hold = p("hold", "Sessions held", 63., 5., 250., 1.);
    let vm = |d, min| p("vol_mult", "Volume at least this multiple of the previous 50-day average (0 = off)", d, min, 5., 0.5);
    Some(match id {
        "gassp_new_low_close_high" => vec![top(75.), hold, vm(0., 0.)],
        "gassp_key_reversal" => vec![p("run", "Lower lows in a row", 3., 1., 10., 1.), top(90.), hold, vm(2., 1.)],
        "gassp_seasonal_low_price" => vec![p("max_price", "Close under (stock's currency)", 10., 1., 100., 1.), p("near", "Within this % of the 52-week low", 10., 0., 50., 5.)],
        "gassp_weekday_strength" => vec![p("limit", "1 = day limit at the prior day's low instead of the next open", 0., 0., 1., 1.)],
        _ => vec![],
    })
}

/// (close - low) x 100 / (high - low), p.129.
fn strength(x: &Ctx, t: usize) -> f64 { (x.c[t] - x.l[t]) * 100. / (x.h[t] - x.l[t]) }
/// p.127, over the five sessions ending at t (t >= 4).
fn osc5(x: &Ctx, t: usize) -> f64 {
    let hh = x.h[t - 4..=t].iter().copied().fold(f64::MIN, f64::max);
    let ll = x.l[t - 4..=t].iter().copied().fold(f64::MAX, f64::min);
    ((hh - x.o[t - 4]) + (x.c[t] - ll)) * 100. / ((hh - ll) * 2.)
}
fn below(v: f64, level: f64) -> bool { dm_gt(level, v, level) }
/// 0 = Sunday.
fn weekday(x: &Ctx, t: usize) -> u32 { super::cbpst::weekday(&x.r[t].date) }

/// Signal read on bar t: (entry bar t+1, price, kind).
fn entry(id: &str, x: &Ctx, t: usize, p: &Params) -> Option<(usize, f64, &'static str)> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let e = t + 1;
    let open = (e, x.o[e], "open");
    let top = |d: f64| { let cut = g("top", d); x.h[t] > x.l[t] && !below(strength(x, t), cut) };
    let volume = |m: f64| m <= 0. || (t >= 50 && {
        let v: Option<f64> = x.r[t - 50..t].iter().map(|r| r.volume).sum();
        matches!((x.r[t].volume, v), (Some(now), Some(sum)) if sum > 0. && now >= m * sum / 50.)
    });
    let low252 = || x.l[t - 252..t].iter().copied().fold(f64::MAX, f64::min);
    match id {
        "gassp_new_low_close_high" => (t >= 252 && x.l[t] < low252() && top(75.) && volume(g("vol_mult", 0.))).then_some(open),
        "gassp_key_reversal" => {
            let run = g("run", 3.).max(1.) as usize;
            (t >= run && (t + 1 - run..=t).all(|i| x.l[i] < x.l[i - 1]) && top(90.) && volume(g("vol_mult", 2.))).then_some(open)
        }
        "gassp_seasonal_low_price" => {
            let md = x.r[t].date.get(5..)?;
            let low = low_252_incl(x, t)?;
            (("10-15"..="12-15").contains(&md) && x.c[t] < g("max_price", 10.) && !below(low * (1. + g("near", 10.) / 100.), x.c[t])).then_some(open)
        }
        "gassp_osc5" => (t >= 4 && dm_gt(osc5(x, t), 70., 70.)).then_some(open),
        "gassp_pivot_breakout" => {
            let level = 2. * (x.h[t] + x.l[t] + x.c[t]) / 3. - x.l[t];
            (x.h[t] > x.l[t] && x.h[e] > level).then_some((e, x.o[e].max(level), "stop"))
        }
        "gassp_strength_climax" => (t >= 4 && x.h[t] > x.l[t] && below(strength(x, t), 25.)).then_some(open),
        "gassp_weekday_strength" => {
            let level = match weekday(x, e) { 1 => 10., 2 => 25., 3 => 12.5, 4 => 14., 5 => 17.5, _ => return None };
            if !(t >= 4 && x.h[t] > x.l[t] && below(strength(x, t), level)) { return None; }
            if g("limit", 0.) < 0.5 { return Some(open); }
            (x.l[e] <= x.l[t]).then_some((e, x.o[e].min(x.l[t]), "limit"))
        }
        "gassp_weekday_osc" => {
            if t < 4 { return None; }
            let v = osc5(x, t);
            match weekday(x, e) { 1 => true, 2 => below(v, 50.), 3 | 4 => below(v, 42.), 5 => dm_gt(v, 42., 42.), _ => false }.then_some(open)
        }
        _ => None,
    }
}
fn low_252_incl(x: &Ctx, t: usize) -> Option<f64> { (t >= 251).then(|| x.l[t - 251..=t].iter().copied().fold(f64::MAX, f64::min)) }
/// 5-day average range ending at t.
fn range5(x: &Ctx, t: usize) -> f64 { (t - 4..=t).map(|i| x.h[i] - x.l[i]).sum::<f64>() / 5. }

/// Exit of a position opened on bar e from the signal of bar e-1: (exit bar, price, reason, signal bar of the exit).
fn exit(id: &str, x: &Ctx, e: usize, to: usize, p: &Params) -> Option<(usize, f64, &'static str, usize)> {
    let s = e - 1;
    match id {
        "gassp_new_low_close_high" | "gassp_key_reversal" => {
            let (stop, last) = (x.l[s], e + p.get("hold").copied().unwrap_or(63.).max(1.) as usize - 1);
            (e..=to).find_map(|i| if x.l[i] <= stop { Some((i, x.o[i].min(stop), "stop at the signal day's low", i)) }
                else { (i >= last).then_some((i, x.c[i], "holding time over", i)) })
        }
        // the first January after the purchase; its last close is known from the calendar
        "gassp_seasonal_low_price" => (e..to).find(|&i| x.r[i].date.get(5..7) == Some("01") && x.r[i + 1].date.get(5..7) != Some("01"))
            .map(|i| (i, x.c[i], "last close of January", i)),
        "gassp_osc5" => (e..to).find(|&i| below(osc5(x, i), 30.)).map(|i| (i + 1, x.o[i + 1], "5-day oscillator below 30", i)),
        "gassp_pivot_breakout" => (e..=to).find_map(|i| {
            let q = i - 1;
            let level = 2. * (x.h[q] + x.l[q] + x.c[q]) / 3. - x.h[q];
            (x.l[i] <= level).then(|| (i, if i == e { level } else { x.o[i].min(level) }, "pivot sell number", i))
        }),
        _ => {
            let mut stop = x.l[s] - 0.5 * range5(x, s);
            for i in e..=to {
                if x.l[i] <= stop {
                    // a purchase at the open or at a limit above the stop: a gap below it on a later day fills at the open
                    let fill = if i == e { stop.min(x.o[i]) } else { x.o[i].min(stop) };
                    return Some((i, fill, "5-day range stop", i));
                }
                stop = stop.max(x.l[i] - 0.65 * range5(x, i));
            }
            None
        }
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !mine(id) { return None; }
    let n = x.r.len();
    if n == 0 || from > to || to >= n { return Some(vec![]); }
    let mut out: Vec<Trade> = Vec::new();
    let mut t = from;
    // signal bar t, entry on t+1 inside the window
    while t < to {
        let Some((e, px, kind)) = entry(id, x, t, p) else { t += 1; continue; };
        let leg = vec![Leg { i: e, px, w: 1. }];
        match exit(id, x, e, to, p) {
            Some((i, exit_px, why, signal_i)) => {
                out.push(Trade { dir: 1., legs: leg, exit_i: i, exit_px, reason: why.into(), entry_kind: kind, signal_i, open: false, exits: vec![] });
                t = i.max(e);
            }
            None => {
                out.push(Trade { dir: 1., legs: leg, exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: kind, signal_i: to, open: true, exits: vec![] });
                break;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(&str, f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().map(|&(d, open, high, low, close)| Row { ticker: "T".into(), date: d.into(), open, high, low, close, volume: Some(100.) }).collect()
    }
    fn go(id: &str, r: &[Row]) -> Vec<(usize, f64, usize, f64, usize)> {
        run(id, &Ctx::new(r, r, &[]), 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| (t.legs[0].i, t.legs[0].px, t.exit_i, t.exit_px, t.signal_i)).collect()
    }
    #[test]
    fn oscillator_matches_the_printed_jdsu_figures() {
        // p.127 lists the newest day first: X = .07, Y = .24, range .48 -> 32%
        let r = rows(&[("2001-01-01", 2.15, 2.22, 2.12, 2.14), ("2001-01-02", 2.15, 2.15, 2.00, 2.02), ("2001-01-03", 2.01, 2.05, 1.74, 1.90), ("2001-01-04", 1.91, 2.01, 1.86, 1.98), ("2001-01-05", 2.00, 2.02, 1.96, 1.98)]);
        assert_eq!(osc5(&Ctx::new(&r, &r, &[]), 4).round(), 32.);
    }
    #[test]
    fn strength_climax_uses_the_range_stop_and_names_the_exit_bar() {
        // five days of range 2; strength 0 on day 4: buy day 5's open 10, stop 8 - 1 = 7, trailed to 9 - 0.65 x 1.9 = 7.765; day 6 trades to 6.5
        let mut v = vec![("2001-01-01", 10., 11., 9., 10.); 4];
        v.extend([("2001-01-05", 10., 10., 8., 8.), ("2001-01-08", 10., 10.5, 9., 10.), ("2001-01-09", 8., 8., 6.5, 7.)]);
        let t = go("gassp_strength_climax", &rows(&v))[0];
        assert_eq!((t.0, t.1, t.2, (t.3 * 1000.).round(), t.4), (5, 10., 6, 7765., 6));
    }
    #[test]
    fn osc5_sells_the_next_open_and_signals_the_bar_before() {
        let v = [("2001-01-01", 10., 11., 9., 10.), ("2001-01-02", 10., 11., 9., 10.), ("2001-01-03", 10., 11., 9., 10.), ("2001-01-04", 10., 11., 9., 10.),
            ("2001-01-05", 10., 12., 10., 12.), ("2001-01-08", 12., 12., 5., 5.), ("2001-01-09", 5., 6., 5., 5.5)];
        assert_eq!(go("gassp_osc5", &rows(&v)), vec![(5, 12., 6, 5., 5)]);
    }
}
