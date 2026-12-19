//! Oliver Velez & Greg Capra: "Tools & Tactics for the Master Day Trader" (McGraw-Hill 2000; catalogue book `p_tools_tactics`).
//! Reading: claude-continuation-20261020/authors/velez/agents/. Pristine day- and swing-trading tools: every set-up is a menu of
//! characteristics ('the more, the better'), entries are mostly intraday and stops/exits are personal choices; held cards only.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const KEY_BUY: &str = "pvtt_key_buy";
const KEY_NOTE: &str = "[4 card-specific unstated choices] Ch.14 pp.293-297 (pdf p.309-311) Key Buy setup and Ch.15 pp.306-313 (pdf p.322-329) stops, daily bars, long side only (the book gives the mirror for shorts). (1) 'New high': the book only says a higher high than its prior rally no more than 8 bars ago; read as a bar within the last 8 whose high is the highest of the 20 bars up to it. (2) The buy offset is 1/8 (the book says 1/8 to 1/4); the buy stop for the next bar is the signal bar's high plus the offset, filled at the open when the bar gaps above it (gaps are handled in a later chapter). (3) Initial stop: the prior-bar method (1/16 below the signal bar's low); the current-bar alternative needs the entry bar's low and is a personal choice. No profit objective (set by the trader from resistance). (4) A stop touched on the entry bar fills at the stop or the open beyond it; the $1 break-even move and the trailing stop act from the next bar. Printed examples are US stocks at $20-$40 with 1/8 and 1/16 USD ticks, so the card is held for the NSE (USD unit).";


pub fn catalogue() -> Vec<StrategyDef> {
    let nt = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-25 reading (authors/velez/agents).", claim: None };
    let mut v = vec![StrategyDef { id: KEY_BUY, name: "Key Buy: new high within 8 bars, 3+ lower highs, buy 1/8 above the prior bar's high; trailing stop, $1 break-even, 5-day time stop", group: "Tools & Tactics · Ch.14-15 (p.293-297, 306-313)", session: 0,
        dir: "Long", status: Status::NotTestable("held by R4 #175: on actual US stocks the entry bar reaches the 1/16-below-low initial stop in more than 5% of trades (limit 5%), so the order of the buy trigger and the stop inside the daily bar decides those trades and daily bars cannot settle it"), needs_volume: false, needs_vix: false, needs_series: &[], book: "p_tools_tactics", rules: &[
            "E|\"1. New high... no longer than 8 bars (days if looking at daily charts) ago. 2. Three or more consecutive lower highs... 3. Buy the stock whenever it trades 1/8 to 1/4 above a prior bar's high.\" (Ch.14, p.294-295)",
            "X|Initial stop 1/16 below the prior bar's low (p.306); once the stock has moved $1 in your favour move the stop to break even (p.311); from the close of day 2 raise the stop to 1/16 under each day's low (p.312); \"If by day 5 a stock has neither reached your profit objective nor stopped you out, sell it\" (p.313)"],
        notes: KEY_NOTE, claim: None }];
    v.extend(vec![
        nt("pvtt_3to5_drop", "3 to 5 bar drop buy (Pristine Buy Set-up)", "Tools & Tactics · Charting tool #10 (p.237-247)", "p_tools_tactics",
           "a down bar needs its open 'at or near the high' and its close 'at or near the low' (no tolerance); 'stocks in strong up trends' is judged; the initial stop is one of two 'personal choice' methods and the exit is a set of 'sellable events' and targets",
           &["E|\"After a 3 to 5 bar drop, the master trader buys the very next time the stock trades above a prior bar's high\" (p.240)", "X|Prior-bar or current-bar stop 1/16 to 1/8 below the low, 'totally a matter of personal choice' (p.306-307)"]),
        nt("pvtt_intraday_entries", "Key Buy, 30-minute buy and late-day breakout entries", "Tools & Tactics · Ch.14 (p.293-303)", "p_tools_tactics",
           "intraday entries on 5- and 15-minute charts with Level II and reversal-time judgement; the exits are the Ch.15-16 menus",
           &[]),
        nt("pvtt_market_tools", "Market timing with S&P futures, TICK, TRIN, new lows and the Mighty 5", "Tools & Tactics · Ch.10 (p.169-190)", "p_tools_tactics",
           "intraday TICK and futures readings interpreted by the trader; no entry or exit numbers",
           &[]),
        nt("pvtt_chart_tools", "Narrow-range and reversal bars, tails, gaps, retracements, climactic volume, moving averages", "Tools & Tactics · Ch.11 (p.193-236)", "p_tools_tactics",
           "charting events described without complete entry and exit rules ('at or near', 'strong trend')",
           &[]),
        nt("pvtt_trade_management", "Initial, break-even, trailing and time stops; incremental sales", "Tools & Tactics · Ch.15-16 (p.305-325)", "p_tools_tactics",
           "stop placement is a choice between methods and the break-even move waits until 'the stock advances enough'; exits follow 'sellable events'",
           &[]),
    ]);
    v
}

