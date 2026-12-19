//! T. H. Stewart, "How Charts Can Make You Money" (Ch.10 General market indicators, printed pp.103-104, pdf pp.61-62):
//! the Coppock System as Stewart gives it. Book id `stwcp`. Lane K3 (catalogue row D051331, lead 19 Dec 2026, audit-found rule).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["stwcp_coppock"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings] Monthly value = the average of the daily closes of the calendar month (the book: 'adding up all the values for each trading day and dividing by the number of trading days'); a month counts once a later month has started, so the last data month never counts. Curve = Stewart's simplified Coppock: the percent change of the month's average against the average 12 months before, then the ten-month weighted total (latest month x10, the one before x9 ... x1; the book's 'grand total', not divided). Buy (long only, when flat) at the close of the month whose curve is above the previous month's after that month was below zero ('first turns upwards from a position below the zero line'). Sell at the first month-end after the buy where the curve, above zero in the previous month, has turned down (the Investor's Chronicle 'downturn from a point above the zero line'), or 28 months after the buy month, whichever comes first (Ian McAvity 'sell 28 months after a buy signal'); either exit can be switched off. The book gives the buy rule as Coppock's and the two sells as other people's. Fills at the open of the first trading day after the signal month (option: that month's last close). Counted unstated choices (R4 #339): (1) the two sells are other people's alternatives and the card takes whichever comes first; (2) the 28 months run from the buy signal's month-end; (3) a downturn is any fall of the curve from the previous month; (4) the fill at the next open. Near neighbour: ataa_coppock (Nicholson, ATAA 1995) uses the 14- and 11-month changes of month-end closes and sells on a positive turn-down only, with no 28-month sell; this card is Stewart's simplified 12-month change of monthly averages. Stewart's examples are the Dow and the FT index; other indices, ETFs and stocks are a declared application.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "stwcp_coppock", name: "Coppock System (Stewart): buy the first monthly turn-up below zero, sell on a downturn above zero or after 28 months", group: "How Charts Can Make You Money (Ch.10)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "stwcp", rules: &[
            "F|\"adding up all the values for each trading day and dividing by the number of trading days\"; \"compared only the average figure for the latest month with the average figure for the index 12 months previously\"; \"multiplying the current combined percent change by ten, last month's combined change figure by nine, the one before that by eight, and so on. Then all ten of the figures are added to produce a grand total\" (p.103-104)",
            "E|\"Do major long term buying of strong stocks when the curve first turns upwards from a position below the zero line.\" (p.104)",
            "X|\"The Investor's Chronicle calls a downturn from a point above the zero line a sell signal; Ian McAvity ... says you should sell 28 months after a buy signal.\" (p.104)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "stwcp_coppock").then_some(("stwcp_coppock", "Coppock System (Stewart)", "12-month change, 10-month weighted total"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("roc", "Change against the average N months before (12)", 12., 3., 36., 1.),
        p("wma", "Weighted total over N months (10)", 10., 3., 24., 1.),
        p("down", "Sell on a downturn above zero: 1 = on, 0 = off", 1., 0., 1., 1.),
        p("months", "Sell N months after the buy (28; 0 = off)", 28., 0., 120., 1.),
        p("open", "Fills: 1 = next trading day's open (default), 0 = signal month's close", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("28 months after the buy", "{months} months after the buy")]);
    Some(out)
}

