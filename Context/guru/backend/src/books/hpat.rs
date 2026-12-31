//! Robert Kinsman, "Hidden Patterns: Power Money in the Stock Market" (SPAR), ch.2 book pp.20-29 (catalogue D054028, scanned; page images read).
//! Breadth = 75/25 smoothing of daily NYSE net advances (ADS); LTMAX / LTMIN = 20-day high / low of ADS, STMAX = 5-day high, Absolute = LTMAX - LTMIN.
//! Cards: the "dip" buy and the "waterfall" buy. The thrust, major and sell patterns rest on tests the book does not print, so they are not built.
//! R4 #1329 adds the low-risk and "believe" breadth buys, the stopper breakout and the STIR rate trend (lane K1; reference authors/conv-1123/codes-hpat).
//! The long-term sell (pdf 21, 24) is held: literal reading misses June 1977 and fires far more often than the book records.
//! Lane K4 (23 Dec 2026). Independent check authors/code-1123/k4hpat/hpat_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hpat";
const DIP: &str = "hpat_dip";
const FALL: &str = "hpat_waterfall";
const LOW: &str = "hpat_lowrisk";
const BEL: &str = "hpat_believe";
const STOP: &str = "hpat_stopper";
const STIR: &str = "hpat_stir";
pub fn reviewed(id: &str) -> bool { [DIP, FALL, LOW, BEL, STOP, STIR].contains(&id) }

const LOW_NOTE: &str = "[4 counted unstated readings] (1) a low is a reading under the day before and not over the day after, so the buy is that next day's close; (2) rebound lows at -200 or above are not counted (p. 61 of the scan says so, p. 64 reads differently); (3) the book lets a forming waterfall pattern make the buy instead: not applied, that pattern does not reproduce; (4) held 25 sessions. A straight plunge is a fall from a positive reading with no rising day. Against the book's 11 listed months (1973-1990) it signals 10 and no other month from 1972 to 1993; September 1986 is missed (the line reaches -649; the book lists it as -650). UNVERIFIED. NYSE breadth, US indices only; declared adaptation: NDX and DJI as well as the S&P 500.";
const BEL_NOTE: &str = "[2 counted unstated readings] (1) the high is the last reading before the first lower one, so the printed 'second day after the high' is the second breadth day after it; (2) held 25 sessions. The optional second buy at the next dip is not built. On the book's list of months the rule signals October 1974, January 1975, January 1976, August and October 1982 and August 1984 and nothing else up to 1994; it misses 1991 (+647), where the line was last negative more than 10 sessions before the high. UNVERIFIED. US indices only.";
const STOP_NOTE: &str = "[4 counted unstated readings] (1) the pattern lasts while the 20-day minimum is above zero and its range is the index's daily high and low over those days; (2) the 2% break is judged on the close, from the day after the pattern ends; (3) a new pattern replaces one still waiting; (4) held 25 sessions. Against Table 2-2 (26 occurrences, 1972-1994) the breadth test finds all 26 and 7 more (March 1974, December 1976, May 1978, March 1979, May 1980, September 1982, July 1985). The book itself calls this pattern far looser than its others. UNVERIFIED. US indices only.";
const STIR_NOTE: &str = "[3 counted unstated readings] (1) a week's bill and fed funds figures are the averages of its daily values on bill trading days, the bill average turned into the 91-day coupon-equivalent yield, and the discount rate is the one in force at the week's end; (2) long while STIR is under its 45-week average, flat while over; (3) a week's reading is acted on at the first close of the next week. The average includes the latest week. The 33-week form needs 'fast-moving' rates, which the book does not define. A state already standing at the first bar of the price data is not entered. The book says STIR turned up in mid-April 1987; this computation turns at the end of April. After 2003 the discount rate series is the primary credit rate. UNVERIFIED. US indices only.";

