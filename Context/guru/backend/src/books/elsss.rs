//! Alexander Elder, "Sell and Sell Short" (Wiley, 2008). Book id "elsss". Here: the NH-NL card and the catalogue of the
//! rest (value-zone card in elsss_cards.rs). The book mostly teaches
//! discretionary selling (targets, stops, "engine noise", shorting); no rule has both an exact entry and an exit.
//! Source copy: Books/Alexander Elder/Alexander Elder - Sell and Sell Short (Wiley Trading) (2008).pdf (text layer).
use crate::books::elcim::{ema, weekly};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const NH_ID: &str = "elsss_nhnl_downspike";
const NHNL: &[&str] = &["NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NASDAQ_NEW_HIGHS", "NASDAQ_NEW_LOWS"];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef { id, name, group, session: 0, dir, status, rules, notes,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "elsss", claim: None };
    vec![
        StrategyDef { needs_series: NHNL, ..d(NH_ID, "Daily NH-NL falls below zero in a bull market", "Ch.1 New High-New Low Index", "Long", Status::Live,
          &["F|NH-NL = New Highs - New Lows (52-week), NYSE + NASDAQ counts (p.18)",
            "E|\"Whenever the daily NH-NL falls below zero, while the bull market is going on, it gives a buy signal.\" (p.21)",
            "X|no exit printed: out when the 26-week average stops rising."],
          "UNVERIFIED. Choices: (1) bull market = the 26-week exponential average of completed weekly closes is rising; (2) out when it stops rising; (3) both fills at the next day's open. NYSE + NASDAQ new highs and lows (AMEX not held), data to September 2020. Buy side only: the page says the chart is not useful for tops. The weekly -1,000 downspike (p.20) is not this card.") },
        d("elsss_targets", "Selling at a moving average, envelope or resistance", "Ch.4 Selling at a Target", "Long",
          Status::NotTestable("exit-only (profit targets); entries are discretionary 'value zone' buys and envelope width is fitted by eye (\"A well-drawn channel fits like a good shirt\", p.16)"), &[], ""),
        d("elsss_stops", "Nic's stop, SafeZone, Parabolic, Volatility-Drop and other stops", "Ch.5 Selling on a Stop", "Long/Short",
          Status::NotTestable("rules not fully defined: stops only, no entry (Sell and Sell Short p.117-118, p.129, p.132-135); SafeZone is already coded as a labelled stop setting of elcim_ts_fi; the Volatility-Drop switch is discretionary (\"I need to see a positive enough action to switch to a trailing stop\", p.133)"),
          &["X|Nic's stop: \"a little below the lower of those two bars\" bracketing the low (p.117-118)",
            "X|Parabolic: Stop(tomorrow) = Stop(today) + AF x (EP - Stop(today)), AF 0.02 step 0.02 max 0.20 (p.129)",
            "X|Volatility-Drop: after the 2.7-SD Autoenvelope target, sell when price closes inside a 1.7-SD envelope (p.132-135)"], ""),
        d("elsss_engine_noise", "Engine-noise exits, the market bell, earnings exits", "Ch.6 Selling Engine Noise", "Long",
          Status::NotTestable("discretionary (divergences, 'acting sloppy', psychological signals)"), &[], ""),
        d("elsss_shorting", "Shorting tops, downtrends, fundamentals, futures, options, forex", "Ch.7-8 How to Sell Short", "Short",
          Status::NotTestable("rules not fully defined: discretionary chart reading (false breakouts, divergences, shorting near value and covering 'to or below the lower channel line', Sell and Sell Short p.186) and call and put writing chosen by the trader"), &[], ""),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { catalogue().into_iter().find(|d| d.id == id).map(|d| (d.id, d.name, "")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { (id == NH_ID).then(Vec::new) }
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != NH_ID { return None; }
    let v: Vec<&[f64]> = match NHNL.iter().map(|n| x.series(n)).collect::<Option<_>>() { Some(v) => v, None => return Some(vec![]) };
    let week = weekly(x);
    let e = ema(&week.close, 26);
    let net: Vec<f64> = (0..x.c.len()).map(|i| v[0][i] - v[1][i] + v[2][i] - v[3][i]).collect();
    Some(trades(x, &net, |i| week.slope(&e, i) > 0, from, to))
}
fn trades(x: &Ctx, net: &[f64], bull: impl Fn(usize) -> bool, from: usize, to: usize) -> Vec<Trade> {
    let t = |s: usize, j: usize, px: f64, open: bool| {
        let mut t = crate::intraday::day_trade(1., s, x.r[s].open, j, px, if open { "open" } else { "bull market over" }, "open", open);
        t.signal_i = if open { j } else { j - 1 };
        t
    };
    let (mut out, mut cur) = (Vec::new(), None);
    for i in from.max(1)..to {
        match cur {
            None if net[i] < 0. && net[i - 1] >= 0. && bull(i) => cur = Some(i + 1),
            Some(s) if i >= s && !bull(i) => { out.push(t(s, i + 1, x.r[i + 1].open, false)); cur = None; }
            _ => {}
        }
    }
    if let Some(s) = cur { out.push(t(s, to, x.c[to], true)); }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_day_below_zero_buys_next_open_and_leaves_when_the_bull_ends() {
        let rows: Vec<crate::Row> = (1..=8).map(|d| crate::Row { ticker: "SPY".into(), date: format!("2019-01-{d:02}"), open: d as f64, high: d as f64, low: d as f64, close: d as f64, volume: None }).collect();
        let ctx = Ctx::new(&rows, &rows, &[]);
        let t = trades(&ctx, &[1., -1., -2., -3., 1., -1., 1., 1.], |i| i < 4, 0, 7);
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].signal_i, t[0].exit_px), (1, 2, 5, 4, 6.));
    }
}
