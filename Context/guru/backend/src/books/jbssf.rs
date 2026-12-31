//! Jake Bernstein, "How to Trade the New Single Stock Futures" (Dearborn Trade, 2002). Book id `jbssf`.
//! Source copy: Books/Jake Bernstein/How to Trade the New Single Stock Futures.pdf (printed page = PDF page - 24).
//! Transcription and checks: library/jbssf/. The MAC, channel surfing, momentum divergence and 30-minute breakout
//! chapters repeat methods already in jb624 / jbudt / jb30d and are not re-coded. Helpers come from `jb624` / `jb30d`.
//! The Ch.8 three-moving-average reversal (4/9/18) and the Ch.11 MOM/MA timing method are coded 2026-10-22
//! (bernstein-g1 full reading, authors/bernstein/agents/jbssf/methods.json).
use super::jb30d::seasonal;
use super::jbcaf::machine;
use super::jb624::{finish, getp, mark_open, new_trade, stop_fill};
use crate::connors::{claim, sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jbssf";

/// Rules admitted after the 2026-10-22 full reading (authors/bernstein/g1-admission/SOURCE-CONTRACT.md) and an
/// independent chronological Python ledger check. The book trades single stock futures (and S&P futures for the
/// seasonal): actual stocks, indices and ETFs are a declared application. Nothing is held in this book's coded list.
pub const REVIEWED: &[&str] = &["jbssf_sp_jan", "jbssf_gap", "jbssf_mom_ma", "jbssf_trendline", "jbssf_ma3", "jbssf_mac_3c"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }
/// The gap trade reads the open (gap test, stop entry at a gapped open).
pub fn reads_open(id: &str) -> bool { id == "jbssf_gap" || id == "jbssf_mac_3c" || id == "jbssf_trendline" }

/// R4 #1262: Bernstein, Profit in the Futures Markets (D056400), key dates (pp.118-127). (id, market, entry, exit, direction, default close-only stop %)
const KEY_DATES: &[(&str, (u32, u32), (u32, u32), f64, f64)] = &[
    ("jbssf_kd_zs_1026", (10, 26), (11, 7), 1.0, 0.0),
    ("jbssf_kd_zb_1028", (10, 28), (11, 23), 1.0, 0.0),
    ("jbssf_kd_gc_0414", (4, 14), (5, 14), -1.0, 5.0),
    // R4 #1266, rows 5580/5581 (D001165 p.143): month days are declared choices, the page names only "late"
    ("jbssf_crude_feb_aug", (2, 25), (8, 25), 1.0, 0.0),
    ("jbssf_fueloil_aug", (8, 1), (12, 1), 1.0, 0.0),
];
pub const SPREAD_ID: &str = "jbssf_kd_oats_corn_0717";
pub fn is_spread(id: &str) -> bool { id == SPREAD_ID }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    is_spread(id).then(|| super::abellsp::seasonal(&(SPREAD_ID, "&ZO", "&ZC", (7, 17), (8, 2), "", ""), x, from, to))
}

const KD_DATES: &str = "E|\"the trade is executed on the close of trading the next business day\" when the market is closed on the date (p.118-120): in on the close of the printed entry date, out on the close of the printed exit date";
const KD_NOTE: &str = "Printed for one contract month; run on the Norgate continuous contract of the market as a labelled stand-in. The printed trade table is the book's own record, not a test of this run.";

