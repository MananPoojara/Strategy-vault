//! James Altucher (with Dan Kelly), "Trade Like a Hedge Fund: 20 Successful Uncorrelated Strategies & Techniques to Winning Profits" (Wiley, 2004).
//! Book id `tlhf`. Lane K4 (catalogue-1214, D080597). Techniques 1 (gap systems 1-3), 12 (end of quarter, end of month, outside month), 13 (10 percent pullback) and 17 (four down days, four up days).
//! Techniques with a QQQ or index companion series (1 systems 4-6, 2, 9), weekly bars (7), intraday data (4, 16) or options and convertibles (14, 15) are not coded here;
//! the QQQ Crash System (8) and the 4 percent breakout (17) already live in atm04 from Altucher's TSL articles.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tlhf";
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK,
    label: "The book tests Nasdaq 100 stocks, S&P MidCap 400 stocks, QQQ and SPY (1993-2003). Each card runs on one stock or ETF at a time from the vault data; the book's stock universes (with deletions) are not held, so the stock systems are a declared application to the stocks the vault holds.",
    basis: "Altucher, Trade Like a Hedge Fund (2004), Techniques 1, 12, 13 and 17; independent check authors/catalog-1214/k4/tlhf_ref.py; published trade list and tables compared where the vault holds the same series.",
};

pub const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] (1) Daily bars stand for the intraday orders: an order at a price level (the 10 percent pullback, the open) fills at that level if the day's range reaches it, or at the open if the open is already beyond it. (2) The gap systems: 'opens more than 2 percent lower than the prior close' is open < 0.98 x the prior close; 'down the day before' is the prior close below the close before it; the exit at 'yesterday's closing price' fills at that price when the day's high reaches it, otherwise at the day's close. (3) Month and quarter rules use the last and first trading bar of each calendar month in the series; 'the first day of the month' entry (outside month) is the open of that bar. (4) 'The last day of the month is down 1 percent' is read as the day closing at least 1 percent below its own open: that reading reproduces all 13 trades in the book's End-of-Month Panic list for QQQ (Table 12.2), a close-to-close reading does not (it misses 12/31/1999 and 11/29/2002). The book's own results tables are for universes and dates that are not all held (see each card).";

const IDS: [&str; 9] = ["tlhf_gap1", "tlhf_gap2", "tlhf_gap3", "tlhf_panic10", "tlhf_qtr_short", "tlhf_eom_panic", "tlhf_month_outside", "tlhf_four_down", "tlhf_four_up_short"];