fn mine(id: &str) -> bool { id.starts_with("pvtt_") }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if mine(id) { Some(("pvelez_nt", "Velez & Capra, Tools & Tactics (held)", "-")) } else { None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == KEY_BUY {
        let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
        return Some(vec![p("bars", "New-high look-back, bars (printed 8)", 8., 3., 20., 1.), p("lower", "Consecutive lower highs (printed 3)", 3., 2., 8., 1.),
            p("buy", "Buy offset above the prior high, USD (printed 1/8 to 1/4)", 0.125, 0.0625, 0.5, 0.0625), p("stop", "Stop offset below the low, USD (printed 1/16)", 0.0625, 0.0625, 0.25, 0.0625),
            p("be", "Gain that moves the stop to break even, USD (printed $1)", 1., 0.25, 5., 0.25), p("days", "Time stop: sell at the close of this day, entry day = 1 (printed 5)", 5., 2., 10., 1.)]);
    }
    if mine(id) { Some(vec![]) } else { None }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != KEY_BUY || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nb, nl) = (g("bars", 8.).round() as usize, g("lower", 3.).round() as usize);
    let (buy, stp, be, days) = (g("buy", 0.125), g("stop", 0.0625), g("be", 1.), g("days", 5.).round() as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut t = from.max(nb + 21 + nl);
    while t + 1 <= to {
        // setup on signal bar t (known at its close): nl consecutive lower highs and a 20-bar high within the last nb bars
        let lower = (0..nl).all(|k| h[t - k] < h[t - k - 1]);
        let newhigh = (t + 1 - nb..=t).any(|k| h[k] >= h[k - 20..=k].iter().cloned().fold(f64::MIN, f64::max));
        if !(lower && newhigh) { t += 1; continue; }
        let trig = h[t] + buy;
        let e = t + 1;
        if h[e] < trig { t += 1; continue; }
        let ep = o[e].max(trig);
        let mut stop = l[t] - stp;
        let mut be_armed = false;
        let mut done = None;
        for d in e..=to {
            if d > e && be_armed { stop = stop.max(ep); }
            if l[d] <= stop { done = Some((d, o[d].min(stop), "stopped out")); break; }
            if h[d] >= ep + be { be_armed = true; }
            if d + 1 - e >= days { done = Some((d, c[d], "time stop: the last day reached")); break; }
            if d > e { stop = stop.max(l[d] - stp); } else { /* day 1: the initial stop stays */ }
        }
        let (xi, xp, why) = done.unwrap_or((to, c[to], "open"));
        let open = why == "open";
        out.push(Trade { dir: 1.0, legs: vec![Leg { i: e, px: ep, w: 1.0 }], exit_i: xi, exit_px: xp, reason: why.to_string(), entry_kind: "stop", signal_i: t, open, exits: vec![] });
        t = xi.max(t + 1);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn key_buy_enters_over_the_prior_high_after_three_lower_highs_and_exits_on_the_time_stop() {
        let mut r: Vec<Row> = Vec::new();
        let mut bar = |hi: f64, lo: f64, op: f64, cl: f64| { let d = r.len(); r.push(Row { ticker: "T".into(), date: format!("2001-{:02}-{:02}", 1 + d / 28, 1 + d % 28), open: op, high: hi, low: lo, close: cl, volume: None }); };
        for i in 0..40 { let b = 10. + 0.1 * i as f64; bar(b + 0.2, b - 0.2, b, b + 0.1); }          // 0..39 rising
        bar(20., 19., 19.5, 19.2);                                                                     // 40 new high
        bar(19.5, 18.8, 19.2, 19.0); bar(19.0, 18.5, 18.9, 18.7); bar(18.5, 18.0, 18.4, 18.2);        // 41..43 lower highs
        bar(19.0, 18.1, 18.6, 18.9);                                                                   // 44 trades over 18.5 + 1/8: entry
        for _ in 0..5 { bar(19.1, 18.9, 19.0, 19.0); }                                                 // flat
        let x = Ctx::new(&r, &r, &[]);
        let t = run(KEY_BUY, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].legs[0].i, 44);
        assert!((t[0].legs[0].px - 18.625).abs() < 1e-9);
    }
}
