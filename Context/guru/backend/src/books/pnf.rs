//! Lane K2 (R4 #1037 D017483 Kirkpatrick p.362-375 and R4 #1046 D051140 Dorsey): three-box point-and-figure pattern
//! cards on one column engine. Daily highs and lows on Dorsey's standard box scale (the ladder of dotip).
//! Patterns are tested in mirrored coordinates, so each bearish pattern is the bullish code with the sign turned.

use super::dotip::{level, level_low, price_of};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

const NHNL: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS"];
const AD: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
/// Percent of S&P 500 basket members above their 50-day (10-week) average, built once at load (main.rs).
pub const PCT: &str = "SP500_PCT_ABOVE_10W";
const PCT_SERIES: &[&str] = &[PCT];
pub const BULL: &str = "SP500_BULLISH_PCT";
const BULL_SERIES: &[&str] = &[BULL];
const IDS: [&str; 21] = ["pnf_davis", "pnf_trendline", "pnf_catapult", "pnf_shakeout", "pnf_broadening", "pnf_signal_reversed", "pnf_low_pole", "pnf_highlow", "pnf_ad10", "pnf_rs_pair", "pnf_rs_columns", "pnf_rs_matrix", "pnf_pct10", "pnf_sector_bp", "pnf_trend_filter", "pnf_bullish_pct", "pnf_stock_rs", "pnf_market_lows", "pnf_pullback", "pnf_selling_climax", "pnf_short_rally"];

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + declared readings] Point-and-figure chart of daily highs and lows, standard box scale, 3-box reversal (an X column extends on the high first, else reverses on the low; O columns mirror). A high fills an X box at or above its price; a low fills an O box only at or below it (Dorsey D051140 pdf pp.44, 46; R4 #1051). A signal fills at its box price, or at the open if that is already past it. A position open at the last bar is marked at its close. The fixed dollar box scale is meant for real share prices. Printed success rates have not been compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, book: &'static str, dir: &'static str, rules: &'static [&'static str]| StrategyDef { id, name, group: "Point-and-figure patterns (3-box)",
        session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: NOTE, claim: None };
    let mut v = vec![
        d(IDS[0], "P&F Davis patterns: rising bottom, triple top, ascending triple, spread triple or triangle breakout; out on the simple reversal signal", "kdta", "Long/Short", &[
            "E|Kirkpatrick & Dahlquist p.367-371 (Davis's patterns): pattern 1 rising bottom / declining top, 2 triple top / bottom, 3 ascending triple top / descending triple bottom, 4 spread triple, 5 triangle. Dorsey p.83-86 and p.92-94 print the triple top and the triangle",
            "X|exit on the next simple reversal signal (a double bottom sell for a long, a double top buy for a short)",
            "F|readings: a spread triple is two equal major tops with a lower top between them, both cleared; the triangle is lower X tops and higher O bottoms, then a double top (the prior-trend condition is not tested)"]),
        d(IDS[1], "P&F 45-degree trend line break: buy through the bearish resistance line, sell through the bullish support line", "kdta", "Long/Short", &[
            "E|Kirkpatrick & Dahlquist p.371-372: lines at 45 degrees (one box per column); a breakout above the bearish resistance line buys, a break below the bullish support line sells",
            "X|exit on the next simple reversal signal. Option hold = 1 (Dorsey p.110-115: own it while above the bullish support line): exit only when the opposite trend line breaks",
            "F|reading: after an upward break the support line starts one box below the lowest O since the old line began and rises one box per column (mirror for resistance); the first, arbitrary line gives no trade"]),
        d(IDS[2], "P&F catapult: triple top breakout, throwback, then buy the next double top", "dopfc", "Long/Short", &[
            "E|Dorsey p.86-91 and Kirkpatrick & Dahlquist p.372-373: after a triple top breakout and a reversal down, buy the next double top; option: half on the throwback, half on the double top",
            "X|stop at the double bottom sell signal (Dorsey's mental stop, raised as later ones form); short mirror from a triple bottom"]),
        d(IDS[3], "P&F shakeout: in an uptrend, buy the reversal up after the first double bottom sell under two equal tops", "dopfc", "Long", &[
            "E|Dorsey p.98-100 and Kirkpatrick & Dahlquist p.374-375: price above its bullish support line, two tops at one price, then the first double bottom sell of the trend: buy the 3-box reversal back up",
            "X|stop just below the prior low; otherwise out on a double bottom sell signal",
            "F|SUBSET: the book's market and relative-strength conditions are not tested",
            "E|Option trend = 0 (Dorsey's Trading Tips p.36): the pattern alone, without the uptrend and first-sell conditions"]),
        d(IDS[4], "P&F broadening top: double top buy, double bottom sell, then buy the next double top", "dopfc", "Long", &[
            "E|Dorsey p.105-106: a top above the last one (buy signal), a lower bottom (sell signal), then another double top buy",
            "X|out on the next double bottom sell (declared reading)"]),
        d(IDS[5], "P&F signal reversed: seven columns of lower tops and bottoms broken by a double top (and the short mirror)", "dopfc", "Long/Short", &[
            "E|Dorsey p.106-109: seven columns, each X lower than the X before and each O lower than the O before, then a double top buy; the bullish signal reversed is the mirror and is sold short",
            "X|out on the opposite simple signal (declared reading)"]),
        d(IDS[6], "P&F Low Pole: after an O column 3+ boxes under the last low is more than half retraced, buy the pullback", "dopfc", "Long", &[
            "E|Dorsey p.103-104: an O column that exceeds the previous one by at least three boxes, more than 50 percent retraced; wait for a pullback and buy there (option: at the next double top)",
            "X|stop below the pole's low; otherwise out on a double bottom sell signal (declared reading)"]),
        StrategyDef { notes: "Point-and-figure chart of daily highs and lows, 3-box reversal, in percentage boxes (option box, 2 percent by default): a declared adaptation, the book uses a table of dollar boxes, not applied to split-adjusted or rupee prices. Entry at the trend line as it is touched (option fill = 1: the signal day's close, 2: the next open). Printed results have not been compared.", ..d(IDS[18], "P&F pullback to the bullish support line: buy the uptrend where it meets the line", "dotip", "Long", &[
            "E|Dorsey's Trading Tips pdf pp.138-140 and 151-152: above its bullish support line, a column of O's comes back down to the line: buy there. The alternative entry printed there (prior chart support) is not run",
            "X|sell when the support line is broken; the stop moves up with the stock: a double bottom sell below the last O column (pp.151-152). The vertical count is a target to trail toward, not an exit",
            "E|Dorsey p.152: a stock in an uptrend may be purchased as it hits the bottom of the trendline: a buy at the line, known before the bar (the open if below), once per O column; a bar that runs one box through the line is bought and stopped the same day",
            "F|[2 unstated] (1) the line is the price of the line's box; (2) boxes of 2 percent (option box), a declared adaptation: the book uses dollar boxes. Options fill = 1 / 2: the column comes within one box of the line (no double bottom sell on that bar), filled at that day's close / the next open"]) },
    ];
    let b = |id: &'static str, name: &'static str, needs_series: &'static [&'static str], rules: &'static [&'static str]| StrategyDef { needs_series, rules,
        notes: "US index ETFs only (SPY, QQQ, DIA, IWM, MDY): NYSE breadth times the chosen fund (book market: the US stock market). Long or cash unless short = 1. Fills at the close of the signal day. Printed results have not been compared.",
        ..d(id, name, "dopfc", "Long/Short", &[]) };
    v.push(b(IDS[7], "NYSE High-Low Index reversal (10-day average of highs / (highs + lows), 3-box chart)", NHNL, &[
        "E|Dorsey p.246: buy on a reversal up from below 30 percent; grid of 2 percent per box, 3-box reversal. NYSE new 52-week highs and lows (#NYSEHI / #NYSELO)",
        "X|Dorsey p.246: sell on a reversal down from above 70 to below 70 percent",
        "F|option signals = 1: a column exceeding the previous top or bottom also buys or sells"]));
    v.push(b(IDS[8], "NYSE advance-decline line against its level 10 days ago", AD, &[
        "E|Dorsey p.250: the Advance-Decline Line is positive short term when it is above its level of 10 days ago",
        "X|out (or short) when it is below that level (declared reading of the other side)"]));
    let r = |id: &'static str, name: &'static str, rules: &'static [&'static str]| StrategyDef { rules, group: "Point-and-figure relative strength (rotation)",
        notes: "Rotation account on actual ETFs (price only), SPY calendar, checked at each week's last close. The relative-strength chart is 100 x close / close in percentage boxes, 3-box reversal; the box size is not printed for these cards (p.182 only says smaller for matrix charts), so it is a parameter. Printed returns have not been compared.",
        ..d(id, name, "dopfc", "Long", &[]) };
    v.push(r(IDS[9], "P&F relative-strength pair switch (bonds or foreign stocks against the S&P 500)", &[
        "E|Dorsey p.301-302: an AGG/SPX relative-strength buy signal means overweight AGG, a sell signal shift to equities; p.170-175 and p.327 treat other pairs the same way",
        "X|hold the other side of the pair",
        "F|SPY stands for SPX; the book's IJS/IVW and ILF/EWJ pairs are not held"]));
    v.push(r(IDS[10], "P&F relative-strength column rotation of the sector ETFs", &[
        "E|Dorsey p.323-326: hold, equally weighted, every sector ETF whose relative-strength chart against the market is in a column of X's; change only on a column change",
        "X|sold when its chart reverses into O's. Option tuesday = 1 (Dorsey's Trading Tips p.92-94): the charts take Tuesday closes only and trades fill there",
        "F|the nine SPDR sector ETFs against SPY stand for about 20 iShares sector ETFs against IYY (not held)"]));
    v.push(r(IDS[11], "P&F international ETF matrix: the five strongest country ETFs", &[
        "E|Dorsey p.327-330: relative-strength chart of every country ETF against every other, rank by buy signals, hold the top five equally weighted",
        "X|a fund that loses significant relative strength is replaced, not rebalanced, by the best one not held",
        "F|20 held country ETFs (book: about 30); losing significant strength = leaving the top half of the ranking (declared reading)"]));
    v.push(StrategyDef { notes: "US index ETFs only (SPY, QQQ, DIA, IWM, MDY): S&P 500 breadth times the chosen fund. Long or cash unless short = 1. Fills at the close of the signal day. Printed results have not been compared.",
        ..b(IDS[12], "Percent of S&P 500 stocks above their 10-week average, reversal from below 30 / above 70", PCT_SERIES, &[
        "E|Dorsey p.244-245: buy when the index of 2 percent boxes (3-box reversal) declines below 30 percent and reverses back up",
        "X|sell when it rises above 70 percent and reverses down below that level. The book says never to use it as the sole indicator",
        "F|today's S&P 500 members of the vault basket (book: NYSE stocks; delisted names missing); 10 weeks = 50 days; a day needs 100 members with data"]) });
    v.push(StrategyDef { notes: "US index ETFs only (SPY, QQQ, DIA, IWM, MDY): S&P 500 breadth times the chosen fund. Long or cash unless short = 1. Fills at the close of the signal day. Today's members only, so the history is survivorship-biased. Printed results have not been compared.", book: "dotip",
        ..b(IDS[15], "S&P 500 Bullish Percent (share of stocks on a P&F buy signal), reversal from below 30 / above 70", BULL_SERIES, &[
        "E|Dorsey's Trading Tips pdf pp.44-47, 223-233: chart the percent of stocks whose last P&F signal is a buy in 2 percent boxes (3-box reversal); buy when it reverses up from below 30 percent",
        "X|sell when it reverses down from above 70 percent and falls below that level",
        "F|[2 unstated] (1) the universe is today's S&P 500 members of the vault basket (book: NYSE stocks; delisted names missing); a day needs 100 members that have given a signal; (2) each stock is charted from its adjusted daily highs and lows in boxes of 2 percent (option box), a declared adaptation: the book uses dollar boxes"]) });
    v.push(StrategyDef { notes: "Single stocks against the market benchmark (S&P 500 for US stocks, NIFTY 50 for Indian ones). Long or cash. Fills at the open after the Tuesday of the signal (option fill = 1: that close). Printed results have not been compared.", needs_series: &["BENCH.C"],
        ..d(IDS[16], "P&F relative strength against the market: own the stock while its RS chart is on a buy signal", "dotip", "Long", &[
        "E|Dorsey's Trading Tips pdf pp.115-119: 100 x stock / market on a point-and-figure chart, updated with Tuesday's close; a column of X's above the previous column of X's is a buy. Option columns = 1: enter only while the chart is also in X's",
        "X|sell when a column of O's falls below the previous column of O's",
        "F|[3 unstated] (1) the market is the served benchmark (book: the Dow or any index you choose, p.119); (2) RS box 6.5 percent (not printed in this book); (3) filled at the next open, option fill = 1: the signal close. Peer RS against a sector index (p.118) is not run: no sector index is held"]) });
    v.push(StrategyDef { notes: "Daily closes, not point and figure. Single stocks against the market benchmark (S&P 500 for US stocks, NIFTY 50 for Indian ones). Long or cash. Fills at the next open (option fill = 1: the signal day's close). Printed results have not been compared.", needs_series: &["BENCH.C"],
        ..d(IDS[17], "Higher bottoms while the market makes lower lows", "dotip", "Long", &[
        "E|Dorsey's Trading Tips pdf p.119: a stock making higher bottoms while the market makes lower lows shows demand, hold or add. Buy when the index's lowest close of the last N days is below that of the N days before, and the stock's is above",
        "X|p.119: the market makes a new high and the stock does not: index closes above its highest close of the previous N days, stock does not",
        "F|[2 unstated] (1) N = 63 trading days (a quarter); (2) judged on each day's close (no waiting day), filled at the next open (option fill = 1: that close). The book names the Dow; the served benchmark is used, as it allows the S&P 500"]) });
    v.push(StrategyDef { notes: "Weekly, not point and figure: judged at each week's last close. Long or cash. Printed results have not been compared.",
        ..d(IDS[19], "Selling climax: a new 52-week low in the week and a higher weekly close", "dotip", "Long", &[
        "E|Dorsey's Trading Tips pdf pp.155-156: the stock makes a new 52-week low during the week and closes the week above the prior week's close (an aggressive, intermediate-term bottom)",
        "X|no exit is printed: sold after N weeks",
        "F|[2 unstated] (1) N = 13 weeks (a quarter, for the printed 'intermediate-term'); (2) bought (and sold) at the open after that week (option fill = 1: the week's last close)"]) });
    v.push(StrategyDef { notes: "Single stocks against the market benchmark (S&P 500 for US stocks, NIFTY 50 for Indian ones). Short or cash. Charts in percentage boxes (option box, 2 percent by default), a declared adaptation: the book uses dollar boxes. Entry at the next open (option fill = 1: the signal day's close); the cover is a resting buy stop. Printed results have not been compared.", needs_series: &["BENCH.C"],
        ..d(IDS[20], "P&F short: after a triple bottom break in a weak downtrend, short the rally", "dotip", "Short", &[
        "E|Dorsey's Trading Tips pdf pp.160-162: stock below its trend line, weak relative strength, a triple bottom broken: short the rally to resistance, the middle of the ten-week band (the 50-day average)",
        "X|buy stop: cover on the next double top buy signal; no profit target (the price objective and reward / risk test are not applied)",
        "F|[3 unstated] (1) the buy stop is that double top (the book says set one, not where); (2) entry at the next open, option fill = 1: the signal close; (3) boxes of 2 percent (option box). The setup stays open until a double top buy or a new uptrend; the rally = a column of X's with the close at or above the 50-day average. The book says not all its listed conditions are needed; sector conditions are not run"]) });
    v.push(StrategyDef { status: Status::NeedsData("point-in-time sector member lists (the book wants 100 or more stocks per sector, p.268)"), dir: "Long",
        ..b(IDS[13], "Sector Bullish Percent reversal", &[], &["E|Dorsey p.266-275: buy a sector on a reversal up from below 30 percent bullish", "X|defense on a reversal down from above 70"]) });
    v.push(d(IDS[14], "P&F signals with the 45-degree trend line: longs above the bullish support line only, shorts below the bearish resistance line only", "dotip", "Long/Short", &[
        "E|Dorsey p.343-346: take a double top buy only while the chart is above its bullish support line, a double bottom sell only while below the bearish resistance line",
        "X|the signal against the trend closes the position and opens nothing (p.344: \"should be limited to long positions\")",
        "A|Option width = 1 (Link, High Probability Trading, D038627 pdf 265 and 169 = printed 248 and 152; not Dorsey): the same trend-only breakout system also takes the profit at \"the width of the previous congestion\": the height of the double top or bottom, measured from the break, or the opposite signal, whichever comes first. This is ONE reading (pdf 186 also speaks of the sideways length on the chart). The box and the trend line are Dorsey's, because Link prints none",
        "F|[2 unstated] (1) lines start as on the trend-line break card; the first, arbitrary line gives no trade; (2) on a future the box is the mean daily high-low range of the series' first 100 bars (no box per market is printed for these), so no trade before bar 101; stocks and indices use the standard scale"]));
    v
}

