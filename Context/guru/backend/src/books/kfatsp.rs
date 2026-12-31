//! Perry Kaufman, 'Alpha Trading' (Wiley 2011), Chapter 3: the stochastic-difference STOCK pairs, airlines (pdf pp.49-66) and home
//! builders (pdf pp.75-88). Book id `kfat`; the futures pairs of Chapter 4 are books::kaaep, whose stochastic and ATR are used here.
//! Lane K4 (31 Dec 2026, R4 #1310). Runs on the two-leg spread account (crate::spread) on the SPY calendar.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef};
use crate::books::kaaep::{atr, stochastic};
use crate::spread::{self, Leg};

pub const PAIR: &str = "kfat_stoch_pairs";
/// The ratio-trend rule of Chapter 5: Dell / Hewlett-Packard shares, and platinum / gold futures (leg 2 by futures::LEG2).
pub const RATIO: &str = "kfat_ratio_trend";
pub const PLGC: &str = "kfat_ratio_plgc";
/// Chapter 6: commodity futures (leg 1) against a stock, on the stress indicator. ABX, GG, IAG, BVN and RTP are not held.
pub const STRESS: &str = "kfat_stress_cross";
pub const CROSS: &[(&str, &str, &str)] = &[
    ("&GC", "NEM", "us_sp500"), ("&HG", "FCX", "us_sp500"), ("&PL", "SWC-201705", "us_russell2000_past"), ("&ZS", "ADM", "us_sp500"),
    ("&CL", "XOM", "us_sp500"), ("&CL", "SUN-201210", "us_sp500_past"), ("&CL", "VLO", "us_sp500"), ("&CL", "EP-201205", "us_sp500_past"),
    ("&CL", "COP", "us_sp500"), ("&CL", "MRO", "us_sp500"), ("&CL", "APA", "us_sp500"), ("&CL", "APC-201908", "us_sp500_past"), ("&CL", "CVX", "us_sp500"),
];
/// Chapter 7: stress-indicator pairs of two futures. Indices: every pair of the book's eight but Russell (not held). Rates:
/// every pair of 30y, 10y, 5y, Bund and Gilt (the Bobl is not held). (symbol, currency future that converts its points to US$)
pub const FUT: &str = "kfat_stress_pairs";
const INDEX: [(&str, &str); 7] = [("&ES", ""), ("&NQ", ""), ("&YM", ""), ("&FESX", "&6E"), ("&FDAX", "&6E"), ("&FCE", "&6E"), ("&LFT", "&6B")];
const RATES: [(&str, &str); 5] = [("&ZB", ""), ("&ZN", ""), ("&ZF", ""), ("&FGBL", "&6E"), ("&LLG", "&6B")];
const INDEX_PAIRS: usize = 21;
const INFLATION: [((&str, &str), (&str, &str)); 2] = [(("&CL", ""), ("&6E", "")), (("&6E", ""), ("&GC", ""))];
/// Pair `i`: 0..21 the index pairs, 21..31 the rate pairs, 31..33 Chapter 4's inflation pairs.
pub fn future_pair(i: usize) -> ((&'static str, &'static str), (&'static str, &'static str)) {
    let all = |v: &'static [(&'static str, &'static str)]| (0..v.len()).flat_map(move |a| (a + 1..v.len()).map(move |b| (v[a], v[b])));
    all(&INDEX).chain(all(&RATES)).chain(INFLATION).nth(i).unwrap_or((INDEX[0], INDEX[1]))
}
pub fn future_index(p: &Params) -> usize { num(p, "pair", 0.).round().clamp(0., 32.) as usize }
/// Chapter 8, market-neutral slope ranking: home builders, the Dow 30 (today's list in the vault) and interest-rate futures.
pub const BUILDERS: &str = "kfat_mn_builders";
pub const DOW: &str = "kfat_mn_dow";
pub const RATESMN: &str = "kfat_mn_rates";
pub fn is_neutral(id: &str) -> bool { id == BUILDERS || id == DOW || id == RATESMN }
const BUILDER_SYMS: [&str; 5] = ["LEN", "PHM", "KBH", "TOL", "HOV"];
const DOW_SYMS: [&str; 30] = ["AAPL", "AMGN", "AXP", "BA", "CAT", "CRM", "CSCO", "CVX", "DIS", "DOW", "GS", "HD", "HON", "IBM", "INTC", "JNJ", "JPM", "KO", "MCD", "MMM", "MRK", "MSFT", "NKE", "PG", "TRV", "UNH", "V", "VZ", "WBA", "WMT"];
/// (future, currency future that converts its points). Euribor, short sterling and the Bobl are not held.
const MN_RATES: [(&str, &str); 6] = [("&GE", ""), ("&ZB", ""), ("&ZN", ""), ("&ZF", ""), ("&FGBL", "&6E"), ("&LLG", "&6B")];
pub fn cross_index(p: &Params) -> usize { num(p, "pair", 4.).round().clamp(0., (CROSS.len() - 1) as f64) as usize }
/// The commodity legs' back-adjusted high, low, close and unadjusted close, attached to the SPY calendar.
pub fn commodity_series(data: &std::collections::BTreeMap<String, Vec<crate::Row>>, extra: &mut std::collections::BTreeMap<(String, String), std::collections::BTreeMap<String, f64>>) {
    for sym in ["&CL", "&6E", "&GC"].into_iter().chain(CROSS.iter().map(|c| c.0)).chain(INDEX.iter().chain(&RATES).chain(&MN_RATES).flat_map(|&(s, fx)| [s, fx])) {
        let Some(t) = crate::futures::MARKETS.iter().find(|m| m.sym == sym).map(crate::futures::ticker) else { continue };
        let Some(rows) = data.get(&t) else { continue };
        for (field, f) in [("High", (|r: &crate::Row| r.high) as fn(&crate::Row) -> f64), ("Low", |r| r.low), ("Close", |r| r.close)] {
            extra.insert(("SPY".into(), key(sym, field)), rows.iter().map(|r| (r.date.clone(), f(r))).collect());
        }
        if let Some(raw) = extra.get(&(t.clone(), "RAW.Close".to_string())).cloned() { extra.insert(("SPY".into(), key(sym, "RAW")), raw); }
    }
}
const DELL: (&str, &str, &str, &str) = ("DELL-201310", "us_sp500_past", "HPQ", "us_sp500");
/// (leg 1, its basket, leg 2, its basket). Leg 1 has the fixed share count. 0-2 airlines (AMR is not held), 3-12 home builders.
pub const PAIRS: &[(&str, &str, &str, &str)] = &[
    ("LCC-201312", "us_russell2000_past", "CAL-201009", "us_russell2000_past"),
    ("LCC-201312", "us_russell2000_past", "LUV", "us_sp500"),
    ("CAL-201009", "us_russell2000_past", "LUV", "us_sp500"),
    ("LEN", "us_sp500", "PHM", "us_sp500"), ("LEN", "us_sp500", "KBH", "us_sp500_past"),
    ("LEN", "us_sp500", "TOL", "us_russell2000_past"), ("LEN", "us_sp500", "HOV", "us_russell2000_past"),
    ("PHM", "us_sp500", "KBH", "us_sp500_past"), ("PHM", "us_sp500", "TOL", "us_russell2000_past"),
    ("PHM", "us_sp500", "HOV", "us_russell2000_past"), ("KBH", "us_sp500_past", "TOL", "us_russell2000_past"),
    ("KBH", "us_sp500_past", "HOV", "us_russell2000_past"), ("TOL", "us_russell2000_past", "HOV", "us_russell2000_past"),
];
const AIRLINES: usize = 3;
pub fn is_pair(id: &str) -> bool { id == PAIR || id == RATIO || id == PLGC || id == STRESS || id == FUT || is_neutral(id) }
pub fn pair_index(p: &Params) -> usize { num(p, "pair", 0.).round().clamp(0., (PAIRS.len() - 1) as f64) as usize }
/// Own prefix: other modules fill PAIR.{sym}.Close first, from other series.
pub fn key(sym: &str, field: &str) -> String { format!("KFAT.{sym}.{field}") }
/// The stocks' daily high, low and close from the basket files, attached to the SPY calendar (exact date).
pub fn pair_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    let mut done = std::collections::BTreeSet::new();
    for &(a, ba, b, bb) in PAIRS.iter().chain([&DELL]).chain(&CROSS.iter().map(|&(_, s, b)| (s, b, s, b)).chain(DOW_SYMS.iter().map(|&s| (s, "us_dow30", s, "us_dow30"))).collect::<Vec<_>>()) {
        for (sym, basket) in [(a, ba), (b, bb)] {
            let q = format!("basket:{basket}:{sym}");
            if !done.insert(sym) || !cat.contains(&q) { continue; }
            match cat.adjusted_rows(&q) {
                Ok(rows) => for (field, f) in [("High", (|r: &crate::Row| r.high) as fn(&crate::Row) -> f64), ("Low", |r| r.low), ("Close", |r| r.close)] {
                    out.push((("SPY".to_string(), key(sym, field)), rows.iter().map(|r| (r.date.clone(), f(r))).collect()));
                },
                Err(e) => eprintln!("warning: kfat stock {q} not loaded: {e}"),
            }
        }
    }
    out
}

