//! Robert Kinsman, "Hidden Patterns: Power Money in the Stock Market" (SPAR), ch.2 book pp.20-29 (catalogue D054028, scanned; page images read).
//! Breadth = 75/25 smoothing of daily NYSE net advances (ADS); LTMAX / LTMIN = 20-day high / low of ADS, STMAX = 5-day high, Absolute = LTMAX - LTMIN.
//! Cards: the "dip" buy and the "waterfall" buy. The thrust, major and sell patterns rest on tests the book does not print, so they are not built.
//! Lane K4 (23 Dec 2026). Independent check authors/code-1123/k4hpat/hpat_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "hpat";
const DIP: &str = "hpat_dip";
const FALL: &str = "hpat_waterfall";
pub fn reviewed(id: &str) -> bool { id == DIP || id == FALL }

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
        _ => None,
    }
}

/// One breadth day: chart bar, smoothed line (whole issues), its 20-day high and low, 5-day high, and the range.
struct Day { bar: usize, lt_max: f64, lt_min: f64, st_max: f64, range: f64 }

fn breadth(adv: &[f64], dec: &[f64], to: usize) -> Vec<Day> {
    let (mut raw, mut ads, mut days) = (0.0, Vec::<f64>::new(), Vec::new());
    let mut n = 0;
    for bar in 0..=to {
        let net = adv[bar] - dec[bar];
        if !net.is_finite() { continue; }
        n += 1;
        if n < 5 { raw += net; continue; }
        raw = if n == 5 { (raw + net) / 5.0 } else { 0.75 * raw + 0.25 * net };
        ads.push((raw + 0.5).floor());
        let m = ads.len();
        if m < 20 { continue; }
        let max = |w: &[f64]| w.iter().copied().fold(f64::MIN, f64::max);
        let lt_max = max(&ads[m - 20..]);
        let lt_min = ads[m - 20..].iter().copied().fold(f64::MAX, f64::min);
        days.push(Day { bar, lt_max, lt_min, st_max: max(&ads[m - 5..]), range: lt_max - lt_min });
    }
    days
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    let (Some(adv), Some(dec)) = (x.series("NYSE_ADV"), x.series("NYSE_DECL")) else { return Some(vec![]) };
    let c = &x.c;
    // R4 #933: the breadth line runs over its own history; a day's `bar` counts from `past` bars before bar 0
    let (past, ad) = super::history(x, &["NYSE_ADV", "NYSE_DECL"]).unwrap_or_else(|| (0, vec![adv.to_vec(), dec.to_vec()]));
    let days = breadth(&ad[0], &ad[1], past + to);
    let hold = g("hold").round().max(1.0) as usize;
    // signal[bar] = a buy fills at this bar's close.
    let mut signal = vec![false; to + 1];
    if id == DIP {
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
            if let Some(i) = (d.bar - past + 1..=to).find(|&i| c[i] > c[i - 1]) { signal[i] = true; }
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
                if i < to { signal[i + 1] = true; }
            }
        }
    }
    let trade = |e: usize, exit_i: usize, open: bool| Trade { dir: 1., legs: vec![Leg { i: e, px: c[e], w: 1. }], exit_i, exit_px: c[exit_i], reason: if open { "open".into() } else { "holding period ended".into() }, entry_kind: "close", signal_i: e, open, exits: vec![] };
    let mut out = vec![];
    let mut cur: Option<usize> = None;
    for i in from..=to {
        if let Some(e) = cur {
            if i >= e + hold { out.push(trade(e, i, false)); cur = None; }
            continue;
        }
        if signal[i] { cur = Some(i); }
    }
    if let Some(e) = cur { out.push(trade(e, to, true)); }
    Some(out)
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
        let p = Params::from([("level".to_string(), 550.0), ("drop".to_string(), 5.0)]);
        run(id, &x, 0, n - 1, &p).unwrap().iter().filter(|t| !t.open).map(|t| (t.legs[0].i, t.exit_i)).collect()
    }

    #[test]
    fn no_look_ahead_and_needs_breadth() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        for id in [DIP, FALL] {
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
