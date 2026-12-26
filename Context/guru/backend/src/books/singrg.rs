//! Jacob Singer, "Strategies For Daytrading" (Stocks & Commodities V21:8, Aug 2003), the High-Low strategy as the AmiBroker listing 2 printed in the issue's Traders' Tips
//! (pp.88-103; research share Trading Knowledge I/Stocks & Commodities DVD 11.26/VOLUMES/V21/C08/181TIPS.pdf). Book id `singrg`.
//! Gap up above yesterday's high and the day trades up half of yesterday's range from the open: buy there; gap down below yesterday's low and trades down half the range: sell short there.
//! Exits only by stops: 4 % loss, profit target of yesterday's range in points. Lane K1 (3 Dec 2026, Q554 tier A, row A3355). Independent reference authors/conv-1123/K1/q554/singrg_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "singrg";
const ID: &str = "singrg_redgreen";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] Look-ahead belongs to the vendor's listing; the author's own rule has none, but it needs a 5-minute RSI and a gap filter, and on daily bars the order of the two triggers is unknown. The Traders' Tips page (V21:8) prints Singer's High-Low strategy as AmiBroker code: YesterdayRange = Ref(H - L, -1); Buy = GapUp() AND Close >= Open + YesterdayRange / 2 at BuyPrice = Open + YesterdayRange / 2; Short = GapDown() AND Close <= Open - YesterdayRange / 2 at ShortPrice = Open - YesterdayRange / 2; Sell = Cover = 0 ('exit only by stops'); ApplyStop(loss, percent, 4); ApplyStop(profit, points, YesterdayRange). Choices: (1) GapUp() = today's open above yesterday's high, GapDown() = below yesterday's low (our reading; the page does not define it; AmiBroker's built-in GapUp() is today's low above yesterday's high, GapDown() today's high below yesterday's low; the issue's TradeStation tip for the same strategy codes Gap-Up as DailyOpen > High[1], which supports our reading); (2) the stops work from the bar after the entry bar, the profit target being yesterday's range as known on the entry day, held fixed, and a bar that opens beyond a stop or target fills at its open; (3) when one bar reaches both the 4 % stop and the target the stop is taken first (the order inside a daily bar is not known). One position at a time, and no new entry on the bar of an exit (choice 3). The page backtests Real Media (TFSM) 1998-2003 only and prints a 551 % return with no trade count, and TFSM is not held: no comparison. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Singer High-Low: gap up and half the prior range from the open = long, mirrored short; 4 % stop, target = prior range", group: "Singer · Strategies for daytrading (S&C V21:8)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Buy = GapUp() AND Close >= Open + YesterdayRange/2; BuyPrice = Open + YesterdayRange/2; Short = GapDown() AND Close <= Open - YesterdayRange/2; ShortPrice = Open - YesterdayRange/2\" (YesterdayRange = Ref(H-L, -1))",
            "X|\"Sell = Cover = 0; // exit only by stops: ApplyStop(stopTypeLoss, stopModePercent, 4); ApplyStop(stopTypeProfit, stopModePoint, YesterdayRange)\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("singrg_redgreen", "Singer High-Low strategy", "gap and half-range breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "stop", label: "Maximum loss stop in percent (printed 4)", def: 4., min: 1., max: 10., step: 0.5 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let sp = p.get("stop").copied().unwrap_or(4.) / 100.;
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, f64, f64)> = None; // dir, entry bar, entry px, stop, target
    for t in from.max(1)..=to {
        if let Some((d, e, px, stop, tgt)) = pos {
            if t > e {
                let (hit, fill) = if d > 0. {
                    if o[t] <= stop { (true, o[t]) } else if o[t] >= tgt { (true, o[t]) } else if l[t] <= stop { (true, stop) } else if h[t] >= tgt { (true, tgt) } else { (false, 0.) }
                } else {
                    if o[t] >= stop { (true, o[t]) } else if o[t] <= tgt { (true, o[t]) } else if h[t] >= stop { (true, stop) } else if l[t] <= tgt { (true, tgt) } else { (false, 0.) }
                };
                if hit {
                    let why = if (d > 0. && fill <= stop) || (d < 0. && fill >= stop) { "4 % stop" } else { "profit target" };
                    out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: t, exit_px: fill, reason: why.into(), entry_kind: "stop", signal_i: t, open: false, exits: vec![] });
                    pos = None;
                }
            }
            continue;
        }
        let yr = h[t - 1] - l[t - 1];
        let half = yr / 2.;
        if o[t] > h[t - 1] && c[t] >= o[t] + half && h[t] >= o[t] + half {
            let px = o[t] + half; pos = Some((1., t, px, px * (1. - sp), px + yr));
        } else if o[t] < l[t - 1] && c[t] <= o[t] - half && l[t] <= o[t] - half {
            let px = o[t] - half; pos = Some((-1., t, px, px * (1. + sp), px - yr));
        }
    }
    if let Some((d, e, px, _, _)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn singrg_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
    }
}