const RATIO_NOTE: &str = "[2 card-specific unstated choices (R4 #339); unverified] (1) 'turns up' = the average is higher than the day before (an unchanged average keeps the position); signal and fill are the same day's close; (2) the second leg's shares are rounded to whole shares, never fewer than 1. The first position opens at the first turn inside the window.";
const PLGC_NOTE: &str = "[4 card-specific unstated choices (R4 #339); unverified] (1) 'turns up' = the average is higher than the day before; signal and fill are the same day's close; (2) the ratio is taken from the unadjusted closes of the held continuous contracts (the book uses the ratio of the nearest delivery); P&L uses the back-adjusted closes; (3) the ATR period is 120 days, the one printed for the Dell / HP ratio (pdf p.178); (4) gold contracts are rounded to the nearest whole contract, never fewer than 1.";
const STRESS_NOTE: &str = "[3 card-specific unstated choices (R4 #339); unverified] (1) the true range is the standard one (as in the other Kaufman pair cards); (2) the shares are rounded to whole shares, never fewer than 1; (3) the commodity is the one Norgate continuous contract (back-adjusted for the indicator and the P&L, unadjusted price for the percent filter and the exposure), joined by exact date with the stock on the SPY calendar. The book trades the two at the same close. Of the book's mining and oil stocks ABX, GG, IAG, BVN and RTP are not held. The $25 per contract cost is the run's cost setting, not coded.";
const FUT_NOTE: &str = "[4 card-specific unstated choices (R4 #339); unverified] (1) the true range is the standard one; (2) leg 2's contracts are rounded to whole contracts, never fewer than 1; (3) 'volatility above the threshold' is read as either leg above it (the book says so for the mining pairs, pdf p.223); (4) a European contract's points are turned into US dollars at the Norgate euro or pound future's unadjusted close on the entry day, held for the whole trade. Russell 2000 and Bobl futures are not held, so their pairs are left out. Legs are joined by exact date on the SPY calendar. The $25 per contract cost is the run's cost setting, not coded.";
const MN_NOTE: &str = "[4 card-specific unstated choices (R4 #339); unverified] (1) ranking and fill at the same day's close, one trade while the two lists stay unchanged (so the cost setting is charged on the whole book at a change, not only on the names that changed); (2) equal money on every stock leg, reset daily; the price index starts at 100 on each stock's first close of 2000 (p.279); (3) ties go to list order; (4) the volatility filter drops a stock on its own 10-day volatility, and a day with too few stocks left keeps the position. The $0.005 per share cost is the run's cost setting, not coded.";
const MNR_NOTE: &str = "[4 card-specific unstated choices (R4 #339); unverified] (1) ranking and fill at the same day's close; contracts are fixed while the two lists stay unchanged and are fractional; (2) equal risk = the same n-day average true range in US dollars on every leg; (3) the slope is taken on price changes as a percent of the unadjusted price (a back-adjusted series has no price ratio); (4) a European contract's points are turned into US dollars at the Norgate euro or pound future's close on the entry day (the book uses fixed rates 1.30 and 1.45). Euribor, short sterling and Bobl futures are not held: six of the book's nine markets are ranked. Eurodollar data end in 2023. The $50 per round turn cost is the run's cost setting, not coded.";
const NOTE: &str = "[3 card-specific unstated choices (R4 #339); unverified] (1) the true range is the standard largest of high minus low, high minus the previous close and the previous close minus low (the printed sentence says 'the high minus the previous low', pdf p.56, which is not a true range); (2) the second leg's shares, 100 x ATR of leg 1 / ATR of leg 2, are rounded to whole shares and never fewer than 1; (3) the ATR is the average of the last n true ranges ending on the signal day, n = the stochastic period (pdf p.56). Signal and fill are the same day's close, as in the book's trade list (Table 3.3, pdf p.55). The book's airline pairs that use American Airlines (AMR) are left out: no AMR file is held, so three of its six pairs run. Its low-volatility filter is tested but not adopted and is not coded. Target-volatility scaling of the portfolio is not coded (each pair is its own account).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "Stock pair, difference of two stochastics (airlines, home builders)", group: "Kaufman · Alpha Trading", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: crate::books::kaaep::BOOK,
        rules: &[
            "E|raw stochastic of each stock over n days; difference = stock 1 minus stock 2: sell stock 1 and buy stock 2 above the threshold, the reverse below minus the threshold (pdf p.54); airlines n = 7, threshold 50 (Table 3.8, pdf p.64; 60 in Table 3.9); home builders n = 4, threshold 40 (pdf p.85, Table 3.16)",
            "X|\"Exits will initially be at retracements to zero\" (pdf p.54); both legs on the same close",
            "E|size: stock 1 is 100 shares, stock 2 is sized so both legs carry the same average true range in dollars (pdf p.56)"],
        notes: NOTE, claim: None },
        card(RATIO, "Dell / HP price-ratio trend: hold the stock pair in the direction of the 200-day average of the ratio", &[
            "E|\"we buy Dell and sell HP short when the trend of the ratio is up, and sell Dell short and buy HP when the trend of the ratio is down\" (pdf pp.177-178): trend = direction of the 200-day average of Dell / HP (pdf p.175)",
            "X|the position is held until the average turns the other way, then reversed (Table 5.1, pdf p.179)",
            "E|size fixed for the whole trade: Dell 100 shares, HP sized to the same 120-day average true range in dollars (pdf p.178)"], RATIO_NOTE),
        card(PLGC, "Platinum / gold ratio trend: hold the futures spread in the direction of the 60-day average of the ratio", &[
            "E|\"A simple 60-day moving average of the ratio is calculated; then the spread is bought (long platinum, short gold) when the ratio turns up and sold when it turns down\" (pdf p.184)",
            "X|the position is held until the average turns the other way, then reversed (Table 5.2, pdf pp.184-186)",
            "E|size fixed for the whole trade: platinum 10 contracts, gold adjusted by its volatility relative to platinum (pdf p.184)"], PLGC_NOTE),
        card(STRESS, "Commodity against stock, stress indicator (stochastic of the difference of two stochastics)", &[
            "E|\"We sell the metal and buy the company shares when the stress indicator moves over 95. We buy the metal and sell the shares short when the stress indicator falls below 5\" (pdf p.216); the stress indicator is the 10-day stochastic of the difference between the 10-day stochastics of commodity and stock (pdf p.213); gold, copper and platinum mines, soybeans / ADM and crude / oil companies use \"exactly the same rules\" (pdf p.236)",
            "X|\"We exit both longs and shorts when the stress indicator crosses 50\" (pdf p.216); both legs on the same close",
            "E|size: 10 commodity contracts, the shares sized so both legs carry the same 10-day average true range in dollars (pdf pp.216, 221)",
            "F|optional volatility filter, off by default: take the trade only if the 10-day average true range of either leg is above 3 percent of its price (pdf pp.222-223)"], STRESS_NOTE),
        card(FUT, "Index-futures and rate-futures pairs, stress indicator with a volatility filter", &[
            "E|sell leg 1 and buy leg 2 when the stress indicator is above 95, the reverse below 5: index futures with a 7-day period and a 3 percent volatility filter (pdf pp.253-254), interest-rate futures with a 5-day period, \"entry thresholds of 95 and 5\" and a 1 percent filter (pdf pp.263-265)",
            "X|exit when the stress indicator crosses 50 (pdf p.216, the Chapter 6 rules that Chapter 7 applies)",
            "F|filter: the average true range over the same period divided by price is above the threshold on the entry day, else the signal is dropped (pdf p.253)",
            "E|size: 10 contracts of leg 1, leg 2 sized to the same average true range in US dollars (pdf pp.216, 221)",
            "F|option, off by default (Chapter 4 momentum difference, no filter): index pairs 4 days, enter at +-40, exit 0 (pdf p.147); rate pairs +-50, exit 0, period left open in the book, 4 used (pdf p.260); pairs 31-32 (crude/EURUSD, EURUSD/gold) 5 days, +-50, exit 10, the text also names 20 (pdf p.141)"], FUT_NOTE),
        card(BUILDERS, "Market-neutral home builders: buy the two weakest and sell the two strongest 8-day slopes", &[
            "E|\"Find the 8-day slope of each index series. Rank the stocks according to their slope. Choose the two strongest markets to sell short and the two weakest to buy\" (pdf p.282); LEN PHM KBH TOL HOV (pdf pp.278-279)",
            "X|a stock is closed or reversed when the ranking moves it out of its list (pdf p.282)",
            "E|size: equal dollars in every stock (pdf pp.280-282)"], MN_NOTE),
        card(DOW, "Market-neutral Dow stocks: buy the eight weakest and sell the eight strongest 15-day slopes", &[
            "E|rank the Dow stocks by the regression slope of their price index; buy the weakest zone, sell the strongest zone; 15-day slope and a 2 percent low-volatility filter (pdf pp.292-296), eight stocks in each zone, the book's better choice over thirteen (pdf p.297)",
            "X|a stock is closed or reversed when the ranking moves it out of its zone",
            "E|size: equal dollars in every stock (pdf p.292). Members are today's Dow 30 list in the vault, not dated membership (survivorship bias); the book uses 29 of the 30"], MN_NOTE),
        card(RATESMN, "Market-neutral interest-rate futures: buy the two weakest and sell the two strongest 4-day slopes", &[
            "E|rank the rate futures by slope, two markets in the buy zone and two in the sell zone, 4-day slope: \"the 4-day calculation period and only two markets in each zone, is the best combination\" (pdf p.302)",
            "X|a market is closed or reversed when the ranking moves it out of its zone",
            "E|size: each position adjusted so that all have the same risk (pdf p.299)"], MNR_NOTE)]
}
fn card(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: &'static str) -> StrategyDef {
    StrategyDef { id, name, group: "Kaufman · Alpha Trading", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: crate::books::kaaep::BOOK, rules, notes, claim: None }
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
        PAIR => Some(("kfatsp", "Kaufman stock pairs, stochastic difference", "airlines 7 / 50, builders 4 / 40")),
        RATIO | PLGC => Some(("kfatratio", "Kaufman ratio trend", "Dell/HP 200-day, platinum/gold 60-day")),
        STRESS => Some(("kfatstress", "Kaufman stress indicator", "10 / 95-5 / 50")),
        FUT => Some(("kfatstress", "Kaufman stress indicator", "indices 7, rates 5 / 95-5 / 50")),
        BUILDERS => Some(("kfatmn", "Kaufman market-neutral slope ranking", "8 days, 2 long 2 short")),
        DOW => Some(("kfatmn", "Kaufman market-neutral slope ranking", "15 days, 8 long 8 short, 2% filter")),
        RATESMN => Some(("kfatmn", "Kaufman market-neutral slope ranking", "4 days, 2 long 2 short")),
        _ => None,
    } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == RATIO || id == PLGC {
        let (n, q) = if id == RATIO { (200., 100.) } else { (60., 10.) };
        return Some(vec![p("n", "Days in the average of the ratio", n, 10., 300., 10.), p("atr", "Days in the average true range used for size", 120., 5., 250., 5.),
            p("q", "Size of leg 1 (shares of Dell / platinum contracts)", q, 1., 10000., 1.)]);
    }
    if id == STRESS {
        return Some(vec![p("pair", "Pair (0 gold/NEM, 1 copper/FCX, 2 platinum/SWC, 3 soybeans/ADM, crude with 4 XOM, 5 SUN, 6 VLO, 7 EP, 8 COP, 9 MRO, 10 APA, 11 APC, 12 CVX)", 4., 0., 12., 1.),
            p("n", "Days of the stochastics, the stress indicator and the true range", 10., 3., 60., 1.), p("th", "Entry: stress above this (and below 100 minus this)", 95., 50., 99., 1.),
            p("ex", "Exit level of the stress indicator", 50., 30., 70., 5.), p("q", "Commodity contracts", 10., 1., 100., 1.),
            p("filter", "Volatility filter: average true range as percent of price (0 = off; book 3)", 0., 0., 10., 0.5)]);
    }
    if id == FUT {
        return Some(vec![p("pair", "Pair (0-20 index pairs of ES NQ YM FESX FDAX FCE LFT in that order; 21-30 rate pairs of ZB ZN ZF FGBL LLG; 31 crude/EURUSD, 32 EURUSD/gold)", 0., 0., 32., 1.),
            p("momentum", "Chapter 4 rule: plain stochastic difference (indices 4 days, 40/0; rates 4 days, 50/0; pairs 31-32 always, 5 days, 50/10)", 0., 0., 1., 1.),
            p("n", "Days of the stochastics, stress and true range (0 = the book's: 7 indices, 5 rates; momentum rule 4, inflation 5)", 0., 0., 60., 1.), p("th", "Entry: stress above this (and below 100 minus this)", 95., 50., 99., 1.),
            p("ex", "Exit level of the stress indicator", 50., 30., 70., 5.), p("q", "Contracts of leg 1", 10., 1., 100., 1.),
            p("filter", "Volatility filter, percent of price (-1 = the book's: 3 indices, 1 rates; 0 = off)", -1., -1., 10., 0.5)]);
    }
    if is_neutral(id) {
        let (n, k, max, filter) = neutral_defaults(id);
        let mut v = vec![p("n", "Days of the regression slope that ranks the markets", n, 2., 60., 1.), p("k", "Markets bought and markets sold short", k, 1., max, 1.)];
        if id != RATESMN { v.push(p("filter", "Low-volatility filter: 10-day annualised volatility in percent below which a stock is not traded (0 = off)", filter, 0., 30., 1.)); }
        return Some(v);
    }
    if id != PAIR { return None; }
    Some(vec![p("pair", "Pair (0 LCC/CAL, 1 LCC/LUV, 2 CAL/LUV, 3-12 home builders: LEN-PHM, LEN-KBH, LEN-TOL, LEN-HOV, PHM-KBH, PHM-TOL, PHM-HOV, KBH-TOL, KBH-HOV, TOL-HOV)", 0., 0., 12., 1.),
        p("n", "Stochastic and ATR period, days (0 = the book's: 7 airlines, 4 builders)", 0., 0., 60., 1.),
        p("th", "Entry threshold (0 = the book's: 50 airlines, 40 builders)", 0., 0., 95., 5.),
        p("ex", "Exit threshold (book 0)", 0., 0., 50., 5.),
        p("q", "Shares of stock 1 (book 100)", 100., 1., 10000., 1.)])
}
pub const POLICY_TEXT: &str = "Kaufman, Alpha Trading (2011), Chapter 3: the stochastic-difference stock pairs (airlines, home builders) on the two-leg spread engine (books::kfatsp): two actual US stocks read from the vault basket files on the SPY calendar (SPY is the calendar and the benchmark, never a stand-in). American Airlines is not held. UNVERIFIED.";

