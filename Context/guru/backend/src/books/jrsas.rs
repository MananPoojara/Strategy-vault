//! Joe Ross, "Trading Spreads and Seasonals" (Ross Trading 1999; D014764), Chapter 21 "Seasonal Futures: Time Window" (book pp.188-192, pdf p.184-188; book page = pdf page + 4): the three outright Moore Research computer-optimised date rules the book prints with their 15-year records:
//! "This trade calls for buying the September Swiss Franc on July 31, and selling it on August 22. This trade has 80% accuracy and has worked 12 out of 15 years" and "The trade calls for shorting September Cocoa ... an optimized entry date of 7/24 and with an optimized exit on 8/17 ... worked 13 out of 15 years, i.e., 86% accurate".
//! Also the Italian edition "Spread trading e trading stagionale" (Edizioni Fabi, D001106): the same rules at its bk 186 (Swiss Franc) and bk 184 (cocoa); one card for both editions.
//! Book id `jrsas`. Lane K5 (16 Dec 2026). Three cards on the Norgate continuous Swiss Franc (&6S), cocoa (&CC) and soybeans (&ZS) (futures.rs CARDS_K5JR). The third, short November Soybeans 7/17 to 8/8 (book p.188, pdf p.184), was held back on 16 Dec and is coded under R4 #752 as a declared adaptation (#340): the series never holds the November contract in this window.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "jrsas";
pub const CHF: &str = "jrsas_chf_sep";
pub const COCOA: &str = "jrsas_cocoa_sep";
pub const BEAN: &str = "jrsas_bean_nov";
pub fn reviewed(id: &str) -> bool { spec(id).is_some() }
fn spec(id: &str) -> Option<(f64, &'static str, &'static str)> { match id { CHF => Some((1., "07-31", "08-22")), COCOA => Some((-1., "07-24", "08-17")), BEAN => Some((-1., "07-17", "08-08")), _ => None } }

const NOTE_CHF: &str = "[Printed Moore Research date rule; unverified] \"This trade calls for buying the September Swiss Franc on July 31, and selling it on August 22. This trade has 80% accuracy and has worked 12 out of 15 years\" (book p.192, pdf p.188; Italian edition D001106 bk 186). The book wraps the date in its own filters (a fundamental check, a 20-day window and a chart-pattern entry) which are discretionary; this card is the bare Moore date rule that the book quotes with its record. 3 unstated choices (R4 #339), each a labelled reading: (1) entry at the close of 31 July and exit at the close of 22 August, each the first session on or after the date; (2) the Norgate continuous Swiss Franc future is the September contract in this window (it is the front contract in July and August); (3) no costs, no stop. The 15 years of the printed record are not stated; the figures run here cover the whole Norgate history.";
const NOTE_COCOA: &str = "[Printed Moore Research date rule; unverified] \"The trade calls for shorting September Cocoa ... an optimized entry date of 7/24 and with an optimized exit on 8/17 ... worked 13 out of 15 years, i.e., 86% accurate\" (book p.190, pdf p.186; Italian edition D001106 bk 184). Short from the close of 24 July to the close of 17 August. The book wraps the date in its own filters (fundamental check, 20-day window, chart-pattern entry) which are discretionary; this card is the bare date rule. 3 unstated choices (R4 #339), each a labelled reading: (1) entry and exit at the closes of the first session on or after each date; (2) the Norgate continuous cocoa is taken as the September contract in this window (after the July contract's delivery period, a roll choice Norgate makes); (3) no costs, no stop. The printed 15-year record is not reproduced.";
const NOTE_BEAN: &str = "[Printed Moore Research date rule; unverified] \"short November Soybeans on 7/17 and exit on 8/8 ... worked in 13 out of 15 years\" (book p.188, pdf p.184). Short from the close of 17 July to the close of 8 August. 4 unstated choices (R4 #339), each a labelled reading: (1) entry and exit at the close; (2) a date with no session moves to the next session; (3) declared adaptation (R4 #340): the Norgate continuous soybean series stands in for the November contract, and it held November on none of the 43 trades (inferred from its month-end roll dates: August soybeans on 17 July, September on 8 August, a visible roll in 40 of the 43 trades, none in 1978, 1992 and 2001); (4) no stop. Figures without costs. The printed 15 years are not stated.";

