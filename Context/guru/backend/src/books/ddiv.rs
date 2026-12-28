//! Lane K5 (R4 #1055, 28 Dec 2026): Dick Davis, "The Dick Davis Dividend" (Wiley 2008, catalogue D057475). Book id `ddiv`.
//! ddiv_portfolios: the printed fund tables of chapter 7 (PDF pp.323-391) whose classes our ETFs hold, one option per table; runs on the rotation account.
//! ddiv_eps_fall: the Ned Davis Research figure quoted on PDF p.253.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ddiv";
pub const EPS: &str = "ddiv_eps_fall";
pub const MIXES: &str = "ddiv_portfolios";

/// (table, funds and per cent). The order is the `table` parameter; new tables go at the end.
const TABLES: &[(&str, &[(&str, f64)])] = &[
    ("7.1 Second-Grader", &[("VTI", 60.), ("EFA", 30.), ("AGG", 10.)]),
    ("7.2 Couch Potato", &[("VTI", 50.), ("TIP", 50.)]),
    ("7.2 Couch Potato, aggressive", &[("VTI", 75.), ("TIP", 25.)]),
    ("7.3 Margarita", &[("VTI", 100. / 3.), ("EFA", 100. / 3.), ("TIP", 100. / 3.)]),
    ("7.4 Four Square", &[("VTI", 25.), ("TIP", 25.), ("EFA", 25.), ("BWX", 25.)]),
    ("7.5 Five Fold", &[("VTI", 20.), ("TIP", 20.), ("EFA", 20.), ("VNQ", 20.), ("BWX", 20.)]),
    ("7.6 Six Ways from Sunday", &[("VTI", 100. / 6.), ("TIP", 100. / 6.), ("EFA", 100. / 6.), ("VNQ", 100. / 6.), ("BWX", 100. / 6.), ("IYE", 100. / 6.)]),
    ("7.8 Coffeehouse", &[("AGG", 40.), ("SPY", 10.), ("IWD", 10.), ("IWM", 10.), ("IWN", 10.), ("EFA", 10.), ("VNQ", 10.)]),
    ("7.10 Basic No-Brainer", &[("SPY", 25.), ("IWM", 25.), ("EFA", 25.), ("AGG", 25.)]),
    ("7.13 Swensen", &[("VTI", 30.), ("VNQ", 20.), ("EFA", 15.), ("EEM", 5.), ("SHY", 15.), ("TIP", 15.)]),
    ("7.14 Ben Stein long-term", &[("EFA", 25.), ("EEM", 10.), ("VTI", 30.), ("ICF", 10.), ("IWN", 10.), ("BIL", 15.)]),
    ("7.18 Malkiel mid-fifties", &[("BIL", 5.), ("AGG", 32.5), ("TIP", 5.), ("VNQ", 12.5), ("VTI", 34.), ("EFA", 7.5), ("EEM", 3.5)]),
    ("7.22 Clements three-fund", &[("VTI", 45.), ("AGG", 40.), ("EFA", 15.)]),
    ("7.31 Armstrong", &[("EFA", 31.), ("SHY", 30.), ("IWN", 9.25), ("IWD", 9.25), ("VNQ", 8.), ("IWO", 6.25), ("SPY", 6.25)]),
    ("7.34 Standard & Poor's ETF model", &[("SPY", 34.), ("MDY", 4.), ("IJR", 2.), ("EFA", 13.), ("EWJ", 3.), ("EEM", 4.), ("AGG", 20.), ("SHY", 5.), ("BIL", 15.)]),
    ("7.35 Wasik Nano", &[("VTI", 20.), ("EFA", 20.), ("VNQ", 20.), ("TIP", 20.), ("AGG", 20.)]),
    ("7.36 Jenkins", &[("VTI", 33.), ("EFA", 25.), ("AGG", 17.), ("IYR", 17.), ("IYM", 8.)]),
    ("7.48 Appel One-Decision", &[("SPY", 20.), ("ICF", 20.), ("IWN", 10.), ("AGG", 20.), ("BIL", 30.)]),
];
const SERIES: &[&str] = &["ETF_VTI.Open", "ETF_VTI.Close", "ETF_TIP.Open", "ETF_TIP.Close", "ETF_BWX.Open", "ETF_BWX.Close", "ETF_IYE.Open", "ETF_IYE.Close",
    "ETF_IWD.Open", "ETF_IWD.Close", "ETF_IWN.Open", "ETF_IWN.Close", "ETF_IWO.Open", "ETF_IWO.Close", "ETF_ICF.Open", "ETF_ICF.Close", "ETF_IJR.Open", "ETF_IJR.Close",
    "ETF_IYR.Open", "ETF_IYR.Close", "ETF_IYM.Open", "ETF_IYM.Close", "ETF_BIL.Open", "ETF_BIL.Close"];

