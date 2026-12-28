//! Jeff Cooper, "Hit and Run Trading II: Capturing Explosive Short-Term Moves in Stocks" (M. Gordon, 1998).
//! Book id "jchr2". Source: Books/Jeff Cooper/Hit and Run Trading II.pdf (OCR text + page images; page refs =
//! PDF pages). Chapter 18 (PDF p.104-105) gives the exit used by the stop-entry setups (R4 #1073).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

/// Stop-entry setups on the chapter 18 exit (R4 #1073); the engine is jchr1's.
pub const SETUPS: &[&str] = &["jchr2_flat_top_xbo", "jchr2_reversal_new_highs", "jchr2_elb", "jchr2_jack_in_the_box", "jchr2_v_thrust",
    "jchr2_erds", "jchr2_boomerangs", "jchr2_turtle_soup_expansion", "jchr2_iguanas"];
const XIT: &str = "X|Chapter 18 (PDF p.104-105): a losing position or a close that is not strong = out at the close; a strong close (favourable quarter of the range) = hold; the protective stop stays. p.exit=1: flat every evening. His trailing stops (Ch 17) are not coded.";
const RUNS: &str = "A|Levels run on real 1-minute bars (p.path=1). 1/16 and point amounts are literal on SPY; elsewhere x prior close / the chapter's example price. p.ladder / p.reenter: SPY only, default off.";

