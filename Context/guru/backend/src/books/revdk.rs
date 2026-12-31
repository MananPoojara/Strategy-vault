//! Stephane Reverre, "The Complete Arbitrage Deskbook" (2001; book id `revdk`; catalogue row D012512; scanned, read as page images), Chapter 10 opening and closing gaps
//! (printed p.487-490, Tables 10-7 and 10-8): before each open place a buy limit order 2.5 percent below and a sell limit order 2.5 percent above the previous close,
//! at most one executes, close the position the same day at the close. Lane K6 (16 Dec 2026). Reference authors/conv-1214/K6/revdk_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "revdk";
const ID: &str = "revdk_gap_fade";
const CC: &str = "revdk_close_fade";
const CC_NOTE: &str = "[Printed rule, 2 counted unstated choices (R4 #339); unverified] Printed (pp.493-497): the gap fade on the close-to-close return with the same 2.5% threshold, one share of each of the 30 Dow stocks, positions held overnight (Figure 10-15 Total Overnight Exposure). Counted choices: (1) a close more than 2.5% below (above) the previous close is bought (sold) at that close; (2) the position is closed at the next day's close. Table 10-9 against Norgate closes, January 1998 to December 1999, all 30 names (money after later splits): 11 agree on both position counts and both dollar profits (HWP, CAT, XOM, IBM, HD, MCD, T, UTX, DD, GE, EK); the other 19 differ by up to 2 positions and up to 4.4 dollars on a side, including J.P. Morgan (73 long / 71 short against 72 / 71), so the card is unverified. The book's total of +32.71 on 3,395 positions is not recomputed. No signal is taken on a distribution day and none that would be held into one, because the drop is shares or a special cash payment handed out, not a price fall: Altria (30 March 2007 and 31 March 2008), Hewlett-Packard (2000, 2015), United Technologies (2020), General Motors (Delphi 1999), American Express (1994, 2005), Microsoft (2004 special dividend), Verizon (2006, 2010), Merck (2003), Honeywell (2018), DowDuPont (April and June 2019), DuPont (2015), Kraft/Mondelez (2012), old AT&T (1996, 2001, 2002), Alcoa/Arconic (2016), Eastman Kodak (1994), Citigroup (2002), Marathon Oil (2011), Sears (Dean Witter 1993, Allstate 1995), Inco (1988 special dividend), DuPont (General Motors shares 1962, 1963, 1964; the 1963 and 1964 ex-days are read from the price file), AT&T (the 1984 break-up), Union Carbide (1986 distribution, Praxair 1992), Quantum Chemical (1989 special dividend), Fortune Brands (Gallaher 1997, Home & Security 2011), Howmet/Arconic (2020), United Aircraft (Chance Vought separation 1954), Johns Manville (1996 special dividend; the ex-day is read from the price file). Cause not identified and therefore still traded: the past Dow file GRH-198604 on 28 May 1952, 13 March 1959 and 17 June 1980. Other large falls stay in; distributions that moved the price 10% or less have not been screened, and nothing is screened on S&P 500 stocks outside the Dow lists, where the card can also be run. The book's Dow 30 of 1998-99 is not held as dated membership: each US stock runs on its own.";
/// Ch.10 Royal Dutch / Shell ratio pair (printed pp.474-480), R4 #729. Runs on the two-leg spread account on the SPY calendar.
/// Data: extra_data/us/RDSH.csv (scripts/reverre_rdsh.py). Reference authors/code-1123/k4rdsh/ref.py.
pub const PAIR: &str = "revdk_rdsc_pair";
const RD: &str = "RDSH.RD";
const SC: &str = "RDSH.SC";
pub const DOW: &str = "revdk_dow_pairs";
/// Table 10-6 p.485, numerator first (IBM over HWP as Fig 10-5 plots it); HWP, UTX, XON and CHV are today's HPQ, RTX, XOM and CVX.
const DOW_PAIRS: [(&str, &str); 5] = [("MO", "IBM"), ("IBM", "HPQ"), ("RTX", "DIS"), ("MO", "GT"), ("XOM", "CVX")];
const DOW_FROM: &str = "1999-12-01"; // the pairs were picked on Aug-Nov 1999 correlations: trading earlier would look ahead
/// One-day falls over 10% that are distributions (ex-date; Kraft, Philip Morris Int., Agilent, HP Enterprise, Carrier + Otis). No value is held, so nothing is adjusted.
const SPUN: [(&str, &str); 5] = [("MO", "2007-04-02"), ("MO", "2008-03-31"), ("HPQ", "2000-06-05"), ("HPQ", "2015-11-02"), ("RTX", "2020-04-03")];
fn dow_key(sym: &str) -> String { format!("DOWP.{sym}") }
pub fn dow_series(cat: &crate::baskets::Catalogue) -> Vec<((String, String), std::collections::BTreeMap<String, f64>)> {
    let mut out = Vec::new();
    for sym in ["MO", "IBM", "HPQ", "RTX", "DIS", "GT", "XOM", "CVX"] {
        let key = format!("basket:us_sp500_past:{sym}");
        if !cat.contains(&key) { continue; }
        match cat.adjusted_rows(&key) {
            Ok(rows) => out.push((("SPY".to_string(), dow_key(sym)), rows.into_iter().map(|r| (r.date, r.close)).collect())),
            Err(e) => eprintln!("warning: revdk stock {key} not loaded: {e}"),
        }
    }
    out
}