/// Contract size in its own currency on `date`. The market table leaves the CAC, DAX, FTSE and Gilt sizes blank (no US$ rule
/// used them); the exchange sizes are EUR 10, EUR 25, GBP 10 and GBP 1,000 a point.
fn point(m: &crate::futures::Market, date: &str) -> Option<f64> {
    let v = m.usd.iter().rev().find(|(d, _)| *d <= date)?.1;
    if v.is_finite() { return Some(v); }
    match m.sym { "&FCE" | "&LFT" => Some(10.), "&FDAX" => Some(25.), "&LLG" => Some(1_000.), _ => None }
}
fn num(p: &Params, k: &str, d: f64) -> f64 { p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d) }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<crate::connors::Trade>> { None }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    match id {
        PAIR => Some(trade(x, from, to, p)),
        RATIO => Some(ratio_stocks(x, from, to, p)),
        PLGC => Some(ratio_metals(x, from, to, p)),
        STRESS => {
            let (sym, stock, _) = CROSS[cross_index(p)];
            let set = StressSet { n: 10., filter: 0., momentum: None };
            Some(stress_trade(x, (sym, ""), (stock, ""), false, set, from, to, p))
        }
        BUILDERS | DOW | RATESMN => Some(neutral(id, x, from, to, p)),
        FUT => {
            let i = future_index(p);
            let (a, b) = future_pair(i);
            let m = |n, th, ex| StressSet { n, filter: 0., momentum: Some((th, ex)) };
            let set = if i >= INDEX_PAIRS + 10 { m(5., 50., 10.) }
                else if num(p, "momentum", 0.) >= 0.5 { m(4., if i < INDEX_PAIRS { 40. } else { 50. }, 0.) }
                else if i < INDEX_PAIRS { StressSet { n: 7., filter: 3., momentum: None } } else { StressSet { n: 5., filter: 1., momentum: None } };
            Some(stress_trade(x, a, b, true, set, from, to, p))
        }
        _ => None,
    }
}