macro_rules! def {
    ($id:expr, $name:expr, $group:expr, $dir:expr, $status:expr, $rules:expr, $notes:expr) => {
        StrategyDef { id: $id, name: $name, group: $group, session: 0, dir: $dir, status: $status, needs_volume: false,
            needs_vix: false, needs_series: &[], book: BOOK, rules: $rules, notes: $notes, claim: None }
    };
}

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::Live;
    vec![
        StrategyDef { claim: claim("19", "94.73%", "9.78 pts avg profit", "1/12-1/18", "Mar S&P futures 1983-2001"),
          ..def!("jbssf_sp_jan", "S&P key-date seasonal: long Jan 12 to Jan 18", "Ch.12 · A Seasonal Strategy", "Long", Live,
            &["E|\"MAR S&P 500 LONG Enter: 1/12 Exit: 1/18 Stop: 3\" (Figure 12.1, p.142): \"buying on the close of trading January 12 every year ... and exiting the position on the close of trading January 18\" (p.142-143)",
              "E|\"For cases in which the market was closed on the ideal entry date, the trade would be executed on the close of business the next day\" (p.143); the printed list rolls exits the same way (1/20/86, 1/19/87)",
              "X|\"the trade carries a 3 percent closing basis stop loss\" (p.143)"],
            "March S&P futures replaced by the index (same underlying). Printed trade list 1983-2001 (19 trades) is compared trade by trade in library/jbssf/.") },
        def!("jbssf_gap", "Gap trade (5% of yesterday's range), exit on the close", "Ch.11 · Advanced Technical Methods", "Long/Short", Live,
            &["E|\"If an SSF opens above the high of the previous day by at least 5 percent of the previous daily trading range (i.e., high - low of day), then sell short on a penetration back below the high of the previous day\" (p.132)",
              "E|\"If an SSF contract opens on a gap below the low of the previous day by 5 percent or more of the previous daily trading range, then sell short [sic] on a penetration back above the low of the previous day\" (p.132): read as a buy, per the book's own gap-down description (\"there is a tendency for the rest of the day to be higher\", p.128)",
              "X|\"Exit the trade at the end of the day\" (p.132)",
              "X|\"Use a risk management or dollar stop loss\" (p.132): no level given, so none is applied"],
            "Entry = a stop order at yesterday's high (sell) / low (buy). The scale-out and intraday trailing stop suggestions have no levels and are not coded."),
        def!("jbssf_mom_ma", "MOM/MA 28 timing (two closes), stop-and-reverse", "Ch.11 · Advanced Technical Methods", "Long/Short", Live,
            &["F|\"Calculate a 28-day momentum indicator. Calculate a 28-day moving average of the momentum indicator\" (p.136); momentum = today's close minus the close 28 days ago (p.133)",
              "E|\"When the 28-day momentum indicator rises above the 28-day moving average ... a change in trend to the upside has likely started ... Buy and sell signals are generated accordingly\" (p.136); \"two consecutive closes by the momentum above its MA signals a buy, whereas two consecutive closes below its MA signals a sell\" (Figure 11.16, p.140)",
              "X|[Read, B] The opposite signal closes the position and reverses it; fills on the close of the second close",
              "X|No stop: the author: \"this approach is not a trading system but rather a timing method. In order to function as a complete trading system, the method needs additional features, such as a risk management stop loss\" (p.139); none is invented here"],
            "Declared reading: the book's signals in both directions run as a stop-and-reverse with no stop (the author calls it a timing method). p.closes=1 uses the text's single cross (p.136) instead of the Figure 11.16 two-close rule. A long-only MOM/MA 28 with a single-cross exit is jbsmsw_mom_ma. [Unstated choices, honest count 3 (R4 #400/#408)] (1) the opposite signal closes and reverses the position [Read, B]; (2) the fill is on the close of the second close; (3) the two-close rule (Figure 11.16) is the default instead of the single cross."),
        def!("jbssf_trendline", "Trend line reaction: buy just above a rising support line, out on a close below it", "Ch.8 · Trend Lines", "Long/Short", Live,
            &["F|\"Support line: A line connecting at least three nonconsecutive turning points on a bar chart, slanting in a horizontal or upward direction and running under prices\" (p.75); resistance line the mirror",
              "E|\"Trade with the trend\": in an uptrend \"Enter your price order slightly above the support line\" (p.85); here a rising support line is the uptrend",
              "E|\"The reverse procedure would hold true for selling short\" (p.85): sell just below a falling resistance line",
              "X|\"Liquidate your position as soon as your price has closed below the trend line\" (p.85); two consecutive closes is the printed option (p.closes=2)",
              "X|Objective: \"reverse positions once a new trend line signal has formed\" (p.85); no resistance-line target is run"],
            "Declared: a turning low is lower than the 3 bars on each side; the line runs through the first and third of the last three turning lows, which rise, with the middle one within half of the 10-day average range of it; a line with a close below it since its first point is dead; the order rests a quarter of that range above the line. A day that fills both sides while flat is skipped. p.ret=1 is the return line (pp.75-78, 86), off by default: after a close above a falling resistance line, buy the fall back to it (short mirror); it adds no new count. [Unstated choices, count 4: (1) turning-point strength 3; (2) line tolerance; (3) leeway above the line; (4) the objective is the opposite signal, not a resistance line.]"),
        def!("jbssf_ma3", "Three moving averages 4/9/18, reversing", "Ch.8 · Moving Averages", "Long/Short", Live,
            &["F|\"the 4-day, 9-day, and 18-day moving averages seem to work best together\" (p.90); a moving average is the average of the last N closes (p.87)",
              "E|\"Buy when all three moving averages have crossed in an upward direction\" (p.92): [Read, B] the 4-day above the 9-day above the 18-day, filled on the close of the first bar with that order",
              "E|\"Sell and sell short when all three moving averages have crossed in a downward direction\" (p.92): 4-day below 9-day below 18-day",
              "X|\"Moving average systems are based on reversals. In other words, when a long position is closed out, a short position is entered\" (p.92)"],
            "Simple moving averages of closes. Equal averages are not an order. No stop is given (the book: \"you don't know your stop loss before entering a trade\", p.93). Differs from kftsm_4_9_18 (Kaufman's own reading). [Unstated choices, honest count 3 (R4 #400/#408)] (1) crossed is read as the 4 > 9 > 18 ordered state on the first bar with that order [Read, B]; (2) the fill is on the close of that bar; (3) equal averages are not an order. Second source (lane K6, 20 Dec 2026, catalogue row D056400): Bernstein, Profit in the Futures Markets (2002), Ch.5 pp.81-85, the same rule in the same words (4-, 9- and 18-day averages 'seem to work best together', Figs 5-7 to 5-9; 'buy or reverse ... when all three moving averages have crossed in an upward direction', 'trade at every reversal'). Same reading and same unstated choices as above; text only, no calculation change. Its Swiss franc tables (Figs 5-10, 5-11, 1975-2001) are for a dual and a three exponential average whose lengths the book does not print, so they are not a reference for this card."),
        def!("jbssf_mac_3c", "MAC 10/8 with a 3-day average of closes, always in", "Profit in the Futures Markets · Ch.13", "Long/Short", Live,
            &["F|10-day average of the highs, 8-day average of the lows, 3-day average of the closes (Figures 13-4 to 13-7, pp.218-221)",
              "E|[Read from the arrows of Figures 13-5 and 13-6] buy when the 3-day close average crosses above the 10-day high average; sell when it crosses below the 8-day low average",
              "X|\"being in the market at all times\" (p.219): each signal closes the position and reverses it; no stop (\"losses could sometimes get very large\")",
              "E|Fill at the next day's open"],
            "Not the rule of jbcaf_mac_10h8l (two closes outside the channel). Author's examples: coffee, silver and Swiss franc futures. [Choices: (1) the trigger is the channel edge, read from the arrows; fill at the next open.]"),
        def!("jbssf_kd_zs_1026", "Key date: soybeans long, 26 October to 7 November", "Profit in the Futures Markets · Ch.6 key dates", "Long", Live,
            &["E|\"January Soybeans\" long, close of 26 October to close of 7 November (Figure 6-13, pdf 123: 33 trades, 25 winners)", KD_DATES, "X|No stop is printed"], KD_NOTE),
        def!("jbssf_kd_zb_1028", "Key date: T-bonds long, 28 October to 23 November", "Profit in the Futures Markets · Ch.6 key dates", "Long", Live,
            &["E|Treasury bond futures long, close of 28 October to close of 23 November (Figure 6-15, pdf 125: 24 trades, 21 winners)", KD_DATES, "X|No stop is printed"], KD_NOTE),
        def!("jbssf_kd_gc_0414", "Key date: gold short, 14 April to 14 May", "Profit in the Futures Markets · Ch.6 key dates", "Short", Live,
            &["E|Gold futures short, close of 14 April to close of 14 May (Figure 6-16, pdf 126: 27 trades, 21 winners)", KD_DATES,
              "X|[Read from the table, no stop is named] 5 percent close-only stop: the table leaves early twice, both at -5.2 percent, and no held trade lost more"], KD_NOTE),
        def!(SPREAD_ID, "Key date spread: long oats / short corn, 17 July to 2 August", "Profit in the Futures Markets · Ch.6 key dates", "Long/Short", Live,
            &["E|July corn against July oats, 17 July to 2 August (Figure 6-17, pdf 127: 31 trades, 24 winners). The printed prices are oats minus corn, so the trade is long oats, short corn, one contract each", KD_DATES,
              "X|No stop is printed. The table leaves early once (29 July 1974, -32.75); no stop is added"],
            "July contracts are not held: continuous Norgate oats (&ZO) and corn (&ZC) as a labelled stand-in; runs in the oats context. [Choices: (1) which leg is long, read from the printed prices; (2) no stop.]"),
        def!("jbssf_crude_feb_aug", "Seasonal chart: crude oil long, late February to late August", "Ch.12 · A Seasonal Strategy", "Long", Live,
            &["E|Figure 12.3, weekly November crude oil futures: \"You can see the tendency for higher prices from late February through late August\" (p.143)",
              "E|Declared: in on the close of 25 February, out on the close of 25 August (next trading day when the market is closed)",
              "X|No stop is given for this pattern"],
            "A tendency read from a chart, not a tested trade, and it has no stop. A run that includes 2020 publishes nothing: through the April-May 2020 contract rolls the adjusted series falls 65 points from the 25 February entry while crude traded near 50, a loss larger than the entry price. End the run on 31 December 2019 to see the earlier years. [Unstated choices, count 2: (1) the entry day; (2) the exit day.]"),
        def!("jbssf_fueloil_aug", "Seasonal chart: fuel oil long, August to late in the year", "Ch.12 · A Seasonal Strategy", "Long", Live,
            &["E|Figure 12.2, cash fuel oil 1938-1997: \"a strong tendency for prices to rise from August until late in the year\" (p.143)",
              "E|Declared: in on the close of 1 August, out on the close of 1 December (next trading day when the market is closed)",
              "X|No stop is given for this pattern"],
            "A tendency read from a monthly chart of cash fuel oil, not a tested trade, and it has no stop; run on heating oil futures (&HO). [Unstated choices, count 2: (1) the entry day; (2) the exit day.]"),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "jbssf_sp_jan" => ("jbssf_seasonal", "S&P key-date seasonal (SSF book)", "Jan 12-Jan 18, 3% close stop"),
        "jbssf_gap" => ("jbssf_gap", "Gap trade (SSF book)", "5% of range, exit on the close"),
        "jbssf_mom_ma" => ("jbssf_mom_ma", "MOM/MA 28 (SSF book)", "Two closes, stop-and-reverse"),
        "jbssf_trendline" => ("jbssf_trendline", "Trend line reaction (SSF book)", "Three-point line, close stop, reversing"),
        "jbssf_ma3" => ("jbssf_ma3", "Three moving averages (SSF book)", "4/9/18, reversing"),
        "jbssf_mac_3c" => ("jbssf_mac_3c", "MAC with 3-day close average", "10-high / 8-low, always in"),
        "jbssf_kd_zs_1026" | "jbssf_kd_zb_1028" | "jbssf_kd_gc_0414" => ("jbssf_keydates", "Bernstein key dates (Profit in the Futures Markets)", "Figures 6-13, 6-15, 6-16"),
        "jbssf_crude_feb_aug" | "jbssf_fueloil_aug" => ("jbssf_oil_seasonal", "Oil seasonals (SSF book)", "Crude Feb-Aug, fuel oil Aug-Dec"),
        SPREAD_ID => ("jbssf_keydates", "Bernstein key dates (Profit in the Futures Markets)", "Figure 6-17 spread"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if is_spread(id) { return None; }
    Some(match id {
        "jbssf_sp_jan" => vec![p("entry_m", "Entry month", 1., 1., 12., 1.), p("entry_d", "Entry day", 12., 1., 31., 1.), p("exit_m", "Exit month", 1., 1., 12., 1.),
            p("exit_d", "Exit day", 18., 1., 31., 1.), p("stop_pct", "Close-only stop (% below entry)", 3., 0.5, 10., 0.5)],
        "jbssf_gap" => vec![p("gs_pct", "Gap size, % of yesterday's range (at least)", 5., 0., 25., 1.)],
        "jbssf_mom_ma" => vec![p("mom", "Momentum length", 28., 5., 60., 1.), p("ma", "MA of momentum (bars)", 28., 5., 60., 1.),
            p("closes", "Consecutive closes beyond the MA (2 = Figure 11.16, 1 = text)", 2., 1., 3., 1.)],
        "jbssf_trendline" => vec![p("k", "Turning point: bars on each side", 3., 1., 10., 1.), p("tol", "Middle point off the line, at most (10-day average ranges)", 0.5, 0.1, 2., 0.1),
            p("lee", "Order above the line (10-day average ranges)", 0.25, 0., 1., 0.05), p("closes", "Closes beyond the line to get out (2 = printed option)", 1., 1., 2., 1.),
            p("ret", "Return line instead (0/1, pp.75-78)", 0., 0., 1., 1.)],
        "jbssf_ma3" => vec![p("fast", "Fast MA", 4., 2., 20., 1.), p("mid", "Middle MA", 9., 3., 50., 1.), p("slow", "Slow MA", 18., 5., 100., 1.)],
        "jbssf_mac_3c" => vec![p("hi", "Average of highs (bars)", 10., 2., 30., 1.), p("lo", "Average of lows (bars)", 8., 2., 30., 1.), p("cl", "Average of closes (bars)", 3., 1., 10., 1.)],
        _ => vec![p("stop_pct", "Close-only stop (% of entry price; 0 = none)", KEY_DATES.iter().find(|c| c.0 == id)?.4, 0., 10., 0.5)],
    })
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !id.starts_with("jbssf_") || params(id).is_none() || is_spread(id) || to >= x.c.len() || from > to {
        return None;
    }
    let g = |k: &str| getp(id, p, k);
    match id {
        "jbssf_sp_jan" => Some(seasonal(x, from, to, (g("entry_m"), g("entry_d")), (g("exit_m"), g("exit_d")), g("stop_pct"))),
        "jbssf_gap" => {
            let mut out = Vec::new();
            for i in from.max(1)..=to {
                let gs = g("gs_pct") / 100.0 * (x.h[i - 1] - x.l[i - 1]);
                let (d, lvl) = if x.o[i] > x.h[i - 1] && x.o[i] >= x.h[i - 1] + gs { (-1.0, x.h[i - 1]) } else if x.o[i] < x.l[i - 1] && x.o[i] <= x.l[i - 1] - gs { (1.0, x.l[i - 1]) } else { continue };
                if let Some(px) = stop_fill(x, i, d, lvl) {
                    out.push(finish(new_trade(d, i, px, "stop", i - 1), i, x.c[i], i, "End of day"));
                }
            }
            mark_open(&mut out, None, x, to);
            Some(out)
        }
        "jbssf_mom_ma" => {
            let u = |k: &str| g(k).round().max(1.0) as usize;
            let (k, need) = (u("mom"), u("closes"));
            let mom: Vec<f64> = (0..x.c.len()).map(|i| if i >= k { x.c[i] - x.c[i - k] } else { f64::NAN }).collect();
            let ma = sma(&mom, u("ma"));
            let (mut last, mut ab, mut be) = (0i8, 0usize, 0usize);
            let sig: Vec<Option<i8>> = (0..x.c.len()).map(|i| {
                if !ma[i].is_finite() { ab = 0; be = 0; return None; }
                let e = 1e-9 * x.c[i].abs(); // a float-noise tie is not a cross
                ab = if mom[i] - ma[i] > e { ab + 1 } else { 0 };
                be = if ma[i] - mom[i] > e { be + 1 } else { 0 };
                let s = if ab >= need { 1 } else if be >= need { -1 } else { 0 };
                (s != 0 && s != last).then(|| { last = s; s })
            }).collect();
            let side = |w: &str| format!("momentum {w} its {}-day MA ({need} closes)", u("ma"));
            Some(machine(x, from, to, &sig, None, false, [&side("above"), &side("below"), ""]))
        }
        "jbssf_trendline" => Some(trendline(x, from, to, g("k").round().max(1.0) as usize, g("tol"), g("lee"), g("closes").round().max(1.0) as usize, g("ret") >= 0.5)),
        "jbssf_ma3" => {
            let u = |k: &str| g(k).round().max(1.0) as usize;
            let (a, b, c) = (sma(&x.c, u("fast")), sma(&x.c, u("mid")), sma(&x.c, u("slow")));
            let mut last = 0i8;
            let sig: Vec<Option<i8>> = (0..x.c.len()).map(|i| {
                if !(a[i].is_finite() && b[i].is_finite() && c[i].is_finite()) { return None; }
                let gt = |p: f64, q: f64| p - q > 1e-9 * q.abs(); // equal averages (within float noise) are not an order
                let s = if gt(a[i], b[i]) && gt(b[i], c[i]) { 1 } else if gt(b[i], a[i]) && gt(c[i], b[i]) { -1 } else { 0 };
                (s != 0 && s != last).then(|| { last = s; s })
            }).collect();
            let order = |op: &str| format!("{} {op} {} {op} {}-day MAs", u("fast"), u("mid"), u("slow"));
            Some(machine(x, from, to, &sig, None, false, [&order(">"), &order("<"), ""]))
        }
        "jbssf_mac_3c" => {
            let u = |k: &str| g(k).round().max(1.0) as usize;
            let (hi, lo, cl) = (sma(&x.h, u("hi")), sma(&x.l, u("lo")), sma(&x.c, u("cl")));
            let gt = |p: f64, q: f64| p - q > 1e-9 * q.abs();
            let mut last = 0i8;
            let sig: Vec<Option<i8>> = (0..x.c.len()).map(|i| {
                if !(hi[i].is_finite() && lo[i].is_finite() && cl[i].is_finite()) { return None; }
                let s = if gt(cl[i], hi[i]) { 1 } else if gt(lo[i], cl[i]) { -1 } else { 0 };
                (s != 0 && s != last).then(|| { last = s; s })
            }).collect();
            let (mut out, mut cur): (Vec<Trade>, Option<Trade>) = (vec![], None);
            for i in from.max(1)..=to {
                let Some(s) = sig[i - 1] else { continue };
                let d = s as f64;
                if cur.as_ref().is_some_and(|t| t.dir == d) { continue; }
                if let Some(t) = cur.take() { out.push(finish(t, i, x.o[i], i - 1, if d > 0.0 { "3-day close average above the 10-day high average" } else { "3-day close average below the 8-day low average" })); }
                cur = Some(new_trade(d, i, x.o[i], "open", i - 1));
            }
            mark_open(&mut out, cur, x, to);
            Some(out)
        }
        _ => {
            let c = KEY_DATES.iter().find(|c| c.0 == id)?;
            let stop = g("stop_pct");
            super::jbstb::key_date(x, from, to, c.3, c.1, c.2, if stop > 0.0 { stop } else { 1e9 })
        }
    }
}

/// R4 #1266 row 5572 (D001165 p.85): limit just off a three-point trend line, out on a close beyond it or on the
/// opposite signal. Shorts are the same rule on the negated chart.
fn trendline(x: &Ctx, from: usize, to: usize, k: usize, tol: f64, lee: f64, closes: usize, ret: bool) -> Vec<Trade> {
    let n = x.c.len();
    let range: Vec<f64> = (0..n).map(|i| x.h[i] - x.l[i]).collect();
    let adr = sma(&range, 10);
    let neg = |v: &[f64]| v.iter().map(|a| -a).collect::<Vec<f64>>();
    let charts = [(1.0, x.o.clone(), x.h.clone(), x.l.clone(), x.c.clone()), (-1.0, neg(&x.o), neg(&x.l), neg(&x.h), neg(&x.c))];
    // turning lows (support) or, for the return line, turning highs (the line that was broken)
    let turns: Vec<Vec<usize>> = charts.iter().map(|(_, _, h, l, _)| (k..n.saturating_sub(k)).filter(|&i| (i - k..=i + k).all(|j| j == i || if ret { h[i] > h[j] } else { l[i] < l[j] })).collect()).collect();
    let mut pos = crate::books::tselhs::Book::new();
    let (mut held, mut bad): ((usize, usize, usize), usize) = ((0, 0, 0), 0); // chart, anchors of the position's line; closes beyond it
    for t in from.max(1)..=to {
        let a10 = adr[t - 1];
        if !a10.is_finite() { continue; }
        let mut fills = vec![];
        for (m, (s, o, h, l, c)) in charts.iter().enumerate() {
            if *s == pos.side() { continue; }
            let known = turns[m].partition_point(|&i| i + k < t);
            if known < 3 { continue; }
            let (a, b, d) = (turns[m][known - 3], turns[m][known - 2], turns[m][known - 1]);
            let v = if ret { h } else { l };
            let line = |i: usize| v[a] + (v[d] - v[a]) / (d - a) as f64 * (i - a) as f64;
            if (v[b] - line(b)).abs() > tol * a10 { continue; }
            if ret {
                // a falling resistance line, closed above after its third point and not closed back under since
                let Some(j) = (d..t).find(|&i| c[i] > line(i)) else { continue };
                if v[d] >= v[a] || (j..t).any(|i| c[i] < line(i)) { continue; }
            } else if v[d] <= v[a] || (a..t).any(|i| c[i] < line(i)) { continue; }
            let level = line(t) + lee * a10;
            if l[t] <= level { fills.push((m, a, d, o[t].min(level))); }
        }
        // two fills while flat: the order inside the day is unknown, neither is taken
        if let [(m, a, d, px)] = fills[..] {
            let s = charts[m].0;
            if pos.side() != 0.0 { pos.exit(t, s * px, "opposite trend line signal"); }
            pos.enter(s, t, s * px, "limit");
            held = (m, a, d);
            bad = 0;
        }
        if pos.side() == 0.0 { continue; }
        let (m, a, d) = held;
        let (s, _, h, l, c) = &charts[m];
        let v = if ret { h } else { l };
        let line = v[a] + (v[d] - v[a]) / (d - a) as f64 * (t - a) as f64;
        bad = if c[t] < line { bad + 1 } else { 0 };
        if bad >= closes { pos.exit(t, s * c[t], "close beyond the trend line"); }
    }
    pos.done(to, x.c[to])
}

#[cfg(test)]
mod i2_dump {
    use super::*;
    /// Lane I2 (R4 #376): hand-run dump of jbssf_sp_jan on the Indian index files for the pandas reference
    /// (I2_CSV=<idx_data.csv> I2_OUT=<file.csv> cargo test --release i2_jbssf_dump -- --ignored).
    #[test]
    #[ignore]
    fn i2_jbssf_dump() {
        use std::io::Write;
        let (csv, out) = (std::env::var("I2_CSV").unwrap(), std::env::var("I2_OUT").unwrap());
        let data = crate::load_csv(&csv).unwrap();
        let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        writeln!(f, "id,ticker,dir,entry_date,entry_px,exit_date,exit_px").unwrap();
        for t in ["NIFTY 50", "NIFTYBANK", "NIFTYMIDCAP100"] {
            let Some(rows) = data.get(t) else { continue };
            let x = Ctx::new(rows, &[], &[]);
            for z in run("jbssf_sp_jan", &x, 0, rows.len() - 1, &Params::new()).unwrap() {
                writeln!(f, "jbssf_sp_jan,{t},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod r4_1262 {
    use super::*;
    #[test]
    fn mac_3c_reverses_at_the_next_open() {
        let rows: Vec<crate::Row> = (0..60).map(|i| { let c = if i < 30 { 100.0 + i as f64 * 3.0 } else { 187.0 - (i - 29) as f64 * 3.0 };
            crate::Row { ticker: "T".into(), date: format!("2000-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: c + 0.5, high: c + 1.0, low: c - 1.0, close: c, volume: None } }).collect();
        let x = Ctx::new(&rows, &[], &[]);
        let t = run("jbssf_mac_3c", &x, 0, 59, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[1].dir), (1.0, -1.0));
        assert_eq!(t[0].exit_px, x.o[t[0].exit_i]);
        assert!(run(SPREAD_ID, &x, 0, 59, &Params::new()).is_none());
    }
}