const DOW_NOTE: &str = "[Declared adaptation + 4 counted unstated choices (R4 #339); unverified; trading costs decide the result] The book picked these five pairs with data from later than the days it trades them (correlations of August-November 1999, trades from December 1997). Printed (pp.481-486): the five most correlated pairs of Dow stocks of August-November 1999 (MO/IBM 0.95, HWP/IBM 0.93, UTX/DIS 0.92, MO/GT 0.91, XON/CHV 0.90), each traded as the Royal Dutch / Shell pair: 30-day ratio average, gap D = A - MA30(A/B) x B, z beyond 1.5 on a 30-day window, hedge fixed at MA30, closed at the next close. Adaptation: the book trades December 1997 to November 1999, before and while the pairs were picked (its footnote 20 calls this slightly inconsistent); here they are traded only from 1 December 1999, so Table 10-6 is not a check of this run. Unstated (counted): (1) which stock of a pair is the numerator (as listed, IBM over HWP as Fig 10-5 plots it); (2) a fifth of the account on each pair (the book adds dollar profits); (3) signals on consecutive days each open a position; (4) no position in a pair from the eve of a spin-off of a member until 59 sessions after it (no distribution value is held, so none is invented): Kraft 2 April 2007 and Philip Morris International 31 March 2008 (MO pairs), Agilent 5 June 2000 and HP Enterprise 2 November 2015 (IBM/HPQ), Carrier and Otis 3 April 2020 (UTX/DIS). These are the one-day falls over 10% of a member that are distributions. Data: Norgate closes of the S&P 500 past-member files (price only, end September 2020): HPQ = HWP, RTX = UTX, XOM = XON (Exxon Mobil), CVX = CHV; split adjustments scale a series and leave z and the returns unchanged (spin-offs are not adjusted, see above). Name check, our own measurement on our closes of the August-November 1999 price correlation: 0.94, 0.87, 0.74, 0.92, 0.87 against the printed 0.95, 0.93, 0.92, 0.91, 0.90. On the book's own window our data do not reproduce Table 10-6. Costs: at 10 basis points per side on each leg the December 1999 to September 2020 account goes from +13% to -93% (6,912 one-day trades), and short borrow is not charged.";