fn table(p: &Params) -> &'static [(&'static str, f64)] { TABLES[(p.get("table").copied().unwrap_or(0.).max(0.) as usize).min(TABLES.len() - 1)].1 }
pub fn funds(p: &Params) -> Vec<&'static str> { table(p).iter().map(|f| f.0).collect() }
pub fn weights(p: &Params) -> Vec<f64> { table(p).iter().map(|f| f.1 / 100.).collect() }

pub const BASIS: &str = "Rotation account over the ETFs of the chosen table: SPY, EFA, AGG and others from the vault's US price file, the rest from the vault's US ETF series (to 4 September 2020); split-adjusted, price only (dividends and interest excluded). Positions are valued at each close; the account is brought back to the weights at each calendar year's last close; costs are the vault's fee and slippage setting.";

const MIXES_NOTE: &str = "[Unverified] Davis, The Dick Davis Dividend, chapter 7: the printed model portfolios (PDF pp.323-391), held at fixed weights and brought back to them once a year. The book's funds are mostly Vanguard and other mutual funds; ours are ETFs of the same class (a declared adaptation): total US market VTI, S&P 500 SPY, small cap IWM, large value IWD, small value IWN, small growth IWO, foreign developed EFA, emerging EEM, total bond AGG, short Treasury SHY, inflation-protected TIP, REIT VNQ, international bond BWX, energy IYE, cash BIL. Labelled: the year-end close as the restore date; BIL for cash (price only, so it earns about nothing); Ben Stein's 15-25 % EAFE taken as 25 %. The band option (PDF p.295) trades back at a year end only if a fund is more than 5 points off its target (a fund with a target of 10 % or less: more than a fifth of its target). Jenkins's 100 dollars a month is left out. Not offered, a fund or class we do not hold: tables 7.7, 7.9, 7.11, 7.12, 7.15, 7.16, 7.19-7.21, 7.23-7.30, 7.32, 7.33; table 7.17 is an age card. Price only: dividends and interest are not included. No result is compared. The account starts on the first day every fund of the table has a price.";
const EPS_NOTE: &str = "UNVERIFIED, one quoted sentence, no table: \"since 1927 ... the market has risen at a sharply higher rate during quarters in which the earnings of the S&P 500 were 10 to 25 percent below year-earlier levels\" (Ned Davis Research via Mark Hulbert, PDF p.253). Labelled: (1) earnings are Robert Shiller's four-quarter sums, not single quarters; (2) a figure is used from three months after its quarter ends, so the card does not know a quarter's earnings during that quarter as the study does; (3) out of the band we hold cash. Both ends of the band are included. The position is decided on the first trading day of each calendar quarter and filled at that close. Price only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: MIXES, name: "Davis model portfolios: the book's printed fund mixes at fixed weights, restored yearly",
        group: "Davis · model portfolios", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "E|Each fund at the weight its table prints, e.g. Second-Grader 60 % total US stock market, 30 % total international, 10 % total bond (PDF p.323)",
            "X|\"Rebalance your holdings periodically\" to the original state (PDF p.295): at each calendar year's last close"],
        notes: MIXES_NOTE, claim: None },
    StrategyDef { id: EPS, name: "Falling earnings: hold the S&P 500 while its earnings are 10-25 % below a year earlier",
        group: "Davis · earnings against a year ago", session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["SHIL_EPS4Q"], book: BOOK,
        rules: &[
            "E|\"the market has risen at a sharply higher rate during quarters in which the earnings of the S & P 500 were 10 to 25 percent below year-earlier levels\" (PDF p.253): long for such a quarter",
            "X|Out at the start of the first quarter in which the latest known earnings are not 10-25 % below a year earlier"],
        notes: EPS_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { MIXES => Some((MIXES, "Davis model portfolios", "fixed weights, yearly restore")), EPS => Some((BOOK, "Davis falling earnings", "earnings level")), _ => None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    match id {
        EPS => Some(vec![]),
        MIXES => Some(vec![
            ParamDef { key: "table", label: "Table: 0=7.1 Second-Grader, 1=Couch Potato, 2=Couch Potato 75/25, 3=Margarita, 4=Four Square, 5=Five Fold, 6=Six Ways, 7=Coffeehouse, 8=Basic No-Brainer, 9=Swensen, 10=Ben Stein, 11=Malkiel mid-fifties, 12=Clements, 13=Armstrong, 14=S&P model, 15=Wasik, 16=Jenkins, 17=Appel", def: 0., min: 0., max: (TABLES.len() - 1) as f64, step: 1. },
            ParamDef { key: "band", label: "Restore: 0 = every year end, 1 = only when a fund is more than 5 points off target (a fifth of a target of 10 % or less)", def: 0., min: 0., max: 1., step: 1. },
            ParamDef { key: "fill", label: "Fill: 0 = the year's last close, 1 = the next session's open", def: 0., min: 0., max: 1., step: 1. }]),
        _ => None,
    }
}

/// Position after each bar: decided on each quarter's first bar from that day's known figure against the one four quarters before.
fn targets(quarter: &[i32], eps: &[f64]) -> Vec<i8> {
    let mut first = std::collections::HashMap::new();
    let mut state = 0i8;
    quarter.iter().zip(eps).map(|(&q, &e)| {
        if !first.contains_key(&q) {
            first.insert(q, e);
            state = first.get(&(q - 4)).map_or(0, |&p: &f64| i8::from(p > 0. && crate::connors::dm_ge(p * 0.90, e, p) && crate::connors::dm_ge(e, p * 0.75, p)));
        }
        state
    }).collect()
}

/// EPS runs here; the rotation account runs MIXES.
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    if id != EPS || from >= to || to >= x.r.len() { return None; }
    let Some(eps) = x.series("SHIL_EPS4Q") else { return Some(vec![]) };
    let quarter: Vec<i32> = x.r.iter().map(|r| r.date[..4].parse::<i32>().unwrap_or(0) * 4 + (r.date[5..7].parse::<i32>().unwrap_or(1) - 1) / 3).collect();
    Some(crate::books::rbtie::target_trades(x, &targets(&quarter, eps), from, to, false, "S&P 500 earnings 10-25 % below a year earlier"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_only_in_quarters_with_earnings_10_to_25_per_cent_lower_and_every_table_adds_to_100() {
        let q = [0, 1, 2, 3, 4, 4, 5, 6, 7];
        let e = [100., 100., 100., 100., 80., 50., 95., 74., 90.];
        assert_eq!(super::targets(&q, &e), vec![0, 0, 0, 0, 1, 1, 0, 0, 1]);
        for (name, t) in super::TABLES { assert!((t.iter().map(|f| f.1).sum::<f64>() - 100.).abs() < 1e-9, "{name}"); }
    }
}
