//! Edwards, Magee and Bassetti, "Technical Analysis of Stock Trends" (9th ed.; book ids `dowch`, catalogue rows D012578 and D042147, same text), Ch.5.1 (pdf p.100, printed p.54):
//! Colby's Dow-Theory channel-breakout algorithm: enter long when INDU makes a new 9-day high and TRAN a new 39-day high; close long and enter short when INDU makes a new 22-day low and TRAN a
//! new 166-day low; cover when INDU makes a new 36-day high and TRAN a new 32-day high. Lane K4, 19 Dec 2026. Reference authors/catalog-1214/k4/dowch_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::{mk, target_trades};

pub const BOOK: &str = "dowch";
const ID: &str = "dowch_colby";
pub const SERIES: &[&str] = &["DJ_TRANSPORT"];

const NOTE: &str = "[Declared adaptation (R4 #340) + 4 counted unstated choices (#339/#400)] Printed (Ch.5.1, printed p.54, quoting Colby): 1 enter long when INDU rises to a new 9-trading day high and TRAN to a new 39-trading day high; 2 close long when INDU falls to a new 22-day low and TRAN to a new 166-day low; 3 enter short on the same 22-day and 166-day lows; 4 cover when INDU rises to a new 36-day high and TRAN to a new 32-day high. The book prints no result for it (it quotes the rules 'without further comment', pdf p.100), so nothing is compared (R4 #368). Ours: (1) the test is on closes, and a new N-day high is a close above the highest of the previous N closes (a low likewise); (2) the signal is on the close and the fill is the next open (engine convention); (3) after a cover the card is flat and takes a new entry only from the next bar's signal, never on the cover bar (the long exit and the short entry are one printed condition, so they happen together); (4) one unit, run on the Norgate Dow Jones Industrial Average with the Dow Jones Transportation Average ($DJT) as TRAN, both ending 2020-09-04, DJI only. The 150-day moving average rule of Ch.36 Fig.227 (pdf p.557, same text in D012578 and D042147) is the card mgsys_ma150 (D055460); it is not recoded here. Independent reference: authors/catalog-1214/k4/dowch_ref.py. Missing transport bars: a day on which the DJT file has no bar is NaN in the transport series and a NaN inside a window blocks that signal (the 166-day low waits until the window is clean).";

pub fn catalogue() -> Vec<StrategyDef> {
    let mut v = vec![StrategyDef { id: ID, name: "Colby Dow-Theory channel breakout: INDU 9/22 and TRAN 39/166-day highs and lows, long and short", group: "Ch.5.1 · Dow Theory (Colby algorithm)", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Enter Long (Buy) when INDU rises to a new 9-trading day high and TRAN rises to a new 39-trading day high\"; \"Enter Short (Sell Short) when INDU falls to a new 22-trading day low and TRAN falls to a new 166-trading day low\" (pdf p.100)",
            "X|\"Close Long (Sell) when INDU falls to a new 22-trading day low and TRAN falls to a new 166-trading day low\"; \"Close Short (Cover) when INDU rises to a new 36-trading day high and TRAN rises to a new 32-trading day high\" (pdf p.100)",
        ] }];
    v.extend(MORE.iter().map(|m| StrategyDef { id: m.0, name: m.1, group: "Trend and oscillator rules", dir: m.2, status: Status::Live,
        needs_volume: ["dowch_flag", "dowch_support", "dowch_triple", "dowch_rabroad", "dowch_wedge", "dowch_double", "dowch_hs", "dowch_symtri", "dowch_rtri", "dowch_rect"].contains(&m.0), needs_vix: false, needs_series: if m.0 == "dowch_dow" { &["DJ_TRANSPORT"] } else { &[] }, book: BOOK, session: 0, notes: m.3, claim: None, rules: m.4 }));
    v
}