pub const BOOK: &str = "jchr2";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules| StrategyDef {
        id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes: "Hit and Run Trading II (1998). Built for US momentum stocks; no published statistics.", claim: None,
    };
    use Status::*;
    vec![
        d("jchr2_hot_ipo", "Hot IPO Pullbacks", "Ch 1-2 · Hot IPO Pullbacks", "Long",
          NeedsData("IPO calendar with offering prices; rules 1-3 are on a page missing from the scan; exit is trailing stops"),
          &["F|A \"hot issue\" trades more than 15 percent above its offering price (examples, PDF p.6-10)", "X|\"Place your initial protective stop at the previous day's low.\" \"Hold the position from one to five days using trailing stops.\" (PDF p.6)"]),
        d("jchr2_flat_top_xbo", "Flat-Top Expansion Breakouts", "Ch 3 · Flat-Top Expansion Breakouts", "Long/Short", Live,
          &["E|Expansion Breakout (new two-month high, widest range of ten) out of a flat top: the 10 days before stay within 10% of price (both numbers our choice; PDF p.12-17); buy 1/16 above, shorts reversed",
            "X|Stop 1 point under the breakout day's close (as Cooper I)", XIT, RUNS]),
        d("jchr2_reversal_new_highs", "Reversal New Highs Method", "Ch 4 · Reversal New Highs Method", "Long/Short", Live,
          &["E|Outside day, largest range of five, new 60-day high; buy 1/16 above that day's high (PDF p.19-23; rules 1-3 are on a page missing from the scan, read from the examples); sells reversed",
            "X|Risk 1 point", XIT, RUNS]),
        d("jchr2_irsts", "Intraday Relative Strength Trading Strategy", "Ch 5 · Intraday Relative Strength", "Long/Short",
          NotTestable("discretionary intraday tape reading of NASDAQ stocks vs S&P futures"),
          &["E|Buy a NASDAQ leader holding firm while the S&P futures fall, when the futures turn (PDF p.24-30)"]),
        d("jchr2_elb", "Extended Level Boomers", "Ch 6 · Extended Level Boomers", "Long/Short", Live,
          &["E|Day one 60-day high; the next two days trade inside it; buy stop one tick above the day-one high, good till cancelled; cancelled if the day-one low trades first (PDF p.31)",
            "X|Risk 1 point", XIT, RUNS]),
        d("jchr2_non_adx_1234", "Non-ADX 1-2-3-4s", "Ch 7 · Non-ADX 1-2-3-4s", "Long/Short",
          NotTestable("discretionary trend identification (\"your eyes can also detect the trend\", PDF p.36)"),
          &["E|1-2-3-4 pullback in a stock judged to be trending (ideally above/below its 50-day MA) without the ADX > 30 filter (PDF p.36-41)"]),
        d("jchr2_jack_in_the_box", "Jack-In-The-Box", "Ch 8 · Jack-In-The-Box", "Long/Short", Live,
          &["E|60-day high with the largest range of the previous nine sessions, then an inside day; the day after, buy 1/16 above the breakout day's high (PDF p.42)",
            "X|Risk 1 point", XIT, RUNS]),
        d("jchr2_v_thrust", "V-Thrusts", "Ch 9 · V-Thrusts", "Long", Live,
          &["F|60-day high within the past seven sessions, then a sharp three- to six-day sell-off (sharp = 5% off the high, our choice); yesterday rose above the previous day's high (PDF p.48)",
            "E|Today only, buy 1/16 above yesterday's high and risk 1 point (PDF p.48)",
            "X|Exit on the close (printed, p.exit=1 default); p.exit=0 holds on a strong close", XIT, RUNS]),
        d("jchr2_sifos_new_highs", "Stepping In Front Of Size on New Highs and New Lows", "Ch 10 · Stepping In Front Of Size", "Long/Short",
          NotTestable("needs Level II bid sizes; day-trade exit at the trader's discretion"), &["E|Two consecutive higher bids with size on a thin stock at a 60-day high (PDF p.55)"]),
        d("jchr2_sifos_substantial", "Stepping In Front Of \"Substantial\" Size", "Ch 11 · Stepping In Front Of Size", "Long",
          NotTestable("needs Level II bid sizes (10,000+ share bids)"), &["E|Buy on the offer when a 10,000+ share bid appears; stop 1/16 under the bid (PDF p.59)"]),
        d("jchr2_offering_knockouts", "Offering Knockouts", "Ch 12 · Offering Knockouts", "Long",
          NotTestable("needs Level II offer sizes; \"Exit on your own discretion and before the close\" (PDF p.64)"),
          &["F|NYSE/ASE, 10-day average volume under 200,000, price > 30, ADX > 30, +DI > -DI or RS >= 95, up on the day (PDF p.63-64)", "E|Buy stop 1/16 above a 5,000+ share offer; risk no more than 1/2 point (PDF p.64)"]),
        d("jchr2_erds", "Expansion Range Double Sticks", "Ch 13 · Expansion Range Double Sticks", "Short", Live,
          &["E|Day one 60-day high with at least the third largest range of 10; day two closes below its open with at least the third largest range of 10; sell 1 tick under the day-two low next day (PDF p.71)",
            "X|Risk 1 point", XIT, RUNS]),
        d("jchr2_boomerangs", "Boomerangs", "Ch 14 · Boomerangs", "Long/Short", Live,
          &["F|Strong trend: beyond the 50-day average with ADX > 30 (our choice of 'typically'); a ledge of 5 days within 10% of price (our choices: 'tight', and 5 days only, where the book allows 5 to 20 and measures the breakout against the whole ledge) (PDF p.77-78)",
            "E|After the breakout from the ledge, sell 1/16 under the breakout day's low on day two, three or four; longs reversed",
            "X|Risk 1 point (no stop is printed in the rules; the book's usual 1 point)", XIT, RUNS]),
        d("jchr2_turtle_soup_expansion", "Turtle Soup Expansions", "Ch 15 · Turtle Soup Expansions", "Long/Short", Live,
          &["E|New 20-day high, previous one at least four days earlier; back under the prior high today or tomorrow with a range above each of the prior four days; sell 1 tick under that day's low (PDF p.84-85); longs reversed",
            "X|Stop 1 point (printed 1 to 1 1/2)", XIT, RUNS]),
        d("jchr2_iguanas", "Iguanas (weekly)", "Ch 16 · Iguanas", "Short", Live,
          &["E|Week at a four-week high with open and close in the bottom 25% of its range, or Monday gap to a four-week high and close under the week's open; next week sell 1/16 under that week's low Monday or Tuesday only (PDF p.92)",
            "X|Risk 1 point; at most five days (PDF p.92)", XIT, RUNS]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if SETUPS.contains(&id) { return Some(("jchr2_setups", "Hit and Run Trading II · setups", "Stop entry, overnight on a strong close")); }
    id.starts_with("jchr2_").then_some(("jchr2", "Hit and Run Trading II · other setups", "Not testable"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let mut v = SETUPS.contains(&id).then(|| crate::books::jchr1::params(id)).flatten()?;
    for d in &mut v {
        if d.key == "tick" { d.def = 0.0625; d.label = "Entry offset in price units (book II: 1/16)"; }
        if d.key == "exit" && id == "jchr2_v_thrust" { d.def = 1.; }
    }
    Some(v)
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !SETUPS.contains(&id) { return None; }
    let mut q = p.clone();
    for d in params(id)? { q.entry(d.key.to_string()).or_insert(d.def); }
    Some(crate::books::jchr1::setups(id, x, from, to, &q))
}