/// Curve per completed month: ten-month (n) weighted total of the percent change of the monthly average against `roc` months earlier.
fn curve(avg: &[f64], roc: usize, n: usize) -> Vec<f64> {
    let ch: Vec<f64> = (0..avg.len()).map(|k| if k >= roc { (avg[k] / avg[k - roc] - 1.) * 100. } else { f64::NAN }).collect();
    (0..avg.len()).map(|k| if k + 1 >= roc + n { (0..n).map(|j| (n - j) as f64 * ch[k - j]).sum() } else { f64::NAN }).collect()
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (roc, n, down, months, nxt) = (g("roc").round() as usize, g("wma").round() as usize, g("down") > 0.5, g("months").round() as usize, g("open") > 0.5);
    // month groups: (last bar index, average close); the last data month is left out because its end is not known
    let (mut idx, mut avg, mut sum, mut cnt) = (vec![], vec![], 0., 0.);
    for i in 0..x.c.len() {
        sum += x.c[i]; cnt += 1.;
        if let Some(nx) = x.r.get(i + 1) { if nx.date[..7] != x.r[i].date[..7] { idx.push(i); avg.push(sum / cnt); sum = 0.; cnt = 0.; } }
    }
    let gd = curve(&avg, roc, n);
    let fill = |i: usize| if nxt { (i + 1, x.o[i + 1]) } else { (i, x.c[i]) };
    let kind = if nxt { "open" } else { "close" };
    let (mut out, mut cur) = (vec![], None::<(usize, f64, usize)>); // entry bar, entry price, month number of the buy
    for k in 1..idx.len() {
        let i = idx[k];
        if i < from || i > to || (nxt && i >= to) || !(gd[k].is_finite() && gd[k - 1].is_finite()) { continue; }
        if let Some((e, ep, k0)) = cur {
            let why = if down && gd[k - 1] > 0. && gd[k] < gd[k - 1] { "curve turned down above zero" } else if months > 0 && k >= k0 + months { "28 months after the buy" } else { continue };
            let (xi, xp) = fill(i);
            out.push(mk(1., e, ep, kind, xi, xp, why, false, i));
            cur = None;
        } else if gd[k - 1] < 0. && gd[k] > gd[k - 1] {
            let (ei, ep) = fill(i);
            cur = Some((ei, ep, k));
        }
    }
    if let Some((e, ep, _)) = cur { out.push(mk(1., e, ep, kind, to, x.c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows() -> Vec<Row> { // ~30 years of 21-day months with a 6-year price cycle, so the curve crosses zero both ways
        (0..7560).map(|k| { let f = k as f64; let c = 1000. * (1. + 0.4 * (f / 240.).sin()) + 0.05 * f;
            Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 1960 + k / 252, 1 + k % 252 / 21, 1 + k % 21), open: c - 1., high: c + 2., low: c - 2., close: c, volume: None } }).collect()
    }
    #[test]
    fn curve_is_the_weighted_total_of_the_twelve_month_changes() {
        let avg: Vec<f64> = (0..40).map(|k| 100. + k as f64).collect();
        let c = curve(&avg, 12, 10);
        assert!(c[..21].iter().all(|v| v.is_nan()) && c[21].is_finite());
        let ch = |k: usize| (avg[k] / avg[k - 12] - 1.) * 100.;
        assert!((c[25] - (0..10).map(|j| (10 - j) as f64 * ch(25 - j)).sum::<f64>()).abs() < 1e-9);
    }
    #[test]
    fn buys_the_turn_up_below_zero_and_sells_on_the_downturn_or_after_28_months() {
        let r = rows();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("stwcp_coppock", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() >= 3 && t.iter().all(|z| z.dir > 0.));
        for z in &t { assert_eq!(z.legs[0].px, x.o[z.legs[0].i]); assert!(r[z.legs[0].i - 1].date[..7] != r[z.legs[0].i].date[..7]); } // default: the open of the next month's first day
        for w in t.windows(2) { assert!(w[1].legs[0].i > w[0].exit_i); }
        // 28-month sell only: every closed trade lasts exactly 28 month-ends (21 bars each in this series)
        let only = run("stwcp_coppock", &x, 0, r.len() - 1, &Params::from([("down".to_string(), 0.)])).unwrap();
        for z in only.iter().filter(|z| !z.open) { assert_eq!(z.exit_i - z.legs[0].i, 28 * 21); }
        let n = run("stwcp_coppock", &x, 0, r.len() - 1, &Params::from([("open".to_string(), 0.)])).unwrap();
        for z in &n { assert_eq!(z.legs[0].px, x.c[z.legs[0].i]); assert!(r[z.legs[0].i + 1].date[..7] != r[z.legs[0].i].date[..7]); }
        assert!(run("stwcp_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: T. H. Stewart, How Charts Can Make You Money, Ch.10 (lane K3, 19 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "stwcp" && reviewed(def.id),
    label: "Stewart shows the Coppock System on the Dow Jones and the Financial Times index (monthly averages). Runs on other indices, ETFs and stocks, US and India, are a declared application.",
    basis: "T. H. Stewart, How Charts Can Make You Money, Ch.10 General market indicators, printed pp.103-104 (pdf pp.61-62 of the 62-page excerpt)",
};