const PAIR_NOTE: &str = "[Printed rule on the book's two ADRs; 1 counted unstated choice (R4 #339); unverified: the two-year totals are not reproduced] Printed (pp.474-480): ratio = Shell close / Royal Dutch close; D = SC - MA30(ratio) x RD; z = (D - MA30(D)) / 30-day standard deviation of D; z above +1.5 sells 1 SC and buys MA30(ratio) shares of RD at the close, z below -1.5 the opposite; closed at the next day's close. The averages include the signal day and the deviation is the sample one: both follow from Table 10-4, whose six printed rows (17 to 24 July 1998) are reproduced to 4 decimals, and the worked trade of 17 July 1998 (profit 0.1344 per SC share) is reproduced. NOT reproduced: the printed totals for June 1998 to June 2000 (118 positions, $20.57, long $8.74, short $11.83, 69.5% winners, best 2.6%, worst -2%); this card gives 121 positions, $18.84, long $9.43, short $9.41, 68.6%, best 2.53%, worst -2.05% on those dates (best and worst here are the profit over the Shell price, as in the book; the trade table divides by both legs, so its best is 1.27%) (from 1 July 1998: long $8.74 exactly, short $9.41). Data: Royal Dutch = Norgate RDS.A, Shell = Norgate RDS.B x 0.862, equal to every printed price; the file runs 1957 to 19 July 2005 (the unification), so the card also shows years outside the book's test. The RD quantity is the ratio rounded to 4 decimals, as the book trades it (0.7698). Unstated choice: (1) signals on consecutive days each open a position (the earlier one closes at the same close). A date on which SPY, RD or SC has no close gives no signal and no fill (SPY is the calendar from 1993). Costs: the figures above are before costs; at 10 basis points per side on each leg the June 1998 to June 2000 result is about zero (-0.7% against +26.5%), and short borrow is not charged.";

