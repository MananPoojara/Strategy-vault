//! Lane K4 (17 Dec 2026, D080683; lead order 05:56): Robbie Burns, The Naked Trader (Harriman House, 4th ed. 2014), ch.13 'Trading Times of the Year' p.72: 'I buy the FTSE 100 index in
//! early/mid-December and I sell in early January ... a stop loss in place', the book's default stop 10 percent below the buying price (pp.70, 160). Book id `nktrd`.
//! Independent reference authors/catalog-1214/k4/nktrd_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "nktrd";
pub const ID: &str = "nktrd_ftse_december";

const NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (p.72): 'First (and I do this most years): I buy the FTSE 100 index in early/mid-December and I sell in early January to take advantage of the fact that the FTSE usually rises in this period. I usually just make a simple long FTSE 100 spread bet, with a stop loss in place just in case it's the one occasional year when the festive uplift doesn't happen'; the same page: 'historically the strongest week of the year for the market is the 51st week. And the second strongest? The 52nd!'; the default stop is about 10 percent away from the buying price (pp.70, 160). Counted choices: (1) 'early/mid-December' is the first trading day of ISO week 51, bought at its close (the strong week the book cites); (2) 'early January' is the first trading day on or after 5 January, sold at its close; (3) the 10 percent stop is checked against each later daily low: a bar whose low reaches it exits at the stop, or at the open when the bar opens below it. The book's own index is held (Norgate continuous FTSE 100 future, &LFT) and the card runs on it; US and Indian indices and index ETFs are a declared adaptation (R4 #340). This is the 4th-edition variant of the festive trade: the 2nd-edition card bntnt_ftse_dec_jan (15 December to 12 January, no stop) is a separate book rule and stays; this one starts in week 51, ends on the first bar on or after 5 January and carries the 10 percent stop (printed as the general default, pp.70, 160, not as part of this trade). The book's one reported trade (2013-14, bought at 6445, 'near 6800', p.72) is the author's own statement and is not compared. Price only, no spread-bet costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Naked Trader festive FTSE trade: buy in week 51, sell in early January, 10 percent stop", group: "Burns · Trading Times of the Year", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"I buy the FTSE 100 index in early/mid-December\" (p.72); the 51st week is the strongest week of the year (p.72)",
            "X|\"and I sell in early January\" (p.72)",
            "X|\"with a stop loss in place\"; the book's default stop is about 10 percent below the buying price (pp.70, 160)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "Naked Trader festive trade", "Burns")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "stop", label: "Stop below the buying price in percent (printed default 10)", def: 10., min: 3., max: 25., step: 1. }])
}