pub fn catalogue() -> Vec<StrategyDef> {
    let mk = |id, name, dir, rules: &'static [&'static str], notes| StrategyDef { id, name, group: "Ross · Trading Spreads and Seasonals · Moore date rules", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes, claim: None };
    vec![
        mk(CHF, "Moore date rule: buy September Swiss Franc on 31 July, sell on 22 August", "Long", &[
            "E|\"This trade calls for buying the September Swiss Franc on July 31\" (book p.192); the book quotes it as having \"worked 12 out of 15 years\" (80%)",
            "X|\"and selling it on August 22\""], NOTE_CHF),
        mk(COCOA, "Moore date rule: short September Cocoa on 24 July, cover on 17 August", "Short", &[
            "E|\"The trade calls for shorting September Cocoa\" with \"an optimized entry date of 7/24\" (book p.190); \"worked 13 out of 15 years, i.e., 86% accurate\"",
            "X|\"an optimized exit on 8/17\""], NOTE_COCOA),
        mk(BEAN, "Moore date rule: short November Soybeans on 17 July, cover on 8 August", "Short", &[
            "E|\"short November Soybeans on 7/17\" (book p.188); the book quotes it as having \"worked in 13 out of 15 years\"",
            "X|\"and exit on 8/8\""], NOTE_BEAN),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("jrsas_moore", "Ross · Moore date rules", "seasonal dates")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let (d, e_md, x_md) = spec(id)?;
    if from >= to || to >= x.r.len() { return None; }
    let n = x.r.len();
    let first_from = |date: &str, lo: usize| -> usize { lo + x.r[lo..].partition_point(|r| r.date.as_str() < date) };
    let y0: i32 = x.r[0].date[..4].parse().ok()?;
    let y1: i32 = x.r[n - 1].date[..4].parse().ok()?;
    let mut out = Vec::new();
    for y in y0..=y1 {
        let d0 = format!("{y:04}-{e_md}");
        let e = first_from(&d0, 0);
        if e >= n || e < from || e >= to || x.r[e].date[..4] != format!("{y:04}") { continue; }
        if crate::day_number(&x.r[e].date) - crate::day_number(&d0) > 5 { continue; } // the file has a gap there: not the printed date
        let xi = first_from(&format!("{y:04}-{x_md}"), e);
        if xi >= n { continue; }
        let (xi, open) = if xi <= to { (xi, false) } else { (to, true) };
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: x.c[e], w: 1. }], exit_i: xi, exit_px: x.c[xi], reason: if open { "open".into() } else { "exit date close".into() },
            entry_kind: "close", signal_i: e, open, exits: vec![] });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn dates_and_directions() {
        let mut rows = vec![]; let (mut y, mut m, mut d) = (2000, 1u32, 3u32);
        for i in 0..3000 { rows.push(Row { ticker: "T".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: 100. + i as f64, high: 101. + i as f64, low: 99. + i as f64, close: 100. + i as f64, volume: None }); d += 1; if d > 28 { d = 1; m += 1; if m > 12 { m = 1; y += 1; } } }
        let x = Ctx::new(&rows, &rows, &[]);
        let a = run(CHF, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        let b = run(COCOA, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(a.len() > 5 && b.len() > 5 && a[0].dir == 1. && b[0].dir == -1.);
        for z in &a { assert!(x.r[z.legs[0].i].date[5..] >= *"07-31" && x.r[z.exit_i].date[5..] >= *"08-22" && z.exit_i > z.legs[0].i); }
        let s = run(BEAN, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(s.len() > 5 && s[0].dir == -1. && s.iter().all(|z| x.r[z.legs[0].i].date[5..] >= *"07-17" && x.r[z.exit_i].date[5..] >= *"08-08"));
        assert!(run("jrsas_x", &x, 0, 5, &Params::new()).is_none());
    }
}