/// The series of `PCT` by date from the S&P 500 basket.
pub fn pct_above_series(cat: &crate::baskets::Catalogue) -> Option<std::collections::BTreeMap<String, f64>> {
    let mut count: std::collections::BTreeMap<String, (u32, u32)> = Default::default(); // above, with data
    for m in cat.members("us_sp500") {
        let rows = match cat.adjusted_rows(&m.key) { Ok(r) => r, Err(e) => { eprintln!("warning: {PCT} not built: {} {e}", m.key); return None; } };
        let mut sum = 0.0;
        for i in 0..rows.len() {
            sum += rows[i].close;
            if i >= 50 { sum -= rows[i - 50].close; }
            if i >= 49 { let c = count.entry(rows[i].date.clone()).or_default(); c.0 += (rows[i].close > sum / 50.0) as u32; c.1 += 1; }
        }
    }
    let out: std::collections::BTreeMap<String, f64> = count.into_iter().filter(|(_, c)| c.1 >= 100).map(|(d, c)| (d, 100.0 * c.0 as f64 / c.1 as f64)).collect();
    (!out.is_empty()).then_some(out)
}

/// Per day, whether the stock's last P&F signal (double top / double bottom) is a buy; None before its first signal.
fn buy_states(hl: impl Iterator<Item = (f64, f64)>, pct_box: f64) -> Vec<Option<bool>> {
    let q = (1.0 + pct_box / 100.0).ln();
    let (level, level_low) = (|p: f64| (p.ln() / q + 1e-9).floor() as i64, |p: f64| (p.ln() / q - 1e-9).ceil() as i64);
    let mut cols: Vec<Col> = Vec::new();
    let mut state = None;
    hl.map(|(h, l)| {
        if !(h > 0.0 && l > 0.0) { return state; }
        if cols.is_empty() { let k = level(l); cols.push(Col { up: true, lo: k, hi: k }); }
        step(&mut cols, level(h), level_low(l));
        let (n, cur) = (cols.len(), *cols.last().unwrap());
        let d = if cur.up { 1 } else { -1 };
        if n >= 3 && ext(cur, d) > ext(cols[n - 3], d) { state = Some(cur.up); }
        state
    }).collect()
}