fn difference(a: [&[f64]; 3], b: [&[f64]; 3], n: usize) -> Vec<f64> {
    (0..a[0].len()).map(|k| stochastic(a[0], a[1], a[2], k, n).zip(stochastic(b[0], b[1], b[2], k, n)).map_or(f64::NAN, |(s1, s2)| s1 - s2)).collect()
}
/// Stochastic of the difference of the two stochastics, per joint position; NaN until both windows are full.
pub fn stress(a: [&[f64]; 3], b: [&[f64]; 3], n: usize) -> Vec<f64> {
    let d = difference(a, b, n);
    (0..d.len()).map(|k| {
        if k + 1 < n || d[k + 1 - n..=k].iter().any(|v| v.is_nan()) { return f64::NAN; }
        stochastic(&d, &d, &d, k, n).unwrap_or(f64::NAN)
    }).collect()
}
/// The book's period and filter of the chosen pair.
struct StressSet { n: f64, filter: f64, momentum: Option<(f64, f64)> }
/// Leg 1 is a futures contract; leg 2 is a stock (`fut` = false) or a futures contract. A leg = (symbol, currency future or "").
fn stress_trade(x: &Ctx, a: (&str, &str), b: (&str, &str), fut: bool, set: StressSet, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: these pairs run only on the SPY calendar".into());
    }
    let (sym, stock) = (a.0, b.0);
    let market = |s: &str| crate::futures::MARKETS.iter().find(|m| m.sym == s).ok_or_else(|| format!("needs_data: the {s} contract is not defined"));
    let (ma, mb) = (market(sym)?, if fut { Some(market(stock)?) } else { None });
    let get = |s: &str, f: &str| x.series(&key(s, f)).ok_or_else(|| format!("needs_data: the {s} prices are not loaded in this engine (pair {sym}/{stock}); no price is filled in"));
    let raw2 = if fut { get(stock, "RAW")? } else { get(stock, "Close")? };
    let v = [get(sym, "High")?, get(sym, "Low")?, get(sym, "Close")?, get(sym, "RAW")?, get(stock, "High")?, get(stock, "Low")?, get(stock, "Close")?, raw2];
    let fx = |s: &str| if s.is_empty() { Ok(None) } else { get(s, "RAW").map(Some) };
    let (fxa, fxb) = (fx(a.1)?, fx(b.1)?);
    // US$ per point on bar i: the contract's multiplier in its own currency times that currency's future
    let money = |m: &crate::futures::Market, fx: Option<&[f64]>, i: usize| {
        let local = point(m, x.r[i].date.as_str())?;
        Some(local * fx.map_or(Some(1.), |s| Some(s[i]).filter(|v| v.is_finite() && *v > 0.))?)
    };
    let (ua, ub) = (|i: usize| money(ma, fxa, i), |i: usize| mb.map_or(Some(1.), |m| money(m, fxb, i)));
    let pick = |k: &str, d: f64| Some(num(p, k, 0.)).filter(|v| *v > 0.).unwrap_or(d);
    let n = pick("n", set.n).round().max(2.) as usize;
    // entry above `hi` (short) or below `lo` (long); a short exits at or below `out_s`, a long at or above `out_l`
    let (hi, lo, out_s, out_l) = match set.momentum {
        Some((th, ex)) => (th, -th, ex, -ex),
        None => { let (th, ex) = (num(p, "th", 95.), num(p, "ex", 50.)); (th, 100. - th, ex, ex) }
    };
    let what = if set.momentum.is_some() { "stochastic difference" } else { "stress" };
    let (q1, filter) = (num(p, "q", 10.).round().max(1.), Some(num(p, "filter", set.filter)).filter(|v| *v >= 0.).unwrap_or(set.filter));
    let mut j = spread::joint(&v);
    for f in [fxa, fxb].into_iter().flatten() { j.retain(|&i| f[i].is_finite() && f[i] > 0.); }
    j.retain(|&i| i <= to);
    let c: Vec<Vec<f64>> = v.iter().map(|s| j.iter().map(|&i| s[i]).collect()).collect();
    let st = match set.momentum {
        Some(_) => difference([&c[0], &c[1], &c[2]], [&c[4], &c[5], &c[6]], n),
        None => stress([&c[0], &c[1], &c[2]], [&c[4], &c[5], &c[6]], n),
    };
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64)> = None; // (joint index of entry, dir, stress, shares)
    let mk = |e: usize, xi: usize, dir: f64, s0: f64, q2: f64, why: String, open: bool| {
        let (Some(m1), Some(m2)) = (ua(e), ub(e)) else { return Err(format!("needs_data: no contract multiplier on {}", x.r[e].date)) };
        let legs = [Leg { qty: q1, px: v[2], base: v[3], mult: m1 }, Leg { qty: -q2, px: v[6], base: v[7], mult: m2 }];
        let (s1, s2) = if dir > 0. { ("buy", "sell") } else { ("sell", "buy") };
        let reason = format!("{s1} {q1} {sym}, {s2} {q2} {stock} at the {} close ({what} {s0:.2}); {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))
    };
    for (k, &i) in j.iter().enumerate() {
        let s = st[k];
        if s.is_nan() { continue; }
        if let Some((ke, dir, s0, q2)) = pos {
            if if dir < 0. { s <= out_s } else { s >= out_l } {
                out.push(mk(j[ke], i, dir, s0, q2, format!("exit: the {what} returned to {s:.2} at the {} close", x.r[i].date), false)?);
                pos = None;
            }
            continue;
        }
        if i < from { continue; }
        let dir = if s > hi { -1. } else if s < lo { 1. } else { continue };
        let Some((ta, tb)) = atr(&c[0], &c[1], &c[2], k, n).zip(atr(&c[4], &c[5], &c[6], k, n)) else { continue };
        if filter > 0. && !(ta / c[3][k] * 100. > filter || tb / c[7][k] * 100. > filter) { continue; }
        let (Some(m1), Some(m2)) = (ua(i), ub(i)) else { continue };
        if !(ta > 0. && tb > 0.) { continue; }
        pos = Some((k, dir, s, (q1 * ta * m1 / (tb * m2)).round().max(1.)));
    }
    if let Some((ke, dir, s0, q2)) = pos {
        out.push(mk(j[ke], j[j.len() - 1], dir, s0, q2, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}

/// Least-squares slope of `y` against 0, 1, 2 ... (up to a constant factor shared by all series of one length).
pub fn slope(y: &[f64]) -> f64 {
    let m = (y.len() as f64 - 1.) / 2.;
    y.iter().enumerate().map(|(i, v)| (i as f64 - m) * v).sum()
}
/// The `k` lowest-slope markets (bought) and the `k` highest (sold), each sorted; None with fewer than 2k ranked. Ties: list order.
pub fn ranked(s: &[Option<f64>], k: usize) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut v: Vec<(f64, usize)> = s.iter().enumerate().filter_map(|(i, s)| s.map(|s| (s, i))).collect();
    if k == 0 || v.len() < 2 * k { return None; }
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let side = |it: &[(f64, usize)]| { let mut o: Vec<usize> = it.iter().map(|x| x.1).collect(); o.sort_unstable(); o };
    Some((side(&v[..k]), side(&v[v.len() - k..])))
}
/// Daily ranking; one trade lasts as long as the two lists stay the same, and changes at that day's close.
/// (slope days, names a side, most a side, volatility filter %) of a market-neutral card.
fn neutral_defaults(id: &str) -> (f64, f64, f64, f64) {
    if id == BUILDERS { (8., 2., 2., 0.) } else if id == DOW { (15., 8., 15., 2.) } else { (4., 2., 3., 0.) }
}

fn neutral(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: this ranking runs only on the SPY calendar".into());
    }
    let fut = id == RATESMN;
    let names: Vec<&str> = if id == BUILDERS { BUILDER_SYMS.to_vec() } else if id == DOW { DOW_SYMS.to_vec() } else { MN_RATES.iter().map(|r| r.0).collect() };
    let get = |s: &str, f: &str| x.series(&key(s, f)).ok_or_else(|| format!("needs_data: the {s} prices are not loaded in this engine; no price is filled in"));
    let close = names.iter().map(|s| get(s, "Close")).collect::<Result<Vec<_>, _>>()?;
    let (dn, dk, _, df) = neutral_defaults(id);
    let n = num(p, "n", dn).round().max(2.) as usize;
    let k = num(p, "k", dk).round().max(1.) as usize;
    let filter = num(p, "filter", df);
    // each market's own traded days, so a market that lists later joins when it has n + 1 closes
    let days: Vec<Vec<usize>> = close.iter().map(|c| (0..=to).filter(|&i| c[i].is_finite()).collect()).collect();
    let base: Vec<f64> = (0..names.len()).map(|m| days[m].iter().find(|&&i| x.r[i].date.as_str() >= "2000-01-03").map_or(f64::NAN, |&i| close[m][i])).collect();
    // futures: index = 100 + price change since the base, in percent of the unadjusted price (back-adjusted levels have no ratio)
    let raw = if fut { names.iter().map(|s| get(s, "RAW")).collect::<Result<Vec<_>, _>>()? } else { close.clone() };
    let (mut high, mut low) = (vec![], vec![]);
    let (mut market, mut fx) = (vec![], vec![]);
    if fut {
        for &(s, cur) in &MN_RATES {
            high.push(get(s, "High")?);
            low.push(get(s, "Low")?);
            market.push(crate::futures::MARKETS.iter().find(|m| m.sym == s).ok_or_else(|| format!("needs_data: the {s} contract is not defined"))?);
            fx.push(if cur.is_empty() { None } else { Some(get(cur, "RAW")?) });
        }
    }
    let lists = |i: usize| {
        let s: Vec<Option<f64>> = (0..names.len()).map(|m| {
            let d = &days[m];
            let at = d.binary_search(&i).ok()?;
            if at < n { return None; }
            if filter > 0. {
                if at < 10 { return None; }
                let r: Vec<f64> = (at - 9..=at).map(|j| close[m][d[j]] / close[m][d[j - 1]] - 1.).collect();
                let mean = r.iter().sum::<f64>() / 10.;
                if (r.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / 9. * 252.).sqrt() * 100. < filter { return None; }
            }
            let win = &d[at + 1 - n..=at];
            let y: Vec<f64> = if fut {
                win.iter().map(|&j| (close[m][j] - close[m][win[0]]) / raw[m][i] * 100.).collect()
            } else {
                if !(base[m] > 0.) || x.r[win[0]].date.as_str() < "2000-01-03" { return None; }
                win.iter().map(|&j| close[m][j] / base[m] * 100.).collect()
            };
            Some(slope(&y)).filter(|v| v.is_finite())
        }).collect();
        ranked(&s, k)
    };
    let close_trade = |e: usize, xi: usize, long: &[usize], short: &[usize], open: bool| -> Result<crate::options::Pos, String> {
        let why = if open { "still open at the last bar (marked at its close)" } else { "exit: the ranking changed at this close" };
        let list = |v: &[usize]| v.iter().map(|&m| names[m]).collect::<Vec<_>>().join(" ");
        let reason = format!("buy {}, sell {} at the {} close; {why}", list(long), list(short), x.r[e].date);
        let pos = if fut {
            // contracts so that every market carries the same average true range in US dollars
            let mut legs = vec![];
            for (&m, sign) in long.iter().map(|m| (m, 1.)).chain(short.iter().map(|m| (m, -1.))) {
                let d = &days[m];
                let at = d.binary_search(&e).map_err(|_| "calculation_unavailable: a leg without a bar at entry".to_string())?;
                let pick = |v: &[f64]| d[at.saturating_sub(n + 1)..=at].iter().map(|&j| v[j]).collect::<Vec<_>>();
                let (h, l, c) = (pick(high[m]), pick(low[m]), pick(close[m]));
                let range = atr(&h, &l, &c, c.len() - 1, n).filter(|v| *v > 0.).ok_or_else(|| format!("calculation_unavailable: no true range for {}", names[m]))?;
                let usd = point(market[m], x.r[e].date.as_str())
                    .and_then(|v| Some(v * fx[m].map_or(Some(1.), |s| Some(s[e]).filter(|v| v.is_finite() && *v > 0.))?))
                    .ok_or_else(|| format!("needs_data: no US$ value of a {} point on {}", names[m], x.r[e].date))?;
                legs.push(Leg { qty: sign * 1000. / (range * usd), px: close[m], base: raw[m], mult: usd });
            }
            spread::position(&legs, 1., e, xi, reason, open)
        } else {
            let legs: Vec<(&[f64], f64)> = long.iter().map(|&m| (close[m], 1.)).chain(short.iter().map(|&m| (close[m], -1.))).collect();
            spread::rebalanced(&legs, 1., e, xi, reason, open)
        };
        pos.ok_or_else(|| format!("calculation_unavailable: a leg has no price on {} or {}", x.r[e].date, x.r[xi].date))
    };
    let mut out = Vec::new();
    let mut held: Option<(usize, Vec<usize>, Vec<usize>)> = None;
    for i in from..=to {
        // a day without a full ranking, or without a price for a held leg, leaves the position as it is
        let Some((long, short)) = lists(i) else { continue };
        if let Some((e, l, s)) = &held {
            if *l == long && *s == short { continue; }
            if l.iter().chain(s).any(|&m| !close[m][i].is_finite()) { continue; }
            out.push(close_trade(*e, i, l, s, false)?);
        }
        held = Some((i, long, short));
    }
    if let Some((e, l, s)) = held {
        let last = (e..=to).rev().find(|&i| l.iter().chain(&s).all(|&m| close[m][i].is_finite())).unwrap_or(e);
        out.push(close_trade(e, last, &l, &s, true)?);
    }
    Ok(out)
}

/// Stop-and-reverse on the direction of the n-bar average of `ratio`: the average rises when the newest value is above the
/// one that leaves the window. (entry, exit, dir, still open) in positions of `ratio`; entries only at or after `lo`.
pub fn turns(ratio: &[f64], n: usize, lo: usize) -> Vec<(usize, usize, f64, bool)> {
    let mut out = Vec::new();
    let (mut pos, mut trend): (Option<(usize, f64)>, f64) = (None, 0.);
    for k in n..ratio.len() {
        let t = if ratio[k] > ratio[k - n] { 1. } else if ratio[k] < ratio[k - n] { -1. } else { continue };
        if t == trend { continue; }
        let first = trend == 0.;
        trend = t;
        if let Some((e, d)) = pos.take() { out.push((e, k, d, false)); }
        if !first && k >= lo { pos = Some((k, t)); }
    }
    if let Some((e, d)) = pos { out.push((e, ratio.len() - 1, d, true)); }
    out
}
/// Shared body of the two ratio cards: `v` = [high, low, close, price for the ratio] of each leg, `usd` = money per point.
fn ratio_trade(x: &Ctx, v: [[&[f64]; 4]; 2], name: [&str; 2], usd: &dyn Fn(usize, usize) -> Option<f64>, from: usize, to: usize, p: &Params, dn: f64, dq: f64) -> Result<Vec<crate::options::Pos>, String> {
    let (n, na, q1) = (num(p, "n", dn).round().max(2.) as usize, num(p, "atr", 120.).round().max(2.) as usize, num(p, "q", dq).round().max(1.));
    let mut j = spread::joint(&[v[0][0], v[0][1], v[0][2], v[0][3], v[1][0], v[1][1], v[1][2], v[1][3]]);
    j.retain(|&i| i <= to);
    let col = |s: &[f64]| j.iter().map(|&i| s[i]).collect::<Vec<f64>>();
    let ratio: Vec<f64> = j.iter().map(|&i| v[0][3][i] / v[1][3][i]).collect();
    let a: Vec<[Vec<f64>; 3]> = v.iter().map(|l| [col(l[0]), col(l[1]), col(l[2])]).collect();
    let lo = j.partition_point(|&i| i < from).max(na);
    let mut out = Vec::new();
    for (ke, kx, dir, open) in turns(&ratio, n, lo) {
        let (e, xi) = (j[ke], j[kx]);
        let Some((t1, t2)) = atr(&a[0][0], &a[0][1], &a[0][2], ke, na).zip(atr(&a[1][0], &a[1][1], &a[1][2], ke, na)) else { continue };
        let (Some(u1), Some(u2)) = (usd(0, e), usd(1, e)) else { return Err(format!("needs_data: no contract multiplier on {}", x.r[e].date)) };
        if !(t1 * u1 > 0. && t2 * u2 > 0.) { continue; }
        let q2 = (q1 * t1 * u1 / (t2 * u2)).round().max(1.);
        let legs = [Leg { qty: q1, px: v[0][2], base: v[0][3], mult: u1 }, Leg { qty: -q2, px: v[1][2], base: v[1][3], mult: u2 }];
        let (s1, s2) = if dir > 0. { ("buy", "sell") } else { ("sell", "buy") };
        let end = if open { "still open at the last bar (marked at its close)" } else { "exit: the average turned" };
        let reason = format!("{s1} {q1} {}, {s2} {q2} {} at the {} close (the {n}-day average of the ratio turned {}); {end}", name[0], name[1], x.r[e].date, if dir > 0. { "up" } else { "down" });
        out.push(spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))?);
    }
    Ok(out)
}
fn ratio_stocks(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the Dell / HP ratio holds two actual stocks and runs only on the SPY calendar".into());
    }
    let (a, b) = (DELL.0, DELL.2);
    let get = |s: &str, f: &str| x.series(&key(s, f)).ok_or_else(|| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {a}/{b}); no price is filled in"));
    let leg = |s: &str| -> Result<[&[f64]; 4], String> { let c = get(s, "Close")?; Ok([get(s, "High")?, get(s, "Low")?, c, c]) };
    ratio_trade(x, [leg(a)?, leg(b)?], [a, b], &|_, _| Some(1.), from, to, p, 200., 100.)
}
fn ratio_metals(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == "&PL")
        .ok_or("not_testable: this pair runs only in the Norgate &PL context, with &GC as the second leg")?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == "&GC").ok_or("needs_data: the &GC contract is not defined")?;
    let miss = || "needs_data: the &GC leg (high, low, close and unadjusted close) or the &PL unadjusted close is not loaded".to_string();
    let g = |s: &str| x.series(s).ok_or_else(miss);
    let v = [[&x.h[..], &x.l[..], &x.c[..], g("RAW.Close")?], [g("&GC.High")?, g("&GC.Low")?, g("&GC.Close")?, g("&GC.RAW.Close")?]];
    let usd = |leg: usize, i: usize| crate::futures::usd_per_point(if leg == 0 { ma } else { mb }, &x.r[i].date);
    ratio_trade(x, v, ["&PL", "&GC"], &usd, from, to, p, 60., 10.)
}