fn card(id: &'static str, name: &'static str, group: &'static str, dir: &'static str, rules: &'static [&'static str]) -> StrategyDef {
    StrategyDef { id, name, group, session: 0, dir, status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes: NOTE, claim: None }
}
pub fn catalogue() -> Vec<StrategyDef> {
    vec![
        card("tlhf_gap1", "System #1 Filling the Gap: buy a 2 percent gap down at the open, sell at the prior close", "Technique 1 · Playing gaps", "Long",
            &["E|\"Buy a stock when it opens more than 2 percent lower than the prior close.\" (p.3)", "X|\"Sell at yesterday's closing price or at the close if yesterday's closing price is never hit.\" (p.3)"]),
        card("tlhf_gap2", "System #2 Filling the Gap after a down day: as #1, only when the day before was down", "Technique 1 · Playing gaps", "Long",
            &["E|\"The rules for System #2 are the same as for System #1 except only buy when not only is there a 2 percent gap down or greater, but also when the day before was a down day for the stock.\" (p.4)", "X|Sell at the prior close, or at the close (as System #1)"]),
        card("tlhf_gap3", "System #3 The 5 percent gap: buy a 5 percent gap down after a down day, sell at the prior close", "Technique 1 · Playing gaps", "Long",
            &["E|\"Buy a stock if the stock was down the day before and if the stock is opening 5 percent lower than the close the day before.\" (p.4)", "X|\"Sell either if the stock hits the close the day before or the stock closes without hitting the profit target.\" (p.4)"]),
        card("tlhf_panic10", "The 10 percent pullback: buy a stock 10 percent below the prior close, sell at the close", "Technique 13 · Ten percent down", "Long",
            &["E|\"Buy a stock that is 10 percent lower than the prior day's close.\" (p.148)", "X|\"Sell at the end of the day.\" (p.148)"]),
        card("tlhf_qtr_short", "End of quarter: short the open on the last day of the quarter, cover at the close", "Technique 12 · End of quarter, end of month", "Short",
            &["E|\"Short the open on the last day of the quarter.\" (p.141)", "X|\"Cover at the end of the day.\" (p.141)"]),
        card("tlhf_eom_panic", "End of month panic: buy the close of the last day of the month when it is down 1 percent, sell the next open", "Technique 12 · End of quarter, end of month", "Long",
            &["E|\"Buy the close when the last day of the month is down 1 percent.\" (p.142)", "X|\"Sell at the open on the first day of the month.\" (p.142)"]),
        card("tlhf_month_outside", "Outside month: buy the first day of the month after an outside month, sell the close of the last day of the month", "Technique 12 · End of quarter, end of month", "Long",
            &["E|\"Buy SPY the first day of the month when the high the prior month was higher than the high two months ago and the low the prior month was lower than the low two months ago.\" (p.145)", "X|\"Sell on the close of the last day of the month.\" (p.145)"]),
        card("tlhf_four_down", "Four down days: buy the close of the fourth consecutive down close, sell one day later", "Technique 17 · Four", "Long",
            &["E|\"Buy the close of the SPY (ETF for the S&P) on the fourth consecutive down close.\" (p.179)", "X|\"Sell one day later.\" (p.179)"]),
        card("tlhf_four_up_short", "Four up days: short the close of the fourth consecutive up close, cover one day later (the book: not a recommended system)", "Technique 17 · Four", "Short",
            &["E|\"Short on the close of the fourth consecutive up close.\" (p.180)", "X|\"Cover one day later.\" (p.180)"]),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { IDS.contains(&id).then_some(("tlhf_altucher", "Altucher: Trade Like a Hedge Fund", "Trade Like a Hedge Fund")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "tlhf_gap1" | "tlhf_gap2" | "tlhf_gap3" => Some(vec![p("gap_pct", "Gap down of more than (% of the prior close)", if id == "tlhf_gap3" { 5. } else { 2. }, 0.5, 10., 0.5), p("prior_down", "Day before was a down day (1 = yes)", if id == "tlhf_gap1" { 0. } else { 1. }, 0., 1., 1.)]),
        "tlhf_panic10" => Some(vec![p("drop_pct", "Fall below the prior close (%)", 10., 2., 20., 1.)]),
        "tlhf_eom_panic" => Some(vec![p("down_pct", "Last day of the month closes at least this % below its open (book: down 1 percent)", 1., 0.25, 5., 0.25)]),
        "tlhf_four_down" | "tlhf_four_up_short" => Some(vec![p("days", "Consecutive closes (book 4)", 4., 2., 8., 1.)]),
        "tlhf_qtr_short" | "tlhf_month_outside" => Some(vec![]),
        _ => None,
    }
}

fn month<'a>(x: &'a Ctx, i: usize) -> &'a str { &x.r[i].date[..7] }
fn last_of_month(x: &Ctx, i: usize) -> bool { i + 1 < x.r.len() && month(x, i) != month(x, i + 1) }
fn first_of_month(x: &Ctx, i: usize) -> bool { i > 0 && month(x, i) != month(x, i - 1) }
fn tr(dir: f64, i: usize, px: f64, xi: usize, xp: f64, why: &str, kind: &'static str) -> Trade {
    Trade { dir, legs: vec![Leg { i, px, w: 1. }], exit_i: xi, exit_px: xp, reason: why.into(), entry_kind: kind, signal_i: xi, open: false, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !IDS.contains(&id) || from >= to || to >= x.r.len() { return None; }
    let s = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| s.iter().find(|d| d.key == k).unwrap().def);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = Vec::new();
    let start = from.max(3);
    match id {
        "tlhf_gap1" | "tlhf_gap2" | "tlhf_gap3" => {
            let (gp, pd) = (g("gap_pct") / 100., g("prior_down") > 0.5);
            for t in start..=to {
                if !(o[t] < c[t - 1] * (1. - gp)) || (pd && !(c[t - 1] < c[t - 2])) { continue; }
                let (xp, why) = if h[t] >= c[t - 1] { (c[t - 1], "gap filled (prior close)") } else { (c[t], "close") };
                out.push(tr(1., t, o[t], t, xp, why, "open"));
            }
        }
        "tlhf_panic10" => {
            let d = g("drop_pct") / 100.;
            for t in start..=to {
                let lvl = c[t - 1] * (1. - d);
                if l[t] > lvl { continue; }
                out.push(tr(1., t, o[t].min(lvl), t, c[t], "close", "limit"));
            }
        }
        "tlhf_qtr_short" => {
            for t in start..=to {
                if last_of_month(x, t) && matches!(&x.r[t].date[5..7], "03" | "06" | "09" | "12") { out.push(tr(-1., t, o[t], t, c[t], "close", "open")); }
            }
        }
        "tlhf_eom_panic" => {
            let d = g("down_pct") / 100.;
            for t in start..to {
                if last_of_month(x, t) && c[t] / o[t] - 1. <= -d { out.push(tr(1., t, c[t], t + 1, o[t + 1], "open of the first day of the month", "close")); }
            }
        }
        "tlhf_month_outside" => {
            // monthly high/low from the daily bars
            let mut mh: Vec<(String, f64, f64)> = Vec::new();
            for i in 0..x.r.len() {
                let m = month(x, i).to_string();
                match mh.last_mut() { Some(e) if e.0 == m => { e.1 = e.1.max(h[i]); e.2 = e.2.min(l[i]); } _ => mh.push((m, h[i], l[i])) }
            }
            let mut k = 0usize; // index of the month of bar i
            for t in 0..=to {
                if t > 0 && first_of_month(x, t) { k += 1; }
                if t < start || !first_of_month(x, t) || k < 2 { continue; }
                if !(mh[k - 1].1 > mh[k - 2].1 && mh[k - 1].2 < mh[k - 2].2) { continue; }
                // exit: close of the last trading bar of month k
                let mut e = t;
                while e < to && !last_of_month(x, e) { e += 1; }
                let open = !last_of_month(x, e); // the month's end is after `to`: still held
                let mut z = tr(1., t, o[t], e, c[e], if open { "open" } else { "close of the last day of the month" }, "open");
                z.open = open;
                out.push(z);
            }
        }
        _ => {
            let n = g("days").round().max(1.) as usize;
            let dn = id == "tlhf_four_down";
            for t in start.max(n + 1)..to {
                if (0..n).all(|k| if dn { c[t - k] < c[t - k - 1] } else { c[t - k] > c[t - k - 1] }) {
                    out.push(tr(if dn { 1. } else { -1. }, t, c[t], t + 1, c[t + 1], "close one day later", "close"));
                }
            }
        }
    }
    // non-overlapping is not enforced: every signal is its own trade (all exits are within one or two bars)
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nine_cards_and_params() {
        assert_eq!(catalogue().len(), 9);
        for c in catalogue() { assert!(params(c.id).is_some(), "{}", c.id); assert!(family_of(c.id).is_some()); }
        assert_eq!(params("tlhf_gap3").unwrap()[0].def, 5.);
    }
}
