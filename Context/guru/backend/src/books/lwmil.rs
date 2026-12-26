//! Larry Williams, "How I Made One Million Dollars ... Last Year ... Trading Commodities" (Windsor Books, 1973/74). Book id
//! `lwmil`. Source (read in place; COPY PENDING): research drive "USB HDD 2/tRADING KNO-2/Larry Williams - How I Made One Million
//! Dollars/How I made one million dollars  Larry R Williams.pdf" (image scan, 146 PDF pages = printed pp.1-130; every page
//! image was read; printed p.108 is missing from the scan). One Live futures card (lwmil_momentum, R4 #798).
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "lwmil";

pub fn catalogue() -> Vec<StrategyDef> {
    use Status::{NeedsData, NotTestable};
    let d = |id, name, group, status, rules, notes| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status, needs_volume: false,
        needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        d("lwmil_fundamental_tools", "Large traders, premiums, open interest in a trading range", "Ch 4-5 · Fundamental tools",
            NeedsData("Needs commodity futures with open interest, nearby/deferred contract spreads and the large-trader report; \"a 25% increase or decrease is enough\" (p.55) but the trading range is drawn by eye; set-ups, not timing tools."),
            &["F|\"a price consolidation ... during which Open Interest declines ... We should be buyers\"; OI rising in a range = sell (p.32, 52-53)", "F|nearby contracts at a premium to the distant = bull market (p.30, 41-42)"], ""),
        d("lwmil_pctr_ten_week", "10-day %R signals with the ten-week average trend", "Ch 6 · Technical tools",
            NotTestable("Rules not fully defined: %R below 95% (inverted scale) buys in bull markets the author picks by judgement with the ten-week average, and the exit is a break of a momentum trend line or a blow-off (p.77, 129), drawn by eye; a \"flat\" ten-week average (go long and short) is not defined."),
            &["F|%R = (10-day high - close) / (10-day high - 10-day low); \"readings below 95% give a buy indication - during bull markets. A reading above 10% gives a sell signal during bear markets\" (p.69)",
              "F|After a blow-off: wait for %R 100%, five trading days, then below 95% again (p.71)", "F|Trading range: buy at %R 90% or lower, sell and short at 10% (p.76)",
              "F|Ten week average of Friday closes: up = only buy, down = only sell short, flat = both (p.78-80)"], ""),
        StrategyDef { id: "lwmil_momentum", name: "25-day momentum crossing its own 10-day average, stop and reverse", group: "Ch 6 · Technical tools",
            session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &["F|Momentum index = today's close minus the close 25 days ago (p.66)",
              "E|\"construct a 10-day moving average of the momentum index itself, taking it as a 'buy' signal when the momentum index crosses above its own 10-day moving average\" (p.67): long at the next open",
              "X|\"as a 'sell' signal when it falls below it\" (p.67): the long is closed and a short opened at the next open"],
            notes: "Four unstated choices: (1) 25 days on every market (p.67 matches the period to each market's cycle and gives 25 for pork bellies, half of 50); (2) \"sell\" also goes short, not only an exit; (3) the 10-day average is a simple average; (4) days are trading bars, and a tie is no cross. The book prints no test. The trend-line breaks of momentum are by eye and are not used. pp.66-67 name only pork bellies (not held), so the market list is our choice; it includes cotton, orange juice and soybean meal, which the book discusses elsewhere.", claim: None },
        d("lwmil_moon", "Full moon buys / new moon sells (silver, wheat, corn, soybean oil), sugar declination", "Ch 8 · The great silver secret",
            NeedsData("Signals are \"on or about\" the moon phase with the exact purchase refined by the trader (p.93); pp.93-97 call the phases times to be on the lookout for reversals, not absolutes, with the author's own close stops. Also needs the commodity futures histories (re-check 3 Dec 2026: continuous contracts for several of them are now held; the judgement remains)."),
            &["E|\"A buy signal is forecast for Silver, Wheat, Corn and Soy Bean Oil whenever a full moon appears\"; sells at the new moon (p.93-94)"], "Results quoted: 15 of 18 silver signals, 22 corn signals 'no bad signals' (p.95)."),
        d("lwmil_chart_hints", "Reversal days, gaps, five-day signal, secret of three, pivot price, stops", "Ch 7, 10-11",
            NotTestable("Observations and order tactics, not complete rules: no entry order or exit for reversal days, gaps or the five-day signal (\"look for a spot in which to take a position\", p.110); the pivot formula forecasts levels; stops are sized by the trader."),
            &["F|\"Any time prices have moved up, three days in a row, the odds are 82% for a down move on the fourth and fifth day\" (p.110)", "F|Pivot = (H + L + C) / 3; next high = pivot + (pivot - low) (p.119)",
              "X|\"never expose any trade to a loss greater than 5% of your commodity funds\" (p.14, 126); four-day time stop (p.115)"], "Money management (30% stop rule, six positions, p.11-16) is sizing."),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    id.starts_with("lwmil_").then_some(("lwmil", "How I Made One Million Dollars", if id == "lwmil_momentum" { "Momentum crossing its average" } else if id.contains("fundamental") || id.contains("moon") { "Needs data" } else { "Not testable" }))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == "lwmil_momentum").then(|| vec![
        p("n", "Momentum days (book example 25)", 25., 5., 100., 1.),
        p("m", "Average of the momentum index (printed 10)", 10., 2., 50., 1.),
    ])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != "lwmil_momentum" || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.) as usize;
    let (n, m) = (g("n", 25.), g("m", 10.));
    // index minus its m-day average, times m (no division, so a tie is exactly zero up to float noise)
    let side = |t: usize| {
        let mom = |i: usize| x.c[i] - x.c[i - n];
        m as f64 * mom(t) - (t + 1 - m..=t).map(mom).sum::<f64>()
    };
    let mut out: Vec<Trade> = Vec::new();
    let mut pos: Option<(f64, usize, f64)> = None;
    // signal at the close of t, fill at the open of t + 1
    for i in from.max(n + m + 1)..=to {
        let (now, was) = (side(i - 1), side(i - 2));
        let d = if now > 1e-7 && was <= 1e-7 { 1. } else if now < -1e-7 && was >= -1e-7 { -1. } else { continue };
        if pos.is_some_and(|q| q.0 == d) { continue; }
        if let Some((pd, e, ep)) = pos { out.push(Trade { dir: pd, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: x.o[i], reason: "opposite signal".into(), entry_kind: "open", signal_i: e - 1, open: false, exits: vec![] }); }
        pos = Some((d, i, x.o[i]));
    }
    if let Some((d, e, ep)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: e - 1, open: true, exits: vec![] }); }
    Some(out)
}
