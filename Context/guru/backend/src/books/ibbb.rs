//! Rishi K. Narang, "Inside the Black Box: The Simple Truth About Quantitative Trading" (Wiley 2009), pdf pp.143-144 (book p.127-128): Richard Donchian's two-week
//! rule, quoted: buy above the highest closing price of the past two weeks, sell short below the lowest closing price of the past two weeks, otherwise hold; catalogue
//! book D012590, audit report authors/catalog-1214/audit-reads/reports/D012590.md. Book id `ibbb`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/ibbb_ref.py. Run on Norgate continuous futures (back-adjusted closes, trades shown on the unadjusted basis), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const REVIEWED: &[&str] = &["ibbb_donchian"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) 'Two weeks' = the last 10 trading days before the signal day (a parameter). (2) 'Price' is the day's closing price, compared with the highest and lowest close of the 10 days before it (the rule says 'closing price'). (3) The signal is filled at the signal day's close; the position is always in after the first signal, long or short, reversing at the opposite signal ('in the meantime, hold whatever position you have'); the account starts flat. (4) The market: 'a given market' is run on the held commodity and index futures listed in futures.rs (back-adjusted closes: a comparison of closes inside the same series is unchanged by an additive back-adjustment). The author quotes the rule as an illustration of a simple trend follower (Donchian's 1950-1970 'successful track record' is stated without numbers), so no result is compared (R4 #368, #477). The aanwr weekly-rule cards at two weeks are the same Donchian breakout family (they trade intraday highs and lows with their own stops); this card is the book's closing-price stop-and-reverse form.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "ibbb_donchian", name: "Narang quoting Donchian: long above the highest close of the past two weeks, short below the lowest close, always in", group: "Inside the Black Box (Donchian's two-week rule)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "ibbb", rules: &[
            "E|\"If a given market's price is above the highest closing price over the past two weeks, buy that market. If its price goes below the lowest closing price over the past two weeks, sell that market short.\" (pdf p.143)",
            "X|\"In the meantime, hold whatever position you have in that market.\" (pdf p.143): the position is held until the opposite signal and reversed there"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "ibbb_donchian").then_some(("ibbb_donchian", "Donchian two-week close channel", "10-day closing channel, stop and reverse"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("days", "Days in the closing channel (two weeks = 10)", 10., 2., 100., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let n = p.get("days").copied().unwrap_or_else(|| schema[0].def).round().max(2.) as usize;
    let c = &x.c;
    let mut tgt = vec![0i8; c.len()];
    let mut cur = 0i8;
    for i in 0..c.len() {
        if i >= n {
            let hi = c[i - n..i].iter().cloned().fold(f64::MIN, f64::max);
            let lo = c[i - n..i].iter().cloned().fold(f64::MAX, f64::min);
            if c[i] > hi { cur = 1; } else if c[i] < lo { cur = -1; }
        }
        tgt[i] = cur;
    }
    Some(target_trades(x, &tgt, from, to, false, "opposite two-week breakout"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn reverses_on_the_two_week_closing_channel() {
        let r: Vec<Row> = (0..600).map(|i| { let f = i as f64; let c = 100. + 9. * (f / 15.).sin() + 0.01 * f;
            Row { ticker: "Corn (Norgate &ZC)".into(), date: format!("{:05}", i), open: c, high: c + 1., low: c - 1., close: c, volume: None } }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert("RAW.Close".into(), r.iter().map(|z| z.close + 3.).collect());
        let t = run("ibbb_donchian", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 8 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        assert!(run("ibbb_x", &x, 0, 5, &Params::new()).is_none());
    }
}