macro_rules! common { () => { " No result is printed, so nothing is compared (R4 #368). Lane K5, 28 Dec 2026, R4 #1027." } }
type More = (&'static str, &'static str, &'static str, &'static str, &'static [&'static str]);
const MORE: &[More] = &[
    ("dowch_ma200", "Price crosses its 200-day moving average, long and short", "Long/Short",
        concat!("Stop-and-reverse on the close against the simple average; next-open fills. 3 unstated: average type (simple), penetration filter (0; p.415 gives 2% as an example), the buy-on-approach cases b-d are not coded.", common!()),
        &["E|\"When the price line intersects or penetrates the Moving Average Line on the upside, it activates a buy signal\"; \"Short positions are held as long as the price trend remains below the Moving Average\" (pdf p.555)",
          "X|the opposite cross of the average closes the position and opens the reverse one"]),
    ("dowch_ema50", "50-day EMA cross with the average pointing the same way", "Long/Short",
        concat!("Stop-and-reverse; next-open fills. 2 unstated: direction = today's EMA against yesterday's; EMA started with the simple average (p.695).", common!()),
        &["E|\"A buy signal is given when price crosses above the Moving Average and the Moving Average is directed upward. A sell signal is given when price drops below the Moving Average and the Moving Average is directed downward\" (pdf p.693)",
          "X|the opposite signal closes the position and opens the reverse one"]),
    ("dowch_wma5", "5-day weighted moving average changes direction", "Long/Short",
        concat!("Weights 1 to 5; stop-and-reverse; next-open fills; an unchanged average keeps the position. 2 unstated: that reading of a flat day, and the fill.", common!()),
        &["E|\"With a Weighted Moving Average, a buy or sell signal is given when the Weighted Moving Average changes direction\" (pdf p.694)",
          "X|the next change of direction closes the position and opens the reverse one"]),
    ("dowch_macd", "MACD with 8/17/9 to buy and 12/26/9 to sell", "Long/Short",
        concat!("Long when the 8/17 line crosses above its 9-day signal; short when the 12/26 line crosses below its own. Next-open fills. 2 unstated: EMA start, reversal instead of exit only.", common!()),
        &["E|\"two differing sets of values be used, one for the buy-side and another for the sell-side. Both use a 9-period (0.20) signal line\"; buy side 8 and 17, sell side the standard 12 and 26 (pdf p.696-697)",
          "X|the other line pair's cross closes the position and opens the reverse one"]),
    ("dowch_appel", "Appel MACD overbought/oversold levels (printed 2.5 for the S&P, 1.2 for the NYSE)", "Long/Short",
        concat!("The levels are S&P index points of the 1990s, used as printed (R4 #1027); on a higher index they are reached far more often and on other instruments they have no meaning. 3 unstated: buy when the 12/26 line falls to -level and sell when it rises to +level, reversal as the exit, EMA start.", common!()),
        &["E|\"Gerald Appel ... sets the overbought and oversold signals for the S&P Index as a plus or minus 2.50 on the MACD scale. With the NYSE Index he recommends plus or minus 1.20. When the Differential Line crosses into these areas, a signal is generated for buy or sell\" (pdf p.697)",
          "X|held until the line reaches the opposite level, then reversed"]),
    ("dowch_keyrev", "Key Reversal Day short: new high, close below the prior close", "Short",
        concat!("Short at that close; buy stop at the reversal day's high (at the open if it gaps over); cover at the close of an opposite Key Reversal Day. 2 unstated: a new high is above the highest high of the last 20 days (a new low likewise); the stop is exactly the high (the book allows slightly above).", common!()),
        &["E|\"a new high in an upmove and then a close below the close of the previous day\"; \"the trader shorts the stock on the close with a stop at the high of the reversal day\" (pdf p.229)",
          "X|\"He may then exit on the profit side on the occurrence of a Key Reversal Day in the opposite direction\" (pdf p.229)"]),
    ("dowch_rsifs", "RSI(14) failure swing: W below 30, M above 70", "Long/Short",
        concat!("Buy when RSI closes above the middle of the W; sell the mirror; stop-and-reverse, next-open fills. 3 unstated: a spike is a one-day turn of the RSI, the second spike may stay short of 30, exit on the opposite signal.", common!()),
        &["E|\"penetrates 30 on the Index Scale, then moves up, then is followed by another down spike (less than the first), a buy signal is generated as the index line rises to a level equal to the middle of the 'W'\" (pdf p.708)",
          "X|held until the opposite failure swing, then reversed"]),
    ("dowch_basing", "Basing Points trailing stop, reversed when hit", "Long/Short",
        concat!("Minor tops and bottoms by the book's three-days-away rule, found mechanically; the book keeps judgment for unclear ones. 3 unstated: the stop is 6% from the Basing Point (the Figure 210 example; the book's table varies it by stock), the position reverses when stopped, the first side comes from the first confirmed swing. Stops fill at the stop or a worse open.", common!()),
        &["E|\"a Bottom has been made when the stock has moved 'three days away' from the day marking the suspected low\" (pdf p.487)",
          "X|\"Protective stops for long stocks can move only up\"; the Bottom of each Minor Reaction, and a Minor Top passed by 3% on a close, are Basing Points (pdf p.488-489)"]),
    ("dowch_double", "Double top and double bottom: break of the valley between two extremes", "Long/Short",
        concat!("Swings by the three-days-away rule, not by eye. Tops within 3%, over a month (21 days) apart. 4 unstated or approximate: the swing rule's use for peaks, valley depth 15% (the book gives about 15 to 20), less volume on the second = the extreme day's volume, stop at the outer extreme (objective as printed: the valley depth again beyond the valley).", common!()),
        &["E|\"If prices, on their recession from the second peak, drop through the Bottom level of the valley, a Reversal of Trend from up to down is signaled\" (pdf p.190); two Tops within 3% and \"more than a month apart\" (pdf p.186-190)",
          "X|\"the decline will continue at least as far below the valley level as the distance from peak to valley\" (pdf p.190)"]),
    ("dowch_dow", "Dow Theory: both averages beyond their last secondary swing", "Long",
        concat!("Long the Industrials from the day both averages have closed above their last secondary high until both have closed below their last secondary low; closes only, next-open fills. A secondary is a counter move of at least 15 trading days that takes back at least one third of the swing before it. 4 unstated: that mechanical swing definition, the swing the third is measured on, Lines are not used, the first leg is the direction of the first 15 days. The book calls Dow Theory partly judgment; its 1897-1956 record is not compared here.", common!()),
        &["E|\"Any price movement contrary in direction to the Primary Trend that lasts for at least 3 weeks and retraces at least one third of the preceding net move\" (pdf p.61); closing prices only, both averages must confirm (pdf p.59-71)",
          "X|sell when both averages have closed below their last secondary low"]),
    ("dowch_broad", "Broadening Top: short the 40% rally after the break under point 4", "Short",
        concat!("Five alternating swings by the three-days-away rule: tops 1, 3, 5 each higher, bottom 4 under bottom 2. Armed by a close 3% under point 4; short when a rally takes back 40% of the fall from point 5; stop 5% above point 5. 4 unstated or mechanical: the swing rule, no spacing test, the breakout low is the lowest low until the rally, and the cover: the pattern's height below point 4 (the book only compares its measure with a Head-and-Shoulders).", common!()),
        &["E|\"After downside penetration and close below the fourth point of Reversal in the pattern, you are justified in selling short on a rally of about 40% of the distance covered from the extreme top\" (pdf p.529)",
          "X|\"The stop, of course, would be placed at the proper distance above the fifth Reversal\" (pdf p.529)"]),
    ("dowch_hs", "Head-and-Shoulders top and bottom: neckline break, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule (three days away, p.487); the book draws it by eye. 2 unstated: that swing rule, and 'decidedly less' volume = the right shoulder's extreme day below both the left shoulder's and the head's; an upside break needs volume above the average of the 20 days before. Stop 5% beyond the right shoulder (median column of the p.483 table). The smaller objective from the advance before the pattern is not coded. A pattern is dropped on a close beyond the head; a waiting entry is cancelled when the objective is reached or a newer pattern completes. Not coded: lighter volume on the 40% reaction (p.477) and the line through head and right shoulder as a further entry level (pp.476-477).", common!()),
        &["E|\"a close below that line by an amount approximately equivalent to 3% of the stock's market price\" (pdf p.105); short on a recovery of 40% or a Pullback to the neckline, whichever first (pdf p.522-523)",
          "X|\"Measure the number of points down vertically from the Top of the head to the neckline ... Then measure the same distance down from the neckline at the point where prices finally penetrated it\" (pdf p.112)"]),
    ("dowch_symtri", "Symmetrical Triangle: breakout before three quarters to the apex, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule; the book draws it by eye. 3 unstated: the swing rule, lines through the last two Tops and two Bottoms redrawn at each new swing (falling Tops and rising Bottoms = more than 3% apart), upside volume above the 20-day average. The book's Major Trend condition on the entry is not coded (no mechanical definition). Stop 5% beyond the last swing. A pattern is dropped on a close beyond its stop level; a waiting entry is cancelled when the objective is reached or a newer pattern completes.", common!()),
        &["E|close 3% outside the Triangle, upside only on increased volume, not past three quarters of the way to the apex (pdf p.149); enter on a return to the border or a 40% correction (pdf p.527-528)",
          "X|Objective: a line from the first Reversal point parallel to the opposite side (pdf p.167)"]),
    ("dowch_rtri", "Ascending and Descending Triangles: break of the flat side, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule; the book draws it by eye. 4 unstated: the swing rule, flat = the two extremes within 3% of each other, the sloping line through the last two swings of the other side, upside volume above the 20-day average. Stop 5% beyond the last swing. A pattern is dropped on a close beyond its stop level; a waiting entry is cancelled when the objective is reached or a newer pattern completes.", common!()),
        &["E|long on a close 3% above the flat top of rising Bottoms (with volume), short on a close 3% below the flat bottom of falling Tops; enter on a return to the border or a 40% correction (pdf p.149, p.527-529)",
          "X|Objective: a line from the first Reversal point parallel to the sloping side (pdf p.167)"]),
    ("dowch_rect", "Rectangle: break of a flat range, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule; the book draws it by eye. 3 unstated: the swing rule, equal Tops and Bottoms = within 3%, upside volume above the 20-day average. Stop 5% beyond the last swing. A pattern is dropped on a close beyond its stop level; a waiting entry is cancelled when the objective is reached or a newer pattern completes.", common!()),
        &["E|four Reversals, then a close 3% outside (pdf p.176-179, p.529); enter on a return to the border or a 40% correction (pdf p.533)",
          "X|Objective: the width of the Rectangle beyond the side that broke (pdf p.179)"]),
    ("dowch_triple", "Triple Top and Bottom: break of the outer valley, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule; the book draws it by eye. 4 unstated: the swing rule, 'well apart' = 15 days between the outer extremes, minimum valley depth 15% (as for Double Tops), the third extreme on less volume than the first. No objective; stop 5% beyond the third extreme. A pattern is dropped on a close beyond its stop level; a waiting entry is cancelled when the objective is reached or a newer pattern completes. The break also needs volume above the 20-day average when it is upward.", common!()),
        &["E|three Tops within 3%, confirmed by a decline through the lower valley floor (pdf p.193); mirrored for Bottoms; enter on a 40% throwback or return to the line, as for Head-and-Shoulders",
          "X|stop beyond the third Top or Bottom (p.483 table)"]),
    ("dowch_rabroad", "Right-Angled Broadening: break of the flat side, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule; the book draws it by eye. 3 unstated: the swing rule, flat = the two extremes within 3% (the other side more than 3% further), at least 15 days long. No objective; stop 5% beyond the last swing. Upside volume above the 20-day average. A pattern is dropped on a close beyond its stop level; a waiting entry is cancelled when the objective is reached or a newer pattern completes.", common!()),
        &["E|long on a close 3% above a flat top with lower Bottoms (with volume), short on a close 3% below a flat bottom with higher Tops (pdf p.206-207); enter on a throwback",
          "X|stop beyond the last swing (p.483 table)"]),
    ("dowch_wedge", "Wedge: break against the slope late in the pattern, entry on the throwback", "Long/Short",
        concat!("Found by a fixed swing rule; the book draws it by eye. 4 unstated: the swing rule, each line through two swings, both lines sloping one way and converging (no minimum), upside volume above the 20-day average. The Major Trend is not judged. Stop 5% beyond the last swing. A pattern is dropped on a close beyond its stop level; a waiting entry is cancelled when the objective is reached or a newer pattern completes.", common!()),
        &["E|more than 3 weeks long, break at least two thirds of the way to the apex (pdf p.211): short below a rising Wedge, long above a falling one; enter on a throwback",
          "X|Objective: all the ground gained within the Wedge is retraced (pdf p.211)"]),
    ("dowch_flag", "Flag and Pennant: a short sloping pause after a steep move, bought on the breakout", "Long/Short",
        concat!("Found by a fixed rule; the book draws it by eye. 4 unstated: steep mast = 15% or more within 15 days, the pause slopes against the move or lies flat (least-squares slope of highs and lows), volume drying up = its average below the mast's, breakout = a close beyond the extreme of its later half on volume above the pause's average. Entry at that close; stop 5% beyond the pause. Buying inside the pattern (p.492-493) is not coded.", common!()),
        &["E|after a rapid advance or decline, 5 days to 3 weeks of pause (pdf p.236-239); longer than 3 weeks is open to question (pdf p.539)",
          "X|Half-mast: the same distance as the move before, measured from the breakout (pdf p.241-242); stop beyond the pause (p.539)"]),
    ("dowch_support", "Buy the reaction to Support after a breakout, sell on the volume climax", "Long",
        concat!("Found by a fixed swing rule. 4 unstated: the swing rule (the Peak that becomes Support), reaction = the low touching the old Peak, climax = a new high on twice the 20-day average volume, a very substantial decline = 20% from the high (restarts the count). Stop 5% below Support. The Major Trend is not judged. The waiting buy at the old Peak does not expire; only a 20% fall clears it.", common!()),
        &["E|buy on the reaction to Support after the first breakout and after the next advance, not a third time (pdf p.508)",
          "X|sell on the climax after a new Top (pdf p.508); stop below Support (p.483 table)"]),
    ("dowch_madip", "Buy the dip to a rising average; sell the rally to a falling one", "Long/Short",
        concat!("4 unstated: simple average, 200 days, 'falls to' = the low comes within 1% and the close stays above, 'moves back up' = the next close is higher. Crossover signals are the separate average card.", common!()),
        &["E|price falls to the Moving Average but does not cross it and then moves back up; mirrored in a downtrend (pdf p.698)",
          "X|held while price stays on its side of the average (pdf p.698)"]),
];

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &StrategyDef| def.book == BOOK && def.id != ID && def.id != "dowch_dow",
    label: "The book states these rules for stocks, indices and commodities and prints no result; daily bars of stocks, ETFs and indices are a declared application (the Appel levels are S&P 500 points).",
    basis: "Edwards, Magee and Bassetti, Technical Analysis of Stock Trends, 9th ed., pdf p.229, p.555, p.693-697",
};
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == ID { return Some(("dowch_colby", "Colby Dow-Theory channel breakout", "INDU and TRAN channel breakouts")); }
    MORE.iter().find(|m| m.0 == id).map(|m| (m.0, m.1, m.2))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "dowch_ma200" => return Some(vec![p("n", "Average length in days (printed 200; 50 also named)", 200., 5., 300., 1.), p("filt", "Penetration filter in per cent (p.415 example 2)", 0., 0., 5., 0.5)]),
        "dowch_ema50" => return Some(vec![p("n", "EMA length in days (printed 50)", 50., 5., 200., 1.)]),
        "dowch_appel" => return Some(vec![p("level", "MACD level (S&P 2.5, NYSE 1.2)", 2.5, 0.1, 100., 0.1)]),
        "dowch_keyrev" => return Some(vec![p("look", "Days for a new high or low", 20., 2., 250., 1.)]),
        "dowch_wma5" | "dowch_macd" | "dowch_rsifs" | "dowch_double" | "dowch_dow" | "dowch_broad" | "dowch_rtri" | "dowch_triple" | "dowch_rabroad" | "dowch_wedge" | "dowch_support" | "dowch_madip" => return Some(vec![]),
        "dowch_symtri" => return Some(vec![p("direction", "1 = only the side of the trend before the pattern, as a continuation (Rotella pdf 215; trend = 50 bars, our reading)", 0., 0., 1., 1.)]),
        "dowch_flag" => return Some(vec![p("vol2", "1 = the pole needs twice the average volume of the 20 days before it (Nassar, Ordinary People, Extraordinary Profits p.119)", 0., 0., 1., 1.),
            p("days310", "1 = the pause lasts 3 to 10 days, not 5 to 15 (Nassar p.119)", 0., 0., 1., 1.)]),
        "dowch_rect" => return Some(vec![p("weeks", "1 = the Rectangle lasts 2 weeks to 6 months, first Reversal to breakout (Nassar p.115)", 0., 0., 1., 1.),
            p("trap", "1 = also out at a close back through the broken border (Nassar p.114, bull and bear traps)", 0., 0., 1., 1.)]),
        "dowch_hs" => return Some(vec![p("onbreak", "1 = enter at the close that breaks the neckline, no throwback; volume above the 20-day average in both directions (Nassar p.108)", 0., 0., 1., 1.)]),
        "dowch_rtri" => return Some(vec![p("entry", "1 = enter at the close that breaks the flat side, no throwback, stop at the last opposite swing (Gujral and Khemariya p.181)", 0., 0., 1., 1.)]),
        "dowch_basing" => return Some(vec![p("stop", "Stop distance from the Basing Point, per cent (Figure 210 example 6)", 6., 1., 25., 0.5)]),
        _ => {}
    }
    if id != ID { return None; }
    Some(vec![p("li", "Long entry: INDU high days (printed 9)", 9., 2., 100., 1.), p("lt", "Long entry: TRAN high days (printed 39)", 39., 2., 300., 1.),
        p("si", "Short entry and long exit: INDU low days (printed 22)", 22., 2., 100., 1.), p("st", "Short entry and long exit: TRAN low days (printed 166)", 166., 2., 400., 1.),
        p("ci", "Cover: INDU high days (printed 36)", 36., 2., 100., 1.), p("ct", "Cover: TRAN high days (printed 32)", 32., 2., 300., 1.)])
}