/// The extra-series name of `BULL` for a box of `b` percent.
pub(crate) fn bull_key(b: i64) -> String { if b == 2 { BULL.into() } else { format!("{BULL}_{b}") } }

/// The series of `BULL` by date from the S&P 500 basket, one per box size 1 to 10 percent.
pub fn bullish_series(cat: &crate::baskets::Catalogue) -> Vec<(String, std::collections::BTreeMap<String, f64>)> {
    let mut count: Vec<std::collections::BTreeMap<String, (u32, u32)>> = vec![Default::default(); 10]; // on a buy, with a signal
    for m in cat.members("us_sp500") {
        let rows = match cat.adjusted_rows(&m.key) { Ok(r) => r, Err(e) => { eprintln!("warning: {BULL} not built: {} {e}", m.key); return Vec::new(); } };
        for (b, count) in (1..).zip(&mut count) {
            for (r, s) in rows.iter().zip(buy_states(rows.iter().map(|r| (r.high, r.low)), b as f64)) {
                if let Some(buy) = s { let c = count.entry(r.date.clone()).or_default(); c.0 += buy as u32; c.1 += 1; }
            }
        }
    }
    (1..).zip(count).map(|(b, count)| (bull_key(b), count.into_iter().filter(|(_, c)| c.1 >= 100).map(|(d, c)| (d, 100.0 * c.0 as f64 / c.1 as f64)).collect::<std::collections::BTreeMap<_, _>>()))
        .filter(|(_, m)| !m.is_empty()).collect()
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let i = IDS.iter().position(|x| *x == id)?;
    let v = ["Davis patterns", "45-degree trend line", "Catapult", "Shakeout", "Broadening top", "Signal reversed", "Low Pole", "High-Low Index", "A/D line, 10 days", "RS pair switch", "RS column rotation", "Country ETF matrix", "Percent above 10 weeks", "Sector Bullish Percent", "Trend-line filter", "Market Bullish Percent", "Stock relative strength", "Strength in a falling market", "Pullback to support", "Weekly selling climax", "Short the rally"][i];
    Some(("pnf", "Point-and-figure patterns", v))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !IDS.contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let short = p("short", "Also sell short (1 = yes)", 1., 0., 1., 1.);
    let fill = p("fill", "Fill at the signal day's close instead of the next open (1 = yes)", 0., 0., 1., 1.);
    let boxes = p("box", "Box, percent (declared adaptation: the book uses dollar boxes)", 2., 1., 10., 1.);
    Some(match id {
        "pnf_davis" => vec![p("pattern", "1 rising bottom, 2 triple, 3 ascending triple, 4 spread triple, 5 triangle, 6 triple with rising lows", 2., 1., 6., 1.),
            p("early", "Pattern 2 only: enter on the first reversal when 3 boxes are gained (Rivalland p.136-137)", 0., 0., 1., 1.), short],
        "pnf_catapult" => vec![p("half", "Half on the throwback, half on the double top (1 = yes)", 0., 0., 1., 1.), short],
        "pnf_shakeout" => vec![p("trend", "Require the uptrend and the first sell signal of it (0 = off: the pattern as Dorsey's Trading Tips p.36 prints it)", 1., 0., 1., 1.)],
        "pnf_trendline" => vec![short, p("hold", "Hold until the opposite trend line breaks, not the next simple signal (Dorsey p.110-115; 1 = yes)", 0., 0., 1., 1.)],
        "pnf_signal_reversed" => vec![short],
        "pnf_trend_filter" => vec![short, p("width", "Also take profit one congestion height past the breakout (Link, High Probability Trading p.248 and p.152; 1 = yes)", 0., 0., 1., 1.)],
        "pnf_highlow" => vec![p("signals", "Also act on a previous top / bottom being passed (1 = yes)", 0., 0., 1., 1.), p("short", "Also sell short (1 = yes)", 0., 0., 1., 1.)],
        "pnf_pct10" => vec![p("short", "Also sell short (1 = yes)", 0., 0., 1., 1.)],
        "pnf_bullish_pct" => vec![p("short", "Also sell short (1 = yes)", 0., 0., 1., 1.), boxes],
        "pnf_sector_bp" => vec![],
        "pnf_short_rally" => vec![boxes, fill],
        "pnf_pullback" => vec![p("within", "Instead of the line itself: buy within this percent above it, with positive relative strength in X's (Dorsey p.193-194 prints 10; 0 = off)", 0., 0., 25., 1.), boxes,
            p("fill", "0 = buy at the trend line as it is touched (p.152; with within above 0: the next open), 1 = the signal day's close, 2 = the next open", 0., 0., 2., 1.)],
        "pnf_selling_climax" => vec![p("weeks", "Weeks held", 13., 1., 52., 1.), fill],
        "pnf_market_lows" => vec![p("days", "Window in trading days", 63., 5., 252., 1.), fill],
        "pnf_stock_rs" => vec![p("box", "Relative-strength box, percent", 6.5, 1., 10., 0.5), p("columns", "Enter only while the RS chart is also in a column of X's (1 = yes)", 0., 0., 1., 1.), fill],
        "pnf_ad10" => vec![p("short", "Also sell short (1 = yes)", 0., 0., 1., 1.)],
        "pnf_rs_pair" => vec![p("pair", "1 = AGG against SPY, 2 = EFA against SPY", 1., 1., 2., 1.), p("read", "0 = last buy / sell signal, 1 = current column", 0., 0., 1., 1.), p("box", "Relative-strength box, percent", 6.5, 1., 10., 0.5)],
        "pnf_rs_columns" => vec![p("box", "Relative-strength box, percent", 6.5, 1., 10., 0.5), p("tuesday", "Chart and trade on Tuesday closes (Dorsey's Trading Tips p.92; 1 = yes)", 0., 0., 1., 1.)],
        "pnf_rs_matrix" => vec![p("box", "Relative-strength box, percent", 6.5, 1., 10., 0.5)],
        "pnf_low_pole" => vec![p("entry", "0 = on the pullback, 1 = at the next double top", 0., 0., 1., 1.)],
        _ => vec![],
    })
}