const NOTE: &str = "[Declared adaptation (R4 #340/#364) + 2 counted unstated choices (#339/#400)] The book runs the rule on the 30 Dow Jones stocks (Dec 1997 to Dec 1999, one share each); here the US Dow 30 basket is the stock route (the dated 1997-99 membership is not held, today's constituents are used) and the NSE index series are a declared adaptation (one fixed unit, no costs, NIFTY 50 from the real-open date 2011-01-01, before it the daily open is the previous close), so the printed counts are not comparable. The limits are orders placed before the open and fill at the open (the book: 74.94 against a 74.80 limit): an open at or below the buy limit buys at the open, an open at or above the sell limit sells at the open, otherwise no trade. Counted choices: (1) the position is closed at the same day close (the book: no overnight risk); (2) the 2.5 percent distance is the printed middle value (1 and 2 percent are shown too), parameter pct. Labelled option intraday = 1: a limit touched later in the day also fills at its level (the nearer limit when both are touched); this is not the book rule."; // see gate row

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: PAIR, name: "Reverre: Royal Dutch / Shell ratio pair, z-score of the price gap beyond 1.5, out at the next close", group: "The Complete Arbitrage Deskbook", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: PAIR_NOTE, claim: None, rules: &[
        "F|D = SC - MA30(SC/RD) x RD; z = (D - MA30(D)) / sigma30(D) (p.476)",
        "E|z above 1.5: \"we sell SC and buy RD\" at the close, hedged with a fixed quantity of MA30(ratio) RD shares; the opposite below -1.5 (pp.477-478)",
        "X|\"we close the position regardless of its profitability the next day at the close\" (p.478)",
    ] }, StrategyDef { id: DOW, name: "Reverre: five Dow stock pairs picked in late 1999, traded from December 1999 by the Royal Dutch / Shell rule", group: "The Complete Arbitrage Deskbook", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: DOW_NOTE, claim: None, rules: &[
        "E|\"we decide to trade systematically the five first pairs ... the same way we traded SC/RD ... threshold at 1.5 standard deviations\" (p.481)",
        "X|closed at the next day's close (p.478)",
    ] }, StrategyDef { id: CC, name: "Reverre: fade a 2.5% close-to-close move, out at the next close", group: "The Complete Arbitrage Deskbook", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: CC_NOTE, claim: None, rules: &[
        "E|\"we trade the close-to-close return as opposed to the close-to-open return ... we consider still a 2.5 percent threshold\" (p.493): buy at the close after a fall of more than 2.5%, sell after a rise of more than 2.5%",
        "X|closed at the next day's close (overnight exposure, Figure 10-15)",
    ] }, StrategyDef { id: ID, name: "Reverre: fade a 2.5% gap from the previous close, close the same day", group: "The Complete Arbitrage Deskbook", dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
        "E|\"place a buy limit order 2.5 percent below and a sell limit order 2.5 percent above the previous close\" (p.487-490, Tables 10-7 and 10-8): filled at the open when the open is beyond the limit; at most one executes",
        "X|the position is closed the same day at the close (no overnight risk)",
    ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if id == PAIR { return Some(("revdk_pairs", "Ratio-gap pair trading", "Royal Dutch / Shell, z-score of the price gap, one-day hold")); } if id == DOW { return Some(("revdk_pairs", "Ratio-gap pair trading", "five Dow pairs picked in 1999")); } if id == CC { return Some(("revdk_cc", "Close-to-close fade", "2.5% move, one day")); } (id == ID).then_some(("revdk", "Gap fade", "Limit orders 2.5% from the previous close, out at the close")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if is_pair(id) { return Some(vec![p("z", "Entry threshold, standard deviations (printed 1.5; Fig 10-4 shows 0.25 to 3)", 1.5, 0.25, 3., 0.25), p("lb", "Days of the ratio average, the gap average and its deviation (printed 30)", 30., 5., 100., 5.)]); }
    if id == CC { return Some(vec![p("pct", "Close-to-close move that is faded, % (printed 2.5; Fig 10-14 shows 0.5 to 12)", 2.5, 0.5, 12., 0.5)]); }
    if id != ID { return None; }
    Some(vec![p("pct", "Distance of the limits from the previous close, % (printed 2.5; also 1 and 2)", 2.5, 0.5, 10., 0.1), p("intraday", "0 = the limits fill at the open only (the book); 1 = a limit touched later in the day also fills at its level (labelled option)", 0., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != CC) || from >= to || to >= x.r.len() { return None; }
    let k = p.get("pct").copied().unwrap_or(2.5) / 100.;
    if id == CC {
        let name = x.r[0].ticker.rsplit(':').next().unwrap_or_default();
        let dist: Vec<bool> = x.r.iter().map(|r| DIST.contains(&(name, r.date.as_str()))).collect();
        return Some(close_fade(&x.c, from.max(1), to, k, &dist));
    }
    let intraday = p.get("intraday").copied().unwrap_or(0.) >= 0.5; // labelled option: a limit touched later in the day also fills, at its level
    let cut = x.r.first().and_then(|r| match r.ticker.as_str() { "NIFTY 50" => Some("2011-01-01"), "NIFTYMIDCAP100" => Some("2013-04-01"), _ => None });
    let mut out = Vec::new();
    for t in from.max(1)..=to {
        if cut.is_some_and(|d| x.r[t].date.as_str() < d) { continue; } // before the real-open date the daily open is the previous close (R4 #373)
        let pc = x.c[t - 1];
        let (buy, sell) = (pc * (1. - k), pc * (1. + k));
        let (lo_hit, hi_hit) = if intraday { (x.l[t] <= buy, x.h[t] >= sell) } else { (x.o[t] <= buy, x.o[t] >= sell) }; // default: the book's limits fill at the open only
        let dir = match (lo_hit, hi_hit) {
            (false, false) => continue,
            (true, false) => 1.,
            (false, true) => -1.,
            (true, true) => if x.o[t] <= buy { 1. } else if x.o[t] >= sell { -1. } else if (x.o[t] - buy).abs() <= (sell - x.o[t]).abs() { 1. } else { -1. },
        };
        let fill = if dir > 0. { x.o[t].min(buy) } else { x.o[t].max(sell) };
        let mut tr = crate::books::lg3k::tr(dir, t, fill, t, x.c[t], "closed at the same day's close", "limit", false);
        tr.signal_i = t;
        out.push(tr);
    }
    Some(out)
}

/// Distribution days of Dow names: the drop is shares handed out, not a price fall (R4 #751.3). Each confirmed from the company or a filing.
const DIST: [(&str, &str); 39] = [("MO","2007-04-02"), ("MO","2008-03-31"), ("HPQ","2000-06-05"), ("HPQ","2015-11-02"), ("RTX","2020-04-03"), ("MTLQQ-201103","1999-05-28"), ("AXP","1994-05-31"), ("AXP","2005-10-03"), ("MSFT","2004-11-15"), ("VZ","2006-11-20"), ("VZ","2010-07-02"), ("MRK","2003-08-20"), ("HON","2018-10-29"), ("DD","2019-04-02"), ("DD","2019-06-03"), ("DD-201708","2015-07-01"), ("MDLZ","2012-10-02"), ("T-200511","1996-10-01"), ("T-200511","2001-07-09"), ("T-200511","2002-11-19"), ("HWM","2016-11-01"), ("EKDKQ-201309","1994-01-04"), ("C","2002-08-21"), ("MRO","2011-07-01"), ("S-200503","1993-07-13"), ("S-200503","1995-07-13"), ("INCLF-200701","1988-12-16"), ("DD-201708","1962-06-05"), ("DD-201708","1963-11-21"), ("DD-201708","1964-11-19"), ("T-200511","1984-02-16"), ("UK-200102","1986-03-04"), ("UK-200102","1992-07-06"), ("CUE-199309","1989-01-11"), ("BEAM-201404","1997-06-02"), ("BEAM-201404","2011-10-04"), ("HWM","2020-04-01"), ("RTX","1954-07-01"), ("JM-200102","1996-04-15")];

fn close_fade(c: &[f64], from: usize, to: usize, k: f64, dist: &[bool]) -> Vec<Trade> {
    (from..=to).filter_map(|t| {
        if dist[t] || dist.get(t + 1) == Some(&true) { return None; } // no signal on a distribution day, no position held into one
        let r = c[t] / c[t - 1] - 1.;
        if !(r.abs() > k) { return None; }
        let open = t == to;
        let xi = if open { t } else { t + 1 };
        let mut tr = crate::books::lg3k::tr(if r < 0. { 1. } else { -1. }, t, c[t], xi, c[xi], if open { "still open at the last bar" } else { "closed at the next day's close" }, "close", open);
        tr.signal_i = t;
        Some(tr)
    }).collect()
}

/// Share of the account on each position: a fifth per Dow pair, the whole account otherwise.
pub fn fraction(id: &str) -> f64 { if id == DOW { 1. / DOW_PAIRS.len() as f64 } else { 1. } }
pub fn is_pair(id: &str) -> bool { id == PAIR || id == DOW }
pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> { match id { PAIR => Some(pair(x, from, to, p)), DOW => Some(dow(x, from, to, p)), _ => None } }

fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the Royal Dutch / Shell pair holds two actual stocks and runs only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the two stocks)".into());
    }
    let miss = || "needs_data: the Royal Dutch and Shell prices (extra_data/us/RDSH.csv) are not loaded in this engine; no price is filled in".to_string();
    let (rd, sc) = (x.series(RD).ok_or_else(miss)?, x.series(SC).ok_or_else(miss)?);
    ratio_pair(x, from, to, p, (sc, "Shell"), (rd, "Royal Dutch"), true, "", &[])
}