/// A close above (hi) or below (!hi) every one of the previous n closes.
fn brk(c: &[f64], i: usize, n: usize, hi: bool) -> bool {
    i >= n && c[i].is_finite() && c[i - n..i].iter().all(|v| v.is_finite() && if hi { c[i] > *v } else { c[i] < *v })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if id != ID { return more(id, x, from, to, p); }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.) as usize;
    let (li, lt, si, st, ci, ct) = (g("li", 9.), g("lt", 39.), g("si", 22.), g("st", 166.), g("ci", 36.), g("ct", 32.));
    let Some(tr) = x.series("DJ_TRANSPORT") else { return Some(vec![]) };
    if tr.len() != x.c.len() { return Some(vec![]); }
    let (mut pos, mut tgt) = (0i8, vec![0i8; x.c.len()]);
    for i in 0..x.c.len() {
        let long = brk(&x.c, i, li, true) && brk(tr, i, lt, true);
        let down = brk(&x.c, i, si, false) && brk(tr, i, st, false);
        let cover = brk(&x.c, i, ci, true) && brk(tr, i, ct, true);
        if pos == 1 && down { pos = -1; } else if pos == -1 { if cover { pos = 0; } } else if pos == 0 { if down { pos = -1; } else if long { pos = 1; } }
        tgt[i] = pos;
    }
    Some(target_trades(x, &tgt, from, to, true, "Colby exit"))
}

/// EMA with exponent 2/(n+1), started with the simple average of the first n values (p.695).
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; v.len()];
    let Some(s) = v.iter().position(|x| x.is_finite()) else { return out };
    if s + n > v.len() { return out; }
    let k = 2. / (n as f64 + 1.);
    let mut e = v[s..s + n].iter().sum::<f64>() / n as f64;
    for i in s + n - 1..v.len() { if i >= s + n { e += k * (v[i] - e); } out[i] = e; }
    out
}

/// +1 when a crosses above b on bar i, -1 when it crosses below, else 0 (NaN never crosses).
fn cross(a: &[f64], b: &[f64], i: usize) -> i8 {
    if a[i - 1] <= b[i - 1] && a[i] > b[i] { 1 } else if a[i - 1] >= b[i - 1] && a[i] < b[i] { -1 } else { 0 }
}

/// Target position per bar for the stop-and-reverse cards.
fn targets(id: &str, c: &[f64], p: &Params) -> Option<Vec<i8>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let n = c.len();
    let line = |a: usize, b: usize| -> Vec<f64> { let (x, y) = (ema(c, a), ema(c, b)); x.iter().zip(&y).map(|(x, y)| x - y).collect() };
    let mut tgt = vec![0i8; n];
    let mut pos = 0i8;
    let mut walk = |sig: &dyn Fn(usize) -> i8| for i in 1..n { let s = sig(i); if s != 0 { pos = s; } tgt[i] = pos; };
    match id {
        "dowch_ma200" => {
            let len = (g("n", 200.).round() as usize).max(2);
            let (m, f) = (crate::connors::sma(c, len), g("filt", 0.) / 100.);
            walk(&|i| if c[i] > m[i] * (1. + f) { 1 } else if c[i] < m[i] * (1. - f) { -1 } else { 0 });
            // R4 #930: the side on the first known bar is not a signal
            super::rbtie::drop_first_state(&mut tgt, m.iter().position(|v| v.is_finite()).unwrap_or(n));
        }
        "dowch_ema50" => {
            let m = ema(c, (g("n", 50.).round() as usize).max(2));
            walk(&|i| { let s = cross(c, &m, i); if (s == 1 && m[i] > m[i - 1]) || (s == -1 && m[i] < m[i - 1]) { s } else { 0 } });
        }
        "dowch_wma5" => {
            let w: Vec<f64> = (0..n).map(|i| if i < 4 { f64::NAN } else { (0..5).map(|k| c[i - 4 + k] * (k + 1) as f64).sum::<f64>() / 15. }).collect();
            // +1 rising, -1 falling; a signal only where the direction turns
            let mut dir = vec![0i8; n];
            for i in 1..n { dir[i] = if w[i] > w[i - 1] { 1 } else if w[i] < w[i - 1] { -1 } else { dir[i - 1] }; }
            walk(&|i| if dir[i - 1] != 0 && dir[i] != dir[i - 1] { dir[i] } else { 0 });
        }
        "dowch_macd" => {
            let (buy, sell) = (line(8, 17), line(12, 26));
            let (bs, ss) = (ema(&buy, 9), ema(&sell, 9));
            walk(&|i| if cross(&buy, &bs, i) == 1 { 1 } else if cross(&sell, &ss, i) == -1 { -1 } else { 0 });
        }
        "dowch_appel" => {
            let (m, l) = (line(12, 26), g("level", 2.5));
            walk(&|i| if m[i - 1] > -l && m[i] <= -l { 1 } else if m[i - 1] < l && m[i] >= l { -1 } else { 0 });
        }
        "dowch_rsifs" => {
            let r = crate::connors::rsi(c, 14);
            let (buy, sell) = (failure_swing(&r), failure_swing(&r.iter().map(|v| 100. - v).collect::<Vec<_>>()));
            walk(&|i| if buy[i] { 1 } else if sell[i] { -1 } else { 0 });
        }
        _ => return None,
    }
    Some(tgt)
}

