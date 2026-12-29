//! Frank K. Reilly & Keith C. Brown, Investment Analysis & Portfolio Management (2012), ch.15 contrary rules
//! (pdf p.555-559). Lane K4, R4 #1023. Both series are published after the close, so signals fill at the next open.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const REVIEWED: &[&str] = &["rbiapm_putcall", "rbiapm_updown"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "The book prints the two levels only. [Choices] A position is held between the levels until the opposite signal; signal at the close, fill at the next open; a run starts flat, the last trade is marked at the window's last close. Very few trades: 1 on SPY, too few to judge.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, status, series: &'static [&'static str], rules, notes| StrategyDef { id, name, group: "Ch.15 · Contrary-opinion rules", session: 0,
        dir: "Long/Short", status, needs_volume: false, needs_vix: false, needs_series: series, book: "rbiapm", rules, notes, claim: None };
    vec![
        d("rbiapm_putcall", "Contrary put/call: buy at 0.60 and above, sell at 0.30 and below", Status::Live, &[crate::books::phbt::CBOE_PCR],
          &["E|\"Readings of 0.60 and above are considered bullish\" (pdf p.556)", "X|\"while readings of 0.30 and below are bearish signals\" (pdf p.556)",
            "F|[Choice] The book says \"CBOE put-call ratio\" without naming which; held is the equity ratio (volume puts / calls), 2003-2019. The other edition (pdf p.630) prints 0.40 for the sell level: set sell to 0.40."], NOTE),
        d("rbiapm_updown", "Upside/downside volume: sell at 1.75 and above, buy at 0.75 and below", Status::Live, &["NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"],
          &["E|Upside-downside volume ratio of the NYSE 0.75 or less = oversold, buy (pdf p.559)", "X|1.75 or more = overbought, sell (pdf p.559)",
            "F|[Choice] The book speaks of a moving average of the ratio without giving its length; the day's value is used. The other edition (pdf p.635) prints 1.50 for the sell level: set sell to 1.50."], NOTE),
        d("rbiapm_above200", "Share of stocks above their 200-day average: sell above 80%, buy below 20%",
          Status::NeedsData("needs the daily percentage of NYSE-listed stocks closing above their own 200-day average (NYSE symbol MMTH-type breadth series), or dated NYSE membership with prices of delisted members to count it; neither is held"), &[],
          &["E|Under 20% of stocks above the 200-day average = oversold, buy (pdf p.558)", "X|Over 80% = overbought, sell (pdf p.558)"], ""),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match id {
        "rbiapm_putcall" => ("rbiapm_putcall", "Reilly & Brown put/call", "0.60 / 0.30"),
        "rbiapm_updown" => ("rbiapm_updown", "Reilly & Brown up/down volume", "0.75 / 1.75"),
        "rbiapm_above200" => ("rbiapm_above200", "Reilly & Brown 200-day breadth", "20 / 80"),
        _ => return None,
    })
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let side = p("side", "1 = long only (sell = flat); 0 = long and short (default)", 0., 0., 1., 1.);
    Some(match id {
        "rbiapm_putcall" => vec![p("buy", "Buy at or above (book: 0.60)", 0.6, 0.4, 1.2, 0.05), p("sell", "Sell at or below (book: 0.30)", 0.3, 0.2, 0.8, 0.05), side],
        "rbiapm_updown" => vec![p("buy", "Buy at or below (book: 0.75)", 0.75, 0.3, 1.2, 0.05), p("sell", "Sell at or above (book: 1.75)", 1.75, 1., 4., 0.05), side],
        _ => return None,
    })
}

/// `signal(i)` = the position wanted after close `i`; None keeps the position.
fn hold_until_opposite(x: &Ctx, from: usize, to: usize, long_only: bool, signal: impl Fn(usize) -> Option<i8>) -> Vec<Trade> {
    let (mut out, mut cur, mut pos) = (vec![], None::<Trade>, 0i8);
    for i in from..to {
        let Some(want) = signal(i) else { continue };
        let want = if long_only { want.max(0) } else { want };
        if want == pos { continue; }
        let px = x.o[i + 1];
        if let Some(mut t) = cur.take() {
            (t.exit_i, t.exit_px, t.signal_i) = (i + 1, px, i);
            t.reason = if t.dir > 0. { "sell signal" } else { "buy signal" }.into();
            out.push(t);
        }
        pos = want;
        if want != 0 {
            cur = Some(Trade { dir: want as f64, legs: vec![Leg { i: i + 1, px, w: 1. }], exit_i: i + 1, exit_px: px, reason: String::new(), entry_kind: "open", signal_i: i, open: false, exits: vec![] });
        }
    }
    if let Some(mut t) = cur {
        (t.exit_i, t.exit_px, t.signal_i, t.open) = (to, x.c[to], to, true);
        t.reason = "open".into();
        out.push(t);
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let long_only = g("side", 0.) >= 0.5;
    Some(match id {
        "rbiapm_putcall" => {
            let Some(v) = x.series(crate::books::phbt::CBOE_PCR) else { return Some(vec![]) };
            let (buy, sell) = (g("buy", 0.6), g("sell", 0.3));
            hold_until_opposite(x, from, to, long_only, |i| if v[i] >= buy { Some(1) } else if v[i] <= sell { Some(-1) } else { None })
        }
        "rbiapm_updown" => {
            let (Some(up), Some(dn)) = (x.series("NYSE_ADV_DEC.AdvVolume"), x.series("NYSE_ADV_DEC.DecVolume")) else { return Some(vec![]) };
            let (buy, sell) = (g("buy", 0.75), g("sell", 1.75));
            hold_until_opposite(x, from, to, long_only, |i| {
                let r = up[i] / dn[i];
                if !(dn[i] > 0.) || !r.is_finite() { None } else if r <= buy { Some(1) } else if r >= sell { Some(-1) } else { None }
            })
        }
        _ => return None,
    })
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "rbiapm" && crate::books::rbiapm::reviewed(def.id),
    label: "Reilly and Brown state these as rules for the US stock market; runs on other indices, ETFs and single stocks are a declared application.",
    basis: "Reilly and Brown, Investment Analysis and Portfolio Management (2012), ch.15, pdf p.556 and p.559: the two levels of each rule; holding between the levels and next-open fills are declared choices.",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn holds_between_the_levels_and_reverses_at_the_next_open() {
        let r: Vec<crate::Row> = (0..6).map(|i| crate::Row { ticker: "SPY".into(), date: format!("2010-01-{:02}", i + 4), open: 100. + i as f64, high: 110., low: 90., close: 101. + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(crate::books::phbt::CBOE_PCR.into(), vec![0.5, 0.6, 0.45, 0.3, 0.45, 0.7]);
        let t = run("rbiapm_putcall", &x, 0, 5, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1., 2, 4, 104.));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].open), (-1., 4, true)); // the signal on the last bar is not filled
    }
}