fn dow(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPY") {
        return Err("not_testable: the Dow pairs hold actual stocks and run only on the SPY calendar (SPY is the calendar and the benchmark, the trades are the stocks)".into());
    }
    let get = |s: &str| x.series(&dow_key(s)).ok_or_else(|| format!("needs_data: the {s} stock prices are not loaded in this engine; no price is filled in"));
    let mut out = Vec::new();
    for (a, b) in DOW_PAIRS {
        let ex: Vec<&str> = SPUN.iter().filter(|(t, _)| *t == a || *t == b).map(|(_, d)| *d).collect();
        out.extend(ratio_pair(x, from, to, p, (get(a)?, a), (get(b)?, b), false, DOW_FROM, &ex)?);
    }
    Ok(out)
}

/// The book's pair rule: one share of `sc` against MA(sc/rd) shares of `rd`, signals from date `first`.
fn ratio_pair(x: &Ctx, from: usize, to: usize, p: &Params, (sc, na): (&[f64], &str), (rd, nb): (&[f64], &str), printed: bool, first: &str, ex_dates: &[&str]) -> Result<Vec<crate::options::Pos>, String> {
    let lb = p.get("lb").copied().unwrap_or(30.).round().max(2.) as usize;
    let thr = p.get("z").copied().unwrap_or(1.5);
    let j = crate::spread::joint(&[rd, sc, &x.c]);
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let ratio: Vec<f64> = j.iter().map(|&i| sc[i] / rd[i]).collect();
    let ma: Vec<f64> = (0..j.len()).map(|k| if k + 1 < lb { f64::NAN } else { mean(&ratio[k + 1 - lb..=k]) }).collect();
    let gap: Vec<f64> = (0..j.len()).map(|k| sc[j[k]] - ma[k] * rd[j[k]]).collect();
    let ex: Vec<usize> = ex_dates.iter().map(|d| j.partition_point(|&i| x.r[i].date.as_str() < *d)).collect();
    let mut out = Vec::new();
    for k in 2 * (lb - 1)..j.len() {
        if ex.iter().any(|&q| k + 1 >= q && k < q + 2 * lb) { continue; } // no position from the eve of a distribution until the averages are clean (2 x lb - 1 sessions)
        let e = j[k];
        if e > to { break; }
        if e < from || x.r[e].date.as_str() < first { continue; }
        let w = &gap[k + 1 - lb..=k];
        let m = mean(w);
        let sd = (w.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (lb - 1) as f64).sqrt();
        let z = (gap[k] - m) / sd;
        if !(z.abs() > thr) { continue; }
        let dir = if z > 0. { -1. } else { 1. }; // long = long Shell, short Royal Dutch
        let (xi, open) = match j.get(k + 1) { Some(&n) if n <= to => (n, false), _ => (e, true) };
        let hedge = if printed { (ma[k] * 1e4).round() / 1e4 } else { ma[k] }; // the book trades the Shell ratio as printed, 4 decimals (p.478: 0.7698)
        let legs = [crate::spread::Leg { qty: 1., px: sc, base: sc, mult: 1. }, crate::spread::Leg { qty: -hedge, px: rd, base: rd, mult: 1. }];
        let side = if dir > 0. { format!("bought 1 {na}, sold") } else { format!("sold 1 {na}, bought") };
        let reason = format!("{side} {:.4} {nb} at the {} close ({na} {:.4}, {nb} {:.4}, z {z:.4}); {}", hedge, x.r[e].date, sc[e], rd[e], if open { "still open at the last bar" } else { "closed at the next day's close" });
        out.push(crate::spread::position(&legs, dir, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive exposure on {}", x.r[e].date))?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_fills_at_the_open_and_intraday_touch_at_the_level() {
        let mut r = super::super::sctraub::tests::bars(5);
        for b in r.iter_mut() { b.open = 100.; b.high = 100.; b.low = 100.; b.close = 100.; }
        r[1].open = 96.0; r[1].low = 95.0; r[1].high = 97.0; r[1].close = 96.5; // opens 4% below: buys at the open
        r[2].open = 96.5; r[2].low = 93.0; r[2].high = 97.0; r[2].close = 96.5; for b in r.iter_mut().skip(3) { b.open = 96.5; b.high = 96.5; b.low = 96.5; b.close = 96.5; } // opens flat on the previous close 96.5, touches the buy limit 96.5 * 0.975 later
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 4, &Params::new()).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].px, t[0].exit_px, t[0].dir), (96.0, 96.5, 1.));
        let mut p = Params::new(); p.insert("intraday".into(), 1.);
        let t = run(ID, &x, 0, 4, &p).unwrap();
        assert_eq!(t.len(), 2);
        assert!((t[1].legs[0].px - 96.5 * 0.975).abs() < 1e-9 && t[1].exit_px == 96.5);
    }
    #[test]
    fn pair_sells_the_dear_shell_and_closes_next_day() {
        let n = 80;
        let mut r = super::super::sctraub::tests::bars(n);
        for b in r.iter_mut() { b.ticker = "SPY".into(); }
        let rd: Vec<f64> = vec![50.; n];
        let mut sc: Vec<f64> = (0..n).map(|i| 40. + 0.01 * (i % 2) as f64).collect();
        sc[70] = 42.;
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(RD.into(), rd);
        x.extra.insert(SC.into(), sc);
        let pos = pair(&x, 0, n - 1, &Params::new()).unwrap();
        let t = pos.iter().find(|t| t.entry_i == 70).unwrap();
        assert_eq!((t.dir, t.exit_i, t.open), (-1., 71, false));
        assert!(t.pnl[1] > 1.9);
    }
    #[test]
    fn revdk_runs() {
        let r = super::super::sctraub::tests::bars(3000);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.iter().all(|t| t.exit_i == t.legs[0].i));
        let t = run(ID, &x, 0, r.len() - 1, &{ let mut p = Params::new(); p.insert("pct".into(), 0.5); p }).unwrap();
        assert!(!t.is_empty());
    }
}