/// Bars where the index completes a "W" below 30: low under 30, rally, higher low, then a close above the rally's peak.
fn failure_swing(r: &[f64]) -> Vec<bool> {
    let mut out = vec![false; r.len()];
    // first spike, highest value since it, level to beat once the second spike is in
    let (mut first, mut peak, mut level) = (None::<f64>, f64::NEG_INFINITY, None::<f64>);
    for i in 2..r.len() {
        let turn = r[i - 1] <= r[i - 2] && r[i - 1] < r[i];
        match first {
            Some(a) if r[i] >= a => {
                if level.is_none() && turn && r[i - 1] < peak { level = Some(peak); }
                if level.is_some_and(|m| r[i] > m) { out[i] = true; (first, level) = (None, None); continue; }
                peak = peak.max(r[i]);
            }
            _ => (first, level) = (None, None),
        }
        if first.is_none() && turn && r[i - 1] < 30. { (first, peak) = (Some(r[i - 1]), r[i]); }
    }
    out
}

/// The book's Minor Tops and Bottoms (p.487): three days whose whole range is away from the extreme day.
/// Returns (bar it is known on, extreme bar, is a top), tops and bottoms alternating.
fn swings(h: &[f64], l: &[f64]) -> Vec<(usize, usize, bool)> {
    let mut out: Vec<(usize, usize, bool)> = vec![];
    let (mut top, mut bot, mut nt, mut nb) = (0usize, 0usize, 0, 0);
    for i in 1..h.len() {
        let want = out.last().map(|s| !s.2); // Some(true) = looking for a top
        if h[i] > h[top] { (top, nt) = (i, 0); } else if h[i] < l[top] { nt += 1; }
        if l[i] < l[bot] { (bot, nb) = (i, 0); } else if l[i] > h[bot] { nb += 1; }
        if nt >= 3 && want != Some(false) {
            out.push((i, top, true));
            bot = (top + 1..=i).fold(top + 1, |b, k| if l[k] < l[b] { k } else { b });
            nb = (bot + 1..=i).filter(|&k| l[k] > h[bot]).count();
        } else if nb >= 3 && want != Some(true) {
            out.push((i, bot, false));
            top = (bot + 1..=i).fold(bot + 1, |t, k| if h[k] > h[t] { k } else { t });
            nt = (top + 1..=i).filter(|&k| h[k] < l[top]).count();
        }
    }
    out
}

/// Stop-and-reverse on stops held `s` away from the latest Basing Point, moved only in the position's favour.
fn basing(x: &Ctx, from: usize, to: usize, s: f64) -> Vec<Trade> {
    let sw = swings(&x.h, &x.l);
    let mut out = vec![];
    let (mut side, mut stop) = (0f64, 0.);
    let (mut last_top, mut last_bot) = (None::<f64>, None::<f64>);
    let mut pos = None::<(f64, usize, f64, &'static str)>; // dir, entry bar, price, kind
    let mut k = 0;
    for i in 0..=to {
        if side != 0. && (if side > 0. { x.l[i] <= stop } else { x.h[i] >= stop }) {
            let px = if side > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) };
            if let Some((d, e, ep, kind)) = pos.take() { out.push(mk(d, e, ep, kind, i, px, "Basing Point stop", false, e)); }
            side = -side;
            let opposite = if side > 0. { last_bot } else { last_top };
            stop = match opposite { Some(v) if side * (px - v * (1. - side * s)) > 0. => v * (1. - side * s), _ => px * (1. - side * s) };
            if i >= from && i < to { pos = Some((side, i, px, "stop")); }
        }
        while k < sw.len() && sw[k].0 == i {
            let (_, j, is_top) = sw[k];
            k += 1;
            let v = if is_top { x.h[j] } else { x.l[j] };
            if is_top { last_top = Some(v) } else { last_bot = Some(v) }
            if side == 0. {
                side = if is_top { -1. } else { 1. };
                stop = v * (1. - side * s);
                if i >= from && i < to { pos = Some((side, i, x.c[i], "close")); }
            } else if side > 0. && !is_top { stop = f64::max(stop, v * (1. - s)); }
            else if side < 0. && is_top { stop = stop.min(v * (1. + s)); }
        }
        // a Minor Top (Bottom) passed by 3% on a close is a Basing Point too
        if side > 0. { if let Some(t) = last_top { if x.c[i] > t * 1.03 { stop = f64::max(stop, t * (1. - s)); } } }
        if side < 0. { if let Some(b) = last_bot { if x.c[i] < b * 0.97 { stop = stop.min(b * (1. + s)); } } }
    }
    if let Some((d, e, ep, kind)) = pos { out.push(mk(d, e, ep, kind, to, x.c[to], "open", true, e)); }
    out
}

/// Double top (short) and double bottom (long) on consecutive swings.
fn double(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let sw = swings(&x.h, &x.l);
    let vol = |i: usize| x.r[i].volume.unwrap_or(f64::NAN);
    let mut out = vec![];
    // [short, long]: (valley or middle peak, outer extreme)
    let mut armed = [None::<(f64, f64)>; 2];
    let mut pos = None::<(f64, usize, f64, f64, f64)>; // dir, entry bar, price, stop, objective
    let mut k = 0;
    for i in 0..=to {
        if let Some((d, e, ep, stop, goal)) = pos {
            let exit = if (d > 0. && x.l[i] <= stop) || (d < 0. && x.h[i] >= stop) { Some((if d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }, "stop at the pattern's extreme")) }
                else if goal > 0. && ((d > 0. && x.h[i] >= goal) || (d < 0. && x.l[i] <= goal)) { Some((if d > 0. { x.o[i].max(goal) } else { x.o[i].min(goal) }, "measuring objective")) }
                else { None };
            if let Some((px, why)) = exit { out.push(mk(d, e, ep, "close", i, px, why, false, e)); pos = None; }
        }
        while k < sw.len() && sw[k].0 == i {
            k += 1;
            if k < 3 { continue; }
            let (a, v, b) = (sw[k - 3].1, sw[k - 2].1, sw[k - 1].1);
            let top = sw[k - 1].2;
            let y = |j: usize| if top { x.h[j] } else { x.l[j] };
            let mid = if top { x.l[v] } else { x.h[v] };
            let depth = if top { (y(a) - mid) / y(a) } else { (mid - y(a)) / y(a) };
            if (y(b) / y(a) - 1.).abs() <= 0.03 && b - a > 21 && depth >= 0.15 && vol(b) < vol(a) {
                let outer = if top { y(a).max(y(b)) } else { y(a).min(y(b)) };
                armed[usize::from(!top)] = Some((mid, outer));
            }
        }
        for (side, d) in [(0, -1f64), (1, 1.)] {
            let Some((mid, outer)) = armed[side] else { continue };
            if (d < 0. && x.h[i] > outer) || (d > 0. && x.l[i] < outer) { armed[side] = None; continue; }
            if d * (x.c[i] - mid) > 0. {
                armed[side] = None;
                if pos.is_none() && i >= from && i < to { pos = Some((d, i, x.c[i], outer, mid + (mid - outer))); }
            }
        }
    }
    if let Some((d, e, ep, _, _)) = pos { out.push(mk(d, e, ep, "close", to, x.c[to], "open", true, e)); }
    out
}

