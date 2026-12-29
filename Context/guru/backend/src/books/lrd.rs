//! A Strategy For Playing Large-Range Days (Larry Connors, TradingMarkets article). Book id "lrd".
//! A shorter reprint of Advanced Trading Strategies ch. 27. The article gives an options trade with no exit,
//! and statistical claims with no entry or exit. R4 #1235: ATS ch. 27 (pp.215-217) measures "three to four days later",
//! so the combination is live on one card, ats_large_range_day_combo (R4 #1238), on real US ETF option prices.
//! Reference: authors/conv-1123/opt1229/opt1229_ref.py.
#![allow(unused_imports, dead_code)]
use crate::connors::*;

pub const BOOK: &str = "lrd";

pub const COMBO_IDS: [&str; 1] = ["ats_large_range_day_combo"];
const COMBO: &[&str] = &[
    "F|The market closed two standard deviations from its previous close (daily SD = 100-day historical volatility / √256 × price)",
    "F|Skip in strongly trending markets: ADX 25 or higher",
    "E|Sell a naked combination: calls one standard deviation above the large-range day's high, puts one standard deviation below its low",
    "X|No exit, stop, expiry or size given: \"If the market moves sideways the premiums on both sides will collapse.\"",
];
pub const COMBO_RULES: &[&str] = &[
    "F|The market closed two standard deviations from its previous close (one SD = 100-day historical volatility / \u{221a}256 x price)",
    "F|Not in strongly trending markets (ADX greater than 25)",
    "E|\"sell a naked combination\": calls one standard deviation above the large-range day's high, puts one standard deviation below its low",
    "X|Buy both back after three days (the text: the market many times closed near the large day's close \"three to four days later\")",
];
pub const COMBO_NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] Source: Connors, Advanced Trading Strategies ch. 27 (pp.215-217), Also in: Connors, Best Trading Patterns Vol. I, 'Large-Range Days', and Connors, 'A Strategy For Playing Large-Range Days' (TradingMarkets article). Choices: (1) exit on the close of the 3rd trading day after the large day (hold=4: the 4th); (2) expiry: the first monthly expiry at least 8 calendar days away; (3) each strike is the listed strike nearest the printed level, no trade if none is within one SD of it. Declared adaptation: the book trades T-bond futures options, which are not held; SPY, QQQ and IWM options stand in. Volatility and SD are taken at the previous close (N-1 returns, Appendix), ADX is the 14-day. Every large day opens its own position. Engine conventions, not counted: fills at the 16:00 mid of a traded contract on the signal close. A naked combination has no stop and unlimited risk; no margin is modelled.";

/// One SD in price for bar i, from the 100 log returns ending at the previous close.
fn one_sd(c: &[f64], i: usize) -> Option<f64> {
    if i < 101 { return None; }
    let r: Vec<f64> = (i - 100..i).map(|k| (c[k] / c[k - 1]).ln()).collect();
    let m = r.iter().sum::<f64>() / 100.0;
    let sd = (r.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / 99.0).sqrt() * c[i - 1];
    (sd.is_finite() && sd > 0.0).then_some(sd)
}