/// Days since 1970-01-01 of a YYYY-MM-DD date.
fn days(d: &str) -> i64 {
    let (y, m, dd): (i64, i64, i64) = (d[..4].parse().unwrap(), d[5..7].parse().unwrap(), d[8..10].parse().unwrap());
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + dd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn year(d: &str) -> i64 { d[..4].parse().unwrap() }
/// Monday of ISO week 51 of year `y`.
fn week51(y: i64) -> i64 {
    let jan4 = days(&format!("{y}-01-04"));
    let monday1 = jan4 - (jan4 + 3).rem_euclid(7);
    monday1 + 50 * 7
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let stop_pct = super::jb624::getp(id, p, "stop") / 100.0;
    let mut out = vec![];
    for y in year(&x.r[from].date)..=year(&x.r[to].date) {
        let w51 = week51(y);
        let jan5 = days(&format!("{}-01-05", y + 1));
        let Some(i) = (from..=to).find(|&k| days(&x.r[k].date) >= w51) else { continue };
        if days(&x.r[i].date) >= jan5 || days(&x.r[i].date) >= w51 + 7 { continue; }
        let ep = x.c[i];
        let off = crate::fut1::offset(i); // R4 #641: percent of the raw buying price (0 off futures)
        let stop = (ep - off) * (1.0 - stop_pct) + off;
        let mut done = false;
        for k in i + 1..=to {
            if x.l[k] <= stop {
                out.push(day_trade(1.0, i, ep, k, if x.o[k] <= stop { x.o[k] } else { stop }, "stop", "close", false));
                done = true; break;
            }
            if days(&x.r[k].date) >= jan5 { out.push(day_trade(1.0, i, ep, k, x.c[k], "early January", "close", false)); done = true; break; }
        }
        if !done && i < to { out.push(day_trade(1.0, i, ep, to, x.c[to], "open at the end of the data", "close", true)); }
    }
    Some(out)
}

pub const POLICY_KIND: (&str, &[&str]) = ("index_or_etf", &["index", "etf"]);
pub const POLICY_BASIS: &str = "Burns, The Naked Trader p.72: the FTSE 100 festive trade (week 51 to early January) with the book's 10 percent default stop; the book's FTSE 100 is held and the card runs on the &LFT future (futures.rs); US and Indian indices and index ETFs are a declared adaptation (R4 #340), 4th-edition variant of bntnt_ftse_dec_jan, UNVERIFIED";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(dates: &[(&str, f64, f64, f64)]) -> Vec<Row> {
        dates.iter().map(|&(d, h, l, c)| Row { ticker: "T".into(), date: d.into(), open: c, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn week_51_of_2020_starts_on_14_december() {
        assert_eq!(week51(2020), days("2020-12-14"));
        assert_eq!(week51(2014), days("2014-12-15"));
        assert_eq!(week51(2015), days("2015-12-14"));
    }
    #[test]
    fn buys_week_51_and_sells_on_the_first_bar_from_5_january() {
        let r = rows(&[("2020-12-11", 100., 99., 100.), ("2020-12-14", 101., 100., 101.), ("2020-12-15", 102., 101., 102.), ("2020-12-31", 103., 102., 103.), ("2021-01-04", 104., 103., 104.), ("2021-01-05", 105., 104., 105.), ("2021-01-06", 106., 105., 106.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 6, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert!(t[0].legs[0].i == 1 && t[0].exit_i == 5 && (t[0].legs[0].px - 101.0).abs() < 1e-9 && (t[0].exit_px - 105.0).abs() < 1e-9 && !t[0].open, "{t:?}");
    }
    #[test]
    fn the_ten_percent_stop_exits_at_the_stop_and_at_the_open_when_gapped() {
        let r = rows(&[("2020-12-14", 101., 100., 100.), ("2020-12-15", 100., 89., 95.), ("2021-01-05", 105., 104., 105.)]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 2, &Params::new()).unwrap();
        assert!(t.len() == 1 && (t[0].exit_px - 90.0).abs() < 1e-9 && t[0].reason == "stop", "{t:?}");
        let mut g = rows(&[("2020-12-14", 101., 100., 100.), ("2020-12-15", 85., 84., 85.), ("2021-01-05", 105., 104., 105.)]);
        g[1].open = 85.0;
        let x = Ctx::new(&g, &g, &[]);
        let t = run(ID, &x, 0, 2, &Params::new()).unwrap();
        assert!((t[0].exit_px - 85.0).abs() < 1e-9, "{t:?}");
    }
    /// REV-1217j/k: the card is routed on the FTSE 100 future (&LFT) and still admitted on the index, ETF contexts (the futures table does not turn it into a futures-only card).
    #[test]
    fn the_lft_routing_and_the_index_etf_routing_are_both_admitted() {
        let def = catalogue().into_iter().find(|d| d.id == ID).unwrap();
        let lft = crate::futures::MARKETS.iter().find(|m| m.sym == "&LFT").map(crate::futures::ticker).unwrap();
        assert!(crate::futures::card_basis(&def).is_some(), "not routed on a futures contract");
        assert!(crate::instrument_policy::check(&def, &lft, false).is_none(), "&LFT refused: {:?}", crate::instrument_policy::check(&def, &lft, false).map(|i| i.note));
        for t in ["SPY", "SPX"] { assert!(crate::instrument_policy::check(&def, t, false).is_none(), "{t} refused: {:?}", crate::instrument_policy::check(&def, t, false).map(|i| i.note)); }
        // readiness::check refuses a run when futures::home names a home; the dual routing must leave all three tickers unrefused there
        for t in [lft.as_str(), "SPY", "SPX"] { assert!(crate::futures::home(ID, t).is_none(), "{t}: readiness home refuses it: {:?}", crate::futures::home(ID, t)); }
    }
    /// K4_CSV=<us_data.csv style file> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/nktrd_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|stop=5", "stop=5")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