#[derive(Clone, Copy)]
pub(crate) struct Col { pub(crate) up: bool, pub(crate) lo: i64, pub(crate) hi: i64 }

/// Adds one day to the chart; true when a new column was started.
pub(crate) fn step(cols: &mut Vec<Col>, hb: i64, lb: i64) -> bool {
    let cur = cols.last_mut().unwrap();
    if cur.up {
        if hb > cur.hi { cur.hi = hb; } else if lb <= cur.hi - 3 { let c = Col { up: false, lo: lb, hi: cur.hi - 1 }; cols.push(c); return true; }
    } else if lb < cur.lo { cur.lo = lb; } else if hb >= cur.lo + 3 { let c = Col { up: true, lo: cur.lo + 1, hi: hb }; cols.push(c); return true; }
    false
}
/// The far end of a column and its near end, mirrored for the bearish side (`d` = +1 bullish, -1 bearish).
pub(crate) fn ext(c: Col, d: i64) -> i64 { if d > 0 { c.hi } else { -c.lo } }
pub(crate) fn opp(c: Col, d: i64) -> i64 { if d > 0 { c.lo } else { -c.hi } }

/// Level (mirrored) the current column has to pass for Davis pattern `n`, or None when the earlier columns do not fit.
pub(crate) fn davis_level(cols: &[Col], n: i64, d: i64) -> Option<i64> {
    let l = cols.len();
    let x = |k: usize| (l > k).then(|| ext(cols[l - 1 - k], d)); // same-direction columns: k = 2, 4, 6, 8 back
    let o = |k: usize| (l > k).then(|| opp(cols[l - 1 - k], d)); // opposite columns: k = 1, 3 back
    let a = x(2)?;
    match n {
        1 => (o(1)? > o(3)?).then_some(a),
        2 => (x(4)? == a).then_some(a),
        3 => (a > x(4)?).then_some(a), // three rising tops with today's (K&D p.369)
        4 => {
            let tops: Vec<i64> = [2, 4, 6, 8].iter().filter_map(|&k| x(k)).collect();
            let top = *tops.iter().max()?;
            let first = tops.iter().position(|&t| t == top)?;
            let last = tops.iter().rposition(|&t| t == top)?;
            tops[first..=last].iter().any(|&t| t < top).then_some(top)
        }
        5 => (a < x(4)? && o(1)? > o(3)?).then_some(a),
        6 => (x(4)? == a && o(1)? > o(3)?).then_some(a), // Rivalland p.118-128: triple top with rising lows (falling highs for the short)
        _ => None,
    }
}