pub fn combo_params() -> Vec<ParamDef> {
    vec![ParamDef { key: "hold", label: "Trading days held (the text: three to four)", def: 3., min: 3., max: 4., step: 1. }]
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use crate::options::{self as opt, Contract, Exit};
    if !COMBO_IDS.contains(&id) { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let hold = p.get("hold").copied().unwrap_or(3.).round().max(1.) as usize;
    let mut w = opt::Window::new(chain, x, 8);
    let adx = crate::connors::dmi(x.r, 14).1;
    let mut out = Vec::new();
    for i in from..=to {
        let Some(sd) = one_sd(&x.c, i) else { continue };
        if !((x.c[i] - x.c[i - 1]).abs() >= 2. * sd && adx[i] <= 25.) { continue; }
        let today = opt::ymd(&x.r[i].date);
        let day = w.at(i);
        let Some(e) = opt::expiries(day).into_iter().find(|&e| opt::day_no(e) - opt::day_no(today) >= 8) else { continue };
        let pick = |put: bool, target: f64| opt::nearest(&opt::strikes(day, e, put), target).filter(|k| (k - target).abs() <= sd).map(|strike| Contract { expiry: e, put, strike });
        let (Some(call), Some(put)) = (pick(false, x.h[i] + sd), pick(true, x.l[i] - sd)) else { continue };
        let (Some(cp), Some(pp)) = (w.quote(i, call).and_then(|q| q.fill_close()), w.quote(i, put).and_then(|q| q.fill_close())) else { continue };
        let mut rule = |k: usize| (k >= i + hold).then(|| (Exit::Close, format!("{hold} days held")));
        let a = opt::follow(&mut w, x, call, -1.0, i, cp, to, &mut rule);
        let b = opt::follow(&mut w, x, put, -1.0, i, pp, to, &mut rule);
        let j = a.0.max(b.0);
        let pnl: Vec<f64> = (i..=j).map(|k| a.1[(k - i).min(a.1.len() - 1)] + b.1[(k - i).min(b.1.len() - 1)]).collect();
        out.push(opt::Pos { dir: 1.0, s0: x.c[i], entry_i: i, exit_i: j, pnl, open: a.3 || b.3, traded: opt::traded(&[(cp, -1.0, &a.1), (pp, -1.0, &b.1)]),
            reason: format!("sold {} call at {cp:.2} and {} put at {pp:.2}, exp {e}, on {} (1 SD {sd:.2}) · call: {} ({}) · put: {} ({})",
                call.strike, put.strike, x.r[i].date, a.2, a.4.text(), b.2, b.4.text()) });
    }
    Some(Ok(out))
}

const STUDY: &[&str] = &[
    "F|A close two standard deviations from the previous close: \"approximately one out of every twenty trading days\"",
    "F|Works best in non-trending markets (ADX below 25)",
    "X|Claim: the next day's direction is a coin flip",
    "X|Claim: \"the market often closed near the closing price of the large-move day three to four days later\"",
];

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, status, rules, notes| StrategyDef {
        id, name, group: "Large-Range Days", session: 0, dir: "Long/Short", status, needs_volume: false, needs_vix: false,
        needs_series: &[], book: BOOK, rules, notes, claim: None,
    };
    vec![
        d("lrd_large_range_day_combo", "Large-Range Days · sell the naked combination", Status::NotTestable("Same strategy as ats_large_range_day_combo (same article reprinted); shown and counted there"), COMBO,
          "Shorter reprint of Advanced Trading Strategies ch. 27."),
        d("lrd_large_range_day_base_rate", "Large-Range Days · follow-through study", Status::NotTestable("event study, not a trading system: the article states follow-through claims (the next day's direction is a coin flip; three to four days later the market often closes near the large day's close) with no entry or exit (TradingMarkets article, 2001, no page numbers)"), STUDY,
          "Recorded so the vault shows the article's claims; it is not a trading system. Measurable on daily OHLC (NIFTY included) as a study, not as a backtest."),
    ]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    COMBO_IDS.contains(&id).then(combo_params)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades)
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_sd_uses_only_closes_before_the_day() {
        // closes alternate +1% / -1% in logs: N-1 sd of 100 returns = 0.01 * sqrt(100/99)
        let mut c = vec![100.0f64];
        for k in 1..=101 { c.push(c[k - 1] * if k % 2 == 1 { 0.01f64.exp() } else { (-0.01f64).exp() }); }
        let v = super::one_sd(&c, 101).unwrap();
        assert!((v / c[100] - 0.01 * (100.0f64 / 99.0).sqrt()).abs() < 1e-12);
        let mut d = c.clone(); d[101] = 500.0;
        assert_eq!(super::one_sd(&d, 101), Some(v));
        assert_eq!(super::one_sd(&c, 100), None);
    }
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "lrd_large_range_day_combo" => Some(("lrd", "Large-Range Days", "Naked combination")),
        "lrd_large_range_day_base_rate" => Some(("lrd", "Large-Range Days", "Follow-through study")),
        _ => None,
    }
}
