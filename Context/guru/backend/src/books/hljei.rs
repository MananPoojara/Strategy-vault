//! Lane K4 (17 Dec 2026, D013875; lead order 05:56): Robert A. Haugen and Josef Lakonishok, The Incredible January Effect (Dow Jones-Irwin 1988), ch.5 (pdf pp.117-121, 125): the Clark-Ziemba
//! January spread, 'buying one Value Line contract and selling one S&P ... opened on December 15 and closed on January 15 of each year'. Book id `hljei`. Runs on the two-leg spread account
//! (crate::spread) in the SPY context with IWM (small caps) as the long leg. Independent reference authors/catalog-1214/k4/hljei_ref.py.
//! Lane K2 (28 Dec 2026, R4 #1021): McMillan's dates for the same spread as p.window (default unchanged).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const BOOK: &str = "hljei";
pub const ID: &str = "hljei_january_spread";
pub const IWM: &str = "IWM.Close";
pub fn is_spread(id: &str) -> bool { id == ID }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

const NOTE: &str = "[2 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (ch.5, pdf pp.117-121): 'Clark and Ziemba have back-tested this spread strategy over the 10 years 1976 and 1977 through 1985 and 1986. ... Their trading rule involves buying one Value Line contract and selling one S&P. The positions are opened on December 15 and closed on January 15 of each year (to close a position, you simply reverse the transaction ...)'; March contract; $82.50 a position for costs; the S&P leg may be sized 1.12 times the Value Line notional to hedge volatility. Counted choices: (1) both legs are filled at the close of the first trading day on or after 15 December and on or after 15 January; (2) the two legs hold equal notional money, long IWM and short SPY (the book's one-contract-each and its 1.12 volatility hedge are both printed; the equal notional is the first). Adaptation (R4 #340, not counted): the Value Line Index future (Kansas City) is not held, so IWM (Russell 2000 ETF, from 2000) is the small-cap leg and SPY the S&P leg; price returns of the ETFs, not futures with a roll; the book's costs are not used (the vault's own cost setting applies). The book's printed result is a table of ten years 1976-86 on futures and is not compared. SPY calendar only (spread account).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Clark-Ziemba January spread: long small caps, short the S&P 500, 15 December to 15 January", group: "Haugen & Lakonishok · January effect", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[IWM], book: BOOK, rules: &[
            "F|a small-cap index leg (Value Line) against the S&P 500 leg, one contract of each (pdf p.120)",
            "E|\"The positions are opened on December 15\": buy the Value Line, sell the S&P (pdf p.120)",
            "X|\"and closed on January 15 of each year\": reverse both trades (pdf pp.120-121)",
            "A|[Second source, text only, lane K2 22 Dec 2026] The same Clark-Ziemba trade is printed in Ziemba, Scenarios for Risk Management and Global Investment Strategies (D044223), pdf pp.36-41: 'The VL/S&P spread is long in small stocks and short in big stocks at the end of the year ... entered in mid December', closed January 15 (Tables 2.4-2.6 columns Dec 15 to Jan 15; a December 15 to 31 variant is also tabulated, Russell 2000 vs S&P 500 futures in Table 2.6, 1993/94-2004/05). Book-reported, quoted from Clark and Ziemba (1987) and the author's own tables: the 1976/77-1986/87 spread averaged 2.85 points ($1342.50 per spread after commissions). Not reproduced here: futures spreads, the Value Line is discontinued, and the ETF stand-in IWM/SPY has no futures roll or $500-per-point sizing.",
            "A|[Third source, text only, lane K2 22 Dec 2026] The same spread, same 2.85-point average, is printed in Ziemba, The Stochastic Programming Approach to Asset, Liability, and Wealth Management (AIMR 2003, D023340), pdf pp.188-190: entered in mid-December, closed by 15 January; a live trade bought 17 December 1986 at -22.18 and cashed out 14 January at -16.47, +5.55 points, US$14,278.50 after costs (book-reported single trade, sized at about a quarter Kelly; not reproduced here). The book notes the Russell 2000 is more liquid than the Value Line.",
            "A|[McMillan on Options ch.5, lane K2, R4 #1021] p.window = 1: \"from about December 19 to January 5\" (pdf p.423). p.window = 2: from the 59th to the 67th trading day after the end of September (pdf p.425). p.window = 3, the pre-January effect with the sides reversed, short small caps and long the S&P: \"from about mid-November\", unwound \"three to six weeks later\" (pdf p.423), run as 15 November to 10 December (one reading of the printed ranges). McMillan's money stop and trailing variant are not coded."],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "January spread", "Clark-Ziemba")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "window", label: "Dates: 0 = 15 Dec to 15 Jan; McMillan: 1 = 19 Dec to 5 Jan, 2 = trading days 59 to 67 after September, 3 = 15 Nov to 10 Dec reversed", def: 0., min: 0., max: 3., step: 1. }])
}

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { (id == ID).then(|| trade(x, from, to, p.get("window").map_or(0, |v| *v as u8))) }
fn trade(x: &Ctx, from: usize, to: usize, window: u8) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return Err("not_testable: the January spread runs only in the SPY context, with IWM as the small-cap leg".into()); }
    let iwm = x.series(IWM).ok_or("needs_data: the IWM prices are not loaded")?;
    let spy = &x.c[..];
    let j: Vec<usize> = spread::joint(&[spy, iwm]).into_iter().filter(|&i| i <= to).collect();
    let mut out = vec![];
    if j.is_empty() { return Ok(out); }
    let y0: i32 = x.r[j[0]].date[..4].parse().unwrap();
    let y1: i32 = x.r[*j.last().unwrap()].date[..4].parse().unwrap();
    for y in y0..=y1 {
        let first = |d: String| j.iter().position(|&i| x.r[i].date >= d);
        let (ke, kx, dir) = match window {
            2 => {
                // the n-th joint day after the end of September is n - 1 after the first one in October
                let oct = first(format!("{y}-10-01"));
                (oct.map(|k| k + 58), oct.map(|k| k + 66).filter(|&k| k < j.len()), 1.0)
            }
            3 => (first(format!("{y}-11-15")), first(format!("{y}-12-10")), -1.0),
            1 => (first(format!("{y}-12-19")), first(format!("{}-01-05", y + 1)), 1.0),
            // default: the first joint day from 15 December inside the run, as before the window option
            _ => (j.iter().position(|&i| x.r[i].date >= format!("{y}-12-15") && i >= from), first(format!("{}-01-15", y + 1)), 1.0),
        };
        let Some(ke) = ke.filter(|&k| k < j.len() && j[k] >= from && x.r[j[k]].date[..4] == y.to_string()) else { continue };
        let (xi, open) = match kx { Some(k) => (k, false), None => (j.len() - 1, true) };
        if xi <= ke { continue; }
        let (e, xx) = (j[ke], j[xi]);
        let legs = [Leg { qty: 1.0 / iwm[e], px: iwm, base: iwm, mult: 1.0 }, Leg { qty: -1.0 / spy[e], px: spy, base: spy, mult: 1.0 }];
        if let Some(p) = spread::position(&legs, dir, e, xx, format!("{} at the {} close; closed at the {} close", if dir > 0.0 { "long IWM, short SPY" } else { "short IWM, long SPY" }, x.r[e].date, x.r[xx].date), open) { out.push(p); }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_spread_is_long_small_caps_and_short_the_index_from_15_december_to_15_january() {
        let dates = ["2020-12-14", "2020-12-15", "2020-12-31", "2021-01-14", "2021-01-15", "2021-01-19"];
        let r: Vec<Row> = dates.iter().enumerate().map(|(i, d)| Row { ticker: "SPY".into(), date: d.to_string(), open: 100.0, high: 100.0, low: 100.0, close: 100.0 + i as f64, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(IWM.into(), vec![50.0, 50.0, 52.0, 53.0, 55.0, 56.0]);
        let p = positions(ID, &x, 0, 5, &Params::new()).unwrap().unwrap();
        assert_eq!(p.len(), 1);
        assert!(p[0].entry_i == 1 && p[0].exit_i == 4, "{:?}", (p[0].entry_i, p[0].exit_i));
        // long IWM 1/50 per unit: 55 - 50 = +10% ; short SPY 1/101: 104 - 101 = -2.97%
        let last = *p[0].pnl.last().unwrap();
        assert!((last - (0.10 - 3.0 / 101.0)).abs() < 1e-9, "{last}");
    }
    /// K4_DUMP=<out>: trades on the real SPY / IWM closes (K4_CSV = us_data.csv), for authors/catalog-1214/k4/hljei_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_DUMP")) else { return };
        let mut by: std::collections::BTreeMap<String, Vec<Row>> = Default::default();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != "SPY" && c[0] != "IWM" { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            by.entry(c[0].to_string()).or_default().push(Row { ticker: c[0].into(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        let mut spy = by.remove("SPY").unwrap(); spy.sort_by(|a, b| a.date.cmp(&b.date));
        let iw: std::collections::BTreeMap<String, f64> = by.remove("IWM").unwrap().into_iter().map(|r| (r.date, r.close)).collect();
        let mut x = Ctx::new(&spy, &spy, &[]);
        x.extra.insert(IWM.into(), spy.iter().map(|r| iw.get(&r.date).copied().unwrap_or(f64::NAN)).collect());
        let mut s = String::new();
        for p in positions(ID, &x, 0, spy.len() - 1, &Params::new()).unwrap().unwrap() {
            s += &format!("{ID}\t1\t{}\t{}\t{:.9}\t{:.9}\t{}\n", spy[p.entry_i].date, spy[p.exit_i].date, p.s0, p.pnl.last().unwrap(), p.open);
        }
        std::fs::write(out, s).unwrap();
    }
}