fn mk(d: i64, legs: Vec<Leg>, i: usize, px: f64, why: &str, open: bool) -> Trade {
    let signal_i = if open { legs[0].i } else { i };
    Trade { dir: d as f64, legs, exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, v: f64| p.get(k).copied().unwrap_or(v);
    let next = g("fill", 0.) < 0.5; // next open unless fill = 1 (R4 #1065)
    if id.starts_with("pnf_rs_") { return Some(vec![]); } // portfolio cards: books/rotation.rs runs them
    if id == "pnf_sector_bp" { return Some(vec![]); }
    if id == "pnf_market_lows" {
        let Some(m) = x.series("BENCH.C") else { return Some(vec![]) };
        let n = g("days", 63.) as usize;
        let low = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
        let high = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut want = vec![0i8; x.r.len()];
        for i in n..x.r.len() {
            if m[i] > high(&m[i - n..i]) && x.c[i] <= high(&x.c[i - n..i]) { want[i] = -1; }
            else if i + 1 >= 2 * n {
                let (a, b) = (i + 1 - 2 * n, i + 1 - n);
                if low(&m[b..=i]) < low(&m[a..b]) && low(&x.c[b..=i]) > low(&x.c[a..b]) { want[i] = 1; }
            }
        }
        return Some(timing(x, from, to, &want, false, "market new high, stock did not", next));
    }
    if id == "pnf_stock_rs" {
        let Some(m) = x.series("BENCH.C") else { return Some(vec![]) };
        let days = super::rotation::tuesdays(&x.r.iter().map(|r| crate::day_number(&r.date)).collect::<Vec<_>>());
        let pick = |c: &[f64]| days.iter().map(|&k| c[k]).collect::<Vec<f64>>();
        let columns = g("columns", 0.) >= 0.5;
        let mut want = vec![0i8; x.r.len()];
        for (&k, (column, signal)) in days.iter().zip(rs_states(&pick(&x.c), &pick(m), g("box", 6.5))) {
            want[k] = if signal < 0 { -1 } else if signal > 0 && (!columns || column > 0) { 1 } else { 0 };
        }
        return Some(timing(x, from, to, &want, false, "relative strength sell signal", next));
    }
    if id == "pnf_selling_climax" {
        let day: Vec<i64> = x.r.iter().map(|r| crate::day_number(&r.date)).collect();
        let week = |k: usize| (day[k] + 3).div_euclid(7);
        let hold = g("weeks", 13.) as usize;
        let mut want = vec![0i8; x.r.len()];
        let (mut s, mut held) = (0, None::<usize>); // first bar of this week, weeks held so far
        for i in 0..=to {
            if i > 0 && week(i) != week(i - 1) { s = i; }
            if !(if i + 1 < day.len() { week(i + 1) != week(i) } else { (day[i] + 3).rem_euclid(7) == 4 }) || i < from { continue; }
            if let Some(n) = held {
                if n + 1 >= hold { want[i] = -1; held = None; } else { held = Some(n + 1); }
                continue;
            }
            if s == 0 || week(0) > week(i) - 52 { continue; }
            let a = (0..s).rev().take_while(|&k| week(k) >= week(i) - 52).last().unwrap_or(s);
            let low = |r: std::ops::Range<usize>| x.l[r].iter().copied().fold(f64::INFINITY, f64::min);
            if a < s && low(s..i + 1) < low(a..s) && x.c[i] > x.c[s - 1] { want[i] = 1; held = Some(0); }
        }
        return Some(timing(x, from, to, &want, false, "holding period ended", next));
    }
    if id == "pnf_pct10" || id == "pnf_bullish_pct" {
        let key = if id == "pnf_pct10" { PCT.to_string() } else { bull_key(g("box", 2.).round() as i64) };
        let Some(v) = x.extra.get(&key) else { return Some(vec![]) };
        return Some(timing(x, from, to, &chart30_70(&v[..=to], false), g("short", 0.) >= 0.5, "breadth turned", false));
    }
    if id == "pnf_highlow" || id == "pnf_ad10" {
        let names = if id == "pnf_highlow" { NHNL } else { AD };
        let (Some(a), Some(b)) = (x.extra.get(names[0]), x.extra.get(names[1])) else { return Some(vec![]) };
        let want = if id == "pnf_highlow" { highlow(a, b, to, g("signals", 0.) >= 0.5) } else { ad10(a, b, to) };
        return Some(timing(x, from, to, &want, g("short", 0.) >= 0.5, "breadth turned", false));
    }
    let short = g("short", 1.) >= 0.5;
    let (pattern, half, entry) = (g("pattern", 2.).round() as i64, g("half", 0.) >= 0.5, g("entry", 0.).round() as i64);
    let hold = id == "pnf_trendline" && g("hold", 0.) >= 0.5;
    let trend = id == "pnf_shakeout" && g("trend", 1.) >= 0.5;
    let within = if id == "pnf_pullback" { g("within", 0.) } else { 0. };
    // relative strength against the market as of the latest Tuesday
    let mut rs = Vec::new();
    if within > 0. || id == "pnf_short_rally" {
        let Some(m) = x.series("BENCH.C") else { return Some(vec![]) };
        let days = super::rotation::tuesdays(&x.r.iter().map(|r| crate::day_number(&r.date)).collect::<Vec<_>>());
        let pick = |c: &[f64]| days.iter().map(|&k| c[k]).collect::<Vec<f64>>();
        rs = vec![(0i8, 0i8); x.r.len()];
        for (&k, s) in days.iter().zip(rs_states(&pick(&x.c), &pick(m), 6.5)) { rs[k..].fill(s); }
    }
    let mut used = 0; // the O column already bought (`within`)
    // lane K2 (R4 #1046): back-adjusted futures can be negative or any size, so their box is in the contract's own points
    let bx = (id == "pnf_trend_filter" && crate::futures::ctx_market(x).is_some() && x.r.len() > 100)
        .then(|| (0..100).map(|i| x.h[i] - x.l[i]).sum::<f64>() / 100.).filter(|&b| b > 0.);
    let from = if bx.is_some() { from.max(100) } else { from };
    if from >= to { return Some(vec![]); }
    // R4 #1065: the single-stock cards use percentage boxes, ln of the box width
    let stock = id == "pnf_pullback" || id == "pnf_short_rally";
    let q = stock.then(|| (1.0 + g("box", 2.) / 100.0).ln());
    let touch = id == "pnf_pullback" && within == 0. && g("fill", 0.) < 0.5; // resting buy at the line (p.152)
    let next_open = stock && !touch && (next || g("fill", 0.) > 1.5);
    let level = |p: f64| if let Some(q) = q { (p.ln() / q + 1e-9).floor() as i64 } else { bx.map_or_else(|| level(p), |b| (p / b + 1e-9).floor() as i64) };
    let level_low = |p: f64| if let Some(q) = q { (p.ln() / q - 1e-9).ceil() as i64 } else { bx.map_or_else(|| level_low(p), |b| (p / b - 1e-9).ceil() as i64) };
    let price_of = |k: i64| if let Some(q) = q { (k as f64 * q).exp() } else { bx.map_or_else(|| price_of(k), |b| k as f64 * b) };
    let first = level(x.c[from]);
    let mut cols = vec![Col { up: true, lo: first, hi: first }];
    let mut pos: Option<(i64, Vec<Leg>, Option<i64>)> = None; // direction, legs, stop box (exit when passed)
    let mut out: Vec<Trade> = Vec::new();
    // trend line: (bullish?, column the line starts at, box at that column, is it the arbitrary first line?)
    let (mut bull, mut k0, mut v0, mut seed) = (true, 0usize, first - 1, true);
    let mut sells_in_trend = 0;
    let mut pending: Option<i64> = None; // direction to fill at this bar's open
    let width = id == "pnf_trend_filter" && g("width", 0.) >= 0.5;
    let mut goal = 0.0; // `width`: the open position's target price
    // catapult / Low Pole setup: (direction, column index of the triple breakout or the pole, box level)
    let mut setup: [Option<(usize, i64)>; 2] = [None, None];
    for i in from + 1..=to {
        let (hb, lb) = (level(x.h[i]), level_low(x.l[i]));
        let before = *cols.last().unwrap();
        // (O column, line box) of the resting buy, both known before the bar
        let order = (touch && bull && !seed && pos.is_none()).then(|| {
            let o_col = if before.up { cols.len() } else { cols.len() - 1 };
            let at = v0 + (o_col - k0) as i64;
            let above = if before.up { before.hi > at } else { before.lo > at };
            (above && used != o_col && x.l[i] <= price_of(at) * (1. + 1e-9)).then_some((o_col, at))
        }).flatten();
        let created = step(&mut cols, hb, lb);
        let n = cols.len();
        let cur = cols[n - 1];
        let d: i64 = if cur.up { 1 } else { -1 };
        // has today's column just passed this (mirrored) level?
        let passed = |lv: i64| ext(cur, d) > lv && (created || ext(before, d) <= lv);
        let signal = n >= 3 && passed(ext(cols[n - 3], d)); // double top (d=1) or double bottom (d=-1)
        // fill price one box past the mirrored level, or the open when it is already beyond
        let fill = |lv: i64| if d > 0 { x.o[i].max(price_of(lv + 1)) } else { x.o[i].min(price_of(-lv - 1)) };
        let turn = if d > 0 { x.o[i].max(price_of(cur.lo + 2)) } else { x.o[i].min(price_of(cur.hi - 2)) }; // 3-box reversal price

        // trend line breaks
        let mut line_break = 0;
        let line = if bull { v0 + (n - 1 - k0) as i64 } else { v0 - (n - 1 - k0) as i64 };
        let broke = if bull { !cur.up && cur.lo < line } else { cur.up && cur.hi > line };
        if broke {
            let (k, v) = line_start(&cols[k0.min(n - 1)..], !bull);
            let k = k0 + k;
            if !seed { line_break = if bull { -1 } else { 1 }; }
            bull = !bull; k0 = k; v0 = v; seed = false; sells_in_trend = 0;
        }

        // one box past the broken line, or the open when it is already beyond
        let line_px = if line_break > 0 { x.o[i].max(price_of(line + 1)) } else { x.o[i].min(price_of(line - 1)) };

        if let Some(bd) = pending.take() { pos = Some((bd, vec![Leg { i, px: x.o[i], w: 1. }], None)); }

        // exits
        if let Some((pd, legs, stop)) = pos.take() {
            let stopped = stop.is_some_and(|s| if pd > 0 { cur.lo < s && !cur.up } else { cur.hi > s && cur.up });
            let broken = id == "pnf_pullback" && line_break == -pd;
            let reversal = if hold { line_break == -pd } else { broken || (signal && d != pd) };
            if stopped {
                let s = price_of(stop.unwrap() - pd); // one box past the level
                out.push(mk(pd, legs, i, if pd > 0 { x.o[i].min(s) } else { x.o[i].max(s) }, "stop", false));
            } else if reversal {
                let (px, why) = if hold || broken { (line_px, "trend line broken") } else { (fill(ext(cols[n - 3], d)), "simple reversal signal") };
                out.push(mk(pd, legs, i, px, why, false));
            } else if width && (if pd > 0 { x.h[i] >= goal } else { x.l[i] <= goal }) {
                out.push(mk(pd, legs, i, if pd > 0 { x.o[i].max(goal) } else { x.o[i].min(goal) }, "congestion width", false));
                continue; // no new entry on the day the target is taken
            } else { pos = Some((pd, legs, stop)); }
        }
        if signal && d < 0 && id == "pnf_shakeout" { sells_in_trend += 1; }

        // entries: (direction, price, weight, stop box)
        let mut buy: Option<(i64, f64, f64, Option<i64>)> = None;
        let flat = pos.is_none();
        match id {
            "pnf_davis" => if flat {
                if let Some(lv) = davis_level(&cols, pattern, d).filter(|&lv| passed(lv)) { buy = Some((d, fill(lv), 1., None)); }
                // jump in early: two equal tops, a higher low, and at least 3 boxes between the reversal box and the breakout box
                if buy.is_none() && g("early", 0.) >= 0.5 && pattern == 2 && created && n >= 5 {
                    let e = |k: usize| ext(cols[n - 1 - k], d);
                    let o = |k: usize| opp(cols[n - 1 - k], d);
                    if e(2) == e(4) && o(1) > o(3) && e(2) + 1 - (opp(cur, d) + 2) >= 3 { buy = Some((d, turn, 1., None)); }
                }
            },
            "pnf_trendline" => if flat && line_break != 0 { buy = Some((line_break, line_px, 1., None)); },
            "pnf_short_rally" => {
                if bull || (signal && d > 0) { setup[1] = None; }
                else if !seed && signal && davis_level(&cols, 2, d).is_some_and(|lv| passed(lv)) && rs[i].1 < 0 { setup[1] = Some((n, 0)); }
                if flat && setup[1].is_some() && cur.up && i >= 49 && x.c[i] >= x.c[i - 49..=i].iter().sum::<f64>() / 50. { buy = Some((-1, x.c[i], 1., None)); }
            }
            "pnf_pullback" if within > 0. => if flat && bull && !seed && !cur.up && used != n && !signal && rs[i] == (1, 1) {
                let line = price_of(v0 + (n - 1 - k0) as i64);
                if x.c[i] > line && x.c[i] <= line * (1. + within / 100.) { buy = Some((1, x.c[i], 1., None)); used = n; }
            },
            "pnf_pullback" if touch => if let Some((o_col, at)) = order {
                used = o_col;
                let legs = vec![Leg { i, px: x.o[i].min(price_of(at)), w: 1. }];
                let s = price_of(at - 1); // the line is broken one box under it
                if x.l[i] <= s * (1. + 1e-9) { out.push(mk(1, legs, i, x.o[i].min(s), "stop", false)); } else { pos = Some((1, legs, None)); }
            },
            "pnf_pullback" => if flat && bull && !seed && !cur.up && !signal { // the bar of a double bottom sell is not bought
                let at = v0 + (n - 1 - k0) as i64 + 1; // one box above the line
                if cur.lo < at + 1 && cur.lo >= at - 1 && (created || before.lo > at) { buy = Some((1, x.c[i], 1., None)); }
            },
            "pnf_trend_filter" => if flat && signal && !seed && (d > 0) == bull { buy = Some((d, fill(ext(cols[n - 3], d)), 1., None)); },
            "pnf_catapult" => {
                let s = (d < 0) as usize;
                // a setup on the other side of today's column is the throwback after that side's breakout
                let t = 1 - s;
                if let Some((b, _)) = setup[t] {
                    if n - 1 > b + 2 || (signal && n - 1 != b) { setup[t] = None; }
                    else if half && created && n - 1 == b + 1 && flat { buy = Some((-d, turn, 0.5, None)); }
                }
                if let Some((b, _)) = setup[s] {
                    if n - 1 == b + 2 && signal {
                        // never stack: full size only from flat, the second half only on an open half
                        let held: f64 = pos.as_ref().filter(|q| q.0 == d).map_or(0., |q| q.1.iter().map(|l| l.w).sum());
                        let w = if half { if held == 0.5 { 0.5 } else { 0. } } else if held == 0. { 1. } else { 0. };
                        if w > 0. { buy = Some((d, fill(ext(cols[n - 3], d)), w, None)); }
                        setup[s] = None;
                    }
                }
                if davis_level(&cols, 2, d).is_some_and(|lv| passed(lv)) { setup[s] = Some((n - 1, ext(cols[n - 3], d))); }
            }
            "pnf_shakeout" => if flat && created && cur.up && n >= 5 {
                // the column before today's is the shakeout O column; the two X columns before it topped at one price
                let (oc, a, b, prior) = (cols[n - 2], cols[n - 3], cols[n - 5], cols[n - 4]);
                if (!trend || (bull && !seed && sells_in_trend == 1)) && a.hi == b.hi && oc.lo < prior.lo { buy = Some((1, turn, 1., Some(oc.lo))); }
            },
            "pnf_broadening" => if flat && signal && d > 0 && n >= 5 && cols[n - 3].hi > cols[n - 5].hi && cols[n - 2].lo < cols[n - 4].lo {
                buy = Some((1, fill(cols[n - 3].hi), 1., None));
            },
            "pnf_signal_reversed" => if flat && signal && n >= 7 {
                let e = |k: usize| ext(cols[n - 1 - k], d);
                let o = |k: usize| opp(cols[n - 1 - k], d);
                if e(2) < e(4) && e(4) < e(6) && o(1) < o(3) && o(3) < o(5) { buy = Some((d, fill(e(2)), 1., None)); }
            },
            "pnf_low_pole" => {
                // setup[0] = (column of the pole, its low box); retraced means the X column after it is over half way back
                if let Some((k, lo)) = setup[0] {
                    let pole = cols[k];
                    if cols[n - 1].lo < lo && !cur.up { setup[0] = None; }
                    else if n - 1 >= k + 1 && (cols[k + 1].hi - lo) * 2 > pole.hi - lo + 1 {
                        let go = if entry == 0 { created && !cur.up && n - 1 == k + 2 } else { signal && d > 0 && n - 1 >= k + 3 };
                        if go && flat {
                            let px = if entry == 0 { x.o[i].min(price_of(cur.hi - 2)) } else { fill(ext(cols[n - 3], d)) };
                            buy = Some((1, px, 1., Some(lo)));
                            setup[0] = None;
                        }
                    }
                }
                if !cur.up && n >= 3 && cur.lo <= cols[n - 3].lo - 3 { setup[0] = Some((n - 1, cur.lo)); }
            }
            _ => {}
        }
        let Some((bd, px, w, stop)) = buy else { continue };
        if i < from || (bd < 0 && !short) { continue; }
        if next_open { if i < to { pending = Some(bd); } continue; }
        if width {
            // Link: the move is about as long as the congestion is high, measured from the break
            let (top, base) = (ext(cols[n - 3], bd), opp(cols[n - 2], bd));
            let at = if bd > 0 { price_of(top + 1) } else { price_of(-top - 1) };
            let height = (at - if bd > 0 { price_of(base) } else { price_of(-base) }).abs();
            goal = at + bd as f64 * height;
            // entry day: the path passes the entry before it can reach the target
            if if bd > 0 { x.h[i] >= goal && px < goal } else { x.l[i] <= goal && px > goal } {
                out.push(mk(bd, vec![Leg { i, px, w }], i, goal, "congestion width", false));
                continue;
            }
        }
        match pos.as_mut() {
            Some(q) if q.0 == bd => q.1.push(Leg { i, px, w }),
            _ => pos = Some((bd, vec![Leg { i, px, w }], stop)),
        }
    }
    if let Some((d, legs, _)) = pos { out.push(mk(d, legs, to, x.c[to], "open", true)); }
    if stock { out.iter_mut().for_each(|t| t.entry_kind = if touch { "limit" } else if next_open { "open" } else { "close" }); }
    Some(out)
}

/// Per bar (column, signal) of the chart of 100 * a / b: +1 X / last signal a buy, -1 O / sell, 0 not yet known
/// (the first column is arbitrary). A day with a missing close keeps the last state.
pub(crate) fn rs_states(a: &[f64], b: &[f64], pct_box: f64) -> Vec<(i8, i8)> {
    let mut cols: Vec<Col> = Vec::new();
    let mut state = (0i8, 0i8);
    a.iter().zip(b).map(|(&a, &b)| {
        if !(a > 0.0 && b > 0.0) { return state; }
        let v = (100.0 * a / b).ln() / (1.0 + pct_box / 100.0).ln();
        let (k, kl) = (v.floor() as i64, (v - 1e-9).ceil() as i64);
        if cols.is_empty() { cols.push(Col { up: true, lo: k, hi: k }); return state; }
        step(&mut cols, k, kl);
        let (n, cur) = (cols.len(), *cols.last().unwrap());
        if n >= 2 { state.0 = if cur.up { 1 } else { -1 }; }
        if n >= 3 {
            let d = if cur.up { 1 } else { -1 };
            if ext(cur, d) > ext(cols[n - 3], d) { state.1 = d as i8; }
        }
        state
    }).collect()
}

/// +1 / -1 on the days the High-Low Index chart says buy / sell, 0 otherwise.
fn highlow(nh: &[f64], nl: &[f64], to: usize, previous: bool) -> Vec<i8> {
    let mut days: Vec<f64> = Vec::new();
    let avg: Vec<f64> = (0..=to).map(|i| {
        if !(nh[i] + nl[i] > 0.0) { return f64::NAN; }
        days.push(100.0 * nh[i] / (nh[i] + nl[i]));
        if days.len() < 10 { f64::NAN } else { days[days.len() - 10..].iter().sum::<f64>() / 10.0 }
    }).collect();
    chart30_70(&avg, previous)
}

/// Buy / sell marks of a percent index charted in 2-point boxes (box k = 2k percent) with the 30 and 70 levels.
fn chart30_70(values: &[f64], previous: bool) -> Vec<i8> {
    let mut want = vec![0i8; values.len()];
    let mut cols: Vec<Col> = Vec::new();
    for (i, &v) in values.iter().enumerate() {
        if !v.is_finite() { continue; }
        let (b, bl) = ((v / 2.0).floor() as i64, (v / 2.0 - 1e-9).ceil() as i64);
        if cols.is_empty() { cols.push(Col { up: true, lo: b, hi: b }); continue; }
        let before = *cols.last().unwrap();
        let created = step(&mut cols, b, bl);
        let (n, cur) = (cols.len(), *cols.last().unwrap());
        // reversal up from a column that reached below 30 (box 15 = 30 percent)
        if created && cur.up && before.lo < 15 { want[i] = 1; }
        // a column of O's that started above 70 gets below 70 (box 35)
        if !cur.up && cur.hi + 1 > 35 && cur.lo < 35 && (created || before.lo >= 35) { want[i] = -1; }
        if previous && n >= 3 {
            let d = if cur.up { 1 } else { -1 };
            let lv = ext(cols[n - 3], d);
            if ext(cur, d) > lv && (created || ext(before, d) <= lv) { want[i] = d as i8; }
        }
    }
    want
}

/// Sign of the advance-decline line's change over the last 10 days (the sum of the daily advances minus declines).
fn ad10(adv: &[f64], dec: &[f64], to: usize) -> Vec<i8> {
    (0..=to).map(|i| {
        if i < 9 { return 0; }
        let s: f64 = (i - 9..=i).map(|j| adv[j] - dec[j]).sum();
        if s > 0.0 { 1 } else if s < 0.0 { -1 } else { 0 }
    }).collect()
}

/// Long on +1, out (short when asked) on -1, at that day's close, or at the next open (`next`).
pub(crate) fn timing(x: &Ctx, from: usize, to: usize, want: &[i8], short: bool, why: &str, next: bool) -> Vec<Trade> {
    let mut out = Vec::new();
    let mut pos: Option<(i64, usize)> = None;
    let px = |k: usize| if next { x.o[k] } else { x.c[k] };
    let trade = |d: i64, e: usize, i: usize, why: &str, open: bool| Trade { entry_kind: if next { "open" } else { "close" }, signal_i: if open { e } else { i - next as usize },
        ..mk(d, vec![Leg { i: e, px: px(e), w: 1. }], i, if open { x.c[i] } else { px(i) }, why, open) };
    for i in from..=to {
        let (w, f) = (want[i] as i64, i + next as usize); // f = the bar that fills
        if w == 0 || f > to { continue; }
        if let Some((d, e)) = pos { if d != w { out.push(trade(d, e, f, why, false)); pos = None; } }
        if pos.is_none() && (w > 0 || short) { pos = Some((w, f)); }
    }
    if let Some((d, e)) = pos { out.push(trade(d, e, to, "open", true)); }
    out
}

/// Where the new trend line starts after a break: a support line one box under the lowest column, a resistance
/// line one box over the highest. Of equal extremes the later column, both ways (R4 #1115: a line from the earlier
/// one is already pierced by the later).
fn line_start(since: &[Col], support: bool) -> (usize, i64) {
    if support {
        let (k, c) = since.iter().enumerate().rev().min_by_key(|(_, c)| c.lo).unwrap();
        (k, c.lo - 1)
    } else {
        let (k, c) = since.iter().enumerate().max_by_key(|(_, c)| c.hi).unwrap();
        (k, c.hi + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    /// The price of box `k` on the 2 percent scale.
    fn pc(k: f64) -> f64 { 1.02f64.powf(k) }
    // $20-$100 band, one box per dollar: each pair is one day's (high, low)
    fn go(id: &str, days: &[(f64, f64)]) -> Vec<(i8, usize, f64, usize, bool)> {
        let r: Vec<Row> = days.iter().enumerate().map(|(i, (h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (*h + *l) / 2.0, high: *h, low: *l, close: *h - 0.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run(id, &x, 0, r.len() - 1, &Params::new()).unwrap().iter().map(|t| (t.dir as i8, t.legs[0].i, t.legs[0].px, t.exit_i, t.open)).collect()
    }
    #[test]
    fn triple_top_buys_and_the_double_bottom_sells() {
        // X to 55, O to 52, X to 55, O to 52, X to 56 (triple top breakout at 56), O to 51 (double bottom)
        let t = go("pnf_davis", &[(50.5, 50.2), (55.5, 50.2), (54.0, 52.0), (55.5, 53.0), (54.0, 52.0), (56.5, 53.2), (55.0, 51.0)]);
        // the last day is also a triple bottom, so the short side opens there
        assert_eq!(t, vec![(1, 5, 56.0, 6, false), (-1, 6, 51.0, 6, true)]);
    }
    #[test]
    fn shakeout_without_the_trend_conditions() {
        // two tops at 55, a double bottom at 51, then the 3-box reversal up (bought at 54); no drawn uptrend
        let r: Vec<Row> = [(50.5, 50.2), (55.5, 50.2), (54.0, 52.0), (55.5, 53.0), (54.0, 51.0), (54.5, 51.5)].iter().enumerate()
            .map(|(i, &(h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (h + l) / 2.0, high: h, low: l, close: h - 0.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let go = |t: f64| run("pnf_shakeout", &x, 0, r.len() - 1, &Params::from([("trend".into(), t)])).unwrap().iter().map(|t| (t.legs[0].i, t.legs[0].px)).collect::<Vec<_>>();
        assert_eq!(go(1.0), vec![]);
        assert_eq!(go(0.0), vec![(5, 54.0)]);
    }
    #[test]
    fn trend_line_hold_exits_at_the_line_not_the_signal() {
        // O to 45 breaks the arbitrary line, X to 57 breaks resistance (buy 55), O to 41 breaks support at 46 (out 45)
        let r: Vec<Row> = [(50.5, 50.2), (55.5, 50.2), (54.0, 44.2), (57.5, 50.0), (50.0, 40.2)].iter().enumerate()
            .map(|(i, &(h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (h + l) / 2.0, high: h, low: l, close: h - 0.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("pnf_trendline", &x, 0, r.len() - 1, &Params::from([("hold".into(), 1.0)])).unwrap();
        assert_eq!(t.iter().map(|t| (t.dir as i8, t.legs[0].i, t.legs[0].px, t.exit_i, t.open)).collect::<Vec<_>>(), vec![(1, 3, 55.0, 4, false), (-1, 4, 45.0, 4, true)]);
    }
    #[test]
    fn a_stock_is_on_a_buy_after_a_double_top_until_a_double_bottom() {
        // X to 55, O to 52, X to 56 (double top), O to 51 (double bottom)
        let s = buy_states([(50.5, 50.2), (55.5, 50.2), (54.0, 52.0), (56.5, 53.2), (55.0, 51.0)].into_iter().map(|(h, l)| (pc(h), pc(l))), 2.0);
        assert_eq!(s, vec![None, None, None, Some(true), Some(false)]);
    }
    #[test]
    fn stock_rs_buys_on_the_rs_buy_signal_and_sells_on_the_sell() {
        // weekly Tuesdays against a flat market; in 6.5 % boxes: up 5, down 4, up 6 (buy), down 6 (no new low), one more (sell)
        let c: Vec<f64> = [0.5, 5.5, 1.5, 7.5, 1.5, 0.5].iter().map(|&e| 100.0 * 1.065f64.powf(e)).collect();
        let r: Vec<Row> = ["2000-01-04", "2000-01-11", "2000-01-18", "2000-01-25", "2000-02-01", "2000-02-08"].iter().zip(&c)
            .map(|(d, &c)| Row { ticker: "T".into(), date: d.to_string(), open: c, high: c, low: c, close: c, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("BENCH.C".into(), vec![100.; r.len()]);
        let go = |fill: f64| run("pnf_stock_rs", &x, 0, r.len() - 1, &Params::from([("fill".into(), fill)])).unwrap().iter().map(|t| (t.dir as i8, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        assert_eq!(go(1.0), vec![(1, 3, 5, false)]);
        assert_eq!(go(0.0), vec![(1, 4, 5, true)]);
    }
    #[test]
    fn higher_bottoms_in_a_falling_market_until_the_market_alone_makes_a_high() {
        let c = [10., 10., 11., 11., 11., 11.];
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: c, high: c, low: c, close: c, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("BENCH.C".into(), vec![100., 101., 99., 98., 99., 102.]);
        let go = |fill: f64| run("pnf_market_lows", &x, 0, r.len() - 1, &Params::from([("days".into(), 2.0), ("fill".into(), fill)])).unwrap().iter().map(|t| (t.dir as i8, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        assert_eq!(go(1.0), vec![(1, 3, 5, false)]);
        assert_eq!(go(0.0), vec![(1, 4, 5, true)]); // the exit signal on the last bar has no next open
    }
    #[test]
    fn pullback_buys_at_the_support_line_and_sells_when_it_breaks() {
        // up, down through the old low (first line), back up through the resistance line, then down to the new support and through it
        let r: Vec<Row> = [50., 55., 51., 47., 60., 48., 45.].iter().enumerate()
            .map(|(i, &h)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: pc(h), high: pc(h), low: pc(h), close: pc(h - 0.1), volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let go = |fill: f64| run("pnf_pullback", &x, 0, r.len() - 1, &Params::from([("fill".into(), fill)])).unwrap().iter().map(|t| (t.dir as i8, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        assert_eq!(go(1.0), vec![(1, 5, 6, false)]);
        assert_eq!(go(2.0), vec![(1, 6, 6, false)]); // next open
        // touch fill (default), line at box 48: (bar 5 open = high, low) -> (entry, exit bar, exit)
        for (o, l, entry, exit_i, exit) in [(50., 48., 48., 6, 45.), (50., 46., 48., 5, 47.), (47.5, 47.5, 47.5, 6, 45.), (46., 46., 46., 5, 46.)] {
            let mut r = r.clone();
            (r[5].open, r[5].high, r[5].low) = (pc(o), pc(o), pc(l));
            let t = run("pnf_pullback", &Ctx::new(&r, &r, &[]), 0, r.len() - 1, &Params::new()).unwrap();
            assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i), (1, 5, exit_i), "{o} {l}");
            assert!((t[0].legs[0].px - pc(entry)).abs() < 1e-9 && (t[0].exit_px - pc(exit)).abs() < 1e-9, "{o} {l}: {} {}", t[0].legs[0].px, t[0].exit_px);
        }
    }
    #[test]
    fn selling_climax_needs_a_new_52_week_low_and_a_higher_week() {
        let r: Vec<Row> = (0..70).map(|i| {
            let (low, close) = if i == 60 { (40., 55.) } else { (50., 50.) };
            Row { ticker: "T".into(), date: format!("{}-{:02}-{:02}", 2000 + i / 48, 1 + i / 4 % 12, 7 + 7 * (i % 4)), open: 50., high: 56., low, close, volume: None }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let go = |fill: f64| run("pnf_selling_climax", &x, 0, r.len() - 1, &Params::from([("weeks".into(), 3.0), ("fill".into(), fill)])).unwrap().iter().map(|t| (t.dir as i8, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        assert_eq!(go(1.0), vec![(1, 60, 63, false)]);
        assert_eq!(go(0.0), vec![(1, 61, 64, false)]);
    }
    #[test]
    fn short_rally_waits_for_the_triple_bottom_then_the_average() {
        let mut c = vec![60.; 50];
        c.extend([50., 55., 50., 55.]);
        c.extend([49.; 51]);
        c.extend([53., 56.]);
        let c: Vec<f64> = c.into_iter().map(pc).collect();
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &c)| Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c, high: c, low: c, close: c, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // relative strength in 6.5 % boxes: 5, 1, 5, then 0 = a sell
        x.extra.insert("BENCH.C".into(), c.iter().enumerate().map(|(i, &c)| c / 1.065f64.powf(match i { 0..=13 => 5.5, 14..=20 => 1.5, 21..=27 => 5.5, _ => 0.5 })).collect());
        let go = |fill: f64| run("pnf_short_rally", &x, 0, r.len() - 1, &Params::from([("fill".into(), fill)])).unwrap().iter().map(|t| (t.dir as i8, t.legs[0].i, t.exit_i, t.open)).collect::<Vec<_>>();
        assert_eq!(go(1.0), vec![(-1, 105, 106, false)]);
        assert_eq!(go(0.0), vec![(-1, 106, 106, false)]);
    }
    #[test]
    fn trend_filter_waits_for_a_real_line() {
        // the first line is arbitrary, so the triple top gives nothing; the last day breaks it and is a double bottom: short
        let t = go("pnf_trend_filter", &[(50.5, 50.2), (55.5, 50.2), (54.0, 52.0), (55.5, 53.0), (54.0, 52.0), (56.5, 53.2), (55.0, 51.0)]);
        assert_eq!(t, vec![(-1, 6, 51.0, 6, true)]);
    }
    #[test]
    fn width_option_takes_profit_one_congestion_height_past_the_break() {
        // line break down (short 51), then X up and a double top buy above the new support line, then a long rally
        let days = [(50.5, 50.2), (55.5, 50.2), (54.0, 52.0), (55.5, 53.0), (54.0, 52.0), (56.5, 53.2), (55.0, 51.0), (58.5, 52.0), (55.0, 54.0), (66.0, 55.5)];
        let r: Vec<Row> = days.iter().enumerate().map(|(i, &(h, l))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 3), open: (h + l) / 2.0, high: h, low: l, close: h - 0.1, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let go = |w: f64| run("pnf_trend_filter", &x, 0, r.len() - 1, &Params::from([("width".into(), w)])).unwrap();
        let (off, on) = (go(0.), go(1.));
        assert!(off.iter().all(|t| t.reason != "congestion width"));
        let t = on.iter().find(|t| t.reason == "congestion width").expect("target reached");
        assert!(t.dir > 0.0 && t.exit_px > t.legs[0].px);
    }
    #[test]
    fn line_starts_at_the_later_of_equal_extremes() {
        let c = |up, lo, hi| super::Col { up, lo, hi };
        let cols = [c(false, 5, 9), c(true, 6, 12), c(false, 5, 11), c(true, 6, 12)];
        assert_eq!(super::line_start(&cols, true), (2, 4));
        assert_eq!(super::line_start(&cols, false), (3, 13));
    }
    #[test]
    fn breadth_cards() {
        // 50 percent, then 10 percent from day 10, then 90 percent from day 25
        let nh: Vec<f64> = (0..40).map(|i| if i < 10 { 50.0 } else if i < 25 { 10.0 } else { 90.0 }).collect();
        let nl: Vec<f64> = nh.iter().map(|h| 100.0 - h).collect();
        let w = highlow(&nh, &nl, 39, false);
        assert_eq!(w.iter().position(|&v| v > 0), Some(25));
        assert_eq!(ad10(&nh, &nl, 39)[24], -1);
        assert_eq!(ad10(&nh, &nl, 39)[39], 1);
    }
    #[test]
    fn rs_chart_column_and_signal() {
        let a = [100., 80., 100., 70., 130.];
        let s = rs_states(&a, &[100.; 5], 6.5);
        assert_eq!(s[1], (-1, 0));
        assert_eq!(s[2], (1, 0));
        assert_eq!(s[3], (-1, -1));
        assert_eq!(s[4], (1, 1));
    }
    #[test]
    fn broadening_top_buys_the_second_double_top() {
        // X 55, O 52, X 56 (buy signal), O 51 (sell signal), X 57 (buy again)
        let t = go("pnf_broadening", &[(50.5, 50.2), (55.5, 50.2), (54.0, 52.0), (56.5, 53.0), (55.0, 51.0), (57.5, 52.0)]);
        assert_eq!(t, vec![(1, 5, 57.0, 5, true)]);
    }
    #[test]
    fn signal_reversed_needs_seven_columns() {
        // tops 60, 58, 56 and bottoms 54, 52, 50, then X past 56
        let t = go("pnf_signal_reversed", &[(50.5, 50.2), (60.5, 50.2), (59.0, 54.0), (58.5, 55.0), (57.0, 52.0), (56.5, 53.0), (55.0, 50.0), (57.5, 51.0)]);
        assert_eq!(t, vec![(1, 7, 57.0, 7, true)]);
    }
}
