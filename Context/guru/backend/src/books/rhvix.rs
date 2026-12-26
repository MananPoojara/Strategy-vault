//! Russell Rhoads, "Trading VIX Derivatives" (Wiley, 2011), Ch. 9 "The VIX as a Stock Market Indicator", Table 9.4 (text part 16 of the extracted
//! book). Book id `rhvix`. Lane K4 (D080915). Independent check authors/code-1123/K4-d080915-ref.py. Table 9.3 (index and VIX moving
//! averages, lane K2) is `rhvix_ma_vix`; the GLD/VIX ratio (Table 9.9) is `rhvix_gld_vix`. The rules needing VIX futures by expiry or VIX option volume are not coded.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "rhvix";
pub const REVIEWED: &[&str] = &["rhvix_drop1_vixup3", "rhvix_ma_vix", "rhvix_gld_vix"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Adapted: 4 unstated details, R4 #400] Rhoads (Ch. 9, Table 9.4) buys the S&P 500 after a day down 1 percent or more, holds to the next day's close, and adds a filter that the VIX is up at least 3 percent the same day (results in S&P points, 1990-2010, no costs: 921.48 points for the 1 percent drop alone, 120 more with the VIX filter). Unstated choices, numbered singly: (1) 'down 1 percent' is a close-to-close change of -1.0% or worse; (2) 'VIX up at least 3 percent' is the VIX close against the VIX close of the instrument's previous trading day, +3.0% or more; a day without a VIX bar gives no signal; (3) the book holds each signal to the next close: signals on consecutive days are one position that exits at the first close with no signal; (4) one unit, no sizing. Declared, not counted: the book's index is the S&P 500, so SPX (held from 1983) is the default; SPY is the ETF of it, labelled; NIFTY 50 with India VIX (from 2009) is a labelled adaptation. No costs, as in the book. p.vix_pct = 0 gives the unfiltered 'buy daily weakness' variant of the same table. The book's totals are S&P 500 points over October 1990-October 2010 (each signal day one unit, sold at the next close); the K4 reference counts them on SPX: 911.33 points on 655 days for the drop alone against 921.48 printed, 1,064.05 points on 531 days with the VIX filter against 1,060.48 printed. The table's two totals differ by 139 points; the prose says 'about 120'. The card's own run is a percent return, not points.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rhvix_drop1_vixup3", name: "Rhoads: buy the index after a 1% drop when the VIX is up 3%, hold one day", group: "Rhoads · Trading VIX Derivatives · Ch. 9", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"buying the S&P for a one-day hold when the market is down 1 percent was tested. Then doing so only when the VIX had a day where it was higher was added\" (Ch. 9, Table 9.4)",
            "E|\"a filter of the VIX being up at least 3 percent on the same days was tested\" (Ch. 9)",
            "X|\"holding until the next day's close\" (Ch. 9)",
            "F|Published, S&P 500 October 1990 - October 2010, no costs: 921.48 S&P points for buying every 1 percent drop, 1,060.48 with the VIX filter (the prose says about 120 more, the table 139). Counted in points on SPX by the K4 reference; the card itself returns percent",
        ], notes: NOTE, claim: None },
    StrategyDef { id: "rhvix_ma_vix", name: "Rhoads: long while the index is above its moving average and the VIX is below its own", group: "Rhoads · Trading VIX Derivatives · Ch. 9", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"a VIX filter is added that involves only being long the S&P 500 in cases where the index is over the respective moving average and the VIX index close is below the same moving average\" (Ch. 9, Table 9.3)",
            "X|Out at the first close where the index is not above its average or the VIX is not below its average",
            "F|Published, S&P 500 October 1990 - October 2010, index points, no costs (moving average alone / with the VIX filter): 20-day 95.65 / 140.22, 50-day 331.83 / 370.66, 200-day 847.73 / 626.10; buy and hold 880. The card returns percent",
        ], notes: MA_NOTE, claim: None },
    StrategyDef { id: "rhvix_gld_vix", name: "Rhoads: GLD / VIX ratio, buy the index above 2.75, sell short below 6.25, hold 15 days", group: "Rhoads · Trading VIX Derivatives · Ch. 9", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &["GLD"], book: BOOK,
        rules: &[
            "E|\"A buy signal on the S&P 500 index occurs when the GLD/VIX ratio crosses from under 2.75 to above 2.75. A sell signal occurs when the ratio crosses from a reading above 6.25 to below 6.25.\" (Ch. 9)",
            "X|\"The system enters on each of these signals and holds a position in the S&P 500 index for 15 days.\" (Ch. 9)",
            "F|Published, S&P 500 January 2005 - late 2010, 1,468 days, index points: 19 long signals, 15 winners, 415 points; 13 short signals, 8 winners, 321 points; 736 in total. The card returns percent",
        ], notes: GLD_NOTE, claim: None }]
}
const GLD_NOTE: &str = "The book counts S&P points and the card returns percent. The book's 736 points (2005 - October 2010) rebuild, but in our own full-period run on SPX (April 2005 - April 2025) the total is -804 points (compounded -22.6%), because after the book's window, from November 2010, the rule lost 1,541 points (29 winners in 85 trades). SPX and SPY only: GLD is a US-dollar price, so the ratio is not run on NIFTY 50 with India VIX. [3 card-specific unstated choices (R4 #339)] (1) Ratio = GLD close / VIX close, and a cross is from at or beyond the level on the previous close to strictly past it; (2) 15 days = 15 bars of the index after the signal close, entry and exit at closes; (3) every signal is its own position, so positions overlap and the account can hold more than its own value (each sized at the account value when it opens). Choice (3) is read from the book's counts: our rebuild on S&P 500 cash and spot VIX, January 2005 - October 2010, gets 19 / 15 / 415.5 long and 13 / 8 / 321.3 short when every signal counts (on this card's SPX data 415.45 and 321.18; Table 9.9 prints 415.45 and 321.28, with the same maximum, minimum and counts), and only 9 long and 7 short signals with one position at a time. GLD starts November 2004. The book itself calls the history limited.";

