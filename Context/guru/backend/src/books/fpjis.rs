//! Franklin Paul Jackson, "Studies in Market Action and Speculative Technique: The I-S Method" (Spice Market Institute, 1980s,
//! scanned, charts to 1982; book id `fpjis`; PDF pages, printed page = PDF + 118). Reading:
//! claude-continuation-20261020/authors/fpjackson (admission/is_ref.py; OCR authors/overnight-1029/D1w/txt/jackson.txt).
//! Live: Study II's Key Pre MA-1 / Key MA-1 (PDF 88-95): the 10-week moving average plotted three weeks ahead, a
//! weekly stop one-fourth of its square root beyond it ('Pre': get out), and the reversal completed when the moving
//! average itself turns the same way; trading the Pre signals alone (PDF 91) as an option. Batch of R4 #1200: Key SR-1, SR-2, the 15-week and 30-week averages, the Line. Not coded: Key MA-1.2
//! (double bottom left to judgement, PDF 91), the Thrust, Repeat and cancellation keys, Donchian's widened
//! penetration (PDF 97). Book: individual US stocks; indices, ETFs and India stocks here are a declared application.
use super::dowch::secondary_breaks;
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use super::swsp::week_ends;
/// Admitted ids (authors/fpjackson/admission/is_ref.py (header)).
pub const REVIEWED: &[&str] = &["fpjis_key_ma1", "fpjis_sr1", "fpjis_sr2", "fpjis_ma15", "fpjis_ma30_first", "fpjis_line", "fpjis_dow_rule3", "fpjis_ma25", "fpjis_ma27", "fpjis_ma3", "fpjis_thrust", "fpjis_power_bottom", "fpjis_dow_lines"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Options, off by default (R4 #1200): a signal counts as cancelled when a week in the next three closes back across the plotted average (the other cancellation signs of PDF 102 are not coded); the overextended and eight-week stops sit half of column B under the best week range, set at each week end; the column F stops work from the day after the profit is reached, and outside the printed prices 15 to 80 column F is scaled by the square root; the swing-point stops use the SR swings of daily bars and do not reverse. Weeks are calendar weeks; a week's close is its last trading day. MA = simple 10-week average of weekly closes; the figure calculated at the end of week j is plotted three weeks later, so the level used during week w is MA(w-3) = L, with penetration P = square root of L / 4 (PDF 89). Each weekend a stop good for the next week only (PDF 89, 95): long, or flat after an up signal, sell stop at L - P; short, or flat after a down signal, buy stop at L + P; before the first signal both. Stops fill at the level, or at the open of the day that gaps through it (daily bars inside the week); one Pre per week, and a week whose day touches both levels before any signal gives none. A Pre always closes the open position (Get Out, PDF 89). Key MA-1 (book default): the new side is taken when the moving average turns the same way - 'the MA calculated this week drops below last week's calculation' (PDF 90, 93): if last week's figure already turned, the Pre stop itself reverses the position; otherwise the trade is entered at the close of the first later week whose figure turns that way while that Pre is still the latest one. The midweek inference of the turn (PDF 94) is not used. Unstated in the book, card-specific choices (R4 #408): (1) weeks are calendar weeks and a week's close is its last trading day; (2) the average is the simple 10-week mean; (3) one Pre per week; (4) a week whose day touches both levels before any signal gives none; (5) under Key MA-1 the entry is at the close of the first later week whose figure turns; (6) the midweek inference of the turn is not used. Honest total: 6 card-specific choices (audit count 7; item 'stops fill at the level, or at the open of a gap day' is an engine default, #404). Engine-wide defaults / declared adaptations (labelled, not counted, R4 #404): stop fill at the level or at the open of the day that gaps through it; no costs; the data window. Option mode 1: buy and sell on the Pre signals alone (PDF 91), stop and reverse. The book's other keys (SR, Thrust, Repeat, double bottom) are not applied. Signals are tracked from the first week the vault holds; trades open only inside the test window; a position still open on the last bar is marked at its close.";

fn def(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Jackson I-S Method", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false,
        needs_series: &[], book: "fpjis", rules, notes, claim: None }
}

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fpjis_key_ma1", name: "I-S Key MA-1: 10-week average 3 weeks ahead, 1/4 square-root penetration, confirmed by the average's turn", group: "Jackson I-S Method",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "fpjis",
        rules: &["F|\"On a weekly chart showing each week's High-Low-Close, plot the ten-week moving average figure in the space three weeks later than the last price used in the calculation\" (PDF 88)",
            "X|\"In Uptrend, when Price drops this week below the MA line you plotted three weeks ago ... This penetration distance is one-fourth of the Square Root of the moving average figure ... you should exit - 'Get Out'\"; \"each Friday you should give your broker the Stop Order ... good for the week only\" (PDF 89)",
            "E|\"In an Uptrend we have a confirmed Key MA-1 Trend Reversal Signal when A Pre Key 1 is present and The Moving Average declines below last week's figure ... we may sell short\"; the mirror for a Downtrend (PDF 90)",
            "F|\"it is the moving average calculated this week which drops below last week's calculation that completes the signal\" (PDF 93)",
            "F|\"in most stocks over a sufficient period of time you will make money by selling and buying on the Pre signals alone\" (PDF 91): mode 1"],
        notes: NOTE, claim: None },
        def("fpjis_sr1", "I-S Key SR-1: break of the last square-root swing point, always reversing",
            &["E|\"when a BP is exceeded by Penetration Thrust amount (Col. B) we consider this to be a Key SR-1 Trend Reversal Signal\" (PDF 29)",
              "F|A rally (drop) of the column A swing distance makes the bottom (top) before it a breaking point (PDF 29); the stop order waits there and reverses the position",
              "X|The stop on the other side reverses the position (PDF 29)"],
            "[Declared readings] Swings are traced on daily bars (PDF 30); a day that makes a new extreme does not also confirm the turn. A day that reaches both stops gives no trade. No unstated choice: the table is read at the breaking point (\"specified for the last rally Top\", PDF 29) and the swings follow the daily action (PDF 30). Weekly stock course; runs on indices, ETFs and India stocks are a declared application. Weeks are calendar weeks. The Square Root Key Table (PDF 31) is read at the printed prices; between and outside them column A is half and column B a quarter of the square root, column C is a straight line between printed prices (R4 #1200). The table is in dollars of the price at the time: on split-adjusted history old prices are smaller than the trader saw, so old distances are relatively wider."),
        def("fpjis_sr2", "I-S Key SR-2: buy the test of the last square-root bottom (short the test of the top)",
            &["E|\"Key SR-2 Uptrend Signal is completed when price rises Col. 2 distance above the current Bottom week\", mirrored at tops (PDF 31)",
              "F|\"The area for Test of Bottom extends from 1/8th less than the Col. B penetration distance below the V point to Col. C distance above\" (PDF 31)",
              "X|Protective stop column B beyond the tested top or bottom (PDF 55); an opposite signal also reverses"],
            "[Declared readings] Unstated choices: (1) the misprinted 'Col. 2' is column B; (2) the table is read at the tested price; (3) the current bottom week is the one with the lowest low in the test area, and the order applies from the following week. Weekly stock course; runs on indices, ETFs and India stocks are a declared application. Weeks are calendar weeks. The Square Root Key Table (PDF 31) is read at the printed prices; between and outside them column A is half and column B a quarter of the square root, column C is a straight line between printed prices (R4 #1200). The table is in dollars of the price at the time: on split-adjusted history old prices are smaller than the trader saw, so old distances are relatively wider."),
        def("fpjis_ma15", "I-S 15-week average: sell below the three previous weekly values, buy mirrored",
            &["E|\"a 'Sell' is recognized when the MA for the last week is lower than that for the three previous weekly calculations. One should require that the week's price be lower than the MA\" (PDF 104), mirrored to buy",
              "X|The opposite signal reverses"],
            "[Declared readings] Signals are read at the week's last close. Unstated choices: (1) fill at the next open; (2) a sell also opens a short, a buy a long (always in the market). Weekly stock course; runs on indices, ETFs and India stocks are a declared application. Weeks are calendar weeks. The Square Root Key Table (PDF 31) is read at the printed prices; between and outside them column A is half and column B a quarter of the square root, column C is a straight line between printed prices (R4 #1200). The table is in dollars of the price at the time: on split-adjusted history old prices are smaller than the trader saw, so old distances are relatively wider."),
        def("fpjis_ma30_first", "I-S 30-week average crossed by price before the 10-week average",
            &["E|\"the pattern with Price rising above (or below) the 30 MA before the 10 MA crosses. This means 'Buy' (or 'Sell' if below)\" (PDF 106)",
              "X|The opposite signal reverses"],
            "[Declared readings] A week closes on the other side of the 30-week average while the 10-week average has not crossed it yet. Unstated choices: (1) no penetration distance; (2) fill at the next open; (3) exit and reverse only on the opposite signal. Weekly stock course; runs on indices, ETFs and India stocks are a declared application. Weeks are calendar weeks. The Square Root Key Table (PDF 31) is read at the printed prices; between and outside them column A is half and column B a quarter of the square root, column C is a straight line between printed prices (R4 #1200). The table is in dollars of the price at the time: on split-adjusted history old prices are smaller than the trader saw, so old distances are relatively wider."),
        def("fpjis_line", "I-S Line breakout: 4-week range within 6 percent, stop column B beyond it",
            &["E|\"place the Stop Buy at the Col. (B) distance above the Line ... and a Stop Sell below\" (PDF 178)",
              "F|\"a 4- or 5-week block would be significant\"; a line was normally permitted about 5% or 6% (PDF 151)",
              "X|The opposite breakout reverses"],
            "[Declared readings] The orders are good for the week after the block. 4 weeks and 6% are the printed examples. Unstated choices: (1) width is block high to low against the low; (2) exit and reverse only on the opposite breakout. Weekly stock course; runs on indices, ETFs and India stocks are a declared application. Weeks are calendar weeks. The Square Root Key Table (PDF 31) is read at the printed prices; between and outside them column A is half and column B a quarter of the square root, column C is a straight line between printed prices (R4 #1200). The table is in dollars of the price at the time: on split-adjusted history old prices are smaller than the trader saw, so old distances are relatively wider."),
        def("fpjis_dow_rule3", "Dunnigan-Dow Rule 3: 5% rise from a much lower bottom that clears an older bottom",
            &["F|Chart swings of 4% or more (PDF 20); Rule 3 applies when price fell below the last bottom by more than 1.5% (PDF 21)",
              "E|\"Price rises 5% above the new Bottom\" and \"Price rises above either of the last three Bottoms by 2%\"; mirrored at tops (PDF 21)",
              "X|The opposite Rule 3 signal reverses (PDF 21)"],
            "[Declared readings] Daily closes; swings as in the live New Dow Barometer. Unstated choices: (1) fill at the next open; (2) both tests on the close. Rules 1 and 2 are the live wdnbp_ndb card. The book writes about the Dow averages; runs on other indices, ETFs and stocks are a declared application."),
        def("fpjis_ma25", "I-S Key MA-25: price stretched far from the 10-week average, trade the return",
            &["F|\"Use 25% for the prices between $25 and $50. At higher and lower your easiest calculation may be 3 x Col. A\" (PDF 130), measured from the 10-week average",
              "E|After the stretched bottom (top) buy (sell) a stop just beyond the latest daily range: \"keep the Stop just above the lowest day\" (PDF 128)",
              "X|Protective stop beyond the extreme of the move; profit taken at the 10-week average, the reaction the book expects (PDF 128)"],
            "[Declared readings] The average is the one of the last finished week. Unstated choices: (1) the entry is a stop order at the previous day's low or high while price stays between the average and the extreme; (2) the protective stop is at the extreme, entry day included, and works from the next day; (3) the exit is at the 10-week average. Weekly stock course; runs on indices, ETFs and India stocks are a declared application."),
        def("fpjis_ma27", "I-S Key MA-27: reversal of the top week after an overextended run",
            &["F|Overextended run: 25% (or 3 x column A) from the 10-week average, or eight weeks without dipping below the previous week's range, inside weeks ignored (PDF 128-131)",
              "E|\"With a CPR at the Top, followed next week by a downward Thrust (Col. B) we can sell Short\" (PDF 135), mirrored at bottoms",
              "X|Stop just above the top week (below the bottom week); the opposite signal reverses (PDF 135-136)"],
            "[Declared readings] A closing price reversal is the highest week closing below the week before (PDF 134). Unstated choices: (1) the top week is the highest of the last 10 weeks; (2) exit only by the stop or the opposite signal. Option: sell at once (PDF 136). Weekly stock course; runs on indices, ETFs and India stocks are a declared application."),
        def("fpjis_ma3", "I-S Key MA-3: repeat signal when a reaction comes to the 10-week average",
            &["F|Trend is that of the 10-week Key MA-1 card; the reaction comes within half of column B of the average (PDF 161, 230)",
              "E|Buy when price \"rises one-half the B distance above the High of the prior week\" (PDF 161), mirrored in a downtrend",
              "X|Stop just below the average (PDF 161); out when the trend signal reverses"],
            "[Declared readings] The average is the one of the last finished week; the stop is set at entry. Unstated choices: (1) 'just below' is one eighth; (2) the exit is the reversal of the Key MA-1 signal; (3) inherited from Key MA-1: its signal is entered at the close of the first later week whose average turns. A stop reached on the entry day is taken as hit. Weekly stock course; runs on indices, ETFs and India stocks are a declared application."),
        def("fpjis_thrust", "I-S Key T-1: weekly Thrust from a tested or reversal-week bottom",
            &["F|Swings, inside weeks, test zone, test of bottom and closing price reversal as defined (PDF 196-198); patterns T-1.1 to T-1.5 (PDF 203)",
              "E|Stop order one Thrust beyond this week's high, the pattern week's range with column B as the maximum, \"good for the next week only\" (PDF 198-200); mirrored at tops",
              "X|The opposite Thrust signal reverses (PDF 200)"],
            "[Declared readings] Column B is read at the price the order is added to (unstated, 1 choice). Test of bottom: the close within column B of either of the last two bottoms or of an SR or Key 25-26 bottom of the past year, or the week's range overlaps one of the last two bottom weeks. Weekly stock course; runs on indices, ETFs and India stocks are a declared application."),
        def("fpjis_power_bottom", "I-S Power Bottom: rally, test of the low, higher high, pullback, repeat buy (mirrored at tops)",
            &["F|Rally from the low of a downtrend, reaction to near that low, new high above the first rally, pullback (PDF 154)",
              "E|Repeat Buy of Key MA-3 on the pullback (PDF 154, 161), mirrored as the Power Top",
              "X|\"hold for the Long Trend to a Reversal Signal\" (PDF 154); by default out as soon as the pullback gives a Pre signal instead (PDF 155-157)"],
            "[Declared readings] Swings are the square-root swings; near the low is the test zone of column B. Unstated choices: (1) the second high above the first is enough (slight overlap allowed); (2) only the Key MA-3 repeat signal counts; (3) the average stop offset of Key MA-3 also filters the entry; (4) inherited from Key MA-1: its trend is entered at the close of the first later week whose average turns. Weekly stock course; runs on indices, ETFs and India stocks are a declared application."),
        StrategyDef { dir: "Long", needs_series: &["DJ_TRANSPORT"], ..def("fpjis_dow_lines", "I-S Dow Theory: both averages leave a line, or break the last secondary low or high",
            &["F|\"suggested a 5% range\" for a Line (PDF 14)",
              "E|long once both averages have broken upward, by a close above a line or above the last secondary high (PDF 14-16)",
              "X|out once both averages have broken downward, by a close under a line or under the last secondary low (PDF 16)"],
            "[Declared readings] The summary's first page is missing from the scan. Unstated choices: (1) a secondary reaction takes back one third of the swing before it and lasts 15 bars or more, as in the live Dow Theory card; (2) a line is 15 bars, three weeks; (3) next-open fills, closes only. The book's other forms (one average breaks and the other fails to make a new high) are read as both averages having broken.") },
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { "fpjis_key_ma1" => Some(("fpjis_key_ma1", "Jackson I-S Key MA-1", "10-week MA +3, sqrt/4")),
        "fpjis_sr1" => Some(("fpjis_sr1", "Jackson I-S SR1", "sqrt swings, stop and reverse")),
        "fpjis_sr2" => Some(("fpjis_sr2", "Jackson I-S SR2", "test of swing point")),
        "fpjis_ma15" => Some(("fpjis_ma15", "Jackson I-S MA15", "15-week average turn")),
        "fpjis_ma30_first" => Some(("fpjis_ma30_first", "Jackson I-S MA30", "price crosses 30 before 10")),
        "fpjis_line" => Some(("fpjis_line", "Jackson I-S LINE", "weekly line breakout")),
        "fpjis_dow_rule3" => Some(("fpjis_dow_rule3", "Jackson I-S Dow Rule 3", "5% rise, 2% clear")),
        "fpjis_ma25" => Some(("fpjis_ma25", "Jackson I-S Key MA-25", "stretched, back to the average")),
        "fpjis_ma27" => Some(("fpjis_ma27", "Jackson I-S Key MA-27", "top-week reversal")),
        "fpjis_ma3" => Some(("fpjis_ma3", "Jackson I-S Key MA-3", "repeat signal at the average")),
        "fpjis_thrust" => Some(("fpjis_thrust", "Jackson I-S Key T-1", "weekly Thrust")),
        "fpjis_dow_lines" => Some(("fpjis_dow_lines", "Jackson I-S Dow lines", "line or secondary break, both averages")),
        "fpjis_power_bottom" => Some(("fpjis_power_bottom", "Jackson I-S Power Bottom", "repeat buy after a higher high")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "fpjis_key_ma1" => Some(vec![p("mode", "Signals: 0 = Key MA-1, Pre confirmed by the average's turn (book), 1 = Pre signals alone", 0., 0., 1., 1.),
            p("weeks", "Moving average, weeks (book 10)", 10., 2., 52., 1.),
            p("ahead", "Average plotted this many weeks ahead (book 3)", 3., 0., 10., 1.),
            p("exit", "Extra exit: 0 = none, 1 = cancelled within three weeks (PDF 102), 2 = stop once overextended (PDF 128), 3 = stop after an eight-week run (PDF 131), 4 = stop to the purchase price at column F profit (PDF 117, 181), 5 = then up 1 for each 2 (PDF 115), 6 = stop at the nearest SR swing point, 7 = moved to each new one (PDF 44-55)", 0., 0., 7., 1.),
            p("filter", "Entry filter: 0 = none, 1 = price, 10 and 30 week averages in order and rising, 2 = signal not older than three weeks (PDF 175)", 0., 0., 2., 1.)]),
        "fpjis_sr1" | "fpjis_sr2" => Some(vec![]),
        "fpjis_ma15" => Some(vec![p("weeks", "Moving average, weeks (book 15)", 15., 2., 52., 1.)]),
        "fpjis_ma30_first" => Some(vec![p("weeks", "Long average, weeks (book 30)", 30., 11., 80., 1.),
            p("fast", "Short average, weeks (book 10)", 10., 2., 29., 1.)]),
        "fpjis_line" => Some(vec![p("weeks", "Line length, weeks (book 4 to 5)", 4., 3., 26., 1.),
            p("width", "Widest line, percent (book 5 to 6)", 6., 1., 20., 0.5)]),
        "fpjis_dow_rule3" => Some(vec![p("swing", "Swing size, % (book 4)", 4., 2., 10., 0.5), p("under", "New bottom / top beyond the last by more than, % (book 1.5)", 1.5, 0.5, 5., 0.5),
            p("rise", "Rise from the new bottom, % (book 5)", 5., 2., 10., 0.5), p("pen", "Clear one of the last three by, % (book 2)", 2., 0., 5., 0.5)]),
        "fpjis_ma25" => Some(vec![p("weeks", "Moving average, weeks (book 10)", 10., 2., 52., 1.)]),
        "fpjis_ma27" => Some(vec![p("weeks", "Moving average, weeks (book 10)", 10., 2., 52., 1.),
            p("at_once", "1 = sell at once, 0 = wait for the column B thrust (PDF 136)", 0., 0., 1., 1.)]),
        "fpjis_ma3" => Some(vec![p("weeks", "Moving average, weeks (book 10)", 10., 2., 52., 1.)]),
        "fpjis_thrust" => Some(vec![]),
        "fpjis_dow_lines" => Some(vec![p("bars", "Line length, days (book: some weeks)", 15., 5., 120., 1.),
            p("width", "Widest line, percent (book 5)", 5., 1., 20., 0.5)]),
        "fpjis_power_bottom" => Some(vec![p("weeks", "Moving average, weeks (book 10)", 10., 2., 52., 1.),
            p("exit", "1 = out on the Pre signal (PDF 157), 0 = out on the reversal signal", 1., 0., 1., 1.)]),
        _ => None,
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    if id == "fpjis_dow_lines" {
        let Some(tr) = x.series("DJ_TRANSPORT").filter(|t| t.len() == x.c.len()) else { return Some(vec![]) };
        let line = Some((g("bars").round().max(2.) as usize, g("width") / 100.));
        let (a, t) = (secondary_breaks(&x.c, line), secondary_breaks(tr, line));
        let mut pos = 0i8;
        let tgt: Vec<i8> = a.iter().zip(&t).map(|(&a, &t)| { if a == 1 && t == 1 { pos = 1; } else if a == -1 && t == -1 { pos = 0; } pos }).collect();
        return Some(crate::books::rbtie::target_trades(x, &tgt, from, to, true, "both averages broke down"));
    }
    if id == "fpjis_dow_rule3" {
        if from > to || to >= x.r.len() { return None; }
        return Some(crate::books::wdnbp::ndb(&x.c, &x.o, from, to, g("swing") / 100., g("pen") / 100., None, true, Some((g("under") / 100., g("rise") / 100.))));
    }
    if id != "fpjis_key_ma1" { return Some(keys(id, x, from, to, &g)); }
    let (pre_only, n, ahead) = (g("mode").round() >= 1., g("weeks").round().max(1.) as usize, g("ahead").round().max(0.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let we = week_ends(x);
    if we.is_empty() { return Some(vec![]); }
    let wc: Vec<f64> = we.iter().map(|&i| c[i]).collect();
    let ma = sma(&wc, n);
    let turn = |k: usize| -> f64 { if k == 0 { return 0.; } let d = ma[k] - ma[k - 1]; if d > 0. { 1. } else if d < 0. { -1. } else { 0. } };
    let mk = |d: f64, ei: usize, ep: f64, kind: &'static str, xi: usize, xp: f64, why: &str, open: bool| Trade { dir: d, legs: vec![Leg { i: ei, px: ep, w: 1. }],
        exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: xi, open, exits: vec![] };
    let (filter, slow) = (g("filter").round() as u8, sma(&wc, 30));
    // k: last completed week before the entry; age: weeks since the Pre signal
    let ok = |k: usize, d: f64, age: usize| match filter {
        1 => k >= 1 && d * (wc[k] - ma[k]) > 0. && d * (ma[k] - slow[k]) > 0. && d * (ma[k] - ma[k - 1]) > 0. && d * (slow[k] - slow[k - 1]) > 0.,
        2 => age <= 3,
        _ => true,
    };
    let (mut out, mut cur, mut pre, mut pre_w) = (vec![], None::<(f64, usize, f64, &'static str)>, 0., 0);
    for w in 1..=we.len() {
        let start = we[w - 1] + 1;
        if start > to { break; }
        let end = if w < we.len() { we[w].min(to) } else { to };
        let lv = if w >= ahead { ma[w - ahead] } else { f64::NAN };
        if lv.is_finite() && lv > 0. {
            let pen = lv.sqrt() / 4.;
            let (up, dn) = (lv + pen, lv - pen);
            for i in start..=end {
                let (hs, hb) = (pre >= 0. && l[i] <= dn, pre <= 0. && h[i] >= up);
                if !(hs || hb) { continue; }
                if hs && hb { break; } // no signal yet and both levels touched in one day: order unknown
                let (d, f) = if hs { (-1., o[i].min(dn)) } else { (1., o[i].max(up)) };
                if let Some((cd, e, ep, k)) = cur.take() { out.push(mk(cd, e, ep, k, i, f, "Pre stop", false)); }
                (pre, pre_w) = (d, w);
                if (pre_only || turn(w - 1) == d) && i >= from && ok(w - 1, d, 0) { cur = Some((d, i, f, "stop")); }
                break;
            }
        }
        if w < we.len() && we[w] <= to && !pre_only && cur.is_none() && pre != 0. && turn(w) == pre {
            let i = we[w];
            if i >= from && i < to && ok(w, pre, w - pre_w) { cur = Some((pre, i, c[i], "close")); }
        }
    }
    if let Some((d, e, ep, k)) = cur { out.push(mk(d, e, ep, k, to, c[to], "open", true)); }
    let exit = g("exit").round() as u8;
    if exit > 0 {
        let wh: Vec<(f64, f64)> = (0..we.len()).map(|k| { let a = if k == 0 { 0 } else { we[k - 1] + 1 };
            (h[a..=we[k]].iter().copied().fold(f64::MIN, f64::max), l[a..=we[k]].iter().copied().fold(f64::MAX, f64::min)) }).collect();
        let (wu, wd): (Vec<f64>, Vec<f64>) = wh.iter().copied().unzip();
        let runs = runs8(&wu, &wd);
        let mut sw = Swings::default();
        let points: Vec<[Option<f64>; 2]> = (0..=to).map(|i| { sw.day(h[i], l[i]); [sw.bot, sw.top] }).collect();
        for t in &mut out { cut(x, t, exit, &we, &wh, &runs, &ma, ahead, &points); }
    }
    Some(out)
}

/// The extra exits of Key MA-1 (rows 4259, 4270, 4272): shortens a finished trade to the first day the exit applies.
fn cut(x: &Ctx, t: &mut Trade, exit: u8, we: &[usize], wh: &[(f64, f64)], runs: &[(u32, u32)], ma: &[f64], ahead: usize, points: &[[Option<f64>; 2]]) {
    let (d, e) = (t.dir, t.legs[0].i);
    let first = we.partition_point(|&i| i < e);
    let (mut armed, mut best, mut stop) = (false, None::<usize>, None::<f64>);
    let (entry, need) = (t.legs[0].px, col_f(t.legs[0].px));
    let mut gain = 0f64;
    // the stop a quarter of the square root beyond the swing point known at the close of bar j, if price is still on its safe side
    let at_point = |j: usize| points.get(j).and_then(|p| p[usize::from(d < 0.)]).map(|v| v - d * col(v, B)).filter(|&s| d * (x.c[j] - s) > 0.);
    if exit == 6 { stop = at_point(e.saturating_sub(1)); }
    for i in e + 1..=t.exit_i {
        let k = we.partition_point(|&j| j < i);
        if let Some(s) = stop {
            if if d > 0. { x.l[i] <= s } else { x.h[i] >= s } {
                (t.exit_i, t.exit_px, t.signal_i, t.open) = (i, if d > 0. { x.o[i].min(s) } else { x.o[i].max(s) }, i, false);
                t.reason = "progressive stop".into();
                return;
            }
        }
        if exit == 4 || exit == 5 {
            // from the next day: the best price of this day is not known before its end
            gain = gain.max(d * (if d > 0. { x.h[i] } else { x.l[i] } - entry));
            if gain >= need { stop = Some(entry + d * if exit == 5 { (gain - need) / 2. } else { 0. }); }
            continue;
        }
        if exit >= 6 {
            if exit == 7 {
                if let Some(s2) = at_point(i) { stop = Some(stop.map_or(s2, |s: f64| if d > 0. { s.max(s2) } else { s.min(s2) })); }
            }
            continue;
        }
        let week_end = we.get(k) == Some(&i);
        if exit == 1 && week_end && k > first && k <= first + 3 && k >= ahead && d * (x.c[i] - ma[k - ahead]) < 0. {
            (t.exit_i, t.exit_px, t.signal_i, t.open) = (i, x.c[i], i, false);
            t.reason = "signal cancelled".into();
            return;
        }
        if exit == 2 && k >= 1 {
            let m = ma[k - 1];
            armed |= m.is_finite() && d * (if d > 0. { x.h[i] } else { x.l[i] } - m) >= dist(m);
        }
        if week_end && k < wh.len() {
            if best.is_none_or(|b| if d > 0. { wh[k].0 >= wh[b].0 } else { wh[k].1 <= wh[b].1 }) { best = Some(k); }
            armed |= exit == 3 && if d > 0. { runs[k].0 >= 8 } else { runs[k].1 >= 8 };
            if let Some(b) = best.filter(|_| armed) {
                let edge = if d > 0. { wh[b].1 } else { wh[b].0 };
                let level = edge - d * col(edge, B) / 2.;
                stop = Some(stop.map_or(level, |s: f64| if d > 0. { s.max(level) } else { s.min(level) }));
            }
        }
    }
}

/// Key Table (PDF 31): price, column A (swing), B (penetration), C (test).
const TABLE: [[f64; 4]; 20] = [[5., 1.125, 0.75, 1.], [10., 1.5, 0.75, 1.125], [12., 1.75, 0.75, 1.25], [13., 1.875, 0.875, 1.375], [15., 2., 1., 1.5],
    [18., 2.125, 1.125, 1.625], [20., 2.25, 1.125, 1.75], [25., 2.5, 1.25, 1.75], [30., 2.75, 1.375, 1.75], [35., 3., 1.5, 1.875], [40., 3.25, 1.625, 2.],
    [45., 3.375, 1.75, 2.125], [50., 3.5, 1.75, 2.25], [55., 3.75, 1.75, 2.375], [60., 4., 1.875, 2.75], [65., 4., 2., 3.], [70., 4.25, 2.125, 3.25],
    [80., 4.5, 2.25, 3.375], [90., 4.75, 2.375, 3.5], [100., 5., 2.5, 3.75]];
const A: usize = 1;
const B: usize = 2;
const C: usize = 3;
fn col(p: f64, k: usize) -> f64 {
    if let Some(r) = TABLE.iter().find(|r| (r[0] - p).abs() < 1e-9) { return r[k]; }
    if k < C { return p.sqrt() / if k == A { 2. } else { 4. }; }
    let j = TABLE.windows(2).position(|w| p < w[1][0]).unwrap_or(TABLE.len() - 2);
    let (a, b) = (TABLE[j], TABLE[j + 1]);
    (a[C] + (b[C] - a[C]) * (p - a[0]) / (b[0] - a[0])).max(0.)
}

/// Key Table column F (PDF 181): paper profit after which the stop goes to the purchase price; printed for 15 to 80,
/// straight between printed prices, scaled by the square root outside them.
fn col_f(p: f64) -> f64 {
    const F: [f64; 14] = [4., 4.5, 5., 5.5, 6., 6.5, 7., 7.5, 8., 8.25, 8.5, 8.75, 9., 9.25];
    if p < 15. { return F[0] * (p / 15.).max(0.).sqrt(); }
    if p >= 80. { return F[13] * (p / 80.).sqrt(); }
    let at = (p - 15.) / 5.;
    let j = at as usize;
    F[j] + (F[j + 1] - F[j]) * (at - j as f64)
}

/// Distance that counts as overextended (PDF 130).
fn dist(m: f64) -> f64 { if (25. ..=50.).contains(&m) { 0.25 * m } else { 3. * col(m, A) } }
/// Weeks in a row without dipping below (rising above) the previous week's range, inside weeks ignored (PDF 131): (up, down).
fn runs8(wh: &[f64], wl: &[f64]) -> Vec<(u32, u32)> {
    let (mut up, mut dn, mut prev) = (0, 0, None::<usize>);
    (0..wh.len()).map(|k| {
        if !prev.is_some_and(|p| wh[k] <= wh[p] && wl[k] >= wl[p]) {
            if let Some(p) = prev {
                up = if wl[k] >= wl[p] { up + 1 } else { 0 };
                dn = if wh[k] <= wh[p] { dn + 1 } else { 0 };
            }
            prev = Some(k);
        }
        (up, dn)
    }).collect()
}

struct Book<'a> { x: &'a Ctx<'a>, from: usize, pos: Option<(f64, usize, f64)>, out: Vec<Trade> }
impl Book<'_> {
    fn close(&mut self, i: usize, px: f64, why: &str, open: bool) {
        if let Some((d, e, ep)) = self.pos.take() {
            self.out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop",
                signal_i: i, open, exits: vec![] });
        }
    }
    fn open(&mut self, d: f64, i: usize, px: f64) { if i >= self.from { self.pos = Some((d, i, px)); } }
    /// Stop-and-reverse orders for day i; returns the new side. A day that reaches both gives none.
    fn stops(&mut self, i: usize, buy: Option<f64>, sell: Option<f64>, side: f64) -> f64 {
        let (o, h, l) = (self.x.o[i], self.x.h[i], self.x.l[i]);
        let hb = buy.filter(|&v| side <= 0. && h >= v);
        let hs = sell.filter(|&v| side >= 0. && l <= v);
        let (d, px) = match (hb, hs) { (Some(v), None) => (1., o.max(v)), (None, Some(v)) => (-1., o.min(v)), _ => return side };
        self.close(i, px, "opposite stop", false);
        self.open(d, i, px);
        d
    }
}

/// SR swings traced on daily bars (PDF 29-30); a day that makes a new extreme does not also confirm the turn.
#[derive(Default)]
struct Swings { leg: i8, ext: Option<(f64, f64)>, top: Option<f64>, bot: Option<f64> }
impl Swings {
    fn day(&mut self, h: f64, l: f64) {
        let Some((mut hi, mut lo)) = self.ext else { self.ext = Some((h, l)); return };
        let new_hi = self.leg >= 0 && h > hi;
        let new_lo = self.leg <= 0 && l < lo;
        if new_hi { hi = h; }
        if new_lo { lo = l; }
        if self.leg >= 0 && !new_hi && !new_lo && l <= hi - col(hi, A) { self.top = Some(hi); self.leg = -1; lo = l; }
        else if self.leg <= 0 && !new_lo && !new_hi && h >= lo + col(lo, A) { self.bot = Some(lo); self.leg = 1; hi = h; }
        self.ext = Some((hi, lo));
    }
}

/// The batch of R4 #1200 rows 4238, 4239, 4260, 4262, 4278 (reference: conv-1123/K3-fpjis/ref.py).
fn keys(id: &str, x: &Ctx, from: usize, to: usize, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut b = Book { x, from, pos: None, out: vec![] };
    // (first day, last day) of each week, the unfinished one included
    let mut weeks: Vec<(usize, usize)> = vec![];
    for i in week_ends(x).into_iter().take_while(|&i| i < to).chain([to]) {
        let first = weeks.last().map_or(0, |w| w.1 + 1);
        weeks.push((first, i));
    }
    match id {
        "fpjis_sr1" => {
            let (mut sw, mut side) = (Swings::default(), 0.);
            for i in 0..=to {
                side = b.stops(i, sw.top.map(|v| v + col(v, B)), sw.bot.map(|v| v - col(v, B)), side);
                sw.day(h[i], l[i]);
            }
        }
        "fpjis_sr2" => {
            // per side (long, short): tested level, extreme of the bottom / top week, order price
            let (mut sw, mut test, mut stop) = (Swings::default(), [None::<(f64, f64, f64)>; 2], 0.);
            for &(first, last) in &weeks {
                let level = [sw.bot, sw.top];
                for i in first..=last {
                    if let Some((d, ..)) = b.pos {
                        if d > 0. && l[i] <= stop { b.close(i, o[i].min(stop), "stop", false); }
                        else if d < 0. && h[i] >= stop { b.close(i, o[i].max(stop), "stop", false); }
                    }
                    let hit = |k: usize| {
                        let d: f64 = if k == 0 { 1. } else { -1. };
                        test[k].filter(|t| b.pos.map_or(true, |p| p.0 != d) && if d > 0. { h[i] >= t.2 } else { l[i] <= t.2 }).map(|t| (k, d, t))
                    };
                    if let (Some((k, d, t)), None) | (None, Some((k, d, t))) = (hit(0), hit(1)) {
                        let px = if d > 0. { o[i].max(t.2) } else { o[i].min(t.2) };
                        test[k] = None;
                        b.close(i, px, "opposite signal", false);
                        b.open(d, i, px);
                        if b.pos.is_some() {
                            stop = t.0 - d * col(t.0, B);
                            if (d > 0. && l[i] <= stop) || (d < 0. && h[i] >= stop) { b.close(i, stop, "stop", false); }
                        }
                    }
                    sw.day(h[i], l[i]);
                }
                let hi = h[first..=last].iter().copied().fold(f64::MIN, f64::max);
                let lo = l[first..=last].iter().copied().fold(f64::MAX, f64::min);
                for k in 0..2 {
                    let Some(v) = level[k] else { continue };
                    let d: f64 = if k == 0 { 1. } else { -1. };
                    if test[k].is_some_and(|t| t.0 != v) { test[k] = None; }
                    let (ext, edge) = if k == 0 { (lo, hi) } else { (hi, lo) };
                    let (off, pen) = (d * (ext - v), col(v, B));
                    if off <= -pen { test[k] = None; continue; } // level broken: a reversal, not a test
                    if off <= col(v, C) && off >= -(pen - 0.125) && test[k].map_or(true, |t| d * (ext - t.1) <= 0.) {
                        test[k] = Some((v, ext, edge + d * pen));
                    }
                }
            }
        }
        "fpjis_line" => {
            let (n, width) = (g("weeks").round().max(1.) as usize, g("width"));
            let mut side = 0.;
            for k in n..weeks.len() {
                let (first, last) = (weeks[k - n].0, weeks[k - 1].1);
                let hi = h[first..=last].iter().copied().fold(f64::MIN, f64::max);
                let lo = l[first..=last].iter().copied().fold(f64::MAX, f64::min);
                if !(lo > 0. && (hi - lo) / lo * 100. <= width) { continue; }
                let was = side;
                for i in weeks[k].0..=weeks[k].1 {
                    side = b.stops(i, Some(hi + col(hi, B)), Some(lo - col(lo, B)), side);
                    if side != was { break; }
                }
            }
        }
        "fpjis_ma25" | "fpjis_ma27" => {
            let n = g("weeks").round().max(2.) as usize;
            let top = |w: &(usize, usize)| h[w.0..=w.1].iter().copied().fold(f64::MIN, f64::max);
            let low = |w: &(usize, usize)| l[w.0..=w.1].iter().copied().fold(f64::MAX, f64::min);
            let (wh, wl): (Vec<f64>, Vec<f64>) = weeks.iter().map(|w| (top(w), low(w))).unzip();
            let wc: Vec<f64> = weeks.iter().map(|w| c[w.1]).collect();
            let ma = sma(&wc, n);
            let out_at_stop = |b: &mut Book, i: usize, stop: f64| {
                let Some((d, ..)) = b.pos else { return };
                if d > 0. && l[i] <= stop { b.close(i, o[i].min(stop), "stop", false); }
                else if d < 0. && h[i] >= stop { b.close(i, o[i].max(stop), "stop", false); }
            };
            if id == "fpjis_ma25" {
                let (mut arm, mut ext, mut stop) = (0., 0., 0.);
                for k in n..weeks.len() {
                    let m = ma[k - 1];
                    for i in weeks[k].0..=weeks[k].1 {
                        if let Some((d, ..)) = b.pos {
                            out_at_stop(&mut b, i, stop);
                            if b.pos.is_some() && if d > 0. { h[i] >= m } else { l[i] <= m } {
                                b.close(i, if d > 0. { o[i].max(m) } else { o[i].min(m) }, "back at the average", false);
                            }
                        } else if arm != 0. {
                            let trig = if arm < 0. { l[i - 1] } else { h[i - 1] };
                            if if arm < 0. { l[i] <= trig } else { h[i] >= trig } {
                                b.open(arm, i, if arm < 0. { o[i].min(trig) } else { o[i].max(trig) });
                                if b.pos.is_some() { stop = if arm < 0. { f64::max(ext, h[i]) } else { f64::min(ext, l[i]) }; }
                                arm = 0.;
                            }
                        }
                        if b.pos.is_some() { continue; }
                        if h[i] >= m + dist(m) { ext = if arm != -1. { h[i] } else { f64::max(ext, h[i]) }; arm = -1.; }
                        else if l[i] <= m - dist(m) { ext = if arm != 1. { l[i] } else { f64::min(ext, l[i]) }; arm = 1.; }
                        else if arm < 0. { ext = f64::max(ext, h[i]); if l[i] <= m { arm = 0.; } }
                        else if arm > 0. { ext = f64::min(ext, l[i]); if h[i] >= m { arm = 0.; } }
                    }
                }
            } else {
                let runs = runs8(&wh, &wl);
                let at_once = g("at_once") >= 0.5;
                let (mut order, mut stop) = (None::<(f64, f64, f64)>, 0.);
                for k in 0..weeks.len() {
                    for i in weeks[k].0..=weeks[k].1 {
                        out_at_stop(&mut b, i, stop);
                        let Some((d, trig, s)) = order else { continue };
                        if !(at_once || if d > 0. { h[i] >= trig } else { l[i] <= trig }) { continue; }
                        order = None;
                        if b.pos.is_some_and(|p| p.0 == d) { continue; }
                        let px = if at_once { o[i] } else if d > 0. { o[i].max(trig) } else { o[i].min(trig) };
                        b.close(i, px, "opposite signal", false);
                        b.open(d, i, px);
                        if b.pos.is_some() {
                            stop = s;
                            if (d > 0. && l[i] <= s) || (d < 0. && h[i] >= s) { b.close(i, s, "stop", false); }
                        }
                    }
                    order = None;
                    if k < n + 1 || k + 1 == weeks.len() { continue; }
                    let m = ma[k - 1];
                    for d in [-1., 1.] {
                        let from_week = k.saturating_sub(10);
                        let extreme = if d < 0. { wh[from_week..k].iter().all(|&v| wh[k] >= v) } else { wl[from_week..k].iter().all(|&v| wl[k] <= v) };
                        let run = |k: usize| if d < 0. { runs[k].0 } else { runs[k].1 };
                        let over = if d < 0. { wh[k] >= m + dist(m) } else { wl[k] <= m - dist(m) } || run(k - 1).max(run(k)) >= 8;
                        let rev = if d < 0. { wc[k] < wc[k - 1] } else { wc[k] > wc[k - 1] };
                        if extreme && over && rev {
                            order = Some(if d < 0. { (d, wl[k] - col(wl[k], B), wh[k]) } else { (d, wh[k] + col(wh[k], B), wl[k]) });
                        }
                    }
                }
            }
        }
        "fpjis_ma3" => {
            let n = g("weeks").round().max(2.) as usize;
            let wc: Vec<f64> = weeks.iter().map(|w| c[w.1]).collect();
            let ma = sma(&wc, n);
            let mut trend = vec![0.; to + 1]; // position of the Key MA-1 card at each day's open
            for t in run("fpjis_key_ma1", x, 0, to, &Params::new()).unwrap_or_default() {
                for v in &mut trend[t.legs[0].i + 1..=t.exit_i] { *v = t.dir; }
            }
            let mut stop = 0.;
            for k in n..weeks.len() {
                let m = ma[k - 1];
                let ph = h[weeks[k - 1].0..=weeks[k - 1].1].iter().copied().fold(f64::MIN, f64::max);
                let pl = l[weeks[k - 1].0..=weeks[k - 1].1].iter().copied().fold(f64::MAX, f64::min);
                for i in weeks[k].0..=weeks[k].1 {
                    let d = trend[i];
                    if let Some((p, ..)) = b.pos {
                        if p > 0. && l[i] <= stop + 1e-9 { b.close(i, o[i].min(stop), "stop", false); }
                        else if p < 0. && h[i] >= stop - 1e-9 { b.close(i, o[i].max(stop), "stop", false); }
                        else if d == -p { b.close(i, o[i], "trend reversed", false); }
                    }
                    if d == 0. || b.pos.is_some() { continue; }
                    let near = if d > 0. { pl <= m + col(m, B) / 2. } else { ph >= m - col(m, B) / 2. };
                    let edge = if d > 0. { ph } else { pl };
                    let (trig, s) = (edge + d * col(edge, B) / 2., m - d * 0.125);
                    if near && d * (trig - s) > 0. && if d > 0. { h[i] >= trig } else { l[i] <= trig } {
                        b.open(d, i, if d > 0. { o[i].max(trig) } else { o[i].min(trig) });
                        if b.pos.is_some() {
                            stop = s;
                            if (d > 0. && l[i] <= s + 1e-9) || (d < 0. && h[i] >= s - 1e-9) { b.close(i, s, "stop", false); }
                        }
                    }
                }
            }
        }
        "fpjis_thrust" => {
            let ext = |w: &(usize, usize)| (h[w.0..=w.1].iter().copied().fold(f64::MIN, f64::max), l[w.0..=w.1].iter().copied().fold(f64::MAX, f64::min), c[w.1]);
            let wk: Vec<(f64, f64, f64)> = weeks.iter().map(ext).collect();
            let (wh, wl): (Vec<f64>, Vec<f64>) = wk.iter().map(|w| (w.0, w.1)).unzip();
            let ma = sma(&wk.iter().map(|w| w.2).collect::<Vec<_>>(), 10);
            let runs = runs8(&wh, &wl);
            // index 0 works on bottoms (long), 1 on tops (short)
            let (mut sw, mut swing, mut prev, mut low_week) = (Swings::default(), 0i8, None::<usize>, [None::<usize>; 2]);
            let mut piv: [Vec<(f64, f64, bool)>; 2] = Default::default(); // finished: extreme, other end of the week, pattern week
            let mut major: [Vec<(usize, f64)>; 2] = Default::default(); // SR and Key 25-26 bottoms / tops
            let mut pat: [std::collections::HashMap<usize, (bool, bool, f64)>; 2] = Default::default(); // week -> (test, reversal, extreme)
            let (mut order, mut side) = ([None::<f64>; 2], 0.);
            for k in 0..weeks.len() {
                for i in weeks[k].0..=weeks[k].1 {
                    let before = [sw.bot, sw.top];
                    if order[0].is_some() || order[1].is_some() { side = b.stops(i, order[0], order[1], side); }
                    sw.day(h[i], l[i]);
                    for (j, now) in [sw.bot, sw.top].into_iter().enumerate() {
                        if let Some(v) = now.filter(|_| now != before[j]) { major[j].push((k, v)); }
                    }
                }
                order = [None; 2];
                let (hi, lo, close) = wk[k];
                let Some(p) = prev else { prev = Some(k); continue };
                let (ph, pl, _) = wk[p];
                if hi <= ph && lo >= pl { continue; } // inside week
                let new = if hi < ph && lo < pl { -1 } else if hi > ph && lo > pl { 1 } else { swing };
                if new != swing && new != 0 {
                    let j = if new > 0 { 0 } else { 1 }; // an upswing starts: the finished swing made a bottom
                    let d = if j == 0 { 1. } else { -1. };
                    if swing != 0 {
                        if let Some(at) = low_week[j] {
                            let t = pat[j].get(&at).copied().unwrap_or((false, false, 0.));
                            let (e, f) = if j == 0 { (wk[at].1, wk[at].0) } else { (wk[at].0, wk[at].1) };
                            piv[j].push((e, f, t.0 || t.1));
                            if at > 0 && ma[at - 1] > 0. {
                                let m = ma[at - 1];
                                let run = if j == 0 { runs[at].1 } else { runs[at].0 };
                                if d * (m - e) >= dist(m) || run >= 8 { major[j].push((at, e)); }
                            }
                        }
                    }
                    low_week[1 - j] = None;
                    swing = new;
                }
                prev = Some(k);
                if swing == 0 { continue; }
                let j = if swing < 0 { 0 } else { 1 };
                let d = if j == 0 { 1. } else { -1. };
                let e = if j == 0 { lo } else { hi };
                let at = low_week[j];
                if at.is_some_and(|a| d * (e - if j == 0 { wk[a].1 } else { wk[a].0 }) > 0.) { continue; }
                low_week[j] = Some(k);
                let last2 = &piv[j][piv[j].len().saturating_sub(2)..];
                let near = last2.iter().map(|p| p.0).chain(major[j].iter().filter(|m| k - m.0 <= 52).map(|m| m.1));
                let tob = near.clone().any(|v| (close - v).abs() <= col(v, B)) || last2.iter().any(|p| lo <= p.0.max(p.1) && hi >= p.0.min(p.1));
                let cpr = k > 0 && d * (close - wk[k - 1].2) > 0.;
                pat[j].insert(k, (tob, cpr, e));
                // T-1.5: test last week, closing reversal this week, same low
                let t15 = cpr && k > 0 && at == Some(k - 1) && pat[j].get(&(k - 1)).is_some_and(|t| t.0 && t.2 == e);
                if ((tob || cpr) && last2.iter().any(|p| p.2)) || t15 {
                    let edge = if j == 0 { hi } else { lo };
                    order[j] = Some(edge + d * (hi - lo).min(col(edge, B)));
                }
            }
        }
        "fpjis_power_bottom" => {
            let n = g("weeks").round().max(2.) as usize;
            let ma = sma(&weeks.iter().map(|w| c[w.1]).collect::<Vec<_>>(), n);
            // position of a Key MA-1 card at each day's open: the reversal signal (mode 0) or the Pre alone (mode 1)
            let held = |mode: f64| {
                let mut at = vec![0.; to + 1];
                for t in run("fpjis_key_ma1", x, 0, to, &Params::from([("mode".into(), mode)])).unwrap_or_default() {
                    for v in &mut at[t.legs[0].i + 1..=t.exit_i] { *v = t.dir; }
                }
                at
            };
            let (trend, pre) = (held(0.), held(1.));
            let out = if g("exit") >= 0.5 { &pre } else { &trend };
            let (mut sw, mut piv, mut armed) = (Swings::default(), Vec::<(f64, i8, f64)>::new(), [None::<f64>; 2]);
            for k in 0..weeks.len() {
                for i in weeks[k].0..=weeks[k].1 {
                    let t = trend[i];
                    if b.pos.is_some_and(|p| out[i] == -p.0) { b.close(i, o[i], "signal against the position", false); }
                    let side = if t > 0. { 0 } else { 1 };
                    if k >= n && t != 0. && pre[i] == t && b.pos.is_none() {
                        if armed[side].is_some() {
                            let m = ma[k - 1];
                            let ph = h[weeks[k - 1].0..=weeks[k - 1].1].iter().copied().fold(f64::MIN, f64::max);
                            let pl = l[weeks[k - 1].0..=weeks[k - 1].1].iter().copied().fold(f64::MAX, f64::min);
                            let near = if t > 0. { pl <= m + col(m, B) / 2. } else { ph >= m - col(m, B) / 2. };
                            let edge = if t > 0. { ph } else { pl };
                            let trig = edge + t * col(edge, B) / 2.;
                            if near && t * (trig - (m - t * 0.125)) > 0. && if t > 0. { h[i] >= trig } else { l[i] <= trig } {
                                b.open(t, i, if t > 0. { o[i].max(trig) } else { o[i].min(trig) });
                                armed[side] = None;
                            }
                        }
                    }
                    let was = sw.leg;
                    sw.day(h[i], l[i]);
                    if sw.leg != was && sw.leg != 0 {
                        if let Some(v) = if sw.leg > 0 { sw.bot } else { sw.top } { piv.push((v, sw.leg, t)); }
                    }
                    for (j, d) in [1f64, -1.].into_iter().enumerate() {
                        if armed[j].is_some_and(|c| if d > 0. { l[i] < c } else { h[i] > c }) { armed[j] = None; }
                        // A, B, C: the three pivots ending with the reaction, whether or not the new high / low is already a pivot
                        let drop = usize::from(piv.len() >= 4 && piv.last().is_some_and(|p| f64::from(p.1) == -d));
                        let Some(at) = (piv.len() - drop).checked_sub(3) else { continue };
                        let (a, mid, rc) = (piv[at], piv[at + 1], piv[at + 2]);
                        if f64::from(a.1) == d && a.2 == -d && (rc.0 - a.0).abs() <= col(a.0, B)
                            && if d > 0. { h[i] > mid.0 && l[i] >= rc.0 } else { l[i] < mid.0 && h[i] <= rc.0 } {
                            armed[j] = Some(rc.0);
                        }
                    }
                }
            }
        }
        _ => {
            let wc: Vec<f64> = weeks.iter().map(|w| c[w.1]).collect();
            let n = g("weeks").round().max(2.) as usize;
            let ma = sma(&wc, n);
            let fast = if id == "fpjis_ma30_first" { sma(&wc, g("fast").round().max(1.) as usize) } else { vec![] };
            let mut side = 0.;
            for k in 0..weeks.len().saturating_sub(1) {
                let d = if id == "fpjis_ma15" {
                    if k < n + 2 { continue; }
                    let before = &ma[k - 3..k];
                    let tie = 1e-9 * ma[k]; // equal averages differ by float noise
                    if before.iter().all(|&m| ma[k] < m - tie) && wc[k] < ma[k] - tie { -1. } else if before.iter().all(|&m| ma[k] > m + tie) && wc[k] > ma[k] + tie { 1. } else { 0. }
                } else {
                    if k < n { continue; }
                    let (a, prev, t) = (ma[k], ma[k - 1], fast[k]);
                    if wc[k] > a && wc[k - 1] <= prev && t <= a { 1. } else if wc[k] < a && wc[k - 1] >= prev && t >= a { -1. } else { 0. }
                };
                if d == 0. || d == side { continue; }
                side = d;
                let i = weeks[k + 1].0;
                b.close(i, o[i], "opposite signal", false);
                b.open(d, i, o[i]);
            }
        }
    }
    b.close(to, c[to], "open", true);
    b.out
}

#[cfg(test)]
mod tests {
    #[test]
    fn column_f_matches_the_printed_prices() {
        assert_eq!((super::col_f(15.), super::col_f(40.), super::col_f(80.)), (4., 6.5, 9.25));
        assert_eq!(super::col_f(22.5), 4.75);
    }
    #[test]
    fn extra_exits_shorten_a_trade() {
        use super::*;
        // weeks of five bars: a climb far above its average, then a collapse
        let r: Vec<crate::Row> = (0..60).map(|i| {
            let c = if i < 50 { 20. + i as f64 } else { 40. };
            crate::Row { ticker: "X".into(), date: format!("2000-{:02}-{:02}", 1 + i / 20, 1 + i % 20), open: c, high: c + 0.5, low: c - 0.5, close: c, volume: None }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let we: Vec<usize> = (0..12).map(|k| k * 5 + 4).collect();
        let wh: Vec<(f64, f64)> = we.iter().map(|&e| (x.h[e - 4..=e].iter().copied().fold(f64::MIN, f64::max), x.l[e - 4..=e].iter().copied().fold(f64::MAX, f64::min))).collect();
        let ma = vec![25.; 12];
        let mut t = Trade { dir: 1., legs: vec![Leg { i: 0, px: 20., w: 1. }], exit_i: 59, exit_px: 40., reason: "open".into(), entry_kind: "stop", signal_i: 59, open: true, exits: vec![] };
        cut(&x, &mut t, 2, &we, &wh, &[(0, 0); 12], &ma, 3, &[]);
        assert_eq!((t.exit_i, t.exit_px, t.open), (50, 40., false));
    }
    #[test]
    fn a_line_left_by_both_averages_is_a_signal() {
        // twenty flat closes, then a jump: a line, but no secondary swing to break
        let c: Vec<f64> = (0..30).map(|i| if i < 20 { 100. + f64::from(i % 2) } else { 110. }).collect();
        assert_eq!(super::secondary_breaks(&c, None)[20], 0);
        assert_eq!(super::secondary_breaks(&c, Some((15, 0.05)))[20], 1);
    }
    use super::*;
    use crate::Row;
    fn civil(z: i64) -> (i64, i64, i64) { // days since 1970-01-01 -> (y, m, d)
        let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
    }
    #[test]
    fn key_table_and_line_breakout() {
        assert_eq!((col(36., B), col(25., C), col(25., A)), (1.5, 1.75, 2.5));
        // four flat weeks at 25 (one bar each), then 30: buy stop 25 + 1.25 gapped, filled at the open 30
        let base = super::super::rgcts::days("2001-01-05");
        let r: Vec<Row> = [25., 25., 25., 25., 30.].iter().enumerate().map(|(k, &c)| {
            let (y, m, d) = civil(base + 7 * k as i64);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: c, high: c, low: c, close: c, volume: None }
        }).collect();
        let t = run("fpjis_line", &Ctx::new(&r, &r, &[]), 0, 4, &Params::new()).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir, z.legs[0].i, z.legs[0].px, z.open)).collect::<Vec<_>>(), vec![(1., 4, 30., true)]);
    }

    #[test]
    fn dow_rule3_needs_a_much_lower_bottom() {
        // top 100, bottom 90, top 99, bottom 85 (> 1.5% under 90); 92 is 8% off the low and 2% above 90: buy
        let c = [100., 95., 90., 99., 92., 85., 89.5, 92., 93.];
        let t = crate::books::wdnbp::ndb(&c, &c, 0, 8, 0.04, 0.02, None, true, Some((0.015, 0.05)));
        assert_eq!(t.iter().map(|z| (z.dir, z.signal_i, z.legs[0].i)).collect::<Vec<_>>().last().map(|z| (z.0, z.2)), Some((1., 8)));
    }

    #[test]
    fn hand_checked_key_ma1() {
        // weekly flat bars (one bar per week, each a Friday): 12 weeks at 100, then 121 (week 12), 121 ...; MA(10)
        // first exists at week 9 = 100. Week 12: L = MA(9) = 100, P = 2.5: buy stop 102.5 hit -> Pre buy. MA(11) = 100
        // did not rise, so no entry on the stop; MA(12) = 102.1 rises -> long at week 12's close 121.
        let mut cl = vec![100.; 12];
        cl.extend([121., 121., 121., 121., 121., 121., 121., 121., 121., 121., 121., 121., 121., 60.]);
        let base = super::super::rgcts::days("2001-01-05"); // a Friday
        let r: Vec<Row> = cl.iter().enumerate().map(|(k, &c)| {
            let (y, m, d) = civil(base + 7 * k as i64);
            Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: c, high: c, low: c, close: c, volume: None }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fpjis_key_ma1", &x, 0, r.len() - 1, &Params::new()).unwrap();
        // week 25 (close 60): L = MA(22) = 121, P = 2.75, sell stop 118.25 gapped -> out at the open 60
        let got: Vec<_> = t.iter().map(|z| (z.dir, z.legs[0].i, z.legs[0].px, z.entry_kind, z.exit_i, z.exit_px)).collect();
        assert_eq!(got, vec![(1., 12, 121., "close", 25, 60.)]);
        assert!(run("fpjis_x", &x, 0, r.len() - 1, &Params::new()).is_none());
    }
}

// Instrument admission: Franklin Paul Jackson 2026-10-29 (lane K1) block, moved from instrument_policy.rs on 31 Oct 2026 (lane ST).
// Admission only for the module REVIEWED lists (authors/fpjackson/admission/is_ref.py (header)); kept in one block to merge.
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book=="fpjis" && def.id!="fpjis_dow_lines" && crate::books::fpjis::reviewed(def.id),
    label: "Franklin Paul Jackson applies the I-S Method to individual US stocks on weekly charts; runs on indices, ETFs and India stocks are a declared application, not the author's test.",
    basis: "Franklin Paul Jackson, The I-S Method (Studies in Market Action and Speculative Technique), Study II PDF 88-95",
};