const DIP_NOTE: &str = "[4 counted unstated readings, one per item] (1) the smoothed line and its highs and lows are read as whole issues (rounded); (2) 'a week's high' of the five-day maximum is its highest value of the last five sessions, today included; (3) the trade is held 25 sessions (the book measures results one month, three months, seven months and to the next sell; the sell patterns are not fully printed); (4) the trigger is fixed at 550, although the book's statistical notes scale it with trading activity (550 to 579 from 1994). The wait for the first up day has no limit and the fill is that day's close. Declared adaptation: the book uses the S&P 500 only; NDX and DJI are also admitted here. Engine-wide (labelled, not counted): the smoothed line starts from the average of the first five days of the loaded data; a new signal is ignored while a trade is open; no costs. The default run starts with the breadth data (SPX 1983, DJI 1970) and ends 2020-02-10. The book says the pattern has 11 computer tests and describes these; on 1972-1991 S&P 500 data the described tests give 8 signals, all on dates the book lists among its 13. UNVERIFIED. NYSE advances and declines, US indices only.";
const FALL_NOTE: &str = "Not offered as a test. The book says this pattern rejected December 1973; every literal reading of its 20-day and 10-session windows still fires on 19 December 1973, so the rules as printed do not reproduce the book (R4 #544). The five signals the book lists (1974, 1980, 1981, 1987, 1990) are reproduced within one day. Once armed by the 14% fall, the pattern can wait months for the other tests.";
const FALL_WHY: &str = "the rules as printed also fire in December 1973, which the book says they rejected";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id: &'static str, name: &'static str, status: Status, rules: &'static [&'static str], notes: &'static str| StrategyDef { id, name, group: "Kinsman stock pattern recognition (SPAR)",
        session: 0, dir: "Long", status, needs_volume: false, needs_vix: false, needs_series: &["NYSE_ADV", "NYSE_DECL"], book: BOOK, rules, notes, claim: None };
    vec![
        mk(DIP, "SPAR dip buy: smoothed NYSE breadth range rises above 550 on a falling low, buy the first up day", Status::Live, &[
            "F|\"calculate the average of five days of net advance-decline results and give it a weight of 75 percent. Then add the next day's net A-D to it with a 25 percent weight\" (ADS); Absolute = 20-day maximum minus 20-day minimum, buy precondition: it rises above 550 after being below that level 20 days earlier",
            "F|\"On the first day of the precondition, the dip pattern requires the 20-day smoothed breadth minimum (LTMIN) line to decline ... Then it requires the five-day maximum (STMAX) line to be either positive and at a week's high or equal to it, or that the 20-day maximum (LTMAX) line be contrarily down that day ... SPAR checks the absolute level to verify that it has not fallen in any of the prior eight days\"",
            "E|\"the buy signal is triggered on the first up day in the S&P 500 after the tests are met\"",
            "X|Held 25 sessions (the book's one-month measure; an unstated choice)"], DIP_NOTE),
        mk(LOW, "SPAR low-risk buy: smoothed NYSE breadth spikes to -650 or lower, buy after higher lows", Status::Live, &[
            "F|\"ADS must generate a spike low below -650 after having retreated from a positive reading without an uptick day\"",
            "E|\"buy when ADS has set two additional lows that are both higher than the low-risk qualifier and both are below -200\"; after any other path \"make a trading buy only after the third rising low\"",
            "X|Held 25 sessions (an unstated choice)"], LOW_NOTE),
        mk(BEL, "SPAR believe buy: smoothed NYSE breadth runs from below zero to +625, buy the second day after its high", Status::Live, &[
            "F|\"ADS reach a +625 level or greater, and ... there must be fast run-up to the high with ADS at a negative level within 10 trading days prior to the spike\"",
            "E|\"Buy the second day after the ADS high is set\"",
            "X|Held 25 sessions (an unstated choice)"], BEL_NOTE),
        StrategyDef { dir: "Long/Short", ..mk(STOP, "SPAR stopper breakout: the 20-day breadth minimum turns positive, trade a 2% break of the range", Status::Live, &[
            "F|\"It first requires that the minimum line move into positive territory\"; \"we note the S&P high and low during the pattern\"",
            "E|\"Any S&P move greater than 2 percent outside the high-low range qualifies\" within the following eight trading weeks, in the direction of the move",
            "X|Held 25 sessions (an unstated choice)"], STOP_NOTE) },
        StrategyDef { needs_series: &["DTB3", "DFF", "BOU_DISCOUNT"], ..mk(STIR, "Kinsman rate trend (STIR): long while short rates are under their 45-week average", Status::Live, &[
            "F|\"STIR is calculated by averaging the weekly 90-day T-bill coupon equivalent yield with the weekly average federal funds rate and multiplying the result by the Federal Reserve Board (FRB) discount rate\"",
            "E|\"Movements of STIR above and below its 33- and 45-week moving averages (MA's) call the rate trends\": long when STIR moves below its 45-week average",
            "X|Flat when STIR moves above the average"], STIR_NOTE) },
        mk(FALL, "SPAR waterfall buy: after a 14% fall in 30 sessions, buy when smoothed NYSE breadth stabilises", Status::NotTestable(FALL_WHY), &[
            "F|\"a 14 percent or greater decline in the S&P 500 from its high within 30 sessions\"",
            "E|\"on the buy day the LTMIN line must be above its 20-day minimum, and that its level of four days earlier is less than or equal to the current reading. Then, the Absolute line must be at least 50 points above its minimum of the past 10 sessions, and the LTMAX line must exactly equal its level of four days earlier\"",
            "X|Held 25 sessions (the book's one-month measure; an unstated choice)"], FALL_NOTE),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        DIP => Some(("hpat_dip", "SPAR dip buy", "trigger 550, 25-session hold")),
        FALL => Some(("hpat_waterfall", "SPAR waterfall buy", "14% in 30 sessions, 25-session hold")),
        LOW => Some(("hpat_lowrisk", "SPAR low-risk buy", "-650 spike, higher lows below -200, 25-session hold")),
        BEL => Some(("hpat_believe", "SPAR believe buy", "+625 high, second day after, 25-session hold")),
        STOP => Some(("hpat_stopper", "SPAR stopper breakout", "2% break within 40 sessions, 25-session hold")),
        STIR => Some(("hpat_stir", "Kinsman STIR rate trend", "45-week average")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let hold = p("hold", "Sessions held (25 = one month; the book also shows 65-70 and 125-130)", 25., 5., 252., 1.);
    match id {
        DIP => Some(vec![p("level", "Breadth range trigger (printed 550)", 550., 300., 900., 10.), hold]),
        FALL => Some(vec![p("drop", "Index decline % (printed 14)", 14., 5., 30., 1.), p("window", "Decline window, sessions (printed 30)", 30., 10., 90., 1.),
            p("rise", "Range points above its 10-session low (printed 50)", 50., 0., 200., 5.), hold]),
        LOW => Some(vec![p("level", "Qualifying spike low (printed -650)", -650., -1200., -300., 10.), hold]),
        BEL => Some(vec![p("level", "Qualifying high (printed +625)", 625., 300., 900., 5.), hold]),
        STOP => Some(vec![p("pct", "Break beyond the pattern range, % (printed 2)", 2., 0.5, 10., 0.5), hold]),
        STIR => Some(vec![p("weeks", "Moving average, weeks (printed 45)", 45., 10., 104., 1.)]),
        _ => None,
    }
}

/// One breadth day: chart bar, smoothed line (whole issues), its 20-day high and low, 5-day high, and the range.
struct Day { bar: usize, ads: f64, lt_max: f64, lt_min: f64, st_max: f64, range: f64 }

/// `whole`: round the line to whole issues (the dip and waterfall cards); the R4 #1329 cards read it as computed.
fn breadth(adv: &[f64], dec: &[f64], to: usize, whole: bool) -> Vec<Day> {
    let (mut raw, mut ads, mut days) = (0.0, Vec::<f64>::new(), Vec::new());
    let mut n = 0;
    for bar in 0..=to {
        let net = adv[bar] - dec[bar];
        if !net.is_finite() { continue; }
        n += 1;
        if n < 5 { raw += net; continue; }
        raw = if n == 5 { (raw + net) / 5.0 } else { 0.75 * raw + 0.25 * net };
        ads.push(if whole { (raw + 0.5).floor() } else { raw });
        let m = ads.len();
        if m < 20 { continue; }
        let max = |w: &[f64]| w.iter().copied().fold(f64::MIN, f64::max);
        let lt_max = max(&ads[m - 20..]);
        let lt_min = ads[m - 20..].iter().copied().fold(f64::MAX, f64::min);
        days.push(Day { bar, ads: ads[m - 1], lt_max, lt_min, st_max: max(&ads[m - 5..]), range: lt_max - lt_min });
    }
    days
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    if id == STIR { return Some(stir(x, from, to, g("weeks").round().max(2.0) as usize)); }
    let (Some(adv), Some(dec)) = (x.series("NYSE_ADV"), x.series("NYSE_DECL")) else { return Some(vec![]) };
    let c = &x.c;
    // R4 #933: the breadth line runs over its own history; a day's `bar` counts from `past` bars before bar 0
    let (past, ad) = super::history(x, &["NYSE_ADV", "NYSE_DECL"]).unwrap_or_else(|| (0, vec![adv.to_vec(), dec.to_vec()]));
    let days = breadth(&ad[0], &ad[1], past + to, id == DIP || id == FALL);
    let hold = g("hold").round().max(1.0) as usize;
    // signal[bar] = +1 buy / -1 sell short, filled at this bar's close.
    let mut signal = vec![0i8; to + 1];
    let buy = |signal: &mut Vec<i8>, bar: usize| if bar >= past { signal[bar - past] = 1; };
    if id == LOW {
        let level = g("level");
        // (qualifying low, the fall into it was straight from above zero, rebound lows counted)
        let mut q: Option<(f64, bool, usize)> = None;
        for j in 2..days.len() {
            let (v, p1) = (days[j].ads, days[j - 1].ads);
            if v <= level && q.map_or(p1 > level, |q| v < q.0) {
                let mut m = j;
                while m > 0 && days[m - 1].ads >= days[m].ads { m -= 1; }
                q = Some((v, days[m].ads > 0.0, 0));
                continue;
            }
            let Some((low, straight, n)) = q else { continue };
            if p1 < days[j - 2].ads && p1 <= v && p1 > low && p1 < -200.0 {
                if n + 1 == if straight { 2 } else { 3 } { buy(&mut signal, days[j].bar); q = None; } else { q = Some((low, straight, n + 1)); }
            }
        }
    } else if id == BEL {
        let level = g("level");
        for j in 11..days.len().saturating_sub(1) {
            let h = days[j - 1].ads; // the high is set on day j, the first lower reading
            if h >= level && days[j].ads < h && days[j - 2].ads <= h && days[j - 11..j - 1].iter().any(|d| d.ads < 0.0) { buy(&mut signal, days[j + 1].bar); }
        }
    } else if id == STOP {
        let pct = g("pct") / 100.0;
        let (mut run, mut wait): (Option<(f64, f64)>, Option<(f64, f64, usize)>) = (None, None);
        for d in &days {
            if d.bar < past { continue; }
            let i = d.bar - past;
            if let Some((hi, lo, end)) = wait {
                if i > end { wait = None; }
                else if c[i] > hi * (1.0 + pct) { signal[i] = 1; wait = None; }
                else if c[i] < lo * (1.0 - pct) { signal[i] = -1; wait = None; }
            }
            if d.lt_min > 0.0 {
                let (hi, lo) = run.unwrap_or((f64::MIN, f64::MAX));
                run = Some((hi.max(x.h[i]), lo.min(x.l[i])));
                wait = None;
            } else if let Some((hi, lo)) = run.take() {
                wait = Some((hi, lo, i + 40));
            }
        }
    } else if id == DIP {
        let level = g("level");
        let pre = |k: usize| days[k].range > level && days[k - 20].range < level;
        for k in 21..days.len() {
            let d = &days[k];
            let week = days[k - 4..=k].iter().all(|w| d.st_max >= w.st_max);
            let ok = pre(k) && !pre(k - 1)
                && d.lt_min < days[k - 1].lt_min
                && ((d.st_max > 0.0 && week) || d.lt_max < days[k - 1].lt_max)
                && (k - 8..k).all(|j| days[j].range >= days[j - 1].range);
            if !ok || d.bar < past { continue; }
            // first up close of the index after the setup day
            if let Some(i) = (d.bar - past + 1..=to).find(|&i| c[i] > c[i - 1]) { signal[i] = 1; }
        }
    } else {
        let (drop, window, rise) = (g("drop") / 100.0, g("window").round().max(1.0) as usize, g("rise"));
        let (mut armed, mut k) = (false, days.partition_point(|d| d.bar < past));
        for i in 0..=to {
            if i + 1 >= window && c[i] / c[i + 1 - window..=i].iter().copied().fold(f64::MIN, f64::max) - 1.0 <= -drop { armed = true; }
            if k >= days.len() || days[k].bar != past + i { continue; }
            let j = k;
            k += 1;
            if !armed || j < 19 { continue; }
            let d = &days[j];
            if d.lt_min > days[j - 19..=j].iter().map(|w| w.lt_min).fold(f64::MAX, f64::min)
                && days[j - 4].lt_min <= d.lt_min
                && d.lt_max == days[j - 4].lt_max
                && d.range >= days[j - 10..j].iter().map(|w| w.range).fold(f64::MAX, f64::min) + rise
            {
                armed = false;
                if i < to { signal[i + 1] = 1; }
            }
        }
    }
    let mut out = vec![];
    let mut cur: Option<(usize, f64)> = None;
    for i in from..=to {
        if let Some((e, d)) = cur {
            if i >= e + hold { out.push(trade(c, e, i, d, false, "holding period ended")); cur = None; }
            continue;
        }
        if signal[i] != 0 { cur = Some((i, signal[i] as f64)); }
    }
    if let Some((e, d)) = cur { out.push(trade(c, e, to, d, true, "open")); }
    Some(out)
}

fn trade(c: &[f64], e: usize, exit_i: usize, dir: f64, open: bool, reason: &str) -> Trade {
    Trade { dir, legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i, exit_px: c[exit_i], reason: reason.into(), entry_kind: "close", signal_i: exit_i, open, exits: vec![] }
}

/// Long (1) or flat (0) per row of `week`: each finished week's STIR against its average, known from the next week's first row.
fn stir_states(week: &[i64], bill: &[f64], funds: &[f64], disc: &[f64], n: usize) -> Vec<i8> {
    let (mut state, mut out, mut weekly) = (0i8, Vec::with_capacity(week.len()), Vec::<f64>::new());
    let mean = |v: &[f64]| { let f: Vec<f64> = v.iter().copied().filter(|v| v.is_finite()).collect(); f.iter().sum::<f64>() / f.len() as f64 };
    let mut start = 0;
    for i in 0..week.len() {
        if i > 0 && week[i] != week[i - 1] {
            let d = mean(&bill[start..i]) / 100.0;
            let ce = 100.0 * 365.0 * d / (360.0 - 91.0 * d);
            let rate = disc[start..i].iter().rev().copied().find(|v| v.is_finite()).unwrap_or(f64::NAN);
            let v = (ce + mean(&funds[start..i])) / 2.0 * rate;
            if v.is_finite() {
                weekly.push(v);
                if weekly.len() >= n {
                    let avg = weekly[weekly.len() - n..].iter().sum::<f64>() / n as f64;
                    if v < avg { state = 1 } else if v > avg { state = 0 }
                }
            }
            start = i;
        }
        out.push(state);
    }
    out
}

fn stir(x: &Ctx, from: usize, to: usize, n: usize) -> Vec<Trade> {
    let names = ["DTB3", "DFF", "BOU_DISCOUNT"];
    let Some((past, cols)) = super::history(x, &names) else { return vec![] };
    let week: Vec<i64> = super::history_dates(x, "DTB3").iter().take(past + to + 1).map(|d| (crate::day_number(d) + 3).div_euclid(7)).collect();
    let end = week.len();
    let t = super::past_targets(stir_states(&week, &cols[0][..end], &cols[1][..end], &cols[2][..end], n), past, from);
    let (mut out, mut cur) = (vec![], None);
    for i in from..=to {
        match cur {
            None if t[i] == 1 => cur = Some(i),
            Some(e) if t[i] == 0 => { out.push(trade(&x.c, e, i, 1., false, "rates turned up")); cur = None; }
            _ => {}
        }
    }
    if let Some(e) = cur { out.push(trade(&x.c, e, to, 1., true, "open")); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx_run(id: &str, n: usize) -> Vec<(usize, usize)> {
        let r = super::super::sctraub::tests::bars(3000);
        let mut x = Ctx::new(&r, &r, &[]);
        let net: Vec<f64> = (0..3000).map(|i| 900.0 * (i as f64 * 0.11).sin() + 500.0 * (i as f64 * 0.73).sin()).collect();
        x.extra.insert("NYSE_ADV".into(), net.iter().map(|v| 1500.0 + v / 2.0).collect());
        x.extra.insert("NYSE_DECL".into(), net.iter().map(|v| 1500.0 - v / 2.0).collect());
        for (k, a) in [("DTB3", 0.02), ("DFF", 0.02), ("BOU_DISCOUNT", 0.011)] { x.extra.insert(k.into(), (0..3000).map(|i| 4.0 + (i as f64 * a).sin()).collect()); }
        let p = Params::from([("level".to_string(), 550.0), ("drop".to_string(), 5.0)]);
        run(id, &x, 0, n - 1, &p).unwrap().iter().filter(|t| !t.open).map(|t| (t.legs[0].i, t.exit_i)).collect()
    }

    #[test]
    fn stir_is_long_from_the_week_after_rates_fall() {
        let week = [1, 1, 2, 2, 3, 3, 4, 5];
        let v = [5., 5., 5., 5., 3., 3., 8., 8.];
        assert_eq!(stir_states(&week, &v, &v, &[1.; 8], 2), vec![0, 0, 0, 0, 0, 0, 1, 0]);
    }

    #[test]
    fn no_look_ahead_and_needs_breadth() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        for id in [DIP, FALL, LOW, BEL, STOP, STIR] {
            assert!(run(id, &x, 0, 299, &Params::new()).unwrap().is_empty(), "no breadth -> no trades");
            let full = ctx_run(id, 3000);
            let cut = ctx_run(id, 1500);
            assert_eq!(cut[..], full[..cut.len()], "{id}: earlier trades must not depend on later bars");
        }
        assert!(run("hpat_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: the patterns are read on the S&P 500; indices only.
pub fn index_only() -> &'static str { "Robert Kinsman, Hidden Patterns (SPAR) ch.2: stock-market timing patterns on NYSE breadth, measured on the S&P 500; run on actual indices only; UNVERIFIED" }