/// (signal bar, direction) for every cross of the GLD / VIX ratio: up through 2.75 = 1, down through 6.25 = -1.
fn gld_signals(gld: &[f64], v: &[f64], to: usize) -> Vec<(usize, f64)> {
    let (mut out, mut prev) = (vec![], f64::NAN);
    for i in 0..=to {
        let r = gld[i] / v[i];
        if !(v[i] > 0. && r.is_finite()) { continue; } // no VIX or GLD bar: compare the next one with the last ratio
        if prev <= 2.75 && r > 2.75 { out.push((i, 1.)); } else if prev >= 6.25 && r < 6.25 { out.push((i, -1.)); }
        prev = r;
    }
    out
}
const MA_NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) Both averages are simple averages of closes; (2) the position is taken and left at the signal close and held close to close (the book counts index points); (3) the default is the 50-day of the three lengths the book tests (20 and 200 are options). (4) the VIX average is over the VIX's own values; on a day without a VIX value the position is carried and no new signal is taken (those days are rows on closed days in the SPX file, such as 1991-05-27 and 2001-09-11). On this card's own SPX data, October 1990 - October 2010, points alone / with VIX filter: 20-day 114.41 / 144.55 (printed 95.65 / 140.22), 50-day 387.81 / 386.76 (printed 331.83 / 370.66), 200-day 825.85 / 635.99 (printed 847.73 / 626.10). On our series the 50-day filter does not help (387.81 -> 386.76) where the book gains 39 points; the result depends on the index series. A second source, the Norgate S&P 500 cash file, comes closer to print at 50 days (332.13 / 366.32) and 200 days (848.81 / 624.88) but not at 20 (83.35 / 125.87). The book says the filter helps at 20 and 50 days and not at 200, and that buy and hold beat every one of these.";