/// Per bar, the side of the last break of one average's closes: +1 above the last secondary high, -1 below the last
/// secondary low, 0 before either. A counter move is secondary after 15 bars and one third of the swing before it.
pub(crate) fn secondary_breaks(c: &[f64], line: Option<(usize, f64)>) -> Vec<i8> {
    let n = c.len();
    let mut out = vec![0i8; n];
    if n < 16 { return out; }
    let mut up = c[14] >= c[0];
    // start of the current swing, its extreme and the extreme's bar
    let (mut start, mut ext, mut at) = (c[0], c[0], 0usize);
    let (mut high, mut low, mut side) = (None::<f64>, None::<f64>, 0i8);
    for i in 1..n {
        let further = if up { c[i] >= ext } else { c[i] <= ext };
        if further { (ext, at) = (c[i], i); }
        // the deepest close against the swing since its extreme, once it is 15 bars old
        else if i - at >= 15 {
            let counter = c[at + 1..=i].iter().copied().fold(c[i], |m, v| if up { m.min(v) } else { m.max(v) });
            if (ext - counter).abs() >= (ext - start).abs() / 3. {
                if up { high = Some(ext) } else { low = Some(ext) }
                start = ext;
                up = !up;
                (ext, at) = (c[i], i);
                for k in (0..=i).rev().take_while(|&k| c[k] != start) {
                    if (up && c[k] > ext) || (!up && c[k] < ext) { (ext, at) = (c[k], k); }
                }
            }
        }
        if high.is_some_and(|h| c[i] > h) { side = 1; }
        if low.is_some_and(|l| c[i] < l) { side = -1; }
        // a "line": the last `bars` closes within `width` of the lowest, left by today's close
        if let Some((bars, width)) = line.filter(|&(b, _)| i >= b) {
            let (lo, hi) = c[i - bars..i].iter().fold((f64::MAX, f64::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
            if hi - lo <= lo * width { if c[i] > hi { side = 1; } else if c[i] < lo { side = -1; } }
        }
        out[i] = side;
    }
    out
}

/// A pattern waiting for its breakout: side, breakout line (a + b*bar), origin of the throwback and of the stop,
/// objective (a line, or `height` beyond the line at the breakout), first and last bar a breakout counts, close margin.
#[derive(Clone, Copy)]
struct Setup { d: f64, line: (f64, f64), from: f64, goal: (f64, f64), height: f64, since: f64, until: f64, margin: f64, void: f64 }
const ANY: Setup = Setup { d: 0., line: (0., 0.), from: 0., goal: (0., 0.), height: 0., since: 0., until: f64::INFINITY, margin: 0.03, void: 0. };

/// Setups completed by the latest swings `s` (oldest first).
fn setups(id: &str, x: &Ctx, s: &[(usize, usize, bool)]) -> Vec<Setup> {
    let price = |w: &(usize, usize, bool)| if w.2 { x.h[w.1] } else { x.l[w.1] };
    let vol = |i: usize| x.r[i].volume.unwrap_or(f64::NAN);
    let through = |a: (usize, f64), b: (usize, f64)| { let m = (b.1 - a.1) / (b.0 as f64 - a.0 as f64); (a.1 - m * a.0 as f64, m) };
    let mut out = vec![];
    if id == "dowch_hs" {
        if s.len() < 5 { return out; }
        let w = &s[s.len() - 5..];
        let p: Vec<f64> = w.iter().map(price).collect();
        let top = w[0].2;
        let d = if top { -1. } else { 1. };
        // head beyond both shoulders; right-shoulder volume below the left shoulder's and the head's
        if -d * (p[2] - p[0]) > 0. && -d * (p[2] - p[4]) > 0. && vol(w[4].1) < vol(w[0].1) && vol(w[4].1) < vol(w[2].1) {
            let neck = through((w[1].1, p[1]), (w[3].1, p[3]));
            let height = (p[2] - (neck.0 + neck.1 * w[2].1 as f64)).abs();
            out.push(Setup { d, line: neck, from: p[4], height, void: p[2], ..ANY });
        }
        return out;
    }
    if id == "dowch_triple" {
        if s.len() < 5 { return out; }
        let w = &s[s.len() - 5..];
        let p: Vec<f64> = w.iter().map(price).collect();
        let d = if w[0].2 { -1. } else { 1. };
        let (ex, valley) = ([p[0], p[2], p[4]], if w[0].2 { p[1].min(p[3]) } else { p[1].max(p[3]) });
        let (hi, lo) = (ex.iter().copied().fold(f64::MIN, f64::max), ex.iter().copied().fold(f64::MAX, f64::min));
        let nearest = if w[0].2 { lo } else { hi };
        if hi / lo <= 1.03 && w[4].1 - w[0].1 >= 15 && (nearest - valley).abs() >= 0.15 * nearest && vol(w[4].1) < vol(w[0].1) {
            out.push(Setup { d, line: (valley, 0.), from: p[4], margin: 0., ..ANY });
        }
        return out;
    }
    if s.len() < 4 { return out; }
    let w = &s[s.len() - 4..];
    let tops: Vec<(usize, f64)> = w.iter().filter(|v| v.2).map(|v| (v.1, price(v))).collect();
    let bots: Vec<(usize, f64)> = w.iter().filter(|v| !v.2).map(|v| (v.1, price(v))).collect();
    let flat = |a: f64, b: f64| (b / a - 1.).abs() <= 0.03;
    let (flat_top, flat_bot) = (flat(tops[0].1, tops[1].1), flat(bots[0].1, bots[1].1));
    let (falling, rising) = (tops[1].1 < tops[0].1 * 0.97, bots[1].1 > bots[0].1 * 1.03);
    let level = |v: f64| (v, 0.);
    let (hi, lo) = (tops[0].1.max(tops[1].1), bots[0].1.min(bots[1].1));
    let (last_top, last_bot) = (tops[1].1, bots[1].1);
    match id {
        "dowch_rect" if flat_top && flat_bot => for (d, line, from) in [(1., level(hi), last_bot), (-1., level(lo), last_top)] {
            out.push(Setup { d, line, from, height: hi - lo, ..ANY });
        },
        "dowch_symtri" if falling && rising => {
            let (up, dn) = (through(tops[0], tops[1]), through(bots[0], bots[1]));
            let base = w[0].1 as f64;
            let apex = (dn.0 - up.0) / (up.1 - dn.1);
            let until = base + 0.75 * (apex - base);
            // objective: parallel to the other side, from the first Reversal on the side that breaks
            let parallel = |from: (usize, f64), m: f64| (from.1 - m * from.0 as f64, m);
            out.push(Setup { d: 1., line: up, from: last_bot, goal: parallel(tops[0], dn.1), until, ..ANY });
            out.push(Setup { d: -1., line: dn, from: last_top, goal: parallel(bots[0], up.1), until, ..ANY });
        }
        "dowch_rtri" => {
            if flat_top && rising {
                let dn = through(bots[0], bots[1]);
                out.push(Setup { d: 1., line: level(hi), from: last_bot, goal: (tops[0].1 - dn.1 * tops[0].0 as f64, dn.1), ..ANY });
            }
            if flat_bot && falling {
                let up = through(tops[0], tops[1]);
                out.push(Setup { d: -1., line: level(lo), from: last_top, goal: (bots[0].1 - up.1 * bots[0].0 as f64, up.1), ..ANY });
            }
        }
        "dowch_rabroad" if w[3].1 - w[0].1 >= 15 => {
            if flat_top && bots[1].1 < bots[0].1 * 0.97 { out.push(Setup { d: 1., line: level(hi), from: last_bot, ..ANY }); }
            if flat_bot && tops[1].1 > tops[0].1 * 1.03 { out.push(Setup { d: -1., line: level(lo), from: last_top, ..ANY }); }
        }
        "dowch_wedge" => {
            let (up, dn) = (through(tops[0], tops[1]), through(bots[0], bots[1]));
            let rising = up.1 > 0. && dn.1 > up.1;
            if rising || (dn.1 < 0. && up.1 < dn.1) {
                let base = w[0].1 as f64;
                let apex = (dn.0 - up.0) / (up.1 - dn.1);
                let since = base + 2. / 3. * (apex - base);
                if apex > w[3].1 as f64 && w[3].1 - w[0].1 >= 15 {
                    let (d, line, from, start) = if rising { (-1., dn, last_top, bots[0].1) } else { (1., up, last_bot, tops[0].1) };
                    out.push(Setup { d, line, from, goal: (start, 0.), since, until: apex, ..ANY });
                }
            }
        }
        _ => {}
    }
    out
}

/// Breakout by a 3% close (upside with volume), entry on a 40% throwback or a return to the line, whichever first.
fn chart_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Vec<Trade> {
    let on = |k: &str| p.get(k) == Some(&1.);
    let (weeks, trap, onbreak) = (on("weeks"), on("trap"), on("onbreak"));
    let brk = id == "dowch_rtri" && on("entry"); // Gujral p.181
    let kind = if onbreak || brk { "close" } else { "limit" };
    let margin = if brk { 0. } else { 0.05 };
    let sw = swings(&x.h, &x.l);
    let at = |l: (f64, f64), i: usize| l.0 + l.1 * i as f64;
    let heavy = |i: usize| i >= 20 && x.r[i].volume.is_some_and(|v| v > x.r[i - 20..i].iter().map(|r| r.volume.unwrap_or(f64::NAN)).sum::<f64>() / 20.);
    let mut out = vec![];
    let mut armed: Vec<Setup> = vec![];
    let mut broke = None::<(Setup, f64)>; // and the furthest price since the breakout
    let mut pos = None::<(Setup, usize, f64)>;
    let mut k = 0;
    for i in 0..=to {
        if let Some((s, e, ep)) = pos {
            let stop = s.from * (1. - s.d * margin);
            let goal = at(s.goal, i);
            let exit = if s.d * ((if s.d > 0. { x.l[i] } else { x.h[i] }) - stop) <= 0. { Some((if s.d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }, "stop beyond the last swing")) }
                // an objective the entry has already passed is not used
                else if goal > 0. && s.d * (goal - ep) > 0. && s.d * ((if s.d > 0. { x.h[i] } else { x.l[i] }) - goal) >= 0. { Some((if s.d > 0. { x.o[i].max(goal) } else { x.o[i].min(goal) }, "measuring objective")) }
                else if trap && s.d * (x.c[i] - at(s.line, i)) < 0. { Some((x.c[i], "back through the broken border")) }
                else { None };
            if let Some((px, why)) = exit { out.push(mk(s.d, e, ep, kind, i, px, why, false, e)); pos = None; }
        }
        if let Some((s, far)) = broke {
            let part = far - 0.4 * (far - s.from);
            let level = if s.d > 0. { part.max(at(s.line, i)) } else { part.min(at(s.line, i)) };
            if s.d * ((if s.d > 0. { x.l[i] } else { x.h[i] }) - level) <= 0. {
                broke = None;
                let px = if s.d > 0. { x.o[i].min(level) } else { x.o[i].max(level) };
                // a throwback that runs through the whole pattern voids it
                if pos.is_none() && i >= from && i < to && s.d * (px - s.from) > 0. {
                    let stop = s.from * (1. - s.d * margin);
                    if s.d * ((if s.d > 0. { x.l[i] } else { x.h[i] }) - stop) <= 0. { out.push(mk(s.d, i, px, "limit", i, stop, "stop beyond the last swing", false, i)); }
                    // trap: the entry day's close already counts
                    else if trap && s.d * (x.c[i] - at(s.line, i)) < 0. { out.push(mk(s.d, i, px, "limit", i, x.c[i], "back through the broken border", false, i)); }
                    else { pos = Some((s, i, px)); }
                }
            } else if at(s.goal, i) > 0. && s.d * ((if s.d > 0. { x.h[i] } else { x.l[i] }) - at(s.goal, i)) >= 0. {
                broke = None; // the objective is reached without us
            } else {
                broke = Some((s, if s.d > 0. { far.max(x.h[i]) } else { far.min(x.l[i]) }));
            }
        }
        while k < sw.len() && sw[k].0 == i {
            k += 1;
            let mut new = setups(id, x, &sw[..k]);
            if !new.is_empty() {
                // a pattern against the trend still replaces the older one
                if id == "dowch_symtri" && on("direction") {
                    let f = sw[k - 4].1;
                    new.retain(|s| f >= 50 && x.c[f] != x.c[f - 50] && (s.d > 0.) == (x.c[f] > x.c[f - 50]));
                }
                armed = new;
                broke = None;
                // weeks: 10 to 126 sessions from the first of the four Reversals
                if weeks { for s in &mut armed { let first = sw[k - 4].1 as f64; (s.since, s.until) = (first + 10., first + 126.); } }
            }
        }
        // a pattern is void on a close beyond its stop level (Head-and-Shoulders: beyond the head)
        armed.retain(|s| s.d * (x.c[i] - if s.void > 0. { s.void } else { s.from * (1. - s.d * margin) }) > 0.);
        // a break before the second week ends the Rectangle
        if weeks && armed.iter().any(|s| (i as f64) < s.since && s.d * (x.c[i] - at(s.line, i) * (1. + s.d * s.margin)) > 0.) { armed.clear(); }
        if broke.is_none() {
            let hit = armed.iter().copied().find(|s| {
                let line = at(s.line, i);
                (i as f64) >= s.since && (i as f64) <= s.until && s.d * (x.c[i] - line * (1. + s.d * s.margin)) > 0. && (s.d < 0. && !onbreak || heavy(i))
            });
            if let Some(mut s) = hit {
                if s.height > 0. { s.goal = (at(s.line, i) + s.d * s.height, 0.); }
                if !onbreak && !brk { broke = Some((s, if s.d > 0. { x.h[i] } else { x.l[i] })); }
                else if pos.is_none() && i >= from && i < to { pos = Some((s, i, x.c[i])); }
                armed.clear();
            }
        }
    }
    if let Some((s, e, ep)) = pos { out.push(mk(s.d, e, ep, kind, to, x.c[to], "open", true, e)); }
    out
}

fn mean_volume(x: &Ctx, a: usize, b: usize) -> f64 {
    x.r[a..b].iter().map(|r| r.volume.unwrap_or(f64::NAN)).sum::<f64>() / (b - a) as f64
}

fn flag_trades(x: &Ctx, from: usize, to: usize, vol2: bool, days310: bool) -> Vec<Trade> {
    let slope = |v: &[f64]| { let m = (v.len() as f64 - 1.) / 2.; v.iter().enumerate().map(|(i, y)| (i as f64 - m) * y).sum::<f64>() };
    let mut out = vec![];
    let mut pos = None::<(f64, usize, f64, f64, f64)>; // side, entry bar, entry, stop, objective
    for i in from..=to {
        if let Some((d, e, ep, stop, goal)) = pos {
            let (bad, good) = if d > 0. { (x.l[i], x.h[i]) } else { (x.h[i], x.l[i]) };
            let exit = if d * (bad - stop) <= 0. { Some((if d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }, "stop beyond the pause")) }
                else if d * (good - goal) >= 0. { Some((if d > 0. { x.o[i].max(goal) } else { x.o[i].min(goal) }, "half-mast objective")) }
                else { None };
            if let Some((px, why)) = exit { out.push(mk(d, e, ep, "close", i, px, why, false, e)); pos = None; }
            continue;
        }
        if i == to { break; }
        for d in [1f64, -1.] {
            let (ext, base) = if d > 0. { (&x.h, &x.l) } else { (&x.l, &x.h) };
            let beyond = |a: f64, b: f64| if d * (b - a) > 0. { b } else { a };
            let (short, long) = if days310 { (3usize, 10usize) } else { (5, 15) };
            let hit = (short..=long).find_map(|n| {
                if i < n + 16 { return None; }
                let top = i - n - 1;
                let b = base[top - 15..top].iter().copied().fold(base[top], |a, v| if d * (v - a) < 0. { v } else { a });
                if d * (ext[top] / b - 1.) < 0.15 || (top - 15..i).any(|j| d * (ext[j] - ext[top]) > 0.) { return None; }
                let start = (top - 15..top).rev().find(|&j| base[j] == b)?;
                if d * slope(&x.h[top + 1..i]) > 0. || d * slope(&x.l[top + 1..i]) > 0. { return None; }
                let quiet = mean_volume(x, top + 1, i);
                if !(quiet < mean_volume(x, start, top + 1)) { return None; }
                if vol2 && !(start >= 20 && mean_volume(x, start, top + 1) >= 2. * mean_volume(x, start - 20, start)) { return None; }
                let line = ext[i - (n / 2).max(1)..i].iter().copied().fold(ext[i - 1], beyond);
                if !(d * (x.c[i] - line) > 0. && x.r[i].volume.is_some_and(|v| v > quiet)) { return None; }
                let far = base[top + 1..i].iter().copied().fold(base[i - 1], |a, v| if d * (v - a) < 0. { v } else { a });
                Some((far * (1. - d * 0.05), x.c[i] + (ext[top] - b)))
            });
            if let Some((stop, goal)) = hit { pos = Some((d, i, x.c[i], stop, goal)); break; }
        }
    }
    if let Some((d, e, ep, _, _)) = pos { out.push(mk(d, e, ep, "close", to, x.c[to], "open", true, e)); }
    out
}

