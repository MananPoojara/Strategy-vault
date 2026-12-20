//! Linda Wainman, "Keep It Simple Day Trading System: System One" (day-online-trading.com e-book; research share D055131), S&P 500 e-mini Section II pp.34-37 and recap p.51, ES 1-minute variant pp.39-40.
//! Book id `ksis`. Lane K1 (20 Dec 2026). 1-minute SPY bars and NIFTY 50 / NIFTYBANK futures 1-minute bars (helper books::k4x), a labelled R4 #340 / #476 adaptation of the ES e-mini rule. WITHHELD (R4 #512, consistent with lwksd_system_one, R4 #491): coded, not published.
use super::k4x::{fut_bars, o, run_fb, A, P};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ksis";
pub const ID: &str = "ksis_es_sma20";

const WHY: &str = "withheld (R4 #512, consistent with lwksd_system_one under R4 #491): the rule needs seven unstated readings, over the limit of four (R4 #339): (1) 'sloping sharply' has no printed threshold, (2) what a test of the 20ma is, (3) what happens to a signal while a trade is open, (4) what happens to a trade still open at the session end, (5) the scaling of the e-mini ticks to the price, (6) whether the 20 SMA runs across days or restarts at the session start, (7) the fill at the signal close (the book places a limit and says a fill is sometimes missed). The card is coded, but no result is published.";
const NOTE: &str = "[Declared adaptation, R4 #340 / #476; WITHHELD, not testable (R4 #512, same book pages as lwksd_system_one, R4 #491); 7 counted readings, R4 #339] Linda Wainman, Keep It Simple Day Trading System: System One (D055131), S&P 500 e-mini Section II pp.34-37, recap p.51, ES 1-minute chart pp.39-40. Printed: 20 SMA and colour candles (green closes above the 20 SMA, red below); 'we can therefore take a trade with the test of the 20ma. As long as the 20ma is sloping in the right direction'; 'enter long with close of green candle' / sell at the close of the red candle (p.36 example: red candle closes 1414.50, sell 1414.50, stop 1415.50, first target 1413.50); one contract: 4-tick stop, 8-tick target, stop moved to entry after 4 ticks (p.51). The ER2 (Russell) variant needs 150-tick and 70-tick charts with a 5/20 crossover and is not held. Readings, listed singly: (1) 'sloping sharply' has no printed threshold (p.14: 'NO slant means NO trade'); the card uses any slope, the 20-bar SMA higher (long) or lower (short) than at the previous bar; (2) 'test of the 20ma' = the previous bar closed on the other side of the SMA (a colour change); (3) a signal while a trade is open is ignored; (4) a trade open at the last bar of a session is closed at that close and no order crosses a session; (5) the e-mini ticks are scaled to a percentage of the book's own p.36 price (4 ticks = 1.00 point of 1414.50); (6) the 20 SMA runs continuously over days, so the session start is a reading; (7) the entry is at the signal bar's close (the book places a limit at the close and says a fill is sometimes missed). Also labelled: the book's 70-tick bars (not held) are replaced by 1-minute bars, which the book itself shows on pp.39-40; the stop moves to the entry from the bar after the favourable move reached 4 ticks; when stop and target both lie inside one bar the bar-model path decides. The p.50 stop-trading suggestion is not applied. The book prints worked examples only and no profit figure.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef {
        id: ID, name: "Wainman Keep It Simple System One, S&P e-mini variant: 20 SMA slope, colour change close, 4-tick stop / 8-tick target (1-minute SPY / NIFTY futures)", group: "Keep It Simple Day Trading System (Wainman)", session: 0,
        dir: "Long/Short", status: Status::NotTestable(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"we only trade off the 70tick chart ... 5sma and 20sma ... the formula or indicator that changes the color of your candles above/below the 20ma\" (p.34); the book shows the same entry on ES 1-minute bars (pp.39-40)",
            "E|\"we can therefore take a trade with the test of the 20ma. As long as the 20ma is sloping in the right direction\" (p.34); \"enter long with close of green candle\" (p.35); \"when the red candle closed below the 20ma, the close was 1414.50. We then place a sell order at 1414.50\" (p.36)",
            "X|\"For the S&P emini use a 4tick stop with 1 contract target is 8 ticks moving stop to entry after 4 ticks\" (p.51); stop 1415.50 and targets 1413.50 / 1412.50 on a short at 1414.50 (p.36)",
        ],
        notes: NOTE, claim: None,
    }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Wainman System One (ES variant)", "1-minute SPY / NIFTY futures")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("len", "Simple moving average length (bars)", 20., 5., 100., 1.), p("stop", "Stop (e-mini ticks)", 4., 1., 20., 1.),
        p("target", "Target (e-mini ticks)", 8., 1., 40., 1.), p("be", "Move the stop to entry after (e-mini ticks)", 4., 1., 20., 1.)])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| *p.get(k).unwrap_or(&params(id).unwrap().iter().find(|d| d.key == k).unwrap().def);
    let Some(fb) = fut_bars(x, from, to, 1) else { return Some(vec![]) };
    let sc = 0.25 / 1414.5; // one e-mini tick as a fraction of the p.36 price
    let (len, stp, tgt, be) = (g("len").round() as usize, g("stop") * sc, g("target") * sc, g("be") * sc);
    let n = fb.c.len();
    let mut sma = vec![f64::NAN; n];
    for k in len - 1..n { sma[k] = fb.c[k + 1 - len..=k].iter().sum::<f64>() / len as f64; }
    Some(run_fb(&fb, |k, st, now, next| {
        if fb.last[k] {
            if st.pos != 0 { now.push(o(if st.pos > 0 { A::Xl } else { A::Xs }, P::Mkt, "end of day")); }
            return;
        }
        if k < len { return; }
        if st.pos == 0 {
            let (up, dn) = (sma[k] - sma[k - 1] > 1e-9, sma[k - 1] - sma[k] > 1e-9);
            let c = fb.c[k];
            if up && c > sma[k] && fb.c[k - 1] <= sma[k - 1] {
                now.push(o(A::Buy, P::Mkt, "green candle"));
                next.push(o(A::Xl, P::Lim(c * (1.0 + tgt)), "target")); next.push(o(A::Xl, P::Stop(c * (1.0 - stp)), "stop")); // live from the very next bar
            }
            if dn && c < sma[k] && fb.c[k - 1] >= sma[k - 1] {
                now.push(o(A::Sell, P::Mkt, "red candle"));
                next.push(o(A::Xs, P::Lim(c * (1.0 - tgt)), "target")); next.push(o(A::Xs, P::Stop(c * (1.0 + stp)), "stop"));
            }
            return;
        }
        let moved = (st.ei + 1..=k).any(|j| if st.pos > 0 { fb.h[j] >= st.ep * (1.0 + be) } else { fb.l[j] <= st.ep * (1.0 - be) });
        if st.pos > 0 {
            next.push(o(A::Xl, P::Lim(st.ep * (1.0 + tgt)), "target"));
            next.push(o(A::Xl, P::Stop(if moved { st.ep } else { st.ep * (1.0 - stp) }), "stop"));
        } else {
            next.push(o(A::Xs, P::Lim(st.ep * (1.0 - tgt)), "target"));
            next.push(o(A::Xs, P::Stop(if moved { st.ep } else { st.ep * (1.0 + stp) }), "stop"));
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![20., 4., 8., 4.]);
        assert!(params("x").is_none());
    }
}