/// Long (1) at each close where the index is above its n-bar average and the VIX is below the average of its own last n
/// values. A bar without a VIX value carries the position (no new signal).
fn ma_target(c: &[f64], v: &[f64], n: usize, to: usize) -> Vec<i8> {
    let mut t = vec![0i8; to + 1];
    let mut own: Vec<f64> = Vec::with_capacity(to + 1);
    for i in 0..=to {
        if !(v[i] > 0.) { if i > 0 { t[i] = t[i - 1]; } continue; }
        own.push(v[i]);
        if i + 1 >= n && own.len() >= n {
            let avg = |w: &[f64]| w.iter().sum::<f64>() / n as f64;
            // R4 #937: a value equal to its average except for rounding is on it (India VIX 2009-10-12: 28.1 = 28.10)
            t[i] = (crate::connors::dm_gt(c[i], avg(&c[i + 1 - n..=i]), c[i]) && crate::connors::dm_gt(avg(&own[own.len() - n..]), v[i], v[i])) as i8;
        }
    }
    t
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    reviewed(id).then_some(if id == "rhvix_gld_vix" { ("rhvix_gld", "Rhoads GLD / VIX ratio", "2.75 / 6.25, 15 days") } else if id == "rhvix_ma_vix" { ("rhvix_ma", "Rhoads index and VIX moving averages", "index above, VIX below") } else { ("rhvix", "Rhoads 1% drop + VIX up", "-1% day, VIX +3%") })
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == "rhvix_gld_vix" { return Some(vec![ParamDef { key: "hold", label: "Days held (book: 15)", def: 15., min: 1., max: 60., step: 1. }]); }
    if id == "rhvix_ma_vix" { return Some(vec![ParamDef { key: "ma_len", label: "Moving average length, days (book: 20, 50, 200)", def: 50., min: 5., max: 200., step: 5. },
        ParamDef { key: "next_open", label: "Fill: 0 = signal close (book), 1 = next open", def: 0., min: 0., max: 1., step: 1. }]); }
    reviewed(id).then(|| vec![
        ParamDef { key: "drop_pct", label: "Index drop on the day, %", def: 1., min: 0.5, max: 3., step: 0.5 },
        ParamDef { key: "vix_pct", label: "VIX rise on the day, % (0 = no VIX filter)", def: 3., min: 0., max: 10., step: 1. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.c.len() { return None; }
    if id == "rhvix_gld_vix" {
        let hold = p.get("hold").copied().unwrap_or(15.).max(1.) as usize;
        return Some(gld_signals(x.series("GLD")?, &x.vix.close, to).into_iter().filter(|&(i, _)| i >= from).map(|(i, d)| {
            let (xi, open) = ((i + hold).min(to), i + hold > to);
            super::rbtie::mk(d, i, x.c[i], "close", xi, x.c[xi], if open { "open" } else { "15 days" }, open, xi)
        }).collect());
    }
    if id == "rhvix_ma_vix" {
        let n = p.get("ma_len").copied().unwrap_or(50.) as usize;
        let tgt = ma_target(&x.c, &x.vix.close, n.max(1), to);
        return Some(target_trades(x, &tgt, from, to, p.get("next_open").copied().unwrap_or(0.) > 0.5, "index above and VIX below their averages"));
    }
    let (d, v) = (p.get("drop_pct").copied().unwrap_or(1.0) / 100.0, p.get("vix_pct").copied().unwrap_or(3.0) / 100.0);
    let mut tgt = vec![0i8; to + 1];
    for i in 1..=to {
        let drop = x.c[i] / x.c[i - 1] - 1.0 <= -d;
        let vix = v <= 0.0 || (x.vix.close[i - 1] > 0.0 && x.vix.close[i] / x.vix.close[i - 1] - 1.0 >= v);
        tgt[i] = (drop && vix) as i8;
    }
    Some(target_trades(x, &tgt, from, to, false, "1% drop, VIX up"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "Rhoads tests the S&P 500 index with the CBOE VIX: the cards run on SPX (the book's index, default) and on SPY (the ETF of it, labelled); the 1% drop and moving-average cards also run on NIFTY 50 with India VIX as a declared adaptation (the India VIX admission of 24 Oct 2026), the GLD / VIX card does not (GLD is a US price); the book counts index points, the card returns percent",
    basis: "Russell Rhoads, Trading VIX Derivatives (Wiley, 2011), Ch. 9 Tables 9.3, 9.4 and 9.9",
};

#[cfg(test)]
mod ma_tests {
    #[test]
    fn long_only_when_index_above_and_vix_below_average() {
        let (c, v) = ([1., 2., 3., 4., 3.], [9., 8., 7., 10., 6.]);
        assert_eq!(super::ma_target(&c, &v, 3, 4), vec![0, 0, 1, 0, 0]);
    }
    #[test]
    fn a_day_without_vix_carries_the_position_and_does_not_block_the_window() {
        let (c, v) = ([1., 2., 3., 4., 5.], [9., 8., 7., f64::NAN, 6.]);
        assert_eq!(super::ma_target(&c, &v, 3, 4), vec![0, 0, 1, 1, 1]);
    }
}

#[cfg(test)]
mod gld_tests {
    #[test]
    fn nifty_is_refused_with_the_gold_price_reason() {
        let rows: Vec<crate::Row> = (1..=5).map(|k| crate::Row { ticker: "NIFTY 50".into(), date: format!("2020-01-0{k}"), open: 2., high: 3., low: 1., close: 2., volume: None }).collect();
        let d = super::catalogue().into_iter().find(|d| d.id == "rhvix_gld_vix").unwrap();
        let i = crate::readiness::check(&crate::connors::Ctx::new(&rows, &[], &[]), &d, 0, 4, &Default::default()).unwrap();
        assert!(i.status == "not_testable" && i.note.contains("GLD"), "{}", i.note);
    }

    #[test]
    fn crosses_up_through_low_level_and_down_through_high_level() {
        // ratios 2.75, 3, 7, 6, 2, no VIX, 3 (compared with 2)
        let (g, v) = ([2.75, 3., 7., 6., 2., 9., 3.], [1., 1., 1., 1., 1., 0., 1.]);
        assert_eq!(super::gld_signals(&g, &v, 6), vec![(1, 1.), (3, -1.), (6, 1.)]);
    }
}