fn support_trades(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let sw = swings(&x.h, &x.l);
    let mut out = vec![];
    let (mut peak, mut armed, mut pos) = (None::<f64>, None::<f64>, None::<(usize, f64, f64)>);
    let (mut high, mut count, mut k) = (0f64, 0, 0);
    for i in 0..=to {
        if let Some((e, ep, support)) = pos {
            let stop = support * 0.95;
            let climax = i >= 20 && x.h[i] > high && x.r[i].volume.is_some_and(|v| v >= 2. * mean_volume(x, i - 20, i));
            let exit = if x.l[i] <= stop { Some((x.o[i].min(stop), "stop below Support")) }
                else if climax { Some((x.c[i], "volume climax")) }
                else { None };
            if let Some((px, why)) = exit { out.push(mk(1., e, ep, "limit", i, px, why, false, e)); pos = None; }
        } else if let Some(level) = armed {
            if x.l[i] <= level {
                armed = None;
                let px = x.o[i].min(level);
                if i >= from && i < to && px > level * 0.95 {
                    if x.l[i] <= level * 0.95 { out.push(mk(1., i, px, "limit", i, level * 0.95, "stop below Support", false, i)); }
                    else { pos = Some((i, px, level)); }
                }
            }
        }
        high = high.max(x.h[i]);
        if x.l[i] <= high * 0.8 { count = 0; armed = None; high = x.h[i]; }
        if let Some(level) = peak {
            if x.c[i] > level * 1.03 {
                peak = None;
                count += 1;
                if count <= 2 { armed = Some(level); }
            }
        }
        while k < sw.len() && sw[k].0 == i {
            if sw[k].2 { peak = Some(x.h[sw[k].1]); }
            k += 1;
        }
    }
    if let Some((e, ep, _)) = pos { out.push(mk(1., e, ep, "limit", to, x.c[to], "open", true, e)); }
    out
}