fn trade(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the stock pairs hold two actual stocks and run only on the SPY calendar".into());
    }
    let ix = pair_index(p);
    let (a, _, b, _) = PAIRS[ix];
    let get = |s: &str, f: &str| x.series(&key(s, f)).ok_or_else(|| format!("needs_data: the {s} stock prices are not loaded in this engine (pair {a}/{b}); no price is filled in"));
    let (h1, l1, c1, h2, l2, c2) = (get(a, "High")?, get(a, "Low")?, get(a, "Close")?, get(b, "High")?, get(b, "Low")?, get(b, "Close")?);
    let (bn, bth) = if ix < AIRLINES { (7., 50.) } else { (4., 40.) };
    let pick = |k: &str, d: f64| Some(num(p, k, 0.)).filter(|v| *v > 0.).unwrap_or(d);
    let (n, th, ex, q1) = (pick("n", bn).round().max(2.) as usize, pick("th", bth), num(p, "ex", 0.), num(p, "q", 100.).round().max(1.));
    let j = spread::joint(&[h1, l1, c1, h2, l2, c2]);
    let col = |v: &[f64]| j.iter().map(|&i| v[i]).collect::<Vec<f64>>();
    let (jh1, jl1, jc1, jh2, jl2, jc2) = (col(h1), col(l1), col(c1), col(h2), col(l2), col(c2));
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64, f64)> = None; // (joint index of entry, dir, stochastic difference, shares of stock 2)
    let mk = |e: usize, xi: usize, dir: f64, d0: f64, q2: f64, why: String, open: bool| {
        let legs = [Leg { qty: q1, px: c1, base: c1, mult: 1. }, Leg { qty: -q2, px: c2, base: c2, mult: 1. }];
        let side = if dir > 0. { format!("long the spread: buy {q1} {a}, sell {q2} {b}") } else { format!("short the spread: sell {q1} {a}, buy {q2} {b}") };
        let reason = format!("{side} at the {} close (stochastic difference {a} - {b} = {d0:.2}, {n}-day); {why}", x.r[e].date);
        spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {}", x.r[e].date))
    };
    for (k, &i) in j.iter().enumerate() {
        if i > to { break; }
        let Some(d) = stochastic(&jh1, &jl1, &jc1, k, n).zip(stochastic(&jh2, &jl2, &jc2, k, n)).map(|(s1, s2)| s1 - s2) else { continue };
        if let Some((ke, dir, d0, q2)) = pos {
            if if dir < 0. { d <= ex } else { d >= -ex } {
                out.push(mk(j[ke], i, dir, d0, q2, format!("exit: the difference returned to {d:.2} at the {} close", x.r[i].date), false)?);
                pos = None;
            }
            continue;
        }
        if i < from { continue; }
        let dir = if d > th { -1. } else if d < -th { 1. } else { continue };
        let Some((ta, tb)) = atr(&jh1, &jl1, &jc1, k, n).zip(atr(&jh2, &jl2, &jc2, k, n)) else { continue };
        if !(ta > 0. && tb > 0.) { continue; }
        pos = Some((k, dir, d, (q1 * ta / tb).round().max(1.)));
    }
    if let Some((ke, dir, d0, q2)) = pos {
        let xi = j[..j.partition_point(|&i| i <= to)].last().copied().unwrap_or(j[ke]);
        out.push(mk(j[ke], xi, dir, d0, q2, "still open at the last bar (marked at its close)".into(), true)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_average_turning_reverses_the_position() {
        // 3-bar average: flat start, rises at k=4 (first direction, not a turn), falls at k=6, rises at k=9
        let r = [1., 1., 1., 1., 2., 2., 0.5, 0.5, 0.5, 3., 3.];
        assert_eq!(turns(&r, 3, 0), vec![(6, 9, -1., false), (9, 10, 1., true)]);
        assert_eq!(turns(&r, 3, 7), vec![(9, 10, 1., true)]);
    }
    #[test]
    fn the_ranking_buys_the_falling_and_sells_the_rising() {
        assert!(slope(&[1., 2., 3.]) > 0. && slope(&[3., 2., 1.]) < 0. && slope(&[2., 2., 2.]) == 0.);
        let s = [Some(3.), None, Some(-1.), Some(0.), Some(5.)];
        assert_eq!(ranked(&s, 2), Some((vec![2, 3], vec![0, 4])));
        assert_eq!(ranked(&s, 3), None);
    }
    #[test]
    fn the_futures_pairs_are_21_index_then_10_rate() {
        assert_eq!(future_pair(0), (INDEX[0], INDEX[1]));
        assert_eq!(future_pair(INDEX_PAIRS - 1), (INDEX[5], INDEX[6]));
        assert_eq!(future_pair(INDEX_PAIRS), (RATES[0], RATES[1]));
        assert_eq!(future_pair(30), (RATES[3], RATES[4]));
        assert_eq!(future_pair(32), INFLATION[1]);
    }
    #[test]
    fn stress_is_the_stochastic_of_the_stochastic_difference() {
        // 2-day: leg a closes at its high then its low, leg b the reverse: difference 100 then -100, so the indicator ends at 0
        let (h, l) = ([2., 2., 2.], [1., 1., 1.]);
        let s = stress([&h, &l, &[2., 2., 1.]], [&h, &l, &[1., 1., 2.]], 2);
        assert!(s[0].is_nan() && s[1].is_nan() && s[2] == 0., "{s:?}");
    }
    #[test]
    fn sells_the_stronger_stock_sizes_by_atr_and_exits_at_zero() {
        let r: Vec<Row> = (0..12).map(|i| Row { ticker: "SPY".into(), date: format!("2001-01-{:02}", i + 1), open: 100., high: 100., low: 100., close: 100., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // stock 1 rallies on bar 8 while stock 2 falls; both ranges are 2 and 4; bar 9 brings them back level
        for (s, rng, move8) in [("LEN", 1., 2.), ("PHM", 2., -2.)] {
            let c: Vec<f64> = (0..12).map(|i| if i == 8 { 50. + move8 * rng } else { 50. }).collect();
            x.extra.insert(key(s, "High"), c.iter().map(|v| v + rng).collect());
            x.extra.insert(key(s, "Low"), c.iter().map(|v| v - rng).collect());
            x.extra.insert(key(s, "Close"), c);
        }
        let prm = Params::from([("pair".to_string(), 3.)]);
        let pos = trade(&x, 0, 9, &prm).unwrap();
        assert_eq!((pos.len(), pos[0].entry_i, pos[0].dir, pos[0].exit_i, pos[0].open), (1, 8, -1., 9, false));
        // ATR over the 4 days ending bar 8: stock 1 (2+2+2+3)/4, stock 2 (4+4+4+6)/4: half as many shares
        assert!(pos[0].reason.contains("sell 100 LEN, buy 50 PHM"), "{}", pos[0].reason);
    }
}

#[cfg(test)]
mod key_tests {
    #[test]
    fn stock_series_keys_are_not_shared_with_the_other_pair_modules() {
        assert_ne!(super::key("LEN", "Close"), crate::books::pliuqt::pair_key("LEN"));
    }
}