fn madip_trades(x: &Ctx, from: usize, to: usize, n: usize) -> Vec<Trade> {
    let mut ma = vec![f64::NAN; to + 1];
    for i in n.saturating_sub(1)..=to { ma[i] = x.c[i + 1 - n..=i].iter().sum::<f64>() / n as f64; }
    let mut out = vec![];
    let mut pos = None::<(f64, usize, f64)>;
    for i in from.max(n + 1)..=to {
        if let Some((d, e, ep)) = pos {
            if d * (x.c[i] - ma[i]) < 0. { out.push(mk(d, e, ep, "close", i, x.c[i], "close across the average", false, e)); pos = None; }
            continue;
        }
        if i == to { break; }
        for d in [1f64, -1.] {
            let dip = if d > 0. { x.l[i - 1] } else { x.h[i - 1] };
            if d * (ma[i] - ma[i - 1]) > 0. && d * (x.c[i - 1] - ma[i - 1]) > 0. && d * (dip / ma[i - 1] - 1.) <= 0.01
                && d * (x.c[i] - x.c[i - 1]) > 0. && d * (x.c[i] - ma[i]) > 0. { pos = Some((d, i, x.c[i])); break; }
        }
    }
    if let Some((d, e, ep)) = pos { out.push(mk(d, e, ep, "close", to, x.c[to], "open", true, e)); }
    out
}

/// Short-only Broadening Top (p.201-205, tactics p.529).
fn broadening(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let sw = swings(&x.h, &x.l);
    let mut out = vec![];
    let mut armed = None::<(f64, f64)>; // point 4, point 5
    let mut broke = None::<(f64, f64)>; // lowest low since the break, point 5
    let mut pos = None::<(usize, f64, f64, f64)>; // entry bar, price, stop, objective
    let mut k = 0;
    for i in 0..=to {
        if let Some((e, ep, stop, goal)) = pos {
            let exit = if x.h[i] >= stop { Some((x.o[i].max(stop), "stop above point 5")) }
                else if goal > 0. && x.l[i] <= goal { Some((x.o[i].min(goal), "measuring objective")) }
                else { None };
            if let Some((px, why)) = exit { out.push(mk(-1., e, ep, "limit", i, px, why, false, e)); pos = None; }
        }
        if let Some((lo, five)) = broke {
            let level = lo + 0.4 * (five - lo);
            if x.h[i] >= level {
                broke = None;
                let four_five = armed.map_or(0., |a| a.0);
                if pos.is_none() && i >= from && i < to {
                    let (px, stop) = (x.o[i].max(level), five * 1.05);
                    if px < stop {
                        if x.h[i] >= stop { out.push(mk(-1., i, px, "limit", i, stop, "stop above point 5", false, i)); }
                        else { pos = Some((i, px, stop, four_five - (five - four_five))); }
                    }
                }
                armed = None;
            } else { broke = Some((lo.min(x.l[i]), five)); }
        }
        while k < sw.len() && sw[k].0 == i {
            k += 1;
            if k < 5 || !sw[k - 1].2 { continue; }
            let p: Vec<usize> = sw[k - 5..k].iter().map(|s| s.1).collect();
            if x.h[p[2]] > x.h[p[0]] && x.h[p[4]] > x.h[p[2]] && x.l[p[3]] < x.l[p[1]] {
                (armed, broke) = (Some((x.l[p[3]], x.h[p[4]])), None);
            }
        }
        if let (None, Some((four, five))) = (broke, armed) {
            if x.h[i] > five { armed = None; }
            else if x.c[i] < four * 0.97 { broke = Some((x.l[i], five)); }
        }
    }
    if let Some((e, ep, _, _)) = pos { out.push(mk(-1., e, ep, "limit", to, x.c[to], "open", true, e)); }
    out
}

fn more(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == "dowch_basing" { return Some(basing(x, from, to, p.get("stop").copied().unwrap_or(6.) / 100.)); }
    if id == "dowch_double" { return Some(double(x, from, to)); }
    if id == "dowch_broad" { return Some(broadening(x, from, to)); }
    if ["dowch_hs", "dowch_symtri", "dowch_rtri", "dowch_rect", "dowch_triple", "dowch_rabroad", "dowch_wedge"].contains(&id) { return Some(chart_trades(id, x, from, to, p)); }
    match id {
        "dowch_flag" => return Some(flag_trades(x, from, to, p.get("vol2") == Some(&1.), p.get("days310") == Some(&1.))),
        "dowch_support" => return Some(support_trades(x, from, to)),
        "dowch_madip" => return Some(madip_trades(x, from, to, 200)),
        _ => {}
    }
    if id == "dowch_dow" {
        let Some(tr) = x.series("DJ_TRANSPORT").filter(|t| t.len() == x.c.len()) else { return Some(vec![]) };
        let (a, b) = (secondary_breaks(&x.c, None), secondary_breaks(tr, None));
        let mut pos = 0i8;
        let tgt: Vec<i8> = a.iter().zip(&b).map(|(a, b)| { if *a == 1 && *b == 1 { pos = 1; } else if *a == -1 && *b == -1 { pos = 0; } pos }).collect();
        return Some(target_trades(x, &tgt, from, to, true, "both averages below their secondary lows"));
    }
    if id != "dowch_keyrev" { return targets(id, &x.c, p).map(|t| target_trades(x, &t, from, to, true, "opposite signal")); }
    let look = (p.get("look").copied().unwrap_or(20.).round() as usize).max(2);
    let top = |i: usize| i >= look && x.c[i] < x.c[i - 1] && x.h[i - look..i].iter().all(|v| x.h[i] > *v);
    let bottom = |i: usize| i >= look && x.c[i] > x.c[i - 1] && x.l[i - look..i].iter().all(|v| x.l[i] < *v);
    let (mut out, mut cur) = (vec![], None::<usize>);
    for i in from..=to {
        if let Some(e) = cur {
            let stop = x.h[e];
            if x.h[i] >= stop { out.push(mk(-1., e, x.c[e], "close", i, x.o[i].max(stop), "stop at the reversal day's high", false, e)); cur = None; }
            else if bottom(i) { out.push(mk(-1., e, x.c[e], "close", i, x.c[i], "opposite Key Reversal Day", false, e)); cur = None; }
            else { continue; }
        }
        if top(i) { cur = Some(i); }
    }
    if let Some(e) = cur { out.push(mk(-1., e, x.c[e], "close", to, x.c[to], "open", true, e)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn a_joint_new_high_goes_long_and_a_joint_new_low_reverses() {
        let n = 400;
        let path: Vec<f64> = (0..n).map(|i| if i < 200 { 100. + i as f64 } else { 300. - (i - 200) as f64 * 1.5 }).collect();
        let r: Vec<Row> = (0..n).map(|i| Row { ticker: "DJI".into(), date: format!("{}-{:02}-{:02}", 1990 + i / 300, 1 + (i % 300) / 25, 1 + i % 25), open: path[i], high: path[i], low: path[i], close: path[i], volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("DJ_TRANSPORT".into(), path.clone());
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert!(t.iter().any(|t| t.dir == 1.0) && t.iter().any(|t| t.dir == -1.0), "{t:?}");
    }
    #[test]
    fn dow_runs_on_the_dow_only() {
        let def = crate::connors::catalogue().into_iter().find(|d| d.id == "dowch_dow").unwrap();
        for t in ["SPX", "NIFTY 50", "SPY"] {
            let r: Vec<Row> = (0..400).map(|i| Row { ticker: t.into(), date: format!("{}-{:02}-{:02}", 2000 + i / 250, i % 12 + 1, i % 28 + 1), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
            let mut x = Ctx::new(&r, &r, &[]);
            x.extra.insert("DJ_TRANSPORT".into(), vec![100.; 400]);
            assert_eq!(crate::readiness::check(&x, &def, 10, 399, &Params::new()).map(|i| i.status), Some("not_testable"), "{t}");
        }
    }
    fn ctx(bars: &[(f64, f64, f64)]) -> Vec<Row> {
        bars.iter().enumerate().map(|(i, &(h, l, c))| Row { ticker: "X".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn key_reversal_shorts_the_close_and_stops_at_the_high() {
        let r = ctx(&[(10., 9., 10.), (11., 10., 11.), (12., 10., 10.5), (11., 10., 10.), (13., 10., 12.5)]);
        let x = Ctx::new(&r, &r, &[]);
        let mut p = Params::new();
        p.insert("look".into(), 2.);
        let t = run("dowch_keyrev", &x, 0, 4, &p).unwrap();
        assert_eq!((t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (10.5, 4, 12.5));
    }
    #[test]
    fn a_turn_down_then_up_reverses_the_trend_cards() {
        let path: Vec<f64> = (0..600).map(|i| if i < 300 { 1000. - i as f64 } else { 700. + (i - 300) as f64 * 2. }).collect();
        for id in ["dowch_ma200", "dowch_ema50", "dowch_wma5", "dowch_macd"] {
            let t = targets(id, &path, &Params::new()).unwrap();
            assert_eq!(t[340], 1, "{id}"); // soon after the turn, before rounding noise decides a converged MACD
        }
        let fall: Vec<f64> = (0..100).map(|i| if i < 50 { 500. } else { 500. - (i - 50) as f64 * 3. }).collect();
        assert_eq!(targets("dowch_appel", &fall, &Params::new()).unwrap()[99], 1);
    }
    #[test]
    fn swings_need_three_whole_days_away() {
        let h = [10., 12., 10., 10., 10., 9., 8., 13., 14., 15.];
        let l = [9., 11., 9., 9., 9., 8., 7., 12., 13., 14.];
        assert_eq!(swings(&h, &l), [(4, 1, true), (9, 6, false)]);
    }
    #[test]
    fn a_w_under_thirty_is_bought_at_its_middle() {
        let r = [50., 40., 25., 35., 45., 38., 28., 33., 46., 50.];
        let hit: Vec<usize> = failure_swing(&r).iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect();
        assert_eq!(hit, [8]);
    }
    #[test]
    fn a_double_top_is_sold_under_its_valley_and_covered_at_the_objective() {
        // two tops at 100 thirty days apart, valley at 80, then a slide to 55
        let mut c: Vec<f64> = (0..15).map(|i| 72. + 2. * i as f64).collect();
        c.extend((1..=15).map(|i| 100. - i as f64 * 4. / 3.));
        c.extend((1..=15).map(|i| 80. + i as f64 * 4. / 3.));
        c.extend((1..=30).map(|i| 100. - i as f64 * 1.5));
        let mut r = ctx(&c.iter().map(|&v| (v + 0.2, v - 0.2, v)).collect::<Vec<_>>());
        for (i, row) in r.iter_mut().enumerate() { row.volume = Some(if i < 20 { 2000. } else { 1000. }); }
        let x = Ctx::new(&r, &r, &[]);
        let t = double(&x, 0, c.len() - 1);
        assert_eq!((t.len(), t[0].reason.as_str()), (1, "measuring objective"));
        assert!(t[0].legs[0].px < 79.8 && t[0].exit_px < 60.);
    }
    #[test]
    fn a_secondary_needs_three_weeks_and_a_third() {
        // up 40, back 20 over 20 days (secondary), then a new high: side +1 only there
        let mut c: Vec<f64> = (0..41).map(|i| 100. + i as f64).collect();
        c.extend((1..=20).map(|i| 140. - i as f64));
        c.extend((1..=30).map(|i| 120. + i as f64));
        let s = secondary_breaks(&c, None);
        assert_eq!((s[60], s[80], s[81]), (0, 0, 1));
    }
    #[test]
    fn a_broadening_top_is_sold_on_the_rally() {
        let legs = [80., 100., 90., 104., 84., 108., 70., 88., 40.];
        let mut c = vec![legs[0]];
        for w in legs.windows(2) { c.extend((1..=8).map(|i| w[0] + (w[1] - w[0]) * i as f64 / 8.)); }
        let r = ctx(&c.iter().map(|&v| (v + 0.2, v - 0.2, v)).collect::<Vec<_>>());
        let x = Ctx::new(&r, &r, &[]);
        let t = broadening(&x, 0, c.len() - 1);
        assert_eq!((t.len(), t[0].reason.as_str()), (1, "measuring objective"));
        assert!(t[0].legs[0].px > 84. && t[0].legs[0].px < 88.);
    }
    #[test]
    fn a_rectangle_break_is_bought_on_the_throwback_and_sold_one_width_higher() {
        let legs = [90., 110., 90., 110., 90., 120., 110., 140.];
        let mut c = vec![legs[0]];
        for w in legs.windows(2) { c.extend((1..=8).map(|i| w[0] + (w[1] - w[0]) * i as f64 / 8.)); }
        let mut r = ctx(&c.iter().map(|&v| (v + 0.2, v - 0.2, v)).collect::<Vec<_>>());
        for (i, row) in r.iter_mut().enumerate() { row.volume = Some(1000. + i as f64); }
        let x = Ctx::new(&r, &r, &[]);
        let t = chart_trades("dowch_rect", &x, 0, c.len() - 1, &Params::new());
        assert_eq!((t.len(), t[0].reason.as_str()), (1, "measuring objective"));
        assert!((t[0].legs[0].px - 110.).abs() < 1e-9 && t[0].exit_px > 129.);
        let on = |k: &str| chart_trades("dowch_rect", &x, 0, c.len() - 1, &Params::from([(k.to_string(), 1.)]));
        assert_eq!(on("weeks").len(), 1); // 2 weeks to 6 months
        let trapped = &on("trap")[0]; // the throwback day closes at 110, back under the 110.2 line
        assert_eq!((trapped.reason.as_str(), trapped.exit_i == trapped.legs[0].i), ("back through the broken border", true));
        for (id, n) in [("dowch_flag", 2), ("dowch_rect", 2), ("dowch_hs", 1)] { assert_eq!(params(id).unwrap().len(), n, "{id}"); }
        assert_eq!(on("onbreak")[0].entry_kind, "close");
    }
    #[test]
    fn a_triple_top_is_sold_on_the_rally_after_the_valley_breaks() {
        let legs = [80., 110., 90., 110., 90., 110., 80., 89.95, 60.];
        let mut c = vec![legs[0]];
        for w in legs.windows(2) { c.extend((1..=8).map(|i| w[0] + (w[1] - w[0]) * i as f64 / 8.)); }
        let mut r = ctx(&c.iter().map(|&v| (v + 0.2, v - 0.2, v)).collect::<Vec<_>>());
        for (i, row) in r.iter_mut().enumerate() { row.volume = Some(1000. - i as f64); }
        let x = Ctx::new(&r, &r, &[]);
        let t = chart_trades("dowch_triple", &x, 0, c.len() - 1, &Params::new());
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 89.95).abs() < 1e-9);
    }
    #[test]
    fn a_flag_is_bought_at_the_breakout_and_sold_at_half_mast() {
        let mut c = vec![100f64; 30];
        c.extend((1..=10).map(|i| 100. + 3. * i as f64)); // mast to 130
        c.extend((1..=8).map(|i| 130. - 0.5 * i as f64)); // flag to 126
        c.extend([131., 150., 170.]);
        let mut r = ctx(&c.iter().map(|&v| (v + 0.2, v - 0.2, v)).collect::<Vec<_>>());
        for (i, row) in r.iter_mut().enumerate() { row.volume = Some(if (40..48).contains(&i) { 100. } else { 1000. }); }
        let x = Ctx::new(&r, &r, &[]);
        let t = flag_trades(&x, 0, c.len() - 1, false, false);
        assert_eq!((t.len(), t[0].reason.as_str()), (1, "half-mast objective"));
        assert!((t[0].legs[0].px - 131.).abs() < 1e-9);
        assert_eq!(flag_trades(&x, 0, c.len() - 1, false, true).len(), 1); // an 8-day pause
        assert!(flag_trades(&x, 0, c.len() - 1, true, false).is_empty()); // pole volume not doubled
        for row in &mut r[29..40] { row.volume = Some(3000.); }
        let x = Ctx::new(&r, &r, &[]);
        assert_eq!(flag_trades(&x, 0, c.len() - 1, true, false).len(), 1);
    }
    #[test]
    fn a_dip_to_a_rising_average_is_bought_on_the_turn() {
        let c = [10., 11., 12., 13., 14., 13.6, 14.5, 15., 9.];
        let r = ctx(&c.map(|v| (v + 0.1, if v == 13.6 { 13. } else { v - 0.1 }, v)));
        let x = Ctx::new(&r, &r, &[]);
        let t = madip_trades(&x, 0, c.len() - 1, 3);
        assert_eq!((t.len(), t[0].legs[0].px), (1, 14.5));
    }
    /// K4_DJI=<DJI csv> K4_DJT=<DJT csv> K4_DUMP=<out>: Norgate files, trades for authors/catalog-1214/k4/dowch_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(out), Ok(a), Ok(b)) = (std::env::var("K4_DUMP"), std::env::var("K4_DJI"), std::env::var("K4_DJT")) else { return };
        let rd = |f: String| -> Vec<(String, f64, f64, f64, f64)> { std::fs::read_to_string(f).unwrap().lines().skip(1).map(|l| { let c: Vec<f64> = l.split(',').skip(3).take(4).map(|v| v.trim_matches('"').parse().unwrap()).collect(); let d = l.split(',').next().unwrap().trim_matches('"'); (format!("{}-{}-{}", &d[0..4], &d[4..6], &d[6..8]), c[0], c[1], c[2], c[3]) }).collect() };
        let (ji, jt) = (rd(a), rd(b));
        let tm: std::collections::HashMap<&str, f64> = jt.iter().map(|r| (r.0.as_str(), r.4)).collect();
        let rows: Vec<Row> = ji.iter().filter(|r| tm.contains_key(r.0.as_str())).map(|r| Row { ticker: "DJI".into(), date: r.0.clone(), open: r.1, high: r.2, low: r.3, close: r.4, volume: None }).collect();
        let tr: Vec<f64> = rows.iter().map(|r| tm[r.date.as_str()]).collect();
        let mut x = Ctx::new(&rows, &rows, &[]);
        x.extra.insert("DJ_TRANSPORT".into(), tr);
        let mut s = String::new();
        for t in run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap().into_iter().filter(|t| !t.open) { s += &format!("{}\t{}\t{}\t{:.6}\t{:.6}\n", t.dir, rows[t.legs[0].i].date, rows[t.exit_i].date, t.legs[0].px, t.exit_px); }
        std::fs::write(out, s).unwrap();
    }
}
